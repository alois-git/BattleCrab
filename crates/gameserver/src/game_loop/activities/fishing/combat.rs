//! The fight with a hooked fish: it rests or fights back, and the player wears it
//! out with Pumping while it rests and with Reeling while it fights.

use bevy_ecs::component::Component;

use super::{FishingSession, end_fishing, stop_fishing};
use crate::data::interlude_fishing_data::Fish;
use crate::game_loop::helpers::{send_sm_bare_to_player, send_sm_to_player, send_to_player};
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::model::components::stats::{ExpertisePenalty, StatModifiers};
use crate::model::inventory::{Inventory, PaperdollSlot};
use crate::model::stats::Stat;
use crate::model::{Player, ShotType};
use crate::network::server_packets::{self as sp, SmParam, sm_ids};
use crate::scheduler::{ScheduledTask, ms_to_ticks};
use crate::world::World;

pub(crate) const PUMPING_SKILL_ID: i32 = 1313;
const COMBAT_TICK_MS: u64 = 1000;
const RESIST_PERCENT: i32 = 5;
/// A pumping or reeling skill this many levels above the mastery loses damage.
const LEVELS_ABOVE_MASTERY_WITH_PENALTY: i32 = 3;
const PENALTY_PER_LEVEL: f64 = 0.05;
/// The power of the mastery that each level of the Fisherman's Potion brings the player
/// down to. The skill's own power is lowered to the same value.
const POTION_MASTERY_POWERS: [f64; 8] = [0.9375, 1.7, 2.15, 2.6, 3.05, 3.5, 3.95, 4.4];

/// The live fight.
#[derive(Debug, Clone)]
pub(crate) struct FishCombat {
    pub seq: u64,
    pub fish: Fish,
    pub secs_left: i32,
    pub secs_until_mood_change: i32,
    /// How the last move went, for the client: 0 none, 1 success, 2 failure.
    pub good_use: u8,
    /// The last move, for the client: 0 none, 1 pumping, 2 reeling.
    pub anim: u8,
    /// 0: the fish rests, 1: it fights.
    pub mode: u8,
    /// 1: the fish does the opposite of what `mode` shows.
    pub deceptive_mode: u8,
    pub cur_hp: i32,
}

impl FishCombat {
    /// Whether the fish really fights, whatever it shows. It then regains HP.
    fn is_fighting(&self) -> bool {
        (self.mode == 1) == (self.deceptive_mode == 0)
    }

    /// With twice its HP, the fish gets away with the bait.
    fn escape_hp(&self) -> i32 {
        self.fish.fish_hp * 2
    }
}

/// Who pulled this monster out of the water.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct CaughtBy(pub i32);

pub(crate) fn start_fish_combat(world: &mut World, player: i32, fish: &Fish) {
    let mode = u8::from(fish.fish_guts > f64::from(world.roll(100)));
    let seq = world.next_request_seq();
    let combat = FishCombat {
        seq,
        secs_left: fish.combat_duration,
        secs_until_mood_change: fish.guts_check_time,
        good_use: 0,
        anim: 0,
        mode,
        deceptive_mode: 0,
        cur_hp: fish.fish_hp,
        fish: fish.clone(),
    };
    let packet = sp::ex_fishing_start_combat(
        player,
        combat.secs_left,
        fish.fish_hp,
        mode,
        fish.fish_grade as u8,
        combat.deceptive_mode,
    );
    broadcast::broadcast_including_self(world, player, &packet);
    if let Some(session) = world.objects.get_component_mut::<FishingSession>(&player) {
        session.combat = Some(combat);
    }
    send_to_player(world, player, sp::play_music("SF_S_01"));
    send_sm_bare_to_player(world, player, sm_ids::YOU_VE_GOT_A_BITE);
    schedule_combat_tick(world, player, seq);
}

fn schedule_combat_tick(world: &mut World, player: i32, seq: u64) {
    world.scheduler.schedule(
        world.tick + ms_to_ticks(COMBAT_TICK_MS),
        ScheduledTask::FishingCombatTick {
            player_object_id: player,
            seq,
        },
    );
}

fn combat_mut(world: &mut World, player: i32) -> Option<&mut FishCombat> {
    world
        .objects
        .get_component_mut::<FishingSession>(&player)
        .and_then(|s| s.combat.as_mut())
}

/// One second of the fight.
pub(crate) fn handle_combat_tick(world: &mut World, player: i32, seq: u64) {
    let Some(combat) = combat_mut(world, player).filter(|combat| combat.seq == seq) else {
        return;
    };
    if combat.cur_hp >= combat.escape_hp() {
        let reason = sm_ids::YOUR_BAIT_WAS_STOLEN_BY_THAT_FISH;
        send_sm_bare_to_player(world, player, reason);
        stop_fishing(world, player);
    } else if combat.secs_left <= 0 {
        let reason = sm_ids::THAT_FISH_IS_MORE_DETERMINED_THAN_YOU_ARE_IT_SPIT_THE_HOOK;
        send_sm_bare_to_player(world, player, reason);
        stop_fishing(world, player);
    } else {
        schedule_combat_tick(world, player, seq);
        let (mode_roll, deceptive_roll) = (world.roll(100), world.roll(100));
        fish_acts(
            world,
            player,
            f64::from(mode_roll),
            f64::from(deceptive_roll),
        );
    }
}

fn fish_acts(world: &mut World, player: i32, mode_roll: f64, deceptive_roll: f64) {
    let Some(combat) = combat_mut(world, player) else {
        return;
    };
    combat.secs_left -= 1;
    if combat.is_fighting() {
        combat.cur_hp += combat.fish.hp_regen as i32;
    }
    combat.secs_until_mood_change -= 1;
    if combat.secs_until_mood_change <= 0 {
        combat.secs_until_mood_change = combat.fish.guts_check_time;
        combat.mode = u8::from(combat.fish.guts_check_probability > mode_roll);
        combat.deceptive_mode = u8::from(combat.fish.cheating_prob > deceptive_roll);
    }
    let is_move_shown = combat.anim != 0;
    let packet = sp::ex_fishing_hp_regen(
        player,
        combat.secs_left,
        combat.cur_hp,
        combat.mode,
        0,
        combat.anim,
        0,
        combat.deceptive_mode,
    );
    if is_move_shown {
        broadcast::broadcast_including_self(world, player, &packet);
    } else {
        send_to_player(world, player, packet);
    }
}

/// Takes HP from the fish, or gives it some when `damage` is negative.
fn damage_fish(world: &mut World, player: i32, damage: i32, penalty: i32) {
    let Some(combat) = combat_mut(world, player) else {
        return;
    };
    combat.cur_hp = (combat.cur_hp - damage).max(0);
    let packet = sp::ex_fishing_hp_regen(
        player,
        combat.secs_left,
        combat.cur_hp,
        combat.mode,
        combat.good_use,
        combat.anim,
        penalty,
        combat.deceptive_mode,
    );
    combat.anim = 0;
    let is_worn_out = combat.cur_hp == 0;
    let gets_away = combat.cur_hp > combat.escape_hp();
    broadcast::broadcast_including_self(world, player, &packet);
    if is_worn_out {
        pull_out_catch(world, player);
    } else if gets_away {
        let reason = sm_ids::YOUR_BAIT_WAS_STOLEN_BY_THAT_FISH;
        send_sm_bare_to_player(world, player, reason);
        stop_fishing(world, player);
    }
}

/// Which fishing skill the player used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FishingMove {
    Pumping,
    Reeling,
}

/// What one move does to the fish.
struct FishingBlow {
    /// The HP the fish regains when the move was the wrong one.
    healing: i32,
    damage: i32,
    /// The damage lost because the skill is too far above the mastery.
    penalty: i32,
}

/// Pumping works on a resting fish, reeling on a fighting one.
fn use_move(world: &mut World, player: i32, kind: FishingMove, blow: &FishingBlow) {
    let is_resisted = world.roll(100) < RESIST_PERCENT;
    let Some(combat) = combat_mut(world, player) else {
        return;
    };
    combat.anim = match kind {
        FishingMove::Pumping => 1,
        FishingMove::Reeling => 2,
    };
    if is_resisted {
        combat.good_use = 0;
        let message = sm_ids::THE_FISH_HAS_RESISTED_YOUR_ATTEMPT_TO_BRING_IT_IN;
        send_sm_bare_to_player(world, player, message);
        damage_fish(world, player, 0, blow.penalty);
        return;
    }
    let is_right_move = combat.is_fighting() == (kind == FishingMove::Reeling);
    combat.good_use = if is_right_move { 1 } else { 2 };
    let (success, success_with_penalty, failure) = match kind {
        FishingMove::Pumping => (
            sm_ids::YOUR_PUMPING_IS_SUCCESSFUL_CAUSING_S1_DAMAGE,
            sm_ids::YOUR_PUMPING_WAS_SUCCESSFUL_MASTERY_PENALTY_S1,
            sm_ids::YOU_FAILED_TO_DO_ANYTHING_WITH_THE_FISH_AND_IT_REGAINS_S1_HP,
        ),
        FishingMove::Reeling => (
            sm_ids::YOU_REEL_THAT_FISH_IN_CLOSER_AND_CAUSE_S1_DAMAGE,
            sm_ids::YOUR_REELING_WAS_SUCCESSFUL_MASTERY_PENALTY_S1,
            sm_ids::YOU_FAILED_TO_REEL_THAT_FISH_IN_FURTHER_AND_IT_REGAINS_S1_HP,
        ),
    };
    if !is_right_move {
        send_sm_to_player(world, player, failure, &[SmParam::Int(blow.healing)]);
        damage_fish(world, player, -blow.healing, blow.penalty);
        return;
    }
    if blow.penalty > 0 {
        send_sm_bare_to_player(
            world,
            player,
            sm_ids::DUE_TO_YOUR_REELING_AND_OR_PUMPING_SKILL_BEING_THREE_OR_MORE_LEVELS_HIGHER_THAN_YOUR_FISHING_SKILL_A_50_DAMAGE_PENALTY_WILL_BE_APPLIED,
        );
    }
    send_sm_to_player(world, player, success, &[SmParam::Int(blow.damage)]);
    if blow.penalty > 0 {
        let penalty = SmParam::Int(blow.penalty);
        send_sm_to_player(world, player, success_with_penalty, &[penalty]);
    }
    damage_fish(world, player, blow.damage, blow.penalty);
}

/// The effect of the Pumping and Reeling skills.
pub(crate) fn apply_fishing_move(
    world: &mut World,
    player: i32,
    kind: FishingMove,
    power: f64,
    move_level: i32,
) {
    if !super::in_fish_combat(world, player) {
        let message = match kind {
            FishingMove::Pumping => {
                sm_ids::YOU_MAY_ONLY_USE_THE_PUMPING_SKILL_WHILE_YOU_ARE_FISHING
            }
            FishingMove::Reeling => {
                sm_ids::YOU_MAY_ONLY_USE_THE_REELING_SKILL_WHILE_YOU_ARE_FISHING
            }
        };
        send_sm_bare_to_player(world, player, message);
        send_to_player(world, player, sp::action_failed());
        return;
    }
    let weapon = world
        .objects
        .get_component::<Inventory>(&player)
        .map_or(0, |inv| inv.paperdoll_item_id(PaperdollSlot::RHand));
    let Some(rod_damage) = world
        .data
        .interlude_fishing
        .rod(weapon)
        .map(|rod| rod.damage)
    else {
        return;
    };
    let is_charged = world
        .objects
        .get_component_mut::<Player>(&player)
        .is_some_and(|p| {
            let is_charged = p.is_charged_shot(ShotType::FishSoulshots);
            p.uncharge_shot(ShotType::FishSoulshots);
            is_charged
        });
    let shot_factor = if is_charged { 2.0 } else { 1.0 };
    let blow = fishing_blow(world, player, rod_damage * shot_factor, power, move_level);
    use_move(world, player, kind, &blow);
}

fn fishing_blow(
    world: &World,
    player: i32,
    rod_damage: f64,
    power: f64,
    move_level: i32,
) -> FishingBlow {
    let (healing, penalty) = if let Some(potion_level) = super::potion_mastery_level(world, player)
    {
        let potion_index = (potion_level / 3) as usize;
        let lowered_power =
            POTION_MASTERY_POWERS[potion_index.min(POTION_MASTERY_POWERS.len() - 1)];
        ((rod_damage * lowered_power * 2.0) as i32, 0)
    } else {
        let mastery_power = world
            .objects
            .get_component::<StatModifiers>(&player)
            .map_or(0.0, |modifiers| {
                crate::model::stat_finalize::finalize(modifiers, Stat::FishingExpertise, 0.0)
            });
        let healing = (rod_damage * (mastery_power + power)) as i32;
        let levels_above = move_level - super::mastery_level_of(world, player);
        let penalized_levels = (levels_above - LEVELS_ABOVE_MASTERY_WITH_PENALTY + 1).max(0);
        let penalty_share = (f64::from(penalized_levels) * PENALTY_PER_LEVEL).min(1.0);
        (healing, (f64::from(healing) * penalty_share) as i32)
    };
    let is_rod_above_grade = world
        .objects
        .get_component::<ExpertisePenalty>(&player)
        .is_some_and(|grade_penalty| grade_penalty.weapon > 0);
    let damage = (healing - penalty) / if is_rod_above_grade { 2 } else { 1 };
    FishingBlow {
        healing,
        damage,
        penalty,
    }
}

/// The fight is won: the player gets the fish or, sometimes, a monster comes out
/// of the water instead. No monster is there for players below level 6.
fn pull_out_catch(world: &mut World, player: i32) {
    let Some((fish, lure_item_id)) = world
        .objects
        .get_component::<FishingSession>(&player)
        .and_then(|session| Some((session.combat.as_ref()?.fish.clone(), session.lure_item_id)))
    else {
        return;
    };
    let level = super::player_level(world, player);
    let monster_npc_id = world
        .data
        .interlude_fishing
        .monster_for_level(level)
        .copied()
        .filter(|monster| world.roll(100) < monster.probability)
        .map(|monster| monster.npc_id);
    if let Some(npc_id) = monster_npc_id {
        let message = sm_ids::YOU_CAUGHT_SOMETHING_SMELLY_AND_SCARY_MAYBE_YOU_SHOULD_THROW_IT_BACK;
        send_sm_bare_to_player(world, player, message);
        spawn_caught_monster(world, player, npc_id);
    } else {
        send_sm_bare_to_player(world, player, sm_ids::YOU_CAUGHT_SOMETHING);
        let catch = [(fish.item_id, 1, 0)];
        crate::game_loop::skills::effects::support::grant_and_notify(world, player, &catch);
        super::championship::new_fish(world, player, lure_item_id, &fish);
    }
    end_fishing(world, player, true);
}

fn spawn_caught_monster(world: &mut World, player: i32, npc_id: i32) {
    let Some(at) = maybe_position(world, player) else {
        return;
    };
    let npc = crate::game_loop::npc::spawn_npc_at(world, npc_id, at.x, at.y, at.z, at.heading);
    if let Some(npc) = npc {
        world.objects.add_components(&npc, CaughtBy(player));
    }
}
