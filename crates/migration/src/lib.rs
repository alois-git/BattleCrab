//! Database migrations — the schema's only definition.
//!
//! Running them: `l2r-migrate up` (this crate's binary) — see docs/DATABASE.md.
//!
//! The baselines were transcribed from the Java installer's per-dialect `.sql`
//! trees (`dist/db_installer`, since removed); column types came across
//! verbatim on SQLite, so the schema matches the one the Java server used, and
//! are mapped per column on PostgreSQL (`dialect`).
//!
//! # A property worth keeping
//!
//! **Idempotent.** Every baseline statement is `IF NOT EXISTS` and the
//! later rebuilds check for their own result first, so `up` against the live
//! production database records the migrations as applied and changes nothing.
//! That is how an existing deployment adopted this; `tests/idempotent.rs`
//! keeps a second `up` a no-op.

pub use sea_orm_migration::prelude::*;

mod ct0_seed_data;
mod dialect;
mod m20260801_000001_baseline_login;
mod m20260801_000002_baseline_game;
mod m20260801_000003_master_accounts;
mod m20260908_000001_grandboss_real_hp;
mod m20261007_000001_ip_bans;
mod m20261218_000001_ct0_interlude_schema;
mod m20261218_000002_ct0_interlude_seed;
mod m20261219_000001_ct0_karma;
mod m20261219_000002_ct0_newbie;
mod m20261222_000001_ct0_seven_signs_dungeon;
mod m20261222_000002_ct0_clan_wars;
mod m20261222_000010_ct0_olympiad_nobles;
mod m20261222_000011_drop_item_variations;
mod m20261222_000012_ct0_recommendations;
mod m20261223_000001_pg_serial_sequences;
mod m20261228_000001_subclass_progress;
mod m20261228_000002_drop_fame;
mod m20261228_000010_unnamed_pets;
mod m20261228_000020_festival_records;
mod m20261228_000040_running_castle_sieges;
mod m20261229_000010_garrison_in_datapack;
mod m20261229_000020_clan_hall_auctions;
mod m20261229_000021_clan_hall_sieges;
mod m20261229_000030_necropolis_bosses;
mod m20261229_000031_grand_boss_health;
mod m20261229_000040_olympiad_calendar_seasons;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260801_000001_baseline_login::Migration),
            Box::new(m20260801_000002_baseline_game::Migration),
            Box::new(m20260801_000003_master_accounts::Migration),
            Box::new(m20260908_000001_grandboss_real_hp::Migration),
            Box::new(m20261007_000001_ip_bans::Migration),
            Box::new(m20261218_000001_ct0_interlude_schema::Migration),
            Box::new(m20261218_000002_ct0_interlude_seed::Migration),
            Box::new(m20261219_000001_ct0_karma::Migration),
            Box::new(m20261219_000002_ct0_newbie::Migration),
            Box::new(m20261222_000001_ct0_seven_signs_dungeon::Migration),
            Box::new(m20261222_000002_ct0_clan_wars::Migration),
            Box::new(m20261222_000010_ct0_olympiad_nobles::Migration),
            Box::new(m20261222_000011_drop_item_variations::Migration),
            Box::new(m20261222_000012_ct0_recommendations::Migration),
            Box::new(m20261223_000001_pg_serial_sequences::Migration),
            Box::new(m20261228_000001_subclass_progress::Migration),
            Box::new(m20261228_000002_drop_fame::Migration),
            Box::new(m20261228_000010_unnamed_pets::Migration),
            Box::new(m20261228_000020_festival_records::Migration),
            Box::new(m20261228_000040_running_castle_sieges::Migration),
            Box::new(m20261229_000010_garrison_in_datapack::Migration),
            Box::new(m20261229_000020_clan_hall_auctions::Migration),
            Box::new(m20261229_000021_clan_hall_sieges::Migration),
            Box::new(m20261229_000030_necropolis_bosses::Migration),
            Box::new(m20261229_000031_grand_boss_health::Migration),
            Box::new(m20261229_000040_olympiad_calendar_seasons::Migration),
        ]
    }
}
