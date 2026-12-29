//! The castle's defences during a siege: doors (targeting, breaching, and
//! the click that does nothing outside a siege), control towers, the
//! artifact, the stationed guards, and the attacker's headquarters flag.

use super::*;

/// An attacker nobody registered: only the defenders are kept from the gates.
const ATTACKER: i32 = 8003;

/// Castle doors during a siege: start closes the gates (full HP), a breach
/// (damage to 0) swings a door open, and endSiege revives + closes them. Port
/// of Castle.spawnDoor + the door-breach engine.
#[test]
fn siege_doors_close_on_start_and_breach_on_damage() {
    use crate::data::door_data::DoorOpenMethod;
    use model::door::Door;
    let (mut world, ..) = test_world();
    insert_siege_zone(&mut world, 3, 0, 1000, -1000, 1000); // covers the door at (100, 0)
    world.sieges.insert(3, siege_with_an_attacker(3));
    let door =
        model::door::spawn_door_for_test(&mut world, test_door(24190001, DoorOpenMethod::None)); // closed, hp 1000
    crate::game_loop::npc::doors::open_door(&mut world, door);
    assert!(world.geo.doors.is_open(24190001), "door starts open");

    // start_siege → the castle gate is closed at full HP.
    crate::game_loop::siege::start_siege(&mut world, 3);
    assert!(!world.geo.doors.is_open(24190001), "siege closes the gate");
    assert_eq!(
        world
            .objects
            .get_component::<Door>(&door)
            .unwrap()
            .current_hp,
        1000,
        "gate at full HP"
    );

    // Breach: damage to 0 → the gate is destroyed and swings open.
    assert!(
        crate::game_loop::siege::damage_door(&mut world, ATTACKER, door, 1000),
        "breached this hit"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Door>(&door)
            .unwrap()
            .current_hp,
        0,
        "gate destroyed"
    );
    assert!(
        world.geo.doors.is_open(24190001),
        "breached gate swings open"
    );
    // A second hit on the dead gate does nothing.
    assert!(
        !crate::game_loop::siege::damage_door(&mut world, ATTACKER, door, 500),
        "already breached"
    );

    // endSiege → spawnDoor revives the gate to full HP + closes it.
    crate::game_loop::siege::end_siege(&mut world, 3);
    let d = world.objects.get_component::<Door>(&door).unwrap();
    assert_eq!(d.current_hp, 1000, "revived to full HP");
    assert!(!world.geo.doors.is_open(24190001), "and closed");
}

/// DoorAction end to end: click a siege door to target it, then attack it —
/// the swing damages the gate and eventually breaches it (opens). Makes
/// siege::damage_door reachable in-game.
#[test]
fn siege_door_can_be_targeted_and_breached_by_attack() {
    use crate::data::door_data::DoorOpenMethod;
    use model::door::Door;
    use model::siege::Siege;
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    insert_siege_zone(&mut world, 3, 0, 1000, -1000, 1000); // covers the door at (100, 0)
    let mut siege = Siege::new(3);
    siege.in_progress = true;
    world.sieges.insert(3, siege);
    let door =
        model::door::spawn_door_for_test(&mut world, test_door(24190001, DoorOpenMethod::None));
    world
        .objects
        .get_component_mut::<Door>(&door)
        .unwrap()
        .current_hp = 50; // a few swings to breach
    let mut rx = ingame_caster(&mut world, 1, 3001, 80, 0); // within melee reach of the gate

    // Click the door → it becomes the target.
    handle_action(&mut world, 1, &action_body(door, 0));
    assert_eq!(
        world.objects.get_component::<TargetRef>(&3001).unwrap().0,
        Some(door),
        "door targeted"
    );
    drain(&mut rx);

    // Attack it → the first swing is broadcast; the damage lands at
    // `timeToHit`, like a creature swing.
    // A hit without a critical.
    world.force_rolls([0, 999]);
    handle_attack_request(&mut world, 1, &attack_request_body(door));
    world.clear_forced_rolls();
    let pkts = drain(&mut rx);
    assert!(
        pkts.iter().any(|p| p[0] == server_packets::opcodes::ATTACK),
        "swing broadcast"
    );
    advance_ticks(&mut world, 20);
    assert!(
        world
            .objects
            .get_component::<Door>(&door)
            .unwrap()
            .current_hp
            < 50,
        "gate took damage at hit time"
    );

    // The attack loop auto-repeats each swing period (no re-clicking) until the
    // gate breaches.
    for _ in 0..40 {
        if world.geo.doors.is_open(24190001) {
            break;
        }
        advance_world(&mut world, 20);
    }
    assert_eq!(
        world
            .objects
            .get_component::<Door>(&door)
            .unwrap()
            .current_hp,
        0,
        "gate destroyed"
    );
    assert!(world.geo.doors.is_open(24190001), "breached gate is open");
}

/// Door chase: attacking a gate from out of melee reach walks the player to it
/// (`AI_INTENTION_ATTACK` → `maybeMoveToPawn`) instead of failing with
/// "out of range", then the auto-repeat swing loop breaches it on arrival.
#[test]
fn siege_door_out_of_reach_chases_and_breaches() {
    use crate::data::door_data::DoorOpenMethod;
    use model::components::space::{Movement, Position};
    use model::door::Door;
    use model::siege::Siege;
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    insert_siege_zone(&mut world, 3, 0, 2000, -1000, 1000); // covers the gate at (100, 0)
    let mut siege = Siege::new(3);
    siege.in_progress = true;
    world.sieges.insert(3, siege);
    let door =
        model::door::spawn_door_for_test(&mut world, test_door(24190001, DoorOpenMethod::None));
    world
        .objects
        .get_component_mut::<Door>(&door)
        .unwrap()
        .current_hp = 50;
    let mut rx = ingame_caster(&mut world, 1, 3001, 900, 0); // well out of reach of the gate

    // Ctrl-attack from out of reach → a chase begins, no out-of-range message.
    handle_action(&mut world, 1, &action_body(door, 0));
    drain(&mut rx);
    handle_attack_request(&mut world, 1, &attack_request_body(door));
    let start_x = world.objects.get_component::<Position>(&3001).unwrap().x;
    assert!(
        world.objects.has_component::<Movement>(&3001),
        "a chase leg starts toward the gate"
    );
    let pkts = drain(&mut rx);
    assert!(
        pkts.iter()
            .any(|p| p[0] == server_packets::opcodes::MOVE_TO_PAWN),
        "MoveToPawn broadcast"
    );
    assert!(
        !pkts
            .iter()
            .any(|p| p[0] == server_packets::opcodes::SYSTEM_MESSAGE
                && sm_id(p) == server_packets::sm_ids::YOUR_TARGET_IS_OUT_OF_RANGE),
        "no out-of-range message — the player walks instead",
    );

    // Walk in and swing until the gate breaches.
    for _ in 0..80 {
        if world.geo.doors.is_open(24190001) {
            break;
        }
        advance_world(&mut world, 20);
    }
    let end_x = world.objects.get_component::<Position>(&3001).unwrap().x;
    assert!(
        end_x < start_x,
        "the player closed distance to the gate ({start_x} → {end_x})"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Door>(&door)
            .unwrap()
            .current_hp,
        0,
        "gate breached after the chase"
    );
}

/// A plain double-click engages a siege gate: the first `Action` selects it,
/// the second (already targeted, non-shift) starts the swing — the
/// `DoorAction` attack path, not just the Ctrl-forced `AttackRequest`.
#[test]
fn siege_door_second_action_click_starts_attack() {
    use crate::data::door_data::DoorOpenMethod;
    use model::door::Door;
    use model::siege::Siege;
    let (mut world, ..) = combat_test_world();
    insert_siege_zone(&mut world, 3, 0, 1000, -1000, 1000);
    let mut siege = Siege::new(3);
    siege.in_progress = true;
    world.sieges.insert(3, siege);
    let door =
        model::door::spawn_door_for_test(&mut world, test_door(24190001, DoorOpenMethod::None));
    world
        .objects
        .get_component_mut::<Door>(&door)
        .unwrap()
        .current_hp = 5000;
    let mut rx = ingame_caster(&mut world, 1, 3001, 80, 0); // within melee reach

    // First click just selects — no damage.
    handle_action(&mut world, 1, &action_body(door, 0));
    assert_eq!(
        world.objects.get_component::<TargetRef>(&3001).unwrap().0,
        Some(door),
        "door targeted"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Door>(&door)
            .unwrap()
            .current_hp,
        5000,
        "selecting doesn't damage"
    );
    drain(&mut rx);

    // Second click on the already-targeted gate engages it.
    let hit = 0;
    world.force_rolls([hit]);
    handle_action(&mut world, 1, &action_body(door, 0));
    let pkts = drain(&mut rx);
    assert!(
        pkts.iter().any(|p| p[0] == server_packets::opcodes::ATTACK),
        "swing broadcast on the second click"
    );
    // The damage lands at `timeToHit`, not at swing start (Java `doAttack`
    // schedules `onHitTimeNotDual`).
    assert_eq!(
        world
            .objects
            .get_component::<Door>(&door)
            .unwrap()
            .current_hp,
        5000,
        "nothing lands at swing start"
    );
    advance_ticks(&mut world, 20);
    assert!(
        world
            .objects
            .get_component::<Door>(&door)
            .unwrap()
            .current_hp
            < 5000,
        "gate took damage at hit time"
    );
}

/// A door is only engageable while its castle is under siege: outside a siege
/// a repeated `Action` click just re-selects it, never attacks.
#[test]
fn door_click_does_not_attack_outside_siege() {
    use crate::data::door_data::DoorOpenMethod;
    use model::door::Door;
    let (mut world, ..) = combat_test_world();
    insert_siege_zone(&mut world, 3, 0, 1000, -1000, 1000); // zone present, but no active siege
    let door =
        model::door::spawn_door_for_test(&mut world, test_door(24190001, DoorOpenMethod::None));
    world
        .objects
        .get_component_mut::<Door>(&door)
        .unwrap()
        .current_hp = 5000;
    let mut rx = ingame_caster(&mut world, 1, 3001, 80, 0);

    handle_action(&mut world, 1, &action_body(door, 0));
    handle_action(&mut world, 1, &action_body(door, 0));
    let pkts = drain(&mut rx);
    assert!(
        !pkts.iter().any(|p| p[0] == server_packets::opcodes::ATTACK),
        "no swing without an active siege"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Door>(&door)
            .unwrap()
            .current_hp,
        5000,
        "gate untouched"
    );
}

/// Control towers are attackable during a siege; destroying one decrements the
/// siege's control-tower count (Java ControlTower.onDeath → Siege.killedCT).
#[test]
fn siege_control_tower_destruction_decrements_the_count() {
    use crate::game_loop::npc;
    use model::siege::SiegeSpawn;
    const ATTACKER: i32 = 9101;
    const DEFENDER: i32 = 9102;
    let (mut world, ..) = test_world();
    insert_siege_zone(&mut world, 3, 0, 1000, -1000, 1000);
    world.sieges.insert(3, siege_with_an_attacker(3));
    // A control-tower template (type ControlTower) + its spawn point in the zone.
    let mut t = crate::data::npc_data::default_template(13002);
    t.type_name = "ControlTower".into();
    t.base_hp_max = 100.0;
    world.data.npc_data.insert_for_test(t);
    world.data.siege_towers.insert(
        3,
        vec![SiegeSpawn {
            npc_id: 13002,
            x: 100,
            y: 0,
            z: 0,
            heading: 0,
        }],
    );

    let _packets = [(1, ATTACKER, 700), (2, DEFENDER, 500)].map(|(client_id, oid, clan_id)| {
        let rx = ingame_player(&mut world, client_id, oid, 0, 0, 0);
        world
            .objects
            .get_component_mut::<Player>(&oid)
            .unwrap()
            .clan_id = clan_id;
        rx
    });

    crate::game_loop::siege::start_siege(&mut world, 3);
    assert_eq!(
        world.sieges[&3].control_tower_count, 1,
        "one control tower counted at spawn"
    );
    let tower = *world.sieges[&3].spawned_npcs.last().expect("tower spawned");
    assert!(
        [(ATTACKER, true), (DEFENDER, false)]
            .into_iter()
            .all(|(oid, attacks)| {
                crate::game_loop::siege::attackable_siege_tower(&world, tower, oid) == attacks
            }),
        "only the attackers may attack it"
    );

    // Destroy it → the count drops.
    npc::npc_do_die(&mut world, tower, 0);
    assert_eq!(
        world.sieges[&3].control_tower_count, 0,
        "destruction decremented the count"
    );
}

/// The clan leader of an attacker plants an HQ flag; it becomes attackable (a
/// defender can destroy it) and the attacker's "to siege HQ" respawn point.
/// Java `HeadquarterCreate` + `Siege.getFlag`/`killedFlag`.
#[test]
fn siege_attacker_hq_flag_is_respawn_point_and_destructible() {
    use crate::game_loop::npc;
    use model::clan::{Clan, ClanMember};
    use model::siege::{Siege, SiegeClanType};
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    insert_siege_zone(&mut world, 3, -1000, 1000, -1000, 1000);
    // `BuildCampSkillCondition`'s HQ patch — the camp may only go up in one.
    insert_hq_zone(&mut world, 3, -1000, 1000, -1000, 1000);
    // The HQ flag NPC (35062) template.
    let mut t = crate::data::npc_data::default_template(35062);
    t.type_name = "Folk".into();
    t.base_hp_max = 100.0;
    world.data.npc_data.insert_for_test(t);
    // Attacker clan 700, its leader 3001.
    world.clans.insert(
        700,
        Clan {
            id: 700,
            name: "Attackers".into(),
            leader_id: 3001,
            level: 5,
            reputation_score: 0,
            castle_id: 0,
            members: vec![ClanMember {
                level: 40,
                ..clan_member_p(3001)
            }],
            skills: Default::default(),
            warehouse: Default::default(),
            char_penalty_expiry_time: 0,
            dissolving_expiry_time: 0,
            rank_privs: Default::default(),
            new_leader_id: 0,
            sub_pledges: Default::default(),
            ally_id: 0,
            ally_name: String::new(),
            ally_penalty_expiry_time: 0,
            ally_penalty_type: 0,
            crest_id: 0,
            crest_large_id: 0,
            ally_crest_id: 0,
            blood_alliance_count: 0,
        },
    );
    let mut siege = Siege::new(3);
    siege.in_progress = true;
    siege.add_clan(700, SiegeClanType::Attacker);
    world.sieges.insert(3, siege);

    let _rx = ingame_caster(&mut world, 1, 3001, 40, 50);
    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .clan_id = 700;

    // Leader plants the flag (HeadquarterCreate).
    assert!(
        crate::game_loop::siege::place_siege_flag(&mut world, 3001, false),
        "leader plants the HQ"
    );
    let flag = world.sieges[&3].flag_of(700).expect("flag registered");
    assert_eq!(world.sieges[&3].flag_count(700), 1);
    // A second flag is refused (MaxFlags = 1).
    assert!(
        !crate::game_loop::siege::place_siege_flag(&mut world, 3001, false),
        "flag cap enforced"
    );
    assert!(
        crate::game_loop::siege::attackable_siege_flag(&world, flag),
        "flag is attackable"
    );

    // The attacker respawns at the flag on "to siege HQ".
    world
        .objects
        .get_component_mut::<Position>(&3001)
        .unwrap()
        .x = 500;
    world
        .objects
        .get_component_mut::<Vitals>(&3001)
        .unwrap()
        .dead = true;
    let flag_pos = *world.objects.get_component::<Position>(&flag).unwrap();
    handle_request_restart_point(&mut world, 1, &restart_to(3));
    let pos = world.objects.get_component::<Position>(&3001).unwrap();
    assert_eq!(
        (pos.x, pos.y),
        (flag_pos.x, flag_pos.y),
        "attacker respawns at the HQ flag"
    );

    // A defender destroys the flag → it stops being a respawn point.
    npc::npc_do_die(&mut world, flag, 0);
    assert_eq!(world.sieges[&3].flag_of(700), None, "killed flag removed");
    assert!(!crate::game_loop::siege::attackable_siege_flag(
        &world, flag
    ));
}

/// Register a stationed siege guard (`Defender`, npc 35085) in a running siege
/// for castle 3, plus an attacker clan (700, owns no castle) whose member is
/// `player_oid`. Returns the guard oid.
fn setup_siege_with_guard(world: &mut World, guard_oid: i32, gx: i32, gy: i32) {
    use model::siege::Siege;
    insert_siege_zone(world, 3, -2000, 2000, -2000, 2000);
    world.sieges.insert(3, {
        let mut s = Siege::new(3);
        s.in_progress = true;
        s
    });
    let mut t = crate::data::npc_data::default_template(35085);
    t.type_name = "Defender".into();
    t.aggro_range = 1000;
    t.base_hp_max = 500.0;
    t.base_p_atk = 50.0;
    world.data.npc_data.insert_for_test(t);
    add_test_npc(world, guard_oid, 35085, "Defender", 75, gx, gy, 0);
}

fn attacker_clan(world: &mut World, player_oid: i32) {
    use model::clan::{Clan, ClanMember};
    world.clans.insert(
        700,
        Clan {
            id: 700,
            name: "Attackers".into(),
            leader_id: player_oid,
            level: 5,
            reputation_score: 0,
            castle_id: 0,
            members: vec![ClanMember {
                level: 40,
                ..clan_member(player_oid, "P")
            }],
            skills: Default::default(),
            warehouse: Default::default(),
            char_penalty_expiry_time: 0,
            dissolving_expiry_time: 0,
            rank_privs: Default::default(),
            new_leader_id: 0,
            sub_pledges: Default::default(),
            ally_id: 0,
            ally_name: String::new(),
            ally_penalty_expiry_time: 0,
            ally_penalty_type: 0,
            crest_id: 0,
            crest_large_id: 0,
            ally_crest_id: 0,
            blood_alliance_count: 0,
        },
    );
    world
        .objects
        .get_component_mut::<Player>(&player_oid)
        .unwrap()
        .clan_id = 700;
}

/// A stationed guard is attackable by an attacker (no Ctrl) but not by a
/// defender, and clicking it starts an attack instead of a chat window (Java
/// `Defender.isAutoAttackable` / `onAction`).
#[test]
fn siege_guard_attackable_by_attacker_not_defender() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let guard = NPC_OID + 40;
    setup_siege_with_guard(&mut world, guard, 40, 0);
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    attacker_clan(&mut world, 3001);

    assert!(
        crate::game_loop::siege::attackable_siege_guard(&world, guard, 3001),
        "guard attackable by an attacker"
    );
    // If that clan instead owns the castle it is a defender → not attackable.
    world.clans.get_mut(&700).unwrap().castle_id = 3;
    assert!(
        !crate::game_loop::siege::attackable_siege_guard(&world, guard, 3001),
        "guard not attackable by a defender"
    );
    world.clans.get_mut(&700).unwrap().castle_id = 0;

    // Clicking the already-targeted guard attacks it (not a menu).
    set_target(&mut world, 1, 3001, Some(guard));
    interact_with_npc(&mut world, 1, 3001, guard);
    assert!(
        matches!(
            world.objects.get_component::<Intent>(&3001),
            Some(Intent(model::PlayerIntent::Attack { .. }))
        ),
        "click starts an attack on the guard"
    );
}

/// A guard defends the castle: it aggros an intruding attacker within its aggro
/// range and switches to the attack intent (the `SiegeGuards` script's aggro
/// check, every three seconds).
#[test]
fn siege_guard_aggros_intruding_attacker() {
    use model::npc::{AggroList, NpcAi, NpcIntention};
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let guard = NPC_OID + 41;
    setup_siege_with_guard(&mut world, guard, 120, 0);
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0); // attacker, in aggro range
    attacker_clan(&mut world, 3001);
    // Skip the spawn-calm so a single think acts.
    world
        .objects
        .get_component_mut::<NpcAi>(&guard)
        .unwrap()
        .global_aggro = 0;

    crate::game_loop::quests::notify_load(&mut world);
    advance_ticks(&mut world, 1);
    ai::npc_ai_tick(&mut world);

    assert!(
        world
            .objects
            .get_component::<AggroList>(&guard)
            .unwrap()
            .0
            .contains_key(&3001),
        "the attacker entered the guard's aggro list"
    );
    assert_eq!(
        world
            .objects
            .get_component::<NpcAi>(&guard)
            .unwrap()
            .intention,
        NpcIntention::Attack,
        "guard locks on to defend the castle"
    );
}

/// **An advanced HQ takes half damage** — skill 326's flag versus skill 247's.
///
/// Java's `SiegeFlagStatus.reduceHp` omits an `else`, so upstream the advanced
/// camp takes `value/2 + value` — 1.5x, making the noble-only skill *worse*
/// than the basic one. This port halves instead, a deliberate deviation
/// recorded in `docs/CUSTOM_DIST_DEVIATIONS.md`; the test pins the intended
/// behaviour so a future "fix toward Java" has to argue with it.
#[test]
fn an_advanced_headquarters_takes_half_damage() {
    use model::components::player::AdvancedHeadquarter;
    use model::components::stats::Vitals;

    let hp_after_hit = |advanced: bool| -> f64 {
        let (mut world, ..) = test_world();
        let flag = NPC_OID;
        add_test_npc(&mut world, flag, 35062, "Monster", 60, 100, 100, 0);
        {
            let v = world.objects.get_component_mut::<Vitals>(&flag).unwrap();
            v.max_hp = 1000;
            v.cur_hp = 1000.0;
        }
        if advanced {
            world.objects.add_components(&flag, AdvancedHeadquarter);
        }
        let _rx = ingame_player(&mut world, 1, 3001, 100, 100, 0);
        combat::npc_receive_damage(&mut world, flag, 3001, 100.0, false);
        hp_of(&world, flag)
    };

    assert_eq!(hp_after_hit(false), 900.0, "a basic camp takes it all");
    assert_eq!(
        hp_after_hit(true),
        950.0,
        "an advanced camp takes half — not 1.5x, which is Java's missing-else bug"
    );
}

/// The ways a door loses HP.
#[derive(Clone, Copy, Debug)]
enum Hit {
    /// A melee or bow hit, landing.
    Swing,
    /// Any skill, whatever its target or area.
    Skill,
}

/// How much HP one hit of 100 damage takes from the door.
fn hp_taken_from_door(world: &mut World, attacker: i32, door: i32, hit: Hit) -> i32 {
    let hp = |world: &World| {
        world
            .objects
            .get_component::<model::door::Door>(&door)
            .unwrap()
            .current_hp
    };
    let hp_before = hp(world);
    match hit {
        Hit::Swing => {
            let swing_seq = world
                .objects
                .get_component::<model::components::combat::AttackState>(&attacker)
                .map_or(0, |state| state.swing_seq);
            combat::handle_attack_hit(world, attacker, door, 100, false, false, swing_seq);
        }
        Hit::Skill => crate::game_loop::skills::effects::apply_skill_damage(
            world,
            attacker,
            door,
            crate::game_loop::skills::effects::SkillHit {
                damage: 100.0,
                caster_name: "Attacker",
                ..Default::default()
            },
        ),
    }
    hp_before - hp(world)
}

/// Defenders and their servitors do no damage to their own doors. Attackers
/// damage the gates, but only a siege weapon damages a wall.
#[test]
fn doors_resist_their_defenders_and_walls_resist_all_but_siege_weapons() {
    use crate::data::door_data::{DoorOpenMethod, DoorTemplate};
    use crate::game_loop::servitor::summon_servitor;
    use model::siege::SiegeClanType;
    const PANTHER: i32 = 14799;
    const SIEGE_GOLEM: i32 = 14737;

    let (mut world, _db_rx, _link_rx) = combat_test_world();
    insert_siege_zone(&mut world, 3, 0, 1000, -1000, 1000);
    for (npc_id, race) in [
        (PANTHER, None),
        (SIEGE_GOLEM, Some(crate::enums::Race::SiegeWeapon as i32)),
    ] {
        let mut servitor = crate::data::npc_data::default_template(npc_id);
        servitor.type_name = "Servitor".into();
        servitor.base_hp_max = 1000.0;
        servitor.base_mp_max = 1000.0;
        servitor.race = race;
        world.data.npc_data.insert_for_test(servitor);
    }
    let gate =
        model::door::spawn_door_for_test(&mut world, test_door(24190001, DoorOpenMethod::None));
    let wall = model::door::spawn_door_for_test(
        &mut world,
        DoorTemplate {
            is_wall: true,
            ..test_door(24190002, DoorOpenMethod::None)
        },
    );

    // The owner, an allied defender and an attacker, each with a servitor.
    let mut siege = model::siege::Siege::new(3);
    siege.in_progress = true;
    let mut receivers = Vec::new();
    let fighters = [
        (8001, 500, SiegeClanType::Owner),
        (8002, 600, SiegeClanType::Defender),
        (ATTACKER, 700, SiegeClanType::Attacker),
    ];
    for (client, (player, clan_id, side)) in (1..).zip(fighters) {
        siege.add_clan(clan_id, side);
        receivers.push(ingame_caster(&mut world, client, player, 80, 0));
        world
            .objects
            .get_component_mut::<Player>(&player)
            .unwrap()
            .clan_id = clan_id;
    }
    world.sieges.insert(3, siege);

    for hit in [Hit::Swing, Hit::Skill] {
        for (player, _, side) in fighters {
            let attacks = side == SiegeClanType::Attacker;
            let gate_damage = if attacks { 100 } else { 0 };
            assert_eq!(
                hp_taken_from_door(&mut world, player, gate, hit),
                gate_damage,
                "{side:?} on the gate, {hit:?}"
            );
            assert_eq!(
                hp_taken_from_door(&mut world, player, wall, hit),
                0,
                "{side:?} on the wall, {hit:?}"
            );
            for (npc_id, breaks_walls) in [(PANTHER, false), (SIEGE_GOLEM, true)] {
                let servitor = summon_servitor(&mut world, player, npc_id, 1, 1200, 0, 0).unwrap();
                assert_eq!(
                    hp_taken_from_door(&mut world, servitor, gate, hit),
                    gate_damage,
                    "servitor {npc_id} of {side:?} on the gate, {hit:?}"
                );
                let wall_damage = if attacks && breaks_walls { 100 } else { 0 };
                assert_eq!(
                    hp_taken_from_door(&mut world, servitor, wall, hit),
                    wall_damage,
                    "servitor {npc_id} of {side:?} on the wall, {hit:?}"
                );
                crate::game_loop::servitor::unsummon_servitor(&mut world, player);
            }
        }
    }
}

/// A skill that does no damage to a door does not claim a hit.
#[test]
fn a_defenders_skill_on_the_own_gate_reports_no_damage() {
    use crate::data::door_data::DoorOpenMethod;
    use crate::network::server_packets::sm_ids;
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    insert_siege_zone(&mut world, 3, 0, 1000, -1000, 1000);
    let mut siege = siege_with_an_attacker(3);
    siege.in_progress = true;
    siege.add_clan(600, model::siege::SiegeClanType::Defender);
    world.sieges.insert(3, siege);
    let gate =
        model::door::spawn_door_for_test(&mut world, test_door(24190001, DoorOpenMethod::None));
    let mut rx = ingame_caster(&mut world, 1, 8002, 80, 0);
    for (clan_id, is_reported) in [(600, false), (700, true)] {
        world
            .objects
            .get_component_mut::<Player>(&8002)
            .unwrap()
            .clan_id = clan_id;
        drain(&mut rx);
        hp_taken_from_door(&mut world, 8002, gate, Hit::Skill);
        assert_eq!(
            has_system_message(&drain(&mut rx), sm_ids::YOU_HIT_FOR_S1_DAMAGE),
            is_reported
        );
    }
}

/// Within 125 units of the headquarters of his own clan a player regenerates
/// 30 % faster, as long as the siege lasts.
#[test]
fn a_clan_rests_better_at_its_headquarters() {
    const FLAG: i32 = NPC_OID;
    const CLAN: i32 = 700;
    let healed_at = |distance: i32, flag_clan: i32, in_progress: bool| {
        let (mut world, _db_rx, _link_rx) = combat_test_world();
        let _rx = ingame_caster(&mut world, 1, ATTACKER, 0, 0);
        add_test_npc(&mut world, FLAG, 35062, "Monster", 60, distance, 0, 0);
        let player = world.objects.get_component_mut::<Player>(&ATTACKER);
        player.unwrap().clan_id = CLAN;
        let mut siege = siege_with_an_attacker(3);
        siege.in_progress = in_progress;
        siege.flags.push((flag_clan, FLAG));
        world.sieges.insert(3, siege);
        let vitals = world
            .objects
            .get_component_mut::<Vitals>(&ATTACKER)
            .unwrap();
        (vitals.max_hp, vitals.cur_hp) = (1_000, 100.0);
        (vitals.max_mp, vitals.cur_mp) = (1_000, 100.0);
        crate::game_loop::stats::regen::run_regen_tick(&mut world);
        let vitals = nvit(&world, ATTACKER);
        (vitals.cur_hp - 100.0, vitals.cur_mp - 100.0)
    };
    let (hp, mp) = healed_at(125, CLAN, true);
    let (hp_near, mp_near) = healed_at(124, CLAN, true);
    assert!((hp_near - hp * 1.3).abs() < 0.001, "{hp} {hp_near}");
    assert!((mp_near - mp * 1.3).abs() < 0.001, "{mp} {mp_near}");
    assert_eq!(healed_at(124, CLAN + 1, true), (hp, mp), "of another clan");
    assert_eq!(healed_at(124, CLAN, false), (hp, mp), "after the siege");
}
