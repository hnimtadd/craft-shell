use crate::{
    commands::{Command, Kind},
    parser::ast::{PipelineCommand, Redirect, RedirectKind, SimpleCommand, AST},
    state::State,
};
use nix::{
    sys::wait::waitpid,
    unistd::{close, dup2, fork, ForkResult, Pid},
};
use std::{
    ffi::CString,
    fs::{File, OpenOptions},
    os::unix::io::{AsRawFd, RawFd},
};

pub struct Executor;

impl Executor {
    pub fn execute(&self, ast: &AST, state: &mut State) -> bool {
        match ast {
            AST::Pipeline(PipelineCommand { commands }) => {
                if commands.len() == 1 {
                    // Single command - execute directly in main shell
                    self.execute_simple_command(&commands[0], state)
                        .unwrap_or(false)
                } else {
                    // Multiple commands - execute with pipes (fork all)
                    self.execute_pipeline(commands, state).unwrap_or(false)
                }
            }
            AST::SimpleCommand(_) => {
                // SimpleCommand should always be wrapped in Pipeline by parser
                panic!("SimpleCommand should be wrapped in Pipeline!")
            }
        }
    }

    /// Execute a single command directly in the main shell (no pipeline)
    /// Builtins run directly and can modify state
    /// External commands are forked
    fn execute_simple_command(
        &self,
        cmd_node: &AST,
        state: &mut State,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        if let AST::SimpleCommand(SimpleCommand {
            name,
            args,
            redirects,
        }) = cmd_node
        {
            match state.command_dispatcher.resolve_command(name, state) {
                Ok(kind) => {
                    // Validate
                    let validation_result = match &kind {
                        Kind::Builtin(cmd) => cmd.validate(args.to_vec()),
                        Kind::Executable(cmd) => cmd.validate(args.to_vec()),
                    };

                    if let Err(err) = validation_result {
                        eprintln!("{}: {}", name, err);
                        state.last_exit_code = 1;
                        return Ok(true);
                    }

                    // Execute
                    let result = match kind {
                        Kind::Builtin(builtin) => {
                            // For single builtin commands with redirects, we need to handle
                            // stdout/stderr redirection. We fork to avoid affecting parent's fds.
                            if !redirects.is_empty() {
                                self.execute_builtin_with_redirects(
                                    &builtin,
                                    args.to_vec(),
                                    state,
                                    redirects,
                                )
                            } else {
                                // No redirects - run directly
                                builtin.execute(args.to_vec(), state)
                            }
                        }
                        Kind::Executable(exec) => {
                            // Fork and exec external command
                            self.execute_external_single(exec.file_name, args, redirects)
                        }
                    };

                    match result {
                        Ok((status_code, r#continue)) => {
                            state.last_exit_code = status_code;
                            Ok(r#continue)
                        }
                        Err(err) => {
                            eprintln!("{}: {}", name, err);
                            state.last_exit_code = 1;
                            Ok(false)
                        }
                    }
                }
                Err(err) => {
                    eprintln!("{}: {}", name, err);
                    state.last_exit_code = 127;
                    Ok(true)
                }
            }
        } else {
            Ok(true)
        }
    }

    /// Execute a builtin command with redirects by forking
    fn execute_builtin_with_redirects(
        &self,
        builtin: &std::rc::Rc<dyn crate::commands::Command>,
        args: Vec<String>,
        state: &mut State,
        redirects: &[Redirect],
    ) -> Result<(i32, bool), Box<dyn std::error::Error>> {
        match unsafe { fork() } {
            Ok(ForkResult::Child) => {
                // Apply redirects
                self.apply_redirects_in_child(redirects);

                // Execute builtin - println! goes to redirected stdout
                let (exit_code, _) = builtin.execute(args, state).unwrap_or((1, true));
                std::process::exit(exit_code);
            }
            Ok(ForkResult::Parent { child }) => {
                // Wait for child
                let status = waitpid(child, None)?;
                let exit_code = match status {
                    nix::sys::wait::WaitStatus::Exited(_, code) => code,
                    _ => 1,
                };
                Ok((exit_code, true))
            }
            Err(e) => Err(Box::new(std::io::Error::other(format!(
                "Fork failed: {}",
                e
            )))),
        }
    }

    /// Execute a pipeline of commands with OS pipes
    /// Each command runs in its own subprocess (fork)
    /// stdout of each command connects to stdin of the next via pipe
    fn execute_pipeline(
        &self,
        commands: &[AST],
        state: &mut State,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let num_commands = commands.len();
        let mut prev_read_fd: Option<RawFd> = None;
        let mut child_pids: Vec<Pid> = Vec::new();

        for (i, cmd) in commands.iter().enumerate() {
            let is_last = i == num_commands - 1;

            // Create pipe for this command's output (unless it's the last command)
            let (pipe_read, pipe_write) = if !is_last {
                let (r, w) = create_pipe_fds();
                (Some(r), Some(w))
            } else {
                (None, None)
            };

            match unsafe { fork() } {
                Ok(ForkResult::Child) => {
                    // CHILD PROCESS

                    // Redirect stdin from previous pipe (if not first command)
                    if let Some(fd) = prev_read_fd {
                        dup2(fd, 0).expect("Failed to dup2 stdin");
                        close(fd).ok();
                    }

                    // Redirect stdout to current pipe (if not last command)
                    if let Some(fd) = pipe_write {
                        dup2(fd, 1).expect("Failed to dup2 stdout");
                        close(fd).ok();
                    }

                    // Close the read end of current pipe in child
                    // (it will be used by next command, not this one)
                    if let Some(fd) = pipe_read {
                        close(fd).ok();
                    }

                    // Execute the command
                    let (exit_code, _) = self.execute_command_in_child(cmd, state);
                    std::process::exit(exit_code);
                }
                Ok(ForkResult::Parent { child }) => {
                    // PARENT PROCESS
                    child_pids.push(child);

                    // Close the previous read fd (child has it now)
                    if let Some(fd) = prev_read_fd {
                        close(fd).ok();
                    }

                    // Close the write end of current pipe (child has it)
                    if let Some(fd) = pipe_write {
                        close(fd).ok();
                    }

                    // Save read end for next command
                    prev_read_fd = pipe_read;
                }
                Err(e) => {
                    return Err(Box::new(std::io::Error::other(format!(
                        "Fork failed: {}",
                        e
                    ))));
                }
            }
        }

        // Wait for all children and get the last exit code
        let mut last_exit_code = 0;
        for pid in child_pids {
            let status = waitpid(pid, None)?;
            last_exit_code = match status {
                nix::sys::wait::WaitStatus::Exited(_, code) => code,
                _ => 1,
            };
        }

        state.last_exit_code = last_exit_code;
        Ok(true)
    }

    /// Execute a command in a child process (after fork)
    /// This is called from the child side of the fork
    fn execute_command_in_child(&self, cmd: &AST, state: &mut State) -> (i32, bool) {
        match cmd {
            AST::SimpleCommand(SimpleCommand {
                name,
                args,
                redirects,
            }) => {
                // Apply file redirects (on top of pipe redirects)
                self.apply_redirects_in_child(redirects);

                match state.command_dispatcher.resolve_command(name, state) {
                    Ok(Kind::Builtin(builtin)) => {
                        // Execute builtin - println! goes to redirected stdout
                        builtin.execute(args.to_vec(), state).unwrap_or((1, true))
                    }
                    Ok(Kind::Executable(exec)) => {
                        // exec() replaces the process image
                        self.exec_external(exec.file_name, args)
                    }
                    Err(_) => {
                        eprintln!("{}: command not found", name);
                        (127, true)
                    }
                }
            }
            _ => (1, true),
        }
    }

    /// Apply file redirects in a child process using dup2
    fn apply_redirects_in_child(&self, redirects: &[Redirect]) {
        for redirect in redirects {
            let file_result = match redirect.kind {
                RedirectKind::Input => File::open(&redirect.target),
                RedirectKind::Output => OpenOptions::new()
                    .write(true)
                    .create(true)
                    .truncate(true)
                    .open(&redirect.target),
                RedirectKind::Append => OpenOptions::new()
                    .write(true)
                    .create(true)
                    .append(true)
                    .open(&redirect.target),
            };

            match file_result {
                Ok(file) => {
                    let file_fd = file.as_raw_fd();
                    let target_fd = redirect.fd as i32;

                    if let Err(e) = dup2(file_fd, target_fd) {
                        eprintln!("Failed to redirect fd {}: {}", target_fd, e);
                    }
                    // Note: Don't close file_fd here - dup2 doesn't close it
                    // and File will close it when dropped
                }
                Err(e) => {
                    eprintln!("{}: {}", redirect.target, e);
                }
            }
        }
    }

    /// Execute an external command using exec (replaces current process)
    /// This is called in a child process
    fn exec_external(&self, executable_path: String, args: &[String]) -> (i32, bool) {
        // Reset SIGPIPE to default behavior before exec
        // This ensures external commands die silently on broken pipes
        // instead of printing "write error: Broken pipe"
        unsafe {
            libc::signal(libc::SIGPIPE, libc::SIG_DFL);
        }

        // Convert path and args to CStrings for execvp
        let path_cstr = match CString::new(executable_path.as_bytes()) {
            Ok(s) => s,
            Err(_) => {
                eprintln!("Invalid executable path");
                return (1, true);
            }
        };

        // Build argv: [program_name, arg1, arg2, ...]
        let mut c_args: Vec<CString> = Vec::with_capacity(args.len() + 1);
        c_args.push(path_cstr.clone());

        for arg in args {
            match CString::new(arg.as_bytes()) {
                Ok(s) => c_args.push(s),
                Err(_) => {
                    eprintln!("Invalid argument");
                    return (1, true);
                }
            }
        }

        // execvp replaces the current process
        match nix::unistd::execvp(&path_cstr, &c_args) {
            Ok(_) => unreachable!(), // execvp doesn't return on success
            Err(e) => {
                eprintln!("{}: {}", executable_path, e);
                (127, true)
            }
        }
    }

    /// Execute a single external command (not in pipeline)
    /// Forks, applies redirects, and execs
    fn execute_external_single(
        &self,
        executable_path: String,
        args: &[String],
        redirects: &[Redirect],
    ) -> Result<(i32, bool), Box<dyn std::error::Error>> {
        match unsafe { fork() } {
            Ok(ForkResult::Child) => {
                // Apply redirects
                self.apply_redirects_in_child(redirects);

                // exec replaces the process
                let (exit_code, _) = self.exec_external(executable_path, args);
                std::process::exit(exit_code);
            }
            Ok(ForkResult::Parent { child }) => {
                // Wait for child
                let status = waitpid(child, None)?;
                let exit_code = match status {
                    nix::sys::wait::WaitStatus::Exited(_, code) => code,
                    _ => 1,
                };
                Ok((exit_code, true))
            }
            Err(e) => Err(Box::new(std::io::Error::other(format!(
                "Fork failed: {}",
                e
            )))),
        }
    }
}

/// Create a pipe and return (read_fd, write_fd)
fn create_pipe_fds() -> (RawFd, RawFd) {
    let mut fds: [i32; 2] = [0, 0];
    unsafe {
        if libc::pipe(fds.as_mut_ptr()) != 0 {
            panic!("Failed to create pipe");
        }
    }
    (fds[0], fds[1])
}
