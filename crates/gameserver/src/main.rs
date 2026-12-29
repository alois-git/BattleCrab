//! Starts the game server: settings, database, game data, the game thread and the network.

use std::sync::Arc;
use std::time::Instant;

use gameserver::config::Config;
use gameserver::data::GameData;
use gameserver::db::{self, DbCommand};
use gameserver::events::{GameEvent, MonitorRequest};
use gameserver::game_loop::{self, GameThreadChannels, Shutdown};
use gameserver::loginlink::{self, LoginLinkConfig};
use gameserver::network::NetEventTx;
use gameserver::network::connection::{self, NetworkConfig};
use tokio::net::TcpListener;
use tracing::{info, warn};

/// The game thread makes many small allocations, and mimalloc is faster for those than the
/// system allocator.
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// The memory that mimalloc has reserved, for the monitor (see `docs/MONITORING.md`). It
/// shows a leak better than the process size, which also counts the geodata.
fn heap_bytes() -> Option<u64> {
    let mut current_commit: usize = 0;
    // SAFETY: mimalloc checks every out-pointer for NULL and writes only
    // through the non-NULL one, which points at a live local.
    unsafe {
        libmimalloc_sys::mi_process_info(
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut current_commit,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
    }
    Some(current_commit as u64)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The folder of the game data, as a prefix for paths. The process does not change into
    // it, so other paths, such as the SQLite `URL` that the login server shares, start from
    // the directory where the server was started.
    //
    // This comes before the logging is set up, because `Logging.ini` is in that folder too.
    let (datapack_root, root_source) = resolve_datapack_root();

    // Held for the whole of `main`: dropping it stops the writer threads and
    // truncates the tail of the log.
    let _log_guard = commons::logging::init(&datapack_root, "game_server");
    commons::logging::install_panic_hook();
    root_source.report(&datapack_root);

    // Audit records travel their own never-dropped sink; the guard joins the
    // writer on shutdown so nothing queued is lost. Started after logging so
    // that any complaint from it is visible.
    let _audit_guard = commons::audit::init(
        &datapack_root,
        &commons::audit::AuditConfig::load(&datapack_root),
    );

    // "How is the server doing" is a counter question, not a log question —
    // the sampler below charts these on the dashboard.
    game_loop::register_metrics();
    // The 5 s sampler + channel the dashboard polls (Monitor.ini), which also
    // searches this server's logs for it. Started right after registration so
    // its baseline predates any traffic.
    commons::monitor::spawn(
        "game_server",
        &commons::monitor::MonitorConfig::load(&datapack_root, 7779),
        Some(heap_bytes),
        commons::logsearch::Source::of_server("game_server", &datapack_root),
    )
    .await;

    let server_load_start = Instant::now();

    let config = Config::load_from(&datapack_root);

    print_section("Data");
    let mut data = GameData::load_from_with(
        &datapack_root,
        gameserver::data::DataOptions {
            max_equipable_item_grade: config.character.max_equipable_item_grade,
            maximum_player_level: config.character.maximum_player_level,
            correct_prices: config.general.correct_prices,
            custom_npc_data: config.general.custom_npc_data,
            custom_skills_load: config.general.custom_skills_load,
            custom_items_load: config.general.custom_items_load,
            custom_multisell_load: config.general.custom_multisell_load,
            custom_buylist_load: config.general.custom_buylist_load,
        },
    );
    // Stat ceilings + run-speed boost live in Player.ini; fold them into the
    // read-only data bundle the stat finalizers read (`GameData::combat_caps`).
    data.combat_caps = gameserver::data::CombatCaps {
        run_spd_boost: config.character.run_spd_boost,
        max_run_speed_summon: config.character.max_run_speed_summon,
        max_p_atk: config.character.max_p_atk,
        max_m_atk: config.character.max_m_atk,
        max_p_crit_rate: config.character.max_p_crit_rate,
        max_m_crit_rate: config.character.max_m_crit_rate,
        max_p_atk_speed: config.character.max_p_atk_speed,
        max_m_atk_speed: config.character.max_m_atk_speed,
        max_evasion: config.character.max_evasion,
        max_run_speed: config.character.max_run_speed,
        max_buff_count: config.character.max_buff_count,
    };
    // GM login-state / hero-aura settings live in General.ini; fold them into
    // the same data bundle the enter-world flow and UserInfo read.
    data.gm = gameserver::data::GmSettings {
        hero_aura: config.general.gm_hero_aura,
        startup_builder_hide: config.general.gm_startup_builder_hide,
        startup_invulnerable: config.general.gm_startup_invulnerable,
        startup_invisible: config.general.gm_startup_invisible,
        startup_silence: config.general.gm_startup_silence,
        startup_auto_list: config.general.gm_startup_auto_list,
        startup_diet_mode: config.general.gm_startup_diet_mode,
        give_special_skills: config.general.gm_give_special_skills,
        give_special_aura_skills: config.general.gm_give_special_aura_skills,
    };
    data.skill_check = gameserver::data::SkillCheckSettings {
        enable: config.general.skill_check_enable,
        remove: config.general.skill_check_remove,
        gm: config.general.skill_check_gm,
    };
    data.default_access_level = config.general.default_access_level;
    // Must be set before the first html page is read.
    gameserver::data::htm_cache::set_html_settings(gameserver::data::htm_cache::HtmlSettings {
        hide_bypass_removal: config.general.hide_bypass_removal,
        check_encoding: config.general.check_html_encoding,
    });
    // With `HtmCache = True`, all html pages are loaded now, so that the game thread never
    // reads them from disk.
    let html = gameserver::data::htm_cache::install_cache(&datapack_root, config.general.htm_cache);
    if config.general.htm_cache {
        info!(
            "Cache[HTML]: {:.3} megabytes on {} files loaded.",
            html.megabytes(),
            html.files
        );
    } else {
        info!("Cache[HTML]: Running lazy cache.");
    }
    // Applies `SkillDurationList` from `Player.ini` to the loaded skills if
    // `EnableModifySkillDuration` is on.
    data.skill_data
        .apply_skill_duration_list(&config.character.skill_duration_list);

    // Loads the `{x}_{y}.l2j` files. A missing file is no error.
    print_section("Geodata");
    let mut geo_engine =
        gameserver::geo::GeoEngine::load(std::path::Path::new(&config.geoengine.geodata_path));
    // The doors must be registered before the geodata is shared, because the path worker
    // needs them too. The game thread spawns the doors themselves
    // (`model::door::spawn_doors`).
    for t in &data.door_data.doors {
        geo_engine.doors.register(
            t.id,
            t.node_x,
            t.node_y,
            t.z_min(),
            t.z_max(),
            t.open_by_default,
        );
    }
    let geo = Arc::new(geo_engine);

    // All services send to the game thread through one channel, each with its own typed
    // sender. The game thread has a separate channel to each service.
    let (events_tx, events_rx) = std::sync::mpsc::channel::<GameEvent>();
    let net_tx = NetEventTx(events_tx.clone());
    let login_tx = loginlink::EventTx(events_tx.clone());
    let db_event_tx = db::EventTx(events_tx.clone());
    // The Audit page asks for the list of clients. Only the game thread has it (see
    // `docs/MONITORING.md`).
    let (list_tx, kick_tx) = (events_tx.clone(), events_tx.clone());
    commons::monitor::clients::set_provider(
        move || {
            let (tx, rx) = tokio::sync::oneshot::channel();
            list_tx
                .send(GameEvent::Monitor(MonitorRequest::Clients(tx)))
                .ok()?;
            Some(rx)
        },
        move |id, connected_ms| {
            let (reply, rx) = tokio::sync::oneshot::channel();
            kick_tx
                .send(GameEvent::Monitor(MonitorRequest::Kick {
                    id,
                    connected_ms,
                    reply,
                }))
                .ok()?;
            Some(rx)
        },
    );
    let path_event_tx = gameserver::geo::worker::PathEventTx(events_tx);
    let (link_tx, link_rx) = tokio::sync::mpsc::unbounded_channel();
    let (db_tx, db_cmd_rx) = tokio::sync::mpsc::unbounded_channel::<DbCommand>();
    let (path_tx, path_req_rx) = std::sync::mpsc::channel();
    // The game thread sends this once all data is loaded. Only then does the server connect
    // to the login server, so nobody can enter a half-loaded world.
    let (login_ready_tx, login_ready_rx) = tokio::sync::oneshot::channel::<()>();

    // Searches paths on its own thread. It ends when the game thread drops its sender.
    let path_thread = gameserver::geo::worker::spawn(
        geo.clone(),
        config.geoengine.path.clone(),
        path_req_rx,
        path_event_tx,
    );

    print_section("Database");
    let db_thread = db::spawn(
        config.server.database_url.clone(),
        config.server.database_max_connections,
        config.server.max_characters_number_per_account,
        config.general.database_clean_up,
        gameserver::db::GroundItemBootConfig {
            save_dropped_item: config.general.save_dropped_item,
            clear_dropped_item_table: config.general.clear_dropped_item_table,
            empty_dropped_item_table_after_load: config.general.empty_dropped_item_table_after_load,
        },
        db_cmd_rx,
        db_event_tx,
    );

    print_section("ThreadPool");
    info!(
        "ThreadPool: game thread + DB thread + tokio runtime (config sizes scheduled={}, instant={} kept for parity).",
        config.server.scheduled_thread_pool_size, config.server.instant_thread_pool_size
    );

    // The game thread owns World; it runs until shutdown is requested.
    let shutdown = Shutdown::new();
    let game_thread = game_loop::spawn(
        shutdown.clone(),
        GameThreadChannels {
            events_rx,
            link_tx: link_tx.clone(),
            login_ready_tx,
            db_tx: db_tx.clone(),
            data,
            geo,
            path_tx,
            path_finding: config.geoengine.path_finding,
            path_cfg: config.geoengine.path.clone(),
            geoedit_path: config.geoengine.geoedit_path.clone(),
            max_characters_per_account: config.server.max_characters_number_per_account,
            security: config.security.clone(),
            delete_days: config.character.delete_days,
            starting_adena: config.character.starting_adena,
            cfg: config.combat(),
        },
    );

    // The link to the login server.
    let link_cfg = LoginLinkConfig {
        host: config.server.game_server_login_host.clone(),
        port: config.server.game_server_login_port,
        game_port: config.server.port_game,
        hex_id: config.hex_id.clone(),
        request_id: config.server_id,
        accept_alternate: config.server.accept_alternate_id,
        reserve_host: config.reserve_host_on_login,
        max_players: config.server.maximum_online_users,
        // The address for each network, from `ipconfig.xml` or found automatically. The
        // login server gives each client the one for its own network.
        hosts: config.ip_config.pairs(),
        server_list_type: config.server.server_list_type,
        server_list_bracket: config.server.server_list_bracket,
        server_list_age: config.server.server_list_age,
        gmonly: config.server_gmonly,
    };
    tokio::spawn(loginlink::run(link_cfg, link_rx, login_tx, login_ready_rx));

    // Accepts the connections of the clients.
    let net_cfg = Arc::new(NetworkConfig {
        packet_encryption: config.server.packet_encryption,
        protocol_list: config.server.protocol_list.clone(),
        server_id: config.server_id,
        is_classic: (config.server.server_list_type & 0x400) == 0x400,
        security: config.security.clone(),
        drop_packets: config.network.drop_packets,
        drop_packet_threshold: config.network.drop_packet_threshold,
    });
    let bind = format!(
        "{}:{}",
        config.server.gameserver_hostname, config.server.port_game
    );
    let listener = TcpListener::bind(&bind).await?;
    // Its own small pool: the acceptor reads `ip_bans` per connection, off the
    // DB thread, which owns the game's writes.
    let ban_db = match commons::db::connect(&config.server.database_url, 2).await {
        Ok(db) => Some(db),
        Err(e) => {
            warn!("GameServer: IP bans will not be checked on connect — {e}");
            None
        }
    };
    tokio::spawn(connection::accept_loop(listener, net_tx, net_cfg, ban_db));

    info!(
        "GameServer: started in {} seconds. Listening on {bind}. Max online users: {}.",
        server_load_start.elapsed().as_secs(),
        config.server.maximum_online_users
    );

    // Waits for a signal to stop, SIGTERM from systemd included. If the game thread ends by
    // itself, the process exits with an error, so that systemd starts it again.
    let mut game_join = tokio::task::spawn_blocking(move || game_thread.join());
    let game_result = tokio::select! {
        _ = commons::shutdown::wait_for_signal() => {
            info!("GameServer: shutting down.");
            shutdown.request();
            // Join the game thread so its final tick (drain + save) completes.
            game_join.await?
        }
        res = &mut game_join => res?,
    };
    let crashed = game_result.is_err() || !shutdown.is_requested();
    if crashed {
        warn!(
            "GameServer: game thread terminated unexpectedly; flushing DB and exiting for restart."
        );
    }
    // The game thread's World held the last path-request sender, so the path
    // worker is already unblocking; then flush and stop the DB thread.
    tokio::task::spawn_blocking(move || path_thread.join())
        .await?
        .ok();
    let _ = db_tx.send(DbCommand::Shutdown);
    tokio::task::spawn_blocking(move || db_thread.join())
        .await?
        .ok();
    if crashed {
        return Err(
            "game thread terminated unexpectedly (panic); exiting nonzero for restart".into(),
        );
    }
    info!("GameServer: shutdown complete.");
    Ok(())
}

/// How the folder of the game data was found. [`RootSource::report`] logs it later, because
/// logging needs a file from that folder.
///
/// The variable `DATAPACK_ROOT` names the folder if it is not near the server.
enum RootSource {
    /// Taken from the `DATAPACK_ROOT` override.
    Env,
    /// Started inside the data folder, as on the live server.
    Deployed,
    /// Launched from the repo root (the development layout).
    Dev,
    /// Nothing found; falling back to the working directory.
    NotFound,
}

impl RootSource {
    fn report(&self, root: &str) {
        match self {
            Self::Env => info!("GameServer: datapack root from DATAPACK_ROOT: {root}"),
            Self::Deployed => {}
            Self::Dev => info!("GameServer: datapack root: dist/game"),
            Self::NotFound => warn!(
                "GameServer: could not locate {}; using the working directory.",
                gameserver::config::server::SERVER_CONFIG_FILE
            ),
        }
    }
}

fn resolve_datapack_root() -> (String, RootSource) {
    const CONFIG: &str = gameserver::config::server::SERVER_CONFIG_FILE;

    if let Ok(root) = std::env::var("DATAPACK_ROOT") {
        let root = if root.ends_with('/') {
            root
        } else {
            format!("{root}/")
        };
        return (root, RootSource::Env);
    }
    // Started inside the data folder, as on the live server.
    if std::path::Path::new(CONFIG).exists() {
        return (String::new(), RootSource::Deployed);
    }
    // Launched from the repo root (the development layout).
    if std::path::Path::new("dist/game").join(CONFIG).exists() {
        return ("dist/game/".to_string(), RootSource::Dev);
    }
    // Fall through with an empty root so the config loader reports the missing
    // file against the working directory, which is where the user expects it.
    (String::new(), RootSource::NotFound)
}

fn print_section(section: &str) {
    let mut s = format!("=[ {section} ]");
    while s.len() < 61 {
        s.insert(0, '-');
    }
    info!("{s}");
}
