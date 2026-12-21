//! `TamedBeast`: what the companion of the beast farm does for its owner.

use super::grand_boss_fixtures::{cast_of, set_hp_ratio};
use super::*;

use crate::game_loop::servitor::tamed_beast;
use crate::game_loop::skills::abnormal::has_buff;
use crate::model::components::skills::Reuses;
use crate::model::components::space::Position;

const FIGHTERS_BEAST: i32 = 16017;
const MAGES_BEAST: i32 = 16018;
const GOLDEN_SPICE: i32 = 6643;
const CRYSTAL_SPICE: i32 = 6644;
const BUFFS: [i32; 5] = [5186, 5187, 5188, 5189, 5191];
const WIND_SHACKLE: i32 = 5196;
const HEX: i32 = 5197;
const GREATER_HEAL: i32 = 5195;
const RECHARGE: i32 = 5200;

const OWNER: i32 = 5001;
const ENEMY: i32 = NPC_OID + 900;
const TICKS_PER_MINUTE: u64 = 600;

fn world_with_beast(beast_id: i32) -> (World, i32, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, _db, _link) = quest_test_world();
    world.data.npc_data = dist::npcs_owned();
    world.data.skill_data = dist::skills_owned();
    add_quest_items(
        &mut world,
        &[
            (GOLDEN_SPICE, "Golden Spice", false),
            (CRYSTAL_SPICE, "Crystal Spice", false),
        ],
    );
    let rx = ingame_player(&mut world, 1, OWNER, 0, 0, 0);
    add_test_npc(&mut world, ENEMY, 21460, "Monster", 40, 200, 0, 0);
    let place = Position {
        x: 50,
        y: 0,
        z: 0,
        heading: 0,
    };
    let beast = tamed_beast::spawn(&mut world, beast_id, OWNER, place, GOLDEN_SPICE).unwrap();
    (world, beast, rx)
}

fn give_spice(world: &mut World, item_id: i32, count: i64) {
    crate::game_loop::character::inventory::give_item_with_earned_message(
        world, 1, OWNER, item_id, count,
    );
}

fn attack_owner(world: &mut World) {
    tamed_beast::on_owner_attacked(world, OWNER, ENEMY);
}

fn stop_cast(world: &mut World, beast: i32) {
    world.objects.remove_component::<Casting>(&beast);
}

#[test]
fn a_beast_eats_its_own_spice_and_stays_for_half_an_hour() {
    let (mut world, _beast, _rx) = world_with_beast(FIGHTERS_BEAST);
    give_spice(&mut world, GOLDEN_SPICE, 100);
    give_spice(&mut world, CRYSTAL_SPICE, 100);

    advance_ticks(&mut world, 30 * TICKS_PER_MINUTE - 10);
    assert_eq!(npc_count(&mut world, FIGHTERS_BEAST), 1);
    assert_eq!(item_count(&world, OWNER, GOLDEN_SPICE), 100 - 29);
    assert_eq!(item_count(&world, OWNER, CRYSTAL_SPICE), 100);

    advance_ticks(&mut world, 11);
    assert_eq!(npc_count(&mut world, FIGHTERS_BEAST), 0);
}

#[test]
fn a_beast_without_spice_leaves_after_six_minutes() {
    let (mut world, _beast, _rx) = world_with_beast(FIGHTERS_BEAST);
    give_spice(&mut world, CRYSTAL_SPICE, 100);
    advance_ticks(&mut world, 6 * TICKS_PER_MINUTE - 10);
    assert_eq!(npc_count(&mut world, FIGHTERS_BEAST), 1);
    advance_ticks(&mut world, 11);
    assert_eq!(npc_count(&mut world, FIGHTERS_BEAST), 0);
}

#[test]
fn a_beast_buffs_its_owner() {
    let (mut world, _beast, _rx) = world_with_beast(FIGHTERS_BEAST);
    advance_ticks(&mut world, 3 * TICKS_PER_MINUTE);
    let active_count = BUFFS
        .iter()
        .filter(|&&buff| has_buff(&world, OWNER, buff))
        .count();
    assert!(active_count >= 1, "{active_count} buffs");
}

#[test]
fn a_beast_weakens_the_enemy_of_a_healthy_owner() {
    let (mut world, beast, _rx) = world_with_beast(FIGHTERS_BEAST);
    set_hp_ratio(&mut world, OWNER, 1.0);
    world.force_rolls([1, 1]);
    attack_owner(&mut world);
    assert_eq!(cast_of(&world, beast), None, "two of three times it waits");

    world.force_rolls([0, 0]);
    attack_owner(&mut world);
    world.clear_forced_rolls();
    let (skill, target) = cast_of(&world, beast).expect("a debuff");
    assert!([WIND_SHACKLE, HEX].contains(&skill));
    assert_eq!(target, ENEMY);
}

#[test]
fn a_beast_heals_or_recharges_a_badly_wounded_owner() {
    for (beast_id, help) in [(FIGHTERS_BEAST, GREATER_HEAL), (MAGES_BEAST, RECHARGE)] {
        let (mut world, beast, _rx) = world_with_beast(beast_id);
        let help_at = |world: &mut World, hp_ratio: f64, roll: i32| {
            stop_cast(world, beast);
            world.objects.remove_component::<Reuses>(&beast);
            set_hp_ratio(world, OWNER, hp_ratio);
            world.force_roll(roll);
            attack_owner(world);
            world.clear_forced_rolls();
            cast_of(world, beast)
        };
        assert_eq!(help_at(&mut world, 0.6, 0), None);
        assert_eq!(help_at(&mut world, 0.4, 1), None);
        assert_eq!(help_at(&mut world, 0.4, 0), Some((help, OWNER)));
        assert_eq!(help_at(&mut world, 0.2, 1), Some((help, OWNER)));
    }
}

#[test]
fn a_hit_on_the_owner_alerts_the_beast() {
    let (mut world, beast, _rx) = world_with_beast(FIGHTERS_BEAST);
    set_hp_ratio(&mut world, OWNER, 1.0);
    for _ in 0..100 {
        crate::game_loop::combat::apply_attack_damage(&mut world, ENEMY, OWNER, 0.1, false, None);
    }
    assert!(cast_of(&world, beast).is_some());
}
