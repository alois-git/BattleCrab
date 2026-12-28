//! Peace zones during a fight: they are checked on every swing, and they
//! protect and stop pets and servitors as well as players.

use super::*;
use crate::data::zone_data::ZoneKind;
use crate::game_loop::servitor::{summon_can_attack, summon_servitor};
use crate::game_loop::skills::affect::passes_affect_object;
use crate::game_loop::space::zones::is_inside_peace_zone;

const ATTACKER: i32 = 7001;
const VICTIM: i32 = 7002;
const SERVITOR_NPC_ID: i32 = 14799;

/// Two players in the open at x 0 and x 30. The town starts at x 1000.
fn town_world() -> (
    World,
    UnboundedReceiver<bytes::Bytes>,
    UnboundedReceiver<bytes::Bytes>,
) {
    let (mut world, ..) = combat_test_world();
    insert_zone(&mut world, ZoneKind::Peace, 1000, 2000, -1000, 1000);
    register_npc_vitals(&mut world, SERVITOR_NPC_ID, "Servitor", 20, 400.0, 200.0);
    let attacker_rx = ingame_caster(&mut world, 1, ATTACKER, 0, 0);
    let victim_rx = ingame_caster(&mut world, 2, VICTIM, 30, 0);
    refresh_zone_masks(&mut world);
    (world, attacker_rx, victim_rx)
}

fn place_at(world: &mut World, object_id: i32, x: i32) {
    let position = world
        .objects
        .get_component_mut::<Position>(&object_id)
        .unwrap();
    (position.x, position.y) = (x, 0);
    refresh_zone_masks(world);
}

fn servitor_for(world: &mut World, owner: i32) -> i32 {
    summon_servitor(world, owner, SERVITOR_NPC_ID, 1, 1200, 0, 0).unwrap()
}

fn has_swung(packets: &[Vec<u8>]) -> bool {
    has_opcode(packets, server_packets::opcodes::ATTACK)
}

/// The victim runs into town during the fight: the next swing does not start.
#[test]
fn entering_town_ends_a_running_attack() {
    let (mut world, mut attacker_rx, _victim_rx) = town_world();
    combat::start_attack_intent(&mut world, 1, ATTACKER, VICTIM);
    assert!(has_swung(&drain(&mut attacker_rx)), "the fight has started");

    place_at(&mut world, ATTACKER, 990);
    place_at(&mut world, VICTIM, 1010);
    combat::do_auto_attack(&mut world, ATTACKER, VICTIM);

    let packets = drain(&mut attacker_rx);
    assert!(!has_swung(&packets), "no swing at a player in town");
    assert!(has_opcode(&packets, server_packets::opcodes::ACTION_FAIL));
    assert!(
        !world.objects.has_component::<Intent>(&ATTACKER),
        "the attack is over, not paused"
    );
}

/// The attacker is the one standing in town.
#[test]
fn a_swing_from_inside_town_is_refused() {
    let (mut world, mut attacker_rx, _victim_rx) = town_world();
    place_at(&mut world, ATTACKER, 1010);
    place_at(&mut world, VICTIM, 990);
    drain(&mut attacker_rx);
    combat::do_auto_attack(&mut world, ATTACKER, VICTIM);
    assert!(!has_swung(&drain(&mut attacker_rx)));
}

/// Monsters are not bound by peace zones.
#[test]
fn a_monster_still_swings_in_town() {
    let (mut world, _attacker_rx, mut victim_rx) = town_world();
    place_at(&mut world, VICTIM, 1010);
    let monster = NPC_OID + 40;
    add_test_npc(&mut world, monster, 20001, "Monster", 5, 1020, 0, 0);
    drain(&mut victim_rx);
    combat::do_auto_attack(&mut world, monster, VICTIM);
    assert!(has_swung(&drain(&mut victim_rx)));
}

/// `allowPeaceAttack` lets a GM attack in town.
#[test]
fn a_gm_with_allow_peace_attack_swings_in_town() {
    let (mut world, ..) = admin_world();
    insert_zone(&mut world, ZoneKind::Peace, -1000, 1000, -1000, 1000);
    let mut gm_rx = ingame_player_access(&mut world, 1, ATTACKER, 100);
    let _victim_rx = ingame_player_access(&mut world, 2, VICTIM, 0);
    refresh_zone_masks(&mut world);
    drain(&mut gm_rx);
    combat::do_auto_attack(&mut world, ATTACKER, VICTIM);
    assert!(has_swung(&drain(&mut gm_rx)));
}

/// A summon's zone is the one it stands in, not its owner's.
#[test]
fn a_summon_has_its_own_peace_zone() {
    let (mut world, ..) = town_world();
    let servitor = servitor_for(&mut world, VICTIM);
    assert!(!is_inside_peace_zone(&world, ATTACKER, servitor));

    place_at(&mut world, servitor, 1010);
    assert!(is_inside_peace_zone(&world, ATTACKER, servitor), "as target");
    assert!(is_inside_peace_zone(&world, servitor, ATTACKER), "as attacker");
    assert!(
        !is_inside_peace_zone(&world, ATTACKER, VICTIM),
        "the owner is still outside"
    );
}

#[test]
fn a_forced_attack_on_a_summon_in_town_is_refused() {
    let (mut world, mut attacker_rx, _victim_rx) = town_world();
    let servitor = servitor_for(&mut world, VICTIM);
    place_at(&mut world, servitor, 1010);
    place_at(&mut world, ATTACKER, 990);
    drain(&mut attacker_rx);

    handle_attack_request(&mut world, 1, &attack_request_body(servitor));

    assert!(!world.objects.has_component::<Intent>(&ATTACKER));
    assert!(has_sm(
        &drain(&mut attacker_rx),
        server_packets::sm_ids::YOU_MAY_NOT_ATTACK_THIS_TARGET_IN_A_PEACEFUL_ZONE
    ));
}

/// The owner orders the attack from outside, but the target is in town.
#[test]
fn a_summon_cannot_be_ordered_to_attack_into_town() {
    let (mut world, mut attacker_rx, _victim_rx) = town_world();
    let servitor = servitor_for(&mut world, ATTACKER);
    place_at(&mut world, VICTIM, 1010);
    drain(&mut attacker_rx);
    assert!(!summon_can_attack(
        &mut world,
        1,
        ATTACKER,
        servitor,
        Some(VICTIM),
        true
    ));
    assert!(has_sm(
        &drain(&mut attacker_rx),
        server_packets::sm_ids::YOU_MAY_NOT_ATTACK_THIS_TARGET_IN_A_PEACEFUL_ZONE
    ));
}

/// A summon already fighting stops when its target reaches town.
#[test]
fn a_summon_stops_swinging_at_a_target_in_town() {
    let (mut world, _attacker_rx, mut victim_rx) = town_world();
    let servitor = servitor_for(&mut world, ATTACKER);
    ai::force_attack_target(&mut world, servitor, VICTIM);
    place_at(&mut world, servitor, 990);
    place_at(&mut world, VICTIM, 1010);
    drain(&mut victim_rx);

    combat::do_auto_attack(&mut world, servitor, VICTIM);

    assert!(!has_swung(&drain(&mut victim_rx)));
    let npc_ai = world.objects.get_component::<NpcAi>(&servitor).unwrap();
    assert_eq!(npc_ai.intention, NpcIntention::Active);
}

/// A flagged owner's servitor standing in town is safe from single-target and
/// area skills.
#[test]
fn hostile_skills_spare_a_summon_in_town() {
    let (mut world, ..) = town_world();
    pvp_flag(&mut world, VICTIM);
    let servitor = servitor_for(&mut world, VICTIM);
    assert!(passes_affect_object(
        &world,
        ATTACKER,
        servitor,
        AffectObject::NotFriend
    ));

    place_at(&mut world, servitor, 1010);
    place_at(&mut world, ATTACKER, 990);
    assert!(!passes_affect_object(
        &world,
        ATTACKER,
        servitor,
        AffectObject::NotFriend
    ));
    let nuke = Skill {
        id: 9970,
        level: 1,
        target_type: TargetType::Target,
        magic_type: 1,
        effect_point: -100,
        cast_range: 900,
        effect_range: 1000,
        ..Default::default()
    };
    assert_eq!(
        finalize_target(&world, ATTACKER, servitor, &nuke),
        Err(server_packets::sm_ids::YOU_MAY_NOT_ATTACK_THIS_TARGET_IN_A_PEACEFUL_ZONE)
    );
}

/// CT_0 keeps a cursed weapon owner and a player of level 20 or less apart
/// everywhere, as if both were in town.
#[test]
fn a_cursed_weapon_owner_and_a_low_level_player_cannot_fight() {
    let (mut world, ..) = town_world();
    world
        .objects
        .get_component_mut::<Player>(&ATTACKER)
        .unwrap()
        .cursed_weapon_equipped_id = 8190;
    set_level(&mut world, VICTIM, 20);
    assert!(is_inside_peace_zone(&world, ATTACKER, VICTIM));
    set_level(&mut world, VICTIM, 21);
    assert!(!is_inside_peace_zone(&world, ATTACKER, VICTIM));
}

/// `AltKarmaPlayerCanBeKilledInPeaceZone`: with it on, town no longer
/// protects a player with karma.
#[test]
fn karma_removes_town_protection_only_with_the_setting() {
    let (mut world, ..) = town_world();
    place_at(&mut world, VICTIM, 1010);
    world
        .objects
        .get_component_mut::<Player>(&VICTIM)
        .unwrap()
        .karma = 100;
    assert!(is_inside_peace_zone(&world, ATTACKER, VICTIM));
    world
        .cfg
        .character
        .alt_karma_player_can_be_killed_in_peace_zone = true;
    assert!(!is_inside_peace_zone(&world, ATTACKER, VICTIM));
}
