use std::{collections::HashMap, path::PathBuf};

use crate::{commands::CommandDispatcher, history::history::History, parser::lexer::ShLex};

pub struct State {
    pub command_dispatcher: CommandDispatcher,
    pub lexer: ShLex,
    pub env: HashMap<String, String>,
    pub last_exit_code: i32,
    pub curr_dir: PathBuf,
    /// Shared history - can be cloned and passed to other components
    /// while maintaining a single source of truth
    pub history: History,
}

impl State {
    pub fn new(
        command_dispatcher: CommandDispatcher,
        env: HashMap<String, String>,
        dir: PathBuf,
    ) -> Self {
        Self {
            command_dispatcher,
            lexer: ShLex::new(),
            env,
            last_exit_code: 0,
            curr_dir: dir,
            history: History::new(),
        }
    }
}
