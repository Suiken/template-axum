use crate::server::{adapters::config::env::load_env, domain::HostConfig};

const HOST_NAME: &str = "HOST_NAME";
const HOST_PORT: &str = "HOST_PORT";

impl HostConfig {
    pub fn load() -> anyhow::Result<Self> {
        let name = load_env(HOST_NAME)?;
        let port = load_env(HOST_PORT)?;

        Ok(Self { name, port })
    }
}