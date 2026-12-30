use std::collections::HashSet;

use super::add_exp_and_sp;
use super::overhit_bonus;
use crate::data::item_data::ADENA_ID;
use crate::data::npc_data::NpcTemplate;
use crate::data::npc_data::{DropGroup, DropHolder};
use crate::game_loop::character::inventory;
use crate::game_loop::combat::pvp::acting_player;
use crate::game_loop::helpers::client_for_player;
use crate::game_loop::helpers::{send_sm_to_client, send_to_client};
use crate::game_loop::items::ground_items::{
    DropSource, LOOT_PROTECTION_TICKS, LootProtection, protect_loot, spawn_ground_item,
};
use crate::game_loop::party::command_channel;
use crate::game_loop::space::position::region_cell_of;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::geo::distance::within_2d_xy;
use crate::model::Player;
use crate::model::components::social::PartyRef;
use crate::model::components::space::Position;
use crate::model::components::stats::Vitals;
use crate::model::formulas;
use crate::model::npc::{AggroList, Npc};
use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;
use crate::world::regions_adjacent;

/// A killed monster, with what the loot and the experience both need.
struct Kill<'a> {
    npc_oid: i32,
    template: &'a NpcTemplate,
    corpse: Position,
    is_champion: bool,
}

/// The damage players did to a monster, their summons' damage included.
#[derive(Default)]
struct DamageShares {
    by_player: Vec<(i32, f64)>,
    total: f64,
    top_dealer: Option<(i32, f64)>,
}

/// Hands out the loot of a killed monster, then its experience.
pub(crate) fn calculate_rewards(world: &mut World, npc_oid: i32, killer_oid: i32) {
    let Some(npc) = world.objects.get_component::<Npc>(&npc_oid) else {
        return;
    };
    let is_champion = world.cfg.champion.enable && npc.champion;
    let Some(template) = npc.template(world).cloned() else {
        return;
    };
    let Some(corpse) = world.objects.get_component::<Position>(&npc_oid).copied() else {
        return;
    };
    if region_cell_of(world, npc_oid).is_none() {
        return;
    }
    let Some(shares) = damage_shares(world, npc_oid, corpse) else {
        return;
    };
    let kill = Kill {
        npc_oid,
        template: &template,
        corpse,
        is_champion,
    };

    // The owner of a pet or summon counts as the killer.
    let killer_oid = acting_player(world, killer_oid);
    crate::game_loop::npc::raid_points::on_raid_boss_killed(world, npc_oid);
    record_boss_kill_in_diaries(world, npc_oid, killer_oid);

    let killer_is_player = world.objects.has_component::<Player>(&killer_oid);
    if killer_is_player {
        crate::game_loop::npc::raid_points::announce_success(world, npc_oid);
    }
    let looter = command_channel::leader_with_loot_rights(world, npc_oid)
        .or(shares.top_dealer.map(|(player_oid, _)| player_oid))
        .or(killer_is_player.then_some(killer_oid));
    if let Some(looter) = looter {
        fill_sweep_loot(world, &kill, looter);
        hand_out_drops(world, &kill, looter);
    }
    if shares.total > 0.0 && gives_exp_and_sp(world, npc_oid) {
        reward_exp_and_sp(world, &kill, &shares);
    }
}

/// `None` when the monster keeps no aggro list. Players out of reward range and
/// damage of 1 or less don't count.
fn damage_shares(world: &World, npc_oid: i32, corpse: Position) -> Option<DamageShares> {
    let aggro = world.objects.get_component::<AggroList>(&npc_oid)?;
    let reward_range = world.cfg.character.alt_party_range as f64;
    let mut shares = DamageShares::default();
    for (&dealer_oid, info) in &aggro.0 {
        let player_oid = acting_player(world, dealer_oid);
        if info.damage <= 1.0
            || !world.objects.has_component::<Player>(&player_oid)
            || !within_2d_xy(world, player_oid, corpse.x, corpse.y, reward_range)
        {
            continue;
        }
        shares.total += info.damage;
        let known = shares
            .by_player
            .iter()
            .position(|(oid, _)| *oid == player_oid);
        let index = known.unwrap_or_else(|| {
            shares.by_player.push((player_oid, 0.0));
            shares.by_player.len() - 1
        });
        shares.by_player[index].1 += info.damage;
        let damage = shares.by_player[index].1;
        if shares.top_dealer.is_none_or(|(_, top)| damage > top) {
            shares.top_dealer = Some((player_oid, damage));
        }
    }
    Some(shares)
}

/// Rolls the spoil of a spoiled monster and keeps it on the corpse until a
/// player sweeps it.
fn fill_sweep_loot(world: &mut World, kill: &Kill, looter: i32) {
    let is_spoiled = world
        .objects
        .get_component::<Npc>(&kill.npc_oid)
        .is_some_and(|npc| npc.spoiler_object_id != 0);
    if !is_spoiled {
        return;
    }
    let sweep = roll_spoil_drops(world, kill.template, looter);
    if let Some(npc) = world.objects.get_component_mut::<Npc>(&kill.npc_oid) {
        npc.sweep_items = (!sweep.is_empty()).then_some(sweep);
    }
}

/// Gives each drop to the looter or their party, or leaves it on the ground.
fn hand_out_drops(world: &mut World, kill: &Kill, looter: i32) {
    let chest_template = chest_drop_template(world, kill.npc_oid, kill.template);
    let drops = roll_drops(
        world,
        chest_template.as_ref().unwrap_or(kill.template),
        looter,
        kill.is_champion,
    );
    let party_id = party_of(world, looter);
    let is_raid = crate::game_loop::raid_curse::gives_raid_curse(world, kill.npc_oid);
    let protection = loot_protection(world, kill.npc_oid, looter, is_raid);
    let Position { x, y, z, .. } = kill.corpse;
    for (item_id, count) in drops {
        if !auto_loots(world, item_id, is_raid) {
            let ground_oid = spawn_ground_item(
                world,
                item_id,
                count,
                0,
                x,
                y,
                z,
                kill.npc_oid,
                DropSource::Npc,
            );
            protect_loot(world, ground_oid, protection);
        } else if let Some(party_id) = party_id {
            crate::game_loop::party::distribute_item(
                world,
                party_id,
                looter,
                item_id,
                count,
                (x, y),
            );
        } else {
            give_item(world, looter, item_id, count);
        }
    }
}

/// Who may pick up a drop first. The loot of a raid belongs to the party of the
/// leader of the command channel that earned it, not to the whole channel.
fn loot_protection(world: &World, npc_oid: i32, looter: i32, is_raid: bool) -> LootProtection {
    let channel_leader = command_channel::leader_with_loot_rights(world, npc_oid);
    let ticks = if !is_raid {
        LOOT_PROTECTION_TICKS
    } else if channel_leader.is_some() {
        world.cfg.character.raid_loot_rights_interval * TICKS_PER_SECOND
    } else {
        world.cfg.npc.raid_drop_protection_seconds * TICKS_PER_SECOND
    };
    LootProtection {
        owner_oid: channel_leader.unwrap_or(looter),
        ticks,
        only_for_owners_party: channel_leader.is_some(),
    }
}

/// An unlocked chest gives its loot but no experience.
fn gives_exp_and_sp(world: &World, npc_oid: i32) -> bool {
    world
        .objects
        .get_component::<Npc>(&npc_oid)
        .is_none_or(|npc| npc.must_reward_exp_sp)
}

fn party_of(world: &World, player_oid: i32) -> Option<u32> {
    world
        .objects
        .get_component::<PartyRef>(&player_oid)
        .map(|party| party.0)
}

/// Rewards every player who did damage: alone, or once for their whole party.
fn reward_exp_and_sp(world: &mut World, kill: &Kill, shares: &DamageShares) {
    let mut rewarded_with_party = HashSet::new();
    for &(player_oid, damage) in &shares.by_player {
        if rewarded_with_party.contains(&player_oid) {
            continue;
        }
        match party_of(world, player_oid) {
            Some(party_id) => {
                rewarded_with_party.insert(player_oid);
                reward_party(world, kill, shares, party_id, &mut rewarded_with_party);
            }
            None => reward_lone_player(world, kill, player_oid, damage / shares.total),
        }
    }
}

/// The experience and SP of a kill for `damage_share` of its damage.
fn exp_and_sp_share(
    world: &World,
    kill: &Kill,
    player_level: i32,
    damage_share: f64,
) -> (f64, f64) {
    let gap = formulas::progression::exp_sp_level_gap_multiplier(player_level, kill.template.level);
    let champion_factor = if kill.is_champion {
        world.cfg.champion.rewards_exp_sp
    } else {
        1.0
    };
    let factor = damage_share * gap * champion_factor;
    (
        (kill.template.exp * world.cfg.rates.rate_xp * factor).max(0.0),
        (kill.template.sp * world.cfg.rates.rate_sp * factor).max(0.0),
    )
}

fn reward_lone_player(world: &mut World, kill: &Kill, player_oid: i32, damage_share: f64) {
    let Some(player_level) = world
        .objects
        .get_component::<Player>(&player_oid)
        .map(|player| player.level)
    else {
        return;
    };
    let is_near = region_cell_of(world, kill.npc_oid)
        .zip(region_cell_of(world, player_oid))
        .is_some_and(|(npc_region, player_region)| regions_adjacent(npc_region, player_region));
    if !is_near {
        return;
    }
    let (mut exp, mut sp) = exp_and_sp_share(world, kill, player_level, damage_share);
    exp += overhit_bonus(world, kill.npc_oid, player_oid, exp);
    // A servitor costs its lone owner exp but no SP. In a party it costs
    // both (aCis `Monster.calculateRewards`).
    exp *= crate::game_loop::servitor::exp_share_beside_servitor(world, player_oid);
    if crate::game_loop::admin::premium::has_premium_status(world, player_oid) {
        exp *= world.cfg.premium.rate_xp;
        sp *= world.cfg.premium.rate_sp;
    }
    add_exp_and_sp(world, player_oid, exp, sp);
    if exp > 0.0 {
        crate::game_loop::character::pc_cafe::give_point(world, player_oid, exp);
    }
}

/// Pools the damage of the party, or of its whole command channel, and splits
/// the reward between the living members near the corpse.
fn reward_party(
    world: &mut World,
    kill: &Kill,
    shares: &DamageShares,
    party_id: u32,
    rewarded_with_party: &mut HashSet<i32>,
) {
    let reward_range = world.cfg.character.alt_party_range as f64;
    let mut party_damage = 0.0;
    let mut rewarded_with_level: Vec<(i32, i32)> = Vec::new();
    for member in command_channel::cc_or_party_members(world, party_id) {
        let is_alive = world
            .objects
            .get_component::<Vitals>(&member)
            .is_some_and(|vitals| !vitals.dead);
        if !is_alive || !within_2d_xy(world, member, kill.corpse.x, kill.corpse.y, reward_range) {
            continue;
        }
        if let Some((_, damage)) = shares.by_player.iter().find(|(oid, _)| *oid == member) {
            party_damage += damage;
            rewarded_with_party.insert(member);
        }
        let level = world
            .objects
            .get_component::<Player>(&member)
            .map_or(0, |player| player.level);
        rewarded_with_level.push((member, level));
    }
    if party_damage <= 0.0 {
        return;
    }
    let channel_level = command_channel::cc_id_of_party(world, party_id)
        .and_then(|channel_id| world.command_channels.get(&channel_id))
        .map(|channel| channel.level);
    let top_member_level = rewarded_with_level.iter().map(|&(_, level)| level).max();
    let party_level = channel_level.or(top_member_level).unwrap_or(0);

    // The share counts twice when others also hit the monster. A party that did
    // half of the damage gets a quarter of the experience.
    let damage_share = party_damage / shares.total;
    let (exp, sp) = exp_and_sp_share(world, kill, party_level, damage_share * damage_share);
    crate::game_loop::party::distribute_xp_and_sp(
        world,
        &rewarded_with_level,
        party_level,
        exp,
        sp,
    );
}

#[cfg(test)]
pub(crate) fn roll_spoil_drops_for_test(
    world: &mut World,
    t: &NpcTemplate,
    killer_oid: i32,
) -> Vec<(i32, i64)> {
    roll_spoil_drops(world, t, killer_oid)
}

#[cfg(test)]
pub(crate) fn roll_drops_for_test(
    world: &mut World,
    t: &NpcTemplate,
    killer_oid: i32,
) -> Vec<(i32, i64)> {
    roll_drops(world, t, killer_oid, false)
}

#[cfg(test)]
pub(crate) fn roll_champion_drops_for_test(
    world: &mut World,
    t: &NpcTemplate,
    killer_oid: i32,
) -> Vec<(i32, i64)> {
    roll_drops(world, t, killer_oid, true)
}

#[cfg(test)]
pub(crate) fn chest_drop_template_for_test(
    world: &World,
    npc_oid: i32,
    t: &NpcTemplate,
) -> Option<NpcTemplate> {
    chest_drop_template(world, npc_oid, t)
}

/// The other drop list used by a chest that was smashed instead of unlocked.
fn chest_drop_template(world: &World, npc_oid: i32, t: &NpcTemplate) -> Option<NpcTemplate> {
    if t.type_name != "Chest" {
        return None;
    }
    if world
        .objects
        .get_component::<Npc>(&npc_oid)
        .is_some_and(|n| n.special_drop)
    {
        return None;
    }
    let id = match t.id {
        18265..=18286 => t.id + 3536,
        18287 | 18288 => 21671,
        18289 | 18290 => 21694,
        18291 | 18292 => 21717,
        18293 | 18294 => 21740,
        18295 | 18296 => 21763,
        18297 | 18298 => 21786,
        _ => return None,
    };
    world.data.npc_data.get(id).cloned()
}

/// What the drop rolls need from the world. It is read once, because the rolls borrow the
/// world mutably.
struct DropCtx {
    killer_level: i32,
    victim_level: i32,
    adena_gap_chance: f64,
    item_gap_chance: f64,
    is_raid: bool,
    champion: bool,
    premium: bool,
    chance_mult: f64,
    amount_mult: f64,
    herb_chance_mult: f64,
    herb_amount_mult: f64,
    raid_chance_mult: f64,
    raid_amount_mult: f64,
    by_id_chance: std::collections::HashMap<i32, f64>,
    by_id_amount: std::collections::HashMap<i32, f64>,
    champion_cfg: crate::config::ChampionConfig,
}

impl DropCtx {
    fn gap_chance(&self, item_id: i32) -> f64 {
        if item_id == ADENA_ID {
            self.adena_gap_chance
        } else {
            self.item_gap_chance
        }
    }
}

/// The factor for the chance of a drop. A rate for the item itself comes first, then the
/// ones for herbs and raid bosses, and then the general rate.
///
/// A champion has two separate bonuses: one for adena, which only counts if adena has a
/// rate of its own, and one for everything with the general rate.
fn death_rate_chance(world: &World, ctx: &DropCtx, item_id: i32) -> f64 {
    let mut rate = match ctx.by_id_chance.get(&item_id) {
        Some(&by_id) => {
            if ctx.champion && item_id == ADENA_ID {
                by_id * ctx.champion_cfg.adenas_rewards_chance
            } else {
                by_id
            }
        }
        None if is_herb(world, item_id) => ctx.herb_chance_mult,
        None if ctx.is_raid => ctx.raid_chance_mult,
        None => {
            ctx.chance_mult
                * if ctx.champion {
                    ctx.champion_cfg.rewards_chance
                } else {
                    1.0
                }
        }
    };
    if ctx.premium {
        rate *= premium_drop_mult(world, item_id, ctx.is_raid, PremiumDropRate::Chance);
    }
    rate
}

/// The rate for the amount of a drop.
fn death_rate_amount(world: &World, ctx: &DropCtx, item_id: i32) -> f64 {
    let mut rate = match ctx.by_id_amount.get(&item_id) {
        Some(&by_id) => {
            if ctx.champion && item_id == ADENA_ID {
                by_id * ctx.champion_cfg.adenas_rewards_amount
            } else {
                by_id
            }
        }
        None if is_herb(world, item_id) => ctx.herb_amount_mult,
        None if ctx.is_raid => ctx.raid_amount_mult,
        None => {
            ctx.amount_mult
                * if ctx.champion {
                    ctx.champion_cfg.rewards_amount
                } else {
                    1.0
                }
        }
    };
    if ctx.premium {
        rate *= premium_drop_mult(world, item_id, ctx.is_raid, PremiumDropRate::Amount);
    }
    rate
}

pub(crate) fn is_herb(world: &World, item_id: i32) -> bool {
    world
        .data
        .item_data
        .get(item_id)
        .is_some_and(|i| i.ex_immediate_effect)
}

/// As in C4 and aCis a group gives at most one of its items. The group is rolled first,
/// then the item in it. Example: a group of 70 % that holds only adena gives adena from 7
/// kills in 10.
///
/// An item with a changed chance rate gets a roll of its own, because the raised chances of
/// a group can add up to more than 100 %.
fn roll_drop_group(world: &mut World, group: &DropGroup, ctx: &DropCtx, out: &mut Vec<(i32, i64)>) {
    let mut lines_at_normal_rate = Vec::new();
    for drop in &group.items {
        let rate = death_rate_chance(world, ctx, drop.item_id);
        if rate == 1.0 {
            lines_at_normal_rate.push(drop);
        } else if percent_roll(world) < drop.chance * (group.chance / 100.0) * rate {
            give_unless_level_gap(world, drop, ctx, out);
        }
    }
    if lines_at_normal_rate.is_empty() || percent_roll(world) >= group.chance {
        return;
    }
    let roll = percent_roll(world);
    let mut chance_so_far = 0.0;
    let picked = lines_at_normal_rate.into_iter().find(|drop| {
        chance_so_far += drop.chance;
        roll < chance_so_far
    });
    if let Some(drop) = picked {
        give_unless_level_gap(world, drop, ctx, out);
    }
}

fn percent_roll(world: &mut World) -> f64 {
    world.roll_f64() * 100.0
}

fn passes_level_gap(world: &mut World, item_id: i32, ctx: &DropCtx) -> bool {
    percent_roll(world) <= ctx.gap_chance(item_id)
}

fn give_unless_level_gap(
    world: &mut World,
    drop: &DropHolder,
    ctx: &DropCtx,
    out: &mut Vec<(i32, i64)>,
) {
    if passes_level_gap(world, drop.item_id, ctx) {
        let rate_amount = death_rate_amount(world, ctx, drop.item_id);
        out.push((drop.item_id, rolled_count(world, drop, rate_amount)));
    }
}

fn calculate_group_drops(world: &mut World, t: &NpcTemplate, ctx: &DropCtx) -> Vec<(i32, i64)> {
    let mut out = Vec::new();
    for group in &t.drop_groups {
        roll_drop_group(world, group, ctx, &mut out);
    }
    champion_reward_items(world, ctx, &mut out);
    out
}

/// One roll per line, for the lines outside a group and for spoil.
///
/// Spoil has its own rates and ignores the rates per item.
fn calculate_ungrouped_drops(
    world: &mut World,
    list: &[DropHolder],
    spoil: bool,
    ctx: &DropCtx,
) -> Vec<(i32, i64)> {
    let (spoil_chance_mult, spoil_amount_mult) = if spoil {
        let r = &world.cfg.rates;
        let (mut chance, mut amount) = (
            r.spoil_drop_chance_multiplier,
            r.spoil_drop_amount_multiplier,
        );
        if ctx.premium {
            chance *= world.cfg.premium.rate_spoil_chance;
            amount *= world.cfg.premium.rate_spoil_amount;
        }
        (chance, amount)
    } else {
        (1.0, 1.0)
    };
    let mut out = Vec::new();
    for drop in list {
        if !passes_level_gap(world, drop.item_id, ctx) {
            continue;
        }
        let rate_chance = if spoil {
            spoil_chance_mult
        } else {
            death_rate_chance(world, ctx, drop.item_id)
        };
        if percent_roll(world) >= drop.chance * rate_chance {
            continue;
        }
        let rate_amount = if spoil {
            spoil_amount_mult
        } else {
            death_rate_amount(world, ctx, drop.item_id)
        };
        out.push((drop.item_id, rolled_count(world, drop, rate_amount)));
    }
    if !spoil {
        champion_reward_items(world, ctx, &mut out);
    }
    out
}

/// Adds the special reward of a champion. If the monster and the killer have different
/// levels, a setting may lower the chance.
///
/// The reward is left out only if all of its items, with the same amounts, have already
/// dropped. Otherwise the whole list is added.
fn champion_reward_items(world: &mut World, ctx: &DropCtx, out: &mut Vec<(i32, i64)>) {
    if !ctx.champion {
        return;
    }
    if ctx.victim_level != ctx.killer_level {
        let roll = world.roll(100);
        if ctx
            .champion_cfg
            .suppresses_reward_items(ctx.victim_level, ctx.killer_level, roll)
        {
            return;
        }
    }
    let contains_all = ctx
        .champion_cfg
        .reward_items
        .iter()
        .all(|reward| out.contains(reward));
    if !contains_all {
        out.extend_from_slice(&ctx.champion_cfg.reward_items);
    }
}

fn roll_drops(
    world: &mut World,
    t: &NpcTemplate,
    killer_oid: i32,
    champion: bool,
) -> Vec<(i32, i64)> {
    let Some(ctx) = drop_ctx(world, t, killer_oid, champion) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if !t.drop_groups.is_empty() {
        out.extend(calculate_group_drops(world, t, &ctx));
    }
    if !t.drop_list_death.is_empty() {
        let list = t.drop_list_death.clone();
        out.extend(calculate_ungrouped_drops(world, &list, false, &ctx));
    }
    out
}

fn drop_ctx(
    world: &mut World,
    t: &NpcTemplate,
    killer_oid: i32,
    champion: bool,
) -> Option<DropCtx> {
    let killer_level = world
        .objects
        .get_component::<Player>(&killer_oid)
        .map(|p| p.level)?;
    let level_diff = (t.level - killer_level) as f64;
    let r = &world.cfg.rates;
    let adena_gap_chance = formulas::progression::map_range(
        level_diff,
        -(r.drop_adena_max_level_difference as f64),
        -(r.drop_adena_min_level_difference as f64),
        r.drop_adena_min_level_gap_chance,
        100.0,
    );
    let is_raid = t.is_raid();
    let item_gap_chance = if is_raid {
        formulas::progression::raid_item_drop_gap_chance(killer_level, t.level)
    } else {
        formulas::progression::map_range(
            level_diff,
            -(r.drop_item_max_level_difference as f64),
            -(r.drop_item_min_level_difference as f64),
            r.drop_item_min_level_gap_chance,
            100.0,
        )
    };
    let ctx = DropCtx {
        killer_level,
        victim_level: t.level,
        adena_gap_chance,
        item_gap_chance,
        is_raid,
        champion,
        premium: world.cfg.premium.enabled
            && crate::game_loop::admin::premium::has_premium_status(world, killer_oid),
        chance_mult: r.death_drop_chance_multiplier,
        amount_mult: r.death_drop_amount_multiplier,
        herb_chance_mult: r.herb_drop_chance_multiplier,
        herb_amount_mult: r.herb_drop_amount_multiplier,
        raid_chance_mult: r.raid_drop_chance_multiplier,
        raid_amount_mult: r.raid_drop_amount_multiplier,
        by_id_chance: r.drop_chance_by_id.clone(),
        by_id_amount: r.drop_amount_by_id.clone(),
        champion_cfg: world.cfg.champion.clone(),
    };
    Some(ctx)
}

/// How many pieces drop: a random amount between the minimum and maximum, times the rate,
/// and at least 1.
fn rolled_count(world: &mut World, drop: &DropHolder, rate_amount: f64) -> i64 {
    let base = if drop.max > drop.min {
        drop.min + world.roll((drop.max - drop.min + 1) as i32) as i64
    } else {
        drop.min
    };
    ((base as f64) * rate_amount).round().max(1.0) as i64
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PremiumDropRate {
    Chance,
    Amount,
}

/// The factor of a premium account. A rate for the item itself replaces the general one, so
/// an item listed with 1 brings nothing extra. Herbs and raid drops only get a bonus if
/// they are listed.
pub(crate) fn premium_drop_mult(
    world: &World,
    item_id: i32,
    is_raid: bool,
    which: PremiumDropRate,
) -> f64 {
    let cfg = &world.cfg.premium;
    let by_id = match which {
        PremiumDropRate::Chance => &cfg.rate_drop_chance_by_id,
        PremiumDropRate::Amount => &cfg.rate_drop_amount_by_id,
    };
    if let Some(mult) = by_id.get(&item_id) {
        return *mult;
    }
    if is_herb(world, item_id) || is_raid {
        return 1.0;
    }
    match which {
        PremiumDropRate::Chance => cfg.rate_drop_chance,
        PremiumDropRate::Amount => cfg.rate_drop_amount,
    }
}

#[cfg(test)]
pub(crate) fn auto_loots_for_test(world: &World, item_id: i32, is_raid: bool) -> bool {
    auto_loots(world, item_id, is_raid)
}

/// Whether the loot goes directly into the inventory. Herbs only do so with
/// `AutoLootHerbs`, whatever `AutoLoot` says, because they are meant to be walked over.
fn auto_loots(world: &World, item_id: i32, is_raid: bool) -> bool {
    let cfg = &world.cfg.character;
    if cfg.auto_loot_item_ids.contains(&item_id) {
        return true;
    }
    if is_herb(world, item_id) {
        return cfg.auto_loot_herbs;
    }
    if is_raid {
        cfg.auto_loot_raids
    } else {
        cfg.auto_loot
    }
}

fn roll_spoil_drops(world: &mut World, t: &NpcTemplate, killer_oid: i32) -> Vec<(i32, i64)> {
    if t.drop_list_spoil.is_empty() {
        return Vec::new();
    }
    let Some(ctx) = drop_ctx(world, t, killer_oid, false) else {
        return Vec::new();
    };
    let list = t.drop_list_spoil.clone();
    calculate_ungrouped_drops(world, &list, true, &ctx)
}

/// Puts loot directly into the inventory.
pub(crate) fn give_item(world: &mut World, player_oid: i32, item_id: i32, count: i64) {
    if is_herb(world, item_id) {
        crate::game_loop::items::use_herb(world, player_oid, item_id);
        return;
    }
    let Some(changes) = inventory::add_inventory_item_changes(world, player_oid, item_id, count)
    else {
        tracing::warn!("give_item: object-id pool exhausted, dropping loot {item_id}×{count}");
        return;
    };

    let Some(client_id) = client_for_player(world, player_oid) else {
        return;
    };
    if item_id == ADENA_ID {
        send_sm_to_client(
            world,
            client_id,
            sm_ids::YOU_HAVE_OBTAINED_S1_ADENA,
            &[SmParam::Long(count)],
        );
    } else {
        send_to_client(
            world,
            client_id,
            server_packets::obtained_item_sm(item_id, count),
        );
    }
    // This also refreshes the adena and the weight on the screen.
    inventory::send_inventory_update(world, player_oid, changes);
}

/// A boss kill goes into the hero diary of every noble in the killer's party.
fn record_boss_kill_in_diaries(world: &mut World, npc_oid: i32, killer_oid: i32) {
    let Some(npc_id) = world
        .objects
        .get_component::<Npc>(&npc_oid)
        .map(|n| n.npc_id)
    else {
        return;
    };
    let is_boss = world
        .data
        .npc_data
        .get(npc_id)
        .is_some_and(|t| matches!(t.type_name.as_str(), "RaidBoss" | "GrandBoss"));
    if is_boss && world.objects.has_component::<Player>(&killer_oid) {
        crate::game_loop::olympiad::record_raid_kill(world, npc_id, killer_oid);
    }
}
