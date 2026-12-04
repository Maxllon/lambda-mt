use crate::token::Token;

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn keyword(word: &str) -> Option<Token> {
    Some(match word {
        "let" => Token::Let,
        "letrec" => Token::LetRec,
        "in" => Token::In,
        "if" => Token::If,
        "then" => Token::Then,
        "else" => Token::Else,
        "lif" => Token::Lif,
        "true" => Token::True,
        "false" => Token::False,
        "not" => Token::Not,
        "and" => Token::And,
        "or" => Token::Or,
        "xor" => Token::Xor,
        _ => return None,
    })
}

fn lex_ident(lexeme: &str) -> Result<Token, ()> {
    if let Some(tok) = keyword(lexeme) {
        return Ok(tok);
    }
    if let Some(digits) = lexeme.strip_prefix("nth") {
        if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
            return digits.parse::<usize>().map(Token::Nth).map_err(|_| ());
        }
    }
    Ok(Token::Ident(lexeme.to_owned()))
}

pub fn lex(src: &str) -> Result<Vec<Token>, String> {
    let bytes = src.as_bytes();
    let mut tokens = Vec::new();
    let mut skip_until = 0;
    let mut line = 1;
    let mut col = 1;

    for (i, &b) in bytes.iter().enumerate() {
        if i < skip_until {
            continue;
        }
        match b {
            b' ' | b'\t' | b'\r' => col += 1,
            b'\n' => {
                line += 1;
                col = 1;
            }
            _ if is_ident_start(b) => {
                let mut end = i + 1;
                for &next in &bytes[i + 1..] {
                    if !is_ident_continue(next) {
                        break;
                    }
                    end += 1;
                }
                let lexeme = &src[i..end];
                match lex_ident(lexeme) {
                    Ok(token) => tokens.push(token),
                    Err(()) => return Err(format!("{line}:{col}: integer literal too large")),
                }
                col += end - i;
                skip_until = end;
            }
            b'0'..=b'9' => {
                let mut end = i + 1;
                for &next in &bytes[i + 1..] {
                    if !next.is_ascii_digit() {
                        break;
                    }
                    end += 1;
                }
                tokens.push(Token::Nat(src[i..end].to_owned()));
                col += end - i;
                skip_until = end;
            }
            b'+' => {
                tokens.push(Token::Plus);
                col += 1;
            }
            b'-' => {
                tokens.push(Token::Minus);
                col += 1;
            }
            b'*' => {
                tokens.push(Token::Star);
                col += 1;
            }
            b'=' => {
                tokens.push(Token::Assign);
                if i + 1 < bytes.len() && bytes[i + 1] == b'=' {
                    skip_until = i + 2;
                    col += 2;
                } else {
                    col += 1;
                }
            }
            b'>' => {
                tokens.push(Token::Gt);
                col += 1;
            }
            b'<' => {
                tokens.push(Token::Lt);
                col += 1;
            }
            b'(' => {
                tokens.push(Token::LParen);
                col += 1;
            }
            b')' => {
                tokens.push(Token::RParen);
                col += 1;
            }
            b',' => {
                tokens.push(Token::Comma);
                col += 1;
            }
            _ => {
                let ch = src[i..].chars().next().unwrap_or('\u{fffd}');
                return Err(format!("{line}:{col}: unexpected character {ch:?}"));
            }
        }
    }

    Ok(tokens)
}
