use std::cell::RefCell;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::rc::Rc;

/// Internal history storage
#[derive(Clone, Default)]
pub struct HistoryInner {
    pub entries: Vec<String>,
}

/// Shared history that can be used by both REPL and commands
/// Uses Rc<RefCell<...>> for interior mutability and shared ownership
#[derive(Clone)]
pub struct History {
    inner: Rc<RefCell<HistoryInner>>,
}

impl History {
    pub fn new() -> Self {
        let entries = if let Ok(file) = std::fs::File::open("~/craft-shell/history.txt") {
            let reader = BufReader::new(file);
            let mut lines_vec = Vec::new();
            for line_result in reader.lines() {
                if let Ok(line) = line_result {
                    lines_vec.push(line);
                }
            }
            lines_vec
        } else {
            vec![]
        };

        Self {
            inner: Rc::new(RefCell::new(HistoryInner { entries })),
        }
    }

    /// Add a new entry to history
    pub fn push(&self, entry: String) {
        self.inner.borrow_mut().entries.push(entry);
    }

    /// Get all entries (returns a clone)
    pub fn entries(&self) -> Vec<String> {
        self.inner.borrow().entries.clone()
    }

    /// Get the number of entries
    #[allow(dead_code)]
    pub fn len(&self) -> usize {
        self.inner.borrow().entries.len()
    }

    /// Check if history is empty
    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.inner.borrow().entries.is_empty()
    }

    /// Iterate over entries (returns cloned entries for safety)
    #[allow(dead_code)]
    pub fn iter(&self) -> impl Iterator<Item = String> {
        self.entries().into_iter()
    }

    /// Save history to file
    pub fn save(&self, path: Option<&Path>) -> Result<(), Box<dyn std::error::Error>> {
        let file_path = if let Some(path) = path {
            path
        } else {
            Path::new("~/craft-shell/history.txt")
        };
        let mut file = std::fs::File::create(file_path).map_err(|err| {
            std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("could not open the file to save history: {}", err),
            )
        })?;

        for entry in self.inner.borrow().entries.iter() {
            writeln!(file, "{}", entry)?;
        }
        Ok(())
    }
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}
