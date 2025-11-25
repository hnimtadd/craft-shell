use crate::{
    commands::{Command, StdIO},
    state::State,
};

pub const NAME: &str = "exit";
pub struct ExitCommand {}

impl Command for ExitCommand {
    fn execute(
        &self,
        args: Vec<String>,
        _state: &mut State,
        _stdio: &mut StdIO,
    ) -> Result<i32, Box<dyn std::error::Error>> {
        let code: i32 = args
            .first()
            .unwrap_or(&"0".to_string())
            .parse()
            .unwrap_or(0);
        std::process::exit(code)
    }

    fn validate(&self, args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        if args.len() > 1 {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "too many arguments",
            )));
        }
        if args
            .first()
            .unwrap_or(&"0".to_string())
            .parse::<i32>()
            .is_err()
        {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "invalid argument",
            )));
        }
        Ok(())
    }
}
