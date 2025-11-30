use std::fs::OpenOptions;

use crate::{commands::Command, state::State};

pub const NAME: &str = "history";
pub struct HistoryCommand {}

impl Command for HistoryCommand {
    /// current support history:
    ///  history [limit] - print last n entries from history (default is all entries)
    ///  history -r file_path: read history from file, so next arg must be a file path
    ///  history -w file_path: write history to file
    ///  history -a file_path: append history to file
    fn execute(
        &self,
        args: Vec<String>,
        state: &mut State,
    ) -> Result<(i32, bool), Box<dyn std::error::Error>> {
        // Check if the first argument is -r and if so, read history from file
        if args.first() == Some(&"-r".to_string()) {
            let file_path = args.get(1).ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing file path")
            })?;
            state.history.read_from_file(file_path)?;
            return Ok((0, true));
        }

        if args.first() == Some(&"-w".to_string()) {
            let file_path = args.get(1).ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing file path")
            })?;
            state.history.save_history_to_file(file_path, None)?;
            return Ok((0, true));
        }

        if args.first() == Some(&"-a".to_string()) {
            let file_path = args.get(1).ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing file path")
            })?;
            // append to file
            state.history.save_history_to_file(
                file_path,
                Some(OpenOptions::new().append(true).create(true).write(true)),
            )?;
            return Ok((0, true));
        };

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
        Ok((0, true))
    }

    fn validate(&self, _args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }
}
