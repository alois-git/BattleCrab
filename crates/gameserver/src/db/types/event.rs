//! `DbEvent` — the DB→game half of the thread protocol. Drained by the game
//! loop each tick, so a read's continuation runs the moment the row arrives.

use super::super::CharData;
use super::super::NpcRespawnRow;
use super::super::OfflineTraderRow;
use super::CreateResult;
use super::rows::{
    ClanHallBidRow, ClanHallRow, CursedWeaponRow, CustomMailRow, GroundItemRow, HeroRow,
    ManorProcureRow, ManorProductionRow, OlympiadEomRow, OlympiadNobleRow, ResidenceFunctionRow,
    SiegeClanRow,
};

/// DB thread → game thread (drained in tick step 2).
pub enum DbEvent {
    /// `GlobalVariablesManager.restoreMe()` — the whole table, at boot.
    GlobalVariablesLoaded { entries: Vec<(String, String)> },
    /// `ItemsOnGroundManager.load()` — every row of `itemsonground`, sent only
    /// when `SaveDroppedItem` is on (Java returns early otherwise).
    GroundItemsLoaded { items: Vec<GroundItemRow> },
    /// `send_list` = push a fresh `CharSelectionInfo` to the client (login,
    /// delete, restore, and after character creation, where CT_0 sends it
    /// before `CharCreateOk`).
    CharactersLoaded {
        client_id: u32,
        account: String,
        chars: Vec<CharData>,
        send_list: bool,
    },
    CharacterCreated {
        client_id: u32,
        result: CreateResult,
    },
    /// The answer to `DbCommand::CheckPetName`.
    PetNameChecked {
        client_id: u32,
        collar_object_id: i32,
        name: String,
        is_taken: bool,
    },
    CharCount {
        account: String,
        count: u8,
        del_times: Vec<i64>,
    },
    /// A reserved object-id block `[start, end)` for the game thread's
    /// runtime allocations (loot items). One is pushed unprompted at boot.
    IdBlock { start: i64, end: i64 },
    /// The full clan table (`ClanTable` boot load), pushed unprompted at
    /// boot like the first `IdBlock`.
    ClansLoaded {
        clans: Vec<crate::model::clan::Clan>,
        wars: Vec<crate::model::clan::ClanWarDeclaration>,
        crests: Vec<crate::model::clan::Crest>,
        /// `clan_notices` rows as `clan_id → (enabled, notice)`.
        notices: Vec<(i32, bool, String)>,
    },
    /// The whole `npc_respawns` table (Java `DBSpawnManager.load`), pushed
    /// unprompted at boot. See [`NpcRespawnRow`].
    NpcRespawnsLoaded { rows: Vec<NpcRespawnRow> },
    /// `OfflineTraderTable.restoreOfflineTraders`' two queries, already joined:
    /// every stored shop with its full character and its item lines. Pushed
    /// unprompted at boot (before `ClansLoaded`), like the other restores; the
    /// game thread applies the config gates and `OfflineMaxDays`.
    OfflineTradersLoaded { traders: Vec<OfflineTraderRow> },
    /// The whole `account_premium` table (Java `PremiumManager` cache),
    /// pushed unprompted at boot. `(account_name lowercase, enddate millis)`.
    PremiumLoaded { entries: Vec<(String, i64)> },
    /// The most recent `lottery` row (Java `Lottery.SELECT_LAST_LOTTERY`) for the
    /// lifecycle, plus every finished round's draw result (round id →
    /// [`DrawnRound`](crate::model::lottery::DrawnRound)) for offline prize
    /// claim. Pushed unprompted at boot; `row` is `None` on a first-ever boot.
    LotteryLoaded {
        row: Option<crate::model::lottery::LotteryRow>,
        draws: Vec<(i32, crate::model::lottery::DrawnRound)>,
    },
    /// Every `fishing_championship` row, `(player_name, fish_length,
    /// rewarded)`. Pushed unprompted at boot.
    FishingChampionshipLoaded { rows: Vec<(String, f64, i32)> },
    /// Every `character_raid_points` row, `(char_id, boss_id, points)`.
    /// Pushed unprompted at boot.
    RaidPointsLoaded { rows: Vec<(i32, i32, i32)> },
    /// The persisted (offline) sold tickets of `round` for a draw — the reply to
    /// [`super::command::DbCommand::LoadCustomMail`] — the pending rows, in table order.
    CustomMailLoaded { rows: Vec<CustomMailRow> },
    /// [`super::command::DbCommand::LoadLotteryTickets`]. `(object_id, enchant, custom_type2)`
    /// per ticket item 4442; the draw dedupes these against online inventories.
    LotteryTicketsLoaded {
        round: i32,
        rows: Vec<(i32, i32, i32)>,
    },
    /// The Monster Race history + current lane bets (Java `MonsterRace
    /// .loadHistory`/`loadBets`), pushed unprompted at boot.
    MdtLoaded {
        history: Vec<crate::model::monster_race::HistoryInfo>,
        bets: Vec<(i32, i64)>,
    },
    /// The offline character name -> id table (Java `CharInfoTable`). Pushed
    /// unprompted at boot.
    CharNamesLoaded {
        char_ids_by_name: Vec<(String, i32)>,
        /// Every character's ignore list (Java `BlockList`), wanted at the same
        /// moment: an ignore list names characters who need not be online.
        block_lists: Vec<(i32, std::collections::HashSet<i32>)>,
    },
    /// The active punishments (Java `PunishmentManager.load`, G31), pushed
    /// unprompted at boot. Already-expired rows are filtered out here; `next_id`
    /// seeds the game-thread id allocator past the highest loaded id.
    PunishmentsLoaded {
        next_id: i32,
        punishments: Vec<crate::model::punishment::Punishment>,
    },
    /// The whole `buffer_schemes` table (Java `SchemeBufferTable.load`), pushed
    /// unprompted at boot. `(object_id, scheme_name, skill_ids)`; skills not in
    /// the available-buff table are filtered on the game thread.
    BufferSchemesLoaded {
        entries: Vec<(i32, String, Vec<i32>)>,
    },
    /// The whole `bbs_favorites` table (Java `FavoriteBoard` loads per-player on
    /// demand; this port caches all rows at boot like `buffer_schemes`), pushed
    /// unprompted at boot. `(player_id, fav_id, title, bypass, add_date)`,
    /// newest first.
    FavoritesLoaded {
        entries: Vec<(i32, i32, String, String, String)>,
    },
    /// The `grandboss_data` table (Java `GrandBossManager.init`), pushed
    /// unprompted at boot. Filtered to known NPC templates on the game thread.
    GrandBossesLoaded {
        bosses: Vec<crate::model::grand_boss::GrandBoss>,
    },
    /// The `cursed_weapons` state table (Java `CursedWeaponsManager.restore`),
    /// pushed unprompted at boot; overlaid onto the XML config on the game thread.
    CursedWeaponsLoaded { rows: Vec<CursedWeaponRow> },
    /// The `castle` table (Java `CastleManager.load`), pushed unprompted at boot.
    CastlesLoaded {
        castles: Vec<crate::model::castle::Castle>,
    },
    /// The `castle_functions` table (Java `Castle.loadFunctions`), as
    /// `(castle id, function type, function)`.
    CastleFunctionsLoaded {
        functions: Vec<(i32, i32, crate::model::castle::CastleFunc)>,
    },
    /// The `siege_clans` table (Java `Siege.loadSiegeClan`), pushed unprompted at
    /// boot after `CastlesLoaded`. Grouped into per-castle sieges on the game thread.
    /// `interrupted` holds the sieges that were under way when the server stopped.
    SiegesLoaded {
        rows: Vec<SiegeClanRow>,
        interrupted: Vec<models::entity::running_castle_sieges::Model>,
    },
    /// The `clanhall` table (Java `ClanHall` ownership load) — id → owner/paidUntil.
    /// Overlaid onto the static hall defs on the game thread.
    ClanHallsLoaded { rows: Vec<ClanHallRow> },
    /// The running clan hall auctions and the bids on them.
    ClanHallAuctionsLoaded {
        auctions: Vec<models::entity::clanhall_auctions::Model>,
        bids: Vec<ClanHallBidRow>,
    },
    /// The `residence_functions` table — active hall function upgrades, restored
    /// at boot.
    ResidenceFunctionsLoaded { rows: Vec<ResidenceFunctionRow> },
    /// `olympiad_data` (the single id=0 row) + all `olympiad_nobles`
    /// (Java `Olympiad.load`), loaded once at boot.
    OlympiadLoaded {
        current_cycle: i32,
        period: i32,
        olympiad_end: i64,
        validation_end: i64,
        next_weekly_change: i64,
        nobles: Vec<OlympiadNobleRow>,
        /// The last completed cycle's snapshot (`olympiad_nobles_eom`) — what
        /// the Olympiad Manager's class leaderboard shows.
        eom: Vec<OlympiadEomRow>,
    },
    /// `SevenSigns.restoreSevenSignsData`: the status row (absent on an empty
    /// database) and every player's row, loaded at boot.
    SevenSignsLoaded {
        status: Option<models::entity::seven_signs_status::Model>,
        players: Vec<models::entity::seven_signs::Model>,
        /// `SevenSignsFestival.restoreFestivalData`'s records.
        festival: Vec<models::entity::seven_signs_festival::Model>,
    },
    /// `CHSiegeManager.loadClanHalls` and each `ClanHallSiegeEngine`'s
    /// `loadAttackers`/`loadGuards`: the `siegable_clanhall`,
    /// `clanhall_siege_attackers` and `clanhall_siege_guards` rows.
    HallSiegesLoaded {
        halls: Vec<models::entity::siegable_clanhall::Model>,
        attackers: Vec<models::entity::clanhall_siege_attackers::Model>,
        guards: Vec<models::entity::clanhall_siege_guards::Model>,
        flag_war_clans: Vec<models::entity::siegable_hall_flagwar_attackers::Model>,
        flag_war_members: Vec<models::entity::siegable_hall_flagwar_attackers_members::Model>,
        rainbow_attackers: Vec<models::entity::rainbowsprings_attacker_list::Model>,
    },
    /// `DimensionalRiftManager.loadRooms`: the `dimensional_rift` rows.
    DimensionalRiftLoaded {
        rooms: Vec<models::entity::dimensional_rift::Model>,
    },
    /// `AutoSpawnHandler.restoreSpawnData`: the `random_spawn` groups and
    /// their `random_spawn_loc` locations, loaded at boot.
    AutoSpawnsLoaded {
        groups: Vec<models::entity::random_spawn::Model>,
        locations: Vec<models::entity::random_spawn_loc::Model>,
    },
    /// Every `heroes` row, plus the diary entries (`heroes_diary`,
    /// `(charId, time, action, param)`) and `olympiad_fights` rows of the
    /// crowned ones (`played = 1`), loaded at boot.
    HeroesLoaded {
        heroes: Vec<HeroRow>,
        diary: Vec<(i32, i64, i8, i32)>,
        fights: Vec<models::entity::olympiad_fights::Model>,
    },
    /// Answer to `DbCommand::LoadHeroRecords`: one hero's diary and fights,
    /// as in `HeroesLoaded`.
    HeroRecordsLoaded {
        char_id: i32,
        diary: Vec<(i32, i64, i8, i32)>,
        fights: Vec<models::entity::olympiad_fights::Model>,
    },
    /// The `castle_siege_guards` table (the stationed garrison, `isHired=0`),
    /// pushed unprompted at boot. `(castle_id, spawn)`; grouped by castle on the
    /// game thread.
    SiegeGuardsLoaded {
        guards: Vec<(i32, crate::model::siege::SiegeSpawn)>,
    },
    /// The same table's `isHired = 1` rows — the mercenaries the owning clans
    /// posted between sieges. Pushed unprompted at boot beside the garrison.
    MercenariesLoaded {
        guards: Vec<(i32, crate::model::siege::SiegeSpawn)>,
    },
    /// The `buylists` table — the remaining stock of every limited-stock
    /// product that has been sold since its last restock. `BuyListData.load`
    /// reads it right after parsing the XML; pushed unprompted at boot here.
    /// `(list_id, item_id, count, next_restock_time)`.
    BuyListStockLoaded { rows: Vec<(i32, i32, i64, i64)> },
    /// The `castle_manor_production` + `castle_manor_procure` tables (Java
    /// `CastleManorManager.loadDb`), pushed unprompted at boot. Filtered to
    /// known seeds/crops and grouped by castle/period on the game thread.
    ManorLoaded {
        production: Vec<ManorProductionRow>,
        procure: Vec<ManorProcureRow>,
    },
}
