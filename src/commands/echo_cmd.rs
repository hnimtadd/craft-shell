use crate::{
    commands::{Command, StdIO},
    state::State,
};
use std::io::Write;

pub const NAME: &str = "echo";

pub struct EchoCommand {}

impl Command for EchoCommand {
    fn execute(
        &self,
        args: Vec<String>,
        _state: &mut State,
        stdio: &mut StdIO,
    ) -> Result<i32, Box<dyn std::error::Error>> {
        writeln!(stdio.stdout, "{}", args.join(" "))?;
        Ok(0)
    }

    fn validate(&self, _args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        // Echo accepts any number of arguments, including none
        Ok(())
    }
}
