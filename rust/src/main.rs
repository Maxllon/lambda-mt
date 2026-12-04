#![allow(dead_code)]

mod ast;
mod compile;
mod decode;
mod lambda;
mod lexer;
mod parser;
mod reduce;
mod token;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("error: usage: {} <file> <type>", args[0]);
        return ExitCode::FAILURE;
    }

    match run(&args[1], &args[2]) {
        Ok(value) => {
            println!("{value}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(file: &str, ty: &str) -> Result<String, String> {
    let source = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let tokens = lexer::lex(&source)?;
    let expr = parser::parse(&tokens)?;
    let term = compile::compile(&expr);
    let normal = reduce::normalize(&term);
    decode::decode(&normal, ty)
}
