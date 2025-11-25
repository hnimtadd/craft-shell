use std::fs::{File, OpenOptions};
use std::path::Path;
use std::process::Stdio;

use crate::commands::utils::new_file;
use crate::{
    commands::{Command, Kind, StdIO},
    parser::ast::{Redirect, RedirectKind, AST},
    state::State,
};

pub struct Executor;

impl Executor {
    pub fn execute(&self, ast: &AST, state: &mut State) -> Result<i32, Box<dyn std::error::Error>> {
        match ast {
            AST::Pipeline { commands } => {
                for cmd_node in commands {
                    if let AST::SimpleCommand {
                        name,
                        args,
                        redirects,
                    } = cmd_node
                    {
                        if let Some(kind) = state.command_dispatcher.resolve_command(name, state) {
                            // Validate
                            let validation_result = match &kind {
                                Kind::Builtin(cmd) => cmd.validate(args.to_vec()),
                                Kind::Executable(command) => command.validate(args.to_vec()),
                            };

                            if let Err(err) = validation_result {
                                eprintln!("{}: {}", name, err);
                                return Ok(0);
                            }

                            // Execute
                            let result = match kind {
                                Kind::Builtin(builtin) => {
                                    self.execute_builtin(builtin, args.to_vec(), state, redirects)
                                }
                                Kind::Executable(exec) => {
                                    self.execute_external(&exec.path, args, redirects, state)
                                }
                            };

                            match result {
                                Ok(status_code) => state.last_exit_code = status_code,
                                Err(err) => eprintln!("{}: {}", name, err),
                            }
                        }
                    }
                }
                Ok(state.last_exit_code)
            }
            AST::SimpleCommand {
                name: _,
                args: _,
                redirects: _,
            } => {
                panic!("Not implemented");
            }
        }
    }

    pub fn execute_builtin(
        &self,
        builtin: std::rc::Rc<dyn Command>,
        args: Vec<String>,
        state: &mut State,
        redirects: &[Redirect],
    ) -> Result<i32, Box<dyn std::error::Error>> {
        // Prepare StdIO based on redirects
        let mut stdio = self.prepare_redirects(redirects)?;

        // Execute builtin with the prepared stdio
        let result = builtin.execute(args, state, &mut stdio);
        stdio.stdout.flush()?;
        stdio.stderr.flush()?;
        result
    }

    /// Prepare StdIO struct with appropriate writers based on redirects
    /// Redirects are applied left-to-right, last one wins for each fd
    fn prepare_redirects(
        &self,
        redirects: &[Redirect],
    ) -> Result<StdIO, Box<dyn std::error::Error>> {
        // Default: stdout and stderr go to real stdout/stderr
        let mut stdout: Box<dyn std::io::Write> = Box::new(std::io::stdout());
        let mut stderr: Box<dyn std::io::Write> = Box::new(std::io::stderr());

        // Apply redirects in order (left-to-right)
        // Each redirect for the same fd replaces the previous one
        for redirect in redirects {
            match redirect.kind {
                RedirectKind::Input => {
                    // Input redirects don't affect stdout/stderr
                    // (Could add stdin support if needed)
                    continue;
                }
                RedirectKind::Output => {
                    let file = new_file(Path::new(&redirect.target))?;

                    match redirect.fd {
                        1 => stdout = Box::new(file),
                        2 => stderr = Box::new(file),
                        _ => {
                            return Err(Box::new(std::io::Error::new(
                                std::io::ErrorKind::Unsupported,
                                format!("Output redirect for fd {} not supported", redirect.fd),
                            )));
                        }
                    }
                }
                RedirectKind::Append => {
                    let file = OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(&redirect.target)
                        .map_err(|e| {
                            std::io::Error::new(e.kind(), format!("{}: {}", redirect.target, e))
                        })?;

                    match redirect.fd {
                        1 => stdout = Box::new(file),
                        2 => stderr = Box::new(file),
                        _ => {
                            return Err(Box::new(std::io::Error::new(
                                std::io::ErrorKind::Unsupported,
                                format!("Append redirect for fd {} not supported", redirect.fd),
                            )));
                        }
                    }
                }
            }
        }

        Ok(StdIO { stdout, stderr })
    }

    /// Execute external command with redirects
    /// Follows BASH/POSIX behavior: processes redirects left-to-right,
    /// last redirect for each fd wins, but all files are opened/truncated
    fn execute_external(
        &self,
        executable_path: &Path,
        args: &[String],
        redirects: &[Redirect],
        _state: &State,
    ) -> Result<i32, Box<dyn std::error::Error>> {
        let mut cmd = std::process::Command::new(executable_path);
        cmd.args(args);

        // Process redirects in order (left-to-right)
        // Each redirect for the same fd replaces the previous one
        for redirect in redirects {
            match redirect.kind {
                RedirectKind::Input => {
                    // Open file for reading
                    let file = File::open(&redirect.target).map_err(|e| {
                        std::io::Error::new(e.kind(), format!("{}: {}", redirect.target, e))
                    })?;

                    match redirect.fd {
                        0 => {
                            cmd.stdin(Stdio::from(file));
                        }
                        _ => {
                            return Err(Box::new(std::io::Error::new(
                                std::io::ErrorKind::Unsupported,
                                format!("Input redirect for fd {} not supported", redirect.fd),
                            )));
                        }
                    }
                }
                RedirectKind::Output => {
                    // Open file for writing (truncate)
                    let file = File::create(&redirect.target).map_err(|e| {
                        std::io::Error::new(e.kind(), format!("{}: {}", redirect.target, e))
                    })?;

                    match redirect.fd {
                        1 => {
                            cmd.stdout(Stdio::from(file));
                        }
                        2 => {
                            cmd.stderr(Stdio::from(file));
                        }
                        _ => {
                            return Err(Box::new(std::io::Error::new(
                                std::io::ErrorKind::Unsupported,
                                format!("Output redirect for fd {} not supported", redirect.fd),
                            )));
                        }
                    }
                }
                RedirectKind::Append => {
                    // Open file for appending
                    let file = OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(&redirect.target)
                        .map_err(|e| {
                            std::io::Error::new(e.kind(), format!("{}: {}", redirect.target, e))
                        })?;

                    match redirect.fd {
                        1 => {
                            cmd.stdout(Stdio::from(file));
                        }
                        2 => {
                            cmd.stderr(Stdio::from(file));
                        }
                        _ => {
                            return Err(Box::new(std::io::Error::new(
                                std::io::ErrorKind::Unsupported,
                                format!("Append redirect for fd {} not supported", redirect.fd),
                            )));
                        }
                    }
                }
            }
        }

        // Execute and wait
        let mut child = cmd.spawn()?;
        let status = child.wait()?;
        Ok(status.code().unwrap_or(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::CommandDispatcher;
    use std::collections::HashMap;
    use std::env;
    use std::fs;
    use std::io::Write;
    use tempfile::TempDir;

    fn create_test_state() -> State {
        State::new(
            CommandDispatcher::new(),
            HashMap::new(),
            env::current_dir().unwrap(),
        )
    }

    #[test]
    fn test_single_output_redirect() {
        let temp_dir = TempDir::new().unwrap();
        let output_file = temp_dir.path().join("output.txt");

        let executor = Executor;
        let redirects = vec![Redirect {
            fd: 1,
            kind: RedirectKind::Output,
            target: output_file.to_str().unwrap().to_string(),
        }];

        // Execute: echo "hello world"
        let result = executor.execute_external(
            Path::new("/bin/echo"),
            &["hello".to_string(), "world".to_string()],
            &redirects,
            &create_test_state(),
        );

        assert!(result.is_ok());
        let content = fs::read_to_string(&output_file).unwrap();
        assert_eq!(content.trim(), "hello world");
    }

    #[test]
    fn test_multiple_redirects_same_fd_last_wins() {
        // This tests BASH/POSIX behavior: cmd 1>abc 1>def
        // Expected: abc is truncated (0 bytes), def contains output
        let temp_dir = TempDir::new().unwrap();
        let file_abc = temp_dir.path().join("abc.txt");
        let file_def = temp_dir.path().join("def.txt");

        let executor = Executor;
        let redirects = vec![
            Redirect {
                fd: 1,
                kind: RedirectKind::Output,
                target: file_abc.to_str().unwrap().to_string(),
            },
            Redirect {
                fd: 1,
                kind: RedirectKind::Output,
                target: file_def.to_str().unwrap().to_string(),
            },
        ];

        // Execute: echo "test output"
        let result = executor.execute_external(
            Path::new("/bin/echo"),
            &["test".to_string(), "output".to_string()],
            &redirects,
            &create_test_state(),
        );

        assert!(result.is_ok());

        // Check that abc is created but empty (truncated)
        assert!(file_abc.exists());
        let abc_size = fs::metadata(&file_abc).unwrap().len();
        assert_eq!(abc_size, 0, "First file should be truncated to 0 bytes");

        // Check that def contains the output
        let def_content = fs::read_to_string(&file_def).unwrap();
        assert_eq!(def_content.trim(), "test output");
    }

    #[test]
    fn test_input_redirect() {
        let temp_dir = TempDir::new().unwrap();
        let input_file = temp_dir.path().join("input.txt");
        let output_file = temp_dir.path().join("output.txt");

        // Create input file with content
        let mut file = fs::File::create(&input_file).unwrap();
        writeln!(file, "line1\nline2\nline3").unwrap();

        let executor = Executor;
        let redirects = vec![
            Redirect {
                fd: 0,
                kind: RedirectKind::Input,
                target: input_file.to_str().unwrap().to_string(),
            },
            Redirect {
                fd: 1,
                kind: RedirectKind::Output,
                target: output_file.to_str().unwrap().to_string(),
            },
        ];

        // Execute: cat (reads from stdin, writes to stdout)
        let result =
            executor.execute_external(Path::new("/bin/cat"), &[], &redirects, &create_test_state());

        assert!(result.is_ok());
        let content = fs::read_to_string(&output_file).unwrap();
        assert_eq!(content.trim(), "line1\nline2\nline3");
    }

    #[test]
    fn test_append_redirect() {
        let temp_dir = TempDir::new().unwrap();
        let output_file = temp_dir.path().join("output.txt");

        // Pre-populate file
        let mut file = fs::File::create(&output_file).unwrap();
        writeln!(file, "existing content").unwrap();
        drop(file);

        let executor = Executor;
        let redirects = vec![Redirect {
            fd: 1,
            kind: RedirectKind::Append,
            target: output_file.to_str().unwrap().to_string(),
        }];

        // Execute: echo "appended"
        let result = executor.execute_external(
            Path::new("/bin/echo"),
            &["appended".to_string()],
            &redirects,
            &create_test_state(),
        );

        assert!(result.is_ok());
        let content = fs::read_to_string(&output_file).unwrap();
        assert!(content.contains("existing content"));
        assert!(content.contains("appended"));
    }

    #[test]
    fn test_stderr_redirect() {
        let temp_dir = TempDir::new().unwrap();
        let error_file = temp_dir.path().join("errors.txt");

        let executor = Executor;
        let redirects = vec![Redirect {
            fd: 2,
            kind: RedirectKind::Output,
            target: error_file.to_str().unwrap().to_string(),
        }];

        // Execute a command that writes to stderr
        // Using ls with non-existent file
        let result = executor.execute_external(
            Path::new("/bin/ls"),
            &["nonexistent_file_xyz".to_string()],
            &redirects,
            &create_test_state(),
        );

        // Command will fail but redirect should work
        assert!(result.is_ok()); // exit code is returned, not error

        // Check stderr was redirected to file
        let content = fs::read_to_string(&error_file).unwrap();
        assert!(content.contains("nonexistent_file_xyz") || content.contains("No such file"));
    }

    #[test]
    fn test_input_file_not_found() {
        let executor = Executor;
        let redirects = vec![Redirect {
            fd: 0,
            kind: RedirectKind::Input,
            target: "/tmp/nonexistent_file_for_test_xyz_12345.txt".to_string(),
        }];

        // Should fail because input file doesn't exist
        let result =
            executor.execute_external(Path::new("/bin/cat"), &[], &redirects, &create_test_state());

        assert!(result.is_err());
        let err_msg = result.unwrap_err().to_string();
        assert!(err_msg.contains("nonexistent_file_for_test_xyz_12345.txt"));
    }

    #[test]
    fn test_combined_input_output_redirects() {
        let temp_dir = TempDir::new().unwrap();
        let input_file = temp_dir.path().join("input.txt");
        let output_file = temp_dir.path().join("output.txt");

        // Create input file
        let mut file = fs::File::create(&input_file).unwrap();
        writeln!(file, "hello\nworld\nhello").unwrap();

        let executor = Executor;
        let redirects = vec![
            Redirect {
                fd: 0,
                kind: RedirectKind::Input,
                target: input_file.to_str().unwrap().to_string(),
            },
            Redirect {
                fd: 1,
                kind: RedirectKind::Output,
                target: output_file.to_str().unwrap().to_string(),
            },
        ];

        // Execute: grep "hello"
        let result = executor.execute_external(
            Path::new("/usr/bin/grep"),
            &["hello".to_string()],
            &redirects,
            &create_test_state(),
        );

        assert!(result.is_ok());
        let content = fs::read_to_string(&output_file).unwrap();
        assert_eq!(content.lines().count(), 2); // Two lines with "hello"
    }

    #[test]
    fn test_three_redirects_same_fd() {
        // Test: cmd 1>a 1>b 1>c
        // Expected: a and b are empty, c has output
        let temp_dir = TempDir::new().unwrap();
        let file_a = temp_dir.path().join("a.txt");
        let file_b = temp_dir.path().join("b.txt");
        let file_c = temp_dir.path().join("c.txt");

        let executor = Executor;
        let redirects = vec![
            Redirect {
                fd: 1,
                kind: RedirectKind::Output,
                target: file_a.to_str().unwrap().to_string(),
            },
            Redirect {
                fd: 1,
                kind: RedirectKind::Output,
                target: file_b.to_str().unwrap().to_string(),
            },
            Redirect {
                fd: 1,
                kind: RedirectKind::Output,
                target: file_c.to_str().unwrap().to_string(),
            },
        ];

        let result = executor.execute_external(
            Path::new("/bin/echo"),
            &["final".to_string()],
            &redirects,
            &create_test_state(),
        );

        assert!(result.is_ok());

        // a and b should be empty
        assert_eq!(fs::metadata(&file_a).unwrap().len(), 0);
        assert_eq!(fs::metadata(&file_b).unwrap().len(), 0);

        // c should have the output
        let c_content = fs::read_to_string(&file_c).unwrap();
        assert_eq!(c_content.trim(), "final");
    }

    // ===== Builtin Command Redirect Tests =====

    #[test]
    fn test_builtin_echo_output_redirect() {
        let temp_dir = TempDir::new().unwrap();
        let output_file = temp_dir.path().join("echo_output.txt");

        let executor = Executor;
        let mut state = create_test_state();

        let redirects = vec![Redirect {
            fd: 1,
            kind: RedirectKind::Output,
            target: output_file.to_str().unwrap().to_string(),
        }];

        // Get the echo builtin
        if let Some(Kind::Builtin(echo_cmd)) =
            state.command_dispatcher.resolve_command("echo", &state)
        {
            let result = executor.execute_builtin(
                echo_cmd,
                vec![
                    "hello".to_string(),
                    "from".to_string(),
                    "builtin".to_string(),
                ],
                &mut state,
                &redirects,
            );

            assert!(result.is_ok(), "Execute should succeed: {:?}", result);
            let content = fs::read_to_string(&output_file).unwrap();
            assert_eq!(content.trim(), "hello from builtin");
        } else {
            panic!("echo builtin not found");
        }
    }

    #[test]
    fn test_builtin_pwd_output_redirect() {
        let temp_dir = TempDir::new().unwrap();
        let output_file = temp_dir.path().join("pwd_output.txt");

        let executor = Executor;
        let mut state = create_test_state();

        let redirects = vec![Redirect {
            fd: 1,
            kind: RedirectKind::Output,
            target: output_file.to_str().unwrap().to_string(),
        }];

        // Get the pwd builtin
        if let Some(Kind::Builtin(pwd_cmd)) =
            state.command_dispatcher.resolve_command("pwd", &state)
        {
            let result = executor.execute_builtin(pwd_cmd, vec![], &mut state, &redirects);

            assert!(result.is_ok(), "Execute should succeed: {:?}", result);
            assert!(output_file.exists());
            let content = fs::read_to_string(&output_file).unwrap();
            assert!(
                !content.trim().is_empty(),
                "pwd should output current directory"
            );
        } else {
            panic!("pwd builtin not found");
        }
    }

    #[test]
    fn test_builtin_multiple_redirects_same_fd() {
        // Test: echo hello 1>abc 1>def (for builtin)
        // Expected: abc is empty, def has output (BASH/POSIX behavior)
        let temp_dir = TempDir::new().unwrap();
        let file_abc = temp_dir.path().join("abc.txt");
        let file_def = temp_dir.path().join("def.txt");

        let executor = Executor;
        let mut state = create_test_state();

        let redirects = vec![
            Redirect {
                fd: 1,
                kind: RedirectKind::Output,
                target: file_abc.to_str().unwrap().to_string(),
            },
            Redirect {
                fd: 1,
                kind: RedirectKind::Output,
                target: file_def.to_str().unwrap().to_string(),
            },
        ];

        if let Some(Kind::Builtin(echo_cmd)) =
            state.command_dispatcher.resolve_command("echo", &state)
        {
            let result = executor.execute_builtin(
                echo_cmd,
                vec!["test".to_string(), "output".to_string()],
                &mut state,
                &redirects,
            );

            assert!(result.is_ok(), "Execute should succeed: {:?}", result);

            // Check that abc is created but empty (truncated)
            assert!(file_abc.exists());
            let abc_size = fs::metadata(&file_abc).unwrap().len();
            assert_eq!(
                abc_size, 0,
                "First file should be truncated to 0 bytes (BASH/POSIX behavior)"
            );

            // Check that def contains the output
            let def_content = fs::read_to_string(&file_def).unwrap();
            assert_eq!(def_content.trim(), "test output");
        } else {
            panic!("echo builtin not found");
        }
    }

    #[test]
    fn test_builtin_append_redirect() {
        let temp_dir = TempDir::new().unwrap();
        let output_file = temp_dir.path().join("append_test.txt");

        // Pre-populate file
        let mut file = fs::File::create(&output_file).unwrap();
        writeln!(file, "existing line").unwrap();
        drop(file);

        let executor = Executor;
        let mut state = create_test_state();

        let redirects = vec![Redirect {
            fd: 1,
            kind: RedirectKind::Append,
            target: output_file.to_str().unwrap().to_string(),
        }];

        if let Some(Kind::Builtin(echo_cmd)) =
            state.command_dispatcher.resolve_command("echo", &state)
        {
            let result = executor.execute_builtin(
                echo_cmd,
                vec!["appended".to_string()],
                &mut state,
                &redirects,
            );

            assert!(result.is_ok(), "Execute should succeed: {:?}", result);
            let content = fs::read_to_string(&output_file).unwrap();
            assert!(content.contains("existing line"));
            assert!(content.contains("appended"));
        } else {
            panic!("echo builtin not found");
        }
    }
}
