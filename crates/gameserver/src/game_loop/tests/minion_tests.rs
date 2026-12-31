//! Minions: the escort, its respawn, the death of the leader, and shared aggro.

use super::*;

use crate::data::npc_data::MinionHolder;
use crate::game_loop::npc::minions::MinionOf;
use crate::model::components::stats::Vitals;
use crate::model::npc::{AggroList, Npc, NpcAi, NpcIntention};

const PLAYER: i32 = 2001;
const CID: u32 = 1;
const LEADER_ID: i32 = 42000;
const RAID_LEADER_ID: i32 = 42001;
const MINION_ID: i32 = 42002;
const REINFORCEMENT_ID: i32 = 42003;
const LEADER_OID: i32 = NPC_OID;

fn leader_template(
    id: i32,
    type_name: &str,
    minions: Vec<MinionHolder>,
) -> crate::data::npc_data::NpcTemplate {
    let mut t = crate::data::npc_data::default_template(id);
    t.type_name = type_name.into();
    t.name = format!("Leader {id}");
    t.level = 20;
    t.base_hp_max = 1000.0;
    t.collision_radius = 15.0;
    t.minions = minions;
    t
}

fn minion_world() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, l) = combat_test_world();
    let mut m = crate::data::npc_data::default_template(MINION_ID);
    m.type_name = "Monster".into();
    m.name = "Escort".into();
    m.level = 18;
    m.base_hp_max = 200.0;
    m.collision_radius = 10.0;
    world.data.npc_data.insert_for_test(m);
    let no_minions = vec![];
    world
        .data
        .npc_data
        .insert_for_test(leader_template(REINFORCEMENT_ID, "Monster", no_minions));
    world.data.npc_data.insert_for_test(leader_template(
        LEADER_ID,
        "Monster",
        vec![MinionHolder {
            npc_id: MINION_ID,
            count: 3,
            respawn_secs: 0,
            group: "Privates".into(),
        }],
    ));
    world.data.npc_data.insert_for_test(leader_template(
        RAID_LEADER_ID,
        "RaidBoss",
        vec![MinionHolder {
            npc_id: MINION_ID,
            count: 2,
            respawn_secs: 0,
            group: "Privates".into(),
        }],
    ));
    world.id_pool = 0x2200_0000..0x2200_1000;
    // The test leader uses the first id that the allocator would give out. Without this,
    // the first minion would replace the leader.
    world.next_npc_object_id = LEADER_OID + 1;
    (world, db, l)
}

/// Place a leader and run its escort spawn (the `spawn_one` hook, exercised
/// directly so the test doesn't need a whole spawn definition).
fn place_leader(world: &mut World, npc_id: i32) -> i32 {
    add_test_npc(world, LEADER_OID, npc_id, "Monster", 20, 0, 0, 0);
    crate::game_loop::npc::minions::spawn_minions(world, LEADER_OID);
    LEADER_OID
}

/// A line of the spawn files at the origin. Returns its index.
fn add_spawn_line(world: &mut World, npc_id: i32, respawn_secs: i32) -> usize {
    let npc = NpcSpawnDef {
        npc_id,
        count: 1,
        loc: Some(crate::data::spawn_data::FixedLoc {
            x: 0,
            y: 0,
            z: 0,
            heading: 0,
        }),
        respawn_secs,
        respawn_random_secs: 0,
        chase_range: 0,
        db_save: false,
    };
    world.data.spawn_data.spawns.push(SpawnTemplate {
        banned_territories: Vec::new(),
        file: "Test.xml".to_string(),
        name: None,
        ai: None,
        parameters: Default::default(),
        territories: Vec::new(),
        groups: vec![SpawnGroup {
            picks_one_line: false,
            name: None,
            spawn_by_default: true,
            territories: Vec::new(),
            npcs: vec![npc],
        }],
    });
    world.data.spawn_data.spawns.len() - 1
}

fn minions_of(world: &mut World, master: i32) -> Vec<i32> {
    let mut out = Vec::new();
    world
        .objects
        .for_each_mut::<(&Npc, &MinionOf, &Vitals)>(|(n, m, v)| {
            if m.0 == master && !v.dead {
                out.push(n.object_id);
            }
        });
    out
}

fn kill(world: &mut World, oid: i32) {
    let v = world.objects.get_component_mut::<Vitals>(&oid).unwrap();
    v.cur_hp = 0.0;
    v.dead = true;
}

// ---------------------------------------------------------------------------
// Spawning.

#[test]
fn leader_spawns_its_declared_escort() {
    let (mut world, _db, _l) = minion_world();
    place_leader(&mut world, LEADER_ID);

    assert_eq!(
        minions_of(&mut world, LEADER_OID).len(),
        3,
        "count=3 means three minions"
    );
}

#[test]
fn a_player_sees_the_minions_that_appear_with_their_leader() {
    let (mut world, _db, _l) = minion_world();
    let mut rx = ingame_player(&mut world, CID, PLAYER, 100, 0, 0);
    drain(&mut rx);
    place_leader(&mut world, LEADER_ID);

    let seen = npcs_shown(&drain(&mut rx));
    for minion in minions_of(&mut world, LEADER_OID) {
        assert!(seen.contains(&minion));
    }
}

#[test]
fn minions_spawn_near_the_leader() {
    let (mut world, _db, _l) = minion_world();
    place_leader(&mut world, LEADER_ID);

    // Minions spawn within about 200 units of the leader, plus the collision radius.
    for oid in minions_of(&mut world, LEADER_OID) {
        let p = world
            .objects
            .get_component::<Position>(&oid)
            .copied()
            .unwrap();
        let dist = ((p.x as f64).powi(2) + (p.y as f64).powi(2)).sqrt();
        assert!(
            dist <= 400.0,
            "minion spawned {dist} away — should be in a ring around the leader"
        );
    }
}

#[test]
fn topping_up_does_not_overshoot_the_declared_count() {
    // `spawnMinions` spawns `count - alreadyAlive`, so calling it repeatedly
    // (which the respawn path does) must not stack extra minions.
    let (mut world, _db, _l) = minion_world();
    place_leader(&mut world, LEADER_ID);
    crate::game_loop::npc::minions::spawn_minions(&mut world, LEADER_OID);
    crate::game_loop::npc::minions::spawn_minions(&mut world, LEADER_OID);

    assert_eq!(
        minions_of(&mut world, LEADER_OID).len(),
        3,
        "still exactly three"
    );
}

#[test]
fn a_dead_leader_spawns_nothing() {
    let (mut world, _db, _l) = minion_world();
    add_test_npc(&mut world, LEADER_OID, LEADER_ID, "Monster", 20, 0, 0, 0);
    kill(&mut world, LEADER_OID);

    crate::game_loop::npc::minions::spawn_minions(&mut world, LEADER_OID);

    assert!(
        minions_of(&mut world, LEADER_OID).is_empty(),
        "a corpse doesn't call for an escort"
    );
}

// ---------------------------------------------------------------------------
// Respawn.

#[test]
fn an_ordinary_leaders_minion_does_not_come_back() {
    // Without a respawn time of their own, only the minions of a raid boss respawn.
    let (mut world, _db, _l) = minion_world();
    place_leader(&mut world, LEADER_ID);
    let victim = minions_of(&mut world, LEADER_OID)[0];
    kill(&mut world, victim);

    crate::game_loop::npc::minions::on_minion_die(&mut world, victim);
    advance_ticks(&mut world, 6000); // 10 min, well past any raid timer

    assert_eq!(
        minions_of(&mut world, LEADER_OID).len(),
        2,
        "no respawn for a plain leader's minion"
    );
}

#[test]
fn a_raid_leaders_minion_returns_after_the_configured_delay() {
    let (mut world, _db, _l) = minion_world();
    world.cfg.npc.raid_minion_respawn_time = 300_000; // 5 min, the dist value
    add_test_npc(
        &mut world,
        LEADER_OID,
        RAID_LEADER_ID,
        "Monster",
        20,
        0,
        0,
        0,
    );
    crate::game_loop::npc::minions::spawn_minions(&mut world, LEADER_OID);
    let victim = minions_of(&mut world, LEADER_OID)[0];
    kill(&mut world, victim);
    crate::game_loop::npc::minions::on_minion_die(&mut world, victim);

    advance_ticks(&mut world, 2000); // 200 s — not yet
    assert_eq!(minions_of(&mut world, LEADER_OID).len(), 1, "too early");

    advance_ticks(&mut world, 1500); // past 300 s total
    assert_eq!(
        minions_of(&mut world, LEADER_OID).len(),
        2,
        "the raid's escort is rebuilt"
    );
}

#[test]
fn a_custom_zero_override_beats_the_raid_default() {
    // A `CustomMinionsRespawnTime` of 0 means that the minion never respawns, even for a
    // raid boss.
    let (mut world, _db, _l) = minion_world();
    world
        .cfg
        .npc
        .custom_minions_respawn_time
        .insert(MINION_ID, 0);
    add_test_npc(
        &mut world,
        LEADER_OID,
        RAID_LEADER_ID,
        "Monster",
        20,
        0,
        0,
        0,
    );
    crate::game_loop::npc::minions::spawn_minions(&mut world, LEADER_OID);
    let victim = minions_of(&mut world, LEADER_OID)[0];
    kill(&mut world, victim);

    crate::game_loop::npc::minions::on_minion_die(&mut world, victim);
    advance_ticks(&mut world, 6000);

    assert_eq!(
        minions_of(&mut world, LEADER_OID).len(),
        1,
        "an explicit 0 override means gone for good"
    );
}

#[test]
fn no_respawn_once_the_leader_is_dead() {
    let (mut world, _db, _l) = minion_world();
    add_test_npc(
        &mut world,
        LEADER_OID,
        RAID_LEADER_ID,
        "Monster",
        20,
        0,
        0,
        0,
    );
    crate::game_loop::npc::minions::spawn_minions(&mut world, LEADER_OID);
    let victim = minions_of(&mut world, LEADER_OID)[0];
    kill(&mut world, victim);
    kill(&mut world, LEADER_OID);

    crate::game_loop::npc::minions::on_minion_die(&mut world, victim);
    advance_ticks(&mut world, 6000);

    assert_eq!(
        minions_of(&mut world, LEADER_OID).len(),
        1,
        "a dead leader rebuilds nothing"
    );
}

// ---------------------------------------------------------------------------
// Master death.

#[test]
fn a_raid_leaders_death_clears_its_escort() {
    let (mut world, _db, _l) = minion_world();
    add_test_npc(
        &mut world,
        LEADER_OID,
        RAID_LEADER_ID,
        "Monster",
        20,
        0,
        0,
        0,
    );
    crate::game_loop::npc::minions::spawn_minions(&mut world, LEADER_OID);
    assert_eq!(minions_of(&mut world, LEADER_OID).len(), 2);

    kill(&mut world, LEADER_OID);
    crate::game_loop::npc::minions::on_master_die(&mut world, LEADER_OID);

    assert!(
        minions_of(&mut world, LEADER_OID).is_empty(),
        "a dead raid boss takes its escort with it"
    );
}

#[test]
fn an_ordinary_leaders_escort_leaves_when_it_does_not_fight() {
    let (mut world, _db, _l) = minion_world();
    let _rx = ingame_player(&mut world, CID, PLAYER, 5000, 0, 0);
    place_leader(&mut world, LEADER_ID);
    let fighter = minions_of(&mut world, LEADER_OID)[0];
    combat::npc_receive_damage(&mut world, fighter, PLAYER, 10.0, true);

    combat::npc_receive_damage(&mut world, LEADER_OID, PLAYER, 5000.0, true);
    assert_eq!(
        minions_of(&mut world, LEADER_OID).len(),
        3,
        "C4 checks every 20 s"
    );
    let idle: Vec<i32> = minions_of(&mut world, LEADER_OID)
        .into_iter()
        .filter(|&oid| oid != fighter)
        .collect();
    for oid in idle {
        ai::set_active(&mut world, oid);
    }

    advance_ticks(&mut world, 200);
    assert_eq!(
        minions_of(&mut world, LEADER_OID),
        vec![fighter],
        "only the one that fights stays"
    );

    ai::set_active(&mut world, fighter);
    advance_ticks(&mut world, 200);
    assert!(minions_of(&mut world, LEADER_OID).is_empty());
}

#[test]
fn killing_only_the_leader_does_not_pile_up_escorts() {
    let (mut world, _db, _l) = minion_world();
    let _rx = ingame_player(&mut world, CID, PLAYER, 5000, 0, 0);
    let spawn_idx = add_spawn_line(&mut world, LEADER_ID, 45);
    game_loop::npc::spawn_one(&mut world, spawn_idx, 0, 0).expect("the leader");

    for _ in 0..3 {
        let leader = npcs_of(&mut world, LEADER_ID)[0];
        combat::npc_receive_damage(&mut world, leader, PLAYER, 5000.0, true);
        for oid in npcs_of(&mut world, MINION_ID) {
            ai::set_active(&mut world, oid);
        }
        advance_ticks(&mut world, 600);
    }

    assert_eq!(npcs_of(&mut world, LEADER_ID).len(), 1);
    assert_eq!(npcs_of(&mut world, MINION_ID).len(), 3);
}

#[test]
fn force_delete_minions_clears_an_ordinary_leaders_escort_too() {
    let (mut world, _db, _l) = minion_world();
    world.cfg.npc.force_delete_minions = true;
    place_leader(&mut world, LEADER_ID);
    kill(&mut world, LEADER_OID);

    crate::game_loop::npc::minions::on_master_die(&mut world, LEADER_OID);

    assert!(
        minions_of(&mut world, LEADER_OID).is_empty(),
        "ForceDeleteMinions overrides the raid-only rule"
    );
}

// ---------------------------------------------------------------------------
// Pack aggro.

#[test]
fn attacking_a_minion_pulls_in_the_leader_and_the_pack() {
    let (mut world, _db, _l) = minion_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    place_leader(&mut world, LEADER_ID);
    let pack = minions_of(&mut world, LEADER_OID);

    crate::game_loop::npc::minions::on_assist(&mut world, pack[0], PLAYER);

    assert!(
        hate_on(&world, LEADER_OID, PLAYER) > 0.0,
        "the leader joins in"
    );
    for oid in &pack {
        assert!(
            hate_on(&world, *oid, PLAYER) > 0.0,
            "every free minion joins in"
        );
    }
}

#[test]
fn attacking_the_leader_aggros_the_pack_harder_than_hitting_a_minion() {
    // The aggro is 10 when the leader was hit and 1 when a minion was hit.
    let (mut world, _db, _l) = minion_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    place_leader(&mut world, LEADER_ID);
    let pack = minions_of(&mut world, LEADER_OID);

    crate::game_loop::npc::minions::on_assist(&mut world, LEADER_OID, PLAYER);
    let via_leader = hate_on(&world, pack[0], PLAYER);

    // Reset and hit a minion instead.
    for oid in &pack {
        world
            .objects
            .get_component_mut::<AggroList>(oid)
            .unwrap()
            .0
            .clear();
        world
            .objects
            .get_component_mut::<NpcAi>(oid)
            .unwrap()
            .intention = NpcIntention::Active;
    }
    crate::game_loop::npc::minions::on_assist(&mut world, pack[0], PLAYER);
    let via_minion = hate_on(&world, pack[1], PLAYER);

    assert!(
        via_leader > via_minion,
        "hitting the leader should aggro the pack harder ({via_leader} vs {via_minion})"
    );
}

#[test]
fn a_raid_leader_multiplies_the_pack_aggro() {
    let (mut world, _db, _l) = minion_world();
    let _out = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_test_npc(
        &mut world,
        LEADER_OID,
        RAID_LEADER_ID,
        "Monster",
        20,
        0,
        0,
        0,
    );
    crate::game_loop::npc::minions::spawn_minions(&mut world, LEADER_OID);
    let pack = minions_of(&mut world, LEADER_OID);

    crate::game_loop::npc::minions::on_assist(&mut world, LEADER_OID, PLAYER);

    // 10 (leader struck) x10 (raid) = 100.
    assert_eq!(
        hate_on(&world, pack[0], PLAYER),
        100.0,
        "raid packs aggro ten times harder"
    );
}

// Raid bosses and their minions change targets.

fn rolls_left(world: &World) -> usize {
    world.forced_rolls.borrow().len()
}

/// A raid boss never switches target at random, and neither does an
/// ordinary monster's minion: neither even rolls.
#[test]
fn raid_bosses_and_ordinary_minions_never_switch_target() {
    use crate::game_loop::npc::ai::raid_target_chaos;
    let (mut world, _db, _l) = minion_world();
    add_test_npc(
        &mut world,
        LEADER_OID,
        RAID_LEADER_ID,
        "Monster",
        20,
        0,
        0,
        0,
    );
    world.forced_now_millis = Some(1_000_000);
    world.force_rolls([0, 0, 0]);
    for _ in 0..200 {
        assert!(!raid_target_chaos(&mut world, LEADER_OID));
    }
    assert_eq!(rolls_left(&world), 3, "the raid boss never rolled");

    let (mut world, _db, _l) = minion_world();
    place_leader(&mut world, LEADER_ID);
    let minion = minions_of(&mut world, LEADER_OID)[0];
    world.forced_now_millis = Some(1_000_000);
    world.force_rolls([0, 0, 0]);
    for _ in 0..200 {
        assert!(!raid_target_chaos(&mut world, minion));
    }
    assert_eq!(rolls_left(&world), 3, "the ordinary minion never rolled");
}

/// A raid minion checks every `MinionChaosTime` seconds: the first check only
/// arms the timer, each later one rolls a 1-in-3 chance.
#[test]
fn a_raid_minion_rolls_for_a_switch_every_minion_chaos_time() {
    use crate::game_loop::npc::ai::raid_target_chaos;
    let (mut world, _db, _l) = minion_world();
    world.cfg.npc.minion_chaos_time = 60;
    add_test_npc(
        &mut world,
        LEADER_OID,
        RAID_LEADER_ID,
        "Monster",
        20,
        0,
        0,
        0,
    );
    crate::game_loop::npc::minions::spawn_minions(&mut world, LEADER_OID);
    let minion = minions_of(&mut world, LEADER_OID)[0];
    world.force_rolls([1, 1]);

    world.forced_now_millis = Some(1_000_000);
    raid_target_chaos(&mut world, minion);
    assert_eq!(rolls_left(&world), 2, "the first check only arms the timer");

    world.forced_now_millis = Some(1_030_000);
    raid_target_chaos(&mut world, minion);
    assert_eq!(rolls_left(&world), 2, "30 s later: not yet");

    world.forced_now_millis = Some(1_060_000);
    raid_target_chaos(&mut world, minion);
    assert_eq!(rolls_left(&world), 1, "60 s later: one roll");
    assert_eq!(
        world
            .objects
            .get_component::<NpcAi>(&minion)
            .map(|ai| ai.next_chaos_millis),
        Some(1_120_000),
        "and the next check is another 60 s away"
    );
}

// ---------------------------------------------------------------------------
// Which lines of the spawn files are placed, and where.

/// Two lines in one group. The territory is 1000 units wide and its western half is banned.
fn add_two_line_group(world: &mut World, picks_one_line: bool) -> usize {
    use crate::data::spawn_data::{Territory, ZoneForm};
    let area = |max_x: i32| Territory {
        form: ZoneForm::Cuboid {
            x1: 0,
            x2: max_x,
            y1: 0,
            y2: 1000,
        },
        min_z: -500,
        max_z: 500,
    };
    let spawn_idx = add_spawn_line(world, MINION_ID, 60);
    let template = &mut world.data.spawn_data.spawns[spawn_idx];
    template.territories = vec![area(1000)];
    template.banned_territories = vec![area(500)];
    let group = &mut template.groups[0];
    group.picks_one_line = picks_one_line;
    group.npcs[0].loc = None;
    group.npcs.push(group.npcs[0].clone());
    spawn_idx
}

fn npcs_of_spawn(world: &mut World, spawn_idx: usize) -> Vec<(i32, i32)> {
    let mut found = Vec::new();
    world
        .objects
        .for_each_mut::<(&Npc, &crate::model::components::space::Position)>(|(npc, position)| {
            if npc.spawn_template == Some(spawn_idx) {
                found.push((npc.object_id, position.x));
            }
        });
    found
}

#[test]
fn a_random_group_places_one_line_at_a_time() {
    let (mut world, _db, _l) = minion_world();
    let whole_group = add_two_line_group(&mut world, false);
    let random_group = add_two_line_group(&mut world, true);
    crate::game_loop::npc::spawn_all(&mut world);
    assert_eq!(npcs_of_spawn(&mut world, whole_group).len(), 2);
    assert_eq!(npcs_of_spawn(&mut world, random_group).len(), 1);

    let (oid, _) = npcs_of_spawn(&mut world, random_group)[0];
    crate::game_loop::npc::despawn_npc_by_oid(&mut world, oid);
    crate::game_loop::npc::handle_npc_respawn(&mut world, random_group, 0, 0);
    assert_eq!(npcs_of_spawn(&mut world, random_group).len(), 1);
}

#[test]
fn nothing_spawns_inside_a_banned_area() {
    let (mut world, _db, _l) = minion_world();
    let spawn_idx = add_two_line_group(&mut world, false);
    world.data.spawn_data.spawns[spawn_idx].groups[0].npcs[0].count = 60;
    crate::game_loop::npc::spawn_all(&mut world);
    let placed = npcs_of_spawn(&mut world, spawn_idx);
    assert_eq!(placed.len(), 61);
    assert!(placed.iter().all(|&(_, x)| x > 500), "{placed:?}");
}

/// The aCis areas of Pagan Watcher Cerberon and Magus Kenishee. A quarter of Kenishee's
/// area has its ground at another height.
#[test]
fn a_random_spawn_point_has_ground_within_the_heights_of_its_area() {
    let dist_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../dist/game/");
    let (mut world, _db, _l) = minion_world();
    world.geo = std::sync::Arc::new(crate::geo::GeoEngine::load(
        &std::path::Path::new(dist_dir).join("data/geodata"),
    ));
    let spawn_data = crate::data::spawn_data::SpawnData::load_from(dist_dir);
    for boss_id in [25280, 25481] {
        let (template, group) = spawn_data
            .spawns
            .iter()
            .flat_map(|template| template.groups.iter().map(move |group| (template, group)))
            .find(|(_, group)| group.npcs.iter().any(|npc| npc.npc_id == boss_id))
            .unwrap();
        let mut template = template.clone();
        template.groups = vec![group.clone()];
        template.groups[0].npcs[0].npc_id = MINION_ID;
        template.groups[0].npcs[0].count = 50;
        template.groups[0].npcs[0].db_save = false;
        let heights = group.territories[0].min_z..=group.territories[0].max_z;
        let spawn_idx = world.data.spawn_data.spawns.len();
        world.data.spawn_data.spawns.push(template);
        crate::game_loop::npc::spawn_all(&mut world);

        let mut spawned = 0;
        world
            .objects
            .for_each_mut::<(&Npc, &crate::model::components::space::Position)>(
                |(npc, position)| {
                    if npc.spawn_template == Some(spawn_idx) {
                        spawned += 1;
                        assert!(heights.contains(&position.z), "{boss_id}: {position:?}");
                    }
                },
            );
        assert_eq!(spawned, 50);
    }
}

/// A caller with one reinforcement line of two NPCs in the same spawn.
fn add_caller_with_reinforcements(world: &mut World, leave_when_caller_returns: bool) -> usize {
    let spawn_idx = add_spawn_line(world, MINION_ID, 60);
    let template = &mut world.data.spawn_data.spawns[spawn_idx];
    template.ai = Some("CallsReinforcements".into());
    template
        .parameters
        .insert("caller".into(), MINION_ID.to_string());
    template.parameters.insert(
        "reinforcementsLeaveWhenCallerReturns".into(),
        leave_when_caller_returns.to_string(),
    );
    let mut reinforcements = template.groups[0].clone();
    reinforcements.name = Some("reinforcements".into());
    reinforcements.spawn_by_default = false;
    reinforcements.npcs[0].npc_id = REINFORCEMENT_ID;
    reinforcements.npcs[0].count = 2;
    reinforcements.npcs[0].respawn_secs = 0;
    template.groups.push(reinforcements);
    spawn_idx
}

#[test]
fn a_killed_caller_brings_reinforcements_once() {
    for leave_when_caller_returns in [false, true] {
        let (mut world, _db, _l) = minion_world();
        let spawn_idx = add_caller_with_reinforcements(&mut world, leave_when_caller_returns);
        crate::game_loop::npc::spawn_all(&mut world);
        assert_eq!(
            npcs_of_spawn(&mut world, spawn_idx).len(),
            1,
            "only the caller at first"
        );

        for _ in 0..2 {
            let caller = world.npcs_by_id[&MINION_ID].iter().copied().next().unwrap();
            world
                .objects
                .get_component_mut::<Vitals>(&caller)
                .unwrap()
                .dead = true;
            crate::game_loop::npc::handle_npc_decay(&mut world, caller);
            assert_eq!(
                npcs_of_spawn(&mut world, spawn_idx).len(),
                2,
                "topped up to two"
            );

            crate::game_loop::npc::handle_npc_respawn(&mut world, spawn_idx, 0, 0);
            let standing = if leave_when_caller_returns { 1 } else { 3 };
            assert_eq!(npcs_of_spawn(&mut world, spawn_idx).len(), standing);
        }
    }
}
