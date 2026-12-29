//! What a kill drops: one item per group at most, with the chances of the data.

use super::*;

use crate::data::npc_data::{DropGroup, DropHolder, NpcTemplate, default_template};
use crate::game_loop::death::{roll_drops_for_test, roll_spoil_drops_for_test};
use std::collections::HashMap;

const KILLER: i32 = 3001;
const ADENA: i32 = 57;
const KILLS: usize = 40_000;

fn line(item_id: i32, chance: f64) -> DropHolder {
    DropHolder {
        item_id,
        min: 1,
        max: 1,
        chance,
    }
}

fn group(chance: f64, items: Vec<DropHolder>) -> DropGroup {
    DropGroup { chance, items }
}

fn monster(drop_groups: Vec<DropGroup>) -> NpcTemplate {
    let mut template = default_template(90_001);
    template.level = 20;
    template.drop_groups = drop_groups;
    template
}

fn world_with_killer(level: i32) -> World {
    let (mut world, _db_tx, _db_rx, _link_rx) = test_world();
    world.cfg.premium.enabled = false;
    let chr = dummy_char(KILLER, "Killer");
    Player::from_char(&world.data, &chr).spawn_into(&mut world);
    world
        .objects
        .get_component_mut::<Player>(&KILLER)
        .unwrap()
        .level = level;
    world
}

/// The percentage of kills that gave each item.
fn drop_rates(
    kills: usize,
    mut kill: impl FnMut() -> Vec<(i32, i64)>,
) -> HashMap<i32, f64> {
    let mut rates = HashMap::new();
    for _ in 0..kills {
        for (item_id, _) in kill() {
            *rates.entry(item_id).or_default() += 100.0 / kills as f64;
        }
    }
    rates
}

fn assert_rate(rates: &HashMap<i32, f64>, item_id: i32, expected: f64) {
    let rate = rates.get(&item_id).copied().unwrap_or(0.0);
    assert!(
        (rate - expected).abs() < 1.5,
        "item {item_id} dropped from {rate:.1} % of the kills, not {expected} %"
    );
}

#[test]
fn a_group_gives_each_item_as_often_as_the_data_says() {
    let mut world = world_with_killer(20);
    let t = monster(vec![group(
        60.0,
        vec![line(1, 50.0), line(2, 30.0), line(3, 20.0)],
    )]);
    let rates = drop_rates(KILLS, || {
        let drops = roll_drops_for_test(&mut world, &t, KILLER);
        assert!(drops.len() <= 1, "one group gave {drops:?}");
        drops
    });
    assert_rate(&rates, 1, 30.0);
    assert_rate(&rates, 2, 18.0);
    assert_rate(&rates, 3, 12.0);
}

#[test]
fn every_group_can_give_an_item_in_the_same_kill() {
    let mut world = world_with_killer(20);
    let t = monster((1..=5).map(|id| group(99.0, vec![line(id, 100.0)])).collect());
    let rates = drop_rates(KILLS, || roll_drops_for_test(&mut world, &t, KILLER));
    for item_id in 1..=5 {
        assert_rate(&rates, item_id, 99.0);
    }
}

#[test]
fn spoil_rolls_every_line_on_its_own() {
    let mut world = world_with_killer(20);
    let mut t = monster(Vec::new());
    t.drop_list_spoil = vec![line(1, 80.0), line(2, 80.0), line(3, 80.0)];
    let rates = drop_rates(KILLS, || roll_spoil_drops_for_test(&mut world, &t, KILLER));
    for item_id in 1..=3 {
        assert_rate(&rates, item_id, 80.0);
    }
}

#[test]
fn a_killer_far_above_the_monster_gets_a_tenth() {
    let mut world = world_with_killer(60);
    let t = monster(vec![
        group(70.0, vec![line(ADENA, 100.0)]),
        group(50.0, vec![line(1, 100.0)]),
    ]);
    let rates = drop_rates(KILLS, || roll_drops_for_test(&mut world, &t, KILLER));
    assert_rate(&rates, ADENA, 7.0);
    assert_rate(&rates, 1, 5.0);
}

#[test]
fn a_raised_chance_rate_counts_for_its_item_only() {
    let mut world = world_with_killer(20);
    world.cfg.rates.drop_chance_by_id = HashMap::from([(1, 3.0)]);
    let t = monster(vec![group(50.0, vec![line(1, 20.0), line(2, 80.0)])]);
    let rates = drop_rates(KILLS, || roll_drops_for_test(&mut world, &t, KILLER));
    assert_rate(&rates, 1, 30.0);
    assert_rate(&rates, 2, 40.0);
}

/// The values of aCis, where C4 gives 714843 XP and other groups.
#[test]
fn greyclaw_kutus_has_the_xp_and_the_drops_of_acis() {
    let npcs = dist::npcs();
    let kutus = npcs.get(25001).unwrap();
    assert_eq!(kutus.exp.round(), 2_690_117.0);
    let group_chances: Vec<f64> = kutus.drop_groups.iter().map(|g| g.chance).collect();
    assert_eq!(group_chances, [65.1693, 62.3687, 65.421]);
}
