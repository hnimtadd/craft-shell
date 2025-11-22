use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::commands::Command;
use crate::state::State;

pub const NAME: &str = "type";

pub struct TypeCommand {}

impl Command for TypeCommand {
    fn execute(
        &self,
        args: Vec<String>,
        state: &mut State,
    ) -> Result<Option<i32>, Box<dyn std::error::Error>> {
        let paths = if let Some(paths) = state.env.get("PATH") {
            paths
        } else {
            ""
        };
        for arg in &args {
            if state.command_dispatcher.get_command(arg).is_some() {
                println!("{} is a shell builtin", arg);
                continue;
            };
            if let Some(file_path) = find_executable_in_path(arg, paths) {
                println!("{} is {}", arg, file_path.display());
                continue;
            }
            println!("{}: not found", arg);
        }
        Ok(None)
    }

    fn validate(&self, _args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }
}

fn find_executable_in_path(filename: &str, paths: &str) -> Option<std::path::PathBuf> {
    for path_str in paths.split(":") {
        let path = Path::new(path_str);

        // Try to read directory entries
        let entries = fs::read_dir(path).ok()?;
        for entry in entries.flatten() {
            let entry_path = entry.path();

            // Check if filename matches
            let Some(entry_filename) = entry_path.file_name() else {
                continue;
            };
            if entry_filename != filename {
                continue;
            };

            // Check if it's executable
            if is_executable(&entry_path) {
                return Some(entry_path);
            }
        }
    }
    None
}

/// Check if a file is executable (has execute permission)
fn is_executable(path: &Path) -> bool {
    fs::metadata(path)
        .map(|m| m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}
