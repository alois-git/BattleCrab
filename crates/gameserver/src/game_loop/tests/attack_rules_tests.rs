//! Normal attacks with the rules of the official C4 server, driven with the
//! real monsters, weapons and shields.

use super::*;

use crate::game_loop::npc::spawn_npc_at;
use crate::model::components::combat::{AttackState, RangedReload, ShotsUsedInLife};
use crate::model::components::space::Collision;
use crate::model::components::stats::Speeds;
use crate::model::door::Door;
use crate::model::stats::{BaseStat, Stat};
use crate::scheduler::ms_to_ticks;

const PLAYER: i32 = 8201;
const CID: u32 = 1;

/// Level 8, bow, reuse of 1500.
const ORC_ARCHER: i32 = 20006;
/// Lands its blow after 0.39 of the swing.
const WOLF: i32 = 20120;
/// Level 12, a shield with a defence of 33 and a rate of 20.
const SKELETON_WITH_SHIELD: i32 = 20099;
/// Two swords, lands the last blow after 0.5 of the swing.
const DOLL_BLADER: i32 = 29023;
/// Raid boss, level 23, DEX 73, accuracy +4.75, evasion -18.
const GREYCLAW_KUTUS: i32 = 25001;

const SHORT_SWORD: i32 = 1;
const CLUB: i32 = 4;
const BOW: i32 = 14;
const SHORT_SPEAR: i32 = 15;
const WOODEN_ARROW: i32 = 17;
const ROUND_SHIELD: i32 = 102;
/// Crimson Sword*Elven Long Sword.
const DUALS: i32 = 2554;

const MISSED: u8 = 0x80;
const BLOCKED: u8 = 0x40;
const CRITICAL: u8 = 0x20;
const SOULSHOT: u8 = 0x10;

fn real_world() -> (World, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, _db, _link) = combat_test_world();
    world.data.item_data = dist::items_owned();
    world.data.skill_data = dist::skills_owned();
    world.data.npc_data = dist::npcs_owned();
    world.data.stat_bonus = dist::game_data().stat_bonus.clone();
    let rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    make_sturdy(&mut world, PLAYER);
    (world, rx)
}

fn make_sturdy(world: &mut World, oid: i32) {
    let vitals = world.objects.get_component_mut::<Vitals>(&oid).unwrap();
    vitals.max_hp = 1_000_000;
    vitals.cur_hp = 1_000_000.0;
}

/// Puts a weapon or shield straight on, so the P. Atk. stays the same.
fn wield(world: &mut World, item_id: i32) {
    let oid = 9_000_000 + item_id;
    let World { objects, data, .. } = world;
    let inv = objects.get_component_mut::<Inventory>(&PLAYER).unwrap();
    inv.add_item(&data.item_data, oid, item_id, 1);
    inv.equip_item(&data.item_data, oid);
}

fn spawn(world: &mut World, npc_id: i32, x: i32) -> i32 {
    let oid = spawn_npc_at(world, npc_id, x, 0, 0, 0).unwrap();
    make_sturdy(world, oid);
    oid
}

fn set_heading(world: &mut World, oid: i32, heading: i32) {
    world
        .objects
        .get_component_mut::<Position>(&oid)
        .unwrap()
        .heading = heading;
}

const WEST: i32 = 32768;

/// The damage and the flags of the first hit of the swing that was just sent.
fn first_hit(rx: &mut UnboundedReceiver<bytes::Bytes>) -> (i32, u8) {
    let packets = drain(rx);
    let packet = packets
        .iter()
        .find(|p| p[0] == server_packets::opcodes::ATTACK)
        .expect("a swing");
    (
        i32::from_le_bytes(packet[9..13].try_into().unwrap()),
        packet[13],
    )
}

/// A swing that cannot miss. It is not critical unless the attacker's critical
/// rate is above 0.
fn swing_and_hit(world: &mut World, attacker: i32, target: i32) {
    world.force_rolls([0; 12]);
    combat::do_auto_attack(world, attacker, target);
    world.clear_forced_rolls();
}

fn swing_ms(world: &World, attacker: i32) -> i32 {
    500_000 / pcs(world, attacker).p_atk_spd
}

/// The ticks after the swing at which the target loses HP.
fn landing_ticks(world: &mut World, target: i32, ticks: u64) -> Vec<u64> {
    let mut landed = Vec::new();
    for tick in 1..=ticks {
        let hp_before = hp_of(world, target);
        advance_ticks(world, 1);
        if hp_of(world, target) < hp_before {
            landed.push(tick);
        }
    }
    landed
}

fn is_soulshot_charged(world: &World) -> bool {
    world
        .objects
        .get_component::<Player>(&PLAYER)
        .unwrap()
        .is_charged_shot(crate::model::ShotType::Soulshots)
}

fn charge_soulshot(world: &mut World) {
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .charge_shot(crate::model::ShotType::Soulshots);
}

/// `√73 · 6 + 23` is 74.3 for both. The template adds to the accuracy only.
#[test]
fn a_raid_boss_has_the_evasion_of_its_level_and_dex() {
    let (mut world, _rx) = real_world();
    let boss = spawn(&mut world, GREYCLAW_KUTUS, 500);
    let stats = pcs(&world, boss);
    assert_eq!((stats.accuracy, stats.evasion), (79, 74));
}

/// A hit on the Tanor Silenos Chieftain loads a soulshot with a chance of 10 %.
/// Its next blow that lands spends it.
#[test]
fn a_hit_may_load_the_soulshot_of_a_monster() {
    const TANOR_SILENOS_CHIEFTAIN: i32 = 20941;
    use crate::game_loop::skills::shots::is_shot_charged;
    use crate::model::ShotType::Soulshots;
    let (mut world, _rx) = real_world();
    let monster = spawn(&mut world, TANOR_SILENOS_CHIEFTAIN, 40);
    make_sturdy(&mut world, monster);
    let shot_after_roll = |world: &mut World, roll: i32| {
        world.clear_forced_rolls();
        world.force_roll(roll);
        crate::game_loop::npc::shots::load_shots_after_a_hit(world, monster);
        world.clear_forced_rolls();
        is_shot_charged(world, monster, Soulshots)
    };
    assert!(!shot_after_roll(&mut world, 10));
    assert!(shot_after_roll(&mut world, 9));

    combat::npc_receive_damage(&mut world, monster, PLAYER, 1.0, true);
    for _ in 0..200 {
        advance_world(&mut world, 1);
        if !is_shot_charged(&world, monster, Soulshots) {
            return;
        }
        // Only the shot loaded above counts.
        world.objects.remove_component::<ShotsUsedInLife>(&monster);
        world.objects.add_components(
            &monster,
            ShotsUsedInLife {
                soulshots: 1_000,
                spiritshots: 1_000,
            },
        );
    }
    panic!("the soulshot was never spent");
}

#[test]
fn monsters_and_raid_bosses_get_faster_with_dex_and_wit() {
    let (mut world, _rx) = real_world();
    for npc_id in [WOLF, GREYCLAW_KUTUS] {
        let oid = spawn(&mut world, npc_id, 500);
        let template = world.data.npc_data.get(npc_id).unwrap();
        let bonus = &world.data.stat_bonus;
        let dex_bonus = bonus.bonus(BaseStat::Dex, template.base_dex);
        let wit_bonus = bonus.bonus(BaseStat::Wit, template.base_wit);
        assert!(dex_bonus > 1.0);
        let speeds = world.objects.get_component::<Speeds>(&oid).unwrap();
        assert!((speeds.run_spd - template.base_run_spd * dex_bonus).abs() < 0.01);
        assert!((speeds.walk_spd - template.base_walk_spd * dex_bonus).abs() < 0.01);
        let cast_speed = f64::from(template.base_m_atk_spd) * wit_bonus;
        let actual_cast_speed = f64::from(pcs(&world, oid).m_atk_spd);
        if npc_id == WOLF {
            assert!((actual_cast_speed - cast_speed).abs() <= 1.0);
        } else {
            // WIT 70 is a bonus of 11.47, far above the limit of `MaxMAtkSpeed`.
            assert!(cast_speed > 3000.0);
            assert_eq!(actual_cast_speed, 1999.0);
        }
    }
}

#[test]
fn a_monster_lands_its_blow_at_the_time_of_its_template() {
    let (mut world, _rx) = real_world();
    let wolf = spawn(&mut world, WOLF, 30);
    pin_swing_damage(&mut world, wolf);
    let expected = ms_to_ticks((f64::from(swing_ms(&world, wolf)) * 0.39) as i32);
    swing_and_hit(&mut world, wolf, PLAYER);
    assert_eq!(landing_ticks(&mut world, PLAYER, 12), [expected]);
}

/// The second sword lands later than the first one, for players and monsters.
#[test]
fn two_swords_strike_one_after_the_other() {
    let (mut world, _rx) = real_world();
    wield(&mut world, DUALS);
    let blader = spawn(&mut world, DOLL_BLADER, 30);
    for (attacker, target, last_hit_factor) in [(blader, PLAYER, 0.5), (PLAYER, blader, 0.6)] {
        pin_swing_damage(&mut world, attacker);
        let last = ms_to_ticks((f64::from(swing_ms(&world, attacker)) * last_hit_factor) as i32);
        swing_and_hit(&mut world, attacker, target);
        let landed = landing_ticks(&mut world, target, last);
        assert_eq!(landed.len(), 2, "{landed:?}");
        assert_eq!(landed[1], last);
        assert!(last - landed[0] >= 3, "{landed:?}");
        world.tick += 100;
    }
}

#[test]
fn a_stun_between_the_two_swords_stops_the_second_one() {
    let (mut world, _rx) = real_world();
    wield(&mut world, DUALS);
    let blader = spawn(&mut world, DOLL_BLADER, 30);
    pin_swing_damage(&mut world, PLAYER);
    swing_and_hit(&mut world, PLAYER, blader);
    while hp_of(&world, blader) == 1_000_000.0 {
        advance_ticks(&mut world, 1);
    }
    combat::abort_attack(&mut world, PLAYER);
    assert_eq!(landing_ticks(&mut world, blader, 30), [0u64; 0]);
}

/// A shield blocks arrows three times as often: with a rate of about 22 %, a
/// roll of 40 stops the arrow of an archer and not the bite of a wolf.
#[test]
fn a_monster_archer_shoots_real_arrows() {
    let (mut world, mut rx) = real_world();
    wield(&mut world, ROUND_SHIELD);
    set_heading(&mut world, PLAYER, 0);
    set_add_modifier(&mut world, PLAYER, Stat::ReflectDamagePercent, 50.0);
    for (npc_id, is_archer) in [(ORC_ARCHER, true), (WOLF, false)] {
        let attacker = spawn(&mut world, npc_id, 30);
        drain(&mut rx);
        // Hit, no critical, block roll 40.00, no perfect block, damage.
        world.force_rolls([0, 999, 4_000, 9_999, 0]);
        combat::do_auto_attack(&mut world, attacker, PLAYER);
        world.clear_forced_rolls();
        let (_, flags) = first_hit(&mut rx);
        assert_eq!(flags & BLOCKED != 0, is_archer, "{npc_id}");

        combat::handle_attack_hit(&mut world, attacker, PLAYER, 100, false, false, 0);
        let is_reflected = hp_of(&world, attacker) < 1_000_000.0;
        assert_eq!(is_reflected, !is_archer, "{npc_id}");
        world.tick += 100;
    }
}

#[test]
fn a_monster_blocks_with_the_shield_of_its_template() {
    let (mut world, mut rx) = real_world();
    let skeleton = spawn(&mut world, SKELETON_WITH_SHIELD, 30);
    zero_random_damage(&mut world, PLAYER);
    let mut swing_at_heading = |heading: i32| {
        set_heading(&mut world, skeleton, heading);
        drain(&mut rx);
        // Hit, no critical, block roll 10.00, no perfect block, damage.
        world.force_rolls([0, 999, 1_000, 9_999, 0]);
        combat::do_auto_attack(&mut world, PLAYER, skeleton);
        world.clear_forced_rolls();
        first_hit(&mut rx)
    };
    let (blocked_damage, blocked_flags) = swing_at_heading(WEST);
    let (damage_from_behind, flags_from_behind) = swing_at_heading(0);
    assert_eq!(blocked_flags & BLOCKED, BLOCKED);
    assert_eq!(flags_from_behind & BLOCKED, 0, "not from behind");
    assert!(blocked_damage < damage_from_behind);
}

/// The time between two shots is the swing plus the reload. The bar shows the
/// same time.
#[test]
fn a_bow_reloads_after_the_swing() {
    let (mut world, mut rx) = real_world();
    wield(&mut world, BOW);
    give_to_player(&mut world, WOODEN_ARROW, 100, 9_100_000, PLAYER);
    world
        .objects
        .get_component_mut::<CombatStats>(&PLAYER)
        .unwrap()
        .atk_range = 500;
    let wolf = spawn(&mut world, WOLF, 200);
    let attack_speed = pcs(&world, PLAYER).p_atk_spd;
    let reuse_ms = world.data.item_data.get(BOW).unwrap().reuse_delay;
    assert_eq!(reuse_ms, 1500);
    let shot_ms = 500_000 / attack_speed + reuse_ms * 333 / attack_speed;

    handle_action(&mut world, CID, &action_body(wolf, 0));
    drain(&mut rx);
    handle_attack_request(&mut world, CID, &attack_request_body(wolf));
    let packets = drain(&mut rx);
    let gauge = packets
        .iter()
        .find(|p| p[0] == server_packets::opcodes::SETUP_GAUGE)
        .expect("the reload bar");
    let shown_ms = i32::from_le_bytes(gauge[5..9].try_into().unwrap());
    assert!((shown_ms - shot_ms).abs() <= 1, "{shown_ms} {shot_ms}");

    let mut ticks_to_next_shot = 0u64;
    loop {
        advance_ticks(&mut world, 1);
        combat::player_combat_tick(&mut world);
        ticks_to_next_shot += 1;
        let packets = drain(&mut rx);
        assert!(
            !packets
                .iter()
                .any(|p| p[0] == server_packets::opcodes::ACTION_FAIL),
            "waiting for the bow is silent"
        );
        if packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::ATTACK)
        {
            break;
        }
        assert!(ticks_to_next_shot < 200);
    }
    assert!(ticks_to_next_shot.abs_diff(ms_to_ticks(shot_ms)) <= 1);
}

#[test]
fn a_monster_archer_reloads_as_well() {
    let (mut world, mut rx) = real_world();
    let archer = spawn(&mut world, ORC_ARCHER, 200);
    let attack_speed = pcs(&world, archer).p_atk_spd;
    let shot_ms = 500_000 / attack_speed + 1500 * 333 / attack_speed;
    let mut shoots = |world: &mut World| {
        drain(&mut rx);
        combat::do_auto_attack(world, archer, PLAYER);
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::ATTACK)
    };
    assert!(shoots(&mut world));
    let ready_at_tick = world
        .objects
        .get_component::<RangedReload>(&archer)
        .unwrap()
        .ready_at_tick;
    assert!(ready_at_tick.abs_diff(world.tick + ms_to_ticks(shot_ms)) <= 1);
    world.tick = ready_at_tick - 1;
    assert!(!shoots(&mut world));
    world.tick = ready_at_tick;
    assert!(shoots(&mut world));
}

/// A gate at (100, 0) under siege, which the player attacks.
fn siege_gate(world: &mut World) -> i32 {
    insert_siege_zone(world, 3, 0, 1000, -1000, 1000);
    let mut siege = model::siege::Siege::new(3);
    siege.in_progress = true;
    world.sieges.insert(3, siege);
    let gate = model::door::spawn_door_for_test(
        world,
        test_door(24190001, crate::data::door_data::DoorOpenMethod::None),
    );
    let door = world.objects.get_component_mut::<Door>(&gate).unwrap();
    door.current_hp = 1_000_000;
    let position = world
        .objects
        .get_component_mut::<Position>(&PLAYER)
        .unwrap();
    position.x = 80;
    gate
}

#[test]
fn blunts_and_polearms_break_gates_five_times_faster() {
    let mut damage_with = Vec::new();
    for weapon in [SHORT_SWORD, CLUB, SHORT_SPEAR] {
        let (mut world, mut rx) = real_world();
        let gate = siege_gate(&mut world);
        wield(&mut world, weapon);
        pin_swing_damage(&mut world, PLAYER);
        drain(&mut rx);
        swing_and_hit(&mut world, PLAYER, gate);
        damage_with.push(first_hit(&mut rx).0);
    }
    let sword = damage_with[0];
    assert!(sword > 0);
    for damage in &damage_with[1..] {
        assert!((damage - sword * 5).abs() < 5, "{damage_with:?}");
    }
}

#[test]
fn a_gate_takes_critical_hits_and_soulshots() {
    let (mut world, mut rx) = real_world();
    let gate = siege_gate(&mut world);
    wield(&mut world, SHORT_SWORD);
    pin_swing_damage(&mut world, PLAYER);
    let gate_hp = |world: &World| {
        world
            .objects
            .get_component::<Door>(&gate)
            .unwrap()
            .current_hp
    };
    let mut swing = |world: &mut World| {
        drain(&mut rx);
        swing_and_hit(world, PLAYER, gate);
        let hit = first_hit(&mut rx);
        let hp_before = gate_hp(world);
        advance_ticks(world, 30);
        assert_eq!(hp_before - gate_hp(world), hit.0);
        hit
    };
    let (plain_damage, plain_flags) = swing(&mut world);
    assert_eq!(plain_flags & (CRITICAL | SOULSHOT), 0);

    charge_soulshot(&mut world);
    let (soulshot_damage, soulshot_flags) = swing(&mut world);
    assert_eq!(soulshot_flags & SOULSHOT, SOULSHOT);
    assert!(!is_soulshot_charged(&world));
    assert!((soulshot_damage - plain_damage * 2).abs() <= 1);

    world
        .objects
        .get_component_mut::<CombatStats>(&PLAYER)
        .unwrap()
        .crit_hit = 500.0;
    world.force_rolls([0, 0]);
    let (critical_damage, critical_flags) = swing(&mut world);
    assert_eq!(critical_flags & CRITICAL, CRITICAL);
    assert!(critical_damage > plain_damage);
}

#[test]
fn an_arrow_at_a_gate_is_spent() {
    let (mut world, _rx) = real_world();
    let gate = siege_gate(&mut world);
    wield(&mut world, BOW);
    give_to_player(&mut world, WOODEN_ARROW, 10, 9_100_000, PLAYER);
    combat::do_auto_attack(&mut world, PLAYER, gate);
    let inventory = world.objects.get_component::<Inventory>(&PLAYER).unwrap();
    assert_eq!(inventory.count_of(WOODEN_ARROW), 9);
}

/// The soulshot is spent when a blow lands. A swing that is stopped or that
/// misses keeps it.
#[test]
fn only_a_blow_that_lands_spends_the_soulshot() {
    let (mut world, mut rx) = real_world();
    let wolf = spawn(&mut world, WOLF, 30);
    charge_soulshot(&mut world);

    pin_swing_damage(&mut world, PLAYER);
    swing_and_hit(&mut world, PLAYER, wolf);
    assert_eq!(first_hit(&mut rx).1 & SOULSHOT, SOULSHOT);
    combat::abort_attack(&mut world, PLAYER);
    advance_ticks(&mut world, 30);
    assert!(is_soulshot_charged(&world), "stopped");

    world.force_roll(999);
    combat::do_auto_attack(&mut world, PLAYER, wolf);
    world.clear_forced_rolls();
    assert_eq!(first_hit(&mut rx).1, MISSED);
    advance_ticks(&mut world, 30);
    assert!(is_soulshot_charged(&world), "missed");

    swing_and_hit(&mut world, PLAYER, wolf);
    advance_ticks(&mut world, 30);
    assert!(!is_soulshot_charged(&world), "landed");
    let state = world.objects.get_component::<AttackState>(&PLAYER).unwrap();
    assert!(!state.has_soulshot_to_spend);
}

#[test]
fn a_target_far_above_is_out_of_reach() {
    let (mut world, _rx) = real_world();
    let wolf = spawn(&mut world, WOLF, 30);
    let is_in_reach_at = |world: &mut World, z: i32| {
        world
            .objects
            .get_component_mut::<Position>(&wolf)
            .unwrap()
            .z = z;
        let attacker = combat::combatant(world, PLAYER).unwrap();
        let target = combat::combatant(world, wolf).unwrap();
        combat::is_in_attack_range(&attacker, &target, 40.0)
    };
    let half_heights: f64 = [PLAYER, wolf]
        .iter()
        .map(|oid| {
            world
                .objects
                .get_component::<Collision>(oid)
                .unwrap()
                .height
                / 2.0
        })
        .sum();
    let half_heights = half_heights as i32;
    assert!(is_in_reach_at(&mut world, 0));
    assert!(
        is_in_reach_at(&mut world, half_heights + 20),
        "almost level"
    );
    assert!(is_in_reach_at(&mut world, half_heights + 35));
    assert!(!is_in_reach_at(&mut world, half_heights + 45));
}

/// aCis: `70 · P. Atk. / P. Def.`, +5 % from the side and +20 % from behind, and
/// 88 % to hit when accuracy and evasion are equal, by day and by night.
#[test]
fn a_normal_hit_follows_acis() {
    const NORTH: i32 = 16384;
    let (mut world, mut rx) = real_world();
    let wolf = spawn(&mut world, WOLF, 30);
    let wolf_stats = world
        .objects
        .get_component_mut::<CombatStats>(&wolf)
        .unwrap();
    wolf_stats.p_def = 50.0;
    let evasion = wolf_stats.evasion;
    let stats = world
        .objects
        .get_component_mut::<CombatStats>(&PLAYER)
        .unwrap();
    (stats.p_atk, stats.crit_hit, stats.random_dmg) = (100.0, 100.0, 0);
    stats.accuracy = evasion;
    // The two first rolls of a swing: hit out of 1000, critical out of 1000.
    let mut swing = |heading: i32, hit_roll: i32, crit_roll: i32| {
        set_heading(&mut world, wolf, heading);
        drain(&mut rx);
        world.force_rolls([hit_roll, crit_roll, 0]);
        combat::do_auto_attack(&mut world, PLAYER, wolf);
        world.clear_forced_rolls();
        first_hit(&mut rx)
    };
    assert_eq!(swing(WEST, 0, 999), (140, 0));
    assert_eq!(swing(NORTH, 0, 999), (147, 0));
    assert_eq!(swing(0, 0, 999), (168, 0));

    assert_eq!(swing(WEST, 881, 999).1, 0);
    assert_eq!(swing(WEST, 882, 999).1, MISSED);
    assert_eq!(swing(0, 979, 999).1, 0);
    assert_eq!(swing(0, 980, 999).1, MISSED);

    // A critical rate of 100: ×1.1 for the height, and ×1.3 from behind. The
    // position bonus of 28 is not doubled.
    assert_eq!(swing(WEST, 0, 109), (280, CRITICAL));
    assert_eq!(swing(WEST, 0, 111), (140, 0));
    assert_eq!(swing(0, 0, 142), (308, CRITICAL));
    assert_eq!(swing(0, 0, 144), (168, 0));
}

/// The soulshot of a player with two swords is ×2.04 instead of ×2.
#[test]
fn two_swords_get_a_stronger_soulshot() {
    for (weapon, expected) in [(SHORT_SWORD, 280), (DUALS, 285 / 2)] {
        let (mut world, mut rx) = real_world();
        wield(&mut world, weapon);
        let wolf = spawn(&mut world, WOLF, 30);
        set_heading(&mut world, wolf, WEST);
        world
            .objects
            .get_component_mut::<CombatStats>(&wolf)
            .unwrap()
            .p_def = 50.0;
        pin_swing_damage(&mut world, PLAYER);
        world
            .objects
            .get_component_mut::<CombatStats>(&PLAYER)
            .unwrap()
            .p_atk = 100.0;
        charge_soulshot(&mut world);
        drain(&mut rx);
        swing_and_hit(&mut world, PLAYER, wolf);
        assert_eq!(first_hit(&mut rx).0, expected);
    }
}
