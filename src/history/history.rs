use std::cell::RefCell;
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Read, Write};
use std::rc::Rc;

use crate::commands::utils::open_file;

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
        let entries = if let Ok(file) =
            open_file(Self::default_path(), Some(OpenOptions::new().read(true)))
        {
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

    pub fn write<W: Write>(&self, writer: &mut W) -> Result<(), Box<dyn std::error::Error>> {
        for entry in self.inner.borrow().entries.iter() {
            writeln!(writer, "{}", entry)?;
        }
        Ok(())
    }

    pub fn read<R: Read>(&self, reader: R) -> Result<(), Box<dyn std::error::Error>> {
        let reader = BufReader::new(reader);
        for line in reader.lines() {
            if let Ok(line) = line {
                self.inner.borrow_mut().entries.push(line);
            }
        }
        Ok(())
    }

    /// Get the default history file path (with ~ that will be expanded)
    pub fn default_path() -> &'static str {
        "~/.craft-shell/history.txt"
    }

    /// Read history from a file path (expands ~ automatically)
    pub fn read_from_file(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let file = open_file(path, Some(OpenOptions::new().read(true)))?;
        self.read(file)
    }

    /// Save history to a file path (expands ~ automatically, creates directories if needed)
    pub fn save_history_to_file(
        &self,
        path: &str,
        mode: Option<&mut OpenOptions>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut file = open_file(path, mode).map_err(|err| {
            std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("could not open the file to save history: {}", err),
            )
        })?;
        self.write(&mut file)?;
        Ok(())
    }
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}
