use crate::{commands::Command, state::State};
pub const NAME: &str = "history";
pub struct HistoryCommand {}

impl Command for HistoryCommand {
    fn execute(
        &self,
        _args: Vec<String>,
        _state: &mut State,
    ) -> Result<i32, Box<dyn std::error::Error>> {
        panic!("Not implemented")
    }

    fn validate(&self, _args: Vec<String>) -> Result<(), Box<dyn std::error::Error>> {
        panic!("Not implemented")
    }
}
