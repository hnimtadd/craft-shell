use crate::{commands::Command, state::State};

pub const NAME: &str = "echo";

pub struct EchoCommand {}

impl Command for EchoCommand {
    fn execute(
        &self,
        args: Vec<String>,
        _state: &mut State,
    ) -> Result<Option<i32>, Box<dyn std::error::Error>> {
        println!("{}", args.join(" "));
        Ok(None)
    }

    fn validate(&self, _args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        // Echo accepts any number of arguments, including none
        Ok(())
    }
}
