//! CT_0 `RaidBossPointsManager`: the raid points each character earned per
//! boss (`character_raid_points`), the ranking `RequestGetBossRecord` shows,
//! and the monthly reset that pays clan reputation to the top 100.
//!
//! Points are earned in `RaidBoss.doDie` / `GrandBoss.doDie`: a playable
//! killer's party (every member, wherever they stand) or the killer alone each
//! get `level / 2 + Rnd.get(-5, 5)` for that boss. The record is loaded at
//! boot and every change is written through (`REPLACE INTO`).

use std::collections::HashMap;

use crate::db::DbCommand;
use crate::game_loop::time::{MILLIS_PER_DAY, MILLIS_PER_HOUR};
use crate::network::server_packets::{self as sp, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// The hour (UTC) of the daily reset check.
const RESET_HOUR: i64 = 5;

/// `RaidBossPointsManager._list`: character id → boss id → points.
#[derive(Debug, Default, Clone)]
pub struct RaidPoints(pub HashMap<i32, HashMap<i32, i32>>);

impl RaidPoints {
    /// `getPointsByOwnerId`: the character's points over every boss.
    pub fn total(&self, char_id: i32) -> i32 {
        self.0
            .get(&char_id)
            .map_or(0, |bosses| bosses.values().sum())
    }

    /// `getRankList`: rank 1.. by total points, highest first; characters
    /// with no points are not ranked. Java sorts a `HashMap`'s entries, so
    /// equal totals rank in no defined order; here they rank by character id.
    pub fn rank_list(&self) -> HashMap<i32, i32> {
        let mut totals: Vec<(i32, i32)> = self
            .0
            .keys()
            .map(|&id| (id, self.total(id)))
            .filter(|&(_, total)| total != 0)
            .collect();
        totals.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        totals
            .into_iter()
            .enumerate()
            .map(|(i, (id, _))| (id, i as i32 + 1))
            .collect()
    }
}

/// The boot restore (`RaidBossPointsManager.init`), then the daily reset
/// check armed for the next 05:00.
pub(crate) fn on_loaded(world: &mut World, rows: Vec<(i32, i32, i32)>) {
    let mut points = RaidPoints::default();
    for (char_id, boss_id, value) in rows {
        points.0.entry(char_id).or_default().insert(boss_id, value);
    }
    tracing::info!(
        "RaidBossPointsManager: Loaded {} Characters Raid Points.",
        points.0.len()
    );
    world.raid_points = points;
    schedule_reset(world);
}

fn schedule_reset(world: &mut World) {
    let now = world.now_millis();
    let today_at_reset =
        now.div_euclid(MILLIS_PER_DAY) * MILLIS_PER_DAY + RESET_HOUR * MILLIS_PER_HOUR;
    let next = if today_at_reset > now {
        today_at_reset
    } else {
        today_at_reset + MILLIS_PER_DAY
    };
    crate::game_loop::time::schedule_in_ms(world, next - now, ScheduledTask::RaidPointsReset);
}

/// `addPoints`: add to the character's record for this boss and write it.
fn add_points(world: &mut World, char_id: i32, boss_id: i32, points: i32) {
    let total = {
        let entry = world
            .raid_points
            .0
            .entry(char_id)
            .or_default()
            .entry(boss_id)
            .or_insert(0);
        *entry += points;
        *entry
    };
    let _ = world.db.send(DbCommand::StoreRaidPoints {
        char_id,
        boss_id,
        points: total,
    });
}

/// `RaidBoss.doDie` / `GrandBoss.doDie`'s reward: `killer` is the acting
/// player of the killing blow (a summon's owner). Nothing for a non-raid NPC
/// or a non-player killer.
pub(crate) fn on_raid_boss_killed(world: &mut World, npc_oid: i32, killer: i32) {
    let Some(npc) = world
        .objects
        .get_component::<crate::model::npc::Npc>(&npc_oid)
    else {
        return;
    };
    let boss_id = npc.npc_id;
    let Some(template) = world.data.npc_data.get(boss_id) else {
        return;
    };
    if !matches!(template.type_name.as_str(), "RaidBoss" | "GrandBoss") {
        return;
    }
    if !world.objects.has_component::<crate::model::Player>(&killer) {
        return;
    }
    let level = crate::game_loop::helpers::level_of(world, npc_oid).unwrap_or(template.level);
    let message = sp::system_message_with(sm_ids::CONGRATULATIONS_YOUR_RAID_WAS_SUCCESSFUL, &[]);
    let members =
        crate::game_loop::party::party_members(world, killer).unwrap_or_else(|| vec![killer]);
    for member in members {
        crate::game_loop::helpers::send_to_player(world, member, message.clone());
        let points = level / 2 + world.roll(11) - 5;
        add_points(world, member, boss_id, points);
    }
}

/// `RequestGetBossRecord` → `ExGetBossRecord(ranking, points, list)`.
pub(crate) fn boss_record(world: &World, char_id: i32) -> Vec<u8> {
    let points = world.raid_points.total(char_id);
    let ranking = world
        .raid_points
        .rank_list()
        .get(&char_id)
        .copied()
        .unwrap_or(0);
    let list: Option<Vec<(i32, i32)>> = world.raid_points.0.get(&char_id).map(|bosses| {
        let mut list: Vec<(i32, i32)> = bosses.iter().map(|(&b, &p)| (b, p)).collect();
        list.sort_unstable();
        list
    });
    sp::ex_get_boss_record(ranking, points, list.as_deref())
}

/// `resetRaidPoints`, run every day at 05:00: on the first of the month, every
/// clan gains reputation for each of its members in the top 100
/// (`*RaidRankingPoints`), then all the points are wiped.
pub(crate) fn handle_reset(world: &mut World) {
    schedule_reset(world);
    let (_, _, day) = commons::util::civil_from_days(world.now_millis().div_euclid(MILLIS_PER_DAY));
    if day != 1 {
        return;
    }
    reset(world);
}

/// The month-end half of [`handle_reset`].
pub(crate) fn reset(world: &mut World) {
    let ranks = world.raid_points.rank_list();
    let cfg = &world.cfg.feature;
    let mut rewards: Vec<(i32, i32)> = Vec::new();
    for (clan_id, clan) in &world.clans {
        for (&char_id, &rank) in &ranks {
            if rank > 100 || clan.member(char_id).is_none() {
                continue;
            }
            let reputation = match rank {
                1..=10 => cfg.raid_ranking_points[rank as usize - 1],
                11..=50 => cfg.raid_ranking_up_to_50th,
                _ => cfg.raid_ranking_up_to_100th,
            };
            rewards.push((*clan_id, reputation));
        }
    }
    for (clan_id, reputation) in rewards {
        crate::game_loop::clans::add_clan_reputation(world, clan_id, reputation);
    }
    world.raid_points.0.clear();
    let _ = world.db.send(DbCommand::ClearRaidPoints);
    tracing::info!("RaidBossPointsManager: Reset task launched.");
}
