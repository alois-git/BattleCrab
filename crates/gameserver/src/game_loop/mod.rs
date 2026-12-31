//! The game thread and its tick loop.
//!
//! One thread owns the whole [`World`]. A tick takes 100 ms. The thread handles events
//! (packets, database results, paths, the login server) as soon as they arrive, and at the
//! end of each tick it fires the timers that are due and runs the systems. Handlers never
//! run at the same time, so they need no locks.

// Lives under skills/ but keeps its historical game_loop::abnormal path.
pub(crate) use skills::abnormal;
pub(crate) mod activities;
pub(crate) mod admin;
pub(crate) mod automation;
/// Bench-only wrappers over the private tick systems (`benches/tick.rs`).
#[cfg(feature = "bench-api")]
pub mod bench_api;
// Boss submodules keep their historical `game_loop::<boss>` paths; callers
// (scripts, death, net, scheduler dispatch) address them through this re-export.
pub(crate) use npc::bosses::{boss_respawn, common, grand_boss, raid_curse, safe_spots};
mod boot;
pub(crate) mod character;
pub(crate) mod clans;
pub(crate) mod client;
pub(crate) mod combat;
pub(crate) mod commerce;
mod community_board;
pub(crate) mod events;
pub(crate) mod helpers;
pub(crate) mod items;
pub(crate) mod manor;
pub(crate) mod moderation;
pub(crate) mod net;
// The boot-time metric registration is the one thing `main` needs out of `net`;
// re-exported rather than opening the whole module up.
pub use net::register_metrics;
pub(crate) mod auto_spawn;
pub(crate) mod hall_siege;
pub mod npc;
pub(crate) mod olympiad;
pub(crate) mod party;
pub mod quests;
pub(crate) mod servitor;
pub(crate) mod seven_signs;
pub(crate) mod siege;
pub(crate) mod skills;
pub(crate) mod social;
pub(crate) mod space;
pub(crate) mod stats;
mod tasks;
#[cfg(test)]
mod tests;
pub(crate) mod time;
pub(crate) mod upkeep;

use crate::game_loop::character::inventory;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::data::GameData;
use crate::db;
use crate::events::{GameEvent, GameEventRx};
use crate::loginlink::CommandTx;
use crate::network::NetEvent;
use crate::world::World;
use combat::death;
use tracing::{info, warn};

use crate::game_loop::combat::pvp;
use crate::game_loop::items::ground_items;
use net::handle_game_event;
use npc::{ai, walkers};
use stats::regen::{REGEN_TICK_PERIOD, run_npc_regen_tick, run_regen_tick};

/// The length of a tick. Slower systems run when `world.tick % N == 0`.
pub const TICK: Duration = Duration::from_millis(100);

/// How often the items on the ground are saved, in ticks. `None` if
/// `SaveDroppedItemInterval` is 0 or less, which switches it off.
fn ground_item_store_period(world: &World) -> Option<u64> {
    let minutes = world.cfg.general.save_dropped_item_interval_minutes;
    (minutes > 0).then(|| minutes as u64 * 60 * 10)
}

/// A tick that runs longer than this is the failure mode of the single-thread
/// design, so it must be visible from day one (THREADING_MODEL §4 rule 4).
const TICK_OVERRUN_WARN: Duration = Duration::from_millis(50);

/// In ticks: the autosave checks once a second which players are due.
const AUTOSAVE_CHECK_PERIOD: u64 = 10;

/// How long the last tick took in microseconds. A tick has 100 000, so this shows how much
/// time is left.
pub(crate) fn tick_busy_micros() -> &'static commons::metrics::Gauge {
    static G: std::sync::OnceLock<commons::metrics::Gauge> = std::sync::OnceLock::new();
    G.get_or_init(|| commons::metrics::gauge("tick_busy_micros"))
}

/// Cumulative busy µs and tick count. `tick_busy_micros` is overwritten every
/// tick, so a 5 s monitor sample reads 1 tick in 50; the mean over a sample is
/// Δ`tick_busy_micros_total` / Δ`ticks` instead (`docs/MONITORING.md` §4).
pub(crate) fn tick_busy_micros_total() -> &'static commons::metrics::Counter {
    static C: std::sync::OnceLock<commons::metrics::Counter> = std::sync::OnceLock::new();
    C.get_or_init(|| commons::metrics::counter("tick_busy_micros_total"))
}

pub(crate) fn ticks() -> &'static commons::metrics::Counter {
    static C: std::sync::OnceLock<commons::metrics::Counter> = std::sync::OnceLock::new();
    C.get_or_init(|| commons::metrics::counter("ticks"))
}

/// Ticks over [`TICK_OVERRUN_WARN`]. A mean hides spikes; this catches them.
pub(crate) fn tick_overruns() -> &'static commons::metrics::Counter {
    static C: std::sync::OnceLock<commons::metrics::Counter> = std::sync::OnceLock::new();
    C.get_or_init(|| commons::metrics::counter("tick_overruns"))
}

/// Signal shared with the async side (ctrl-c / scheduled restart) to stop the
/// loop after the current tick finishes.
#[derive(Clone, Default)]
pub struct Shutdown(Arc<AtomicBool>);

impl Shutdown {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn request(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_requested(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// Everything the game thread needs to start.
pub struct GameThreadChannels {
    /// Everything from outside arrives here: packets, the login server, the database and
    /// the search for paths.
    pub events_rx: GameEventRx,
    pub link_tx: CommandTx,
    /// Released once all boot data (incl. clans) is loaded, letting the
    /// login-link task begin connecting to the login server.
    pub login_ready_tx: tokio::sync::oneshot::Sender<()>,
    pub db_tx: db::CmdTx,
    pub data: GameData,
    pub geo: Arc<crate::geo::GeoEngine>,
    pub path_tx: crate::geo::worker::PathReqTx,
    pub path_finding: i32,
    /// The settings to search paths and to save geodata, for the commands `//path_find` and
    /// `//geosave*`.
    pub path_cfg: crate::geo::path::PathConfig,
    pub geoedit_path: String,
    pub max_characters_per_account: i32,
    pub delete_days: i32,
    pub starting_adena: i64,
    pub cfg: crate::config::CombatConfig,
    pub security: crate::config::SecurityConfig,
}

/// Spawn the game thread. Returns its join handle so `main` can wait for the
/// final tick (drain + save) before exiting.
pub fn spawn(shutdown: Shutdown, ch: GameThreadChannels) -> JoinHandle<()> {
    std::thread::Builder::new()
        .name("game-thread".to_string())
        .spawn(move || run(shutdown, ch))
        .expect("failed to spawn game thread")
}

fn run(shutdown: Shutdown, ch: GameThreadChannels) {
    let GameThreadChannels {
        events_rx,
        link_tx,
        login_ready_tx,
        db_tx,
        data,
        geo,
        path_tx,
        path_finding,
        path_cfg,
        geoedit_path,
        max_characters_per_account,
        delete_days,
        starting_adena,
        cfg,
        security,
    } = ch;
    let mut world = World::new(
        link_tx,
        max_characters_per_account,
        delete_days,
        starting_adena,
        data,
        db_tx,
    );
    world.geo = geo;
    world.shutdown_signal = Some(shutdown.clone());
    world.path = path_tx;
    world.path_finding = path_finding;
    world.path_cfg = path_cfg;
    world.geoedit_path = geoedit_path;
    world.cfg = cfg;
    world.auth_guard.cfg = security;
    // `//server_login` shows this value and `//server_max_player` changes it.
    world.login.max_players = world.cfg.server.maximum_online_users;
    // Despite its name, `AltDevNoQuests` drops every script, including AI and events.
    if world.cfg.general.alt_dev_no_quests {
        world.quests = Arc::new(quests::QuestRegistry::new(Vec::new()));
        info!("ScriptEngine: AltDevNoQuests is set — no scripts registered.");
    } else if world.cfg.general.alt_dev_show_quests_load_in_logs
        || world.cfg.general.alt_dev_show_scripts_load_in_logs
    {
        // Quests have an id above 0, all other scripts do not. Each kind has its own
        // setting for this log line.
        for name in world.quests.names() {
            let is_quest = world.quests.quest_id(name).is_some_and(|id| id > 0);
            if is_quest {
                if world.cfg.general.alt_dev_show_quests_load_in_logs {
                    info!("Loaded quest {name}.");
                }
            } else if world.cfg.general.alt_dev_show_scripts_load_in_logs {
                info!("Loaded script {name}.");
            }
        }
    }
    // The connection to the login server waits until the clans are loaded.
    world.login.ready = Some(login_ready_tx);

    boot::boot(&mut world);
    admin::announcements::load(&mut world);

    info!("GameLoop: started ({} ms tick).", TICK.as_millis());

    // The end of the current tick. The first one starts at once and handles everything that
    // has arrived during the boot.
    let mut deadline = Instant::now();
    // Per-step timings for the current tick, reused across ticks. Filled
    // every tick (two clock reads per step is noise against a 100 ms budget)
    // so an overrun warning can name its culprit instead of just its size.
    let mut timings: Vec<(&'static str, Duration)> = Vec::with_capacity(24);
    // Times one step into `timings`. A macro rather than a closure because
    // each step body needs its own `&mut world`.
    macro_rules! timed {
        ($name:literal, $body:expr) => {{
            let start = Instant::now();
            $body;
            timings.push(($name, start.elapsed()));
        }};
    }

    while !shutdown.is_requested() {
        timings.clear();

        // 1. Handle events until the tick is over. The thread sleeps in here while nothing
        //    arrives.
        let events = pump_events_until(&mut world, &events_rx, deadline);
        let event_work = events.busy;
        timings.push(("events", event_work));

        // The tick boundary: timers + fixed-rate systems.
        let boundary_start = Instant::now();

        // 2. One-shot timers due this tick.
        timed!("timers", tasks::apply_due_tasks(&mut world));

        // 3. Run the systems. Movement comes every tick, because the server computes every
        //    position itself.
        timed!("movement", space::visibility::movement_tick(&mut world));
        timed!("player_combat", combat::player_combat_tick(&mut world));
        if world.tick.is_multiple_of(space::effect_zones::SWEEP_PERIOD) {
            timed!("effect_zones", {
                space::effect_zones::effect_zone_tick(&mut world);
                space::effect_zones::damage_zone_tick(&mut world);
            });
        }
        if world.tick.is_multiple_of(walkers::WALKER_PERIOD) {
            timed!("walkers", walkers::walker_tick(&mut world));
        }
        if world.tick.is_multiple_of(ai::NPC_THINK_PERIOD) {
            // The AI of NPCs, and the end of the combat stance after 15 seconds. Both run
            // once a second.
            timed!("npc_ai", ai::npc_ai_tick(&mut world));
            timed!("stance", combat::stance_tick(&mut world));
            timed!("pvp_flags", pvp::pvp_flag_tick(&mut world));
        }
        if world.tick.is_multiple_of(REGEN_TICK_PERIOD) {
            timed!("regen", {
                run_regen_tick(&mut world);
                run_npc_regen_tick(&mut world);
            });
            timed!("weight", stats::weight::sweep(&mut world));
        }
        if world.tick.is_multiple_of(automation::play::TICK_PERIOD) {
            timed!("auto_play", {
                automation::play::tick(&mut world);
                automation::use_items::tick(&mut world);
            });
        }
        if world.tick.is_multiple_of(automation::potions::TICK_PERIOD) {
            timed!("auto_potions", automation::potions::tick(&mut world));
        }
        if world
            .tick
            .is_multiple_of(upkeep::custom_mail::poll_period_ticks(&world))
        {
            timed!("custom_mail", upkeep::custom_mail::poll(&mut world));
        }
        if world.tick.is_multiple_of(AUTOSAVE_CHECK_PERIOD) {
            timed!("autosave", net::autosave_tick(&mut world));
        }
        if world.tick.is_multiple_of(death::TELEPORT_WATCHDOG_PERIOD) {
            timed!(
                "teleport_watchdog",
                death::teleport_watchdog_tick(&mut world)
            );
        }
        // Runs every tick, because the clock of each player starts when that player goes
        // under water.
        timed!("drowning", space::water::drown_tick(&mut world));
        timed!("falling", space::falling::falling_damage_tick(&mut world));
        // Saves the items on the ground if `SaveDroppedItem` is on.
        if world.cfg.general.save_dropped_item
            && let Some(period) = ground_item_store_period(&world)
            && world.tick.is_multiple_of(period)
        {
            timed!("ground_item_store", ground_items::store_all(&mut world));
        }
        // Write the lost items to the log. This happens every tick, so that a crash loses
        // nothing.
        timed!("item_audit", inventory::drain_item_audit(&mut world));
        // Monitoring: sessions per lifecycle stage (login / lobby / in game).
        timed!("session_gauges", net::refresh_session_gauges(&world));

        // The time the tick worked, without the waiting. If it takes longer than a tick,
        // the server falls behind, so the warning names the slowest steps.
        let busy = event_work + boundary_start.elapsed();
        tick_busy_micros().set(busy.as_micros() as u64);
        tick_busy_micros_total().add(busy.as_micros() as u64);
        ticks().incr();
        if busy > TICK_OVERRUN_WARN {
            tick_overruns().incr();
            timings.sort_by_key(|b| std::cmp::Reverse(b.1));
            let slowest = timings
                .iter()
                .take(3)
                .filter(|(_, d)| !d.is_zero())
                .map(|(name, d)| format!("{name} {:.1} ms", d.as_secs_f64() * 1000.0))
                .collect::<Vec<_>>()
                .join(", ");
            warn!(
                "GameLoop: tick {} ran {} ms (budget {} ms; slowest: {slowest}){}.",
                world.tick,
                busy.as_millis(),
                TICK.as_millis(),
                events.detail(),
            );
        }
        // The next tick starts 100 ms after this one, but never in the past. After a long
        // tick the later ones therefore move, instead of being made up for.
        deadline = std::cmp::max(deadline + TICK, Instant::now());

        world.tick += 1;
    }

    info!("GameLoop: stopped after {} ticks.", world.tick);
    boot::shutdown_flush(&mut world);
}

/// Where the time of the event phase went.
///
/// If a tick takes too long because of events, this shows whether one slow handler or a
/// flood of cheap events was the cause. It keeps the total per kind of event and the
/// slowest single event with its opcode. It is small enough to run all the time.
#[derive(Default)]
struct EventProfile {
    /// Handler time only; the channel wait is excluded, as in `busy`.
    busy: Duration,
    handled: u32,
    /// Per-kind busy time and count, indexed by [`EventLabel::kind_index`].
    kinds: [(Duration, u32); 4],
    /// The slowest single event of the tick, and what it was.
    worst: Duration,
    worst_label: Option<EventLabel>,
}

/// Enough of an event to name it in a log line, captured *before* the handler
/// consumes it. Copy, and never holds the packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EventLabel {
    /// A connection was opened, closed or has sent its protocol version.
    Net(&'static str),
    /// An inbound packet, by opcode. `ex` is the `0xD0` sub-opcode, which is
    /// where the interesting handlers live, so a bare `0xd0` would name the
    /// wrong thing.
    Packet {
        opcode: u8,
        ex: Option<u16>,
    },
    Login,
    Db,
    Path,
}

impl EventLabel {
    /// Read the label off an event without taking anything out of it.
    fn of(event: &GameEvent) -> Self {
        match event {
            GameEvent::Net(NetEvent::Received { data, .. }) => {
                let opcode = data.first().copied().unwrap_or(0);
                let ex = (opcode == crate::network::client_packets::opcodes::EX_PACKET)
                    .then(|| {
                        crate::network::client_packets::session::read_ex_opcode(&data[1..])
                            .map(|(sub, _)| sub)
                    })
                    .flatten();
                EventLabel::Packet { opcode, ex }
            }
            GameEvent::Net(NetEvent::Connected { .. }) => EventLabel::Net("connect"),
            GameEvent::Net(NetEvent::Disconnected { .. }) => EventLabel::Net("disconnect"),
            GameEvent::Net(NetEvent::ProtocolVersion { .. }) => EventLabel::Net("protocol"),
            GameEvent::Login(_) => EventLabel::Login,
            GameEvent::Db(_) => EventLabel::Db,
            GameEvent::Path(_) => EventLabel::Path,
            // A dashboard request, not a service; counted with the network
            // events since it arrives over a socket like they do.
            GameEvent::Monitor(_) => EventLabel::Net("monitor"),
        }
    }

    /// The place in [`EventProfile::kinds`] where this event is counted.
    fn kind_index(self) -> usize {
        match self {
            EventLabel::Net(_) | EventLabel::Packet { .. } => 0,
            EventLabel::Login => 1,
            EventLabel::Db => 2,
            EventLabel::Path => 3,
        }
    }
}

impl std::fmt::Display for EventLabel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EventLabel::Net(what) => write!(f, "net/{what}"),
            EventLabel::Packet {
                opcode,
                ex: Some(sub),
            } => write!(f, "packet 0x{opcode:02x}:0x{sub:04x}"),
            EventLabel::Packet { opcode, ex: _ } => write!(f, "packet 0x{opcode:02x}"),
            EventLabel::Login => write!(f, "login-link"),
            EventLabel::Db => write!(f, "db"),
            EventLabel::Path => write!(f, "path"),
        }
    }
}

/// The names of [`EventProfile::kinds`]' slots, in index order.
const EVENT_KINDS: [&str; 4] = ["net", "login-link", "db", "path"];

impl EventProfile {
    /// Time one event's handler into the profile.
    fn record(&mut self, label: EventLabel, elapsed: Duration) {
        self.busy += elapsed;
        self.handled += 1;
        let slot = &mut self.kinds[label.kind_index()];
        slot.0 += elapsed;
        slot.1 += 1;
        if elapsed > self.worst {
            self.worst = elapsed;
            self.worst_label = Some(label);
        }
    }

    /// The clause the overrun warning appends: how many events, which single
    /// one was worst, and the per-kind split. Empty when nothing was handled,
    /// so a boundary-only overrun does not carry a misleading `events` clause.
    fn detail(&self) -> String {
        let Some(worst) = self.worst_label else {
            return String::new();
        };
        // The slowest first.
        let mut rows: Vec<(&str, Duration, u32)> = EVENT_KINDS
            .iter()
            .zip(&self.kinds)
            .filter(|(_, (d, _))| !d.is_zero())
            .map(|(name, (d, n))| (*name, *d, *n))
            .collect();
        rows.sort_by_key(|(name, d, _)| (std::cmp::Reverse(*d), *name));
        let kinds: Vec<String> = rows
            .iter()
            .map(|(name, d, n)| format!("{name} {n}×{:.1} ms", d.as_secs_f64() * 1000.0))
            .collect();
        format!(
            "; events: {} handled, slowest single {worst} {:.1} ms, by kind: {}",
            self.handled,
            self.worst.as_secs_f64() * 1000.0,
            kinds.join(", "),
        )
    }
}

/// Handles events until `deadline`, and sleeps while there are none.
///
/// If the deadline has already passed, everything in the queue is still handled: the
/// deadline limits the waiting, not the work. The flood protection deals with a client that
/// sends too much.
///
/// Returns how much time was spent, without the waiting.
fn pump_events_until(
    world: &mut World,
    events_rx: &GameEventRx,
    deadline: Instant,
) -> EventProfile {
    let mut profile = EventProfile::default();
    /// Handle one event, timed and labelled into the profile. A macro rather
    /// than a closure because the body needs `&mut world` at both call sites.
    macro_rules! handle {
        ($event:expr) => {{
            let event = $event;
            let label = EventLabel::of(&event);
            let start = Instant::now();
            handle_game_event(world, event);
            profile.record(label, start.elapsed());
        }};
    }
    loop {
        // Everything already queued, without blocking.
        while let Ok(event) = events_rx.try_recv() {
            handle!(event);
        }
        let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
            return profile;
        };
        if remaining.is_zero() {
            return profile;
        }
        match events_rx.recv_timeout(remaining) {
            Ok(event) => handle!(event),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => return profile,
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                // All senders are gone, so the server is stopping. Without this wait the
                // loop would run without a pause.
                std::thread::sleep(remaining);
                return profile;
            }
        }
    }
}

#[cfg(test)]
mod event_profile_tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn the_detail_names_the_single_slowest_packet() {
        let mut p = EventProfile::default();
        p.record(
            EventLabel::Packet {
                opcode: 0x0f,
                ex: None,
            },
            ms(2),
        );
        p.record(
            EventLabel::Packet {
                opcode: 0xd0,
                ex: Some(0x005f),
            },
            ms(370),
        );
        p.record(EventLabel::Db, ms(4));

        let detail = p.detail();
        assert!(detail.contains("3 handled"), "{detail}");
        // 0xd0 alone would stand for every extended packet.
        assert!(
            detail.contains("slowest single packet 0xd0:0x005f 370.0 ms"),
            "{detail}"
        );
        // …and the per-kind split separates "our own DB callback" from "a
        // packet", worst-first like the step list it hangs off.
        assert!(
            detail.ends_with("by kind: net 2×372.0 ms, db 1×4.0 ms"),
            "{detail}"
        );
        // A kind that contributed nothing is left out rather than logged as 0.
        assert!(!detail.contains("path"), "{detail}");
        assert!(!detail.contains("login-link"), "{detail}");
    }

    /// The other shape an overrun takes: nothing individually slow, just a lot
    /// of it. The count is what distinguishes the two, so it is always there.
    #[test]
    fn a_flood_of_cheap_events_is_visible_as_a_count() {
        let mut p = EventProfile::default();
        for _ in 0..500 {
            p.record(
                EventLabel::Packet {
                    opcode: 0x0f,
                    ex: None,
                },
                ms(1),
            );
        }
        let detail = p.detail();
        assert!(detail.contains("500 handled"), "{detail}");
        assert!(
            detail.contains("slowest single packet 0x0f 1.0 ms"),
            "{detail}"
        );
        assert_eq!(p.busy, ms(500));
    }

    #[test]
    fn an_empty_event_phase_adds_no_clause() {
        assert_eq!(EventProfile::default().detail(), "");
        assert_eq!(EventProfile::default().busy, Duration::ZERO);
    }

    /// Packets and the connect/disconnect events share the `net` slot because
    /// they share a service; the other three channels each get their own.
    #[test]
    fn every_label_counts_against_its_service_channel() {
        assert_eq!(
            EventLabel::Packet {
                opcode: 0,
                ex: None
            }
            .kind_index(),
            EventLabel::Net("connect").kind_index()
        );
        let indices = [
            EventLabel::Net("connect").kind_index(),
            EventLabel::Login.kind_index(),
            EventLabel::Db.kind_index(),
            EventLabel::Path.kind_index(),
        ];
        assert_eq!(indices, [0, 1, 2, 3], "one slot each, in EVENT_KINDS order");
        assert!(indices.iter().all(|i| *i < EVENT_KINDS.len()));
    }
}
