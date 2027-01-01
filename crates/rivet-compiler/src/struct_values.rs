//! What variables and constants that are structs begin with.

use rivet_syntax::ast::{Expr, ExprKind, Name, Variable};

use crate::context::{Checked, Context, Symbol};
use crate::nearest::Wanted;
use crate::structs::{Fields, Member, values};
use crate::tables::{Size, gathered};

/// The most numbers in all fields of an array of structs together.
const MAX_NUMBERS: usize = 1 << 16;

impl<'a> Context<'a> {
    /// The struct called `name` where a value of one is written, for which its fields have to
    /// be known. A constant can have one, and may be evaluated before all structs are.
    pub fn struct_called(&mut self, name: &Name) -> Checked<usize> {
        if let Some(Symbol::Struct(id)) = self.symbol(&name.text) {
            self.resolve_struct(id, name.span)?;
            return Ok(id);
        }
        let message = format!("there is no struct `{}`", name.text);
        self.unknown(&name.text, name.span, Wanted::Struct, message)
    }

    /// Requires the struct `found`, written or stored at `value`, to be the one that is `wanted`.
    pub fn same_struct(&mut self, found: usize, wanted: usize, value: &Expr) -> Checked<()> {
        if found == wanted {
            return Ok(());
        }
        let [found, wanted] = [found, wanted].map(|id| &self.structs[id].name.text);
        let message = format!("expected `{wanted}`, found `{found}`");
        self.error(value.span, message)
    }

    /// What the fields of a struct begin with where no value is written.
    pub fn defaults(&self, strct: usize) -> Fields {
        let fields = self.structs[strct].fields.iter();
        fields.map(|field| field.init.clone()).collect()
    }

    /// What each field of the struct `strct` begins with, by the value `Name { .. }`.
    pub fn known_struct(&mut self, strct: usize, value: &'a Expr) -> Checked<Fields> {
        let ExprKind::Struct(init) = &value.kind else {
            let message = format!("a `{}` is written `{0} {{ .. }}`", self.name_of(strct));
            return self.error(value.span, message);
        };
        let found = self.struct_called(&init.name)?;
        self.same_struct(found, strct, value)?;
        let _ = self.check_given(strct, &init.fields);
        let mut all = self.defaults(strct);
        for (name, value) in &init.fields {
            match self.structs[strct].member(&name.text) {
                Some(Member::Field(at)) => {
                    let field = &self.structs[strct].fields[at];
                    let (ty, len) = (field.ty, field.len);
                    if let Ok(found) = values(self, &name.text, value, ty, len) {
                        all[at] = found;
                    }
                }
                Some(Member::Struct { strct, at }) => {
                    if let Ok(found) = self.known_struct(strct, value) {
                        let end = at + found.len();
                        all.splice(at..end, found);
                    }
                }
                // It was reported.
                None => {}
            }
        }
        Ok(all)
    }

    /// What each field of an array of structs begins with: a value for every element.
    pub fn known_structs(
        &mut self,
        variable: &'a Variable,
        ty: &Name,
        strct: usize,
        len: Size,
    ) -> Checked<Fields> {
        self.resolve_struct(strct, ty.span)?;
        self.without_arrays(strct, ty)?;
        let types: Vec<_> = self.structs[strct].fields.iter().map(|f| f.ty).collect();
        if types.len() * usize::from(len.count()) > MAX_NUMBERS {
            let message =
                format!("an array has at most {MAX_NUMBERS} fields in all of its structs");
            return self.error(ty.span, message);
        }
        let name = &variable.name.text;
        let structs = self.elements(name, &variable.value, len, &mut |cx, value| {
            let fields = cx.known_struct(strct, value)?.into_iter();
            let one = |field: Vec<i32>| field.first().copied().unwrap_or(0);
            Ok(fields.map(|field| field.map(one)).collect::<Vec<_>>())
        })?;
        let fields = types.into_iter().enumerate();
        let fields = fields.map(|(at, ty)| gathered(ty, structs.iter().map(|all| all[at])));
        Ok(fields.collect())
    }

    /// Requires a struct with structs in it, that is at `name`, to have no more elements than an
    /// array of structs: each that is in another doubles what a line of source asks for.
    pub fn few_elements(&mut self, fields: &Fields, more: &Fields, name: &Name) -> Checked<()> {
        let elements = |all: &Fields| -> usize {
            let numbers = all.iter().flat_map(|field| field.as_ref().into_iter());
            numbers.map(Vec::len).sum()
        };
        if elements(fields) + elements(more) > MAX_NUMBERS {
            let message =
                format!("with the structs in it, this begins with more than {MAX_NUMBERS} values");
            return self.error(name.span, message);
        }
        Ok(())
    }

    /// Requires a struct to have no array in it, as those that an array holds.
    fn without_arrays(&mut self, strct: usize, ty: &Name) -> Checked<()> {
        if self.has_array(strct) {
            let message = format!("`{}` has an array, so an array cannot hold it", ty.text);
            return self.error(ty.span, message);
        }
        Ok(())
    }

    pub fn has_array(&self, strct: usize) -> bool {
        self.structs[strct].fields.iter().any(|f| f.len.is_some())
    }

    pub fn name_of(&self, strct: usize) -> &'a str {
        &self.structs[strct].name.text
    }
}
