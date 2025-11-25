use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use crate::{
    commands::{
        cd_cmd::CdCommand, echo_cmd::EchoCommand, exit_cmd::ExitCommand, pwd_cmd::PWDCommand,
        type_cmd::TypeCommand, utils::find_executable_in_path,
    },
    state::State,
};

pub mod cd_cmd;
pub mod echo_cmd;
pub mod executor;
pub mod exit_cmd;
pub mod pwd_cmd;
pub mod type_cmd;
pub mod utils;

pub struct StdIO {
    pub stdout: Box<dyn std::io::Write>,
    #[allow(unused)]
    pub stderr: Box<dyn std::io::Write>,
}

pub trait Command {
    fn execute(
        &self,
        args: Vec<String>,
        state: &mut State,
        stdio: &mut StdIO,
    ) -> Result<i32, Box<dyn std::error::Error>>;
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
        _stdio: &mut StdIO,
    ) -> Result<i32, Box<dyn std::error::Error>> {
        let Some(file_name) = &self.path.file_name() else {
            return Err(Box::new(std::io::Error::other("failed to get basename")));
        };
        // TODO: propagate status code to last exit code of state.
        // Note: ExecutableCommand uses execute_external in the executor for redirect support
        let mut child = std::process::Command::new(file_name).args(&args).spawn()?;
        let status = child.wait()?;
        Ok(status.code().unwrap_or(0))
    }
    fn validate(&self, _args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        // External executables don't need argument validation
        Ok(())
    }
}

pub struct CommandDispatcher {
    command_map: HashMap<String, Rc<dyn Command>>,
}

impl CommandDispatcher {
    pub fn new() -> Self {
        let mut command_dispatcher = Self {
            command_map: HashMap::new(),
        };
        command_dispatcher.register_command(echo_cmd::NAME, Rc::new(EchoCommand {}));
        command_dispatcher.register_command(exit_cmd::NAME, Rc::new(ExitCommand {}));
        command_dispatcher.register_command(type_cmd::NAME, Rc::new(TypeCommand {}));
        command_dispatcher.register_command(pwd_cmd::NAME, Rc::new(PWDCommand {}));
        command_dispatcher.register_command(cd_cmd::NAME, Rc::new(CdCommand {}));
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
