//! Multi-hit melee swings (G20): dual-weapon split hits and the polearm sweep.

use super::*;

use crate::data::item_data::kinds::{CrystalType, EtcItemType, ItemKind, WeaponType};
use crate::data::item_data::template::ItemTemplate;
use crate::model::inventory::Inventory;
use crate::model::stats::Stat;

const ATTACKER: i32 = 2001;
const CID: u32 = 1;
const DUAL_ID: i32 = 8200;
const POLE_ID: i32 = 8201;
const SWORD_ID: i32 = 8202;

fn weapon_template(item_id: i32, name: &str, radius: i32, angle: i32) -> ItemTemplate {
    ItemTemplate {
        trade_flags: Default::default(),
        pre_conditions: Vec::new(),
        is_oly_restricted: false,
        is_event_restricted: false,
        for_npc: false,
        change_weapon_id: 0,
        time: -1,
        duration: -1,
        immediate_effect: false,
        ex_immediate_effect: false,
        default_action: crate::data::item_data::kinds::ActionType::Other,
        item_id,
        name: name.into(),
        kind: ItemKind::Weapon,
        crystal_type: CrystalType::None,
        crystal_count: 0,
        attack_radius: radius,
        attack_angle: angle,
        mp_consume: 0,
        reduced_mp_consume: 0,
        reduced_mp_consume_chance: 0,
        reuse_delay: 0,
        body_part: crate::data::item_data::SLOT_LR_HAND,
        weight: 0,
        is_stackable: false,
        is_infinite: false,
        type1: 0,
        type2: 0,
        is_quest_item: false,
        is_sellable: true,
        is_freightable: false,
        price: 0,
        handler: crate::data::item_data::kinds::ItemHandler::None,
        capsuled_items: Vec::new(),
        extractable_count_min: 0,
        extractable_count_max: 0,
        item_skills: Vec::new(),
        etc_item_type: EtcItemType::Other,
        enchant_enabled: false,
        is_magic_weapon: false,
    }
}

fn melee_world() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, l) = cast_test_world();
    // Real geometry: a polearm reaches 66 with a 120° arc; a sword 40/120.
    world
        .data
        .item_data
        .insert_for_test(weapon_template(DUAL_ID, "Test Duals", 40, 120));
    world
        .data
        .item_data
        .set_weapon_type_for_test(DUAL_ID, WeaponType::Dual);
    world
        .data
        .item_data
        .insert_for_test(weapon_template(POLE_ID, "Test Polearm", 66, 120));
    world
        .data
        .item_data
        .set_weapon_type_for_test(POLE_ID, WeaponType::Pole);
    world
        .data
        .item_data
        .insert_for_test(weapon_template(SWORD_ID, "Test Sword", 40, 120));
    world
        .data
        .item_data
        .set_weapon_type_for_test(SWORD_ID, WeaponType::Sword);
    (world, db, l)
}

fn equip(world: &mut World, item_id: i32) {
    let obj_id = 0x5100_0000 + item_id;
    let World { objects, data, .. } = world;
    let inv = objects
        .get_component_mut::<Inventory>(&ATTACKER)
        .expect("inventory");
    inv.add_item(&data.item_data, obj_id, item_id, 1);
    inv.equip_item(&data.item_data, obj_id);
}

/// Lets a polearm hit this number of targets, main target included.
fn grant_hit_number(world: &mut World, targets: f64) {
    set_add_modifier(world, ATTACKER, Stat::AttackCountMax, targets + 1.0);
}

/// The hits carried by the Attack packet: `(target_id, damage)`, first inline
/// then the additional-hit block.
fn attack_hits(pkts: &[Vec<u8>]) -> Vec<(i32, i32)> {
    let pkt = pkts
        .iter()
        .find(|p| p[0] == server_packets::opcodes::ATTACK)
        .expect("Attack packet");
    let mut r = commons::network::PacketReader::new(&pkt[1..]);
    // CT_0 `Attack`: attacker, then per hit (target, damage, flags byte).
    let _attacker = r.read_i32().unwrap();
    let first_target = r.read_i32().unwrap();
    let first_damage = r.read_i32().unwrap();
    let _flags = r.read_u8().unwrap();
    let (_x, _y, _z) = (
        r.read_i32().unwrap(),
        r.read_i32().unwrap(),
        r.read_i32().unwrap(),
    );
    let extra = r.read_i16().unwrap();
    let mut out = vec![(first_target, first_damage)];
    for _ in 0..extra {
        let t = r.read_i32().unwrap();
        let d = r.read_i32().unwrap();
        let _f = r.read_u8().unwrap();
        out.push((t, d));
    }
    out
}

// ---------------------------------------------------------------------------

/// A **dual** weapon strikes the main target twice, each hit at half damage
/// and **independently rolled** (Java calls `generateHit` twice): pin one
/// crit and one plain hit through the forced-roll tape — under the old
/// shared-roll shape the two damages could never differ.
#[test]
fn dual_weapon_strikes_twice_with_independent_rolls() {
    let (mut world, _db, _l) = melee_world();
    let mut out = ingame_caster(&mut world, CID, ATTACKER, 0, 0);
    equip(&mut world, DUAL_ID);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 40, 0, 0);
    drain(&mut out);

    // Per hit: miss(1000), shield(100)×2, crit(100), random-damage. Hit 1
    // crits (roll 0), hit 2 doesn't (roll 99); everything else identical.
    world.force_rolls([0, 99, 99, 0, 0, 0, 99, 99, 99, 0]);
    combat::do_auto_attack(&mut world, ATTACKER, NPC_OID);
    world.clear_forced_rolls();
    let hits = attack_hits(&drain(&mut out));

    assert_eq!(hits.len(), 2, "a dual swing carries two hits: {hits:?}");
    assert!(
        hits.iter().all(|(t, _)| *t == NPC_OID),
        "both land on the main target"
    );
    assert!(
        hits[0].1 > hits[1].1,
        "hit 1 crit, hit 2 didn't — the rolls are independent: {hits:?}"
    );
    assert!(hits[1].1 > 0, "the plain half still lands");
}

/// A single-handed weapon still swings once.
#[test]
fn single_weapon_strikes_once() {
    let (mut world, _db, _l) = melee_world();
    let mut out = ingame_caster(&mut world, CID, ATTACKER, 0, 0);
    equip(&mut world, SWORD_ID);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 40, 0, 0);
    drain(&mut out);

    combat::do_auto_attack(&mut world, ATTACKER, NPC_OID);
    assert_eq!(attack_hits(&drain(&mut out)).len(), 1);
}

/// Without Polearm Mastery a polearm hits only its target — the sweep is gated
/// on `ATTACK_COUNT_MAX`, not on the weapon type.
#[test]
fn polearm_without_mastery_hits_one_target() {
    let (mut world, _db, _l) = melee_world();
    let mut out = ingame_caster(&mut world, CID, ATTACKER, 0, 0);
    equip(&mut world, POLE_ID);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 40, 0, 0);
    add_test_npc(&mut world, NPC_OID + 1, 20001, "Monster", 5, 50, 0, 0);
    drain(&mut out);

    combat::do_auto_attack(&mut world, ATTACKER, NPC_OID);
    assert_eq!(
        attack_hits(&drain(&mut out)).len(),
        1,
        "no mastery, no sweep"
    );
}

/// **With** mastery the polearm sweeps neighbours inside its radius and arc —
/// the G20 gate line "a polearm hits a line".
#[test]
fn polearm_with_mastery_sweeps_neighbours() {
    let (mut world, _db, _l) = melee_world();
    let mut out = ingame_caster(&mut world, CID, ATTACKER, 0, 0);
    equip(&mut world, POLE_ID);
    grant_hit_number(&mut world, 5.0);

    // Two mobs straight ahead inside the 66 radius, one far outside it.
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 40, 0, 0);
    add_test_npc(&mut world, NPC_OID + 1, 20001, "Monster", 5, 55, 0, 0);
    add_test_npc(&mut world, NPC_OID + 2, 20001, "Monster", 5, 900, 0, 0);
    // Face them (heading 0 = +x).
    world
        .objects
        .get_component_mut::<Position>(&ATTACKER)
        .unwrap()
        .heading = 0;
    drain(&mut out);

    combat::do_auto_attack(&mut world, ATTACKER, NPC_OID);
    let hits = attack_hits(&drain(&mut out));
    let targets: Vec<i32> = hits.iter().map(|(t, _)| *t).collect();

    assert!(targets.contains(&NPC_OID), "the main target is hit");
    assert!(
        targets.contains(&(NPC_OID + 1)),
        "the neighbour in the arc is swept: {targets:?}"
    );
    assert!(
        !targets.contains(&(NPC_OID + 2)),
        "the distant mob is not: {targets:?}"
    );
}

const NEIGHBOUR: i32 = 2002;

/// A polearm swing at a monster, with a player next to it. Returns the swept
/// targets.
fn sweep_beside_player(world: &mut World) -> Vec<i32> {
    let mut out = ingame_caster(world, CID, ATTACKER, 0, 0);
    let _neighbour_rx = ingame_caster(world, CID + 1, NEIGHBOUR, 50, 0);
    equip(world, POLE_ID);
    grant_hit_number(world, 5.0);
    add_test_npc(world, NPC_OID, 20001, "Monster", 5, 40, 0, 0);
    drain(&mut out);
    combat::do_auto_attack(world, ATTACKER, NPC_OID);
    attack_hits(&drain(&mut out))
        .iter()
        .map(|(target, _)| *target)
        .filter(|target| *target != NPC_OID)
        .collect()
}

/// The sweep reaches the players that can be attacked without Ctrl, and
/// hitting one flags the attacker.
#[test]
fn polearm_sweeps_flagged_players_only() {
    let (mut world, _db, _l) = melee_world();
    assert!(sweep_beside_player(&mut world).is_empty(), "a clean player");
    assert!(!is_flagged(&world, ATTACKER));

    let (mut world, _db, _l) = melee_world();
    let mut out = ingame_caster(&mut world, CID, ATTACKER, 0, 0);
    let _neighbour_rx = ingame_caster(&mut world, CID + 1, NEIGHBOUR, 50, 0);
    let _dead_rx = ingame_caster(&mut world, CID + 2, NEIGHBOUR + 1, 50, 0);
    let _friend_rx = ingame_caster(&mut world, CID + 3, NEIGHBOUR + 2, 50, 0);
    for player in [NEIGHBOUR, NEIGHBOUR + 1, NEIGHBOUR + 2] {
        pvp_flag(&mut world, player);
    }
    world
        .objects
        .get_component_mut::<Vitals>(&(NEIGHBOUR + 1))
        .unwrap()
        .dead = true;
    make_party(&mut world, &[ATTACKER, NEIGHBOUR + 2], LootRule::FindersKeepers);
    equip(&mut world, POLE_ID);
    grant_hit_number(&mut world, 5.0);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 40, 0, 0);
    drain(&mut out);
    combat::do_auto_attack(&mut world, ATTACKER, NPC_OID);
    let targets: Vec<i32> = attack_hits(&drain(&mut out)).iter().map(|h| h.0).collect();
    assert_eq!(targets, [NPC_OID, NEIGHBOUR]);
    assert!(is_flagged(&world, ATTACKER));
}

fn is_flagged(world: &World, player: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::components::combat::PvpState>(&player)
        .is_some_and(|state| state.flag > 0)
}

/// The sweep reaches a flagged player's servitor, never the attacker's own,
/// and nobody in a peace zone.
#[test]
fn polearm_sweeps_enemy_servitors_outside_town() {
    // Away from the ids that the world gives to the servitors.
    const MONSTER: i32 = NPC_OID + 500;
    for is_in_town in [false, true] {
        let (mut world, _db, _l) = melee_world();
        let mut out = ingame_caster(&mut world, CID, ATTACKER, 0, 0);
        let _enemy_rx = ingame_caster(&mut world, CID + 1, NEIGHBOUR, 500, 0);
        pvp_flag(&mut world, NEIGHBOUR);
        register_npc_vitals(&mut world, 14799, "Servitor", 20, 400.0, 200.0);
        let summon = |world: &mut World, owner: i32| {
            let servitor =
                crate::game_loop::servitor::summon_servitor(world, owner, 14799, 1, 1200, 0, 0);
            let servitor = servitor.unwrap();
            let position = world.objects.get_component_mut::<Position>(&servitor);
            let position = position.unwrap();
            (position.x, position.y) = (50, 0);
            servitor
        };
        let own = summon(&mut world, ATTACKER);
        let enemy = summon(&mut world, NEIGHBOUR);
        if is_in_town {
            insert_zone(
                &mut world,
                crate::data::zone_data::ZoneKind::Peace,
                45,
                100,
                -50,
                50,
            );
        }
        equip(&mut world, POLE_ID);
        grant_hit_number(&mut world, 5.0);
        add_test_npc(&mut world, MONSTER, 20001, "Monster", 5, 40, 0, 0);
        drain(&mut out);
        combat::do_auto_attack(&mut world, ATTACKER, MONSTER);
        let targets: Vec<i32> = attack_hits(&drain(&mut out)).iter().map(|h| h.0).collect();
        assert!(!targets.contains(&own));
        assert_eq!(targets.contains(&enemy), !is_in_town);
    }
}

/// When the main target is missed, the soulshot goes to the swept target that
/// is hit, and that hit shows the weapon's grade.
#[test]
fn a_swept_hit_that_spends_the_soulshot_shows_the_weapon_grade() {
    let (mut world, _db, _l) = melee_world();
    let mut pole = weapon_template(POLE_ID, "Test Polearm", 66, 120);
    pole.crystal_type = CrystalType::C;
    world.data.item_data.insert_for_test(pole);
    world
        .data
        .item_data
        .set_weapon_type_for_test(POLE_ID, WeaponType::Pole);
    let mut out = ingame_caster(&mut world, CID, ATTACKER, 0, 0);
    equip(&mut world, POLE_ID);
    grant_hit_number(&mut world, 2.0);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 40, 0, 0);
    add_test_npc(&mut world, NPC_OID + 1, 20001, "Monster", 5, 55, 0, 0);
    world
        .objects
        .get_component_mut::<Player>(&ATTACKER)
        .unwrap()
        .charge_shot(crate::model::ShotType::Soulshots);
    drain(&mut out);

    // The main target is missed; the swept one is hit without a crit.
    world.force_rolls([999, 0, 99, 99, 99, 0]);
    combat::do_auto_attack(&mut world, ATTACKER, NPC_OID);
    world.clear_forced_rolls();

    let pkts = drain(&mut out);
    let pkt = pkts
        .iter()
        .find(|p| p[0] == server_packets::opcodes::ATTACK)
        .expect("Attack packet");
    // Opcode and attacker (5), the first hit (target 4, damage 4, flags), the
    // attacker position (12), the count of further hits (2), the second hit.
    let (first_flags, second_flags) = (pkt[13], pkt[36]);
    assert_eq!(first_flags, 0x80, "a miss");
    assert_eq!(second_flags, 0x10 | CrystalType::C.level() as u8);
}

/// The sweep is capped by `ATTACK_COUNT_MAX`, main target included: 2 means two
/// hits, however many neighbours are in reach.
#[test]
fn sweep_is_capped_by_attack_count() {
    let (mut world, _db, _l) = melee_world();
    let mut out = ingame_caster(&mut world, CID, ATTACKER, 0, 0);
    equip(&mut world, POLE_ID);
    grant_hit_number(&mut world, 2.0);

    for i in 0..4 {
        add_test_npc(
            &mut world,
            NPC_OID + i,
            20001,
            "Monster",
            5,
            30 + i * 5,
            0,
            0,
        );
    }
    world
        .objects
        .get_component_mut::<Position>(&ATTACKER)
        .unwrap()
        .heading = 0;
    drain(&mut out);

    combat::do_auto_attack(&mut world, ATTACKER, NPC_OID);
    assert_eq!(
        attack_hits(&drain(&mut out)).len(),
        2,
        "the main target and one more"
    );
}

/// A creature behind the attacker is outside the arc and is not swept up.
#[test]
fn sweep_respects_the_attack_angle() {
    let (mut world, _db, _l) = melee_world();
    let mut out = ingame_caster(&mut world, CID, ATTACKER, 0, 0);
    equip(&mut world, POLE_ID);
    grant_hit_number(&mut world, 5.0);

    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 40, 0, 0); // ahead (+x)
    add_test_npc(&mut world, NPC_OID + 1, 20001, "Monster", 5, -40, 0, 0); // directly behind
    world
        .objects
        .get_component_mut::<Position>(&ATTACKER)
        .unwrap()
        .heading = 0; // facing +x
    drain(&mut out);

    combat::do_auto_attack(&mut world, ATTACKER, NPC_OID);
    let targets: Vec<i32> = attack_hits(&drain(&mut out))
        .iter()
        .map(|(t, _)| *t)
        .collect();
    assert!(
        !targets.contains(&(NPC_OID + 1)),
        "a mob 180° behind is outside the 120° arc: {targets:?}"
    );
}

/// **Focus Attack (317)** is a *trade*: accuracy and crit damage in exchange
/// for giving up the sweep. Its two stat halves landed through the effect
/// registry long before the sweep gate did, so until G34 S4 the toggle was a
/// pure bonus with no cost at all — the thing it exists to trade away was
/// still happening.
#[test]
fn focus_attack_gives_up_the_polearm_sweep() {
    let (mut world, _db, _l) = melee_world();
    let mut out = ingame_caster(&mut world, CID, ATTACKER, 0, 0);
    equip(&mut world, POLE_ID);
    grant_hit_number(&mut world, 5.0);

    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 40, 0, 0);
    add_test_npc(&mut world, NPC_OID + 1, 20001, "Monster", 5, 55, 0, 0);
    world
        .objects
        .get_component_mut::<Position>(&ATTACKER)
        .unwrap()
        .heading = 0;

    // Focus Attack up: `PHYSICAL_POLEARM_TARGET_SINGLE` above 0.
    set_add_modifier(&mut world, ATTACKER, Stat::PhysicalPolearmTargetSingle, 1.0);
    drain(&mut out);

    combat::do_auto_attack(&mut world, ATTACKER, NPC_OID);
    let hits = attack_hits(&drain(&mut out));
    let targets: Vec<i32> = hits.iter().map(|(t, _)| *t).collect();

    assert!(targets.contains(&NPC_OID), "the main target is still hit");
    assert!(
        !targets.contains(&(NPC_OID + 1)),
        "but the neighbour is not swept — that is the whole cost: {targets:?}"
    );
}

/// An angle of 120 degrees reaches 60 degrees to each side.
#[test]
fn the_sweep_is_120_degrees_wide() {
    for (degrees, is_swept) in [(55.0, true), (-55.0, true), (65.0, false), (-65.0, false)] {
        let (mut world, _db, _l) = melee_world();
        let mut out = ingame_caster(&mut world, CID, ATTACKER, 0, 0);
        equip(&mut world, POLE_ID);
        grant_hit_number(&mut world, 5.0);
        add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 40, 0, 0);
        let (y, x) = f64::to_radians(degrees).sin_cos();
        let (x, y) = ((x * 50.0) as i32, (y * 50.0) as i32);
        add_test_npc(&mut world, NPC_OID + 1, 20001, "Monster", 5, x, y, 0);
        drain(&mut out);
        combat::do_auto_attack(&mut world, ATTACKER, NPC_OID);
        let targets = attack_hits(&drain(&mut out)).len();
        assert_eq!(targets == 2, is_swept, "{degrees} degrees");
    }
}

/// A sword never sweeps, even with Polearm Mastery.
#[test]
fn only_a_polearm_sweeps() {
    let (mut world, _db, _l) = melee_world();
    let mut out = ingame_caster(&mut world, CID, ATTACKER, 0, 0);
    equip(&mut world, SWORD_ID);
    grant_hit_number(&mut world, 5.0);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 30, 0, 0);
    add_test_npc(&mut world, NPC_OID + 1, 20001, "Monster", 5, 35, 0, 0);
    drain(&mut out);
    combat::do_auto_attack(&mut world, ATTACKER, NPC_OID);
    assert_eq!(attack_hits(&drain(&mut out)).len(), 1);
}

/// Every swept target gets its own hit roll (Java calls `generateHit` again
/// for each one): the main target can be missed while the neighbour is hit.
/// The port used to copy the main target's miss, crit and damage onto every
/// swept target.
#[test]
fn each_swept_target_rolls_its_own_hit() {
    let (mut world, _db, _l) = melee_world();
    let mut out = ingame_caster(&mut world, CID, ATTACKER, 0, 0);
    equip(&mut world, POLE_ID);
    grant_hit_number(&mut world, 2.0);

    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 40, 0, 0);
    add_test_npc(&mut world, NPC_OID + 1, 20001, "Monster", 5, 55, 0, 0);
    world
        .objects
        .get_component_mut::<Position>(&ATTACKER)
        .unwrap()
        .heading = 0;
    drain(&mut out);

    // Main target: miss roll 999 (a miss, nothing else rolled). Swept
    // target: miss roll 0 (a hit), then crit and damage rolls.
    world.force_rolls([999, 0, 999, 0, 0, 0]);
    combat::do_auto_attack(&mut world, ATTACKER, NPC_OID);
    world.clear_forced_rolls();
    let hits = attack_hits(&drain(&mut out));

    let damage_on = |target: i32| hits.iter().find(|(t, _)| *t == target).map(|(_, d)| *d);
    assert_eq!(
        damage_on(NPC_OID),
        Some(0),
        "the main target is missed: {hits:?}"
    );
    assert!(
        damage_on(NPC_OID + 1).is_some_and(|d| d > 0),
        "the swept neighbour is hit by its own roll: {hits:?}"
    );
}
