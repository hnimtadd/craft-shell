use std::rc::Rc;

use rustyline::Editor;

use crate::commands::executor::Executor;
use crate::frontend::helper::CraftHelper;
use crate::parser::ast::Parser;
use crate::parser::lexer::Token;
use crate::state::State;

pub(crate) fn run_repl(mut state: State) -> Result<(), std::io::Error> {
    let exec = Executor {};
    let mut rl =
        Editor::new().map_err(|e| std::io::Error::new(std::io::ErrorKind::Interrupted, e))?;

    let command_dispatcher = Rc::new(state.command_dispatcher.clone());
    let env = Rc::new(state.env.clone());

    let helper = CraftHelper::new(command_dispatcher, env);
    rl.set_helper(Some(helper));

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
                let _ = exec.execute(&ast, &mut state);
            }
            Err(err) => {
                eprintln!("{:?}", err);
                break;
            }
        };
    }

    Ok(())
}
