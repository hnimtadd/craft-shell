use crate::commands::{Command, Kind};
use crate::state::State;

pub const NAME: &str = "type";

pub struct TypeCommand {}

impl Command for TypeCommand {
    fn execute(
        &self,
        args: Vec<String>,
        state: &mut State,
    ) -> Result<Option<i32>, Box<dyn std::error::Error>> {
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
        }
        Ok(None)
    }

    fn validate(&self, _args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }
}
