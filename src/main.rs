mod cli;
mod config;

use crate::config::Config;

fn main() {
    let config = Config::get();

    let args = cli::Args::get();
    println!("{:#?}", config);
    println!("{:#?}", args);
}
