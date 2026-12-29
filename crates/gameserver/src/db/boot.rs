use super::DbEvent;
use super::EventTx;
use super::clear_ground_items;
use super::load_all_block_lists;
use super::load_buy_list_stock;
use super::load_castle_functions;
use super::load_castles;
use super::load_char_ids_by_name;
use super::load_clan_hall_auctions;
use super::load_clan_hall_bidders;
use super::load_clan_hall_owners;
use super::load_clan_notices;
use super::load_clan_wars;
use super::load_clans;
use super::load_crests;
use super::load_cursed_weapons;
use super::load_favorites;
use super::load_fishing_championship;
use super::load_global_variables;
use super::load_grandboss_data;
use super::load_ground_items;
use super::load_hero_records;
use super::load_heroes;
use super::load_lottery;
use super::load_lottery_draws;
use super::load_manor_procure;
use super::load_manor_production;
use super::load_mdt_bets;
use super::load_mdt_history;
use super::load_npc_respawns;
use super::load_offline_traders;
use super::load_olympiad;
use super::load_posted_mercenaries;
use super::load_premium;
use super::load_punishments;
use super::load_residence_functions;
use super::load_siege_clans;
use models::sea_orm::DatabaseConnection;
use tracing::info;
use tracing::warn;
/// Three keys of `General.ini` for items on the ground. The database thread has no config
/// of its own.
#[derive(Debug, Clone, Copy)]
pub struct GroundItemBootConfig {
    pub save_dropped_item: bool,
    pub clear_dropped_item_table: bool,
    pub empty_dropped_item_table_after_load: bool,
}

/// Checks that the pool is connected to a game database, by looking for the `characters`
/// and `accounts` tables.
pub(crate) async fn verify_schema(db: &DatabaseConnection) -> Result<(), String> {
    let missing = commons::db::missing_tables(db, &["characters", "accounts"])
        .await
        .map_err(|e| format!("cannot inspect database schema: {e}"))?;
    if missing.is_empty() {
        return Ok(());
    }
    Err(format!(
        "database is missing required table(s): {}",
        missing.join(", ")
    ))
}

/// Sends the tables that the world needs before it comes up to the game thread. The game
/// loop does not ask for them, because it cannot know when the DB thread is up.
///
/// `ClansLoaded` must be sent last: the game loop opens the server to the login server when
/// it arrives.
pub(crate) async fn send_boot_events(
    db: &DatabaseConnection,
    cfg: &GroundItemBootConfig,
    event_tx: &EventTx,
) {
    // The global variables come first, because other code reads them during the start.
    let _ = event_tx.send(DbEvent::GlobalVariablesLoaded {
        entries: load_global_variables(db).await,
    });

    if !cfg.save_dropped_item {
        // Only if `ClearDroppedItemTable` is on.
        if cfg.clear_dropped_item_table {
            clear_ground_items(db).await;
        }
    } else {
        let items = load_ground_items(db).await;
        info!("ItemsOnGroundManager: loaded {} items.", items.len());
        let _ = event_tx.send(DbEvent::GroundItemsLoaded { items });
        if cfg.empty_dropped_item_table_after_load {
            clear_ground_items(db).await;
        }
    }

    // Premium table cache, before clans so `ClansLoaded` stays the last boot
    // event (the game loop releases the login link on it).
    let _ = event_tx.send(DbEvent::PremiumLoaded {
        entries: load_premium(db).await,
    });

    // The current lottery round and the results of the earlier ones.
    let _ = event_tx.send(DbEvent::LotteryLoaded {
        row: load_lottery(db).await,
        draws: load_lottery_draws(db).await,
    });

    let _ = event_tx.send(DbEvent::RaidPointsLoaded {
        rows: super::load_raid_points(db).await,
    });

    let _ = event_tx.send(DbEvent::FishingChampionshipLoaded {
        rows: load_fishing_championship(db).await,
    });

    let _ = event_tx.send(DbEvent::MdtLoaded {
        history: load_mdt_history(db).await,
        bets: load_mdt_bets(db).await,
    });

    let _ = event_tx.send(DbEvent::CharNamesLoaded {
        char_ids_by_name: load_char_ids_by_name(db).await,
        block_lists: load_all_block_lists(db).await,
    });

    let (next_punishment_id, punishments) = load_punishments(db).await;
    let _ = event_tx.send(DbEvent::PunishmentsLoaded {
        next_id: next_punishment_id,
        punishments,
    });

    let _ = event_tx.send(DbEvent::FavoritesLoaded {
        entries: load_favorites(db).await,
    });

    let _ = event_tx.send(DbEvent::NpcRespawnsLoaded {
        rows: load_npc_respawns(db).await,
    });

    // The offline shops are always loaded, even if the feature is off. The game thread then
    // deletes them.
    let _ = event_tx.send(DbEvent::OfflineTradersLoaded {
        traders: load_offline_traders(db).await,
    });

    let _ = event_tx.send(DbEvent::GrandBossesLoaded {
        bosses: load_grandboss_data(db).await,
    });

    let _ = event_tx.send(DbEvent::CursedWeaponsLoaded {
        rows: load_cursed_weapons(db).await,
    });

    let _ = event_tx.send(DbEvent::CastlesLoaded {
        castles: load_castles(db).await,
    });
    let _ = event_tx.send(DbEvent::CastleFunctionsLoaded {
        functions: load_castle_functions(db).await,
    });

    // The Seven Signs come before the sieges, because the siege dates depend on them.
    let _ = event_tx.send(super::load_seven_signs(db).await);

    // The sieges come after the castles they belong to.
    let _ = event_tx.send(DbEvent::SiegesLoaded {
        rows: load_siege_clans(db).await,
        interrupted: super::load_running_castle_sieges(db).await,
    });

    let _ = event_tx.send(DbEvent::ManorLoaded {
        production: load_manor_production(db).await,
        procure: load_manor_procure(db).await,
    });

    // The owners of the clan halls.
    let _ = event_tx.send(DbEvent::ClanHallsLoaded {
        rows: load_clan_hall_owners(db).await,
    });

    // `CHSiegeManager`: the siegable halls' owners and siege state, after the
    // hall definitions they belong to.
    let _ = event_tx.send(super::load_hall_sieges(db).await);

    // The auctions with their end, and the bids whose adena they hold.
    let _ = event_tx.send(DbEvent::ClanHallAuctionsLoaded {
        auctions: load_clan_hall_auctions(db).await,
        bids: load_clan_hall_bidders(db).await,
    });

    // Active clan-hall function upgrades.
    let _ = event_tx.send(DbEvent::ResidenceFunctionsLoaded {
        rows: load_residence_functions(db).await,
    });

    let _ = event_tx.send(load_olympiad(db).await);

    let _ = event_tx.send(super::load_auto_spawns(db).await);
    let _ = event_tx.send(super::load_dimensional_rift(db).await);

    // Everyone who was ever a hero. The current heroes also get their diary and their
    // matches.
    let heroes = load_heroes(db).await;
    let crowned: Vec<i32> = heroes
        .iter()
        .filter(|h| h.played)
        .map(|h| h.char_id)
        .collect();
    let (diary, fights) = load_hero_records(db, &crowned).await;
    let _ = event_tx.send(DbEvent::HeroesLoaded {
        heroes,
        diary,
        fights,
    });

    // The remaining stock of the shops, and when it is filled up again.
    let _ = event_tx.send(DbEvent::BuyListStockLoaded {
        rows: load_buy_list_stock(db).await,
    });

    let _ = event_tx.send(DbEvent::MercenariesLoaded {
        guards: load_posted_mercenaries(db).await,
    });

    let _ = event_tx.send(DbEvent::ClansLoaded {
        clans: load_clans(db).await,
        wars: load_clan_wars(db).await,
        crests: load_crests(db).await,
        notices: load_clan_notices(db).await,
    });
}

/// Deletes rows whose owner no longer exists. Runs once at boot, before the used object
/// ids are read, because an orphaned item would still take up its id.
pub(crate) async fn clean_up_database(db: &DatabaseConnection) {
    use models::sea_orm::{ConnectionTrait, Statement};

    /// `(table, column, parent table, parent column)`.
    const ORPHANS: &[(&str, &str, &str, &str)] = &[
        (
            "account_gsdata",
            "account_name",
            "characters",
            "account_name",
        ),
        ("character_friends", "charId", "characters", "charId"),
        ("character_friends", "friendId", "characters", "charId"),
        ("character_hennas", "charId", "characters", "charId"),
        ("character_macroses", "charId", "characters", "charId"),
        ("character_quests", "charId", "characters", "charId"),
        ("character_recipebook", "charId", "characters", "charId"),
        ("character_shortcuts", "charId", "characters", "charId"),
        ("character_skills", "charId", "characters", "charId"),
        ("character_skills_save", "charId", "characters", "charId"),
        ("character_subclasses", "charId", "characters", "charId"),
        ("item_augmentations", "itemId", "items", "object_id"),
        ("cursed_weapons", "charId", "characters", "charId"),
        ("heroes", "charId", "characters", "charId"),
        ("olympiad_nobles", "charId", "characters", "charId"),
        ("olympiad_nobles_eom", "charId", "characters", "charId"),
        ("pets", "item_obj_id", "items", "object_id"),
        ("character_recommends", "charId", "characters", "charId"),
        ("clan_data", "leader_id", "characters", "charId"),
        ("clan_data", "clan_id", "characters", "clanid"),
        ("olympiad_fights", "charOneId", "characters", "charId"),
        ("olympiad_fights", "charTwoId", "characters", "charId"),
        ("heroes_diary", "charId", "characters", "charId"),
        ("character_offline_trade", "charId", "characters", "charId"),
        (
            "character_offline_trade_items",
            "charId",
            "characters",
            "charId",
        ),
        ("character_variables", "charId", "characters", "charId"),
        ("clan_privs", "clan_id", "clan_data", "clan_id"),
        ("clan_skills", "clan_id", "clan_data", "clan_id"),
        ("clan_subpledges", "clan_id", "clan_data", "clan_id"),
        ("clan_wars", "clan1", "clan_data", "clan_id"),
        ("clan_wars", "clan2", "clan_data", "clan_id"),
        ("siege_clans", "clan_id", "clan_data", "clan_id"),
        ("clan_notices", "clan_id", "clan_data", "clan_id"),
    ];

    /// An item belongs to a character or to a clan warehouse.
    const ITEMS_WITHOUT_OWNER: &str = "DELETE FROM items \
        WHERE owner_id NOT IN (SELECT \"charId\" FROM characters) \
        AND owner_id NOT IN (SELECT clan_id FROM clan_data)";

    let started = std::time::Instant::now();
    let mut cleaned = 0u64;
    let exec = async |sql: String| -> u64 {
        match db
            .execute_raw(Statement::from_string(
                db.get_database_backend(),
                sql.clone(),
            ))
            .await
        {
            Ok(r) => r.rows_affected(),
            Err(e) => {
                warn!("DB cleanup: {sql} failed: {e}");
                0
            }
        }
    };
    for (table, column, parent, parent_column) in ORPHANS {
        // Quoted: the columns are mixed-case (`charId`), which PostgreSQL
        // folds to lowercase unless quoted. SQLite reads the quotes alike.
        cleaned += exec(format!(
            "DELETE FROM \"{table}\" WHERE \"{table}\".\"{column}\" NOT IN \
             (SELECT \"{parent_column}\" FROM \"{parent}\")"
        ))
        .await;
    }
    cleaned += exec(ITEMS_WITHOUT_OWNER.to_string()).await;
    info!(
        "DB cleanup: removed {cleaned} orphaned row(s) in {} ms.",
        started.elapsed().as_millis()
    );
}
