mod commands;
mod frontend;
mod history;
mod parser;
mod repl;
mod state;

use std::collections::HashMap;
use std::env;

use crate::commands::CommandDispatcher;
use repl::run_repl;
use state::State;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let command_dispatcher = CommandDispatcher::new();
    let env_vars = env::vars().collect::<HashMap<String, String>>();
    let curr_dir = env::current_dir()?;

    let state = State::new(command_dispatcher, env_vars, curr_dir);
    run_repl(state)?;
    Ok(())
}
