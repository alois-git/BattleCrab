//! Area skills in a siege follow the same friend rule as melee: the side a
//! player is registered on, not the ground they stand on.

use super::*;
use crate::game_loop::skills::affect::passes_affect_object;

const CASTER: i32 = 7101;
const TARGET: i32 = 7102;
const CASTLE_ID: i32 = 3;
const ATTACKER_SIDE: u8 = 1;
const DEFENDER_SIDE: u8 = 2;

fn siege_world(caster_side: u8, target_side: u8) -> World {
    battlefield_world(caster_side, target_side, true)
}

fn battlefield_world(caster_side: u8, target_side: u8, siege_is_running: bool) -> World {
    let (mut world, ..) = test_world();
    insert_siege_zone(&mut world, CASTLE_ID, 0, 1000, 0, 1000);
    world.castles = vec![castle_row(CASTLE_ID, "Giran")];
    let mut siege = model::siege::Siege::new(CASTLE_ID);
    siege.in_progress = siege_is_running;
    world.sieges.insert(CASTLE_ID, siege);
    for (client_id, object_id, side) in [(1, CASTER, caster_side), (2, TARGET, target_side)] {
        let _rx = ingame_player(&mut world, client_id, object_id, 500, 500, 0);
        let player = world
            .objects
            .get_component_mut::<Player>(&object_id)
            .unwrap();
        player.siege_state = side;
        player.siege_side = if side == 0 { 0 } else { CASTLE_ID };
    }
    refresh_zone_masks(&mut world);
    world
}

fn area_skill_hits(world: &World) -> bool {
    passes_affect_object(world, CASTER, TARGET, AffectObject::NotFriend)
}

#[test]
fn an_area_skill_hits_the_other_side() {
    assert!(area_skill_hits(&siege_world(ATTACKER_SIDE, DEFENDER_SIDE)));
    assert!(area_skill_hits(&siege_world(DEFENDER_SIDE, ATTACKER_SIDE)));
}

#[test]
fn an_area_skill_spares_the_same_side() {
    assert!(!area_skill_hits(&siege_world(DEFENDER_SIDE, DEFENDER_SIDE)));
    assert!(!area_skill_hits(&siege_world(ATTACKER_SIDE, ATTACKER_SIDE)));
}

/// After the first mid victory, attackers are enemies while the castle has an
/// owner, and friends again only when it has none.
#[test]
fn attackers_become_enemies_after_the_first_mid_victory() {
    let mut world = siege_world(ATTACKER_SIDE, ATTACKER_SIDE);
    world.castles[0].first_mid_victory = true;
    assert!(!area_skill_hits(&world), "the castle has no owner");
    let _owner_rx = ingame_player(&mut world, 3, 100, 5000, 5000, 0);
    own_castle(&mut world, CASTLE_ID);
    world.castles[0].first_mid_victory = true;
    assert!(area_skill_hits(&world), "the castle has an owner");
}

/// A bystander who is not registered is nobody's friend on the battlefield.
#[test]
fn an_area_skill_hits_an_unregistered_player_on_the_battlefield() {
    assert!(area_skill_hits(&siege_world(ATTACKER_SIDE, 0)));
}

/// Without a running siege the same two players are neutral strangers.
#[test]
fn an_idle_siege_zone_changes_nothing() {
    let world = battlefield_world(ATTACKER_SIDE, DEFENDER_SIDE, false);
    assert!(!area_skill_hits(&world));
}

#[test]
fn a_kill_on_the_battlefield_counts_for_both_clans() {
    let counts_after_kill = |target_side: u8| {
        let mut world = siege_world(ATTACKER_SIDE, target_side);
        for (object_id, clan_id) in [(CASTER, 10), (TARGET, 11)] {
            let player = world.objects.get_component_mut::<Player>(&object_id);
            player.unwrap().clan_id = clan_id;
        }
        crate::game_loop::combat::pvp::on_kill_update_pvp_karma(&mut world, CASTER, TARGET);
        world.sieges[&CASTLE_ID].kills_and_deaths.clone()
    };
    let counts = counts_after_kill(DEFENDER_SIDE);
    assert_eq!((counts[&10], counts[&11]), ((1, 0), (0, 1)));
    assert!(counts_after_kill(ATTACKER_SIDE).is_empty());
}
