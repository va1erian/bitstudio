//! `value.name` and `value.name(..)`.

use rivet_mir::{BinOp, CmpOp, Expr as Mir, Kind, Stmt, TableId, Ty};
use rivet_syntax::ast::{Expr, ExprKind, Name};

use super::{Lowerer, Value};
use crate::builtins;
use crate::context::{Checked, Reported, Symbol};
use crate::fold;
use crate::space;
use crate::tables::Size;
use crate::types::Type;

impl<'a> Lowerer<'_, 'a> {
    pub(super) fn field(&mut self, value: &'a Expr, name: &Name) -> Checked<Value> {
        if let Some((place, _)) = self.field_place(value, name)? {
            self.require_component(&place);
            return Ok(place.read());
        }
        if let Some(found) = self.object_field(value, name)? {
            return Ok(found);
        }
        let owner = self.expr(value, None)?;
        match owner.ty {
            Type::Map => self.map_size(owner.one(), name),
            Type::Gradient if name.text == "height" => {
                let rasters = self.cx.pools.rasters;
                Ok(self.pool_number(rasters, owner.one(), 1))
            }
            Type::Image => self.image_size(owner.one(), name),
            Type::Vec => self.vec_field(owner.parts, name),
            ty => {
                let message = format!("`{}` has no field `{}`", self.cx.show(ty), name.text);
                self.cx.error(name.span, message)
            }
        }
    }

    /// The name of a built-in object, unless a variable hides it.
    pub(super) fn object<'e>(&self, value: &'e Expr) -> Option<&'e str> {
        match &value.kind {
            ExprKind::Name(name)
                if self.find(name).is_none()
                    && builtins::is_object(self.cx.target.kind(), name) =>
            {
                Some(name)
            }
            _ => None,
        }
    }

    /// `screen.width`, `target.pc`, `pad.left`, `pad.pressed.a`.
    fn object_field(&mut self, value: &'a Expr, name: &Name) -> Checked<Option<Value>> {
        if let ExprKind::Field(pad, pressed) = &value.kind
            && pressed.text == "pressed"
            && let Some(object @ ("pad" | "pad2")) = self.object(pad)
        {
            let state = if object == "pad" {
                "__pressed"
            } else {
                "__pressed2"
            };
            return self.button(state, name).map(Some);
        }
        let Some(object) = self.object(value) else {
            return Ok(None);
        };
        self.in_kind(object, name)?;
        let target = self.cx.target;
        let (width, height) = target.screen();
        let found = match (object, name.text.as_str()) {
            ("pad", _) => return self.button("__held", name).map(Some),
            ("pad2", _) => return self.button("__held2", name).map(Some),
            ("screen", "width") => Value::constant(Type::I16, i32::from(width)),
            ("screen", "height") => Value::constant(Type::I16, i32::from(height)),
            ("canvas", "width" | "height") => {
                let (width, height) = self.canvas_size(name)?;
                let side = if name.text == "width" { width } else { height };
                Value::constant(Type::I16, i32::from(side))
            }
            ("screen", "ticks") => self.prelude_global("__ticks", name)?,
            ("save", "slots") => self.prelude_constant("__SAVE_SLOTS", name)?,
            ("script", "running") => self.prelude_global("__scripted", name)?,
            ("target", "pc" | "megadrive" | "snes" | "ps1") => {
                let id = if name.text == "megadrive" {
                    "md"
                } else {
                    &name.text
                };
                Value::constant(Type::Bool, i32::from(target.id() == id))
            }
            _ => {
                let message = format!("`{object}` has no field `{}`", name.text);
                return self.cx.not_of(object, false, name, message);
            }
        };
        Ok(Some(found))
    }

    /// Requires `object.name` not to be one that only the other kind of project has.
    fn in_kind(&mut self, object: &str, name: &Name) -> Checked<()> {
        let kind = self.cx.target.kind();
        let whole = space::missing(kind, "", object);
        match whole.or_else(|| space::missing(kind, object, &name.text)) {
            Some(message) => self.cx.error(name.span, message),
            None => Ok(()),
        }
    }

    /// The variable of the prelude behind `object.name`. Sounds and instruments
    /// are read before variables are declared, where only constants work.
    fn prelude_global(&mut self, global: &str, name: &Name) -> Checked<Value> {
        match self.cx.symbol(global) {
            Some(Symbol::Global(ty, id, None)) => Ok(Value {
                ty,
                parts: id.map(Mir::Global),
            }),
            _ => self
                .cx
                .error(name.span, "this must be known when the program is compiled"),
        }
    }

    /// The constant of the prelude behind `object.name`.
    fn prelude_constant(&mut self, constant: &str, name: &Name) -> Checked<Value> {
        match self.global_symbol(constant)? {
            Some(Symbol::Value(ty, value)) => Ok(Value::known_parts(ty, value)),
            _ => unreachable!(
                "the prelude declares `{constant}`, which {} stands for",
                name.text
            ),
        }
    }

    fn button(&mut self, state: &str, name: &Name) -> Checked<Value> {
        let Some(bit) = builtins::button(&name.text) else {
            return self
                .cx
                .error(name.span, format!("a pad has no button `{}`", name.text));
        };
        let held = self.prelude_global(state, name)?.one();
        let bits = fold::binary(BinOp::And, Ty::U16, held, fold::u16(bit));
        Ok(Value::new(
            Type::Bool,
            fold::compare(CmpOp::Ne, Ty::U16, bits, fold::u16(0)),
        ))
    }

    fn map_size(&mut self, map: Mir, name: &Name) -> Checked<Value> {
        let offset = match name.text.as_str() {
            "width" => 0,
            "height" => 1,
            _ => {
                return self
                    .cx
                    .error(name.span, format!("a map has no `{}`", name.text));
            }
        };
        Ok(self.pool_number(self.cx.pools.maps, map, offset))
    }

    /// The number `offset` places after `start` in a table of the compiler's.
    fn pool_number(&self, table: TableId, start: Mir, offset: u16) -> Value {
        let at = fold::binary(BinOp::Add, Ty::U16, start, fold::u16(offset));
        let number = match fold::constant(&at) {
            Some(at) => fold::u16(self.cx.tables[table.index()].data[at as usize] as u16),
            None => Mir::Table(table, Box::new(at)),
        };
        Value::new(Type::I16, fold::cast(Ty::U16, Ty::I16, number))
    }

    fn image_size(&mut self, image: Mir, name: &Name) -> Checked<Value> {
        let Some(id) = fold::constant(&image) else {
            return self
                .cx
                .error(name.span, "only an image's own name has sizes");
        };
        let (width, height, frames) = self.cx.images[id as usize];
        let size = match name.text.as_str() {
            "width" => width,
            "height" => height,
            "frames" => frames,
            _ => {
                return self
                    .cx
                    .error(name.span, format!("an image has no `{}`", name.text));
            }
        };
        Ok(Value::constant(Type::I16, size as i32))
    }

    pub(super) fn method(
        &mut self,
        value: &'a Expr,
        name: &'a Name,
        args: &'a [Expr],
        want: Option<Type>,
    ) -> Checked<Value> {
        if let Some(len) = self.known_len(value, name, args)? {
            // As a number written out would be: it has to fit in what is wanted.
            let want = want.filter(|ty| ty.is_number());
            return self.int(name.span, len.into(), want);
        }
        if let Some(id) = self.enum_of(value) {
            return self.enum_method(id, name, args);
        }
        if let Some(object) = self.object(value) {
            return self.object_method(object, name, args);
        }
        let owner = self.expr(value, want)?;
        let ty = owner.ty;
        let found = match ty {
            _ if ty.is_number() => self.number_method(owner, name, args)?,
            Type::Entity => self.entity_method(owner, name, args)?,
            Type::Tile if matches!(name.text.as_str(), "at" | "from") => {
                Some(self.tile_at(owner, name, args)?)
            }
            Type::Tile if args.is_empty() => self.tile_method(owner, name),
            Type::Sheet if name.text == "at" => {
                let first = Value::new(Type::U16, owner.one());
                Some(self.with_receiver(name, "__sheet_at", first, args)?)
            }
            Type::Sheet if name.text == "from" => {
                Some(self.with_receiver(name, "__sheet_from", owner, args)?)
            }
            Type::Map if name.text == "at" => {
                Some(self.with_receiver(name, "__map_at", owner, args)?)
            }
            Type::Text if name.text == "len" => {
                Some(self.with_receiver(name, "__text_len", owner, args)?)
            }
            Type::Text if name.text == "at" => {
                Some(self.with_receiver(name, "__text_at", owner, args)?)
            }
            Type::Vec if let Some(function) = Self::vec_method(name) => {
                Some(self.with_receiver(name, function, owner, args)?)
            }
            // It is about `front.write`.
            Type::Text if name.text == "width" && self.cx.target.kind() == Kind::Flat => {
                Some(self.with_receiver(name, "__text_width", owner, args)?)
            }
            _ => None,
        };
        match found {
            Some(value) => Ok(value),
            None => {
                let message = format!("`{}` has no method `{}`", self.cx.show(ty), name.text);
                self.cx.error(name.span, message)
            }
        }
    }

    /// Calls a prelude function whose first argument is `owner`.
    fn with_receiver(
        &mut self,
        name: &Name,
        function: &str,
        owner: Value,
        args: &'a [Expr],
    ) -> Checked<Value> {
        let id = self.prelude_function(function, name.span)?;
        let owner = self.save(owner);
        self.call_with(name, id, vec![owner], args)
    }

    /// The number that `value.name(args)` is, when it is the length of an array.
    pub(super) fn known_len(
        &mut self,
        value: &'a Expr,
        name: &Name,
        args: &[Expr],
    ) -> Checked<Option<u16>> {
        if name.text != "len" || !args.is_empty() {
            return Ok(None);
        }
        self.array_len(value)
    }

    /// How many elements an array has, or an enum names.
    fn array_len(&mut self, value: &'a Expr) -> Checked<Option<u16>> {
        if let Some(id) = self.enum_of(value) {
            return Ok(Some(self.cx.enums[usize::from(id)].members.len() as u16));
        }
        let size = match &value.kind {
            ExprKind::Name(name) if self.find(name).is_none() => match self.global_symbol(name)? {
                Some(Symbol::Table(_, _, len)) => Some(len),
                Some(Symbol::Global(_, _, len)) => len,
                _ => None,
            },
            ExprKind::Field(global, field) => {
                self.instance_array(global, field).map(|(_, _, len)| len)
            }
            _ => None,
        };
        Ok(size.map(Size::count))
    }

    fn object_method(&mut self, object: &str, name: &Name, args: &'a [Expr]) -> Checked<Value> {
        self.in_kind(object, name)?;
        let Some((function, layer)) = builtins::object_method(object, &name.text) else {
            let message = format!("`{object}` has no method `{}`", name.text);
            return self.cx.not_of(object, true, name, message);
        };
        if object == "save"
            && let Some(value) = self.saved_method(name, args)?
        {
            return Ok(value);
        }
        let id = self.prelude_function(function, name.span)?;
        if name.text.starts_with("write") && self.cx.letter_tiles == 0 {
            return self.cx.error_help(
                name.span,
                "there are no tiles to draw letters into",
                "set how many in rivet.toml: `letters = 100` under `[font]`",
            );
        }
        if object == "things"
            && name.text == "count"
            && let [level, kind] = args
        {
            let number = Value::constant(Type::U8, self.kind(kind)?);
            let ty = match self.cx.target.kind() {
                Kind::Flat => Type::Map,
                Kind::Space => Type::Level,
            };
            let level = Value::new(Type::U16, self.typed(level, ty)?.one());
            return self.call_with(name, id, vec![level, number], &[]);
        }
        if matches!(name.text.as_str(), "part" | "part_over") {
            return self.call_part(name, id, layer, args);
        }
        if function == "__space_switch"
            && let [room, mesh, on] = args
        {
            let room = Value::new(Type::U8, self.typed(room, Type::U8)?.one());
            let number = Value::constant(Type::U8, self.switch(mesh)?);
            let room = self.save(room);
            return self.call_with(name, id, vec![room, number], std::slice::from_ref(on));
        }
        if object == "canvas" || name.text == "canvas" {
            self.canvas_size(name)?;
        }
        self.cx.raster.colored |= builtins::colors_lines(function);
        self.cx.raster.scrolled |= builtins::scrolls_lines(function);
        let known = layer.map(|layer| Value::constant(Type::U8, i32::from(layer)));
        self.call_with(name, id, known.into_iter().collect(), args)
    }

    /// The number of the kind of things that `value` names.
    fn kind(&mut self, value: &Expr) -> Checked<i32> {
        let found = match &value.kind {
            ExprKind::Name(name) => self.cx.kinds.iter().position(|kind| kind.name == name),
            _ => None,
        };
        match found {
            Some(number) => Ok(number as i32),
            None => self.cx.error(value.span, "expected the name of a thing"),
        }
    }

    /// The number of the meshes of levels that have the name `value`.
    fn switch(&mut self, value: &Expr) -> Checked<i32> {
        let ExprKind::Str(wanted) = &value.kind else {
            let message = "expected the name of a mesh in a level, like `\"door\"`";
            return self.cx.error(value.span, message);
        };
        match self.cx.switches.iter().position(|name| name == wanted) {
            Some(place) => Ok(place as i32 + 1),
            None if self.cx.lacks_a_level => Err(Reported),
            None => self.cx.error_help(
                value.span,
                format!("no level has a mesh with the name `{wanted}`"),
                format!("in the file of a level, write `name={wanted}` behind its place"),
            ),
        }
    }

    /// The size of the canvas, which the project must have set.
    fn canvas_size(&mut self, name: &Name) -> Checked<(u16, u16)> {
        match self.cx.canvas {
            Some(size) => Ok(size),
            None => self.cx.error_help(
                name.span,
                "there is no canvas",
                "set `width`, `height` and `inks` under `[canvas]` in rivet.toml",
            ),
        }
    }

    /// `TILES.at(n)` of tiles with one palette, whose cells are consecutive.
    fn tile_at(&mut self, first: Value, name: &Name, args: &'a [Expr]) -> Checked<Value> {
        let [at] = args else {
            let message = format!("`at` takes 1 values, not {}", args.len());
            return self.cx.error(name.span, message);
        };
        let mark = self.out.len();
        let at = self.number(at, Type::I16)?;
        let first = self.keep(mark, first);
        let at = fold::cast(Ty::I16, Ty::U16, at);
        let cell = fold::binary(BinOp::Add, Ty::U16, first.one(), at);
        Ok(Value::new(Type::Tile, cell))
    }

    fn tile_method(&mut self, tile: Value, name: &Name) -> Option<Value> {
        let target = self.cx.target;
        let (op, bits) = match name.text.as_str() {
            "over" => (BinOp::Or, target.cell_over_sprites()),
            "flip_x" => (BinOp::Xor, target.cell_flip_x()),
            "flip_y" => (BinOp::Xor, target.cell_flip_y()),
            _ => return None,
        };
        Some(Value::new(
            Type::Tile,
            fold::binary(op, Ty::U16, tile.one(), fold::u16(bits)),
        ))
    }

    /// `abs`, `min`, `max` and `clamp`.
    fn number_method(
        &mut self,
        owner: Value,
        name: &Name,
        args: &'a [Expr],
    ) -> Checked<Option<Value>> {
        let ty = owner.ty;
        let wanted = match name.text.as_str() {
            "abs" => 0,
            "min" | "max" => 1,
            "clamp" => 2,
            _ => return Ok(None),
        };
        if args.len() != wanted {
            let message = format!("`{}` takes {wanted} values, not {}", name.text, args.len());
            return self.cx.error(name.span, message);
        }
        let mark = self.out.len();
        let limits = self.operands(args, |l, a| l.typed(a, ty))?;
        let owner = self.keep(mark, owner);
        let limits: Vec<Mir> = limits.into_iter().map(|v| self.save(v).one()).collect();
        let result = match (name.text.as_str(), limits.as_slice()) {
            ("abs", _) => self.absolute(owner),
            ("min", [limit]) => self.replace_if(owner, CmpOp::Gt, limit),
            ("max", [limit]) => self.replace_if(owner, CmpOp::Lt, limit),
            (_, [low, high]) => {
                let raised = self.replace_if(owner, CmpOp::Lt, low);
                self.replace_if(raised, CmpOp::Gt, high)
            }
            _ => unreachable!("the number of values was checked"),
        };
        Ok(Some(result))
    }

    /// `limit` if `value op limit`, else `value`.
    fn replace_if(&mut self, value: Value, op: CmpOp, limit: &Mir) -> Value {
        let ty = value.ty;
        if let (Some(_), Some(known)) = (value.known(), fold::constant(limit)) {
            let test = fold::compare(op, ty.mir(), value.clone().one(), limit.clone());
            let replaced = fold::constant(&test) == Some(1);
            return if replaced {
                Value::constant(ty, known)
            } else {
                value
            };
        }
        let result = self.local(ty.mir());
        self.out.push(Stmt::SetLocal(result, value.one()));
        let test = fold::compare(op, ty.mir(), Mir::Local(result), limit.clone());
        self.out.push(Stmt::If(
            test,
            vec![Stmt::SetLocal(result, limit.clone())],
            Vec::new(),
        ));
        Value::new(ty, Mir::Local(result))
    }

    fn absolute(&mut self, value: Value) -> Value {
        let ty = value.ty;
        if !ty.mir().signed() {
            return value;
        }
        let negative = |of: Mir| fold::unary(rivet_mir::UnOp::Neg, ty.mir(), of);
        if let Some(known) = value.known() {
            return if known < 0 {
                Value::new(ty, negative(value.one()))
            } else {
                value
            };
        }
        let result = self.local(ty.mir());
        let current = || Mir::Local(result);
        self.out.push(Stmt::SetLocal(result, value.one()));
        let test = fold::compare(CmpOp::Lt, ty.mir(), current(), Mir::Const(0, ty.mir()));
        let flip = vec![Stmt::SetLocal(result, negative(current()))];
        self.out.push(Stmt::If(test, flip, Vec::new()));
        Value::new(ty, current())
    }
}
