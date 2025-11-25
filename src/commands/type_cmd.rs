use crate::commands::{Command, Kind, StdIO};
use crate::state::State;
use std::io::Write;

pub const NAME: &str = "type";

pub struct TypeCommand {}

impl Command for TypeCommand {
    fn execute(
        &self,
        args: Vec<String>,
        state: &mut State,
        stdio: &mut StdIO,
    ) -> Result<i32, Box<dyn std::error::Error>> {
        let mut not_found = false;
        for arg in &args {
            if let Some(kind) = state.command_dispatcher.resolve_command(arg, state) {
                match kind {
                    Kind::Builtin(_) => {
                        writeln!(stdio.stdout, "{} is a shell builtin", arg)?;
                    }
                    Kind::Executable(cmd) => {
                        writeln!(stdio.stdout, "{} is {}", arg, cmd.path.display())?;
                    }
                }
                continue;
            }
            writeln!(stdio.stdout, "{}: not found", arg)?;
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
