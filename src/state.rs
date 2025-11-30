use std::{collections::HashMap, path::PathBuf};

use crate::{
    commands::{history_cmd, CommandDispatcher},
    parser::lexer::ShLex,
};

pub struct State {
    pub command_dispatcher: CommandDispatcher,
    pub lexer: ShLex,
    pub env: HashMap<String, String>,
    pub last_exit_code: i32,
    pub curr_dir: PathBuf,
    pub history: Vec<String>,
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
            history: history_cmd::load_history(),
        }
    }
}
