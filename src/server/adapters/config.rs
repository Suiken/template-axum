pub mod database_config;
pub mod host_config;
pub mod env;

use crate::server::domain::{Config, HostConfig};

pub use crate::server::domain::DatabaseConfig;

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        Ok(Self {
            database: DatabaseConfig::load()?,
            host: HostConfig::load()?,
        })
    }
}

