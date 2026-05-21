use clap::{Parser, Subcommand};
use std::sync::OnceLock;

static ARGS: OnceLock<Args> = OnceLock::new();

#[derive(Parser, Debug)]
pub struct Args {
    #[clap(subcommand)]
    pub command: Commands,
}

#[derive(Parser, Debug)]
pub struct ApplyArgs {
    #[clap(long)]
    pub dry_run: bool,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    Apply(ApplyArgs),
}

impl Args {
    pub fn get() -> &'static Self {
        ARGS.get_or_init(|| Args::parse())
    }
}
