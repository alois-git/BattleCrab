//! The fishing mini-game: CT_0 `mechanics/fishing/Fishing` (the fish's HP,
//! its resting/fighting mode, the deceptive mode of upper-grade fish) and the
//! `Pumping` / `Reeling` skill effects that fight it.

use bevy_ecs::component::Component;

use super::{FISHING_EXPERTISE_SKILL_ID, FishingSession, end_fishing, skill_level};
use crate::game_loop::helpers::{send_sm_bare_to_player, send_sm_to_player, send_to_player};
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::model::components::stats::StatModifiers;
use crate::model::inventory::{Inventory, PaperdollSlot};
use crate::model::stats::Stat;
use crate::model::{Player, ShotType};
use crate::network::server_packets::{self as sp, SmParam, sm_ids};
use crate::scheduler::{ScheduledTask, ms_to_ticks};
use crate::world::World;

/// Pumping, the skill that hurts a resting fish (mode 0).
pub(crate) const PUMPING_SKILL_ID: i32 = 1313;
/// The mini-game ticks once a second.
const COMBAT_TICK_MS: u64 = 1000;

/// The live mini-game (`Player._fishCombat`).
#[derive(Debug, Clone)]
pub(crate) struct FishCombat {
    pub seq: u64,
    pub time: i32,
    pub stop: i32,
    pub good_use: u8,
    pub anim: u8,
    /// 0: the fish rests (pump it), 1: it fights and regains HP (reel it).
    pub mode: u8,
    /// 1 swaps which skill works, without showing it.
    pub deceptive_mode: u8,
    pub fish_item_id: i32,
    pub max_hp: i32,
    pub cur_hp: i32,
    pub regen_hp: f64,
    pub is_upper_grade: bool,
    pub lure_id: i32,
}

/// The fishing monster pulled out of the water, with the fisher it was
/// pulled out by (`monster.setTarget(fisher)`); `WarriorFishingBlock` reads it.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct CaughtBy(pub i32);

/// Java `Player.startFishCombat(isNoob, isUpperGrade)` and the `Fishing`
/// constructor: every night lure fights like an upper-grade catch.
pub(crate) fn start_fish_combat(world: &mut World, player: i32, is_noob: bool, upper: bool) {
    let Some((fish, lure_id)) = world
        .objects
        .get_component::<FishingSession>(&player)
        .map(|s| (s.fish.clone(), s.lure_item_id))
    else {
        return;
    };
    let is_upper_grade = upper || super::is_night_lure(lure_id);
    let (deceptive_mode, lure_type) = if is_upper_grade {
        (u8::from(world.roll(100) >= 90), 2)
    } else {
        (0, if is_noob { 0 } else { 1 })
    };
    let mode = u8::from(world.roll(100) >= 80);
    let seq = world.next_request_seq();
    let combat = FishCombat {
        seq,
        time: fish.combat_duration,
        stop: 0,
        good_use: 0,
        anim: 0,
        mode,
        deceptive_mode,
        fish_item_id: fish.item_id,
        max_hp: fish.fish_hp,
        cur_hp: fish.fish_hp,
        regen_hp: fish.hp_regen,
        is_upper_grade,
        lure_id,
    };
    broadcast::broadcast_including_self(
        world,
        player,
        &sp::ex_fishing_start_combat(
            player,
            combat.time,
            combat.max_hp,
            mode,
            lure_type,
            deceptive_mode,
        ),
    );
    if let Some(session) = world.objects.get_component_mut::<FishingSession>(&player) {
        session.combat = Some(combat);
    }
    send_to_player(world, player, sp::play_music("SF_S_01"));
    send_sm_bare_to_player(world, player, sm_ids::YOU_VE_GOT_A_BITE);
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

/// One second of `Fishing.run`.
pub(crate) fn handle_combat_tick(world: &mut World, player: i32, seq: u64) {
    let Some(c) = combat_mut(world, player).filter(|c| c.seq == seq).cloned() else {
        return;
    };
    world.scheduler.schedule(
        world.tick + ms_to_ticks(COMBAT_TICK_MS),
        ScheduledTask::FishingCombatTick {
            player_object_id: player,
            seq,
        },
    );
    if c.cur_hp >= c.max_hp * 2 {
        send_sm_bare_to_player(world, player, sm_ids::YOUR_BAIT_WAS_STOLEN_BY_THAT_FISH);
        do_die(world, player, false);
    } else if c.time <= 0 {
        send_sm_bare_to_player(
            world,
            player,
            sm_ids::THAT_FISH_IS_MORE_DETERMINED_THAN_YOU_ARE_IT_SPIT_THE_HOOK,
        );
        do_die(world, player, false);
    } else {
        ai_task(world, player);
    }
}

/// Java `Fishing.aiTask`.
fn ai_task(world: &mut World, player: i32) {
    let Some((stop, is_upper_grade)) =
        combat_mut(world, player).map(|c| (c.stop, c.is_upper_grade))
    else {
        return;
    };
    // Java rolls only on the turns it may change mode.
    let mode_roll = (stop == 0).then(|| world.roll(100));
    let deceptive_roll = (stop == 0 && is_upper_grade).then(|| world.roll(100));
    let Some(c) = combat_mut(world, player) else {
        return;
    };
    c.time -= 1;
    if c.mode == 1 {
        c.cur_hp += c.regen_hp as i32;
    }
    if c.stop == 0 {
        c.stop = 1;
        if mode_roll.is_some_and(|r| r >= 70) {
            c.mode = 1 - c.mode;
        }
        if deceptive_roll.is_some_and(|r| r >= 90) {
            c.deceptive_mode = 1 - c.deceptive_mode;
        }
    } else {
        c.stop -= 1;
    }
    let (time, hp, mode, anim, deceptive) = (c.time, c.cur_hp, c.mode, c.anim, c.deceptive_mode);
    let pkt = sp::ex_fishing_hp_regen(player, time, hp, mode, 0, anim, 0, deceptive);
    if anim != 0 {
        broadcast::broadcast_including_self(world, player, &pkt);
    } else {
        send_to_player(world, player, pkt);
    }
}

/// Java `Fishing.changeHp(hp, pen)`.
fn change_hp(world: &mut World, player: i32, hp: i32, pen: i32) {
    let Some(c) = combat_mut(world, player) else {
        return;
    };
    c.cur_hp = (c.cur_hp - hp).max(0);
    let pkt = sp::ex_fishing_hp_regen(
        player,
        c.time,
        c.cur_hp,
        c.mode,
        c.good_use,
        c.anim,
        pen,
        c.deceptive_mode,
    );
    c.anim = 0;
    let outcome = if c.cur_hp > c.max_hp * 2 {
        c.cur_hp = c.max_hp * 2;
        Some(false)
    } else if c.cur_hp == 0 {
        Some(true)
    } else {
        None
    };
    broadcast::broadcast_including_self(world, player, &pkt);
    if let Some(win) = outcome {
        do_die(world, player, win);
    }
}

/// Which fishing skill the player used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FishingMove {
    Pumping,
    Reeling,
}

/// Java `Fishing.usePumping` / `useReeling`: a pump works on a resting
/// fish, a reel on a fighting one, and the deceptive mode swaps the two.
fn use_move(world: &mut World, player: i32, kind: FishingMove, dmg: i32, pen: i32) {
    let resisted = world.roll(100) > 90;
    let Some(c) = combat_mut(world, player) else {
        return;
    };
    c.anim = match kind {
        FishingMove::Pumping => 1,
        FishingMove::Reeling => 2,
    };
    if resisted {
        c.good_use = 0;
        send_sm_bare_to_player(
            world,
            player,
            sm_ids::THE_FISH_HAS_RESISTED_YOUR_ATTEMPT_TO_BRING_IT_IN,
        );
        change_hp(world, player, 0, pen);
        return;
    }
    let wanted_mode = match kind {
        FishingMove::Pumping => 0,
        FishingMove::Reeling => 1,
    };
    let success = (c.mode == wanted_mode) == (c.deceptive_mode == 0);
    c.good_use = if success { 1 } else { 2 };
    let (success_msg, penalty_msg, fail_msg) = match kind {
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
    if success {
        send_sm_to_player(world, player, success_msg, &[SmParam::Int(dmg)]);
        if pen > 0 {
            send_sm_to_player(world, player, penalty_msg, &[SmParam::Int(pen)]);
        }
        change_hp(world, player, dmg, pen);
    } else {
        send_sm_to_player(world, player, fail_msg, &[SmParam::Int(dmg)]);
        change_hp(world, player, -dmg, pen);
    }
}

/// CT_0's `Pumping` / `Reeling` effects: the damage from the rod, Fishing
/// Expertise and the skill power, doubled by a fishing shot, with a 5 %
/// penalty when the skill is three or more levels above Fishing Expertise.
pub(crate) fn apply_fishing_move(
    world: &mut World,
    player: i32,
    kind: FishingMove,
    power: f64,
    skill_level_used: i32,
) {
    if !world.objects.has_component::<Player>(&player) {
        return;
    }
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
    if weapon == 0 {
        return;
    }
    let charged = world
        .objects
        .get_component::<Player>(&player)
        .is_some_and(|p| p.is_charged_shot(ShotType::FishSoulshots));
    let ss = if charged { 2.0 } else { 1.0 };
    // Java dereferences the rod row unchecked (a non-rod weapon would throw);
    // the fishing checks keep a rod in hand, so a missing row just stops here.
    let Some(rod) = world.data.interlude_fishing.rod(weapon).cloned() else {
        return;
    };
    let grade_bonus = f64::from(rod.level) * 0.1;
    let expertise = world
        .objects
        .get_component::<StatModifiers>(&player)
        .map_or(1.0, |m| {
            crate::model::stat_finalize::finalize(m, Stat::FishingExpertise, 1.0)
        });
    let mut dmg = ((rod.damage + expertise + power) * grade_bonus * ss) as i32;
    let mut pen = 0;
    if skill_level(world, player, FISHING_EXPERTISE_SKILL_ID) < skill_level_used - 2 {
        send_sm_bare_to_player(
            world,
            player,
            sm_ids::DUE_TO_YOUR_REELING_AND_OR_PUMPING_SKILL_BEING_THREE_OR_MORE_LEVELS_HIGHER_THAN_YOUR_FISHING_SKILL_A_50_DAMAGE_PENALTY_WILL_BE_APPLIED,
        );
        pen = (f64::from(dmg) * 0.05) as i32;
        dmg -= pen;
    }
    if charged && let Some(p) = world.objects.get_component_mut::<Player>(&player) {
        p.uncharge_shot(ShotType::FishSoulshots);
    }
    use_move(world, player, kind, dmg, pen);
}

/// Java `Fishing.doDie(win)`: a won fight brings in the fish or, sometimes,
/// a fishing monster. Below level 6 no monster row matches and Java hands
/// out nothing at all (kept).
pub(crate) fn do_die(world: &mut World, player: i32, win: bool) {
    let Some(c) = world
        .objects
        .get_component_mut::<FishingSession>(&player)
        .and_then(|s| s.combat.as_mut())
        .map(|c| {
            // `_fishAiTask.cancel`: the stale seq stops the tick.
            c.seq = 0;
            c.clone()
        })
    else {
        return;
    };
    if win {
        let level = super::player_level(world, player);
        if let Some(monster) = world.data.interlude_fishing.monster_for_level(level) {
            if world.roll(100) <= monster.probability {
                send_sm_bare_to_player(
                    world,
                    player,
                    sm_ids::YOU_CAUGHT_SOMETHING_SMELLY_AND_SCARY_MAYBE_YOU_SHOULD_THROW_IT_BACK,
                );
                if let Some(pos) = maybe_position(world, player)
                    && let Some(npc) = crate::game_loop::npc::spawn_npc_at(
                        world,
                        monster.npc_id,
                        pos.x,
                        pos.y,
                        pos.z,
                        pos.heading,
                    )
                {
                    world.objects.add_components(&npc, CaughtBy(player));
                }
            } else {
                send_sm_bare_to_player(world, player, sm_ids::YOU_CAUGHT_SOMETHING);
                crate::game_loop::skills::effects::support::grant_and_notify(
                    world,
                    player,
                    &[(c.fish_item_id, 1, 0)],
                );
                super::championship::new_fish(world, player, c.lure_id);
            }
        }
    }
    end_fishing(world, player, win);
}
