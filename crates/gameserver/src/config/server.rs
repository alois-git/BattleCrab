//! `Server.ini`, `Database.ini` and `Threads.ini` — CT_0's `ServerConfig`,
//! `DatabaseConfig` and `ThreadConfig`.
//!
//! # Keys with no field here, and why each one has none
//!
//! * **`Driver`** (Database.ini) — a JDBC driver class name. This server picks
//!   the backend from the `URL` scheme (`commons::db`), so there is no class
//!   to name.
//! * **`MySqlBinLocation`** (Database.ini) — where `mysqldump` lives. There is
//!   no MySQL here, and `BackupDatabase` is `False` besides.
//! * **`KickMissingHWID`** (False) and **`MaxPlayersPerHWID`** (0) — both gate
//!   on `client.getHardwareInfo()`, which is only ever set by
//!   `RequestHardWareInfo`, an Ex packet this chronicle's client does not
//!   send. With no fingerprint to compare, and both keys off, they are inert
//!   in Java too.
//! * **`PrecautionaryRestartCpu`** (True) and **`PrecautionaryRestartMemory`**
//!   (False) — read only by `PrecautionaryRestartManager`, which `GameServer`
//!   creates only when `PrecautionaryRestartEnabled` is set. That key is
//!   **False** in the dist, so neither value is ever read. The three keys that
//!   *are* fields below (`PrecautionaryRestartEnabled`/`Percentage`/`Delay`)
//!   are carried so that switching it on is a change in one place.
//! * **`PrecautionaryRestartChecks`** (True) — assigned to a field that nothing
//!   reads, in Java as much as here.

use commons::config::PropertiesParser;

/// Matches Java's constant, and is **datapack-relative**: `Config::load_from`
/// joins it onto the datapack root.
///
/// Unlike the Java server (whose start scripts `cd` into `dist/game`), this one
/// does not change its working directory. Datapack-relative ini values —
/// `ScriptRoot`, `GeoDataPath`, `BackupPath` — are resolved against that root
/// as the config is parsed. The SQLite `URL` is deliberately not among them:
/// it resolves against the *executable's* directory (`commons::db`), because
/// the database is shared with the login server and so must be addressed
/// neither relative to this server's datapack nor to its working directory.
pub const SERVER_CONFIG_FILE: &str = "config/Server.ini";
/// CT_0 `DatabaseConfig`: the connection string and pool size.
pub const DATABASE_CONFIG_FILE: &str = "config/Database.ini";
/// CT_0 `ThreadConfig`: the Java thread-pool sizes, kept for parity.
pub const THREADS_CONFIG_FILE: &str = "config/Threads.ini";

#[derive(Debug, Clone, Default)]
pub struct ServerConfig {
    // Network binding.
    pub gameserver_hostname: String,
    pub port_game: u16,
    pub game_server_login_host: String,
    pub game_server_login_port: u16,
    pub packet_encryption: bool,
    pub request_id: i32,
    pub accept_alternate_id: bool,

    // Database.
    pub database_url: String,
    pub database_max_connections: u32,
    pub backup_database: bool,
    pub backup_path: String,

    // Data roots.

    // Player / world limits.
    pub pet_name_template: String,
    pub clan_name_template: String,
    pub max_characters_number_per_account: i32,
    pub maximum_online_users: i32,

    // Protocol.
    pub protocol_list: Vec<i32>,
    /// Bitmask from `getServerTypeId` (Classic = 0x400). `KeyPacket` sends the
    /// `isClassic` flag as `(server_list_type & 0x400) == 0x400`.
    pub server_list_type: i32,
    pub server_list_age: i32,
    pub server_list_bracket: bool,

    // Thread pools (kept for parity/logging; the Rust runtime sizes itself).
    pub scheduled_thread_pool_size: i32,
    pub instant_thread_pool_size: i32,

    // Stability.

    // Scheduled restart.
    pub server_restart_schedule_enabled: bool,
    pub server_restart_schedule_countdown: i32,
    pub server_restart_schedule: Vec<String>,
    pub server_restart_days: Vec<i32>,
    // Precautionary restart.
}

impl ServerConfig {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(root: &str) -> Self {
        let p = PropertiesParser::load_rel(root, SERVER_CONFIG_FILE);
        let db = PropertiesParser::load_rel(root, DATABASE_CONFIG_FILE);
        let threads = PropertiesParser::load_rel(root, THREADS_CONFIG_FILE);

        let protocol_list = split_ints(&p.get_string("AllowedProtocolRevisions", "746"), ';');
        let server_restart_schedule = p
            .get_string("ServerRestartSchedule", "08:00")
            .split(',')
            .map(|s| s.trim().to_string())
            .collect();
        let server_restart_days = split_ints(p.get_string("ServerRestartDays", "4").trim(), ',');

        Self {
            gameserver_hostname: p.get_string("GameserverHostname", "0.0.0.0"),
            port_game: p.get_int("GameserverPort", 7777) as u16,
            game_server_login_port: p.get_int("LoginPort", 9014) as u16,
            game_server_login_host: p.get_string("LoginHost", "127.0.0.1"),
            packet_encryption: p.get_bool("PacketEncryption", false),
            request_id: p.get_int("RequestServerID", 1),
            accept_alternate_id: p.get_bool("AcceptAlternateID", true),
            database_url: db.get_string(
                "URL",
                "jdbc:sqlite:interlude_classic.db?journal_mode=WAL&busy_timeout=5000",
            ),
            database_max_connections: db.get_int("MaximumDatabaseConnections", 100).max(1) as u32,
            backup_database: db.get_bool("BackupDatabase", false),
            backup_path: super::datapack_path(root, &db.get_string("BackupPath", "../backup/")),
            pet_name_template: p.get_string("PetNameTemplate", ".*"),
            clan_name_template: p.get_string("ClanNameTemplate", ".*"),
            max_characters_number_per_account: p.get_int("CharMaxNumber", 7),
            maximum_online_users: p.get_int("MaximumOnlineUsers", 2000),

            protocol_list,
            server_list_type: parse_server_type(&p.get_string("ServerListType", "Free")),
            server_list_age: p.get_int("ServerListAge", 0),
            server_list_bracket: p.get_bool("ServerListBrackets", false),

            scheduled_thread_pool_size: threads.get_int("ScheduledThreadPoolSize", -1),
            instant_thread_pool_size: threads.get_int("InstantThreadPoolSize", -1),
            server_restart_schedule_enabled: p.get_bool("ServerRestartScheduleEnabled", false),
            server_restart_schedule_countdown: p.get_int("ServerRestartScheduleCountdown", 600),
            server_restart_schedule,
            server_restart_days,
        }
    }
}

/// Split on `sep` and parse the trimmed pieces as ints, skipping non-numeric
/// entries (mirrors Java's per-token `NumberFormatException`/`isDigit` skip).
fn split_ints(s: &str, sep: char) -> Vec<i32> {
    s.split(sep)
        .filter_map(|tok| tok.trim().parse::<i32>().ok())
        .collect()
}

/// Port of `Config.getServerTypeId` — comma-separated type names → bitmask.
fn parse_server_type(types: &str) -> i32 {
    let mut server_type = 0;
    for c_type in types.split(',') {
        server_type |= match c_type.trim().to_lowercase().as_str() {
            "normal" => 0x01,
            "relax" => 0x02,
            "test" => 0x04,
            "broad" => 0x08,
            "restricted" => 0x10,
            "event" => 0x20,
            "free" => 0x40,
            "world" => 0x100,
            "new" => 0x200,
            "classic" => 0x400,
            _ => 0,
        };
    }
    server_type
}
