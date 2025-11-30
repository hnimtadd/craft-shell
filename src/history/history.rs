use std::cell::RefCell;
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Read, Write};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::commands::utils::open_file;

/// A single history entry with metadata
#[derive(Clone, Debug)]
pub struct HistoryEntry {
    /// Unique ID for this entry
    pub id: u64,
    /// Unix timestamp when the command was executed
    pub timestamp: u64,
    /// The command string
    pub command: String,
}

impl HistoryEntry {
    pub fn new(id: u64, command: String) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        Self {
            id,
            timestamp,
            command,
        }
    }

    /// Parse a history entry from file format: "id:timestamp:command"
    pub fn from_line(line: &str) -> Option<Self> {
        let parts: Vec<&str> = line.splitn(3, ':').collect();
        if parts.len() == 3 {
            let id = parts[0].parse().ok()?;
            let timestamp = parts[1].parse().ok()?;
            let command = parts[2].to_string();
            Some(Self {
                id,
                timestamp,
                command,
            })
        } else {
            // Fallback for plain text history (backwards compatibility)
            None
        }
    }

    /// Format entry for file storage: "id:timestamp:command"
    pub fn to_line(&self) -> String {
        format!("{}:{}:{}", self.id, self.timestamp, self.command)
    }
}

/// Internal history storage
#[derive(Clone, Default)]
pub struct HistoryInner {
    pub entries: Vec<HistoryEntry>,
    /// Next ID to assign
    pub next_id: u64,
    /// ID of the last entry that was appended to file (for history -a)
    pub last_appended_id: u64,
}

/// Shared history that can be used by both REPL and commands
/// Uses Rc<RefCell<...>> for interior mutability and shared ownership
#[derive(Clone)]
pub struct History {
    inner: Rc<RefCell<HistoryInner>>,
}

impl History {
    pub fn new() -> Self {
        let mut entries = Vec::new();
        let mut next_id = 1u64;

        if let Ok(file) = open_file(Self::default_path(), Some(OpenOptions::new().read(true))) {
            let reader = BufReader::new(file);
            for line_result in reader.lines() {
                if let Ok(line) = line_result {
                    if let Some(entry) = HistoryEntry::from_line(&line) {
                        next_id = next_id.max(entry.id + 1);
                        entries.push(entry);
                    } else if !line.is_empty() {
                        // Plain text format (backwards compatibility)
                        entries.push(HistoryEntry::new(next_id, line));
                        next_id += 1;
                    }
                }
            }
        }

        // Set last_appended_id to the last entry's ID since these are already in file
        let last_appended_id = entries.last().map(|e| e.id).unwrap_or(0);

        Self {
            inner: Rc::new(RefCell::new(HistoryInner {
                entries,
                next_id,
                last_appended_id,
            })),
        }
    }

    /// Add a new entry to history
    pub fn push(&self, command: String) {
        let mut inner = self.inner.borrow_mut();
        let entry = HistoryEntry::new(inner.next_id, command);
        inner.next_id += 1;
        inner.entries.push(entry);
    }

    /// Get all command strings (returns a clone)
    pub fn entries(&self) -> Vec<String> {
        self.inner
            .borrow()
            .entries
            .iter()
            .map(|e| e.command.clone())
            .collect()
    }

    /// Get all entries with metadata
    #[allow(dead_code)]
    pub fn entries_with_metadata(&self) -> Vec<HistoryEntry> {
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

    /// Iterate over command strings
    #[allow(dead_code)]
    pub fn iter(&self) -> impl Iterator<Item = String> {
        self.entries().into_iter()
    }

    /// Write all entries to a writer (with metadata format)
    pub fn write<W: Write>(&self, writer: &mut W) -> Result<(), Box<dyn std::error::Error>> {
        for entry in self.inner.borrow().entries.iter() {
            writeln!(writer, "{}", entry.to_line())?;
        }
        Ok(())
    }

    /// Read entries from a reader
    pub fn read<R: Read>(&self, reader: R) -> Result<(), Box<dyn std::error::Error>> {
        let reader = BufReader::new(reader);
        let mut inner = self.inner.borrow_mut();

        for line in reader.lines() {
            if let Ok(line) = line {
                if let Some(entry) = HistoryEntry::from_line(&line) {
                    inner.next_id = inner.next_id.max(entry.id + 1);
                    inner.entries.push(entry);
                } else if !line.is_empty() {
                    // Plain text format
                    let entry = HistoryEntry::new(inner.next_id, line);
                    inner.next_id += 1;
                    inner.entries.push(entry);
                }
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

    /// Append only NEW entries (since last append) to the history file
    /// Uses entry IDs to track which entries have been appended
    pub fn append_new_entries(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let mut inner = self.inner.borrow_mut();
        let last_id = inner.last_appended_id;

        // Find entries with ID > last_appended_id
        let new_entries: Vec<_> = inner.entries.iter().filter(|e| e.id > last_id).collect();

        // If no new entries, nothing to do
        if new_entries.is_empty() {
            return Ok(());
        }

        // Open file in append mode
        let mut file = open_file(path, Some(OpenOptions::new().append(true).create(true)))
            .map_err(|err| {
                std::io::Error::new(
                    std::io::ErrorKind::Other,
                    format!("could not open the file to append history: {}", err),
                )
            })?;

        // Write only new entries
        let mut max_id = last_id;
        for entry in new_entries {
            writeln!(file, "{}", entry.to_line())?;
            max_id = max_id.max(entry.id);
        }

        // Update the last appended ID
        inner.last_appended_id = max_id;

        Ok(())
    }
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}
