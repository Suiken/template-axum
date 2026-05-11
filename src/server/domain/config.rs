pub struct DatabaseConfig {
    pub uri: String,
    pub name: String,
}

pub struct HostConfig {
    pub name: String,
    pub port: String,
}

pub struct Config {
    pub database: DatabaseConfig,
    pub host: HostConfig,
}