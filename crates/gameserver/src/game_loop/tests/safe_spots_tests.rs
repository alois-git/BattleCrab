//! Raid bosses that jump onto the players they cannot reach.

use super::grand_boss_fixtures::place_of;
use super::*;

use crate::game_loop::npc::minions::{MinionOf, Minions};
use crate::game_loop::safe_spots;
use crate::geo::region::{REGION_CELLS_X, REGION_CELLS_Y};
use crate::geo::{
    GeoEngine, NSWE_EAST, NSWE_NORTH, NSWE_SOUTH, NSWE_WEST, synthetic_region,
};

const PLAYER: i32 = 9960;
const CID: u32 = 1;
const BOSS: i32 = NPC_OID + 60;
const MINION: i32 = BOSS + 1;
const SERVITOR: i32 = BOSS + 2;
const RAID_BOSS_NPC: i32 = 39980;
const BENOM: i32 = 29054;
const QUEEN_ANT: i32 = 29001;
const SECOND: u64 = 10;

const BOSS_CELL: (i32, i32) = (1000, 1000);
/// The middle of a rock with steep sides, 200 high.
const ROCK_CELL: (i32, i32) = (1040, 1000);
const ROCK_HALF_WIDTH_CELLS: i32 = 12;
/// Behind a long wall that ends 60 cells to the south.
const BEHIND_WALL_CELL: (i32, i32) = (960, 1000);
const WALL_CELL_X: i32 = 980;

fn is_steep(cell_x: i32, cell_y: i32) -> bool {
    let from_rock_x = (cell_x - ROCK_CELL.0).abs();
    let from_rock_y = (cell_y - ROCK_CELL.1).abs();
    let is_wall = cell_x == WALL_CELL_X && (940..1060).contains(&cell_y);
    is_wall || from_rock_x.max(from_rock_y) == ROCK_HALF_WIDTH_CELLS
}

fn ground(cell_x: i32, cell_y: i32) -> (i16, u8) {
    if is_steep(cell_x, cell_y) {
        return (200, 0);
    }
    let is_on_rock = (cell_x - ROCK_CELL.0).abs() < ROCK_HALF_WIDTH_CELLS
        && (cell_y - ROCK_CELL.1).abs() < ROCK_HALF_WIDTH_CELLS;
    let exits = [
        (NSWE_EAST, 1, 0),
        (NSWE_WEST, -1, 0),
        (NSWE_SOUTH, 0, 1),
        (NSWE_NORTH, 0, -1),
    ]
    .into_iter()
    .filter(|&(_, dx, dy)| !is_steep(cell_x + dx, cell_y + dy))
    .fold(0, |exits, (exit, _, _)| exits | exit);
    (if is_on_rock { 200 } else { 0 }, exits)
}

fn cell_place(world: &World, (cell_x, cell_y): (i32, i32), z: i32) -> (i32, i32, i32) {
    (
        world.geo.get_world_x(11 * REGION_CELLS_X + cell_x),
        world.geo.get_world_y(10 * REGION_CELLS_Y + cell_y),
        z,
    )
}

struct Fight {
    world: World,
    path_requests: std::sync::mpsc::Receiver<PathRequest>,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    _player_rx: UnboundedReceiver<bytes::Bytes>,
}

fn fight(boss_npc_id: i32, type_name: &str, player_cell: (i32, i32), player_z: i32) -> Fight {
    let (mut world, _db, _link) = combat_test_world();
    let mut engine = GeoEngine::empty();
    engine.set_region(11, 10, synthetic_region(ground));
    world.geo = Arc::new(engine);
    world.path_finding = 1;
    let (tx, path_requests) = std::sync::mpsc::channel();
    world.path = tx;

    let mut template = crate::data::npc_data::default_template(boss_npc_id);
    template.type_name = type_name.into();
    template.level = 20;
    template.base_hp_max = 100_000.0;
    template.base_run_spd = 150.0;
    template.base_atk_range = 40;
    world.data.npc_data.insert_for_test(template);
    let (x, y, z) = cell_place(&world, BOSS_CELL, 0);
    add_test_npc(&mut world, BOSS, boss_npc_id, type_name, 20, x, y, z);
    make_sturdy(&mut world, BOSS);

    let (x, y, z) = cell_place(&world, player_cell, player_z);
    let _player_rx = ingame_player(&mut world, CID, PLAYER, x, y, z);
    make_sturdy(&mut world, PLAYER);
    Fight {
        world,
        path_requests,
        _db,
        _link,
        _player_rx,
    }
}

fn make_sturdy(world: &mut World, oid: i32) {
    let vitals = world.objects.get_component_mut::<Vitals>(&oid).unwrap();
    vitals.max_hp = 1_000_000;
    vitals.cur_hp = 900_000.0;
}

impl Fight {
    /// The whole loop, with the real path search in place of its thread.
    fn run(&mut self, ticks: u64) {
        for _ in 0..ticks {
            advance_world(&mut self.world, 1);
            for request in requests(&self.path_requests) {
                let path = crate::geo::path::find_path(
                    &self.world.geo,
                    &crate::geo::path::PathConfig::default(),
                    request.from,
                    request.to,
                    request.playable,
                );
                let answer = crate::geo::worker::PathEvent {
                    seq: request.seq,
                    client_id: request.client_id,
                    object_id: request.object_id,
                    to: request.to,
                    path,
                };
                handle_path_result(&mut self.world, answer);
            }
        }
    }

    fn hit(&mut self, victim: i32, attacker: i32) {
        combat::npc_receive_damage(&mut self.world, victim, attacker, 10.0, true);
    }

    /// The player hits the boss once a second.
    fn hit_for(&mut self, seconds: u64) {
        for _ in 0..seconds {
            self.hit(BOSS, PLAYER);
            self.run(SECOND);
        }
    }

    fn boss_is_with_player(&self) -> bool {
        let (boss, player) = (place_of(&self.world, BOSS), place_of(&self.world, PLAYER));
        (boss.0 - player.0).abs() <= 16
            && (boss.1 - player.1).abs() <= 16
            && (boss.2 - player.2).abs() <= 16
    }

    fn move_player(&mut self, cell: (i32, i32), z: i32) {
        let (x, y, z) = cell_place(&self.world, cell, z);
        crate::game_loop::death::teleport_player(&mut self.world, PLAYER, x, y, z);
    }

    fn failed_searches(&self) -> u32 {
        let ai = self.world.objects.get_component::<NpcAi>(&BOSS);
        ai.unwrap().failed_path_searches
    }
}

fn boss_reaches_player_on_rock(boss_npc_id: i32, type_name: &str) -> bool {
    let mut fight = fight(boss_npc_id, type_name, ROCK_CELL, 200);
    fight.hit_for(25);
    fight.boss_is_with_player()
}

#[test]
fn a_raid_boss_jumps_onto_a_player_on_a_rock() {
    let mut fight = fight(RAID_BOSS_NPC, "RaidBoss", ROCK_CELL, 200);
    fight.hit_for(6);
    assert!(!fight.boss_is_with_player(), "it first looks for a way");
    fight.hit_for(12);
    assert!(fight.boss_is_with_player());
}

#[test]
fn only_the_bosses_with_the_c4_raid_script_jump() {
    assert!(boss_reaches_player_on_rock(RAID_BOSS_NPC, "RaidBoss"));
    assert!(!boss_reaches_player_on_rock(QUEEN_ANT, "GrandBoss"));
    assert!(!boss_reaches_player_on_rock(BENOM, "RaidBoss"));
    assert!(!boss_reaches_player_on_rock(39981, "Monster"));
}

/// Around the wall the boss walks. It never jumps.
#[test]
fn a_boss_walks_to_a_player_behind_a_corner() {
    let mut fight = fight(RAID_BOSS_NPC, "RaidBoss", BEHIND_WALL_CELL, 0);
    let mut last = place_of(&fight.world, BOSS);
    for _ in 0..30 * SECOND {
        if fight.world.tick.is_multiple_of(SECOND) {
            fight.hit(BOSS, PLAYER);
        }
        fight.run(1);
        let place = place_of(&fight.world, BOSS);
        let step = f64::from(place.0 - last.0).hypot(f64::from(place.1 - last.1));
        assert!(step < 60.0, "a jump of {step} units");
        assert!(fight.failed_searches() <= 10);
        last = place;
    }
}

/// A short stay on the rock is forgotten once the boss can reach the player.
#[test]
fn a_reachable_target_resets_the_count() {
    let mut fight = fight(RAID_BOSS_NPC, "RaidBoss", ROCK_CELL, 200);
    fight.hit_for(6);
    assert!(fight.failed_searches() >= 3);
    fight.move_player((BOSS_CELL.0, BOSS_CELL.1 + 40), 0);
    fight.hit_for(3);
    assert_eq!(fight.failed_searches(), 0);
}

fn set_failed_searches(fight: &mut Fight, count: u32) {
    let ai = fight.world.objects.get_component_mut::<NpcAi>(&BOSS);
    ai.unwrap().failed_path_searches = count;
}

#[test]
fn a_boss_does_not_jump_where_it_cannot_stand() {
    let is_brought_along = |prepare: &dyn Fn(&mut Fight)| {
        let mut fight = fight(RAID_BOSS_NPC, "RaidBoss", ROCK_CELL, 200);
        fight.hit(BOSS, PLAYER);
        prepare(&mut fight);
        set_failed_searches(&mut fight, 11);
        fight.hit(BOSS, PLAYER);
        fight.boss_is_with_player()
    };
    assert!(is_brought_along(&|_| {}));
    assert!(!is_brought_along(&|fight| {
        let position = fight.world.objects.get_component_mut::<Position>(&PLAYER);
        position.unwrap().z = 900;
    }), "a player in the air");
    assert!(!is_brought_along(&|fight| {
        fight.world.objects.add_components(&PLAYER, model::components::space::InstanceId(7));
    }), "a player in another instance");
    assert!(!is_brought_along(&|fight| {
        let (x, y, _) = cell_place(&fight.world, (1020, 1000), 0);
        Arc::get_mut(&mut fight.world.geo).unwrap().doors.register(
            1,
            [x - 10, x + 10, x + 10, x - 10],
            [y - 300, y - 300, y + 300, y + 300],
            -100,
            300,
            false,
        );
    }), "a player behind a closed door");
}

#[test]
fn a_hit_on_a_minion_can_also_make_the_boss_jump() {
    let mut fight = fight(RAID_BOSS_NPC, "RaidBoss", ROCK_CELL, 200);
    let (x, y, z) = place_of(&fight.world, BOSS);
    add_test_npc(&mut fight.world, MINION, 39982, "Monster", 20, x, y, z);
    make_sturdy(&mut fight.world, MINION);
    fight.world.objects.add_components(&MINION, MinionOf(BOSS));
    fight.world.objects.add_components(&BOSS, Minions(vec![MINION]));
    fight.hit(BOSS, PLAYER);

    set_failed_searches(&mut fight, 20);
    fight.world.force_roll(12);
    fight.hit(MINION, PLAYER);
    assert!(!fight.boss_is_with_player(), "20 is not more than 8 + 12");
    fight.world.force_roll(11);
    fight.hit(MINION, PLAYER);
    assert!(fight.boss_is_with_player());
}

#[test]
fn a_boss_jumps_onto_a_healer_it_hates_most_but_cannot_reach() {
    let mut fight = fight(RAID_BOSS_NPC, "RaidBoss", ROCK_CELL, 200);
    fight.hit(BOSS, PLAYER);
    set_failed_searches(&mut fight, 10);
    safe_spots::on_spell_seen(&mut fight.world, BOSS, PLAYER);
    assert!(!fight.boss_is_with_player());

    set_failed_searches(&mut fight, 11);
    const HEAL: i32 = 90_002;
    fight.world.data.skill_data.insert_for_test(Skill {
        id: HEAL,
        level: 1,
        target_type: model::skill::target::TargetType::Self_,
        effect_point: 100,
        ..Default::default()
    });
    let skills = fight.world.objects.get_component_mut::<SkillBook>(&PLAYER);
    skills.unwrap().0.insert(HEAL, 1);
    let body = magic_skill_use_body(HEAL, false);
    handle_request_magic_skill_use(&mut fight.world, CID, &body);
    advance_ticks(&mut fight.world, 30);
    assert!(fight.boss_is_with_player());
}

/// A boss next to the player at a real place of the world, without geodata.
fn fight_at(place: (i32, i32, i32)) -> Fight {
    let mut fight = fight(RAID_BOSS_NPC, "RaidBoss", BOSS_CELL, 0);
    let world = &mut fight.world;
    world.geo = Arc::new(GeoEngine::empty());
    world.data.zone_data = crate::data::zone_data::ZoneData::load_from(crate::data::DIST_GAME);
    let (x, y, z) = place;
    crate::game_loop::npc::relocate_npc(world, BOSS, x, y, z, 0);
    crate::game_loop::death::teleport_player(world, PLAYER, x + 100, y, z);
    fight
}

#[test]
fn a_boss_that_was_lured_into_town_goes_home() {
    const GIRAN: (i32, i32, i32) = (82698, 148638, -3473);
    let home = (GIRAN.0, GIRAN.1 + 9000, GIRAN.2);
    let mut fight = fight_at(GIRAN);
    let npc = fight.world.objects.get_component_mut::<model::npc::Npc>(&BOSS);
    npc.unwrap().spawn_loc = home;

    fight.hit(BOSS, PLAYER);
    assert_eq!(place_of(&fight.world, BOSS), home);
    let hate = super::grand_boss_fixtures::hate_of(&fight.world, BOSS, PLAYER);
    assert_eq!(hate, 0.0, "it forgot the fight");
}

#[test]
fn a_boss_does_not_jump_out_of_its_lair() {
    const SAILREN_LAIR: (i32, i32, i32) = (27549, -6638, -2008);
    let jumps_after_player_moved = |moved_x: i32| {
        let mut fight = fight_at(SAILREN_LAIR);
        fight.hit(BOSS, PLAYER);
        let (x, y, z) = SAILREN_LAIR;
        crate::game_loop::death::teleport_player(&mut fight.world, PLAYER, x + moved_x, y, z);
        set_failed_searches(&mut fight, 11);
        fight.hit(BOSS, PLAYER);
        fight.boss_is_with_player()
    };
    assert!(jumps_after_player_moved(300));
    assert!(!jumps_after_player_moved(6000));
}

fn spawn_servitor_next_to_boss(world: &mut World) {
    let (x, y, z) = place_of(world, BOSS);
    add_test_npc(world, SERVITOR, 39983, "Servitor", 20, x + 40, y, z);
    world.objects.add_components(
        &SERVITOR,
        model::components::summons::ServitorOf {
            owner_object_id: PLAYER,
            reference_skill: 0,
            expires_at_tick: u64::MAX,
            life_time_secs: 0,
            following: true,
            defending: false,
            consume_item_id: 0,
            consume_item_count: 0,
            next_consume_tick: u64::MAX,
        },
    );
    world.objects.add_components(
        &PLAYER,
        model::components::summons::SummonRef {
            servitor: Some(SERVITOR),
            ..Default::default()
        },
    );
}

#[test]
fn the_master_of_a_servitor_cannot_stay_away_from_the_boss() {
    let hate = |fight: &Fight, target: i32| {
        super::grand_boss_fixtures::hate_of(&fight.world, BOSS, target)
    };
    for (distance_in_cells, is_pulled) in [(90, false), (100, true)] {
        let cell = (BOSS_CELL.0, BOSS_CELL.1 + distance_in_cells);
        let mut fight = fight(RAID_BOSS_NPC, "RaidBoss", cell, 0);
        spawn_servitor_next_to_boss(&mut fight.world);
        fight.hit(BOSS, SERVITOR);
        assert_eq!(fight.boss_is_with_player(), is_pulled);
        let master_share = hate(&fight, PLAYER) / hate(&fight, SERVITOR);
        assert!((master_share - 0.1).abs() < 0.001, "{master_share}");
    }
}

#[test]
fn a_stray_boss_returns_home_half_the_time() {
    let mut fight = fight(RAID_BOSS_NPC, "RaidBoss", (1300, 1000), 0);
    let world = &mut fight.world;
    let home = cell_place(world, (960, 1100), 0);
    let away = place_of(world, BOSS);
    let npc = world.objects.get_component_mut::<model::npc::Npc>(&BOSS);
    npc.unwrap().spawn_loc = home;
    world.boss_spawn_refs.insert(RAID_BOSS_NPC, (0, 0, 0));

    world.force_roll(1);
    safe_spots::handle_home_check(world);
    assert_eq!(place_of(world, BOSS), away);

    ai_intention_test(world, BOSS, NpcIntention::Attack);
    world.force_roll(0);
    safe_spots::handle_home_check(world);
    world.clear_forced_rolls();
    assert_eq!(place_of(world, BOSS), away, "it is fighting");

    ai_intention_test(world, BOSS, NpcIntention::Active);
    world.force_roll(0);
    safe_spots::handle_home_check(world);
    assert_eq!(place_of(world, BOSS), home);
}

#[test]
fn the_home_check_runs_every_minute_after_the_boot() {
    let mut fight = fight(RAID_BOSS_NPC, "RaidBoss", (1300, 1000), 0);
    let world = &mut fight.world;
    crate::game_loop::boss_respawn::resolve_boot(world, Vec::new());
    world.boss_spawn_refs.insert(RAID_BOSS_NPC, (0, 0, 0));
    let home = cell_place(world, (960, 1100), 0);
    let npc = world.objects.get_component_mut::<model::npc::Npc>(&BOSS);
    npc.unwrap().spawn_loc = home;
    advance_ticks(world, 59 * SECOND);
    assert_ne!(place_of(world, BOSS), home);
    for _ in 0..20 {
        advance_ticks(world, 60 * SECOND);
    }
    assert_eq!(place_of(world, BOSS), home);
}
