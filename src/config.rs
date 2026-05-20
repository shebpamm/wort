use clap::Parser;
use figment::{
    Figment,
    providers::{Env, Format, Serialized, Toml},
};
use serde::{Deserialize, Serialize};

use std::sync::OnceLock;

static CONFIG: OnceLock<Config> = OnceLock::new();

#[derive(Parser, Debug, Serialize, Deserialize, Clone, Default)]
pub struct Config {
    foo: String,
}

impl Config {
    pub fn get() -> &'static Self {
        CONFIG.get_or_init(|| {
            let defaults = Self::default();
            let config: Config = Figment::new()
                .merge(Serialized::defaults(defaults))
                .merge(Toml::file("config.toml").nested())
                .merge(Env::prefixed("APP_").global())
                .extract()
                .expect("Failed to load configuration");
            config
        })
    }
}
