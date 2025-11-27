use std::collections::HashMap;
use std::rc::Rc;

use rustyline::completion::Completer;
use rustyline::highlight::MatchingBracketHighlighter;
use rustyline::hint::HistoryHinter;
use rustyline::validate::MatchingBracketValidator;
use rustyline::{Completer, Helper, Highlighter, Hinter, Validator};

use crate::commands::utils::find_executable_in_path;
use crate::commands::CommandDispatcher;

/// The main helper for the craft shell
/// Combines completer, hinter, validator, and highlighter
#[derive(Helper, Highlighter, Completer, Hinter, Validator)]
pub struct CraftHelper {
    #[rustyline(Completer)]
    completer: CraftCompleter,
    #[rustyline(Highlighter)]
    highlighter: MatchingBracketHighlighter,
    #[rustyline(Validator)]
    validator: MatchingBracketValidator,
    #[rustyline(Hinter)]
    hinter: HistoryHinter,
}

impl CraftHelper {
    pub fn new(
        command_dispatcher: Rc<CommandDispatcher>,
        env: Rc<HashMap<String, String>>,
    ) -> Self {
        CraftHelper {
            completer: CraftCompleter::new(command_dispatcher, env),
            highlighter: MatchingBracketHighlighter::new(),
            validator: MatchingBracketValidator::new(),
            hinter: HistoryHinter::new(),
        }
    }
}

pub struct CraftCompleter {
    command_dispatcher: Rc<CommandDispatcher>,
    env: Rc<HashMap<String, String>>,
}

impl CraftCompleter {
    pub fn new(
        command_dispatcher: Rc<CommandDispatcher>,
        env: Rc<HashMap<String, String>>,
    ) -> Self {
        CraftCompleter {
            command_dispatcher,
            env,
        }
    }
}
impl Completer for CraftCompleter {
    type Candidate = rustyline::completion::Pair;

    /// Takes the currently edited `line` with the cursor `pos`ition and
    /// returns the start position and the completion candidates for the
    /// partial word to be completed.
    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &rustyline::Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Self::Candidate>)> {
        // Get the word being completed
        let inputted = &line[..pos];

        // Search builtin commands first
        let mut candidates = self.command_dispatcher.get_builtin_names();

        // Get executables from PATH
        let executables = find_executable_in_path(None, &self.env);
        let path_candidates: Vec<String> = executables
            .iter()
            .filter_map(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .map(|s| s.to_string())
            })
            .collect();

        candidates.extend(path_candidates);

        // Filter candidates by prefix match
        let filtered = fuzzy_search(inputted, candidates);

        // Convert to Pair (display, replacement)
        let mut pairs: Vec<rustyline::completion::Pair> = filtered
            .into_iter()
            .map(|s| rustyline::completion::Pair {
                display: s.clone(),
                replacement: s + " ", // add a whitespace at the end of edited line
            })
            .collect();

        // Sort alphabetically by display name, which is path in this case
        pairs.sort_by(|a, b| a.display.cmp(&b.display));

        Ok((0, pairs))
    }
}

fn fuzzy_search(inputted: &str, candidates: Vec<String>) -> Vec<String> {
    let mut results = Vec::new();
    for candidate in candidates {
        if candidate.starts_with(inputted) {
            results.push(candidate);
        }
    }
    results
}
