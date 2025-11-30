use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use crate::{commands::utils::find_executable_in_path, state::State};

pub mod cd_cmd;
pub mod echo_cmd;
pub mod executor;
pub mod exit_cmd;
pub mod history_cmd;
pub mod io;
pub mod pwd_cmd;
pub mod type_cmd;
pub mod utils;

// Re-export IO for convenience (currently unused, kept for future use)
#[allow(unused_imports)]
pub use io::IO;

pub trait Command {
    // return the exit code, error if any and a boolean indicate if the repl should continue
    fn execute(
        &self,
        args: Vec<String>,
        state: &mut State,
    ) -> Result<(i32, bool), Box<dyn std::error::Error>>;
    fn validate(&self, args: Vec<String>) -> Result<(), Box<dyn std::error::Error>>;
}

pub enum Kind {
    Builtin(Rc<dyn Command>),
    Executable(ExecutableCommand),
}

pub struct ExecutableCommand {
    pub path: PathBuf,
    pub file_name: String,
}

impl Command for ExecutableCommand {
    fn execute(
        &self,
        args: Vec<String>,
        _state: &mut State,
    ) -> Result<(i32, bool), Box<dyn std::error::Error>> {
        let Some(file_name) = &self.path.file_name() else {
            return Err(Box::new(std::io::Error::other("failed to get basename")));
        };
        // TODO: propagate status code to last exit code of state.
        // Note: ExecutableCommand uses execute_external in the executor for redirect support
        let mut child = std::process::Command::new(file_name).args(&args).spawn()?;
        let status = child.wait()?;
        Ok((status.code().unwrap_or(0), true))
    }
    fn validate(&self, _args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        // External executables don't need argument validation
        Ok(())
    }
}

#[derive(Clone)]
pub struct CommandDispatcher {
    command_map: HashMap<String, Rc<dyn Command>>,
}

impl CommandDispatcher {
    pub fn new() -> Self {
        let mut command_dispatcher = Self {
            command_map: HashMap::new(),
        };
        command_dispatcher.register_command(echo_cmd::NAME, Rc::new(echo_cmd::EchoCommand {}));
        command_dispatcher.register_command(exit_cmd::NAME, Rc::new(exit_cmd::ExitCommand {}));
        command_dispatcher.register_command(type_cmd::NAME, Rc::new(type_cmd::TypeCommand {}));
        command_dispatcher.register_command(pwd_cmd::NAME, Rc::new(pwd_cmd::PWDCommand {}));
        command_dispatcher.register_command(cd_cmd::NAME, Rc::new(cd_cmd::CdCommand {}));
        command_dispatcher
            .register_command(history_cmd::NAME, Rc::new(history_cmd::HistoryCommand {}));
        command_dispatcher
    }

    pub fn register_command(&mut self, name: &str, command: Rc<dyn Command>) {
        self.command_map.insert(name.to_string(), command);
    }

    pub fn resolve_command(&self, name: &str, state: &State) -> Result<Kind, std::io::Error> {
        if let Some(command) = self.command_map.get(name) {
            return Ok(Kind::Builtin(command.clone()));
        }
        let paths = find_executable_in_path(Some(name), &state.env);
        if let Some(path) = paths.first() {
            let file_name = path
                .file_name()
                .and_then(|f| f.to_str())
                .unwrap_or("")
                .to_string();
            return Ok(Kind::Executable(ExecutableCommand {
                path: path.to_path_buf(),
                file_name,
            }));
        }
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "not found",
        ));
    }

    /// Get list of all registered builtin command names (for completion)
    pub fn get_builtin_names(&self) -> Vec<String> {
        self.command_map.keys().cloned().collect()
    }
}
