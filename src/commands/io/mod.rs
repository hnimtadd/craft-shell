// IO module - currently unused as we use fork+dup2 for redirection
// Kept for potential future use

use std::{fs::File, os::unix::io::FromRawFd};

#[allow(dead_code)]
pub struct IO {
    pub stdout: File,
    pub stderr: File,
    pub stdin: File,
}

#[allow(dead_code)]
impl IO {
    /// Create an IO struct with default stdin/stdout/stderr
    /// Note: This creates File handles from raw fds - be careful not to
    /// close these as they're the actual stdin/stdout/stderr
    pub fn default() -> Self {
        unsafe {
            Self {
                stdin: File::from_raw_fd(0),
                stdout: File::from_raw_fd(1),
                stderr: File::from_raw_fd(2),
            }
        }
    }
}
