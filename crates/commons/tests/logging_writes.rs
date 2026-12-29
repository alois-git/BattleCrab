//! Checks logging from the config to the files on disk: a line logged after `init` reaches
//! the file, and the error file holds only errors.
//!
//! The global subscriber can only be installed once per process, so this file has exactly
//! one test.

use std::time::{Duration, Instant};

/// Reads `path` until it contains `needle` or five seconds have passed.
fn wait_for_contents(path: &std::path::Path, needle: &str) -> String {
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut last = String::new();
    while Instant::now() < deadline {
        last = std::fs::read_to_string(path).unwrap_or_default();
        if last.contains(needle) {
            return last;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    last
}

fn find_file(dir: &std::path::Path, predicate: impl Fn(&str) -> bool) -> std::path::PathBuf {
    // Leaves out links. Otherwise the "latest" link could be taken for the real file, and
    // the test would pass even if it pointed to nothing.
    let listing: Vec<String> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("log dir {} unreadable: {e}", dir.display()))
        .filter_map(|e| e.ok())
        .filter(|e| !e.path().is_symlink())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let found = listing
        .iter()
        .find(|name| predicate(name))
        .unwrap_or_else(|| panic!("no matching log file in {}: {listing:?}", dir.display()));
    dir.join(found)
}

#[test]
fn writes_the_diagnostic_and_error_files() {
    let dir = std::env::temp_dir().join(format!("l2r-logging-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");

    // Run inside the temp directory with an empty root, so the log directory is the
    // relative `log`. A wrong link target only shows up with a relative directory. Changing
    // the working directory is safe because this file has only one test.
    let original_cwd = std::env::current_dir().expect("cwd");
    std::env::set_current_dir(&dir).expect("enter temp dir");

    let config = commons::logging::LoggingConfig {
        // Keep the test's own output clean, and skip the reporter thread.
        console_enable: false,
        drop_report_seconds: 0,
        ..Default::default()
    };
    let guard = commons::logging::init_with(&config, "", "test_server", false);

    tracing::info!(marker = "info-marker", "a diagnostic line");
    tracing::error!(marker = "error-marker", "an incident");

    // Flushes both writer threads.
    drop(guard);

    let log_dir = std::path::PathBuf::from("log");

    // The main file: JSON by default, and it carries both levels.
    let main = find_file(&log_dir, |n| {
        n.starts_with("test_server.") && n.ends_with(".json")
    });
    let body = wait_for_contents(&main, "info-marker");
    assert!(
        body.contains("info-marker"),
        "info line missing from {}: {body}",
        main.display()
    );
    assert!(
        body.lines()
            .next()
            .is_some_and(|l| l.trim_start().starts_with('{')),
        "FileFormat = json should produce JSON lines, got: {body}"
    );

    // The error file: WARN and above only. An info line leaking in here would
    // mean the level filter is not attached to the layer.
    let err = find_file(&log_dir, |n| {
        n.starts_with("test_server_error.") && n.ends_with(".log")
    });
    let err_body = wait_for_contents(&err, "error-marker");
    assert!(
        err_body.contains("error-marker"),
        "error line missing from {}: {err_body}",
        err.display()
    );
    assert!(
        !err_body.contains("info-marker"),
        "the error file must not receive INFO lines: {err_body}"
    );

    // The undated link must lead to a real file. It would point nowhere if the appender got
    // a relative directory.
    #[cfg(unix)]
    {
        let latest = log_dir.join("test_server.json");
        assert!(
            latest.is_symlink(),
            "expected a latest-symlink at {}",
            latest.display()
        );
        let via_link = std::fs::read_to_string(&latest).unwrap_or_else(|e| {
            panic!(
                "the latest-symlink does not resolve ({e}); it points at {:?}",
                std::fs::read_link(&latest)
            )
        });
        assert!(
            via_link.contains("info-marker"),
            "reading through the latest-symlink gave: {via_link}"
        );
    }

    // Leave the cwd as we found it before removing the directory underneath it.
    let _ = std::env::set_current_dir(&original_cwd);
    let _ = std::fs::remove_dir_all(&dir);
}
