//! Audit records: who logged in, chatted, moved items, enchanted, used a GM command.
//!
//! Unlike diagnostic lines ([`crate::logging`]), an audit record is never dropped. It may
//! be read months later to answer "this player says his +12 weapon vanished". When the
//! queue is full the caller waits, and a shutdown writes everything that is queued.
//!
//! The records are JSON lines in files under `log/audit/`, not rows in the game database.
//! SQLite allows one writer at a time, so an insert could block the game for seconds, and
//! old files are easier to delete than old rows.
//!
//! Each record holds the character name and the account as they were at that time, so a
//! later rename does not change history.

use std::collections::HashMap;
use std::io::Write;
use std::sync::OnceLock;
use std::sync::mpsc::{SyncSender, TrySendError, sync_channel};
use std::thread::JoinHandle;

use serde_json::Value;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use tracing_appender::rolling::{RollingFileAppender, Rotation};

use crate::config::PropertiesParser;

/// The audit categories, one file each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    /// Connect, disconnect, login, logout, character create/delete/restore.
    Accounting,
    /// Public and private chat.
    Chat,
    /// Changes of an item's owner or count.
    Item,
    /// Attempts to enchant an item or a skill.
    Enchant,
    /// Olympiad match results.
    Olympiad,
    /// A player did something the client cannot do. Written together with the punishment
    /// that `DefaultPunish` sets.
    Illegal,
    /// GM commands.
    GmAudit,
}

impl Category {
    pub const ALL: [Category; 7] = [
        Self::Accounting,
        Self::Chat,
        Self::Item,
        Self::Enchant,
        Self::Olympiad,
        Self::Illegal,
        Self::GmAudit,
    ];

    /// The file name without date and extension.
    pub fn file_stem(self) -> &'static str {
        match self {
            Self::Accounting => "accounting",
            Self::Chat => "chat",
            Self::Item => "item",
            Self::Enchant => "enchant",
            Self::Olympiad => "olympiad",
            Self::Illegal => "audit",
            Self::GmAudit => "gmaudit",
        }
    }
}

/// The `Audit…` settings of `Logging.ini`.
#[derive(Debug, Clone)]
pub struct AuditConfig {
    pub enable: bool,
    /// Directory of the audit files, relative to the server's data folder.
    pub directory: String,
    /// How many daily files to keep. This is much longer than for diagnostic logs, because
    /// support questions come late.
    pub retention: usize,
    /// Bounded queue depth before a writer stall starts blocking callers.
    pub queue_capacity: usize,
}

impl Default for AuditConfig {
    fn default() -> Self {
        Self {
            enable: true,
            directory: "log/audit".to_string(),
            retention: 180,
            queue_capacity: 16_384,
        }
    }
}

impl AuditConfig {
    /// Reads the `Audit…` settings from the `Logging.ini` of the server.
    pub fn load(root: &str) -> Self {
        Self::from_parser(&PropertiesParser::load_rel(
            root,
            crate::logging::LOGGING_CONFIG_FILE,
        ))
    }

    pub fn from_parser(p: &PropertiesParser) -> Self {
        let d = Self::default();
        Self {
            enable: p.get_bool("AuditEnable", d.enable),
            directory: p.get_string("AuditDirectory", &d.directory),
            retention: p.get_int("AuditRetention", d.retention as i32).max(0) as usize,
            queue_capacity: p
                .get_int("AuditQueueCapacity", d.queue_capacity as i32)
                .max(1) as usize,
        }
    }
}

enum Msg {
    Line(Category, String),
    Shutdown,
}

struct Sink {
    tx: SyncSender<Msg>,
}

static SINK: OnceLock<Sink> = OnceLock::new();

/// How often a caller had to wait because the queue was full. The dashboard shows it.
fn blocked() -> &'static crate::metrics::Counter {
    static C: OnceLock<crate::metrics::Counter> = OnceLock::new();
    C.get_or_init(|| crate::metrics::counter("audit_blocked"))
}

/// Records written to disk since start.
fn written() -> &'static crate::metrics::Counter {
    static C: OnceLock<crate::metrics::Counter> = OnceLock::new();
    C.get_or_init(|| crate::metrics::counter("audit_written"))
}

/// Joins the writer thread on drop so queued records reach disk.
///
/// Hold it for the life of the process, exactly like the logging guard.
#[must_use = "dropping the guard stops the audit writer and loses queued records"]
pub struct AuditGuard {
    handle: Option<JoinHandle<()>>,
}

impl Drop for AuditGuard {
    fn drop(&mut self) {
        if let Some(sink) = SINK.get() {
            // Best-effort: if the writer already died the send fails and the
            // join below returns immediately.
            let _ = sink.tx.send(Msg::Shutdown);
        }
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Starts the audit writer. Call once, after [`crate::logging::init`] so that
/// any complaint here has somewhere to go.
pub fn init(root: &str, config: &AuditConfig) -> AuditGuard {
    if !config.enable {
        tracing::info!("audit: disabled by AuditEnable");
        return AuditGuard { handle: None };
    }
    // Registered up front so both series read `0` from the first sample
    // rather than appearing only once something happens.
    written();
    blocked();

    let relative_dir = format!("{root}{}", config.directory);
    if let Err(e) = std::fs::create_dir_all(&relative_dir) {
        tracing::error!("audit: could not create {relative_dir}: {e} — audit records are OFF");
        return AuditGuard { handle: None };
    }
    // Absolute, for the same reason as the diagnostic log: `tracing-appender`
    // joins the directory onto the symlink target, so a relative directory
    // yields a dangling link.
    let dir = std::fs::canonicalize(&relative_dir)
        .map(|p| p.display().to_string())
        .unwrap_or(relative_dir);

    let (tx, rx) = sync_channel::<Msg>(config.queue_capacity);
    let retention = config.retention;
    let writer_dir = dir.clone();

    let handle = std::thread::Builder::new()
        .name("audit-writer".to_string())
        .spawn(move || {
            let mut files: HashMap<Category, RollingFileAppender> = HashMap::new();
            while let Ok(msg) = rx.recv() {
                let (category, line) = match msg {
                    Msg::Line(c, l) => (c, l),
                    Msg::Shutdown => break,
                };
                let file = match files.entry(category) {
                    std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                    std::collections::hash_map::Entry::Vacant(e) => {
                        match open_appender(&writer_dir, category, retention) {
                            Ok(f) => e.insert(f),
                            Err(err) => {
                                tracing::error!(
                                    "audit: cannot open the {} file: {err}",
                                    category.file_stem()
                                );
                                continue;
                            }
                        }
                    }
                };
                if let Err(e) = writeln!(file, "{line}") {
                    tracing::error!("audit: write to {} failed: {e}", category.file_stem());
                } else {
                    written().incr();
                }
            }
            // Drain whatever is still queued behind the shutdown marker.
            while let Ok(Msg::Line(category, line)) = rx.try_recv() {
                if let Some(file) = files.get_mut(&category) {
                    let _ = writeln!(file, "{line}");
                }
            }
        })
        .ok();

    if handle.is_some() {
        let _ = SINK.set(Sink { tx });
        tracing::info!(dir = %dir, retention, "audit records enabled");
    } else {
        tracing::error!("audit: could not spawn the writer thread — audit records are OFF");
    }
    AuditGuard { handle }
}

/// Writes one record and adds its `ts` field. `value` should be a JSON object.
///
/// This can block: when the queue is full it waits for the writer. It does nothing when the
/// sink was never started, as in tests and tools.
pub fn record(category: Category, mut value: Value) {
    let Some(sink) = SINK.get() else {
        return;
    };
    if let Value::Object(map) = &mut value {
        map.insert("ts".to_string(), Value::String(timestamp()));
    }
    let line = value.to_string();
    match sink.tx.try_send(Msg::Line(category, line)) {
        Ok(()) => {}
        Err(TrySendError::Full(msg)) => {
            blocked().incr();
            // Deliberately blocking. Dropping here would silently lose exactly
            // the record someone will ask for later.
            let _ = sink.tx.send(msg);
        }
        // The writer is gone; nothing useful left to do.
        Err(TrySendError::Disconnected(_)) => {}
    }
}

fn open_appender(
    dir: &str,
    category: Category,
    retention: usize,
) -> Result<RollingFileAppender, tracing_appender::rolling::InitError> {
    let stem = category.file_stem();
    let builder = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix(stem)
        .filename_suffix("ndjson")
        .max_log_files(retention);
    #[cfg(unix)]
    let builder = builder.latest_symlink(format!("{stem}.ndjson"));
    builder.build(dir)
}

fn timestamp() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_else(|_| "unknown".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn categories_have_distinct_java_matching_stems() {
        let mut stems: Vec<&str> = Category::ALL.iter().map(|c| c.file_stem()).collect();
        stems.sort_unstable();
        let count = stems.len();
        stems.dedup();
        assert_eq!(stems.len(), count, "two categories share a filename");
        assert!(stems.contains(&"accounting"));
        assert!(stems.contains(&"gmaudit"));
        assert!(stems.contains(&"audit"));
    }

    #[test]
    fn record_without_init_is_a_no_op() {
        // Must not panic: most tests never start the sink.
        record(Category::Chat, serde_json::json!({"msg": "hello"}));
    }

    #[test]
    fn config_defaults_keep_audit_far_longer_than_diagnostics() {
        let config = AuditConfig::default();
        assert!(config.enable);
        assert!(
            config.retention > 30,
            "audit retention is a support window, not a debugging one"
        );
    }

    #[test]
    fn config_parses_and_clamps() {
        let p = PropertiesParser::from_content(
            "Logging.ini",
            "AuditEnable = False\nAuditRetention = -1\nAuditQueueCapacity = 0\n",
        );
        let config = AuditConfig::from_parser(&p);
        assert!(!config.enable);
        assert_eq!(config.retention, 0);
        assert_eq!(config.queue_capacity, 1);
    }

    #[test]
    fn timestamps_are_rfc3339() {
        let ts = timestamp();
        assert!(ts.contains('T'), "not RFC3339: {ts}");
        assert!(ts.ends_with('Z'), "should be UTC: {ts}");
    }
}
