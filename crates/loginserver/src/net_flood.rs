//! Limits how fast one address can connect. Both listeners use it, for game servers and for
//! players, with the "Flood Protection" settings of `LoginServer.ini`.

use std::collections::HashMap;
use std::sync::Arc;

use commons::util;
use tokio::sync::Mutex;
use tracing::{info, warn};

use crate::config::LoginConfig;

#[derive(Default)]
struct ForeignConnection {
    connection_number: i32,
    last_connection: i64,
    is_flooding: bool,
}

/// The per-address table for one listener. Cloneable so the accepted
/// connection's task can [`release`](Self::release) its slot when it ends.
#[derive(Clone, Default)]
pub struct ConnectionFloodGuard {
    entries: Arc<Mutex<HashMap<String, ForeignConnection>>>,
}

impl ConnectionFloodGuard {
    pub fn new() -> Self {
        Self::default()
    }

    /// Counts the connection and returns whether it is accepted. When
    /// `EnableFloodProtection` is off, every connection is accepted and nothing is counted.
    pub async fn accept(&self, ip: &str, cfg: &LoginConfig) -> bool {
        if !cfg.enable_flood_protection {
            return true;
        }
        let mut map = self.entries.lock().await;
        let now = util::now_millis();
        let Some(entry) = map.get_mut(ip) else {
            map.insert(
                ip.to_string(),
                ForeignConnection {
                    connection_number: 1,
                    last_connection: now,
                    is_flooding: false,
                },
            );
            return true;
        };

        entry.connection_number += 1;
        let too_fast = (entry.connection_number > cfg.fast_connection_limit
            && (now - entry.last_connection) < cfg.normal_connection_time as i64)
            || (now - entry.last_connection) < cfg.fast_connection_time as i64
            || entry.connection_number > cfg.max_connection_per_ip;
        if too_fast {
            // A refused attempt also counts as the last connection, so a client that keeps
            // trying stays blocked.
            entry.last_connection = now;
            entry.connection_number -= 1;
            if !entry.is_flooding {
                warn!("Potential Flood from {ip}");
            }
            entry.is_flooding = true;
            return false;
        }
        if entry.is_flooding {
            entry.is_flooding = false;
            info!("{ip} is not considered as flooding anymore.");
        }
        entry.last_connection = now;
        true
    }

    /// Gives the slot back when a connection ends, and forgets an address without
    /// connections.
    pub async fn release(&self, ip: &str) {
        let mut map = self.entries.lock().await;
        if let Some(entry) = map.get_mut(ip) {
            entry.connection_number -= 1;
            if entry.connection_number <= 0 {
                map.remove(ip);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The values of `LoginServer.ini`.
    fn cfg() -> LoginConfig {
        LoginConfig::from_parser(&commons::config::PropertiesParser::from_content(
            "LoginServer.ini",
            "EnableFloodProtection = True\n\
             FastConnectionLimit = 15\n\
             NormalConnectionTime = 700\n\
             FastConnectionTime = 350\n\
             MaxConnectionPerIP = 50\n",
        ))
    }

    #[tokio::test]
    async fn the_first_connection_is_accepted_and_a_burst_is_not() {
        let g = ConnectionFloodGuard::new();
        let c = cfg();
        assert!(g.accept("10.0.0.1", &c).await);
        assert!(
            !g.accept("10.0.0.1", &c).await,
            "a second connection inside FastConnectionTime is refused"
        );
        assert!(
            g.accept("10.0.0.2", &c).await,
            "a different address is unaffected"
        );
    }

    /// The cap counts *live* connections, so releasing frees the slot.
    #[tokio::test]
    async fn releasing_frees_the_slot() {
        let g = ConnectionFloodGuard::new();
        let mut c = cfg();
        c.max_connection_per_ip = 1;
        c.fast_connection_time = 0; // isolate the ceiling from the pacing rule
        assert!(g.accept("10.0.0.1", &c).await);
        assert!(!g.accept("10.0.0.1", &c).await, "at the ceiling");
        g.release("10.0.0.1").await;
        assert!(g.accept("10.0.0.1", &c).await, "the freed slot is reusable");
    }

    /// Without protection, nothing is counted and nobody is refused.
    #[tokio::test]
    async fn disabled_accepts_everything() {
        let g = ConnectionFloodGuard::new();
        let mut c = cfg();
        c.enable_flood_protection = false;
        for _ in 0..100 {
            assert!(g.accept("10.0.0.1", &c).await);
        }
        assert!(g.entries.lock().await.is_empty());
    }
}
