use std::path::{Path, PathBuf};

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    pub database: DatabaseConfig,
    pub service: ServiceConfig,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ServiceConfig {
    pub host: String,
    pub port: String,
}

impl Config {
    pub fn init(path: impl AsRef<Path>) -> Result<Self, Error> {
        let path = path.as_ref();
        tracing::debug!("Reading config from: `{}`", path.display());

        let config = read_file(path)?;
        Ok(config)
    }
}

fn read_file(path: &Path) -> Result<Config, Error> {
    let content = fs_err::read_to_string(path)?;
    let config = toml::from_str::<Config>(&content)
        .map_err(|err| Error::Toml(path.to_path_buf(), Box::new(err)))?;
    Ok(config)
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error("Failed to parse: `{}`", _0.display())]
    Toml(PathBuf, #[source] Box<toml::de::Error>),
}
