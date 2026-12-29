//! The internal status channel: a loopback port that tells the dashboard which game servers
//! are up and how many players they have.
//!
//! The answer comes from the live links between the login server and the game servers. The
//! database cannot tell, because a crashed game server leaves its characters marked as
//! online. When the login server itself is down, the dashboard shows everything as offline.
//!
//! The channel has no password, so it listens on loopback by default.
//! `InternalStatusBindAddress` can move it to a private network, but
//! `commons::network::internal::check_bind` refuses public addresses.
//!
//! Connect and read one line of JSON. There is no request:
//!
//! ```text
//! $ nc 127.0.0.1 7778
//! {"login":"up","servers":[{"id":1,"name":"Bartz","up":true,"players":42,"maxPlayers":2000}]}
//! ```
//!
//! `login` is always "up": if the login server is down, nobody answers.

use std::sync::Arc;

use tokio::io::AsyncWriteExt;
use tokio::net::TcpListener;
use tracing::{info, warn};

use crate::context::LoginContext;

/// Serves the status channel until the process ends: one line for each connection, then it
/// closes. Errors are only logged, so they cannot stop the login server.
pub async fn accept_loop(listener: TcpListener, ctx: Arc<LoginContext>) {
    loop {
        let (mut stream, peer) = match listener.accept().await {
            Ok(pair) => pair,
            Err(e) => {
                warn!("status channel: accept failed: {e}");
                continue;
            }
        };
        let ctx = ctx.clone();
        tokio::spawn(async move {
            let line = snapshot_line(&ctx).await;
            if let Err(e) = stream.write_all(line.as_bytes()).await {
                // A dashboard that hangs up mid-poll is routine, not an error
                // worth alarming on.
                warn!("status channel: write to {peer} failed: {e}");
            }
            let _ = stream.shutdown().await;
        });
    }
}

/// The single JSON line a connection receives, newline-terminated.
pub(crate) async fn snapshot_line(ctx: &LoginContext) -> String {
    let servers: Vec<serde_json::Value> = ctx
        .controller
        .status_snapshot()
        .await
        .into_iter()
        .map(|s| {
            serde_json::json!({
                "id": s.id,
                "name": s.name,
                "up": s.up,
                "players": s.players,
                "maxPlayers": s.max_players,
            })
        })
        .collect();
    // Always "up", because the login server must be running to write this. If it is down,
    // the dashboard cannot connect.
    let body = serde_json::json!({ "login": "up", "servers": servers });
    format!("{body}\n")
}

/// Opens the status channel if it is enabled. If the port cannot be opened, the error is
/// logged and the login server still starts.
pub async fn spawn(ctx: Arc<LoginContext>) {
    let cfg = &ctx.config;
    if cfg.internal_status_port == 0 {
        info!("Status channel: disabled (InternalStatusPort = 0).");
        return;
    }
    if let Err(e) = commons::network::internal::check_bind(
        &cfg.internal_status_bind_address,
        cfg.internal_status_port,
    ) {
        warn!("Status channel: refusing InternalStatusBindAddress — {e}. Status unavailable.");
        return;
    }
    let bind = format!(
        "{}:{}",
        cfg.internal_status_bind_address, cfg.internal_status_port
    );
    match TcpListener::bind(&bind).await {
        Ok(listener) => {
            info!("Status channel: listening on {bind}.");
            tokio::spawn(accept_loop(listener, ctx));
        }
        Err(e) => warn!("Status channel: could not bind {bind}: {e} — status unavailable."),
    }
}
