mod commands;
mod repl;
mod state;

use crate::commands::CommandDispatcher;
use repl::run_repl;
use state::State;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let command_dispatcher = CommandDispatcher::new();
    let mut state = State::new(command_dispatcher);
    run_repl(&mut state)?;
    Ok(())
}
