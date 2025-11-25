use std::{
    fs::{self, File},
    os::unix::fs::PermissionsExt,
    path::Path,
};

use crate::state::State;

pub fn find_executable_in_path(filename: &str, state: &State) -> Option<std::path::PathBuf> {
    let paths = state.env.get("PATH")?;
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

pub fn new_file(path: &Path) -> Result<std::fs::File, std::io::Error> {
    // Depending on the platform, File::create function may fail if the full directory path does not exist.
    // Create all parent folder first.
    // Get the parent directory path
    let parent_dir = Path::new(path).parent().unwrap();

    // Create the parent directories if they don't exist
    fs::create_dir_all(parent_dir)?;

    File::create(path)
        .map_err(|e| std::io::Error::new(e.kind(), format!("{}: {}", path.display(), e)))
}
