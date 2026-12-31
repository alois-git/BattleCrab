//! The whole changing state of the game. Only the game thread touches it, so it needs no
//! locks (see `docs/THREADING_MODEL.md`).

use std::collections::HashMap;

use crate::data::GameData;
use crate::db;
use crate::geo::GeoEngine;
use crate::loginlink::CommandTx;
use crate::scheduler::{ScheduledTask, Scheduler};
use crate::session::{ClientSession, ClientTable, SessionKey};
use crate::store::EntityStore;
use rand::RngExt;

/// A favorite of the community board. `add_date` is stored as text (`yyyy-MM-dd HH:mm:ss`),
/// as it is shown.
#[derive(Clone, Debug)]
pub struct Favorite {
    pub fav_id: i32,
    pub title: String,
    pub bypass: String,
    pub add_date: String,
}

/// Regions are squares of 2048 units (2^11), 16 x 16 per map tile of 32768 units.
pub const REGION_SHIFT: i32 = 11;

/// The region a position is in.
pub fn region_of(x: i32, y: i32) -> (i32, i32) {
    (x >> REGION_SHIFT, y >> REGION_SHIFT)
}

/// Whether `b` is one of the nine regions around `a`, `a` included. Players see everything
/// in these nine regions, and most packets are sent only to them.
pub fn regions_adjacent(a: (i32, i32), b: (i32, i32)) -> bool {
    (a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 1
}

/// A client that has sent `AuthLogin` and waits for the login server's
/// `PlayerAuthResponse`.
pub struct WaitingClient {
    pub client_id: u32,
    pub session_key: SessionKey,
}

/// What the game thread knows about the link to the login server. The link task itself only
/// sends and receives.
pub struct LoginState {
    /// Command channel to the login-link task.
    pub link: CommandTx,
    /// Accounts awaiting `PlayerAuthResponse`, keyed by account name.
    pub waiting: HashMap<String, WaitingClient>,
    /// The accounts that are logged in here, with their client ids.
    pub accounts_in_gameserver: HashMap<String, u32>,
    /// Assigned once the login server registers us.
    pub server_id: Option<i32>,
    pub server_name: Option<String>,
    /// The last server status sent to the login server. The `//server_login` page shows it.
    pub server_status: i32,
    /// The last player limit sent to the login server. The `//server_login` page shows it.
    pub max_players: i32,
    /// Tells the link task to connect once all boot data is loaded (`DbEvent::ClansLoaded`
    /// is the last). `None` in tests.
    pub ready: Option<tokio::sync::oneshot::Sender<()>>,
}

/// Closes connections that do not log in in time: the settings of `Security.ini` and the
/// recent offences by address. See `game_loop::net::auth_guard`.
pub struct AuthGuard {
    pub cfg: crate::config::SecurityConfig,
    /// When each address has offended recently, in milliseconds, oldest first.
    pub strikes: HashMap<std::net::IpAddr, Vec<i64>>,
}

impl Default for AuthGuard {
    /// Switched off. The game loop sets it from `Security.ini` at the start. In tests it
    /// stays off, so that clients without a login are not dropped.
    fn default() -> Self {
        Self {
            cfg: crate::config::SecurityConfig {
                unauthenticated_timeout_ms: 0,
                ..Default::default()
            },
            strikes: HashMap::new(),
        }
    }
}

impl LoginState {
    fn new(link: CommandTx) -> Self {
        Self {
            link,
            waiting: HashMap::new(),
            accounts_in_gameserver: HashMap::new(),
            server_id: None,
            server_name: None,
            server_status: crate::loginlink::status::STATUS_AUTO,
            max_players: 0,
            ready: None,
        }
    }
}

/// When a region starts and stops being active. Monsters only act in active regions.
#[derive(Debug, Clone, Copy)]
pub struct RegionActivation {
    /// Tick from which this region counts as active (`GridNeighborTurnOnTime`).
    pub activate_at: u64,
    /// Tick until which it stays active (`GridNeighborTurnOffTime`).
    pub active_until: u64,
}

pub struct World {
    /// Counts the ticks, 10 per second. The game time also comes from it.
    pub tick: u64,
    pub scheduler: Scheduler,
    /// The connected clients by client id. [`ClientTable`] also finds the client of a
    /// player.
    pub clients: ClientTable,
    /// The hardware id of each client by client id, sent in `RequestHardWareInfo`. Used for
    /// HWID punishments and `//hwid`, and cleared on disconnect.
    pub hwids: HashMap<u32, crate::network::client_packets::session::HardwareInfo>,
    /// The protocol version of each client by client id. Only `//charinfo` shows it.
    /// Cleared on disconnect.
    pub protocol_versions: HashMap<u32, i32>,
    /// Players who get no inventory refresh for now, by object id.
    ///
    /// This is set when a shop, warehouse or wear window opens, and
    /// [`ScheduledTask::InventoryEnable`] clears it 1500 ms later. While such a window
    /// opens, the client asks for the item list, and an answer would close the new window.
    pub inventory_blocked: std::collections::HashSet<i32>,
    /// Private shops whose player has disconnected, by the player's object id. They are the
    /// only players in `objects` without an entry in `clients`. See
    /// `game_loop::commerce::offline_trade`.
    pub offline_traders: HashMap<i32, crate::game_loop::commerce::offline_trade::OfflineTrader>,
    /// Every player and NPC in the world, by object id.
    pub objects: EntityStore,
    /// The object ids of the NPCs in each region, kept up to date by
    /// `visibility::update_npc_region`.
    pub npc_regions: rustc_hash::FxHashMap<(i32, i32), Vec<i32>>,
    /// The object ids of the NPCs of each template, so that finding them does not need a
    /// search through all objects. `spawn_npc_entity` and `death::despawn_npc` keep it up
    /// to date.
    pub npcs_by_id: rustc_hash::FxHashMap<i32, Vec<i32>>,
    /// Spawn groups (spawn index, group index) that a script removed with
    /// `spawn_scripts::despawn_group_named`. Their NPCs do not respawn until the script
    /// fills the group again.
    pub stopped_spawn_groups: rustc_hash::FxHashSet<(usize, usize)>,
    /// Names of the monster groups that stand in the catacombs and necropolises now. They
    /// change with the period of the Seven Signs and with the owners of the seals.
    pub seven_signs_monster_groups: Vec<&'static str>,
    /// The object ids of the players in each region. A packet for the players around a
    /// place only needs to look at nine regions instead of at every client.
    ///
    /// It includes private shops without a client (`offline_traders`). Only
    /// [`set_player_region`](Self::set_player_region), [`index_player`](Self::index_player)
    /// and [`unindex_player`](Self::unindex_player) may change it, so that it always
    /// matches the `RegionCell` components.
    /// [`debug_check_player_regions`](Self::debug_check_player_regions) checks this on
    /// every tick in debug and test builds.
    player_regions: rustc_hash::FxHashMap<(i32, i32), Vec<i32>>,
    /// When each effect zone acts next, by its index in `data.zone_data.zones`. See
    /// [`crate::game_loop::space::effect_zones`].
    pub effect_zone_next_tick: HashMap<usize, u64>,
    /// The shadow items that are losing mana, by object id, with the tick of the next loss.
    /// The tick tells a current timer from one that an earlier session of the player has
    /// left behind. See [`crate::game_loop::items::item_mana`].
    pub item_mana_consuming: HashMap<i32, u64>,
    /// Items that a player has linked in the chat, as item object id and the player's
    /// object id. Others may only look at an item on this list. The player's logout removes
    /// them. See [`crate::game_loop::social::chat`].
    pub published_items: HashMap<i32, i32>,
    pub minions_placed: usize,
    /// Forge of the Gods: kills since `FogRefresh` last reset the counter (every 15
    /// seconds). More kills bring stronger Lavasauruses.
    pub fog_kill_count: i32,
    /// The running script timers by script, timer name, NPC and player (0 for none). A
    /// `ScriptTimer` task with another number than the one stored here was cancelled. See
    /// `game_loop::quests::ctx_timers`.
    pub script_timers: HashMap<(&'static str, String, i32, i32), u64>,
    pub sepulcher_runs: crate::scripts::four_sepulchers::SepulcherRuns,
    pub antharas: crate::scripts::antharas::AntharasState,
    pub baium: crate::scripts::baium::BaiumState,
    pub frintezza: crate::scripts::frintezza::FrintezzaState,
    pub sailren: crate::scripts::sailren::SailrenState,
    pub valakas: crate::scripts::valakas::ValakasState,
    pub race: crate::scripts::race::RaceState,
    pub orfen: crate::scripts::orfen::OrfenState,
    pub queen_ant_larva: Option<i32>,
    pub zaken: crate::scripts::zaken::ZakenState,
    pub pending_boss_spawns: Vec<(usize, usize, usize)>,
    pub boss_records: crate::game_loop::boss_respawn::BossRecords,
    /// Where each boss is in the spawn data, by NPC id. Only for bosses whose respawn time
    /// is saved (`dbSave`).
    pub boss_spawn_refs: HashMap<i32, (usize, usize, usize)>,
    /// The object ids of the doors in each region. Doors never move.
    pub door_regions: HashMap<(i32, i32), Vec<i32>>,
    /// The object ids of the static objects in each region, such as town maps and thrones.
    pub static_regions: HashMap<(i32, i32), Vec<i32>>,
    /// Next transient NPC object id (see `model::npc::FIRST_NPC_OBJECT_ID`).
    pub next_npc_object_id: i32,
    /// Next `ActiveBuff::instance_id` to hand out.
    pub next_buff_instance_id: u64,
    /// Unused object ids that the database thread has reserved, so that new items get an id
    /// at once.
    pub id_pool: std::ops::Range<i64>,
    pub login: LoginState,
    /// Drops connections that do not authenticate in time, and bans the
    /// addresses that keep doing it.
    pub auth_guard: AuthGuard,
    /// `CharMaxNumber`, sent in `CharSelectionInfo`.
    pub max_characters_per_account: i32,
    /// `DeleteCharAfterDays`. With 0, a character is deleted at once.
    pub delete_days: i32,
    /// `StartingAdena`, given to a new character.
    pub starting_adena: i64,
    /// Static game data (templates, experience table, …).
    pub data: GameData,
    /// The object ids of all boats, so that the visibility code does not have to search for
    /// them.
    pub boats: Vec<i32>,
    /// The geodata, for sight, walking and heights. Empty until boot has loaded it, and
    /// then everything is passable. The path worker shares it.
    pub geo: std::sync::Arc<GeoEngine>,
    /// `PathFinding` of `GeoEngine.ini`. If it is not 0, the geodata limits movement, and
    /// blocked moves go to the path worker.
    pub path_finding: i32,
    /// Sends requests to the path worker. `new()` sets a channel without a worker, which
    /// ignores all requests.
    pub path: crate::geo::worker::PathReqTx,
    /// The pathfinding settings, for `//path_find`, which searches on the game thread and
    /// not in the worker.
    pub path_cfg: crate::geo::path::PathConfig,
    /// `GeoEditPath` of `GeoEngine.ini`, where `//geosave` and `//geosaveall` write.
    pub geoedit_path: String,
    /// The number of the last path request. Older answers than the one a player waits for
    /// are ignored.
    pub path_seq: u64,
    /// Logs the opcode of every incoming packet. Switched with `//debug packets on|off`.
    pub debug_packets: bool,
    /// The game thread's shutdown handle (`//server_shutdown`); `None` only in
    /// tests, where requesting it is a no-op.
    pub shutdown_signal: Option<crate::game_loop::Shutdown>,
    /// A running `//server_shutdown|restart` countdown: (deadline tick,
    /// restart?). Cleared by `//server_abort`.
    pub pending_shutdown: Option<(u64, bool)>,
    /// The settings for combat, AI and rewards. Boot replaces the defaults.
    pub cfg: crate::config::CombatConfig,

    /// All quest and NPC scripts. They do not change after boot. Clone the `Arc` before
    /// passing `&mut World` to a script.
    pub quests: std::sync::Arc<crate::game_loop::quests::QuestRegistry>,
    /// Which regions are or will be active. See `npc::ai::refresh_active_regions`.
    pub region_activation: std::collections::HashMap<(i32, i32), RegionActivation>,

    /// All clans by clan id.
    pub clans: HashMap<i32, crate::model::clan::Clan>,
    /// All declared clan wars, changed by `game_loop/clans/wars.rs`.
    pub clan_wars: Vec<crate::model::clan::ClanWarDeclaration>,
    /// All stored crest images by id.
    pub crests: HashMap<i32, crate::model::clan::Crest>,
    /// The id of the next crest. An id is never used twice, because clients keep the images
    /// they have already seen.
    pub next_crest_id: i32,

    /// The grand bosses with their status and respawn time, by NPC id. A boss without an
    /// NPC template is left out.
    pub grand_bosses: HashMap<i32, crate::model::grand_boss::GrandBoss>,

    /// The cursed weapons, Zariche and Akamanah. The settings come from
    /// `CursedWeapons.xml`, the state from the database.
    pub cursed_weapons: Vec<crate::model::cursed_weapon::CursedWeapon>,

    /// The castles. The owner is the clan whose `castle_id` names the castle.
    pub castles: Vec<crate::model::castle::Castle>,

    /// The siege of each castle, by castle id. Only the registered clans are saved.
    pub sieges: HashMap<i32, crate::model::siege::Siege>,

    /// The seeds and crops that the castles offer and buy. The list of all seeds is in
    /// `data.manor`.
    pub manor: crate::model::manor::ManorState,

    /// The clan halls by id, with their owners.
    pub clan_halls: HashMap<i32, crate::model::clan_hall::ClanHall>,

    /// The sieges of clan halls, by hall id.
    pub hall_sieges: std::collections::BTreeMap<i32, crate::model::hall_siege::HallSiege>,

    /// The bids in the clan hall auctions, by hall id and then clan id.
    pub clan_hall_bids: HashMap<i32, HashMap<i32, crate::model::clan_hall::ClanHallBid>>,

    /// The rented functions of the clan halls, by hall id and then function.
    pub clan_hall_functions: HashMap<
        i32,
        HashMap<crate::model::clan_hall::HallFunction, crate::model::clan_hall::ActiveFunction>,
    >,

    /// The halls up for auction, by hall id.
    pub clan_hall_auctions: HashMap<i32, crate::model::clan_hall::ClanHallAuction>,

    /// What a clan filled in at the auctioneer to sell its hall, until it confirms.
    /// By clan id.
    pub clan_hall_sale_offers: HashMap<i32, crate::model::clan_hall::ClanHallSaleOffer>,

    /// The rented functions of the castles, by castle id and function type. Loaded from the
    /// table `castle_functions`.
    pub castle_functions: HashMap<(i32, i32), crate::model::castle::CastleFunc>,

    /// The notice of each clan, by clan id, and whether it is shown. Edited on the clan
    /// page of the community board.
    pub clan_notices: HashMap<i32, (bool, String)>,

    /// The adena that `//zone_visual` has dropped along the borders of zones, so that
    /// `//zone_visual_clear` removes only those.
    pub zone_debug_items: Vec<i32>,

    /// How many of a limited item a shop has left, and when it is filled up again, by buy
    /// list id and item id. An item that is not here has its full stock. See
    /// [`crate::game_loop::commerce::shop`].
    pub buy_list_stock: HashMap<(i32, i32), crate::game_loop::commerce::shop::ProductStock>,

    /// The mercenaries of each castle, by castle id. The owning clan posts them with
    /// tickets between sieges, and they appear with the guards when the siege starts.
    pub mercenaries: HashMap<i32, Vec<crate::model::siege::Mercenary>>,

    /// The Grand Olympiad: the period, the nobles and the two queues.
    pub olympiad: crate::model::olympiad::OlympiadState,

    /// The instances of the world, for example those of the Olympiad.
    pub instances: crate::model::instance::InstanceManager,

    /// The weekly lottery.
    pub lottery: crate::model::lottery::LotteryState,

    /// The ranking of the Fishing Championship.
    pub fish_championship: crate::game_loop::activities::fishing::championship::FishChampionship,

    /// The raid points of each character by boss.
    pub raid_points: crate::game_loop::npc::raid_points::RaidPoints,

    /// The Seven Signs competition, seals and signed-up players.
    pub seven_signs: crate::model::seven_signs::SevenSignsState,
    /// The corners of the zones that game masters are drawing, by game master.
    pub zone_corners: std::collections::HashMap<i32, Vec<(i32, i32, i32)>>,
    pub announcements: crate::data::announcements::Announcements,
    pub auto_spawns: crate::model::auto_spawn::AutoSpawns,
    pub festival: crate::model::festival::FestivalState,
    pub rift: crate::model::rift::RiftState,

    /// The party matching rooms and the list of players looking for a party.
    pub matching_rooms: crate::model::matching_room::MatchingRoomManager,

    /// The object id of every character by name in lower case, for features that also work
    /// with offline characters.
    pub char_ids_by_name: HashMap<String, i32>,

    /// The characters that each character ignores, by object id.
    ///
    /// It is not part of the player, because the owner may be offline. Ask through
    /// `game_loop::block_list::is_blocked`, which also checks whether the player refuses
    /// all messages.
    pub block_lists: HashMap<i32, std::collections::HashSet<i32>>,

    /// The Monster Race Track.
    pub monster_race: crate::model::monster_race::MonsterRaceState,

    /// The active punishments: jail, ban and chat ban.
    pub punishments: crate::model::punishment::PunishmentManager,

    /// The petitions waiting for a game master. They are not saved.
    pub petitions: crate::model::petition::PetitionManager,

    /// When the premium time of each account ends, in milliseconds. The keys are account
    /// names in lower case.
    pub premium: HashMap<String, i64>,

    /// The favorites of the community board, by character, newest first. Every change is
    /// saved at once.
    pub bbs_favorites: HashMap<i32, Vec<Favorite>>,

    /// The id of the next favorite. It is counted here and not by the database, because the
    /// page needs it at once for the delete button.
    pub next_fav_id: i32,

    /// The last page each player has opened on the community board, as title and link.
    /// `bbs_add_fav` turns it into a favorite.
    pub cb_last_bypass: HashMap<i32, (String, String)>,

    /// All parties by id.
    pub parties: HashMap<u32, crate::model::party::Party>,
    pub next_party_id: u32,
    /// All command channels by id.
    pub command_channels: HashMap<u32, crate::model::command_channel::CommandChannel>,
    pub next_command_channel_id: u32,
    /// Who is channeling which skill on each target: target, skill id, casters. The number
    /// of casters is the level at which the skill takes effect. `stop_channelizing` removes
    /// a caster when the cast ends.
    pub channelized: HashMap<i32, HashMap<i32, std::collections::HashSet<i32>>>,
    /// The variables that belong to no player, from the table `global_variables`. Use
    /// [`crate::game_loop::upkeep::global_vars`], which also saves them.
    pub global_vars: HashMap<String, String>,
    pub duels: HashMap<u32, crate::game_loop::combat::duel::Duel>,
    pub next_duel_id: u32,
    /// The monster groups of the `//mobgroup_*` commands, by group id.
    pub mob_groups: HashMap<i32, crate::model::mob_group::MobGroup>,
    /// The object ids of the items on the ground in each region.
    pub ground_item_regions: HashMap<(i32, i32), Vec<i32>>,
    /// Generation counter for `PendingRequest`s (stale `RequestTimeout`
    /// tasks no-op on mismatch, like `path_seq`).
    pub request_seq: u64,
    /// Same, for the per-player `PcCafeReward` task.
    pub pc_cafe_seq: u64,
    /// Command channel to the DB thread.
    pub db: db::CmdTx,
    /// The tick at which each player is saved next. The saves are spread out, one per cycle
    /// of `game_loop::autosave_tick`. A crash can lose only what has happened since a
    /// player's last save.
    pub player_autosave_due: HashMap<i32, u64>,
    pub no_restart_logins: crate::game_loop::space::no_restart::NoRestartLogins,
    /// The tick at which a teleport is finished without the client's `Appearing`, by
    /// player. `TeleportWatchdogTimeout` sets the delay. The entry is removed when
    /// `Appearing` arrives or the player logs out.
    pub teleport_watchdog_due: HashMap<i32, u64>,
    /// Players who use `.apon`, which drinks potions automatically. It is off again after a
    /// new login.
    pub auto_potion_players: std::collections::HashSet<i32>,
    /// How often in a row each auto-playing character had nothing to do. After some time it
    /// is moved a little.
    pub auto_play_idle: HashMap<i32, u32>,
    /// The random number generator. Use [`roll`](Self::roll), which tests can control with
    /// `forced_rolls`.
    ///
    /// The `RefCell` lets `roll` take `&self`, so that code can roll while it borrows
    /// something else from the world.
    pub rng: std::cell::RefCell<rand::rngs::StdRng>,
    /// The skill whose damage is being applied right now, so that the `on_attack` of
    /// scripts knows it. `None` for a normal attack.
    pub(crate) quest_attack_skill: Option<i32>,
    /// For tests: the values that `roll()` returns next instead of random ones.
    #[cfg(test)]
    pub forced_rolls: std::cell::RefCell<std::collections::VecDeque<i32>>,
    /// Lets tests fix the time that [`World::now_millis`] returns. Some rules depend on the
    /// calendar. For example, teleports cost half from 20:00 on Mondays and Tuesdays.
    #[cfg(test)]
    pub forced_now_millis: Option<i64>,
}

impl World {
    pub fn new(
        link: CommandTx,
        max_characters_per_account: i32,
        delete_days: i32,
        starting_adena: i64,
        data: GameData,
        db: db::CmdTx,
    ) -> Self {
        // Quest 350's Soul Crystal kill/skill-see NPCs come from data, not a
        // compile-time table, so gather them before `data` moves into the struct.
        let soul_crystal_npc_ids: Vec<i32> = data.soul_crystal_data.leveling_npc_ids().collect();
        let berserker_kill_ids = crate::scripts::monster_ais::berserker_kill_ids(&data.npc_data);
        Self {
            tick: 0,
            scheduler: Scheduler::new(),
            clients: ClientTable::new(),
            hwids: HashMap::new(),
            protocol_versions: HashMap::new(),
            inventory_blocked: std::collections::HashSet::new(),
            offline_traders: HashMap::new(),
            objects: EntityStore::new(),
            npc_regions: rustc_hash::FxHashMap::default(),
            npcs_by_id: rustc_hash::FxHashMap::default(),
            stopped_spawn_groups: rustc_hash::FxHashSet::default(),
            seven_signs_monster_groups: Vec::new(),
            player_regions: rustc_hash::FxHashMap::default(),
            effect_zone_next_tick: HashMap::new(),
            item_mana_consuming: HashMap::new(),
            published_items: HashMap::new(),
            minions_placed: 0,
            fog_kill_count: 0,
            script_timers: HashMap::new(),
            sepulcher_runs: Default::default(),
            antharas: Default::default(),
            baium: Default::default(),
            frintezza: Default::default(),
            sailren: Default::default(),
            valakas: Default::default(),
            race: Default::default(),
            orfen: Default::default(),
            queen_ant_larva: None,
            zaken: Default::default(),
            pending_boss_spawns: Vec::new(),
            boss_records: Default::default(),
            boss_spawn_refs: HashMap::new(),
            door_regions: HashMap::new(),
            static_regions: HashMap::new(),
            next_npc_object_id: crate::game_loop::npc::FIRST_NPC_OBJECT_ID,
            next_buff_instance_id: 1,
            id_pool: 0..0,
            login: LoginState::new(link),
            auth_guard: AuthGuard::default(),
            max_characters_per_account,
            delete_days,
            starting_adena,
            data,
            boats: Vec::new(),
            geo: std::sync::Arc::new(GeoEngine::empty()),
            path_finding: 2,
            path: std::sync::mpsc::channel().0,
            path_cfg: crate::geo::path::PathConfig::default(),
            geoedit_path: "saves/".to_string(),
            path_seq: 0,
            debug_packets: false,
            shutdown_signal: None,
            pending_shutdown: None,
            cfg: crate::config::CombatConfig::default(),
            quests: std::sync::Arc::new(crate::scripts::build_registry(
                soul_crystal_npc_ids,
                berserker_kill_ids,
            )),
            region_activation: std::collections::HashMap::new(),
            clans: HashMap::new(),
            clan_wars: Vec::new(),
            crests: HashMap::new(),
            next_crest_id: 1,
            grand_bosses: HashMap::new(),
            cursed_weapons: Vec::new(),
            castles: Vec::new(),
            sieges: HashMap::new(),
            manor: crate::model::manor::ManorState::default(),
            clan_halls: HashMap::new(),
            hall_sieges: std::collections::BTreeMap::new(),
            clan_hall_bids: HashMap::new(),
            clan_hall_functions: HashMap::new(),
            clan_hall_auctions: HashMap::new(),
            clan_hall_sale_offers: HashMap::new(),
            castle_functions: HashMap::new(),
            clan_notices: HashMap::new(),
            buy_list_stock: HashMap::new(),
            mercenaries: HashMap::new(),
            zone_debug_items: Vec::new(),
            olympiad: crate::model::olympiad::OlympiadState::default(),
            instances: crate::model::instance::InstanceManager::default(),
            lottery: crate::model::lottery::LotteryState::default(),
            fish_championship: Default::default(),
            raid_points: Default::default(),
            seven_signs: crate::model::seven_signs::SevenSignsState::default(),
            zone_corners: Default::default(),
            announcements: Default::default(),
            auto_spawns: crate::model::auto_spawn::AutoSpawns::default(),
            festival: crate::model::festival::FestivalState::default(),
            rift: crate::model::rift::RiftState::default(),
            matching_rooms: crate::model::matching_room::MatchingRoomManager::default(),
            char_ids_by_name: HashMap::new(),
            block_lists: HashMap::new(),
            monster_race: crate::model::monster_race::MonsterRaceState::default(),
            punishments: crate::model::punishment::PunishmentManager::default(),
            petitions: crate::model::petition::PetitionManager::default(),
            premium: HashMap::new(),
            bbs_favorites: HashMap::new(),
            next_fav_id: 1,
            cb_last_bypass: HashMap::new(),
            parties: HashMap::new(),
            next_party_id: 1,
            command_channels: HashMap::new(),
            next_command_channel_id: 1,
            channelized: HashMap::new(),
            global_vars: HashMap::new(),
            duels: HashMap::new(),
            next_duel_id: 1,
            mob_groups: HashMap::new(),
            ground_item_regions: HashMap::new(),
            request_seq: 0,
            pc_cafe_seq: 0,
            db,
            player_autosave_due: HashMap::new(),
            no_restart_logins: Default::default(),
            teleport_watchdog_due: HashMap::new(),
            auto_potion_players: std::collections::HashSet::new(),
            auto_play_idle: HashMap::new(),
            rng: std::cell::RefCell::new(rand::make_rng()),
            quest_attack_skill: None,
            #[cfg(test)]
            forced_rolls: std::cell::RefCell::new(std::collections::VecDeque::new()),
            #[cfg(test)]
            forced_now_millis: None,
        }
    }

    /// The current time in milliseconds, which tests can fix with `forced_now_millis`. Use
    /// it for every decision that players can notice, such as a price or an opening time.
    pub(crate) fn now_millis(&self) -> i64 {
        #[cfg(test)]
        if let Some(t) = self.forced_now_millis {
            return t;
        }
        commons::util::now_millis()
    }

    /// Next path-request sequence number (see `path_seq`).
    pub fn next_path_seq(&mut self) -> u64 {
        self.path_seq += 1;
        self.path_seq
    }

    /// Next transaction-request sequence number (see `request_seq`).
    pub fn next_request_seq(&mut self) -> u64 {
        self.request_seq += 1;
        self.request_seq
    }

    /// Next `PcCafeReward` task generation (see `pc_cafe_seq`).
    pub fn next_pc_cafe_seq(&mut self) -> u64 {
        self.pc_cafe_seq += 1;
        self.pc_cafe_seq
    }

    /// The object id of the client's player, `None` if the client is not in the world yet.
    pub fn player_oid(&self, client_id: u32) -> Option<i32> {
        match self.clients.get(&client_id)? {
            ClientSession::InGame(s) => Some(s.player_object_id()),
            _ => None,
        }
    }

    /// The object ids of all players in the world who have a client, in no fixed order.
    /// Collect them first if the loop needs `&mut World`.
    pub fn in_game_player_oids(&self) -> impl Iterator<Item = i32> + '_ {
        self.in_game_clients().map(|(_, object_id)| object_id)
    }

    /// Like [`in_game_player_oids`](Self::in_game_player_oids), with the client id first.
    pub fn in_game_clients(&self) -> impl Iterator<Item = (u32, i32)> + '_ {
        self.clients.iter().filter_map(|(&client_id, cs)| match cs {
            ClientSession::InGame(s) => Some((client_id, s.player_object_id())),
            _ => None,
        })
    }

    /// Add a freshly spawned player object to the region index. Called once,
    /// where the entity enters the store (enter-world).
    pub fn index_player(&mut self, object_id: i32, region: (i32, i32)) {
        let ids = self.player_regions.entry(region).or_default();
        if !ids.contains(&object_id) {
            ids.push(object_id);
        }
    }

    /// Removes a player from the region index. Call it before the player is despawned,
    /// while the `RegionCell` still exists. If the player is not in the expected region,
    /// every region is searched.
    pub fn unindex_player(&mut self, object_id: i32) {
        use crate::model::components::space::RegionCell;
        if let Some(region) = self
            .objects
            .get_component::<RegionCell>(&object_id)
            .map(|r| r.0)
            && let Some(ids) = self.player_regions.get_mut(&region)
        {
            let before = ids.len();
            ids.retain(|&id| id != object_id);
            if ids.len() != before {
                if ids.is_empty() {
                    self.player_regions.remove(&region);
                }
                return;
            }
        }
        self.player_regions.retain(|_, ids| {
            ids.retain(|&id| id != object_id);
            !ids.is_empty()
        });
    }

    /// Moves an object to another region. For a player it also updates the region index, so
    /// every change of a player's region must go through here. Returns the old region if it
    /// has changed.
    ///
    /// For an NPC only the `RegionCell` changes. `update_npc_region` updates the NPC index.
    pub fn set_player_region(&mut self, object_id: i32, new: (i32, i32)) -> Option<(i32, i32)> {
        use crate::model::components::space::RegionCell;
        let is_player = self
            .objects
            .has_component::<crate::model::Player>(&object_id);
        let cell = self.objects.get_component_mut::<RegionCell>(&object_id)?;
        let old = cell.0;
        if old == new {
            return None;
        }
        cell.0 = new;
        if !is_player {
            return Some(old);
        }
        if let Some(ids) = self.player_regions.get_mut(&old) {
            ids.retain(|&id| id != object_id);
            if ids.is_empty() {
                self.player_regions.remove(&old);
            }
        }
        self.player_regions.entry(new).or_default().push(object_id);
        Some(old)
    }

    /// The players around a region who have a client. Unlike
    /// [`players_visible_from`](Self::players_visible_from), it leaves out the private
    /// shops of disconnected players.
    pub fn in_game_players_visible_from(
        &self,
        region: (i32, i32),
    ) -> impl Iterator<Item = i32> + '_ {
        self.players_visible_from(region)
            .filter(|&oid| self.clients.client_of_player(oid).is_some())
    }

    /// The regions with at least one connected player. Private shops of disconnected
    /// players do not count, so they do not keep the monsters around a town active.
    pub fn occupied_player_cells(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.player_regions.iter().filter_map(|(&cell, ids)| {
            ids.iter()
                .any(|&oid| self.clients.client_of_player(oid).is_some())
                .then_some(cell)
        })
    }

    /// The object ids of the players in the nine regions around `region`, in no fixed
    /// order. Private shops of disconnected players are included. For the others see
    /// [`in_game_players_visible_from`](Self::in_game_players_visible_from). Collect them
    /// first if the loop needs `&mut World`.
    pub fn players_visible_from(&self, region: (i32, i32)) -> impl Iterator<Item = i32> + '_ {
        (-1..=1).flat_map(move |dx| {
            (-1..=1).flat_map(move |dy| {
                self.player_regions
                    .get(&(region.0 + dx, region.1 + dy))
                    .into_iter()
                    .flatten()
                    .copied()
            })
        })
    }

    /// Panics if the region index of the players does not match their `RegionCell`
    /// components.
    ///
    /// Code that forgets [`set_player_region`](Self::set_player_region) would silently hide
    /// packets from nearby players. The game loop therefore calls this on every tick in
    /// debug and test builds.
    #[cfg(debug_assertions)]
    pub fn debug_check_player_regions(&mut self) {
        use crate::model::components::space::RegionCell;
        let mut expected: rustc_hash::FxHashMap<(i32, i32), Vec<i32>> =
            rustc_hash::FxHashMap::default();
        self.objects
            .for_each_mut::<(&crate::model::Player, &RegionCell)>(|(p, cell)| {
                expected.entry(cell.0).or_default().push(p.object_id);
            });
        let mut actual: rustc_hash::FxHashMap<(i32, i32), Vec<i32>> = self.player_regions.clone();
        for ids in expected.values_mut() {
            ids.sort_unstable();
        }
        for ids in actual.values_mut() {
            ids.sort_unstable();
        }
        assert_eq!(
            actual, expected,
            "player region index drifted from the RegionCell components — a \
             player was moved without World::set_player_region"
        );
    }

    /// Sends a packet to every player in the world, for server-wide announcements. Clients
    /// that are still at the login or the character selection are left out.
    pub fn broadcast_to_all_online(&self, packet: &[u8]) {
        // All players share one buffer, so the packet is not copied for each.
        let shared = bytes::Bytes::copy_from_slice(packet);
        for cs in self.clients.values() {
            if matches!(cs, ClientSession::InGame(_)) {
                cs.send(shared.clone());
            }
        }
    }

    /// The object ids of the NPCs in the nine regions around `region`.
    pub fn npcs_visible_from(&self, region: (i32, i32)) -> Vec<i32> {
        let mut out = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(ids) = self.npc_regions.get(&(region.0 + dx, region.1 + dy)) {
                    out.extend_from_slice(ids);
                }
            }
        }
        out
    }

    /// Ground-item object ids visible from a region's 3×3 block (same shape as
    /// `npcs_visible_from`).
    pub fn ground_items_visible_from(&self, region: (i32, i32)) -> Vec<i32> {
        let mut out = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(ids) = self
                    .ground_item_regions
                    .get(&(region.0 + dx, region.1 + dy))
                {
                    out.extend_from_slice(ids);
                }
            }
        }
        out
    }

    /// Door object ids visible from a region's 3×3 block (the door half of
    /// `npcs_visible_from`).
    pub fn doors_visible_from(&self, region: (i32, i32)) -> Vec<i32> {
        let mut out = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(ids) = self.door_regions.get(&(region.0 + dx, region.1 + dy)) {
                    out.extend_from_slice(ids);
                }
            }
        }
        out
    }

    /// Static-object ids visible from a region's 3×3 block.
    pub fn statics_visible_from(&self, region: (i32, i32)) -> Vec<i32> {
        let mut out = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(ids) = self.static_regions.get(&(region.0 + dx, region.1 + dy)) {
                    out.extend_from_slice(ids);
                }
            }
        }
        out
    }

    /// Takes a new object id that is unique in the database. When few are left, it asks the
    /// database thread for more (`DbCommand::ReserveIds`). `None` if all are used before
    /// the new ones arrive.
    pub fn alloc_object_id(&mut self) -> Option<i32> {
        const LOW_WATER: i64 = 200;
        let remaining = self.id_pool.end - self.id_pool.start;
        if remaining == LOW_WATER {
            let _ = self.db.send(db::DbCommand::ReserveIds {
                count: db::ID_BLOCK_SIZE,
            });
        }
        self.id_pool.next().map(|id| id as i32)
    }

    /// For tests: sets the result of the next [`roll`](Self::roll).
    #[cfg(test)]
    pub fn force_roll(&self, value: i32) {
        self.forced_rolls.borrow_mut().push_back(value);
    }

    /// For tests: sets the results of the next rolls, in order.
    #[cfg(test)]
    pub fn force_rolls(&self, values: impl IntoIterator<Item = i32>) {
        self.forced_rolls.borrow_mut().extend(values);
    }

    /// For tests: removes the results that are left, so that the next rolls are random.
    #[cfg(test)]
    pub fn clear_forced_rolls(&self) {
        self.forced_rolls.borrow_mut().clear();
    }

    /// For tests: the next forced result, which stays in the queue. It shows that nothing
    /// has rolled.
    #[cfg(test)]
    pub fn forced_rolls_front(&self) -> Option<i32> {
        self.forced_rolls.borrow().front().copied()
    }

    /// For tests: how many forced results are left.
    #[cfg(test)]
    pub fn forced_rolls_len(&self) -> usize {
        self.forced_rolls.borrow().len()
    }

    pub fn castle(&self, castle_id: i32) -> Option<&crate::model::castle::Castle> {
        self.castles.iter().find(|c| c.id == castle_id)
    }

    /// The NPCs of this template that are in the world. Dead ones count until they
    /// disappear.
    pub fn npcs_with_id(&self, npc_id: i32) -> &[i32] {
        self.npcs_by_id.get(&npc_id).map_or(&[], |v| v.as_slice())
    }

    /// Mutable [`Self::castle`].
    pub fn castle_mut(&mut self, castle_id: i32) -> Option<&mut crate::model::castle::Castle> {
        self.castles.iter_mut().find(|c| c.id == castle_id)
    }

    pub fn roll(&self, bound: i32) -> i32 {
        #[cfg(test)]
        if let Some(v) = self.forced_rolls.borrow_mut().pop_front() {
            return v;
        }
        self.rng.borrow_mut().random_range(0..bound.max(1))
    }

    /// A random number from 0 up to 1. A forced roll `v` in a test gives `v / 1_000_000`.
    pub fn roll_f64(&self) -> f64 {
        self.roll(1_000_000) as f64 / 1_000_000.0
    }

    /// A random number from the normal distribution with mean 0 and standard deviation 1.
    /// It is made from two [`roll_f64`](Self::roll_f64) with the Box-Muller method, so
    /// tests can force it.
    pub fn roll_gaussian(&self) -> f64 {
        // `u1` must be non-zero for `ln`; `roll_f64` is [0, 1).
        let u1 = self.roll_f64().max(f64::MIN_POSITIVE);
        let u2 = self.roll_f64();
        (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
    }

    /// Takes out every task that is due this tick. `game_loop::apply_due_tasks` runs them.
    pub fn drain_due_tasks(&mut self) -> Vec<ScheduledTask> {
        self.scheduler.drain_due(self.tick)
    }
}
