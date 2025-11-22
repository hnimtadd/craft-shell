use crate::commands::{Command, Kind};
use crate::state::State;

pub const NAME: &str = "type";

pub struct TypeCommand {}

impl Command for TypeCommand {
    fn execute(
        &self,
        args: Vec<String>,
        state: &mut State,
    ) -> Result<i32, Box<dyn std::error::Error>> {
        let mut not_found = false;
        for arg in &args {
            if let Some(kind) = state.command_dispatcher.resolve_command(arg, state) {
                match kind {
                    Kind::Builtin(_) => {
                        println!("{} is a shell builtin", arg);
                    }
                    Kind::Executable(cmd) => {
                        println!("{} is {}", arg, cmd.path.display());
                    }
                }
                continue;
            }
            println!("{}: not found", arg);
            not_found = true;
        }
        match not_found {
            true => Ok(1),
            false => Ok(0),
        }
    }

    fn validate(&self, _args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }
}
