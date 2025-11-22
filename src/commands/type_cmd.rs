use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::commands::Command;
use crate::state::State;

pub const NAME: &str = "type";

pub struct TypeCommand {}

fn file_exists_in_directory(directory_path: &Path, filename: &str) -> bool {
    let mut full_path = PathBuf::from(directory_path);
    full_path.push(filename);
    full_path.exists()
}

impl Command for TypeCommand {
    fn execute(&self, args: Vec<String>, state: &mut State) {
        for arg in &args {
            let command = state.command_dispatcher.get_command(arg);
            if let Some(_command) = command {
                println!("{} is a shell builtin", arg);
                return;
            }
            if let Some(paths) = state.env.get("PATH") {
                for path in paths.split(":") {
                    if file_exists_in_directory(Path::new(path), arg) {
                        match fs::read_dir(path) {
                            Ok(entries) => {
                                for entry in entries {
                                    match entry {
                                        Ok(dir_entry) => {
                                            let entry_path = dir_entry.path();
                                            if *entry_path.file_name().unwrap() == **arg {
                                                match dir_entry.metadata() {
                                                    Ok(metadata) => {
                                                        if metadata.permissions().mode() & 0o111
                                                            != 0
                                                        {
                                                            println!(
                                                                "{} is {}",
                                                                arg,
                                                                entry_path.display()
                                                            );
                                                            return;
                                                        }
                                                    }
                                                    _ => continue,
                                                }
                                            }
                                        }
                                        _ => continue,
                                    }
                                }
                            }
                            _ => continue,
                        }
                    }
                }
            };
            println!("{}: not found", arg);
        }
    }

    fn validate(&self, _args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }
}
