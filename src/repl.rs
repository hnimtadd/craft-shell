use std::io::Write;
use std::io::{self, Error};

use crate::commands::{Command, Kind};
use crate::state::State;

pub(crate) fn run_repl(state: &mut State) -> Result<(), Error> {
    loop {
        print!("$ ");
        io::stdout().flush()?;

        // Wait for user input
        let stdin = io::stdin();
        let mut input = String::new();

        stdin.read_line(&mut input)?;
        let tokens = state.lexer.split(&input);
        if tokens.is_empty() {
            continue;
        }

        if let Some(name) = tokens.first() {
            let args_vec: Vec<String> = tokens[1..].to_vec();
            if let Some(kind) = state.command_dispatcher.resolve_command(name, state) {
                // Validate arguments first
                let validation_result = match &kind {
                    Kind::Builtin(cmd) => cmd.validate(args_vec.clone()),
                    Kind::Executable(command) => command.validate(args_vec.clone()),
                };

                if let Err(err) = validation_result {
                    eprintln!("{}: {}", name, err);
                    continue;
                }

                // Execute the command
                let result = match kind {
                    Kind::Builtin(cmd) => cmd.execute(args_vec, state),
                    Kind::Executable(command) => command.execute(args_vec, state),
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
