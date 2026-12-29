//! What the database thread sends to the game thread. The game loop reads it at every tick.

use super::super::CharData;
use super::super::NpcRespawnRow;
use super::super::OfflineTraderRow;
use super::CreateResult;
use super::rows::{
    ClanHallBidRow, ClanHallRow, CursedWeaponRow, CustomMailRow, GroundItemRow, HeroRow,
    ManorProcureRow, ManorProductionRow, OlympiadEomRow, OlympiadNobleRow, ResidenceFunctionRow,
    SavedOlympiadSeason, SiegeClanRow,
};

/// DB thread → game thread (drained in tick step 2).
pub enum DbEvent {
    /// All global variables, sent when the server starts.
    GlobalVariablesLoaded {
        entries: Vec<(String, String)>,
    },
    /// The items on the ground. Only sent if `SaveDroppedItem` is on.
    GroundItemsLoaded {
        items: Vec<GroundItemRow>,
    },
    /// With `send_list`, the client gets the new character list.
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
    IdBlock {
        start: i64,
        end: i64,
    },
    /// The full clan table (`ClanTable` boot load), pushed unprompted at
    /// boot like the first `IdBlock`.
    ClansLoaded {
        clans: Vec<crate::model::clan::Clan>,
        wars: Vec<crate::model::clan::ClanWarDeclaration>,
        crests: Vec<crate::model::clan::Crest>,
        /// `clan_notices` rows as `clan_id → (enabled, notice)`.
        notices: Vec<(i32, bool, String)>,
    },
    NpcRespawnsLoaded {
        rows: Vec<NpcRespawnRow>,
    },
    /// The stored shops of offline traders with their characters and items. The game thread
    /// checks the settings, such as `OfflineMaxDays`.
    OfflineTradersLoaded {
        traders: Vec<OfflineTraderRow>,
    },
    /// All premium accounts as `(account name in lower case, end date in milliseconds)`.
    PremiumLoaded {
        entries: Vec<(String, i64)>,
    },
    /// The latest lottery round and the results of all finished ones. `row` is `None` if
    /// there has never been a round.
    LotteryLoaded {
        row: Option<crate::model::lottery::LotteryRow>,
        draws: Vec<(i32, crate::model::lottery::DrawnRound)>,
    },
    /// Every `fishing_championship` row, `(player_name, fish_length,
    /// rewarded)`. Pushed unprompted at boot.
    FishingChampionshipLoaded {
        rows: Vec<(String, f64, i32)>,
    },
    /// Every `character_raid_points` row, `(char_id, boss_id, points)`.
    /// Pushed unprompted at boot.
    RaidPointsLoaded {
        rows: Vec<(i32, i32, i32)>,
    },
    /// The waiting custom mails, in the order of the table.
    CustomMailLoaded {
        rows: Vec<CustomMailRow>,
    },
    /// [`super::command::DbCommand::LoadLotteryTickets`]. `(object_id, enchant, custom_type2)`
    /// per ticket item 4442; the draw dedupes these against online inventories.
    LotteryTicketsLoaded {
        round: i32,
        rows: Vec<(i32, i32, i32)>,
    },
    MdtLoaded {
        history: Vec<crate::model::monster_race::HistoryInfo>,
        bets: Vec<(i32, i64)>,
    },
    /// All character names with their ids.
    CharNamesLoaded {
        char_ids_by_name: Vec<(String, i32)>,
        /// The block lists of all characters.
        block_lists: Vec<(i32, std::collections::HashSet<i32>)>,
    },
    /// The punishments that are still active. `next_id` is free even if expired rows are
    /// still in the table.
    PunishmentsLoaded {
        next_id: i32,
        punishments: Vec<crate::model::punishment::Punishment>,
    },
    /// All favorites of the community board as `(player_id, fav_id, title, bypass,
    /// add_date)`, newest first.
    FavoritesLoaded {
        entries: Vec<(i32, i32, String, String, String)>,
    },
    GrandBossesLoaded {
        bosses: Vec<crate::model::grand_boss::GrandBoss>,
    },
    /// The state of the cursed weapons. Their settings come from the XML files.
    CursedWeaponsLoaded {
        rows: Vec<CursedWeaponRow>,
    },
    CastlesLoaded {
        castles: Vec<crate::model::castle::Castle>,
    },
    /// The rented castle functions as `(castle id, function type, function)`.
    CastleFunctionsLoaded {
        functions: Vec<(i32, i32, crate::model::castle::CastleFunc)>,
    },
    /// The clans registered for sieges. `interrupted` holds the sieges that were running
    /// when the server stopped.
    SiegesLoaded {
        rows: Vec<SiegeClanRow>,
        interrupted: Vec<models::entity::running_castle_sieges::Model>,
    },
    /// The owners of the clan halls and until when they have paid.
    ClanHallsLoaded {
        rows: Vec<ClanHallRow>,
    },
    /// The running clan hall auctions and the bids on them.
    ClanHallAuctionsLoaded {
        auctions: Vec<models::entity::clanhall_auctions::Model>,
        bids: Vec<ClanHallBidRow>,
    },
    /// The functions that clan halls have rented.
    ResidenceFunctionsLoaded {
        rows: Vec<ResidenceFunctionRow>,
    },
    OlympiadLoaded {
        season: SavedOlympiadSeason,
        nobles: Vec<OlympiadNobleRow>,
        /// The results of the last finished season, which the Olympiad Manager shows.
        eom: Vec<OlympiadEomRow>,
    },
    /// The state of the Seven Signs, if there is one yet, and the row of every player.
    SevenSignsLoaded {
        status: Option<models::entity::seven_signs_status::Model>,
        players: Vec<models::entity::seven_signs::Model>,
        /// The records of the festival.
        festival: Vec<models::entity::seven_signs_festival::Model>,
    },
    /// The clan halls that are won in a siege, with their attackers and guards.
    HallSiegesLoaded {
        halls: Vec<models::entity::siegable_clanhall::Model>,
        attackers: Vec<models::entity::clanhall_siege_attackers::Model>,
        guards: Vec<models::entity::clanhall_siege_guards::Model>,
        flag_war_clans: Vec<models::entity::siegable_hall_flagwar_attackers::Model>,
        flag_war_members: Vec<models::entity::siegable_hall_flagwar_attackers_members::Model>,
        rainbow_attackers: Vec<models::entity::rainbowsprings_attacker_list::Model>,
    },
    /// The rooms of the Dimensional Rift.
    DimensionalRiftLoaded {
        rooms: Vec<models::entity::dimensional_rift::Model>,
    },
    /// The spawns that the Seven Signs switch on and off, with their places.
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
    /// The mercenaries that castle owners have posted, by castle id.
    MercenariesLoaded {
        guards: Vec<(i32, crate::model::siege::SiegeSpawn)>,
    },
    /// The remaining stock of limited products as `(list_id, item_id, count,
    /// next_restock_time)`.
    BuyListStockLoaded {
        rows: Vec<(i32, i32, i64, i64)>,
    },
    /// The manor rows of all castles. The game thread groups them and drops unknown seeds
    /// and crops.
    ManorLoaded {
        production: Vec<ManorProductionRow>,
        procure: Vec<ManorProcureRow>,
    },
}
