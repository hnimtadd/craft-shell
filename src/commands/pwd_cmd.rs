use crate::{
    commands::{Command, StdIO},
    state::State,
};
use std::io::Write;

pub const NAME: &str = "pwd";
pub struct PWDCommand {}

impl Command for PWDCommand {
    fn execute(
        &self,
        _: Vec<String>,
        state: &mut State,
        stdio: &mut StdIO,
    ) -> Result<i32, Box<dyn std::error::Error>> {
        writeln!(stdio.stdout, "{}", state.curr_dir.display())?;
        Ok(0)
    }

    fn validate(&self, args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        if !args.is_empty() {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "too many arguments",
            )));
        }
        Ok(())
    }
}
