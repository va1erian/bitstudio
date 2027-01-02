//! The local names of a source and where each can be used.

use rivet_syntax::Span;
use rivet_syntax::ast::{Block, Expr, ExprKind, File, Item, Name, Query, Stmt, StmtKind, TypeRef};

/// What a local name was given to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Binding {
    /// Where it was given.
    pub(super) span: Span,
    /// The component a query bound, or the type if it is written.
    pub(super) of: Option<String>,
}

/// What `name`, written at the byte `at`, is called locally.
pub(super) fn local(file: &File, name: &str, at: u32) -> Option<Binding> {
    let mut search = Search {
        name,
        at,
        found: None,
    };
    for item in &file.items {
        search.item(item);
    }
    search.found
}

/// A walk through the source in the order it is written, so that the last
/// binding that can be seen is the one that counts.
struct Search<'a> {
    name: &'a str,
    at: u32,
    found: Option<Binding>,
}

fn after(stmt: &Stmt, block: &Block) -> Span {
    Span {
        start: stmt.span.end,
        ..block.span
    }
}

fn scalar(ty: &TypeRef) -> Option<&Name> {
    ty.len.is_none().then_some(&ty.name)
}

impl Search<'_> {
    fn inside(&self, span: Span) -> bool {
        (span.start..span.end).contains(&self.at)
    }

    /// Takes note of `name`, which can be used within `scope`.
    fn bind(&mut self, name: &Name, scope: Span, of: Option<&Name>) {
        if name.text == self.name && (self.inside(scope) || self.inside(name.span)) {
            self.found = Some(Binding {
                span: name.span,
                of: of.map(|of| of.text.clone()),
            });
        }
    }

    fn item(&mut self, item: &Item) {
        match item {
            Item::Function(function) => {
                // The names in an event's declaration are used nowhere.
                let scope = function.body.as_ref().map_or(Span::default(), |b| b.span);
                // `@place` can use them to say how the map editor shows it.
                let look = function.placed.as_ref().and_then(|p| p.look.as_ref());
                for param in &function.params {
                    for shown in look.into_iter().flatten() {
                        self.bind(&param.name, shown.span, scalar(&param.ty));
                    }
                    self.bind(&param.name, scope, scalar(&param.ty));
                }
                if let Some(body) = &function.body {
                    self.block(body);
                }
            }
            Item::System(_, _, body) | Item::Test(_, body) => self.block(body),
            Item::Handler(_, names, body) => {
                for name in names {
                    self.bind(name, body.span, None);
                }
                self.block(body);
            }
            // A computed array gives its index a name.
            Item::Let(variable) => self.expr(&variable.value),
            Item::Struct(_, fields) => {
                self.exprs(fields.iter().filter_map(|field| field.value.as_ref()));
            }
            Item::Enum(..) => {}
        }
    }

    fn block(&mut self, block: &Block) {
        for stmt in &block.stmts {
            self.stmt(stmt, block);
        }
        if let Some(tail) = &block.tail {
            self.expr(tail);
        }
    }

    fn stmt(&mut self, stmt: &Stmt, block: &Block) {
        match &stmt.kind {
            StmtKind::Let {
                name, ty, value, ..
            } => {
                self.expr(value);
                self.bind(name, after(stmt, block), ty.as_ref().and_then(scalar));
            }
            StmtKind::Assign(place, _, value) => self.exprs([place, value]),
            StmtKind::Expr(value) | StmtKind::Return(Some(value)) => self.expr(value),
            StmtKind::While(condition, body) => {
                self.expr(condition);
                self.block(body);
            }
            StmtKind::Loop(body) => self.block(body),
            StmtKind::For {
                name,
                from,
                to,
                body,
                ..
            } => {
                self.exprs([from, to]);
                self.bind(name, body.span, None);
                self.block(body);
            }
            StmtKind::Each { name, of, body } => {
                self.bind(name, body.span, Some(of));
                self.block(body);
            }
            StmtKind::Query(query, body) => {
                self.query(query, body.span);
                self.block(body);
            }
            StmtKind::Break | StmtKind::Continue | StmtKind::Return(None) => {}
        }
    }

    fn query(&mut self, query: &Query, scope: Span) {
        if let Some(entity) = &query.entity {
            self.bind(entity, scope, None);
        }
        for binding in &query.with {
            if let Some(name) = &binding.name {
                self.bind(name, scope, Some(&binding.component));
            }
        }
    }

    fn exprs<'e>(&mut self, exprs: impl IntoIterator<Item = &'e Expr>) {
        for expr in exprs {
            self.expr(expr);
        }
    }

    /// Looks for the blocks in an expression.
    fn expr(&mut self, expr: &Expr) {
        match &expr.kind {
            ExprKind::Int(_)
            | ExprKind::Fix(_)
            | ExprKind::Bool(_)
            | ExprKind::Str(_)
            | ExprKind::None
            | ExprKind::Name(_)
            | ExprKind::Path(..)
            | ExprKind::Broken => {}
            ExprKind::Unary(_, value) | ExprKind::Cast(value, _) | ExprKind::Field(value, _) => {
                self.expr(value);
            }
            ExprKind::Binary(_, a, b) | ExprKind::Index(a, b) | ExprKind::Repeat(a, b) => {
                self.exprs([&**a, &**b]);
            }
            ExprKind::Call(_, args) | ExprKind::PathCall(_, _, args) | ExprKind::Array(args) => {
                self.exprs(args);
            }
            ExprKind::Method(owner, _, args) => {
                self.expr(owner);
                self.exprs(args);
            }
            ExprKind::Computed(computed) => {
                self.exprs([&computed.from, &computed.to]);
                self.bind(&computed.name, computed.body.span, None);
                self.block(&computed.body);
            }
            ExprKind::Table(entries) => self.exprs(entries.iter().map(|entry| &entry.value)),
            ExprKind::Struct(init) => self.exprs(init.fields.iter().map(|(_, value)| value)),
            ExprKind::If(condition, body, other) => {
                self.expr(condition);
                self.block(body);
                self.exprs(other.as_deref());
            }
            ExprKind::Match(value, arms) => {
                self.expr(value);
                self.exprs(arms.iter().map(|arm| &arm.body));
            }
            ExprKind::Block(block) => self.block(block),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The text from what the name under `^` was given to on, and its type.
    fn found(marked: &str) -> Option<(String, Option<String>)> {
        let at = marked.find('^').unwrap();
        let text = marked.replacen('^', "", 1);
        let rest = &text[at..];
        let len = rest
            .find(|c: char| !c.is_alphanumeric() && c != '_')
            .unwrap();
        let (file, problems) = rivet_syntax::parse(0, &text);
        assert!(problems.is_empty(), "{problems:?}");
        let binding = local(&file, &rest[..len], at as u32)?;
        let line = text[binding.span.start as usize..].lines().next().unwrap();
        Some((line.to_owned(), binding.of))
    }

    fn line(marked: &str) -> Option<String> {
        Some(found(marked)?.0)
    }

    #[test]
    fn a_name_is_the_last_one_given_before_it() {
        let after = "fn f() {\n let a = 1;\n let a = 2; // two\n g(^a);\n}";
        assert_eq!(line(after).as_deref(), Some("a = 2; // two"));
        let within = "fn f() {\n let a = 1;\n let a = ^a + 1;\n}";
        assert_eq!(line(within).as_deref(), Some("a = 1;"));
        let own = "fn f() {\n let a = 1;\n let ^a = 2;\n}";
        assert_eq!(line(own).as_deref(), Some("a = 2;"));
        assert_eq!(line("fn f() {\n g(^a);\n let a = 1;\n}"), None);
    }

    #[test]
    fn a_name_ends_with_its_block() {
        assert_eq!(line("fn f() { if b { let a = 1; } g(^a); }"), None);
        assert_eq!(line("fn f(a: u8) { } fn g() { h(^a); }"), None);
        let inner = "fn f() { let x = match b {\n 1 => { let a = 1;\n ^a }\n _ => 2 }; }";
        assert_eq!(line(inner).as_deref(), Some("a = 1;"));
        let counter = "fn f() { for i in 0..3 {\n for i in 0..^i { } } }";
        assert_eq!(line(counter).as_deref(), Some("i in 0..3 {"));
    }

    #[test]
    fn a_computed_array_names_its_index() {
        let constant = "let T: [u8; 4] = [for i in 0..4 {\n let a = i;\n ^i + a }];";
        assert_eq!(line(constant).as_deref(), Some("i in 0..4 {"));
        let own = "struct S { a: [u8; 2] = [for ^n in 0..2 { n }] }";
        assert_eq!(line(own).as_deref(), Some("n in 0..2 { n }] }"));
        let let_in = "let T: [u8; 4] = [for i in 0..4 {\n let a = i;\n i + ^a }];";
        assert_eq!(line(let_in).as_deref(), Some("a = i;"));
        assert_eq!(
            line("let T: [u8; 2] = [for i in 0..2 { i }];\nfn f() { g(^i); }"),
            None
        );
    }

    #[test]
    fn parameters_and_queries_give_names_and_types() {
        let (_, of) = found("fn f(words: text) { g(^words); }").unwrap();
        assert_eq!(of.as_deref(), Some("text"));
        assert_eq!(found("fn f(a: [u8; 3]) { g(^a); }").unwrap().1, None);
        let query = "system s {\n for (e: Entity, pos: mut Pos) { g(^pos); } }";
        assert_eq!(found(query).unwrap().1.as_deref(), Some("Pos"));
        let entity = "system s {\n for (e: Entity, Ball) { g(^e); } }";
        assert_eq!(
            line(entity).as_deref(),
            Some("e: Entity, Ball) { g(e); } }")
        );
        assert!(line("on hit(x, y) { g(^y); }").is_some());
        let shown = "@place(A[^n]) fn f(x: i16, y: i16, n: u8) { }";
        assert_eq!(line(shown).as_deref(), Some("n: u8) { }"));
    }
}
