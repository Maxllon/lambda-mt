use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Ident(String),
    Let,
    LetRec,
    In,
    If,
    Then,
    Else,
    Lif,
    True,
    False,
    Not,
    And,
    Or,
    Xor,
    Nth(usize),
    Nat(String),
    Plus,
    Minus,
    Star,
    Gt,
    Lt,
    Assign,
    LParen,
    RParen,
    Comma,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Ident(name) => f.write_str(name),
            Token::Let => f.write_str("let"),
            Token::LetRec => f.write_str("letrec"),
            Token::In => f.write_str("in"),
            Token::If => f.write_str("if"),
            Token::Then => f.write_str("then"),
            Token::Else => f.write_str("else"),
            Token::Lif => f.write_str("lif"),
            Token::True => f.write_str("true"),
            Token::False => f.write_str("false"),
            Token::Not => f.write_str("not"),
            Token::And => f.write_str("and"),
            Token::Or => f.write_str("or"),
            Token::Xor => f.write_str("xor"),
            Token::Nth(n) => write!(f, "nth{n}"),
            Token::Nat(n) => write!(f, "{n}"),
            Token::Plus => f.write_str("+"),
            Token::Minus => f.write_str("-"),
            Token::Star => f.write_str("*"),
            Token::Gt => f.write_str(">"),
            Token::Lt => f.write_str("<"),
            Token::Assign => f.write_str("="),
            Token::LParen => f.write_str("("),
            Token::RParen => f.write_str(")"),
            Token::Comma => f.write_str(","),
        }
    }
}

pub fn output(tokens: &[Token]) -> String {
    let mut out = String::new();
    for token in tokens {
        match token {
            Token::Ident(name) => {
                out.push_str("IDENT ");
                out.push_str(name);
            }
            Token::Let => out.push_str("LET"),
            Token::LetRec => out.push_str("LETREC"),
            Token::In => out.push_str("IN"),
            Token::If => out.push_str("IF"),
            Token::Then => out.push_str("THEN"),
            Token::Else => out.push_str("ELSE"),
            Token::Lif => out.push_str("LIF"),
            Token::True => out.push_str("TRUE"),
            Token::False => out.push_str("FALSE"),
            Token::Not => out.push_str("NOT"),
            Token::And => out.push_str("AND"),
            Token::Or => out.push_str("OR"),
            Token::Xor => out.push_str("XOR"),
            Token::Nth(n) => {
                out.push_str("NTH ");
                out.push_str(&n.to_string());
            }
            Token::Nat(digits) => {
                out.push_str("NAT ");
                out.push_str(digits);
            }
            Token::Plus => out.push_str("PLUS"),
            Token::Minus => out.push_str("MINUS"),
            Token::Star => out.push_str("STAR"),
            Token::Gt => out.push_str("GT"),
            Token::Lt => out.push_str("LT"),
            Token::Assign => out.push_str("ASSIGN"),
            Token::LParen => out.push_str("LPAREN"),
            Token::RParen => out.push_str("RPAREN"),
            Token::Comma => out.push_str("COMMA"),
        }
        out.push('\n');
    }
    out
}
