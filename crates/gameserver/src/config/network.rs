//! `Network.ini`: which packets are dropped when a client is too slow. Only the two keys
//! for this are used.

use commons::config::PropertiesParser;

pub const NETWORK_CONFIG_FILE: &str = "config/Network.ini";

#[derive(Debug, Clone)]
pub struct NetworkConfig {
    /// Drops unimportant packets (see `network::can_be_dropped`) when too many are waiting
    /// for one client.
    pub drop_packets: bool,
    /// How many packets must wait for one client before some are dropped.
    pub drop_packet_threshold: usize,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            drop_packets: false,
            drop_packet_threshold: 250,
        }
    }
}

impl NetworkConfig {
    pub fn load_from(root: &str) -> Self {
        Self::from_parser(&PropertiesParser::load_rel(root, NETWORK_CONFIG_FILE))
    }

    pub fn from_parser(p: &PropertiesParser) -> Self {
        let d = Self::default();
        Self {
            drop_packets: p.get_bool("DropPackets", d.drop_packets),
            drop_packet_threshold: p
                .get_int("DropPacketThreshold", d.drop_packet_threshold as i32)
                .max(0) as usize,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parser(body: &str) -> PropertiesParser {
        PropertiesParser::from_content("Network.ini", body)
    }

    #[test]
    fn an_absent_file_mirrors_javas_code_defaults() {
        let cfg = NetworkConfig::from_parser(&parser(""));
        assert!(!cfg.drop_packets);
        assert_eq!(cfg.drop_packet_threshold, 250);
    }

    #[test]
    fn the_dist_values_are_read() {
        let cfg =
            NetworkConfig::from_parser(&parser("DropPackets = True\nDropPacketThreshold = 2500\n"));
        assert!(cfg.drop_packets);
        assert_eq!(cfg.drop_packet_threshold, 2500);
    }
}
