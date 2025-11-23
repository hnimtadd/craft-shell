use std::io::Write;
use std::io::{self};

use crate::commands::{Command, Kind};
use crate::parser::ast::{Parser, AST};
use crate::parser::lexer::Token;
use crate::state::State;

pub(crate) fn run_repl(state: &mut State) -> Result<(), std::io::Error> {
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
        let mut parser = Parser::new(tokens);
        let ast = match parser.parse() {
            Ok(ast) => ast,
            Err(e) => {
                eprintln!("Parse error: {}", e);
                continue;
            }
        };

        match ast {
            AST::SimpleCommand {
                name,
                args,
                redirects: _,
            } => {
                // Convert tokens to strings for command execution

                if let Some(kind) = state.command_dispatcher.resolve_command(&name, state) {
                    // Validate arguments first
                    let validation_result = match &kind {
                        Kind::Builtin(cmd) => cmd.validate(args.clone()),
                        Kind::Executable(command) => command.validate(args.clone()),
                    };

                    if let Err(err) = validation_result {
                        eprintln!("{}: {}", name, err);
                        continue;
                    }

                    // Execute the command
                    let result = match kind {
                        Kind::Builtin(cmd) => cmd.execute(args, state),
                        Kind::Executable(command) => command.execute(args, state),
                    };

                    match result {
                        Ok(status_code) => state.last_exit_code = status_code,
                        Err(err) => {
                            eprintln!("{}: {}", name, err);
                        }
                    }
                    continue;
                }
                println!("{}: not found", name);
            }
            AST::Pipeline { commands } => {
                assert!(commands.len() == 1);
                let AST::SimpleCommand {
                    name,
                    args,
                    redirects: _,
                } = commands.get(0).unwrap()
                else {
                    continue;
                };
                // Convert tokens to strings for command execution

                if let Some(kind) = state.command_dispatcher.resolve_command(&name, state) {
                    // Validate arguments first
                    let validation_result = match &kind {
                        Kind::Builtin(cmd) => cmd.validate(args.clone()),
                        Kind::Executable(command) => command.validate(args.clone()),
                    };

                    if let Err(err) = validation_result {
                        eprintln!("{}: {}", name, err);
                        continue;
                    }

                    // Execute the command
                    let result = match kind {
                        Kind::Builtin(cmd) => cmd.execute(args.clone(), state),
                        Kind::Executable(command) => command.execute(args.clone(), state),
                    };

                    match result {
                        Ok(status_code) => state.last_exit_code = status_code,
                        Err(err) => {
                            eprintln!("{}: {}", name, err);
                        }
                    }
                    continue;
                }
                println!("{}: not found", name);
            }
        }
    }
}
