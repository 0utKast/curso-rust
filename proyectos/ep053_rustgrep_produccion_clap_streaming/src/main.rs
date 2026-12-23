use anyhow::{Context, Result};
use clap::Parser;
use rustgrep::Cli;

fn main() -> Result<()> {
    let cli = Cli::parse();

    rustgrep::run(&cli)
        .with_context(|| format!("fallo ejecutando rustgrep para el patron '{}'", cli.patron))?;

    Ok(())
}
