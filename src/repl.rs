use std::io::Write;
use std::io::{self, Error};
use std::process::exit;

pub(crate) fn run_repl() -> Result<(), Error> {
    loop {
        print!("$ ");
        io::stdout().flush()?;

        // Wait for user input
        let stdin = io::stdin();
        let mut input = String::new();

        stdin.read_line(&mut input)?;
        let cmd = input.trim();
        let mut args = cmd.split(' ');
        match args.next() {
            Some("exit") => {
                let code = args.next();
                match code {
                    None => {
                        exit(0);
                    }
                    Some(val) => {
                        let exit_code: i32 = val.parse().unwrap_or(0);
                        exit(exit_code);
                    }
                }
            }
            Some("echo") => {
                println!("{}", args.collect::<Vec<&str>>().join(" "));
            }
            Some(_) => {
                println!("{}: command not found", cmd)
            }
            _ => {}
        }
    }
}
