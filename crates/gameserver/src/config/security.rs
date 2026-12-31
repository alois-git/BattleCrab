//! `Security.ini`: protection against clients that open too many connections or send too
//! many packets.
//!
//! The connections pass all packets on to the game thread, and that queue has no limit. A
//! client could otherwise fill the memory of the server. There are three limits:
//!
//! - the packets per second of one connection,
//! - the number of connections from one address and how fast they follow each other,
//! - the time until a new connection must have logged in. Addresses that miss it repeatedly
//!   are banned (`game_loop::net::auth_guard`).
//!
//! `FloodProtector.ini` limits single actions of players instead.

use commons::config::PropertiesParser;

pub const SECURITY_CONFIG_FILE: &str = "config/Security.ini";

#[derive(Debug, Clone)]
pub struct SecurityConfig {
    /// Master switch for the per-IP accept-time rules below.
    pub enable_connection_flood_protection: bool,
    /// The most connections from one address. An internet café is one address, so this
    /// should not be small.
    pub max_connections_per_ip: i32,
    /// With more connections than this from one address, a new one must wait
    /// `normal_connection_time` after the last.
    pub fast_connection_limit: i32,
    /// In milliseconds.
    pub normal_connection_time: i64,
    /// Two connections from one address must be at least this many milliseconds apart.
    /// Relax this first if real players share an address.
    pub fast_connection_time: i64,

    /// Master switch for the per-connection inbound packet rate.
    pub enable_packet_rate_limit: bool,
    /// A connection that sends more packets than this per second is closed. A busy client
    /// sends a few dozen at most.
    pub max_packets_per_second: u32,

    /// Milliseconds a new connection has to authenticate (`AuthLogin`
    /// confirmed by the login server) before it is dropped. `0` disables the
    /// deadline, and with it the strikes below.
    pub unauthenticated_timeout_ms: u64,
    /// Dropped-for-silence connections from one address, within
    /// `unauthenticated_strike_window_ms`, that put the address on the IP ban
    /// list. `0` drops but never bans.
    pub unauthenticated_strikes_before_ban: u32,
    /// How far back strikes count.
    pub unauthenticated_strike_window_ms: u64,
    /// Length of the automatic ban, in minutes; `0` is permanent.
    pub unauthenticated_ban_minutes: i64,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            enable_connection_flood_protection: true,
            max_connections_per_ip: 100,
            fast_connection_limit: 15,
            normal_connection_time: 700,
            fast_connection_time: 350,
            enable_packet_rate_limit: true,
            max_packets_per_second: 300,
            unauthenticated_timeout_ms: 5_000,
            unauthenticated_strikes_before_ban: 5,
            unauthenticated_strike_window_ms: 10 * 60_000,
            unauthenticated_ban_minutes: 0,
        }
    }
}

impl SecurityConfig {
    pub fn load_from(root: &str) -> Self {
        Self::from_parser(&PropertiesParser::load_rel(root, SECURITY_CONFIG_FILE))
    }

    pub fn from_parser(p: &PropertiesParser) -> Self {
        let d = Self::default();
        Self {
            enable_connection_flood_protection: p.get_bool(
                "EnableConnectionFloodProtection",
                d.enable_connection_flood_protection,
            ),
            max_connections_per_ip: p.get_int("MaxConnectionsPerIP", d.max_connections_per_ip),
            fast_connection_limit: p.get_int("FastConnectionLimit", d.fast_connection_limit),
            normal_connection_time: p
                .get_int("NormalConnectionTime", d.normal_connection_time as i32)
                as i64,
            fast_connection_time: p.get_int("FastConnectionTime", d.fast_connection_time as i32)
                as i64,
            enable_packet_rate_limit: p
                .get_bool("EnablePacketRateLimit", d.enable_packet_rate_limit),
            max_packets_per_second: p
                .get_int("MaxPacketsPerSecond", d.max_packets_per_second as i32)
                .max(0) as u32,
            unauthenticated_timeout_ms: p
                .get_long(
                    "UnauthenticatedTimeout",
                    d.unauthenticated_timeout_ms as i64,
                )
                .max(0) as u64,
            unauthenticated_strikes_before_ban: p
                .get_int(
                    "UnauthenticatedStrikesBeforeBan",
                    d.unauthenticated_strikes_before_ban as i32,
                )
                .max(0) as u32,
            unauthenticated_strike_window_ms: p
                .get_long(
                    "UnauthenticatedStrikeWindow",
                    d.unauthenticated_strike_window_ms as i64,
                )
                .max(0) as u64,
            unauthenticated_ban_minutes: p
                .get_long("UnauthenticatedBanMinutes", d.unauthenticated_ban_minutes)
                .max(0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parser(body: &str) -> PropertiesParser {
        PropertiesParser::from_content("Security.ini", body)
    }

    #[test]
    fn an_absent_file_leaves_the_protection_on_with_the_java_values() {
        let cfg = SecurityConfig::from_parser(&parser(""));
        assert!(cfg.enable_connection_flood_protection);
        assert!(cfg.enable_packet_rate_limit);
        assert_eq!(cfg.max_connections_per_ip, 100);
        assert_eq!(cfg.fast_connection_limit, 15);
        assert_eq!(cfg.normal_connection_time, 700);
        assert_eq!(cfg.fast_connection_time, 350);
        // Five seconds to authenticate; five misses in ten minutes bans.
        assert_eq!(cfg.unauthenticated_timeout_ms, 5_000);
        assert_eq!(cfg.unauthenticated_strikes_before_ban, 5);
        assert_eq!(cfg.unauthenticated_strike_window_ms, 600_000);
        assert_eq!(cfg.unauthenticated_ban_minutes, 0);
    }

    #[test]
    fn an_operator_can_turn_both_halves_off_independently() {
        let cfg = SecurityConfig::from_parser(&parser(
            "EnableConnectionFloodProtection = False\nMaxPacketsPerSecond = 1000\n",
        ));
        assert!(!cfg.enable_connection_flood_protection);
        assert!(
            cfg.enable_packet_rate_limit,
            "the packet limit has its own switch"
        );
        assert_eq!(cfg.max_packets_per_second, 1000);
    }
}
