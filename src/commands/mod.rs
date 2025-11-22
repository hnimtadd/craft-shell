use std::collections::HashMap;
use std::rc::Rc;

use crate::{
    commands::{echo_cmd::EchoCommand, exit_cmd::ExitCommand, type_cmd::TypeCommand},
    state::State,
};

pub mod echo_cmd;
pub mod exit_cmd;
pub mod type_cmd;

pub trait Command {
    fn execute(
        &self,
        args: Vec<String>,
        state: &mut State,
    ) -> Result<Option<i32>, Box<dyn std::error::Error>>;
    fn validate(&self, args: Vec<String>) -> Result<(), Box<dyn std::error::Error>>;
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

    pub fn get_command(&self, name: &str) -> Option<Rc<dyn Command>> {
        self.command_map.get(name).cloned()
    }
}
