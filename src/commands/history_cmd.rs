use crate::{commands::Command, state::State};
pub const NAME: &str = "history";
pub struct HistoryCommand {}

impl Command for HistoryCommand {
    fn execute(
        &self,
        args: Vec<String>,
        state: &mut State,
    ) -> Result<i32, Box<dyn std::error::Error>> {
        let limit = if let Some(limit) = args.first() {
            // underline implementation from iter take take care case history
            // is shorter than this limit, so we don't have to get the min one.
            limit.parse::<usize>()?
        } else {
            state.history.len()
        };

        let skip_offset = state.history.len() - limit;

        // get n last entries from history and print then with index
        for (idx, command) in state.history.iter().skip(skip_offset).enumerate() {
            println!(" {} {}", idx + skip_offset, command);
        }
        Ok(0)
    }

    fn validate(&self, args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        if args.is_empty() {
            return Ok(());
        }
        if args.len() != 1 {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "too many arguments",
            )));
        };
        let arg = args.first().unwrap();
        let _ = arg.parse::<usize>().map_err(|err| {
            return std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("invalid input, {}", err),
            );
        })?;
        return Ok(());
    }
}

pub fn load_history() -> Vec<String> {
    vec![]
}
