//! CT_0 `RaidBossPointsManager`: the raid points each character earned per
//! boss (`character_raid_points`), the ranking `RequestGetBossRecord` shows,
//! and the monthly reset that pays clan reputation to the top 100.
//!
//! As in aCis, every boss is worth a number of points (`raidPoints` in the NPC
//! data). They are shared by damage, and within a party or command channel by the
//! square of the level, among the members near the boss. The record is loaded at
//! boot and every change is written through (`REPLACE INTO`).

use std::collections::{HashMap, HashSet};

use crate::db::DbCommand;
use crate::game_loop::combat::pvp::acting_player;
use crate::game_loop::helpers::{is_dead, level_of, send_to_player};
use crate::game_loop::net::broadcast::broadcast_from;
use crate::game_loop::npc::npc_template;
use crate::game_loop::party::command_channel;
use crate::game_loop::time::{
    MILLIS_PER_DAY, MILLIS_PER_HOUR, schedule_in_ms, utc_from_wall_clock, wall_clock,
};
use crate::geo::distance::within_3d;
use crate::model::Player;
use crate::model::formulas::progression::exp_sp_level_gap_multiplier;
use crate::model::npc::AggroList;
use crate::model::party::{exp_sp_bonus, valid_members};
use crate::network::server_packets::{self as sp, SmParam, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// The hour of the daily reset check, on the server's clock.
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
    let start_of_today = wall_clock(now).div_euclid(MILLIS_PER_DAY) * MILLIS_PER_DAY;
    let today_at_reset = start_of_today + RESET_HOUR * MILLIS_PER_HOUR;
    let next = [today_at_reset, today_at_reset + MILLIS_PER_DAY]
        .map(utc_from_wall_clock)
        .into_iter()
        .find(|&reset| reset > now)
        .unwrap_or(now + MILLIS_PER_DAY);
    schedule_in_ms(world, next - now, ScheduledTask::RaidPointsReset);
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

/// The members of a command channel earn points this far from the boss.
const CHANNEL_RANGE: f64 = 2800.0;

/// Players who earn points together: one player, a party or a command channel.
struct Raiders {
    damage: f64,
    /// Object id and level of everyone near the boss, the dead included.
    near: Vec<(i32, i32)>,
    is_channel: bool,
}

/// Shares the points of a killed boss, as in aCis `Monster.calculateRewards`.
pub(crate) fn on_raid_boss_killed(world: &mut World, boss_oid: i32) {
    let Some(template) = npc_template(world, boss_oid) else {
        return;
    };
    if !matches!(template.type_name.as_str(), "RaidBoss" | "GrandBoss") {
        return;
    }
    let (boss_id, boss_level) = (template.id, template.level);
    let boss_points = f64::from(template.raid_points);
    let (damage_by_player, total_damage) = damage_to_boss(world, boss_oid);
    for raiders in raider_groups(world, boss_oid, &damage_by_player) {
        let group_points = raiders.damage / total_damage * boss_points;
        for (player, share) in share_points(world, &raiders, group_points) {
            let level = level_of(world, player).unwrap_or(0);
            let points = f64::from(share) * exp_sp_level_gap_multiplier(level, boss_level);
            earn_points(world, player, boss_id, points as i32);
        }
    }
}

/// The damage of every player close enough to earn points, with that of their
/// summons, and the damage of all.
fn damage_to_boss(world: &World, boss_oid: i32) -> (Vec<(i32, f64)>, f64) {
    let mut total = 0.0;
    let mut by_player: Vec<(i32, f64)> = Vec::new();
    let Some(aggro) = world.objects.get_component::<AggroList>(&boss_oid) else {
        return (by_player, total);
    };
    let range = f64::from(world.cfg.character.alt_party_range);
    for (&dealer, info) in &aggro.0 {
        let player = acting_player(world, dealer);
        if info.damage <= 1.0 || !world.objects.has_component::<Player>(&player) {
            continue;
        }
        total += info.damage;
        if !within_3d(world, boss_oid, player, range) {
            continue;
        }
        match by_player.iter_mut().find(|(oid, _)| *oid == player) {
            Some((_, damage)) => *damage += info.damage,
            None => by_player.push((player, info.damage)),
        }
    }
    by_player.sort_unstable_by_key(|&(player, _)| player);
    (by_player, total)
}

fn raider_groups(world: &World, boss_oid: i32, damage_by_player: &[(i32, f64)]) -> Vec<Raiders> {
    let party_range = f64::from(world.cfg.character.alt_party_range);
    let mut already_counted = HashSet::new();
    let mut groups = Vec::new();
    for &(player, _) in damage_by_player {
        if already_counted.contains(&player) {
            continue;
        }
        let party = command_channel::party_id_of(world, player);
        let members = party.map_or_else(
            || vec![player],
            |party| command_channel::cc_or_party_members(world, party),
        );
        let is_channel =
            party.is_some_and(|party| command_channel::cc_id_of_party(world, party).is_some());
        let range = if is_channel {
            CHANNEL_RANGE
        } else {
            party_range
        };
        let damage = damage_by_player
            .iter()
            .filter(|(oid, _)| members.contains(oid))
            .map(|(_, damage)| damage)
            .sum();
        let near = members
            .iter()
            .filter(|&&member| within_3d(world, boss_oid, member, range))
            .filter_map(|&member| Some((member, level_of(world, member)?)))
            .collect();
        already_counted.extend(members);
        groups.push(Raiders {
            damage,
            near,
            is_channel,
        });
    }
    groups
}

/// Each living member's share. The share of a dead member, and of one too low in
/// level for the party, is lost.
fn share_points(world: &World, raiders: &Raiders, group_points: f64) -> Vec<(i32, i32)> {
    let living: Vec<(i32, i32)> = raiders
        .near
        .iter()
        .copied()
        .filter(|&(member, _)| {
            !is_dead(world, member) && !crate::game_loop::olympiad::is_observing(world, member)
        })
        .collect();
    let square = |level: i32| f64::from(level) * f64::from(level);
    let square_sum: f64 = raiders.near.iter().map(|&(_, level)| square(level)).sum();
    if square_sum <= 0.0 {
        return Vec::new();
    }
    let (paid, bonus) = if raiders.is_channel {
        (living.iter().map(|&(member, _)| member).collect(), 1.0)
    } else {
        let top_level = living.iter().map(|&(_, level)| level).max().unwrap_or(0);
        let cfg = &world.cfg.character;
        let paid = valid_members(
            &living,
            top_level,
            &cfg.party_xp_cutoff_method,
            cfg.party_xp_cutoff_level,
            cfg.party_xp_cutoff_percent,
        );
        let bonus = exp_sp_bonus(paid.len(), 1.0);
        (paid, bonus)
    };
    living
        .into_iter()
        .filter(|(member, _)| paid.contains(member))
        .map(|(member, level)| {
            let share = group_points * bonus * square(level) / square_sum;
            (member, share as i32)
        })
        .collect()
}

fn earn_points(world: &mut World, player: i32, boss_id: i32, points: i32) {
    if points <= 0 {
        return;
    }
    let message = sp::system_message_with(
        sm_ids::YOU_HAVE_EARNED_S1_RAID_POINT_S,
        &[SmParam::Int(points)],
    );
    send_to_player(world, player, message);
    add_points(world, player, boss_id, points);
}

/// Everyone around hears that the raid was successful.
pub(crate) fn announce_success(world: &World, boss_oid: i32) {
    if !crate::game_loop::npc::is_raid_npc(world, boss_oid) {
        return;
    }
    let message = sp::system_message_with(sm_ids::CONGRATULATIONS_YOUR_RAID_WAS_SUCCESSFUL, &[]);
    broadcast_from(world, boss_oid, &message);
    broadcast_from(world, boss_oid, &sp::play_sound("systemmsg_e.1209"));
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

/// Clans below this level earn no reputation for the raid points of their members.
const MIN_REWARDED_CLAN_LEVEL: i32 = 5;

/// `resetRaidPoints`, run every day at 05:00: on the first of the month, every
/// clan gains reputation for each of its members in the top 100
/// (`*RaidRankingPoints`), then all the points are wiped.
pub(crate) fn handle_reset(world: &mut World) {
    schedule_reset(world);
    let (_, _, day) =
        commons::util::civil_from_days(wall_clock(world.now_millis()).div_euclid(MILLIS_PER_DAY));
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
        if clan.level < MIN_REWARDED_CLAN_LEVEL {
            continue;
        }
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
