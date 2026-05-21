mod cli;
mod commands;
mod config;

use crate::config::Config;

fn main() {
    let config = Config::get();

    let args = cli::Args::get();
    println!("{:#?}", config);
    println!("{:#?}", args);

    match &args.command {
        cli::Commands::Apply(apply_args) => commands::apply::apply(apply_args),
    }
}
