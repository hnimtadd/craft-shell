use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use crate::{
    commands::{
        echo_cmd::EchoCommand, exit_cmd::ExitCommand, type_cmd::TypeCommand,
        utils::find_executable_in_path,
    },
    state::State,
};

pub mod echo_cmd;
pub mod exit_cmd;
pub mod type_cmd;
pub mod utils;

pub trait Command {
    fn execute(
        &self,
        args: Vec<String>,
        state: &mut State,
    ) -> Result<Option<i32>, Box<dyn std::error::Error>>;
    fn validate(&self, args: Vec<String>) -> Result<(), Box<dyn std::error::Error>>;
}

pub enum Kind {
    Builtin(Rc<dyn Command>),
    Executable(ExecutableCommand),
}

pub struct ExecutableCommand {
    pub path: PathBuf,
}

impl Command for ExecutableCommand {
    fn execute(
        &self,
        args: Vec<String>,
        _state: &mut State,
    ) -> Result<Option<i32>, Box<dyn std::error::Error>> {
        let Some(file_name) = &self.path.file_name() else {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::Other,
                "failed to get basename",
            )));
        };
        // TODO: propagate status code to last exit code of state.
        let mut child = std::process::Command::new(file_name).args(&args).spawn()?;
        child.wait()?;
        Ok(None)
    }
    fn validate(&self, _args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        // External executables don't need argument validation
        Ok(())
    }
}

pub struct CommandDispatcher {
    command_map: HashMap<String, Rc<dyn Command>>,
}

pub const ECHO_COMMAND: &str = echo_cmd::NAME;
pub const EXIT_COMMAND: &str = exit_cmd::NAME;
pub const TYPE_COMMAND: &str = type_cmd::NAME;

impl CommandDispatcher {
    pub fn new() -> Self {
        let mut command_dispatcher = Self {
            command_map: HashMap::new(),
        };
        command_dispatcher.register_command(ECHO_COMMAND, Rc::new(EchoCommand {}));
        command_dispatcher.register_command(EXIT_COMMAND, Rc::new(ExitCommand {}));
        command_dispatcher.register_command(TYPE_COMMAND, Rc::new(TypeCommand {}));
        command_dispatcher
    }

    pub fn register_command(&mut self, name: &str, command: Rc<dyn Command>) {
        self.command_map.insert(name.to_string(), command);
    }

    pub fn resolve_command(&self, name: &str, state: &State) -> Option<Kind> {
        if let Some(command) = self.command_map.get(name) {
            return Some(Kind::Builtin(command.clone()));
        }
        if let Some(path) = find_executable_in_path(name, state) {
            return Some(Kind::Executable(ExecutableCommand { path }));
        }
        None
    }
}
