#[path = "../ast.rs"]
mod ast;
#[path = "../compile.rs"]
mod compile;
#[path = "../lambda.rs"]
mod lambda;
#[path = "../lexer.rs"]
mod lexer;
#[path = "../parser.rs"]
mod parser;
#[path = "../token.rs"]
#[allow(dead_code)]
mod token;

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

    let result = lexer::lex(&source)
        .and_then(|tokens| parser::parse(&tokens))
        .map(|expr| compile::compile(&expr));

    match result {
        Ok(term) => {
            println!("{term}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
