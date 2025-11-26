use rustyline::completion::FilenameCompleter;
use rustyline::highlight::{Highlighter, MatchingBracketHighlighter};
use rustyline::hint::HistoryHinter;
use rustyline::validate::MatchingBracketValidator;
use rustyline::{Completer, Helper, Hinter, Validator};

/// The main helper for the craft shell
/// Combines completer, hinter, validator, and highlighter
#[derive(Helper, Completer, Hinter, Validator)]
pub struct CraftCompleter {
    #[rustyline(Completer)]
    completer: FilenameCompleter,
    highlighter: MatchingBracketHighlighter,
    #[rustyline(Validator)]
    validator: MatchingBracketValidator,
    #[rustyline(Hinter)]
    hinter: HistoryHinter,
}

impl CraftCompleter {
    pub fn new() -> Self {
        CraftCompleter {
            completer: FilenameCompleter::new(),
            highlighter: MatchingBracketHighlighter::new(),
            validator: MatchingBracketValidator::new(),
            hinter: HistoryHinter::new(),
        }
    }
}

impl Default for CraftCompleter {
    fn default() -> Self {
        Self::new()
    }
}

// Implement Highlighter manually to customize highlighting behavior
impl Highlighter for CraftCompleter {
    fn highlight<'l>(&self, line: &'l str, pos: usize) -> std::borrow::Cow<'l, str> {
        // TODO: Add custom syntax highlighting here
        // For now, delegate to the bracket highlighter
        self.highlighter.highlight(line, pos)
    }

    fn highlight_char(&self, line: &str, pos: usize, kind: rustyline::highlight::CmdKind) -> bool {
        // Delegate to the bracket highlighter
        self.highlighter.highlight_char(line, pos, kind)
    }
}
