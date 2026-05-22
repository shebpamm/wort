mod awesome;
mod cli;
mod commands;
mod config;
mod matcher;

use crate::config::Config;
use thiserror::Error;

#[derive(Error, Debug)]
enum AppError {
    #[error("Command error: {0}")]
    Command(#[from] commands::apply::ApplyError),
}

type Result<T> = std::result::Result<T, AppError>;

fn main() -> Result<()> {
    let config = Config::get();

    let args = cli::Args::get();
    println!("{:#?}", config);
    println!("{:#?}", args);

    match &args.command {
        cli::Commands::Apply(apply_args) => commands::apply::apply(apply_args),
    }?;

    Ok(())
}
