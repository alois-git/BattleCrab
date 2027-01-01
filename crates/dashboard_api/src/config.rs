//! The dashboard's settings, from `dist/game/config/Dashboard.ini`.
//!
//! An environment variable can override every key. Its name comes from the path of the
//! file, for example `DIST_GAME_CONFIG_DASHBOARD_SESSIONSECRET`, so moving the file changes
//! the names.

use commons::config::PropertiesParser;

pub const DASHBOARD_CONFIG_FILE: &str = "dist/game/config/Dashboard.ini";

/// The only source of the session signing key. It cannot be set in the config file, so that
/// it cannot leak through that file.
pub const SESSION_SECRET_ENV: &str = "DASHBOARD_SESSION_SECRET";

/// The shortest signing key that is accepted. 32 hex characters are 128 bits. `openssl rand
/// -hex 32` makes 64.
pub const MIN_SESSION_SECRET_LEN: usize = 32;

/// The signing key of debug builds when `$DASHBOARD_SESSION_SECRET` is not set. It is
/// constant, so sessions survive a rebuild. Release builds never use it: they refuse to
/// start without the variable.
pub const DEBUG_FALLBACK_SESSION_SECRET: &str =
    "battlecrab-debug-build-fallback-secret-do-not-use-in-production";

/// All mail settings come from the environment and not from `Dashboard.ini`. That file is
/// committed, so it must not hold secrets, and a missing variable is reported at boot.
///
/// With Amazon SES, the username and password are SES SMTP credentials (SES console, SMTP
/// settings, Create SMTP credentials), not AWS access keys.
pub const SMTP_HOST_ENV: &str = "DASHBOARD_SMTP_HOST";
pub const SMTP_PORT_ENV: &str = "DASHBOARD_SMTP_PORT";
pub const SMTP_FROM_ENV: &str = "DASHBOARD_SMTP_FROM";
pub const SMTP_USERNAME_ENV: &str = "DASHBOARD_SMTP_USERNAME";
pub const SMTP_PASSWORD_ENV: &str = "DASHBOARD_SMTP_PASSWORD";

/// Every SMTP variable, for the boot diagnostics. Kept in one place so a newly
/// added one cannot be left out of the "what is missing" report.
pub const SMTP_ENV_VARS: [&str; 5] = [
    SMTP_HOST_ENV,
    SMTP_PORT_ENV,
    SMTP_FROM_ENV,
    SMTP_USERNAME_ENV,
    SMTP_PASSWORD_ENV,
];

/// Mail settings that no longer belong in the ini file. They are ignored, and the server
/// warns about them.
pub const OBSOLETE_SMTP_INI_KEYS: [&str; 6] = [
    "SmtpHost",
    "SmtpPort",
    "SmtpFrom",
    "SmtpUsername",
    "SmtpPassword",
    "SmtpUser",
];

/// Default envelope sender, used when `DASHBOARD_SMTP_FROM` is unset.
const DEFAULT_SMTP_FROM: &str = "BattleCrab <no-reply@battlecrab.com>";

/// The secret key of Cloudflare Turnstile. It comes only from the environment, because
/// `Dashboard.ini` is committed. When it is not set, the captcha is off and `main` warns at
/// boot.
///
/// The public site key belongs to the website's build (`TURNSTILE_SITE_KEY` in
/// `web/dashboard/build.ts`).
pub const TURNSTILE_SECRET_ENV: &str = "DASHBOARD_TURNSTILE_SECRET";

#[derive(Clone)]
pub struct DashboardConfig {
    pub bind_address: String,
    pub port: u16,

    /// `AdminBindAddress` and `AdminPort`: where the admin page listens. Port 0 turns it off.
    pub admin_bind_address: String,
    pub admin_port: u16,

    /// `StatusChannelAddress`: the login server's status channel (`host:port`). When it is
    /// empty, `/server/status` always reports offline.
    ///
    /// The database cannot answer this, because a crashed game server leaves its characters
    /// marked as online.
    pub status_channel_address: String,

    /// `MonitorTargets`: the monitor channels of the servers as `service=host:port`,
    /// separated by commas (`docs/MONITORING.md` §4). When it is empty, nothing is polled
    /// and `/admin/monitor` answers 503.
    pub monitor_targets: String,
    /// `MetricsDatabase`: the SQLite file for the samples (§3). A relative path starts at
    /// the folder of the program, not at the working directory, as for the `URL` of the
    /// game database.
    pub metrics_database: String,
    /// `MetricsPollSeconds`: how often the servers are asked for samples.
    pub metrics_poll_seconds: u64,
    /// `MetricsRetentionDays`: older samples are deleted every hour.
    pub metrics_retention_days: u64,

    /// `LogSearchEnabled`: whether admins can search the log files (`docs/MONITORING.md`
    /// §6). Otherwise `/admin/logs` answers 503.
    pub log_search_enabled: bool,
    /// `LogSearchMaxBytes`: how many bytes one search can read.
    pub log_search_max_bytes: u64,
    /// `LogSearchTimeoutMs`: how long one search can take.
    pub log_search_timeout_ms: u64,
    /// `LogSearchConcurrency`: how many searches can run at once. Further ones get a 429.
    pub log_search_concurrency: usize,

    /// The API's own public origin (e.g. `https://api.battlecrab.com`).
    /// Only decides whether session cookies get the `Secure` flag.
    pub public_base_url: String,

    /// The address of the website, such as `https://battlecrab.com`. The links in mails
    /// must lead there and not to the API at `public_base_url`, which has no pages.
    pub site_base_url: String,

    /// The websites that may call this API with a login cookie. `cors::OriginPolicy` parses
    /// the list.
    ///
    /// A plain domain means that domain and its subdomains over HTTPS. An entry with a
    /// scheme must match exactly. There is no wildcard, because any website could then use
    /// a logged-in user's account.
    pub allowed_origins: String,

    /// The game server's data root (the directory holding `data/`), for the
    /// item definitions the character-items endpoint enriches from. Empty
    /// disables the catalog; items then come back with placeholder names.
    pub game_data_dir: String,

    /// Must be the database that the login and game servers use. In a copy, nobody could
    /// log in with the new accounts.
    pub database_url: String,
    pub database_max_connections: u32,

    /// The key that signs session cookies and the links in mails.
    ///
    /// It comes only from the environment variable `DASHBOARD_SESSION_SECRET`, never from
    /// the committed `Dashboard.ini`. It must stay the same across restarts: a new key ends
    /// every session and breaks every open link.
    pub session_secret: String,
    pub session_ttl_days: i64,

    pub registration_enabled: bool,
    pub min_password_length: usize,
    pub max_password_length: usize,
    pub max_login_length: usize,

    /// How many game accounts one master account may have. Without a limit one user could
    /// fill the `accounts` table. It also limits how many characters a player can have
    /// online at once.
    pub max_game_accounts: usize,

    /// Login attempts per account/IP before the limiter starts rejecting.
    /// Load-bearing: the password hash is unsalted SHA-1 (see DASHBOARD.md
    /// §5.2), so throttling is the primary defence against online guessing.
    pub login_rate_limit: u32,
    pub login_rate_window_secs: u64,

    /// The `accounts.accessLevel` that a master account needs for the `/admin` API. The
    /// default is 100, which is "Master" in AccessLevels.xml.
    ///
    /// The dashboard cannot grant this. Someone with database access has to run `UPDATE
    /// accounts SET accessLevel = 100 WHERE login IS NULL AND email = '…'`.
    pub admin_access_level: i32,

    /// The address of the SMTP server, such as `email-smtp.eu-west-1.amazonaws.com`. If it
    /// is empty, no mails are sent and the links are logged (see `mail`).
    pub smtp_host: String,
    /// 587/25/2587 use STARTTLS; 465/2465 are TLS from the first byte. `mail`
    /// picks the right mode from this number.
    pub smtp_port: u16,
    /// Envelope sender. Must be an identity verified in SES, in production as
    /// well as in the sandbox.
    pub smtp_from: String,
    /// From `DASHBOARD_SMTP_USERNAME`, never from the settings file.
    pub smtp_username: String,
    /// From `DASHBOARD_SMTP_PASSWORD`, never from the settings file.
    pub smtp_password: String,

    /// From `DASHBOARD_TURNSTILE_SECRET`, never from the settings file. If it is empty,
    /// there is no captcha (see `turnstile`).
    pub turnstile_secret: String,
}

impl DashboardConfig {
    pub fn load() -> Self {
        let p = PropertiesParser::load(DASHBOARD_CONFIG_FILE);

        // Mail settings in the ini file do nothing. Report them, because someone may be
        // editing them in vain, or may have committed a password.
        for key in OBSOLETE_SMTP_INI_KEYS {
            if p.contains_key(key) {
                tracing::error!(
                    "{} defines {key} — it is IGNORED. All SMTP settings come from the \
                     environment now ({}). Remove the key{}",
                    DASHBOARD_CONFIG_FILE,
                    SMTP_ENV_VARS.join(", "),
                    if key.contains("assword") || key.contains("ser") {
                        ", and rotate the credential if it was ever committed."
                    } else {
                        "."
                    },
                );
            }
        }

        if p.contains_key("SessionSecret") {
            tracing::error!(
                "{} defines SessionSecret — it is IGNORED (the secret comes from ${} only). \
                 Remove the key, and rotate the value if it was ever committed.",
                DASHBOARD_CONFIG_FILE,
                SESSION_SECRET_ENV,
            );
        }

        if p.contains_key("TurnstileSecret") {
            tracing::error!(
                "{} defines TurnstileSecret — it is IGNORED (the secret comes from ${} only). \
                 Remove the key, and rotate the value if it was ever committed.",
                DASHBOARD_CONFIG_FILE,
                TURNSTILE_SECRET_ENV,
            );
        }

        Self {
            bind_address: p.get_string("BindAddress", "0.0.0.0"),
            port: p.get_int("Port", 8080) as u16,
            admin_bind_address: p.get_string("AdminBindAddress", "127.0.0.1"),
            admin_port: p.get_int("AdminPort", 8081) as u16,
            public_base_url: p.get_string("PublicBaseUrl", "http://localhost:8080"),
            site_base_url: p.get_string("SiteBaseUrl", "https://battlecrab.com"),
            allowed_origins: p.get_string("AllowedOrigins", "battlecrab.com"),

            game_data_dir: p.get_string("GameDataDir", "dist/game"),

            // The keys have the same names as in `LoginServer.ini`, so the values can be
            // copied.
            database_url: p.get_string(
                "URL",
                "jdbc:sqlite:battlecrab.db?journal_mode=WAL&busy_timeout=5000",
            ),
            status_channel_address: p.get_string("StatusChannelAddress", "127.0.0.1:7778"),
            // The defaults are the default ports in each server's `Monitor.ini`.
            monitor_targets: p.get_string(
                "MonitorTargets",
                "game_server=127.0.0.1:7779,login_server=127.0.0.1:7780",
            ),
            metrics_database: p.get_string("MetricsDatabase", "metrics.db"),
            metrics_poll_seconds: p.get_int("MetricsPollSeconds", 5).max(1) as u64,
            metrics_retention_days: p.get_int("MetricsRetentionDays", 7).max(1) as u64,
            log_search_enabled: p.get_bool("LogSearchEnabled", true),
            log_search_max_bytes: p.get_long("LogSearchMaxBytes", 256 * 1024 * 1024).max(1) as u64,
            log_search_timeout_ms: p.get_long("LogSearchTimeoutMs", 3000).max(1) as u64,
            log_search_concurrency: p.get_int("LogSearchConcurrency", 2).max(1) as usize,
            database_max_connections: p.get_int("MaximumDatabaseConnections", 5).max(1) as u32,

            // Deliberately NOT p.get_string: the value must never be readable
            // from the committed config file. See `SESSION_SECRET_ENV`.
            session_secret: std::env::var(SESSION_SECRET_ENV).unwrap_or_else(|_| {
                if cfg!(debug_assertions) {
                    tracing::warn!(
                        "${SESSION_SECRET_ENV} not set — using the fixed debug-build \
                         fallback key. Fine for local dev; release builds refuse to boot."
                    );
                    DEBUG_FALLBACK_SESSION_SECRET.to_string()
                } else {
                    // Left empty so validate_session_secret() fails the boot
                    // with its full explanation.
                    String::new()
                }
            }),
            session_ttl_days: p.get_long("SessionTtlDays", 7),

            registration_enabled: p.get_bool("RegistrationEnabled", true),
            min_password_length: p.get_int("MinPasswordLength", 8) as usize,
            // The database has room for more, but the login window of the client does not.
            // The limit has not been checked with the real client yet (DASHBOARD.md §12,
            // question 5).
            max_password_length: p.get_int("MaxPasswordLength", 45) as usize,
            max_login_length: p.get_int("MaxLoginLength", 45) as usize,
            // `.max(1)`: zero would make the feature unreachable while looking
            // like a configured value rather than a mistake.
            max_game_accounts: p.get_int("MaxGameAccounts", 5).max(1) as usize,

            login_rate_limit: p.get_int("LoginRateLimit", 10) as u32,
            login_rate_window_secs: p.get_long("LoginRateWindowSecs", 300) as u64,

            // `.max(1)`: zero or negative would make every ordinary account an
            // admin, which is the one direction this knob must never fail in.
            admin_access_level: p.get_int("AdminAccessLevel", 100).max(1),

            // All SMTP settings come from the environment, see [`SMTP_HOST_ENV`].
            smtp_host: std::env::var(SMTP_HOST_ENV).unwrap_or_default(),
            // Report a wrong port, so that a typo does not go unnoticed.
            smtp_port: match std::env::var(SMTP_PORT_ENV) {
                Ok(v) if !v.trim().is_empty() => v.trim().parse().unwrap_or_else(|_| {
                    tracing::error!("${SMTP_PORT_ENV} is not a port number: {v:?} — using 587");
                    587
                }),
                _ => 587,
            },
            smtp_from: std::env::var(SMTP_FROM_ENV)
                .ok()
                .filter(|v| !v.trim().is_empty())
                .unwrap_or_else(|| DEFAULT_SMTP_FROM.to_string()),
            smtp_username: std::env::var(SMTP_USERNAME_ENV).unwrap_or_default(),
            smtp_password: std::env::var(SMTP_PASSWORD_ENV).unwrap_or_default(),

            // Environment-only, like the session secret. Empty = disabled.
            turnstile_secret: std::env::var(TURNSTILE_SECRET_ENV).unwrap_or_default(),
        }
    }
}

/// Says why a session secret cannot be used, if so. This stops the start, because with a
/// weak key anyone could forge sessions and reset links.
pub fn validate_session_secret(secret: &str) -> Result<(), String> {
    if secret.is_empty() {
        return Err(format!(
            "${SESSION_SECRET_ENV} is not set.\n\n\
             The session signing key is read from the environment only — never from \
             {DASHBOARD_CONFIG_FILE}, which is committed to the repository.\n\n\
             Generate one:    openssl rand -hex 32\n\
             Then export it:  {SESSION_SECRET_ENV}=<value>\n\n\
             It must stay the same across restarts; changing it invalidates every session \
             and every outstanding password-reset link."
        ));
    }

    if secret.chars().count() < MIN_SESSION_SECRET_LEN {
        return Err(format!(
            "${SESSION_SECRET_ENV} is too short ({} chars, minimum {MIN_SESSION_SECRET_LEN}).\n\
             A short key can be brute-forced, which would let an attacker forge session \
             cookies and password-reset links.\n\n\
             Generate one:    openssl rand -hex 32",
            secret.chars().count(),
        ));
    }

    Ok(())
}

#[cfg(test)]
mod secret_tests {
    use super::*;

    #[test]
    fn rejects_an_empty_secret() {
        let err = validate_session_secret("").unwrap_err();
        assert!(err.contains(SESSION_SECRET_ENV));
        // The message has to say how to produce one, not just that it is wrong.
        assert!(err.contains("openssl rand -hex 32"));
    }

    #[test]
    fn the_debug_fallback_passes_validation() {
        // If this ever fails, debug builds would boot straight into the FATAL
        // path the fallback exists to avoid.
        assert!(validate_session_secret(DEBUG_FALLBACK_SESSION_SECRET).is_ok());
    }

    #[test]
    fn rejects_a_short_secret() {
        assert!(validate_session_secret("tooshort").is_err());
        assert!(validate_session_secret(&"a".repeat(MIN_SESSION_SECRET_LEN - 1)).is_err());
    }

    #[test]
    fn accepts_a_secret_at_or_above_the_floor() {
        assert!(validate_session_secret(&"a".repeat(MIN_SESSION_SECRET_LEN)).is_ok());
        // What `openssl rand -hex 32` actually emits.
        assert!(validate_session_secret(&"0123456789abcdef".repeat(4)).is_ok());
    }

    /// The shipped ini file must not contain mail settings, because the server ignores them
    /// there.
    #[test]
    fn the_shipped_ini_defines_no_smtp_keys() {
        let ini = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../dist/game/config/Dashboard.ini"
        ))
        .expect("dist/game/config/Dashboard.ini should be readable");

        for line in ini.lines() {
            let line = line.trim();
            // Comments are where these keys are *documented*, which is fine.
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            for key in OBSOLETE_SMTP_INI_KEYS {
                assert!(
                    !line.starts_with(key),
                    "Dashboard.ini still defines {key} ({line:?}) — SMTP is environment-only; \
                     see {} ",
                    SMTP_ENV_VARS.join(", "),
                );
            }
            assert!(
                !line.starts_with("TurnstileSecret"),
                "Dashboard.ini defines TurnstileSecret ({line:?}) — the captcha secret is \
                 environment-only; see ${TURNSTILE_SECRET_ENV}",
            );
        }
    }

    #[test]
    fn counts_characters_not_bytes() {
        // The length is counted in characters. This text has enough bytes but not enough
        // characters.
        let short_but_multibyte = "é".repeat(MIN_SESSION_SECRET_LEN - 1);
        assert!(short_but_multibyte.len() >= MIN_SESSION_SECRET_LEN);
        assert!(validate_session_secret(&short_but_multibyte).is_err());
    }
}
