use std::path::Path;

use crate::{commands::Command, state::State};

pub const NAME: &str = "history";
pub struct HistoryCommand {}

impl Command for HistoryCommand {
    /// current support history:
    ///  history [limit] - print last n entries from history (default is all entries)
    ///  history -r file_path: read history from file, so next arg must be a file path
    fn execute(
        &self,
        args: Vec<String>,
        state: &mut State,
    ) -> Result<i32, Box<dyn std::error::Error>> {
        // Check if the first argument is -r and if so, read history from file
        if args.first() == Some(&"-r".to_string()) {
            let file_path = args.get(1).ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing file path")
            })?;
            let contents = std::fs::read_to_string(file_path)?;
            // add entries to history
            for entry in contents.lines() {
                state.history.push(entry.to_string());
            }
            return Ok(0);
        }

        if args.first() == Some(&"-w".to_string()) {
            let file_path = args.get(1).ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing file path")
            })?;
            state.history.save(Some(Path::new(file_path)))?;
            return Ok(0);
        }

        // if not -r, print last n entries from history
        let entries = state.history.entries();
        let total = entries.len();

        let limit = if let Some(limit_str) = args.first() {
            limit_str.parse::<usize>()?.min(total)
        } else {
            total
        };

        let skip_offset = total.saturating_sub(limit);

        // get n last entries from history and print them with index
        for (idx, command) in entries.iter().skip(skip_offset).enumerate() {
            println!(" {} {}", idx + skip_offset, command);
        }
        Ok(0)
    }

    fn validate(&self, _args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }
}
