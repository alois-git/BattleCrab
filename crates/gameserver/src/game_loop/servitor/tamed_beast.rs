//! `TamedBeast`: the companion won at the beast farm. It follows its owner,
//! buffs, heals or recharges them and weakens their enemies. It eats a spice a
//! minute; without spice it leaves after six minutes. It also leaves when its
//! owner teleports or logs out.
//!
//! Most of this never works in CT_0. Fixed here:
//! - It looks for the spice under the wrong id, and nothing prolongs its stay
//!   when it eats.
//! - Its buffs and heals find no target.
//! - It only weakens an enemy who already has that debuff.

use crate::game_loop::character::inventory;
use crate::game_loop::helpers::{client_for_player, is_dead, player_name};
use crate::game_loop::net::broadcast;
use crate::game_loop::npc::{
    ai, cast, despawn_npc_by_oid, introduce_npc, npc_template, spawn_npc_at,
};
use crate::game_loop::skills::abnormal::has_buff;
use crate::game_loop::skills::skill_by_id;
use crate::game_loop::space::position::maybe_position;
use crate::geo::distance::within_3d;
use crate::model::components::combat::Casting;
use crate::model::components::space::Position;
use crate::model::components::stats::Vitals;
use crate::model::components::summons::{TamedBeast, TamedBeastOf};
use crate::model::npc::Npc;
use crate::model::skill::Skill;
use crate::model::skill::effects::SkillEffect;
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::world::World;

const FOLLOW_CHECK_TICKS: u64 = 10;
const BUFF_CHECK_TICKS: u64 = 5 * 10;
const MEAL_TICKS: u64 = SECS_BETWEEN_MEALS as u64 * 10;
const FOLLOW_DISTANCE: f64 = 100.0;
const MAX_HELP_DISTANCE: f64 = 2000.0;

const SECS_BETWEEN_MEALS: i32 = 60;
const MAX_REMAINING_SECS: i32 = 20 * 60;
const SECS_GAINED_BY_MEAL: i32 = 20;
/// With less than this left, a beast that finds no spice leaves.
const PATIENT_ABOVE_SECS: i32 = 15 * 60;

const EATS: i32 = 2;

/// Any beast the owner already has leaves.
pub(crate) fn spawn(
    world: &mut World,
    npc_id: i32,
    owner: i32,
    place: Position,
    spice: i32,
) -> Option<i32> {
    dismiss_beasts_of(world, owner);
    let beast = spawn_npc_at(world, npc_id, place.x, place.y, place.z, 0)?;
    let title = player_name(world, owner);
    if let Some(npc) = world.objects.get_component_mut::<Npc>(&beast) {
        npc.title_override = title;
    }
    let bond = TamedBeastOf {
        owner,
        spice,
        remaining_secs: MAX_REMAINING_SECS,
    };
    world.objects.add_components(&beast, bond);
    world.objects.add_components(&owner, TamedBeast(beast));
    introduce_npc(world, beast);
    ai::set_running(world, beast);
    schedule_follow(world, beast);
    schedule_meal(world, beast);
    schedule_buff(world, beast);
    Some(beast)
}

fn schedule_follow(world: &mut World, beast_oid: i32) {
    let task = ScheduledTask::TamedBeastFollow { beast_oid };
    world
        .scheduler
        .schedule(world.tick + FOLLOW_CHECK_TICKS, task);
}

fn schedule_meal(world: &mut World, beast_oid: i32) {
    let task = ScheduledTask::TamedBeastMeal { beast_oid };
    world.scheduler.schedule(world.tick + MEAL_TICKS, task);
}

fn schedule_buff(world: &mut World, beast_oid: i32) {
    let task = ScheduledTask::TamedBeastBuff { beast_oid };
    world
        .scheduler
        .schedule(world.tick + BUFF_CHECK_TICKS, task);
}

/// `None` when the beast is dead or gone.
fn living_bond(world: &World, beast: i32) -> Option<TamedBeastOf> {
    let bond = world.objects.get_component::<TamedBeastOf>(&beast)?;
    (!is_dead(world, beast)).then_some(*bond)
}

pub(crate) fn owner_of(world: &World, beast: i32) -> Option<i32> {
    living_bond(world, beast).map(|bond| bond.owner)
}

fn beast_of(world: &World, owner: i32) -> Option<i32> {
    let &TamedBeast(beast) = world.objects.get_component(&owner)?;
    (owner_of(world, beast) == Some(owner)).then_some(beast)
}

pub(crate) fn dismiss_beasts_of(world: &mut World, owner: i32) {
    if let Some(beast) = beast_of(world, owner) {
        despawn_npc_by_oid(world, beast);
    }
    world.objects.remove_component::<TamedBeast>(&owner);
}

pub(crate) fn handle_meal(world: &mut World, beast: i32) {
    let Some(mut bond) = living_bond(world, beast) else {
        return;
    };
    bond.remaining_secs -= SECS_BETWEEN_MEALS;
    let client = client_for_player(world, bond.owner).unwrap_or(0);
    if inventory::take_items(world, client, bond.owner, bond.spice, 1) {
        bond.remaining_secs = (bond.remaining_secs + SECS_GAINED_BY_MEAL).min(MAX_REMAINING_SECS);
        let eats = server_packets::social_action(beast, EATS);
        broadcast::broadcast_from(world, beast, &eats);
    } else if bond.remaining_secs < PATIENT_ABOVE_SECS {
        bond.remaining_secs = 0;
    }
    if bond.remaining_secs <= 0 {
        despawn_npc_by_oid(world, beast);
        return;
    }
    world.objects.add_components(&beast, bond);
    schedule_meal(world, beast);
}

pub(crate) fn handle_buff(world: &mut World, beast: i32) {
    let Some(TamedBeastOf { owner, .. }) = living_bond(world, beast) else {
        return;
    };
    schedule_buff(world, beast);
    if !can_help(world, beast, owner) {
        return;
    }
    let buffs: Vec<Skill> = skills_of(world, beast)
        .into_iter()
        .filter(|skill| skill.is_continuous && !skill.is_debuff)
        .collect();
    let active_count = buffs
        .iter()
        .filter(|buff| has_buff(world, owner, buff.id))
        .count();
    if active_count < buffs.len() * 2 / 3 {
        let buff = &buffs[world.roll(buffs.len() as i32) as usize];
        stop_and_cast(world, beast, owner, buff);
    }
}

/// `onOwnerGotAttacked`: a healthy owner gets their enemy weakened, a badly
/// wounded one gets healed or recharged.
pub(crate) fn on_owner_attacked(world: &mut World, owner: i32, attacker: i32) {
    let Some(beast) = beast_of(world, owner) else {
        return;
    };
    if attacker == owner || !can_help(world, beast, owner) {
        return;
    }
    let Some(hp_ratio) = world
        .objects
        .get_component::<Vitals>(&owner)
        .map(|vitals| vitals.cur_hp / f64::from(vitals.max_hp))
    else {
        return;
    };
    let restore_chance = if hp_ratio < 0.25 { 2 } else { 1 };
    for skill in skills_of(world, beast) {
        if hp_ratio >= 0.8 {
            if skill.is_debuff && world.roll(3) == 0 && !has_buff(world, attacker, skill.id) {
                stop_and_cast(world, beast, attacker, &skill);
            }
        } else if hp_ratio < 0.5 && restores(&skill) && world.roll(5) < restore_chance {
            stop_and_cast(world, beast, owner, &skill);
        }
    }
}

fn can_help(world: &World, beast: i32, owner: i32) -> bool {
    !is_dead(world, owner)
        && !world.objects.has_component::<Casting>(&beast)
        && within_3d(world, beast, owner, MAX_HELP_DISTANCE)
}

fn skills_of(world: &World, beast: i32) -> Vec<Skill> {
    let Some(template) = npc_template(world, beast) else {
        return Vec::new();
    };
    let skills = template.skill_list.iter();
    skills
        .filter_map(|&(id, level)| skill_by_id(world, id, level))
        .collect()
}

fn restores(skill: &Skill) -> bool {
    skill.effects.iter().any(|effect| {
        matches!(
            effect,
            SkillEffect::Heal { .. }
                | SkillEffect::ManaHealByLevel { .. }
                | SkillEffect::ManaHealPercent { .. }
        )
    })
}

fn stop_and_cast(world: &mut World, beast: i32, target: i32, skill: &Skill) {
    ai::stop_npc(world, beast);
    cast::do_cast(world, beast, Some(target), skill.id, skill.level);
}

pub(crate) fn handle_follow(world: &mut World, beast: i32) {
    let Some(TamedBeastOf { owner, .. }) = living_bond(world, beast) else {
        return;
    };
    let (Some(owner_place), Some(place)) =
        (maybe_position(world, owner), maybe_position(world, beast))
    else {
        despawn_npc_by_oid(world, beast);
        return;
    };
    let is_casting = world.objects.has_component::<Casting>(&beast);
    if !is_casting && place.distance_2d(&owner_place) > FOLLOW_DISTANCE {
        ai::move_npc_to(world, beast, owner_place.x, owner_place.y, owner_place.z);
    }
    schedule_follow(world, beast);
}
