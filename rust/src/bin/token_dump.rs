#[path = "../lexer.rs"]
mod lexer;
#[path = "../token.rs"]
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

    match lexer::lex(&source) {
        Ok(tokens) => {
            print!("{}", token::output(&tokens));
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
