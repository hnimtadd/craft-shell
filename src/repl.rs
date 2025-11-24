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

        match ast {
            AST::SimpleCommand {
                name,
                args,
                redirects: _,
            } => execute_simple_command(&name, &args, state)?,
            AST::Pipeline { commands } => {
                assert!(commands.len() == 1, "Only handle 1 command right now");
                let AST::SimpleCommand {
                    name,
                    args,
                    redirects: _,
                } = commands.get(0).unwrap()
                else {
                    continue;
                };
                execute_simple_command(name, args, state)?;
            }
        }
    }
}

fn execute_simple_command(
    name: &str,
    args: &[String],
    state: &mut State,
) -> Result<(), std::io::Error> {
    if let Some(kind) = state.command_dispatcher.resolve_command(name, state) {
        // Validate
        let validation_result = match &kind {
            Kind::Builtin(cmd) => cmd.validate(args.to_vec()),
            Kind::Executable(command) => command.validate(args.to_vec()),
        };

        if let Err(err) = validation_result {
            eprintln!("{}: {}", name, err);
            return Ok(());
        }

        // Execute
        let result = match kind {
            Kind::Builtin(cmd) => cmd.execute(args.to_vec(), state),
            Kind::Executable(command) => command.execute(args.to_vec(), state),
        };

        match result {
            Ok(status_code) => state.last_exit_code = status_code,
            Err(err) => eprintln!("{}: {}", name, err),
        }
    } else {
        println!("{}: not found", name);
    }
    Ok(())
}
