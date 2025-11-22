//! Iron HTTP server

use crate::config::IronConfig;
use anyhow::Result;
use axum::Router;
use std::net::SocketAddr;

pub struct IronServer {
    config: IronConfig,
    router: Router,
}

impl IronServer {
    pub fn new(config: IronConfig, router: Router) -> Self {
        Self { config, router }
    }

    pub async fn run(self) -> Result<()> {
        let addr: SocketAddr = format!("{}:{}", self.config.server.host, self.config.server.port)
            .parse()?;

        println!("🦀 Iron server listening on http://{}", addr);

        let listener = tokio::net::TcpListener::bind(addr).await?;
        axum::serve(listener, self.router).await?;

        Ok(())
    }
}
