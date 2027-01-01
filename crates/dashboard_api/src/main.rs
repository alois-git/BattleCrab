use std::net::SocketAddr;
use std::sync::Arc;

use dashboard_api::config::DashboardConfig;
use dashboard_api::state::App;

#[tokio::main]
async fn main() {
    // The log files are in the same folder as the game server's, with the prefix
    // `dashboard_api`.
    //
    // `process::exit` below skips this guard, so the last lines may be missing in the file.
    // They still appear on the console.
    let _log_guard = commons::logging::init("dist/game/", "dashboard_api");
    commons::logging::install_panic_hook();

    // Creating accounts, resetting passwords and admin actions are written to an audit log.
    //
    // It has its own folder. If two programs shared `log/audit`, they would write to the
    // same files and delete each other's old ones. `Logging.ini` cannot set this, because
    // the game server reads the same file.
    let mut audit_config = commons::audit::AuditConfig::load("dist/game/");
    audit_config.directory = dashboard_api::logsearch::DASHBOARD_AUDIT_DIR.to_string();
    let _audit_guard = commons::audit::init("dist/game/", &audit_config);

    let config = DashboardConfig::load();

    // Refuse rather than generate: a per-boot key silently logs every user out
    // on each deploy, and an absent or weak HMAC key means forgeable session
    // cookies and forgeable password-reset links.
    if let Err(reason) = dashboard_api::config::validate_session_secret(&config.session_secret) {
        eprintln!("FATAL: {reason}");
        std::process::exit(1);
    }

    // Log the full path of the database. A wrong path creates an empty database instead of
    // an error, and every request would fail later, so the server refuses to start below
    // (DASHBOARD.md §10).
    //
    // A relative path starts at the executable's folder, as in `commons::db::init`.
    let absolute = dashboard_api::db::sqlite_path(&config.database_url).map(|p| {
        if p.is_absolute() {
            p
        } else {
            commons::db::executable_dir().join(p)
        }
    });

    match &absolute {
        Some(path) => tracing::info!("opening database {}", path.display()),
        None => tracing::info!(
            "opening database {}",
            commons::db::redact(&config.database_url)
        ),
    }

    // Refuse to create one. If the file is absent the URL is wrong.
    if let Some(shown) = &absolute
        && !shown.exists()
    {
        eprintln!(
            "FATAL: database file does not exist:\n  {}\n\n\
                 dashboard_api will not create one — it must open the SAME SQLite file the \
                 login and game servers use.\n\
                 A relative path resolves against the executable's directory (target/debug \
                 under `cargo run`), not the working directory — set an absolute path via \
                 DIST_GAME_CONFIG_DASHBOARD_URL, e.g.\n  \
                 DIST_GAME_CONFIG_DASHBOARD_URL='jdbc:sqlite:/path/to/battlecrab.db?\
                 journal_mode=WAL&busy_timeout=5000'",
            shown.display(),
        );
        std::process::exit(1);
    }

    let db = match commons::db::connect(&config.database_url, config.database_max_connections).await
    {
        Ok(db) => db,
        Err(e) => {
            eprintln!("FATAL: cannot open database: {e}");
            std::process::exit(1);
        }
    };

    // The file can exist but be empty, after an earlier start with wrong settings. Then
    // every request would fail with "no such table", so stop here instead.
    match commons::db::missing_tables(&db, &dashboard_api::db::REQUIRED_TABLES).await {
        Ok(missing) if !missing.is_empty() => {
            eprintln!(
                "FATAL: database is missing required table(s): {}\n  {}\n\n\
                 This is not the game database. The usual cause is an empty file created by a \
                 previous run with a wrong path or working directory.\n\
                 Point DIST_GAME_CONFIG_DASHBOARD_URL at the real battlecrab.db (the same \
                 one dist/login/config/LoginServer.ini uses), and delete the empty file.",
                missing.join(", "),
                absolute
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| commons::db::redact(&config.database_url)),
            );
            std::process::exit(1);
        }
        Ok(_) => {}
        Err(e) => {
            eprintln!("FATAL: cannot inspect database schema: {e}");
            std::process::exit(1);
        }
    }

    let website_address = socket_address("BindAddress/Port", &config.bind_address, config.port);
    let admin_address = socket_address(
        "AdminBindAddress/AdminPort",
        &config.admin_bind_address,
        config.admin_port,
    );

    if !config.public_base_url.starts_with("https://") {
        tracing::warn!(
            "PublicBaseUrl is not https — session cookies will not be marked Secure. \
             Do not run this way in production."
        );
    }

    // Never fatal: with monitoring unconfigured or broken the account
    // features still serve, and `/admin/monitor` answers 503.
    let monitor = dashboard_api::monitor::start(&config).await;
    let admin_state = (config.admin_port != 0).then(|| {
        let app = App::new(db.clone(), config.clone()).with_monitor(monitor);
        Arc::new(app.without_secure_cookies())
    });
    let state = Arc::new(App::new(db, config));

    if !state.mailer.is_enabled() {
        // The dashboard works without mail, but nobody can reset a password or verify an
        // address. Say at boot which variables are missing.
        let missing: Vec<&str> = [
            dashboard_api::config::SMTP_HOST_ENV,
            dashboard_api::config::SMTP_USERNAME_ENV,
            dashboard_api::config::SMTP_PASSWORD_ENV,
        ]
        .into_iter()
        .filter(|var| std::env::var(var).unwrap_or_default().trim().is_empty())
        .collect();

        tracing::warn!(
            "email is DISABLED — unset or empty: {}. Password-reset and verification links \
             will be written to this log instead of being sent. Every SMTP setting comes from \
             the environment (systemd EnvironmentFile), never from Dashboard.ini.",
            missing.join(", "),
        );
    }

    if !state.turnstile.is_enabled() {
        // Same contract as the mailer: not fatal (a captcha outage must never
        // be able to brick a deploy), but production should never run this way.
        tracing::warn!(
            "captcha is DISABLED — ${} is unset or empty. Registration, password-reset \
             and throttled logins will not require a Turnstile check. Fine for local \
             dev; production sets it in the systemd EnvironmentFile.",
            dashboard_api::config::TURNSTILE_SECRET_ENV,
        );
    }
    let website = serve("website", website_address, dashboard_api::app(state));
    let result = match admin_state {
        Some(state) => {
            let admin_page = serve("admin page", admin_address, dashboard_api::admin_app(state));
            tokio::try_join!(website, admin_page).map(|_| ())
        }
        None => website.await,
    };
    if let Err(e) = result {
        tracing::error!("server error: {e}");
        eprintln!("FATAL: {e}");
        std::process::exit(1);
    }
}

fn socket_address(keys: &str, host: &str, port: u16) -> SocketAddr {
    format!("{host}:{port}")
        .parse()
        .unwrap_or_else(|_| panic!("{keys} must form a valid socket address"))
}

async fn serve(name: &str, address: SocketAddr, app: axum::Router) -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .map_err(|e| std::io::Error::new(e.kind(), format!("cannot bind {address}: {e}")))?;
    tracing::info!("{name} listening on http://{address}");

    // ConnectInfo carries the peer address the rate limiter keys on.
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
}
