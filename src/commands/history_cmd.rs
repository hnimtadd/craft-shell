use crate::{commands::Command, state::State};
pub const NAME: &str = "history";
pub struct HistoryCommand {}

impl Command for HistoryCommand {
    fn execute(
        &self,
        _args: Vec<String>,
        state: &mut State,
    ) -> Result<i32, Box<dyn std::error::Error>> {
        for (idx, command) in state.history.iter().enumerate() {
            println!(" {} {}", idx, command);
        }
        Ok(0)
    }

    fn validate(&self, _args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        Ok(())
    }
}

pub fn load_history() -> Vec<String> {
    vec![]
}
