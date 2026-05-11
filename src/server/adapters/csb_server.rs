use tokio::net;
use crate::server::{adapters::{Router, State}, application::ports::inbound::Server, domain::Config};
use anyhow::Context;

pub struct CsbServer {
    router: Router,
    listener: net::TcpListener,
}

impl Server for CsbServer {
    async fn setup() -> anyhow::Result<Self> {
        let config = Config::load()?;

        let listener= net::TcpListener::bind(format!("127.0.0.1:{}", config.host.port))
            .await
            .with_context(|| format!("failed to listen on {}", config.host.port))?;

        let state = State::new();

        let router = Router::new(state);

        Ok(Self { router, listener })
    }

    async fn start(self) -> anyhow::Result<()> {
        axum::serve(self.listener, self.router.into_inner())
            .await
            .with_context(|| "failed to start HTTP server")?;

        Ok(())
    }
}