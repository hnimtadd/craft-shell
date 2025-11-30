use std::{
    fs::{self, File, OpenOptions},
    os::unix::fs::PermissionsExt,
    path::Path,
};

use std::collections::HashMap;

// Find an executable in the PATH environment variable
// if filename is None, return all executables in the PATH
pub fn find_executable_in_path(
    filename: Option<&str>,
    env: &HashMap<String, String>,
) -> Vec<std::path::PathBuf> {
    let Some(paths) = env.get("PATH") else {
        return vec![];
    };

    let mut executables = Vec::new();
    for path_str in paths.split(':') {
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
            if filename.is_some() && entry_filename != filename.unwrap() {
                continue;
            };

            // Check if it's executable
            if is_executable(&entry_path) {
                executables.push(entry_path);
            }
        }
    }
    executables
}

/// Check if a file is executable (has execute permission)
fn is_executable(path: &Path) -> bool {
    fs::metadata(path)
        .map(|m| m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[allow(unused)]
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

// open file with expanded path support, work-around as File::open doesn't support ~ expansion
pub fn open_file(
    path: &str,
    mode: Option<&mut OpenOptions>,
) -> Result<std::fs::File, std::io::Error> {
    let path = if path.starts_with("~") {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
        path.replace("~", &home)
    } else {
        path.to_string()
    };

    // ensure parent directory exists
    let path_buf = Path::new(&path);
    let parent_dir = path_buf.parent().unwrap();
    fs::create_dir_all(parent_dir)?;

    mode.unwrap_or(OpenOptions::new().truncate(true).write(true).create(true))
        .open(path_buf)
        .map_err(|e| std::io::Error::new(e.kind(), format!("{}: {}", path, e)))
}
