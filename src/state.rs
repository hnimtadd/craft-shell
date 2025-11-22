use crate::commands::CommandDispatcher;

pub struct State {
    pub command_dispatcher: CommandDispatcher,
}

impl State {
    pub fn new(command_dispatcher: CommandDispatcher) -> Self {
        Self { command_dispatcher }
    }
}
