use std::io::Write;
use std::io::{self};

use crate::commands::executor::Executor;
use crate::parser::ast::Parser;
use crate::parser::lexer::Token;
use crate::state::State;

pub(crate) fn run_repl(state: &mut State) -> Result<(), std::io::Error> {
    let exec = Executor {};
    loop {
        print!("$ ");
        io::stdout().flush()?;

        // Wait for user input
        let stdin = io::stdin();
        let mut input = String::new();

        stdin.read_line(&mut input)?;
        let tokens: Vec<Token> = state.lexer.split(&input);
        if tokens.is_empty() {
            continue;
        }
        // println!("{:?}", tokens);
        let mut parser = Parser::new(tokens);
        let ast = match parser.parse() {
            Ok(ast) => ast,
            Err(e) => {
                eprintln!("Parse error: {}", e);
                continue;
            }
        };
        // println!("{:?}", ast);
        let _ = exec.execute(&ast, state);
    }
}
