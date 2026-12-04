use crate::ast::{BinOp, Expr};
use crate::token::Token;

pub fn parse(tokens: &[Token]) -> Result<Expr, String> {
    let mut parser = Parser { tokens, pos: 0 };
    let expr = parser.parse_expr()?;
    if let Some(token) = parser.peek() {
        return Err(parser.error(format!("unexpected token {token}")));
    }
    Ok(expr)
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&'a Token> {
        self.tokens.get(self.pos)
    }

    fn bump(&mut self) -> Option<&'a Token> {
        let token = self.tokens.get(self.pos);
        if token.is_some() {
            self.pos += 1;
        }
        token
    }

    fn error(&self, message: impl Into<String>) -> String {
        format!("{} at token {}", message.into(), self.pos)
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Some(Token::Let) => self.parse_let(false),
            Some(Token::LetRec) => self.parse_let(true),
            Some(Token::If) => self.parse_if(false),
            Some(Token::Lif) => self.parse_if(true),
            _ => self.parse_or(),
        }
    }

    fn parse_or(&mut self) -> Result<Expr, String> {
        let mut lhs = self.parse_xor()?;
        while matches!(self.peek(), Some(Token::Or)) {
            self.bump();
            let rhs = self.parse_xor()?;
            lhs = Expr::BinOp {
                op: BinOp::Or,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_xor(&mut self) -> Result<Expr, String> {
        let mut lhs = self.parse_and()?;
        while matches!(self.peek(), Some(Token::Xor)) {
            self.bump();
            let rhs = self.parse_and()?;
            lhs = Expr::BinOp {
                op: BinOp::Xor,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut lhs = self.parse_not()?;
        while matches!(self.peek(), Some(Token::And)) {
            self.bump();
            let rhs = self.parse_not()?;
            lhs = Expr::BinOp {
                op: BinOp::And,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_not(&mut self) -> Result<Expr, String> {
        if matches!(self.peek(), Some(Token::Not)) {
            self.bump();
            let expr = self.parse_not()?;
            Ok(Expr::Not(Box::new(expr)))
        } else {
            self.parse_cmp()
        }
    }

    fn parse_let(&mut self, recursive: bool) -> Result<Expr, String> {
        self.bump();
        let name = self.expect_ident()?;
        let mut params = Vec::new();

        if matches!(self.peek(), Some(Token::LParen)) {
            self.bump();
            if matches!(self.peek(), Some(Token::RParen)) {
                return Err(self.error("expected parameter name, found ')'"));
            }
            loop {
                params.push(self.expect_ident()?);
                if self.eat_comma() {
                    continue;
                }
                break;
            }
            self.expect_rparen()?;
        }

        self.expect_assign()?;
        let value = self.parse_expr()?;
        self.expect_in()?;
        let body = self.parse_expr()?;

        Ok(Expr::LetFun {
            name,
            params,
            value: Box::new(value),
            body: Box::new(body),
            recursive,
        })
    }

    fn parse_if(&mut self, is_lazy: bool) -> Result<Expr, String> {
        self.bump();
        let cond = self.parse_expr()?;
        self.expect_then()?;
        let then_branch = self.parse_expr()?;
        self.expect_else()?;
        let else_branch = self.parse_expr()?;

        Ok(Expr::If {
            cond: Box::new(cond),
            then_branch: Box::new(then_branch),
            else_branch: Box::new(else_branch),
            is_lazy,
        })
    }

    fn parse_cmp(&mut self) -> Result<Expr, String> {
        let mut lhs = self.parse_add()?;
        loop {
            let op = match self.peek() {
                Some(Token::Assign) => BinOp::Eq,
                Some(Token::Gt) => BinOp::Gt,
                Some(Token::Lt) => BinOp::Lt,
                _ => break,
            };
            self.bump();
            let rhs = self.parse_add()?;
            lhs = Expr::BinOp {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_add(&mut self) -> Result<Expr, String> {
        let mut lhs = self.parse_mul()?;
        loop {
            let op = match self.peek() {
                Some(Token::Plus) => BinOp::Add,
                Some(Token::Minus) => BinOp::Sub,
                _ => break,
            };
            self.bump();
            let rhs = self.parse_mul()?;
            lhs = Expr::BinOp {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_mul(&mut self) -> Result<Expr, String> {
        let mut lhs = self.parse_app()?;
        while matches!(self.peek(), Some(Token::Star)) {
            self.bump();
            let rhs = self.parse_app()?;
            lhs = Expr::BinOp {
                op: BinOp::Mul,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_app(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_atom()?;
        while self.starts_atom() {
            let arg = self.parse_atom()?;
            expr = Expr::App {
                func: Box::new(expr),
                arg: Box::new(arg),
            };
        }
        Ok(expr)
    }

    fn parse_atom(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Some(Token::Nat(digits)) => {
                let digits = digits.clone();
                self.bump();
                Ok(Expr::Nat(digits))
            }
            Some(Token::True) => {
                self.bump();
                Ok(Expr::True)
            }
            Some(Token::False) => {
                self.bump();
                Ok(Expr::False)
            }
            Some(Token::Ident(name)) => {
                let name = name.clone();
                self.bump();
                Ok(Expr::Var(name))
            }
            Some(Token::Nth(index)) => {
                let index = *index;
                self.bump();
                let tuple = self.parse_atom()?;
                Ok(Expr::Nth {
                    index,
                    tuple: Box::new(tuple),
                })
            }
            Some(Token::LParen) => self.parse_paren(),
            Some(token) => Err(self.error(format!("expected expression, found {token}"))),
            None => Err(self.error("expected expression, found end of input")),
        }
    }

    fn parse_paren(&mut self) -> Result<Expr, String> {
        self.bump();
        let first = self.parse_expr()?;
        if !self.eat_comma() {
            self.expect_rparen()?;
            return Ok(first);
        }

        let mut items = vec![first];
        loop {
            items.push(self.parse_expr()?);
            if self.eat_comma() {
                continue;
            }
            break;
        }
        self.expect_rparen()?;
        Ok(Expr::Tuple(items))
    }

    fn starts_atom(&self) -> bool {
        matches!(
            self.peek(),
            Some(
                Token::Nat(_)
                    | Token::True
                    | Token::False
                    | Token::Ident(_)
                    | Token::Nth(_)
                    | Token::LParen
            )
        )
    }

    fn eat_comma(&mut self) -> bool {
        if matches!(self.peek(), Some(Token::Comma)) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn expect_ident(&mut self) -> Result<String, String> {
        match self.bump() {
            Some(Token::Ident(name)) => Ok(name.clone()),
            Some(token) => Err(self.error(format!("expected identifier, found {token}"))),
            None => Err(self.error("expected identifier, found end of input")),
        }
    }

    fn expect_assign(&mut self) -> Result<(), String> {
        match self.bump() {
            Some(Token::Assign) => Ok(()),
            Some(token) => Err(self.error(format!("expected '=', found {token}"))),
            None => Err(self.error("expected '=', found end of input")),
        }
    }

    fn expect_in(&mut self) -> Result<(), String> {
        match self.bump() {
            Some(Token::In) => Ok(()),
            Some(token) => Err(self.error(format!("expected 'in', found {token}"))),
            None => Err(self.error("expected 'in', found end of input")),
        }
    }

    fn expect_then(&mut self) -> Result<(), String> {
        match self.bump() {
            Some(Token::Then) => Ok(()),
            Some(token) => Err(self.error(format!("expected 'then', found {token}"))),
            None => Err(self.error("expected 'then', found end of input")),
        }
    }

    fn expect_else(&mut self) -> Result<(), String> {
        match self.bump() {
            Some(Token::Else) => Ok(()),
            Some(token) => Err(self.error(format!("expected 'else', found {token}"))),
            None => Err(self.error("expected 'else', found end of input")),
        }
    }

    fn expect_rparen(&mut self) -> Result<(), String> {
        match self.bump() {
            Some(Token::RParen) => Ok(()),
            Some(token) => Err(self.error(format!("expected ')', found {token}"))),
            None => Err(self.error("expected ')', found end of input")),
        }
    }
}
