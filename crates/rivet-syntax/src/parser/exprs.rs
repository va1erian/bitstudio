//! Expressions.

use super::{Failed, MAX_HEIGHT, MAX_PATTERNS, Parsed, Parser};
use crate::TokenKind;
use crate::ast::{Arm, Binary, Expr, ExprKind, Name, Pattern, StructInit, Unary};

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
    pub(super) fn inner(&mut self) -> Parsed<Expr> {
        self.with_structs(true, Self::expr)
    }

    fn binary(&mut self, level: usize) -> Parsed<Expr> {
        let Some(operators) = LEVELS.get(level) else {
            return self.cast();
        };
        let mut left = self.binary(level + 1)?;
        while let Some((_, op)) = operators.iter().find(|(text, _)| self.at(text)) {
            self.wrap()?;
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
            self.wrap()?;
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
        loop {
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
            self.wrap()?;
        }
    }

    /// Counts one more level around what was parsed so far.
    fn wrap(&mut self) -> Parsed<()> {
        self.height += 1;
        if self.height < MAX_HEIGHT {
            return Ok(());
        }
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
            return Ok(ExprKind::Struct(self.struct_fields(name)?));
        }
        Ok(ExprKind::Name(name.text))
    }

    fn struct_fields(&mut self, name: Name) -> Parsed<StructInit> {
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
        Ok(StructInit { name, fields })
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
        let before = self.patterns;
        let arms = self.arms();
        // The arms of a `match` that is too long are read, but not kept: all
        // later passes would recurse over them.
        let too_long = self.patterns > MAX_PATTERNS;
        self.patterns = before;
        let arms = arms?;
        Ok(if too_long {
            ExprKind::Broken
        } else {
            ExprKind::Match(Box::new(value), arms)
        })
    }

    /// The arms of a `match`, after its `{`.
    fn arms(&mut self) -> Parsed<Vec<Arm>> {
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
        Ok(arms)
    }

    /// Counts one more pattern of a `match`, which starts here, and reports the
    /// first that is too many.
    fn count_pattern(&mut self) {
        self.patterns += 1;
        if self.patterns == MAX_PATTERNS + 1 {
            let span = self.peek().span;
            self.report(
                span,
                format!(
                    "a `match` has at most {MAX_PATTERNS} patterns, \
                     counting those of the `match`es around it"
                ),
            );
        }
    }

    fn patterns(&mut self) -> Parsed<Vec<Pattern>> {
        if self.at("_") {
            self.count_pattern();
            self.bump();
            return Ok(Vec::new());
        }
        let mut patterns = Vec::new();
        loop {
            self.count_pattern();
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
