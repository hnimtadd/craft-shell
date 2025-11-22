use std::io::Write;
use std::io::{self, Error};

use crate::state::State;

pub(crate) fn run_repl(state: &mut State) -> Result<(), Error> {
    loop {
        print!("$ ");
        io::stdout().flush()?;

        // Wait for user input
        let stdin = io::stdin();
        let mut input = String::new();

        stdin.read_line(&mut input)?;
        let cmd = input.trim();
        let mut args = cmd.split(' ');

        if let Some(name) = args.next() {
            let args_vec: Vec<String> = args.map(|s| s.to_string()).collect();

            // Get command (returns Rc, no borrow of state)
            if let Some(command) = state.command_dispatcher.get_command(name) {
                // Validate
                if let Err(err) = command.validate(args_vec.clone()) {
                    println!("{}", err);
                    continue;
                }

                // Execute - now we can pass &mut state because command is an owned Rc
                match command.execute(args_vec, state) {
                    Ok(Some(status_code)) => {
                        std::process::exit(status_code);
                    }
                    Err(err) => {
                        println!("{}: failed to execute, got: {}", name, err);
                    }
                    _ => continue,
                };
            } else {
                println!("{}: command not found", name);
            }
        }
    }
}
