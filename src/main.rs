use clap::Parser;
use luogu_crawler::{Args, run};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    run(args)?;
    Ok(())
}
