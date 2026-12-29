//! The database thread. The game thread never waits for the database: it sends
//! [`DbCommand`]s and reads the [`DbEvent`]s that come back. The thread also hands out
//! object ids.
//!
//! - `types`: the commands, the events and the rows they carry.
//! - `character`: everything that is loaded for one character.
//! - `boot`: the schema check and the tables loaded at boot.
//! - `commands`: the main loop, which runs each [`DbCommand`].
//! - `queries`: the functions that read from the database.

use std::thread::JoinHandle;

mod boot;
mod character;
mod commands;
mod queries;
mod types;

pub use boot::GroundItemBootConfig;
pub(crate) use boot::{clean_up_database, send_boot_events, verify_schema};
pub use character::{CharData, FriendInfo, ItemRow};
pub(crate) use commands::run;
#[cfg(test)]
pub(crate) use commands::{save_festival, store_players_with_festival};
pub(crate) use queries::account::{load_favorites, load_premium};
pub(crate) use queries::character_load::{load_char_ids_by_name, reload};
pub(crate) use queries::character_store::{
    count_characters, create_character, delete_char, store_player, write_player,
};
pub(crate) use queries::clans::{load_clan_notices, load_clan_wars, load_clans, load_crests};
pub use queries::commerce::OfflineTraderRow;
pub(crate) use queries::commerce::{load_buy_list_stock, load_offline_traders};
pub(crate) use queries::minigames::{
    load_fishing_championship, load_lottery, load_lottery_draws, load_mdt_bets, load_mdt_history,
    load_raid_points,
};
pub(crate) use queries::olympiad::{load_hero_records, load_heroes, load_olympiad};
pub(crate) use queries::residences::{
    load_castle_functions, load_castles, load_clan_hall_auctions, load_clan_hall_bidders,
    load_clan_hall_owners, load_cursed_weapons, load_hall_sieges, load_manor_procure,
    load_manor_production, load_posted_mercenaries, load_residence_functions,
    load_running_castle_sieges, load_siege_clans,
};
pub(crate) use queries::seven_signs::{load_auto_spawns, load_dimensional_rift, load_seven_signs};
pub(crate) use queries::social::{BLOCK_RELATION, load_all_block_lists, load_punishments};
pub use queries::world::NpcRespawnRow;
pub(crate) use queries::world::{
    clear_ground_items, load_global_variables, load_grandboss_data, load_ground_items,
    load_next_id, load_npc_respawns, store_ground_items,
};
pub(crate) use queries::{item_row_model, warn_err};
pub use types::command::DbCommand;
pub use types::event::DbEvent;
pub use types::rows::{
    ClanHallBidRow, ClanHallRow, CursedWeaponRow, CustomMailRow, FreightItemRow, GroundItemRow,
    HeroRow, ManorProcureRow, ManorProductionRow, OlympiadEomRow, OlympiadNobleRow, PetRow,
    ResidenceFunctionRow, SavedOlympiadSeason, SiegeClanRow, SkillBuffRow, SkillReuseRow,
    SummonRow,
};
pub use types::save::{NewCharacter, NewItem, NewShortcut, PlayerSaveData, PlayerSnapshot};
pub use types::{CmdTx, CreateResult};

/// The first object id. Characters, items and all other objects take their ids from the
/// same range.
pub(crate) const FIRST_OID: i64 = 0x10000000;

/// How many object ids each `IdBlock` reservation hands the game thread.
pub const ID_BLOCK_SIZE: i64 = 5000;

pub type CmdRx = tokio::sync::mpsc::UnboundedReceiver<DbCommand>;

/// Sends the events of the DB thread to the game thread. Sending wakes the game loop, so it
/// does not wait for the next tick.
#[derive(Clone)]
pub struct EventTx(pub crate::events::GameEventTx);

impl EventTx {
    /// An error means that the game thread has ended, so the server is shutting down.
    pub fn send(&self, event: DbEvent) -> Result<(), std::sync::mpsc::SendError<()>> {
        self.0
            .send(crate::events::GameEvent::Db(event))
            .map_err(|_| std::sync::mpsc::SendError(()))
    }
}

/// Spawn the DB thread. It creates and owns the pool on its own runtime.
pub fn spawn(
    url: String,
    max_connections: u32,
    max_characters: i32,
    clean_up: bool,
    ground_items: GroundItemBootConfig,
    cmd_rx: CmdRx,
    event_tx: EventTx,
) -> JoinHandle<()> {
    std::thread::Builder::new()
        .name("db-thread".to_string())
        .spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("db thread runtime");
            rt.block_on(run(
                url,
                max_connections,
                max_characters,
                clean_up,
                ground_items,
                cmd_rx,
                event_tx,
            ));
        })
        .expect("failed to spawn db thread")
}
