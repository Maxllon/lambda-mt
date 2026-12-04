use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Var(String),
    Nat(String),
    True,
    False,
    LetFun {
        name: String,
        params: Vec<String>,
        value: Box<Expr>,
        body: Box<Expr>,
        recursive: bool,
    },
    If {
        cond: Box<Expr>,
        then_branch: Box<Expr>,
        else_branch: Box<Expr>,
        is_lazy: bool,
    },
    Tuple(Vec<Expr>),
    Nth {
        index: usize,
        tuple: Box<Expr>,
    },
    BinOp {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    Not(Box<Expr>),
    App {
        func: Box<Expr>,
        arg: Box<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Or,
    Xor,
    And,
    Add,
    Sub,
    Mul,
    Eq,
    Gt,
    Lt,
}

impl Expr {
    fn fmt_tree(&self, f: &mut fmt::Formatter<'_>, level: usize) -> fmt::Result {
        match self {
            Expr::Var(name) => {
                indent(f, level)?;
                write!(f, "var: {name}")
            }
            Expr::Nat(digits) => {
                indent(f, level)?;
                write!(f, "nat: {digits}")
            }
            Expr::True => {
                indent(f, level)?;
                f.write_str("bool: true")
            }
            Expr::False => {
                indent(f, level)?;
                f.write_str("bool: false")
            }
            Expr::LetFun {
                name,
                params,
                value,
                body,
                recursive,
            } => {
                indent(f, level)?;
                write!(
                    f,
                    "let_fun: {}",
                    if *recursive { "letrec" } else { "let" }
                )?;
                field(f, level, "name", name)?;
                newline(f)?;
                indent(f, level)?;
                f.write_str("params:")?;
                for param in params {
                    newline(f)?;
                    indent(f, level + 1)?;
                    write!(f, "param: {param}")?;
                }
                newline(f)?;
                indent(f, level)?;
                f.write_str("value:")?;
                newline(f)?;
                value.fmt_tree(f, level + 1)?;
                newline(f)?;
                indent(f, level)?;
                f.write_str("body:")?;
                newline(f)?;
                body.fmt_tree(f, level + 1)
            }
            Expr::If {
                cond,
                then_branch,
                else_branch,
                is_lazy,
            } => {
                indent(f, level)?;
                write!(f, "if: {}", if *is_lazy { "lif" } else { "if" })?;
                child(f, level, "cond", cond)?;
                child(f, level, "then", then_branch)?;
                child(f, level, "else", else_branch)
            }
            Expr::Tuple(items) => {
                indent(f, level)?;
                f.write_str("tuple:")?;
                for item in items {
                    newline(f)?;
                    indent(f, level)?;
                    f.write_str("item:")?;
                    newline(f)?;
                    item.fmt_tree(f, level + 1)?;
                }
                Ok(())
            }
            Expr::Nth { index, tuple } => {
                indent(f, level)?;
                write!(f, "nth: {index}")?;
                child(f, level, "tuple", tuple)
            }
            Expr::BinOp { op, lhs, rhs } => {
                indent(f, level)?;
                write!(f, "bin_op: {}", op.name())?;
                child(f, level, "left", lhs)?;
                child(f, level, "right", rhs)
            }
            Expr::Not(expr) => {
                indent(f, level)?;
                f.write_str("not:")?;
                child(f, level, "expr", expr)
            }
            Expr::App { func, arg } => {
                indent(f, level)?;
                f.write_str("app:")?;
                child(f, level, "func", func)?;
                child(f, level, "arg", arg)
            }
        }
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_tree(f, 0)
    }
}

impl BinOp {
    fn name(self) -> &'static str {
        match self {
            BinOp::Or => "or",
            BinOp::Xor => "xor",
            BinOp::And => "and",
            BinOp::Add => "plus",
            BinOp::Sub => "minus",
            BinOp::Mul => "mul",
            BinOp::Eq => "eq",
            BinOp::Gt => "gt",
            BinOp::Lt => "lt",
        }
    }
}

fn indent(f: &mut fmt::Formatter<'_>, level: usize) -> fmt::Result {
    for _ in 0..level {
        f.write_str("   ")?;
    }
    Ok(())
}

fn newline(f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str("\n")
}

fn field(f: &mut fmt::Formatter<'_>, level: usize, name: &str, value: &str) -> fmt::Result {
    newline(f)?;
    indent(f, level)?;
    write!(f, "{name}: {value}")
}

fn child(f: &mut fmt::Formatter<'_>, level: usize, name: &str, expr: &Expr) -> fmt::Result {
    newline(f)?;
    indent(f, level)?;
    write!(f, "{name}:")?;
    newline(f)?;
    expr.fmt_tree(f, level + 1)
}
