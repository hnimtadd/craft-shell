use crate::commands::Command;
use crate::state::State;

pub const NAME: &str = "type";

pub struct TypeCommand {}

impl Command for TypeCommand {
    fn execute(&self, args: Vec<String>, state: &mut State) {
        for arg in &args {
            let command = state.command_dispatcher.get_command(arg);
            if let Some(_command) = command {
                println!("{} is a shell builtin", arg);
            } else {
                // TODO: enhance the logs later
                println!("{}: not found", arg);
            }
        }
    }

    fn validate(&self, _args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }
}
