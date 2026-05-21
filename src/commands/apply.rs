use crate::awesome::{self, Awesome};
use crate::cli::ApplyArgs;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ApplyError {
    #[error("AwesomeWM error: {0}")]
    Awesome(#[from] crate::awesome::AwesomeError),
}

type Result<T> = std::result::Result<T, ApplyError>;

pub fn apply(args: &ApplyArgs) -> Result<()> {
    let awesome = Awesome::new()?;

    let clients = awesome.clients()?;

    for client in clients {
        println!("Found client: {:#?}", client);
    }

    Ok(())
}
