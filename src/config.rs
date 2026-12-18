use std::fmt;
use std::{collections::HashMap, fs, path::Path};

use anyhow::Context;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    default_provider: String,
    providers: HashMap<String, Provider>,
}

pub struct ApiKey(String);

impl ApiKey {
    pub fn get(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ApiKey(***)")
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provider {
    pub base_url: String,
    pub model: String,
    pub reasoning_effort: Option<String>,
    pub api_key_env: Option<String>,
}

impl Provider {
    pub fn api_key(&self) -> anyhow::Result<Option<ApiKey>> {
        let Some(api_key_env) = &self.api_key_env else {
            return Ok(None);
        };

        match dotenvy::var(api_key_env) {
            Ok(key) if !key.is_empty() => Ok(Some(ApiKey(key))),
            _ => anyhow::bail!("the variable {api_key_env} is not set, add it to .env"),
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let configuration = fs::read_to_string(path)
            .with_context(|| format!("cannot read configuration file: {}", path.display()))?;

        toml::from_str(&configuration)
            .with_context(|| format!("invalid configuration file: {}", path.display()))
    }

    pub fn into_provider(mut self, name: Option<String>) -> anyhow::Result<Provider> {
        let name = name.unwrap_or(self.default_provider);

        self.providers
            .remove(&name)
            .with_context(|| format!("there is no provider `{name}`"))
    }
}
