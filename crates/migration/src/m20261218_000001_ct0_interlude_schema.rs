//! Pure Interlude: the tables and columns L2J Mobius **CT_0 Interlude**'s
//! installer (`dist/db_installer/sql/game/*.sql`) declares and the Classic
//! baseline does not.
//!
//! * New tables for the Interlude systems later work will port — Seven Signs
//!   (`seven_signs`, `seven_signs_status`, `seven_signs_festival`), the
//!   Dimensional Rift (`dimensional_rift`), contestable clan halls
//!   (`siegable_clanhall`, `clanhall_siege_guards`, `clanhall_siege_attackers`,
//!   `siegable_hall_flagwar_attackers[_members]`,
//!   `rainbowsprings_attacker_list`), the clan-hall auction and functions
//!   (`auction`, `clanhall_functions`), `AutoSpawnHandler`'s `random_spawn` /
//!   `random_spawn_loc`, `herb_droplist_groups`, raid points, recommendations,
//!   the fishing championship, Interlude augmentations, grand-boss zone lists
//!   and the community-board mail (`bbs_mail`). Their static rows are seeded by
//!   [`super::m20261218_000002_ct0_interlude_seed`].
//! * Columns CT_0 reads off tables the baseline already has:
//!   `castle.taxPercent` (`Castle.load`) and `clanhall`'s
//!   `name`/`lease`/`desc`/`location`/`Grade`/`paid` (`ClanHallTable`).
//!
//! CT_0's MySQL types are spelled the way the baselines spell them (`INT`,
//! `tinyint`, `mediumint`, `bigint`, `decimal(p,0)`; `enum('true','false')` as
//! `varchar(10)`, the baseline's precedent) and go through [`crate::dialect`].
//! Two deliberate departures: index names are prefixed with their table
//! (SQLite index names are global — a second `ownerId` index would silently
//! not be created), and an added `NOT NULL` column carries a default even where
//! CT_0 declares none (`clanhall.desc`), which `ALTER TABLE ADD COLUMN`
//! requires.
//!
//! Idempotent like the baselines: tables are `IF NOT EXISTS`, and each column
//! is added only when `has_column` says it is missing.

use sea_orm_migration::prelude::*;

use crate::dialect::{dflt, ty};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// One column: name, declared type, `NOT NULL`, default.
struct Col(&'static str, &'static str, bool, Option<&'static str>);

/// One table: columns, primary key (empty = none, as CT_0 declares), and the
/// secondary indexes as (name, columns).
struct Spec {
    table: &'static str,
    cols: &'static [Col],
    pk: &'static [&'static str],
    indexes: &'static [(&'static str, &'static [&'static str])],
}

const NN: bool = true;
const NULL: bool = false;

/// Created by `up`, dropped in reverse by `down`.
const TABLES: &[Spec] = &[
    Spec {
        table: "seven_signs",
        cols: &[
            Col("charId", "INT", NN, Some("0")),
            Col("cabal", "varchar(4)", NN, Some("''")),
            Col("seal", "INT", NN, Some("0")),
            Col("red_stones", "INT", NN, Some("0")),
            Col("green_stones", "INT", NN, Some("0")),
            Col("blue_stones", "INT", NN, Some("0")),
            Col("ancient_adena_amount", "decimal(20,0)", NN, Some("0")),
            Col("contribution_score", "decimal(20,0)", NN, Some("0")),
        ],
        pk: &["charId"],
        indexes: &[],
    },
    Spec {
        table: "seven_signs_status",
        cols: &[
            Col("id", "INT", NN, Some("0")),
            Col("current_cycle", "INT", NN, Some("1")),
            Col("festival_cycle", "INT", NN, Some("1")),
            Col("active_period", "INT", NN, Some("1")),
            Col("date", "bigint", NN, Some("0")),
            Col("previous_winner", "INT", NN, Some("0")),
            Col("dawn_stone_score", "decimal(20,0)", NN, Some("0")),
            Col("dawn_festival_score", "INT", NN, Some("0")),
            Col("dusk_stone_score", "decimal(20,0)", NN, Some("0")),
            Col("dusk_festival_score", "INT", NN, Some("0")),
            Col("avarice_owner", "INT", NN, Some("0")),
            Col("gnosis_owner", "INT", NN, Some("0")),
            Col("strife_owner", "INT", NN, Some("0")),
            Col("avarice_dawn_score", "INT", NN, Some("0")),
            Col("gnosis_dawn_score", "INT", NN, Some("0")),
            Col("strife_dawn_score", "INT", NN, Some("0")),
            Col("avarice_dusk_score", "INT", NN, Some("0")),
            Col("gnosis_dusk_score", "INT", NN, Some("0")),
            Col("strife_dusk_score", "INT", NN, Some("0")),
            Col("accumulated_bonus0", "INT", NN, Some("0")),
            Col("accumulated_bonus1", "INT", NN, Some("0")),
            Col("accumulated_bonus2", "INT", NN, Some("0")),
            Col("accumulated_bonus3", "INT", NN, Some("0")),
            Col("accumulated_bonus4", "INT", NN, Some("0")),
        ],
        pk: &["id"],
        indexes: &[],
    },
    Spec {
        table: "seven_signs_festival",
        cols: &[
            Col("festivalId", "INT", NN, Some("0")),
            Col("cabal", "varchar(4)", NN, Some("''")),
            Col("cycle", "INT", NN, Some("0")),
            Col("date", "bigint", NN, Some("0")),
            Col("score", "INT", NN, Some("0")),
            Col("members", "varchar(255)", NN, Some("''")),
        ],
        pk: &["festivalId", "cabal", "cycle"],
        indexes: &[],
    },
    Spec {
        table: "dimensional_rift",
        cols: &[
            Col("type", "tinyint", NN, None),
            Col("room_id", "tinyint", NN, None),
            Col("xMin", "mediumint", NN, None),
            Col("xMax", "mediumint", NN, None),
            Col("yMin", "mediumint", NN, None),
            Col("yMax", "mediumint", NN, None),
            Col("zMin", "mediumint", NN, None),
            Col("zMax", "mediumint", NN, None),
            Col("xT", "mediumint", NN, None),
            Col("yT", "mediumint", NN, None),
            Col("zT", "mediumint", NN, None),
            Col("boss", "tinyint", NN, Some("0")),
        ],
        pk: &["type", "room_id"],
        indexes: &[],
    },
    Spec {
        table: "siegable_clanhall",
        cols: &[
            Col("clanHallId", "INT", NN, Some("0")),
            Col("name", "varchar(45)", NULL, None),
            Col("ownerId", "INT", NULL, None),
            Col("desc", "varchar(100)", NULL, None),
            Col("location", "varchar(100)", NULL, None),
            Col("nextSiege", "bigint", NULL, None),
            Col("siegeLength", "INT", NULL, None),
            Col("schedule_config", "varchar(20)", NULL, None),
        ],
        pk: &["clanHallId"],
        indexes: &[("idx_siegable_clanhall_ownerId", &["ownerId"])],
    },
    Spec {
        table: "clanhall_siege_guards",
        cols: &[
            Col("clanHallId", "tinyint", NN, Some("0")),
            Col("npcId", "smallint", NN, Some("0")),
            Col("x", "mediumint", NN, Some("0")),
            Col("y", "mediumint", NN, Some("0")),
            Col("z", "mediumint", NN, Some("0")),
            Col("heading", "mediumint", NN, Some("0")),
            Col("respawnDelay", "mediumint", NN, Some("0")),
            Col("isSiegeBoss", "varchar(10)", NN, Some("'false'")),
        ],
        pk: &[],
        indexes: &[("idx_clanhall_siege_guards_clanHallId", &["clanHallId"])],
    },
    Spec {
        table: "clanhall_siege_attackers",
        cols: &[
            Col("clanhall_id", "INT", NN, Some("0")),
            Col("attacker_id", "INT", NN, Some("0")),
        ],
        pk: &[],
        indexes: &[],
    },
    Spec {
        table: "siegable_hall_flagwar_attackers",
        cols: &[
            Col("hall_id", "tinyint", NN, Some("0")),
            Col("flag", "INT", NN, Some("0")),
            Col("npc", "INT", NN, Some("0")),
            Col("clan_id", "INT", NN, Some("0")),
        ],
        pk: &["flag"],
        indexes: &[
            ("idx_siegable_hall_flagwar_attackers_hall_id", &["hall_id"]),
            ("idx_siegable_hall_flagwar_attackers_clan_id", &["clan_id"]),
        ],
    },
    Spec {
        table: "siegable_hall_flagwar_attackers_members",
        cols: &[
            Col("hall_id", "tinyint", NN, Some("0")),
            Col("clan_id", "INT", NN, Some("0")),
            Col("object_id", "INT", NN, Some("0")),
        ],
        pk: &[],
        indexes: &[
            (
                "idx_siegable_hall_flagwar_attackers_members_hall_id",
                &["hall_id"],
            ),
            (
                "idx_siegable_hall_flagwar_attackers_members_clan_id",
                &["clan_id"],
            ),
            (
                "idx_siegable_hall_flagwar_attackers_members_object_id",
                &["object_id"],
            ),
        ],
    },
    Spec {
        table: "rainbowsprings_attacker_list",
        cols: &[
            Col("clanId", "INT", NULL, None),
            Col("war_decrees_count", "double", NULL, None),
        ],
        pk: &[],
        indexes: &[("idx_rainbowsprings_attacker_list_clanId", &["clanId"])],
    },
    Spec {
        table: "auction",
        cols: &[
            Col("id", "INT", NN, Some("0")),
            Col("sellerId", "INT", NN, Some("0")),
            Col("sellerName", "varchar(50)", NN, Some("'NPC'")),
            Col("sellerClanName", "varchar(50)", NN, Some("''")),
            Col("itemType", "varchar(25)", NN, Some("''")),
            Col("itemId", "INT", NN, Some("0")),
            Col("itemObjectId", "INT", NN, Some("0")),
            Col("itemName", "varchar(40)", NN, Some("''")),
            Col("itemQuantity", "bigint", NN, Some("0")),
            Col("startingBid", "bigint", NN, Some("0")),
            Col("currentBid", "bigint", NN, Some("0")),
            Col("endDate", "bigint", NN, Some("0")),
            Col("description", "varchar(255)", NN, Some("''")),
        ],
        pk: &["itemType", "itemId", "itemObjectId"],
        indexes: &[("idx_auction_id", &["id"])],
    },
    Spec {
        table: "clanhall_functions",
        cols: &[
            Col("hall_id", "INT", NN, Some("0")),
            Col("type", "INT", NN, Some("0")),
            Col("lvl", "INT", NN, Some("0")),
            Col("lease", "INT", NN, Some("0")),
            Col("rate", "decimal(20,0)", NN, Some("0")),
            Col("endTime", "bigint", NN, Some("0")),
        ],
        pk: &["hall_id", "type"],
        indexes: &[],
    },
    Spec {
        table: "random_spawn",
        cols: &[
            Col("groupId", "tinyint", NN, None),
            Col("npcId", "smallint", NN, None),
            Col("count", "tinyint", NN, Some("1")),
            Col("initialDelay", "INT", NN, Some("-1")),
            Col("respawnDelay", "INT", NN, Some("-1")),
            Col("despawnDelay", "INT", NN, Some("-1")),
            Col("broadcastSpawn", "varchar(10)", NN, Some("'false'")),
            Col("randomSpawn", "varchar(10)", NN, Some("'true'")),
        ],
        pk: &["groupId"],
        indexes: &[],
    },
    Spec {
        table: "random_spawn_loc",
        cols: &[
            Col("groupId", "tinyint", NN, None),
            Col("x", "mediumint", NN, None),
            Col("y", "mediumint", NN, None),
            Col("z", "mediumint", NN, None),
            Col("heading", "mediumint", NN, Some("0")),
        ],
        pk: &["groupId", "x", "y", "z", "heading"],
        indexes: &[],
    },
    Spec {
        table: "herb_droplist_groups",
        cols: &[
            Col("groupId", "tinyint", NN, Some("0")),
            Col("itemId", "smallint", NN, Some("0")),
            Col("min", "smallint", NN, Some("0")),
            Col("max", "smallint", NN, Some("0")),
            Col("category", "smallint", NN, Some("0")),
            Col("chance", "mediumint", NN, Some("0")),
        ],
        pk: &["groupId", "itemId", "category"],
        indexes: &[],
    },
    Spec {
        table: "grandboss_list",
        cols: &[
            Col("player_id", "decimal(11,0)", NN, None),
            Col("zone", "decimal(11,0)", NN, None),
        ],
        pk: &["player_id", "zone"],
        indexes: &[],
    },
    Spec {
        table: "character_raid_points",
        cols: &[
            Col("charId", "INT", NN, Some("0")),
            Col("boss_id", "INT", NN, Some("0")),
            Col("points", "INT", NN, Some("0")),
        ],
        pk: &["charId", "boss_id"],
        indexes: &[],
    },
    Spec {
        table: "character_recommends",
        cols: &[
            Col("charId", "INT", NN, Some("0")),
            Col("target_id", "INT", NN, Some("0")),
        ],
        pk: &["charId", "target_id"],
        indexes: &[],
    },
    Spec {
        table: "fishing_championship",
        cols: &[
            Col("player_name", "VARCHAR(35)", NN, None),
            Col("fish_length", "double", NN, None),
            Col("rewarded", "INT", NN, None),
        ],
        pk: &[],
        indexes: &[],
    },
    Spec {
        table: "item_augmentations",
        cols: &[
            Col("itemId", "INT", NN, Some("0")),
            Col("augAttributes", "INT", NN, Some("-1")),
        ],
        pk: &["itemId"],
        indexes: &[],
    },
    Spec {
        table: "bbs_mail",
        cols: &[
            Col("id", "INT", NN, Some("0")),
            Col("receiver_id", "INT", NN, Some("0")),
            Col("sender_id", "INT", NN, Some("0")),
            Col("location", "VARCHAR(15)", NN, None),
            Col("recipients", "VARCHAR(200)", NULL, None),
            Col("subject", "VARCHAR(128)", NULL, None),
            Col("message", "VARCHAR(3000)", NULL, None),
            Col("sent_date", "timestamp", NULL, None),
            Col("is_unread", "SMALLINT", NULL, Some("1")),
        ],
        pk: &["id"],
        indexes: &[],
    },
];

/// Columns CT_0 adds to tables the baseline already creates.
const ADDED_COLUMNS: &[(&str, Col)] = &[
    ("castle", Col("taxPercent", "INT", NN, Some("15"))),
    ("clanhall", Col("name", "varchar(40)", NN, Some("''"))),
    ("clanhall", Col("lease", "INT", NN, Some("0"))),
    ("clanhall", Col("desc", "text", NN, Some("''"))),
    ("clanhall", Col("location", "varchar(15)", NN, Some("''"))),
    ("clanhall", Col("Grade", "decimal(1,0)", NN, Some("0"))),
    ("clanhall", Col("paid", "INT", NN, Some("0"))),
];

fn column(manager: &SchemaManager<'_>, col: &Col) -> ColumnDef {
    let Col(name, declared, not_null, default) = *col;
    let mut def = ColumnDef::new(Alias::new(name));
    def.custom(ty(manager, declared));
    if not_null {
        def.not_null();
    } else {
        def.null();
    }
    if let Some(raw) = default {
        def.default(dflt(manager, raw));
    }
    def
}

async fn create(manager: &SchemaManager<'_>, spec: &Spec) -> Result<(), DbErr> {
    let mut table = Table::create();
    table.table(Alias::new(spec.table)).if_not_exists();
    for col in spec.cols {
        table.col(column(manager, col));
    }
    if !spec.pk.is_empty() {
        let mut pk = Index::create();
        for c in spec.pk {
            pk.col(Alias::new(*c));
        }
        table.primary_key(&mut pk);
    }
    manager.create_table(table.to_owned()).await?;
    for (name, cols) in spec.indexes {
        let mut index = Index::create();
        index
            .if_not_exists()
            .name(*name)
            .table(Alias::new(spec.table));
        for c in *cols {
            index.col(Alias::new(*c));
        }
        manager.create_index(index.to_owned()).await?;
    }
    Ok(())
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for spec in TABLES {
            create(manager, spec).await?;
        }
        for (table, col) in ADDED_COLUMNS {
            if manager.has_column(*table, col.0).await? {
                continue;
            }
            manager
                .alter_table(
                    Table::alter()
                        .table(Alias::new(*table))
                        .add_column(column(manager, col))
                        .to_owned(),
                )
                .await?;
            // CT_0 declares `taxPercent` DEFAULT 15 but seeds every castle at
            // 0 (`castle.sql`), and `Castle` starts from 0: a castle that
            // existed before the column did takes the seeded value, so an
            // adopted database and a fresh one agree.
            if col.0 == "taxPercent" {
                manager
                    .get_connection()
                    .execute_unprepared("UPDATE castle SET \"taxPercent\" = 0")
                    .await?;
            }
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for (table, col) in ADDED_COLUMNS.iter().rev() {
            if manager.has_column(*table, col.0).await? {
                manager
                    .alter_table(
                        Table::alter()
                            .table(Alias::new(*table))
                            .drop_column(Alias::new(col.0))
                            .to_owned(),
                    )
                    .await?;
            }
        }
        for spec in TABLES.iter().rev() {
            manager
                .drop_table(
                    Table::drop()
                        .table(Alias::new(spec.table))
                        .if_exists()
                        .to_owned(),
                )
                .await?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `dialect::postgres_type` panics on a type it has no mapping for; this
    /// migration must not be the first PostgreSQL run to find one.
    #[test]
    fn every_declared_type_has_a_postgres_spelling() {
        let added = ADDED_COLUMNS.iter().map(|(_, c)| c);
        for col in TABLES.iter().flat_map(|t| t.cols.iter()).chain(added) {
            assert!(
                !crate::dialect::postgres_type(col.1).is_empty(),
                "{}",
                col.0
            );
        }
    }
}
