use std::{collections::HashMap, path::PathBuf};

use crate::{commands::CommandDispatcher, parser::lexer::ShLex};

pub struct State {
    pub command_dispatcher: CommandDispatcher,
    pub lexer: ShLex,
    pub env: HashMap<String, String>,
    pub last_exit_code: i32,
    pub curr_dir: PathBuf,
}

impl State {
    pub fn new(
        command_dispatcher: CommandDispatcher,
        lexer: ShLex,
        env: HashMap<String, String>,
        dir: PathBuf,
    ) -> Self {
        Self {
            command_dispatcher,
            lexer,
            env,
            last_exit_code: 0,
            curr_dir: dir,
        }
    }
}
