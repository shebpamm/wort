use clap::Parser;
use figment::{
    Figment,
    providers::{Env, Format, Serialized, Toml, Yaml},
};
use serde::{Deserialize, Serialize};

use std::sync::OnceLock;

static CONFIG: OnceLock<Config> = OnceLock::new();

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct Config {
    applications: Vec<ApplicationConfig>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ApplicationConfig {
    name: String,
    matcher: Matcher,
    affinity: Affinity,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Matcher {
    // WM_CLASS
    class: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(untagged)]
pub enum WorkspaceSpecifier {
    Index(usize),
    Named(String),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "lowercase")]
pub enum MonitorSpecifier {
    Primary,
    Largest,
    Index(usize),
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Affinity {
    workspace: WorkspaceSpecifier,
    monitor: MonitorSpecifier,
}

impl Config {
    pub fn get() -> &'static Self {
        CONFIG.get_or_init(|| {
            let defaults = Self::default();
            let config: Config = Figment::new()
                .merge(Serialized::defaults(defaults))
                .merge(Toml::file("config.toml"))
                .merge(Yaml::file("config.yaml"))
                .merge(Env::prefixed("APP_").global())
                .extract()
                .expect("Failed to load configuration");
            config
        })
    }
}
