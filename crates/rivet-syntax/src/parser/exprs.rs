//! Expressions.

use super::{Failed, Parsed, Parser};
use crate::TokenKind;
use crate::ast::{Arm, Binary, ComponentInit, Expr, ExprKind, Name, Pattern, Unary};

/// Binary operators from loosest to tightest; one row per level.
const LEVELS: &[&[(&str, Binary)]] = &[
    &[("||", Binary::Or)],
    &[("&&", Binary::And)],
    &[
        ("==", Binary::Eq),
        ("!=", Binary::Ne),
        ("<", Binary::Lt),
        ("<=", Binary::Le),
        (">", Binary::Gt),
        (">=", Binary::Ge),
    ],
    &[("|", Binary::BitOr)],
    &[("^", Binary::BitXor)],
    &[("&", Binary::BitAnd)],
    &[("<<", Binary::Shl), (">>", Binary::Shr)],
    &[("+", Binary::Add), ("-", Binary::Sub)],
    &[("*", Binary::Mul), ("/", Binary::Div), ("%", Binary::Rem)],
];

/// How many operators of one level may follow each other: such a chain is a
/// tree as deep as it is long.
const MAX_CHAIN: usize = 200;

/// The level of the comparisons, which do not chain.
const COMPARISONS: usize = 2;

impl Parser<'_> {
    pub(super) fn expr(&mut self) -> Parsed<Expr> {
        self.nested(|p| p.binary(0))
    }

    /// An expression in the head of a statement, where `{` opens the body.
    pub(super) fn head(&mut self) -> Parsed<Expr> {
        self.with_structs(false, Self::expr)
    }

    /// An expression inside brackets, where `{` cannot open a body.
    fn inner(&mut self) -> Parsed<Expr> {
        self.with_structs(true, Self::expr)
    }

    fn binary(&mut self, level: usize) -> Parsed<Expr> {
        let Some(operators) = LEVELS.get(level) else {
            return self.cast();
        };
        let mut left = self.binary(level + 1)?;
        let mut links = 0;
        while let Some((_, op)) = operators.iter().find(|(text, _)| self.at(text)) {
            links += 1;
            if links > MAX_CHAIN {
                return self.too_long();
            }
            self.bump();
            let right = self.binary(level + 1)?;
            let span = left.span.to(right.span);
            left = Expr {
                kind: ExprKind::Binary(*op, Box::new(left), Box::new(right)),
                span,
            };
            if level == COMPARISONS && operators.iter().any(|(text, _)| self.at(text)) {
                let span = self.peek().span;
                self.report(span, "comparisons do not chain; join them with `&&`".into());
                return Err(Failed);
            }
        }
        Ok(left)
    }

    fn cast(&mut self) -> Parsed<Expr> {
        let mut value = self.unary()?;
        while self.eat("as") {
            let ty = self.type_ref()?;
            let span = value.span.to(self.last_span());
            value = Expr {
                kind: ExprKind::Cast(Box::new(value), ty),
                span,
            };
        }
        Ok(value)
    }

    fn unary(&mut self) -> Parsed<Expr> {
        let first = self.peek().span;
        let op = match self.peek().text {
            "-" => Unary::Neg,
            "!" => Unary::Not,
            _ => return self.postfix(),
        };
        self.bump();
        let operand = self.nested(Self::unary)?;
        let span = first.to(operand.span);
        Ok(Expr {
            kind: ExprKind::Unary(op, Box::new(operand)),
            span,
        })
    }

    fn postfix(&mut self) -> Parsed<Expr> {
        let mut value = self.primary()?;
        for _ in 0..MAX_CHAIN {
            let start = value.span;
            let kind = if self.eat("[") {
                let index = self.inner()?;
                self.expect("]")?;
                ExprKind::Index(Box::new(value), Box::new(index))
            } else if self.eat(".") {
                let name = self.name("a field or a method")?;
                if self.eat("(") {
                    ExprKind::Method(Box::new(value), name, self.list(")", Self::inner)?)
                } else {
                    ExprKind::Field(Box::new(value), name)
                }
            } else {
                return Ok(value);
            };
            value = Expr {
                kind,
                span: start.to(self.last_span()),
            };
        }
        self.too_long()
    }

    fn too_long<T>(&mut self) -> Parsed<T> {
        let span = self.peek().span;
        self.report(
            span,
            "this expression is too long; split it with `let`".into(),
        );
        Err(Failed)
    }

    fn primary(&mut self) -> Parsed<Expr> {
        let token = self.peek();
        let kind = match token.kind {
            TokenKind::Int => self.int()?,
            TokenKind::Fix => self.fix()?,
            TokenKind::Str => ExprKind::Str(self.string("a string")?.text),
            TokenKind::Ident => self.named()?,
            _ => match token.text {
                "true" | "false" => ExprKind::Bool(self.bump().text == "true"),
                "none" => {
                    self.bump();
                    ExprKind::None
                }
                "(" => {
                    self.bump();
                    let inner = self.inner()?;
                    self.expect(")")?;
                    inner.kind
                }
                "[" => self.array()?,
                "spawn" => {
                    self.bump();
                    self.expect("(")?;
                    ExprKind::Spawn(self.list(")", Self::component_init)?)
                }
                "if" => self.if_expr()?,
                "match" => self.match_expr()?,
                "{" => ExprKind::Block(self.block()?),
                _ => return self.fail("a value"),
            },
        };
        Ok(Expr {
            kind,
            span: token.span.to(self.last_span()),
        })
    }

    fn int(&mut self) -> Parsed<ExprKind> {
        let token = self.bump();
        let digits = token.text.replace('_', "");
        let value = if let Some(hex) = digits.strip_prefix("0x") {
            i64::from_str_radix(hex, 16)
        } else if let Some(bits) = digits.strip_prefix("0b") {
            i64::from_str_radix(bits, 2)
        } else {
            digits.parse()
        };
        match value {
            Ok(value) if value <= i64::from(u32::MAX) => Ok(ExprKind::Int(value)),
            _ => {
                self.report(
                    token.span,
                    format!("`{}` is not a 32-bit number", token.text),
                );
                Err(Failed)
            }
        }
    }

    fn fix(&mut self) -> Parsed<ExprKind> {
        let token = self.bump();
        match token.text.replace('_', "").parse::<f64>() {
            Ok(value) if value < 32768.0 => Ok(ExprKind::Fix((value * 65536.0).round() as i32)),
            _ => {
                self.report(
                    token.span,
                    format!("`{}` is not a number below 32768", token.text),
                );
                Err(Failed)
            }
        }
    }

    fn named(&mut self) -> Parsed<ExprKind> {
        let name = self.name("a name")?;
        if self.eat("::") {
            let member = self.name("a name")?;
            if self.eat("(") {
                return Ok(ExprKind::PathCall(
                    name,
                    member,
                    self.list(")", Self::inner)?,
                ));
            }
            return Ok(ExprKind::Path(name, member));
        }
        if self.eat("(") {
            return Ok(ExprKind::Call(name, self.list(")", Self::inner)?));
        }
        if self.structs && self.at("{") {
            return Ok(ExprKind::Struct(self.component_fields(name)?));
        }
        Ok(ExprKind::Name(name.text))
    }

    fn array(&mut self) -> Parsed<ExprKind> {
        self.expect("[")?;
        if self.eat("]") {
            return Ok(ExprKind::Array(Vec::new()));
        }
        let first = self.inner()?;
        if self.eat(";") {
            let count = self.inner()?;
            self.expect("]")?;
            return Ok(ExprKind::Repeat(Box::new(first), Box::new(count)));
        }
        let mut values = vec![first];
        if self.eat(",") {
            values.extend(self.list("]", Self::inner)?);
        } else {
            self.expect("]")?;
        }
        Ok(ExprKind::Array(values))
    }

    fn component_init(&mut self) -> Parsed<ComponentInit> {
        let component = self.name("a component")?;
        if self.at("{") {
            return self.component_fields(component);
        }
        Ok(ComponentInit {
            component,
            fields: Vec::new(),
        })
    }

    fn component_fields(&mut self, component: Name) -> Parsed<ComponentInit> {
        self.expect("{")?;
        let fields = self.list("}", |p| {
            let name = p.name("a field's name")?;
            if p.eat(":") {
                return Ok((name, p.inner()?));
            }
            // `Pos { x, y }` takes the variables of the same name.
            let value = Expr {
                kind: ExprKind::Name(name.text.clone()),
                span: name.span,
            };
            Ok((name, value))
        })?;
        Ok(ComponentInit { component, fields })
    }

    pub(super) fn if_expr(&mut self) -> Parsed<ExprKind> {
        self.expect("if")?;
        let condition = self.head()?;
        let then = self.block()?;
        let mut other = None;
        if self.eat("else") {
            let first = self.peek().span;
            let kind = if self.at("if") {
                self.nested(Self::if_expr)?
            } else {
                ExprKind::Block(self.block()?)
            };
            other = Some(Box::new(Expr {
                kind,
                span: first.to(self.last_span()),
            }));
        }
        Ok(ExprKind::If(Box::new(condition), then, other))
    }

    pub(super) fn match_expr(&mut self) -> Parsed<ExprKind> {
        self.expect("match")?;
        let value = self.head()?;
        self.expect("{")?;
        let mut arms = Vec::new();
        while !self.eat("}") {
            let patterns = self.patterns()?;
            self.expect("=>")?;
            let block = self.at("{");
            let body = self.with_structs(true, Self::arm_body)?;
            arms.push(Arm { patterns, body });
            if !self.eat(",") && !block && !self.at("}") {
                return self.fail("`,`");
            }
        }
        Ok(ExprKind::Match(Box::new(value), arms))
    }

    fn patterns(&mut self) -> Parsed<Vec<Pattern>> {
        if self.eat("_") {
            return Ok(Vec::new());
        }
        let mut patterns = Vec::new();
        loop {
            let from = self.with_structs(false, Self::unary)?;
            let to = if self.eat("..=") {
                Some(self.unary()?)
            } else {
                None
            };
            patterns.push(Pattern { from, to });
            if !self.eat("|") {
                return Ok(patterns);
            }
        }
    }
}
