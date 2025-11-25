use std::path::PathBuf;

use crate::{
    commands::{Command, StdIO},
    state::State,
};

pub const NAME: &str = "cd";

pub struct CdCommand {}

impl Command for CdCommand {
    fn execute(
        &self,
        args: Vec<String>,
        state: &mut State,
        _stdio: &mut StdIO,
    ) -> Result<i32, Box<dyn std::error::Error>> {
        let target_dir = if let Some(arg) = args.first() {
            arg.as_str()
        } else if let Some(home) = state.env.get("HOME") {
            home.as_str()
        } else {
            "/"
        };

        let new_dir = if target_dir.starts_with('/') {
            // Absolute path
            PathBuf::from(target_dir)
        } else if target_dir.starts_with('~') {
            // Handle ~ expansion
            if let Some(home) = state.env.get("HOME") {
                let parts: Vec<&str> = target_dir.split('/').collect();
                let remaining_path = parts.iter().skip(1).copied().collect::<Vec<_>>().join("/");
                PathBuf::from(home).join(remaining_path)
            } else {
                return Err(Box::new(std::io::Error::other(
                    "~ expansion failed: HOME environment variable not set",
                )));
            }
        } else {
            // Relative path
            state.curr_dir.join(target_dir)
        };

        if !new_dir.exists() {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("{}: No such file or directory", target_dir),
            )));
        }

        if !new_dir.is_dir() {
            return Err(Box::new(std::io::Error::other(format!(
                "{}: Not a directory",
                target_dir
            ))));
        }

        state.curr_dir = new_dir.canonicalize()?;
        Ok(0)
    }

    fn validate(&self, args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        // Cd accepts at most 1 argument
        if args.len() > 1 {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "too many arguments",
            )));
        }
        Ok(())
    }
}
