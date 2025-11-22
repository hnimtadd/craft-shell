use std::{fs, os::unix::fs::PermissionsExt, path::Path};

use crate::state::State;

pub fn find_executable_in_path(filename: &str, state: &State) -> Option<std::path::PathBuf> {
    let Some(paths) = state.env.get("PATH") else {
        return None;
    };
    for path_str in paths.split(":") {
        let path = Path::new(path_str);

        // Try to read directory entries - skip if directory doesn't exist
        let Ok(entries) = fs::read_dir(path) else {
            continue;
        };
        for entry in entries.flatten() {
            let entry_path = entry.path();

            // Check if filename matches
            let Some(entry_filename) = entry_path.file_name() else {
                continue;
            };
            if entry_filename != filename {
                continue;
            };

            // Check if it's executable
            if is_executable(&entry_path) {
                return Some(entry_path);
            }
        }
    }
    None
}

/// Check if a file is executable (has execute permission)
fn is_executable(path: &Path) -> bool {
    fs::metadata(path)
        .map(|m| m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}
