use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Term {
    Var(usize),
    Abs(Box<Term>),
    App(Box<Term>, Box<Term>),
}

impl fmt::Display for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Term::Var(index) => write!(f, "i{index}"),
            Term::Abs(body) => {
                f.write_str("λ.")?;
                write!(f, "{body}")
            }
            Term::App(func, arg) => {
                match &**func {
                    Term::Abs(_) => write!(f, "({func})")?,
                    _ => write!(f, "{func}")?,
                }
                f.write_str(" ")?;
                match &**arg {
                    Term::Var(_) => write!(f, "{arg}"),
                    _ => write!(f, "({arg})"),
                }
            }
        }
    }
}
