use clap::{Parser, Subcommand};
use std::sync::OnceLock;

static ARGS: OnceLock<Args> = OnceLock::new();

#[derive(Parser, Debug)]
pub struct Args {
    #[clap(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    Apply {
        #[clap(long)]
        dry_run: bool,
    },
}

impl Args {
    pub fn get() -> &'static Self {
        ARGS.get_or_init(|| Args::parse())
    }
}
