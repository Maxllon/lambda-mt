#[path = "../lambda.rs"]
mod lambda;
#[path = "../reduce.rs"]
mod reduce;

use lambda::Term;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("error: usage: {} <file>", args[0]);
        return ExitCode::FAILURE;
    }

    let source = match std::fs::read_to_string(&args[1]) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::FAILURE;
        }
    };

    match parse(&source) {
        Ok(term) => println!("{}", reduce::normalize(&term)),
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}

fn parse(source: &str) -> Result<Term, String> {
    let source = source.replace('(', " ( ").replace(')', " ) ");
    let tokens: Vec<_> = source.split_whitespace().collect();
    let mut position = 0;
    let term = parse_term(&tokens, &mut position)?;

    if position != tokens.len() {
        return Err("unexpected tokens after term".to_owned());
    }
    Ok(term)
}

fn parse_term(tokens: &[&str], position: &mut usize) -> Result<Term, String> {
    expect(tokens, position, "(")?;
    let kind = take(tokens, position)?;
    let term = match kind {
        "var" => {
            let index = take(tokens, position)?
                .parse::<usize>()
                .map_err(|_| "expected variable index".to_owned())?;
            Term::Var(index)
        }
        "abs" => Term::Abs(Box::new(parse_term(tokens, position)?)),
        "app" => Term::App(
            Box::new(parse_term(tokens, position)?),
            Box::new(parse_term(tokens, position)?),
        ),
        _ => return Err(format!("unknown term constructor: {kind}")),
    };
    expect(tokens, position, ")")?;
    Ok(term)
}

fn take<'a>(tokens: &'a [&str], position: &mut usize) -> Result<&'a str, String> {
    let token = tokens
        .get(*position)
        .copied()
        .ok_or_else(|| "unexpected end of term".to_owned())?;
    *position += 1;
    Ok(token)
}

fn expect(tokens: &[&str], position: &mut usize, expected: &str) -> Result<(), String> {
    let actual = take(tokens, position)?;
    if actual == expected {
        Ok(())
    } else {
        Err(format!("expected {expected}, found {actual}"))
    }
}
