use std::collections::HashMap;

use crate::commands::CommandDispatcher;

pub struct State {
    pub command_dispatcher: CommandDispatcher,
    pub env: HashMap<String, String>,
}

impl State {
    pub fn new(command_dispatcher: CommandDispatcher, env: HashMap<String, String>) -> Self {
        Self {
            command_dispatcher,
            env,
        }
    }
}
