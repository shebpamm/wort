use serde::{Deserialize, Serialize};

use crate::{
    awesome::Client,
    config::{Affinity, Config},
};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Matcher {
    // WM_CLASS
    class: Option<String>,
    // WM_NAME
    name: Option<String>,
}

pub trait MatcherAppliesTo<T> {
    fn applies_to(&self, value: &T) -> bool;
}

pub trait AffinityProvider {
    fn affinities(&self, client: &Client) -> Vec<&Affinity>;
}

impl MatcherAppliesTo<Client> for Matcher {
    fn applies_to(&self, client: &Client) -> bool {
        if let Some(class) = &self.class
            && &client.class == class
        {
            return true;
        }

        if let Some(name) = &self.name
            && &client.name == name
        {
            return true;
        }

        return false;
    }
}

impl AffinityProvider for Config {
    fn affinities(&self, client: &Client) -> Vec<&Affinity> {
        let mut affinities = Vec::new();
        for app in &self.applications {
            if app.matcher.applies_to(client) {
                affinities.push(&app.affinity);
            }
        }
        affinities
    }
}
