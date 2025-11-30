use std::rc::Rc;

use rustyline::config::Configurer;
use rustyline::error::ReadlineError;
use rustyline::{Config, Editor};

use crate::commands::executor::Executor;
use crate::frontend::helper::CraftHelper;
use crate::history::history::History;
use crate::parser::ast::Parser;
use crate::parser::lexer::Token;
use crate::state::State;

pub(crate) fn run_repl(mut state: State) -> Result<(), std::io::Error> {
    let exec = Executor {};
    let mut conf_builder = Config::builder();
    conf_builder.set_completion_type(rustyline::CompletionType::List);
    conf_builder.set_auto_add_history(true);
    let mut rl = Editor::with_config(conf_builder.build())
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Interrupted, e))?;

    let command_dispatcher = Rc::new(state.command_dispatcher.clone());
    let env = Rc::new(state.env.clone());
    // Clone the history - since it uses Rc<RefCell<...>> internally,
    // this shares the same underlying data with state.history
    let history = state.history.clone();

    let helper = CraftHelper::new(command_dispatcher, env, history);
    rl.set_helper(Some(helper));

    loop {
        let readline = rl.readline("$ ");
        match readline {
            Ok(input) => {
                let tokens: Vec<Token> = state.lexer.split(&input);
                if tokens.is_empty() {
                    continue;
                }
                state.history.push(input);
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
                if !exec.execute(&ast, &mut state) {
                    break;
                };
            }
            Err(ReadlineError::Interrupted) => {
                // Ctrl-C: cancel current line, continue loop
                // Print newline to move to next line
                continue;
            }
            Err(ReadlineError::Eof) => {
                // Ctrl-D: exit the shell
                println!("exit");
                break;
            }
            Err(err) => {
                // Other errors: print and exit
                eprintln!("Error: {:?}", err);
                break;
            }
        };
    }

    let _ = state
        .history
        .save_history_to_file(&History::default_path(), None)
        .map_err(|err| {
            std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("could not save history to file, {}", err),
            )
        })?;

    Ok(())
}
