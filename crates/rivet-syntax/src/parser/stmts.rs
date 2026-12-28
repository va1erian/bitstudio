//! Statements and blocks.

use super::{Failed, Parsed, Parser};
use crate::ast::{Binary, Binding, Block, Expr, ExprKind, Name, Query, Stmt, StmtKind};
use crate::{Diagnostic, TokenKind};

/// What stands at a place in a block.
enum Entry {
    Stmt(Box<Stmt>),
    Tail(Expr),
}

impl Parser<'_> {
    pub(super) fn block(&mut self) -> Parsed<Block> {
        let open = self.expect("{")?;
        let (stmts, tail) = self.nested(|p| p.with_structs(true, Self::block_body))?;
        Ok(Block {
            stmts,
            tail,
            span: open.to(self.last_span()),
        })
    }

    fn block_body(&mut self) -> Parsed<(Vec<Stmt>, Option<Box<Expr>>)> {
        let mut stmts = Vec::new();
        while !self.eat("}") {
            if self.peek().kind == TokenKind::End {
                return self.fail("`}`");
            }
            match self.entry() {
                Ok(Entry::Stmt(stmt)) => stmts.push(*stmt),
                Ok(Entry::Tail(expr)) => {
                    self.expect("}")?;
                    return Ok((stmts, Some(Box::new(expr))));
                }
                Err(Failed) => self.skip_stmt()?,
            }
        }
        Ok((stmts, None))
    }

    /// Skips past the next `;`, or up to the block's closing brace.
    fn skip_stmt(&mut self) -> Parsed<()> {
        let mut open = 0_u32;
        loop {
            let token = self.peek();
            match token.text {
                _ if token.kind == TokenKind::End => return Err(Failed),
                "{" => open += 1,
                "}" if open == 0 => return Ok(()),
                "}" => open -= 1,
                ";" if open == 0 => {
                    self.bump();
                    return Ok(());
                }
                _ => {}
            }
            self.bump();
        }
    }

    fn entry(&mut self) -> Parsed<Entry> {
        let first = self.peek();
        self.refuse_old_statement()?;
        let kind = match first.text {
            _ if first.kind != TokenKind::Keyword => return self.expr_entry(),
            "let" => self.let_stmt()?,
            "while" => {
                self.bump();
                StmtKind::While(self.head()?, self.block()?)
            }
            "loop" => {
                self.bump();
                StmtKind::Loop(self.block()?)
            }
            "for" => self.for_stmt()?,
            _ if self.at_short() => {
                let kind = self.short()?;
                self.expect(";")?;
                kind
            }
            _ => return self.expr_entry(),
        };
        Ok(Entry::Stmt(Box::new(Stmt {
            kind,
            span: first.span.to(self.last_span()),
        })))
    }

    fn at_short(&self) -> bool {
        ["break", "continue", "return"].contains(&self.peek().text)
    }

    /// A statement that may also stand alone in a `match` arm, up to its end.
    fn short(&mut self) -> Parsed<StmtKind> {
        Ok(match self.bump().text {
            "break" => StmtKind::Break,
            "continue" => StmtKind::Continue,
            _ => {
                let ends = [";", ",", "}"].contains(&self.peek().text);
                StmtKind::Return(if ends { None } else { Some(self.expr()?) })
            }
        })
    }

    /// Says how to write `despawn e` and `emit Event(..)` now. Two names in a
    /// row are never Rivet, so no program is turned away by this.
    fn refuse_old_statement(&mut self) -> Parsed<()> {
        let (first, second) = (self.peek(), self.peek_second());
        if second.kind != TokenKind::Ident {
            return Ok(());
        }
        let help = match first.text {
            "despawn" => format!("write `{}.despawn();`", second.text),
            "emit" => format!("call the event: `{}(..);`", second.text),
            _ => return Ok(()),
        };
        let message = format!("there is no `{}` statement", first.text);
        self.problems
            .push(Diagnostic::new(first.span, message).help(help));
        Err(Failed)
    }

    /// What follows `=>`: an expression, or one statement without its `;`.
    pub(super) fn arm_body(&mut self) -> Parsed<Expr> {
        let first = self.peek().span;
        self.refuse_old_statement()?;
        // A block ends the arm: what follows it begins the next one.
        if self.at("{") {
            return self.block_like();
        }
        let kind = if self.at_short() {
            self.short()?
        } else {
            let value = self.expr()?;
            match self.assignment() {
                Some(op) => StmtKind::Assign(value, op, self.expr()?),
                None => return Ok(value),
            }
        };
        let span = first.to(self.last_span());
        let block = Block {
            stmts: vec![Stmt { kind, span }],
            tail: None,
            span,
        };
        Ok(Expr {
            kind: ExprKind::Block(block),
            span,
        })
    }

    fn let_stmt(&mut self) -> Parsed<StmtKind> {
        self.bump();
        let mutable = self.eat("mut");
        let name = self.name("the variable's name")?;
        let ty = if self.eat(":") {
            Some(self.type_ref()?)
        } else {
            None
        };
        self.expect("=")?;
        let value = self.expr()?;
        self.expect(";")?;
        Ok(StmtKind::Let {
            name,
            mutable,
            ty,
            value,
        })
    }

    fn for_stmt(&mut self) -> Parsed<StmtKind> {
        self.bump();
        if self.at("(") {
            return self.query();
        }
        let name = self.name("a counter, or `(` and the components to visit")?;
        if self.at("(") || self.at("@") {
            let help = format!("write `for ({}: Entity, ..)`", name.text);
            self.problems
                .push(Diagnostic::new(name.span, "expected `in`").help(help));
            return Err(Failed);
        }
        self.expect("in")?;
        let from = self.head()?;
        if self.at("{")
            && let ExprKind::Name(text) = from.kind
        {
            let span = from.span;
            return Ok(StmtKind::Each {
                name,
                of: Name { text, span },
                body: self.block()?,
            });
        }
        let inclusive = self.eat("..=");
        if !inclusive {
            self.expect("..")?;
        }
        let to = self.head()?;
        Ok(StmtKind::For {
            name,
            from,
            to,
            inclusive,
            body: self.block()?,
        })
    }

    fn query(&mut self) -> Parsed<StmtKind> {
        self.expect("(")?;
        let mut query = Query {
            entity: None,
            with: Vec::new(),
            without: Vec::new(),
        };
        self.list(")", |p| p.query_term(&mut query))?;
        if self.at("without") {
            let span = self.peek().span;
            let message = "`without` is not a word of Rivet";
            let help = "write `!Component` inside the parentheses";
            self.problems
                .push(Diagnostic::new(span, message).help(help));
            return Err(Failed);
        }
        Ok(StmtKind::Query(query, self.block()?))
    }

    /// `!Component`, `name: Entity`, `name: mut Component` or `Component`.
    fn query_term(&mut self, query: &mut Query) -> Parsed<()> {
        if self.eat("!") {
            query.without.push(self.name("a component")?);
            return Ok(());
        }
        let first = self.name("a component, or `name: Component`")?;
        if !self.eat(":") {
            query.with.push(Binding {
                name: None,
                mutable: false,
                component: first,
            });
            return Ok(());
        }
        let mutable = self.eat("mut");
        let component = self.name("a component, or `Entity`")?;
        if component.text != "Entity" {
            query.with.push(Binding {
                name: Some(first),
                mutable,
                component,
            });
        } else if mutable {
            let message = "the entity being visited cannot change".into();
            self.report(component.span, message);
        } else if query.entity.is_some() {
            let message = "a query names its entity once".into();
            self.report(first.span, message);
        } else {
            query.entity = Some(first);
        }
        Ok(())
    }

    fn expr_entry(&mut self) -> Parsed<Entry> {
        let first = self.peek().span;
        let block_like = matches!(self.peek().text, "if" | "match" | "{");
        let value = if block_like {
            self.block_like()?
        } else {
            self.expr()?
        };
        let kind = if block_like && !self.at("}") {
            self.eat(";");
            StmtKind::Expr(value)
        } else if self.at("}") {
            return Ok(Entry::Tail(value));
        } else if let Some(op) = self.assignment() {
            let right = self.expr()?;
            self.expect(";")?;
            StmtKind::Assign(value, op, right)
        } else {
            self.expect(";")?;
            StmtKind::Expr(value)
        };
        Ok(Entry::Stmt(Box::new(Stmt {
            kind,
            span: first.to(self.last_span()),
        })))
    }

    /// Eats an assigning operator: `Some(None)` for `=`, `Some(Some(op))` for
    /// `op=`.
    fn assignment(&mut self) -> Option<Option<Binary>> {
        let op = match self.peek().text {
            "=" => None,
            "+=" => Some(Binary::Add),
            "-=" => Some(Binary::Sub),
            "*=" => Some(Binary::Mul),
            "/=" => Some(Binary::Div),
            "%=" => Some(Binary::Rem),
            "&=" => Some(Binary::BitAnd),
            "|=" => Some(Binary::BitOr),
            "^=" => Some(Binary::BitXor),
            "<<=" => Some(Binary::Shl),
            ">>=" => Some(Binary::Shr),
            _ => return None,
        };
        self.bump();
        Some(op)
    }

    /// An expression that begins a statement with `if`, `match` or `{`, and so
    /// ends at its closing brace.
    fn block_like(&mut self) -> Parsed<Expr> {
        let first = self.peek().span;
        let kind = match self.peek().text {
            "if" => self.if_expr()?,
            "match" => self.match_expr()?,
            _ => ExprKind::Block(self.block()?),
        };
        Ok(Expr {
            kind,
            span: first.to(self.last_span()),
        })
    }
}
