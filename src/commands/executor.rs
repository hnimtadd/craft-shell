use crate::{
    commands::io::IO,
    commands::{Command, Kind},
    parser::ast::{PipelineCommand, Redirect, SimpleCommand, AST},
    state::State,
};
use std::path::Path;

pub struct Executor;

impl Executor {
    pub fn execute(&self, ast: &AST, state: &mut State) -> Result<i32, Box<dyn std::error::Error>> {
        match ast {
            AST::Pipeline(PipelineCommand { commands }) => {
                if commands.len() == 1 {
                    // Single command - execute without pipes
                    self.execute_single_command(&commands[0], state)
                } else {
                    // Multiple commands - execute with pipes
                    self.execute_pipeline(commands, state)
                }
            }
            AST::SimpleCommand(SimpleCommand {
                name: _,
                args: _,
                redirects: _,
            }) => panic!("Not implemented!"),
        }
    }

    /// Execute a single command (no pipeline)
    fn execute_single_command(
        &self,
        cmd_node: &AST,
        state: &mut State,
    ) -> Result<i32, Box<dyn std::error::Error>> {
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
                        Kind::Executable(exec) => self.execute_external(
                            Path::new(&exec.file_name),
                            args,
                            redirects,
                            state,
                        ),
                    };

                    match result {
                        Ok(status_code) => {
                            state.last_exit_code = status_code;
                            Ok(status_code)
                        }
                        Err(err) => {
                            eprintln!("{}: {}", name, err);
                            Ok(1)
                        }
                    }
                }
                Err(err) => {
                    eprintln!("{}: {}", name, err);
                    Ok(127)
                }
            }
        } else {
            Ok(0)
        }
    }

    /// Execute a pipeline of commands with OS pipes
    /// Each command's stdout is connected to the next command's stdin via kernel pipe buffers
    fn execute_pipeline(
        &self,
        _commands: &[AST],
        _state: &mut State,
    ) -> Result<i32, Box<dyn std::error::Error>> {
        panic!("Not implemented!")
    }

    /// Execute external command with redirects
    /// Follows BASH/POSIX behavior: processes redirects left-to-right,
    /// last redirect for each fd wins, but all files are opened/truncated
    fn execute_external(
        &self,
        _executable_path: &Path,
        _args: &[String],
        _redirects: &[Redirect],
        _state: &State,
    ) -> Result<i32, Box<dyn std::error::Error>> {
        panic!("Not implemented!")
    }

    // Note: Builtin commands in pipelines are not currently supported
    // This is similar to bash behavior where many builtins don't work properly in pipelines
    // or run in a subshell which doesn't affect the parent shell state

    pub fn execute_builtin(
        &self,
        _builtin: std::rc::Rc<dyn Command>,
        _args: Vec<String>,
        _state: &mut State,
        _redirects: &[Redirect],
    ) -> Result<i32, Box<dyn std::error::Error>> {
        panic!("Not implemented!")
    }

    /// Prepare IO struct with appropriate writers based on redirects
    /// Redirects are applied left-to-right, last one wins for each fd
    #[allow(unused)]
    fn prepare_redirects(&self, _redirects: &[Redirect]) -> Result<IO, Box<dyn std::error::Error>> {
        panic!("Not implemented!")
    }
}
