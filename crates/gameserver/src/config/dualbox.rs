//! `Custom/DualboxCheck.ini`: how many characters may play from one IP address.

use std::collections::HashMap;

use commons::config::PropertiesParser;

pub const DUALBOX_CHECK_CONFIG_FILE: &str = "config/Custom/DualboxCheck.ini";

#[derive(Debug, Clone, Default)]
pub struct DualboxConfig {
    /// `DualboxCheckMaxPlayersPerIP` — characters per IP allowed in game at
    /// once (0 here: unlimited). Read at character select.
    pub max_players_per_ip: i32,
    /// `address,extra;address,extra…`: addresses that may have more characters than the
    /// limit, and how many more.
    pub whitelist: HashMap<String, i32>,
}

impl DualboxConfig {
    pub fn load_from(root: &str) -> Self {
        Self::from_parser(&PropertiesParser::load_rel(root, DUALBOX_CHECK_CONFIG_FILE))
    }

    pub fn from_parser(p: &PropertiesParser) -> Self {
        let whitelist = parse_whitelist(&p.get_string("DualboxCheckWhitelist", "127.0.0.1,0"));
        Self {
            max_players_per_ip: p.get_int("DualboxCheckMaxPlayersPerIP", 0),
            whitelist,
        }
    }
}

/// Malformed entries are skipped with a warning.
fn parse_whitelist(raw: &str) -> HashMap<String, i32> {
    let mut out = HashMap::new();
    for entry in raw.split(';') {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        match entry.split_once(',') {
            Some((addr, num)) => match num.trim().parse::<i32>() {
                Ok(extra) => {
                    out.insert(addr.trim().to_string(), extra);
                }
                Err(_) => tracing::warn!("DualboxCheck: invalid whitelist count in '{entry}'."),
            },
            None => tracing::warn!("DualboxCheck: invalid whitelist entry '{entry}'."),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whitelist_parses_pairs_and_skips_junk() {
        let wl = parse_whitelist("127.0.0.1,2;10.0.0.5,1;bogus;10.0.0.6,x");
        assert_eq!(wl.get("127.0.0.1"), Some(&2));
        assert_eq!(wl.get("10.0.0.5"), Some(&1));
        assert!(!wl.contains_key("bogus"), "no separator → skipped");
        assert!(!wl.contains_key("10.0.0.6"), "non-numeric count → skipped");
    }
}
