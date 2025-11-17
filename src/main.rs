mod run;

use run::run_repl;
#[allow(unused_imports)]
use std::io::{self, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run_repl()?;
    Ok(())
}
