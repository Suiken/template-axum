use crate::server::{adapters::config::env::load_env, domain::DatabaseConfig};

const DATABASE_NAME: &str = "DATABASE_NAME";
const DATABASE_URI: &str = "DATABASE_URI";

impl DatabaseConfig {
    pub fn load() -> anyhow::Result<Self> {
        let name = load_env(DATABASE_NAME)?;
        let uri = load_env(DATABASE_URI)?;
        Ok(Self { name, uri })
    }
}