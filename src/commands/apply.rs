use crate::awesome::Awesome;
use crate::cli::ApplyArgs;
use crate::config::Config;
use crate::matcher::AffinityProvider;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ApplyError {
    #[error("AwesomeWM error: {0}")]
    Awesome(#[from] crate::awesome::AwesomeError),
}

type Result<T> = std::result::Result<T, ApplyError>;

pub fn apply(args: &ApplyArgs) -> Result<()> {
    let config = Config::get();
    let awesome = Awesome::new()?;

    let clients = awesome.clients()?;

    for client in clients {
        println!(
            "Processing client: {}, class: {}",
            client.name, client.class
        );
        let affinities = config.affinities(&client);

        println!("Affinities: {:?}", affinities);
    }

    Ok(())
}
