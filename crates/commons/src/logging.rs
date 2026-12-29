//! Diagnostic logging: JSON or text files that rotate, a console output and a separate
//! error file.
//!
//! The game thread only formats a line. A writer thread puts it in the file, so the game
//! never waits for the disk. When the writer cannot keep up, lines are dropped, and a
//! reporter thread started by [`init`] logs how many.
//!
//! To remove the cost of `debug!` and `trace!` completely, build with `--features
//! tracing/release_max_level_info`.
//!
//! Chat, GM commands and item changes must never be dropped, so they go to [`crate::audit`]
//! instead.

use std::path::Path;
use std::time::Duration;

use tracing_appender::non_blocking::{ErrorCounter, NonBlockingBuilder, WorkerGuard};
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::registry::Registry;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, Layer, fmt};

use crate::config::PropertiesParser;

/// Datapack-relative location of the logging config, alongside every other
/// `.ini` the servers read.
pub const LOGGING_CONFIG_FILE: &str = "config/Logging.ini";

/// The settings of `Logging.ini`. The defaults apply if the file is missing, so old logs
/// are deleted even then.
#[derive(Debug, Clone)]
pub struct LoggingConfig {
    /// `EnvFilter` directives for the file layer, e.g.
    /// `info,gameserver::game_loop::net=warn`. `RUST_LOG` overrides it.
    pub level: String,
    pub console_enable: bool,
    pub console_level: String,
    pub file_enable: bool,
    /// Log directory, relative to the server's data folder.
    pub directory: String,
    /// JSON lines rather than the human-readable format.
    pub json: bool,
    /// `daily`, `hourly` or `never`.
    pub rotation: String,
    /// How many rotated files to keep. `0` keeps them forever.
    pub retention: usize,
    /// Bounded channel capacity, in lines, before the writer starts dropping.
    pub buffered_lines: usize,
    /// Mirror `WARN`+ into a second, never-dropping file.
    pub error_file_enable: bool,
    /// How often to report dropped lines. `0` disables the reporter.
    pub drop_report_seconds: u64,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            console_enable: true,
            console_level: "info".to_string(),
            file_enable: true,
            directory: "log".to_string(),
            json: true,
            rotation: "daily".to_string(),
            retention: 14,
            buffered_lines: 131_072,
            error_file_enable: true,
            drop_report_seconds: 60,
        }
    }
}

impl LoggingConfig {
    /// Reads `{root}config/Logging.ini`, falling back to [`Default`] per key.
    pub fn load(root: &str) -> Self {
        Self::from_parser(&PropertiesParser::load_rel(root, LOGGING_CONFIG_FILE))
    }

    /// Reads the settings from a text instead of a file.
    pub fn from_content(content: &str) -> Self {
        Self::from_parser(&PropertiesParser::from_content(
            LOGGING_CONFIG_FILE,
            content,
        ))
    }

    fn from_parser(p: &PropertiesParser) -> Self {
        let d = Self::default();
        Self {
            level: p.get_string("Level", &d.level),
            console_enable: p.get_bool("ConsoleEnable", d.console_enable),
            console_level: p.get_string("ConsoleLevel", &d.console_level),
            file_enable: p.get_bool("FileEnable", d.file_enable),
            directory: p.get_string("Directory", &d.directory),
            json: p
                .get_string("FileFormat", if d.json { "json" } else { "plain" })
                .eq_ignore_ascii_case("json"),
            rotation: p.get_string("Rotation", &d.rotation),
            retention: p.get_int("Retention", d.retention as i32).max(0) as usize,
            buffered_lines: p.get_int("BufferedLines", d.buffered_lines as i32).max(1) as usize,
            error_file_enable: p.get_bool("ErrorFileEnable", d.error_file_enable),
            drop_report_seconds: p
                .get_int("DropReportSeconds", d.drop_report_seconds as i32)
                .max(0) as u64,
        }
    }
}

/// Keeps the writer threads alive. Hold this until the process ends: when it is dropped,
/// the waiting lines are written and every later line is lost.
#[must_use = "dropping the guard stops the log writer threads and truncates the log"]
pub struct LogGuard {
    _guards: Vec<WorkerGuard>,
}

/// Starts logging for `service` (`game_server`, `login_server`, …) with the settings of
/// `{root}config/Logging.ini`.
///
/// If the log files cannot be opened, the server still starts and logs to the console only.
pub fn init(root: &str, service: &str) -> LogGuard {
    let path = format!("{root}{LOGGING_CONFIG_FILE}");
    // Probe first: `PropertiesParser::load` reports a missing file through
    // `tracing`, and at this point there is no subscriber to receive it. An
    // absent Logging.ini is a supported configuration, not an error.
    let present = Path::new(&path).exists();
    let config = if present {
        LoggingConfig::load(root)
    } else {
        LoggingConfig::default()
    };
    init_with(&config, root, service, present)
}

/// [`init`] with the config supplied directly, for callers that build it
/// themselves.
pub fn init_with(config: &LoggingConfig, root: &str, service: &str, from_file: bool) -> LogGuard {
    let mut guards: Vec<WorkerGuard> = Vec::new();
    let mut layers: Vec<Box<dyn Layer<Registry> + Send + Sync>> = Vec::new();
    // Nothing can be logged before the logging is set up, so messages about it are
    // collected here.
    let mut notes: Vec<String> = Vec::new();

    // `RUST_LOG` wins over the ini file, so a server can be debugged without editing its
    // config.
    let (level, level_source) = match std::env::var("RUST_LOG") {
        Ok(v) if !v.trim().is_empty() => (v, "RUST_LOG"),
        _ => (config.level.clone(), "Logging.ini"),
    };

    if config.console_enable {
        layers.push(
            fmt::layer()
                .with_writer(std::io::stdout)
                .with_filter(env_filter(&config.console_level))
                .boxed(),
        );
    }

    let relative_dir = format!("{root}{}", config.directory);
    // The path must be absolute. `tracing-appender` puts the "latest" link inside the log
    // directory, so with a relative path the link would point to `log/log/<file>`, which
    // does not exist.
    let dir = match std::fs::create_dir_all(&relative_dir) {
        Ok(()) => std::fs::canonicalize(&relative_dir).ok(),
        Err(e) => {
            notes.push(format!(
                "could not create log directory {relative_dir}: {e} — file logging disabled"
            ));
            None
        }
    };
    let dir = dir.as_ref().map(|p| p.display().to_string());

    if config.file_enable
        && let Some(dir) = dir.as_deref()
    {
        let suffix = if config.json { "json" } else { "log" };
        match build_appender(dir, service, suffix, config) {
            Ok(appender) => {
                let (writer, guard) = NonBlockingBuilder::default()
                    // If the queue is full, the line is dropped. Waiting instead would stop
                    // the game thread.
                    .lossy(true)
                    .buffered_lines_limit(config.buffered_lines)
                    .thread_name(&format!("{service}-log"))
                    .finish(appender);
                guards.push(guard);
                spawn_drop_reporter(writer.error_counter(), config.drop_report_seconds);

                let filter = env_filter(&level);
                layers.push(if config.json {
                    fmt::layer()
                        .json()
                        // Span fields are the point of the JSON format here: a
                        // connection span carrying account/char/oid turns "what
                        // happened to this player" into one query.
                        .flatten_event(true)
                        .with_current_span(true)
                        .with_span_list(true)
                        .with_writer(writer)
                        .with_ansi(false)
                        .with_filter(filter)
                        .boxed()
                } else {
                    fmt::layer()
                        .with_writer(writer)
                        .with_ansi(false)
                        .with_filter(filter)
                        .boxed()
                });
            }
            Err(e) => notes.push(format!("could not open the log file in {dir}: {e}")),
        }
    }

    if config.error_file_enable
        && let Some(dir) = dir.as_deref()
    {
        match build_appender(dir, &format!("{service}_error"), "log", config) {
            Ok(appender) => {
                // Incidents are rare and important, so they are never dropped and the level
                // settings above do not apply to them.
                let (writer, guard) = NonBlockingBuilder::default()
                    .lossy(false)
                    .buffered_lines_limit(config.buffered_lines)
                    .thread_name(&format!("{service}-errlog"))
                    .finish(appender);
                guards.push(guard);
                layers.push(
                    fmt::layer()
                        .with_writer(writer)
                        .with_ansi(false)
                        .with_filter(LevelFilter::WARN)
                        .boxed(),
                );
            }
            Err(e) => notes.push(format!("could not open the error log in {dir}: {e}")),
        }
    }

    tracing_subscriber::registry().with(layers).init();

    // Logging works now, so the collected messages can be written.
    for note in notes {
        tracing::error!("logging: {note}");
    }
    // The field is called `filter` because each JSON line already has a `level`.
    tracing::info!(
        service,
        filter = %level,
        filter_source = level_source,
        config = if from_file { "Logging.ini" } else { "defaults (no Logging.ini)" },
        json = config.json,
        rotation = %config.rotation,
        retention = config.retention,
        buffered_lines = config.buffered_lines,
        "logging initialised"
    );

    LogGuard { _guards: guards }
}

/// Logs panics, then calls the previous hook, so the usual message still appears on stderr.
///
/// The game loop catches a panic in a packet handler and goes on. Without this hook the log
/// would not say why the packet was lost.
pub fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "<non-string panic payload>".to_string()
        };
        let location = info
            .location()
            .map(|l| l.to_string())
            .unwrap_or_else(|| "<unknown>".to_string());
        let thread = std::thread::current()
            .name()
            .unwrap_or("<unnamed>")
            .to_string();
        tracing::error!(location = %location, thread = %thread, "panic: {payload}");
        previous(info);
    }));
}

fn build_appender(
    dir: &str,
    prefix: &str,
    suffix: &str,
    config: &LoggingConfig,
) -> Result<RollingFileAppender, tracing_appender::rolling::InitError> {
    let builder = RollingFileAppender::builder()
        .rotation(rotation(&config.rotation))
        .filename_prefix(prefix)
        .filename_suffix(suffix)
        .max_log_files(config.retention);
    // The file names contain a date, so this link gives a fixed path to the newest file.
    #[cfg(unix)]
    let builder = builder.latest_symlink(format!("{prefix}.{suffix}"));
    builder.build(dir)
}

/// Reports lines lost to a saturated buffer. Without this, lossy mode is a
/// silent failure: the log simply looks calm during the exact incident anyone
/// would go to it to understand.
fn spawn_drop_reporter(counter: ErrorCounter, period_seconds: u64) {
    if period_seconds == 0 {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("log-drop-reporter".to_string())
        .spawn(move || {
            let mut reported = 0usize;
            loop {
                std::thread::sleep(Duration::from_secs(period_seconds));
                let total = counter.dropped_lines();
                if total > reported {
                    tracing::warn!(
                        dropped = total - reported,
                        dropped_total = total,
                        "log buffer saturated — diagnostic lines were dropped"
                    );
                    reported = total;
                }
            }
        });
}

fn env_filter(directives: &str) -> EnvFilter {
    EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .parse(directives)
        .unwrap_or_else(|_| EnvFilter::new("info"))
}

fn rotation(name: &str) -> Rotation {
    match name.trim().to_ascii_lowercase().as_str() {
        "hourly" => Rotation::HOURLY,
        "never" => Rotation::NEVER,
        _ => Rotation::DAILY,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_apply_when_keys_are_absent() {
        let config = LoggingConfig::from_content("");
        let d = LoggingConfig::default();
        assert_eq!(config.level, d.level);
        assert_eq!(config.retention, d.retention);
        assert!(config.json);
        assert!(config.error_file_enable);
    }

    #[test]
    fn parses_a_full_file() {
        let config = LoggingConfig::from_content(
            "Level = info,gameserver::game_loop::net=warn\n\
             ConsoleEnable = false\n\
             FileFormat = plain\n\
             Rotation = hourly\n\
             Retention = 3\n\
             BufferedLines = 4096\n\
             ErrorFileEnable = false\n\
             DropReportSeconds = 0\n",
        );
        assert_eq!(config.level, "info,gameserver::game_loop::net=warn");
        assert!(!config.console_enable);
        assert!(!config.json);
        assert_eq!(config.retention, 3);
        assert_eq!(config.buffered_lines, 4096);
        assert!(!config.error_file_enable);
        assert_eq!(config.drop_report_seconds, 0);
    }

    /// `Retention = 0` means that all files are kept, so it must not become 1.
    #[test]
    fn zero_retention_is_preserved() {
        assert_eq!(LoggingConfig::from_content("Retention = 0\n").retention, 0);
    }

    #[test]
    fn negative_values_do_not_wrap_around() {
        let config = LoggingConfig::from_content("Retention = -5\nBufferedLines = -1\n");
        assert_eq!(config.retention, 0);
        assert_eq!(config.buffered_lines, 1);
    }

    #[test]
    fn rotation_names_map_and_default_to_daily() {
        assert_eq!(rotation("hourly"), Rotation::HOURLY);
        assert_eq!(rotation("HOURLY"), Rotation::HOURLY);
        assert_eq!(rotation("never"), Rotation::NEVER);
        assert_eq!(rotation("daily"), Rotation::DAILY);
        assert_eq!(rotation("nonsense"), Rotation::DAILY);
    }

    /// A malformed directive string must not take the server down at boot.
    #[test]
    fn a_broken_filter_falls_back_instead_of_panicking() {
        let _ = env_filter("this is not=a=valid=filter");
    }
}
