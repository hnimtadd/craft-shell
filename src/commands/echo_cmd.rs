use crate::{commands::Command, state::State};

pub const NAME: &str = "echo";

pub struct EchoCommand {}

impl Command for EchoCommand {
    fn execute(
        &self,
        args: Vec<String>,
        _state: &mut State,
    ) -> Result<(i32, bool), Box<dyn std::error::Error>> {
        println!("{}", args.join(" "));
        Ok((0, true))
    }

    fn validate(&self, _args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        // Echo accepts any number of arguments, including none
        Ok(())
    }
}
