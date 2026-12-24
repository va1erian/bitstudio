//! Declarations.

use super::{Failed, Parsed, Parser};
use crate::ast::{
    Canvas, Expr, ExprKind, Field, File, Font, Function, Group, Item, Name, Param, Setting,
    TypeRef, Variable,
};
use crate::{Span, TokenKind};

/// Words that began declarations before `let` and `struct` did, and what to
/// write now. They are only known to say so.
const FORMER: &[(&str, &str)] = &[
    ("const", "`let`"),
    ("resource", "`let mut`, and a `struct` for a group"),
    ("component", "`struct`"),
    ("event", "`fn` and no body"),
    ("script", "`fn`"),
    ("start", "`on start`"),
];

/// The words that begin a declaration, where parsing resumes after an error.
const STARTERS: &[&str] = &[
    "let",
    "enum",
    "struct",
    "fn",
    "system",
    "on",
    "sprite",
    "tiles",
    "stage",
    "map",
    "font",
    "canvas",
    "sound",
    "music",
    "instrument",
];

impl Parser<'_> {
    pub(super) fn file(&mut self) -> File {
        let mut file = File::default();
        while self.peek().kind != TokenKind::End {
            let before = self.at;
            match self.item() {
                Ok(item) => file.items.push(item),
                Err(Failed) => self.skip_item(before),
            }
        }
        file
    }

    /// Skips to the next line that begins a declaration.
    fn skip_item(&mut self, started_at: usize) {
        self.at = self.at.max(started_at + 1).min(self.tokens.len() - 1);
        self.depth = 0;
        let mut braces = 0;
        for token in &self.tokens[started_at..self.at] {
            braces = nesting(braces, token.text);
        }
        while self.peek().kind != TokenKind::End && !self.starts_item(braces == 0) {
            braces = nesting(braces, self.bump().text);
        }
    }

    /// Whether a declaration seems to begin here: one of the starting words
    /// right after something that can end a declaration. `let` also begins
    /// statements, so it only counts where no brace is open.
    fn starts_item(&self, outside: bool) -> bool {
        let after_end = self.at == 0 || matches!(self.tokens[self.at - 1].text, "}" | ";");
        let word = self.peek().text;
        let former = FORMER.iter().any(|(old, _)| *old == word);
        let name_follows = self.peek_second().kind == TokenKind::Ident;
        let shape = match word {
            "let" => outside && (name_follows || self.peek_second().text == "mut"),
            "start" => self.peek_second().text == "{",
            "font" => true,
            // Statements begin with `canvas.`.
            "canvas" => self.peek_second().text == ":",
            _ => name_follows,
        };
        after_end && (former || STARTERS.contains(&word)) && shape
    }

    fn item(&mut self) -> Parsed<Item> {
        let first = self.peek();
        if let Some((old, new)) = FORMER.iter().find(|(old, _)| *old == first.text) {
            let new = self.instead(old).unwrap_or_else(|| (*new).to_string());
            self.report(first.span, format!("there is no `{old}`; write {new}"));
            return Err(Failed);
        }
        if first.kind == TokenKind::Str || !STARTERS.contains(&first.text) {
            return self.fail("a declaration such as `fn`, `system` or `struct`");
        }
        self.bump();
        match first.text {
            "let" => self.variable().map(Item::Let),
            "enum" => {
                let name = self.name("the enum's name")?;
                self.expect("{")?;
                Ok(Item::Enum(name, self.list("}", |p| p.name("a name"))?))
            }
            "struct" => {
                let name = self.name("the struct's name")?;
                let fields = if self.eat(";") {
                    Vec::new()
                } else {
                    self.fields()?
                };
                Ok(Item::Struct(name, fields))
            }
            "fn" => self.function().map(Item::Function),
            "system" => {
                let name = self.name("the system's name")?;
                if self.at("when") {
                    let span = self.peek().span;
                    self.report(span, "there is no `when`; write `if`".into());
                    return Err(Failed);
                }
                let condition = if self.eat("if") {
                    Some(self.head()?)
                } else {
                    None
                };
                Ok(Item::System(name, condition, self.block()?))
            }
            "on" => {
                let event = self.name("the event's name")?;
                let params = self.handler_params(&event)?;
                Ok(Item::Handler(event, params, self.block()?))
            }
            "sprite" => self.sprite(),
            "tiles" => self.asset().map(|(name, path)| Item::Tiles(name, path)),
            "stage" => {
                let name = self.name("the stage's name")?;
                self.expect("{")?;
                let pictures = self.list("}", |p| p.name("the name of `tiles` or a `sprite`"))?;
                Ok(Item::Stage(name, pictures))
            }
            "map" => self.asset().map(|(name, path)| Item::Map(name, path)),
            "font" => self.font(first.span),
            "canvas" => self.canvas(first.span),
            "sound" => {
                let name = self.name("the sound's name")?;
                self.expect("{")?;
                let settings = self.list("}", Self::setting)?;
                Ok(Item::Sound(Group {
                    span: name.span.to(self.last_span()),
                    name,
                    settings,
                    groups: Vec::new(),
                }))
            }
            "instrument" => {
                let name = self.name("the instrument's name")?;
                self.group(name).map(Item::Instrument)
            }
            _ => {
                let name = self.name("the music's name")?;
                self.group(name).map(Item::Music)
            }
        }
    }

    /// What to write instead of the former declaration `old`, spelled with
    /// the name that follows it.
    fn instead(&self, old: &str) -> Option<String> {
        let next = self.peek_second();
        let name = (next.kind == TokenKind::Ident).then_some(next.text)?;
        match old {
            "script" => Some(format!("`fn {name}()`")),
            "event" => Some(format!("`fn {name}(..);`")),
            _ => None,
        }
    }

    /// `(a, b)` behind `on name`, or nothing for an event without values.
    fn handler_params(&mut self, event: &Name) -> Parsed<Vec<Name>> {
        let open = self.peek().span;
        if !self.eat("(") {
            return Ok(Vec::new());
        }
        let params = self.list(")", |p| p.name("a parameter's name"))?;
        if params.is_empty() {
            let message = format!("leave out the `()`: write `on {} {{`", event.text);
            self.report(open.to(self.last_span()), message);
        }
        Ok(params)
    }

    fn variable(&mut self) -> Parsed<Variable> {
        let mutable = self.eat("mut");
        let name = self.name("a name")?;
        let ty = if self.eat(":") {
            Some(self.type_ref()?)
        } else {
            None
        };
        self.expect("=")?;
        let value = self.expr()?;
        self.expect(";")?;
        Ok(Variable {
            name,
            mutable,
            ty,
            value,
        })
    }

    fn fields(&mut self) -> Parsed<Vec<Field>> {
        self.expect("{")?;
        self.list("}", |p| {
            let name = p.name("a field's name")?;
            p.expect(":")?;
            let ty = p.type_ref()?;
            let value = if p.eat("=") { Some(p.expr()?) } else { None };
            Ok(Field { name, ty, value })
        })
    }

    fn params(&mut self) -> Parsed<Vec<Param>> {
        self.expect("(")?;
        self.list(")", |p| {
            let name = p.name("a parameter's name")?;
            p.expect(":")?;
            Ok(Param {
                name,
                ty: p.type_ref()?,
            })
        })
    }

    fn function(&mut self) -> Parsed<Function> {
        let name = self.name("the function's name")?;
        let params = self.params()?;
        let ret = if self.eat("->") {
            Some(self.type_ref()?)
        } else {
            None
        };
        let body = if self.eat(";") {
            None
        } else {
            Some(self.block()?)
        };
        Ok(Function {
            name,
            params,
            ret,
            body,
        })
    }

    pub(super) fn type_ref(&mut self) -> Parsed<TypeRef> {
        if !self.eat("[") {
            return Ok(TypeRef {
                name: self.name("a type")?,
                len: None,
            });
        }
        let name = self.name("the elements' type")?;
        self.expect(";")?;
        let len = self.expr()?;
        self.expect("]")?;
        Ok(TypeRef {
            name,
            len: Some(Box::new(len)),
        })
    }

    fn sprite(&mut self) -> Parsed<Item> {
        let name = self.name("the sprite's name")?;
        let size = self.sides("a sprite's size is written as plain numbers")?;
        Ok(Item::Sprite(name, size, self.path_value()?))
    }

    fn canvas(&mut self, span: Span) -> Parsed<Item> {
        let size = self.sides("the size of the canvas is written as plain numbers")?;
        self.expect("=")?;
        self.expect("[")?;
        let inks = self.list("]", Self::expr)?;
        self.expect(";")?;
        Ok(Item::Canvas(Canvas { span, size, inks }))
    }

    /// `: (width, height)`.
    fn sides(&mut self, problem: &str) -> Parsed<(u32, u32)> {
        self.expect(":")?;
        self.expect("(")?;
        let width = self.size(problem)?;
        self.expect(",")?;
        let height = self.size(problem)?;
        self.expect(")")?;
        Ok((width, height))
    }

    fn font(&mut self, span: Span) -> Parsed<Item> {
        let mut tiles = None;
        if self.eat(":") {
            tiles = Some(self.size("the tiles for letters are written as a plain number")?);
            if self.eat(";") {
                let path = None;
                return Ok(Item::Font(Font { span, tiles, path }));
            }
        }
        let path = Some(self.path_value()?);
        Ok(Item::Font(Font { span, tiles, path }))
    }

    /// A number that is known without evaluating anything, or `problem`.
    fn size(&mut self, problem: &str) -> Parsed<u32> {
        match self.expr()?.kind {
            ExprKind::Int(value) => Ok(u32::try_from(value).unwrap_or(0)),
            _ => {
                self.report(self.last_span(), problem.into());
                Err(Failed)
            }
        }
    }

    fn asset(&mut self) -> Parsed<(Name, Name)> {
        let name = self.name("the asset's name")?;
        Ok((name, self.path_value()?))
    }

    fn path_value(&mut self) -> Parsed<Name> {
        self.expect("=")?;
        let path = self.string("the file's path, as a string")?;
        self.expect(";")?;
        Ok(path)
    }

    fn setting(&mut self) -> Parsed<Setting> {
        let key = self.name("a setting such as `volume` or `notes`")?;
        self.expect(":")?;
        let value: Expr = self.expr()?;
        Ok(Setting { key, value })
    }

    /// The settings and blocks of `name { key: value, block { .. } .. }`.
    fn group(&mut self, name: Name) -> Parsed<Group> {
        self.expect("{")?;
        let mut settings = Vec::new();
        let mut groups = Vec::new();
        while !self.eat("}") {
            if self.at_group() {
                let name = self.name("a block such as `track`")?;
                groups.push(self.nested(|p| p.group(name))?);
                self.eat(",");
            } else {
                settings.push(self.setting()?);
                if !self.eat(",") && !self.at("}") && !self.at_group() {
                    return self.fail("`,` or `}`");
                }
            }
        }
        Ok(Group {
            span: name.span.to(self.last_span()),
            name,
            settings,
            groups,
        })
    }

    fn at_group(&self) -> bool {
        self.peek().kind == TokenKind::Ident && self.peek_second().text == "{"
    }
}

/// How many braces are open after `token`.
fn nesting(open: u32, token: &str) -> u32 {
    match token {
        "{" => open.saturating_add(1),
        "}" => open.saturating_sub(1),
        _ => open,
    }
}
