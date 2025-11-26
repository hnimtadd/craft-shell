use rustyline::Editor;

use crate::commands::executor::Executor;
use crate::frontend::completion::CraftCompleter;
use crate::parser::ast::Parser;
use crate::parser::lexer::Token;
use crate::state::State;

pub(crate) fn run_repl(state: &mut State) -> Result<(), std::io::Error> {
    let exec = Executor {};
    let mut rl =
        Editor::new().map_err(|e| std::io::Error::new(std::io::ErrorKind::Interrupted, e))?;
    let completer = CraftCompleter::new();
    rl.set_helper(Some(completer));

    loop {
        let readline = rl.readline("$ ");
        match readline {
            Ok(input) => {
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
            Err(err) => {
                eprintln!("{:?}", err);
                break;
            }
        };
    }
    return Ok(());
}
