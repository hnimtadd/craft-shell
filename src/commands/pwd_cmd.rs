use crate::{commands::Command, state::State};

pub const NAME: &str = "pwd";
pub struct PWDCommand {}

impl Command for PWDCommand {
    fn execute(
        &self,
        _: Vec<String>,
        state: &mut State,
    ) -> Result<i32, Box<dyn std::error::Error>> {
        println!("{}", state.curr_dir.display());
        Ok(0)
    }

    fn validate(&self, args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        if !args.is_empty() {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "pwd: too many arguments",
            )));
        }
        Ok(())
    }
}
