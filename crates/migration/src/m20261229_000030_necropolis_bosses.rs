//! Lilith and Anakim are raid bosses of `RaidbossSpawns.xml` now, with a stored
//! respawn time. Their old rows in the timed spawns go, or there would be two of each.

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const GROUP_TABLE: &str = "random_spawn";
const LOCATION_TABLE: &str = "random_spawn_loc";
const LILITH: i32 = 25283;
const ANAKIM: i32 = 25286;
/// Group id, boss, place.
const OLD_GROUPS: [(i32, i32, (i32, i32, i32)); 2] = [
    (110, LILITH, (184_410, -10_111, -5_488)),
    (111, ANAKIM, (185_000, -13_000, -5_488)),
];

fn name(text: &str) -> Alias {
    Alias::new(text)
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for (group_id, _, _) in OLD_GROUPS {
            for table in [GROUP_TABLE, LOCATION_TABLE] {
                manager
                    .exec_stmt(
                        Query::delete()
                            .from_table(name(table))
                            .and_where(Expr::col(name("groupId")).eq(group_id))
                            .to_owned(),
                    )
                    .await?;
            }
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        self.up(manager).await?;
        for (group_id, boss, (x, y, z)) in OLD_GROUPS {
            manager
                .exec_stmt(
                    Query::insert()
                        .into_table(name(GROUP_TABLE))
                        .columns(
                            [
                                "groupId",
                                "npcId",
                                "count",
                                "initialDelay",
                                "respawnDelay",
                                "despawnDelay",
                                "broadcastSpawn",
                                "randomSpawn",
                            ]
                            .map(name),
                        )
                        .values_panic([
                            group_id.into(),
                            boss.into(),
                            1.into(),
                            (-1).into(),
                            86_400.into(),
                            0.into(),
                            "false".into(),
                            "false".into(),
                        ])
                        .to_owned(),
                )
                .await?;
            manager
                .exec_stmt(
                    Query::insert()
                        .into_table(name(LOCATION_TABLE))
                        .columns(["groupId", "x", "y", "z", "heading"].map(name))
                        .values_panic([group_id, x, y, z, -1].map(Into::into))
                        .to_owned(),
                )
                .await?;
        }
        Ok(())
    }
}
