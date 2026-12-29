//! `hexid.txt`: how the game server identifies itself to the login server.

use commons::config::PropertiesParser;
use commons::util::{generate_hex, hexid_from_string, hexid_to_string};

pub const HEXID_FILE: &str = "config/hexid.txt";

pub struct HexId {
    pub hex_id: Vec<u8>,
    pub server_id: i32,
    /// Where this was read from, so `save` writes back to the same file rather
    /// than to whatever the working directory happens to be.
    path: String,
}

impl HexId {
    /// Uses the id and server number from `hexid.txt`. Without that file, it creates a new
    /// id and uses `request_id`.
    pub fn load(request_id: i32) -> Self {
        Self::load_from("", request_id)
    }

    pub fn load_from(root: &str, request_id: i32) -> Self {
        let path = format!("{root}{HEXID_FILE}");
        if std::path::Path::new(&path).exists() {
            let p = PropertiesParser::load_rel(root, HEXID_FILE);
            if p.contains_key("ServerID")
                && p.contains_key("HexID")
                && let Some(hex_id) = hexid_from_string(&p.get_string("HexID", ""))
            {
                return Self {
                    hex_id,
                    server_id: p.get_int("ServerID", 1),
                    path,
                };
            }
        }
        Self {
            hex_id: generate_hex(16),
            server_id: request_id,
            path,
        }
    }

    /// Saves the id that the login server accepted, so that the server registers as the
    /// same one next time.
    pub fn save(&self, server_id: i32) {
        let content = format!(
            "#The HexId to Auth into LoginServer\nHexID={}\nServerID={}\n",
            hexid_to_string(&self.hex_id),
            server_id
        );
        if let Err(e) = std::fs::write(&self.path, content) {
            tracing::warn!("Failed to save {}: {e}", self.path);
        }
    }
}
