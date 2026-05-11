mod server;

use crate::server::adapters::CsbServer;
use crate::server::application::ports::inbound::Server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server: CsbServer = CsbServer::setup().await?;
    server.start().await?;
    Ok(())
}
