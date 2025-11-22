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

    fn validate(&self, args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        if args.len() == 0 {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "echo: no arguments",
            )));
        }
        Ok(())
    }
}
