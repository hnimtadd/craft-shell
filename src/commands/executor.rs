use std::path::Path;

use crate::{
    commands::{Command, Kind},
    parser::ast::{Redirect, AST},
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
                                Kind::Builtin(builtin) => self.execute_with_redirects(
                                    || builtin.execute(args.to_vec(), state),
                                    redirects,
                                ),
                                Kind::Executable(exec) => {
                                    // External commands use process::Command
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
            }
            AST::SimpleCommand {
                name: _,
                args: _,
                redirects: _,
            } => {}
        };
        panic!("Not implemented")
    }

    pub fn execute_with_redirects<F>(
        &self,
        _f: F,
        _redirects: &[Redirect],
    ) -> Result<i32, Box<dyn std::error::Error>>
    where
        F: FnOnce() -> Result<i32, Box<dyn std::error::Error>>,
    {
        panic!("Not implemented");
    }

    /// Execute external command with redirects
    fn execute_external(
        &self,
        _executable_path: &Path,
        _args: &[String],
        _redirects: &[Redirect],
        _state: &State,
    ) -> Result<i32, Box<dyn std::error::Error>> {
        panic!("not implemented")
    }
}
