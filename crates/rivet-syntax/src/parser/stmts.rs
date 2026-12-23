//! Statements and blocks.

use super::{Failed, Parsed, Parser};
use crate::TokenKind;
use crate::ast::{Binary, Binding, Block, Expr, ExprKind, Query, Stmt, StmtKind};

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
        ["break", "continue", "return", "despawn", "emit"].contains(&self.peek().text)
    }

    /// A statement that may also stand alone in a `match` arm, up to its end.
    fn short(&mut self) -> Parsed<StmtKind> {
        Ok(match self.bump().text {
            "break" => StmtKind::Break,
            "continue" => StmtKind::Continue,
            "despawn" => StmtKind::Despawn(self.expr()?),
            "emit" => {
                let event = self.name("the event's name")?;
                self.expect("(")?;
                StmtKind::Emit(event, self.list(")", Self::expr)?)
            }
            _ => {
                let ends = [";", ",", "}"].contains(&self.peek().text);
                StmtKind::Return(if ends { None } else { Some(self.expr()?) })
            }
        })
    }

    /// What follows `=>`: an expression, or one statement without its `;`.
    pub(super) fn arm_body(&mut self) -> Parsed<Expr> {
        let first = self.peek().span;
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
            return self.query(None);
        }
        let name = self.name("a counter, or `(` and the components to visit")?;
        if self.eat("@") {
            return self.query(Some(name));
        }
        self.expect("in")?;
        let from = self.head()?;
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

    fn query(&mut self, entity: Option<crate::ast::Name>) -> Parsed<StmtKind> {
        self.expect("(")?;
        let with = self.list(")", Self::binding)?;
        let mut without = Vec::new();
        if self.eat("without") {
            without.push(self.name("a component")?);
            while self.eat(",") {
                without.push(self.name("a component")?);
            }
        }
        Ok(StmtKind::Query(
            Query {
                entity,
                with,
                without,
            },
            self.block()?,
        ))
    }

    fn binding(&mut self) -> Parsed<Binding> {
        let first = self.name("a component, or `name: Component`")?;
        if !self.eat(":") {
            return Ok(Binding {
                name: None,
                mutable: false,
                component: first,
            });
        }
        let mutable = self.eat("mut");
        Ok(Binding {
            name: Some(first),
            mutable,
            component: self.name("a component")?,
        })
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
