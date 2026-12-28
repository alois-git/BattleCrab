//! Raid bosses and their minions that jump onto the players they cannot reach.

use super::grand_boss_fixtures::place_of;
use super::*;

use crate::game_loop::npc::minions::{MinionOf, Minions};
use crate::game_loop::safe_spots;
use crate::geo::region::{REGION_CELLS_X, REGION_CELLS_Y};
use crate::geo::{GeoEngine, NSWE_EAST, NSWE_NORTH, NSWE_SOUTH, NSWE_WEST, synthetic_region};

const PLAYER: i32 = 9960;
const OTHER_PLAYER: i32 = 9961;
const CID: u32 = 1;
const BOSS: i32 = NPC_OID + 60;
const MINION: i32 = BOSS + 1;
const SERVITOR: i32 = BOSS + 2;
const OTHER_MINION: i32 = BOSS + 3;
const RAID_BOSS_NPC: i32 = 39980;
const MINION_NPC: i32 = 39982;
const IXION: i32 = 29040;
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
    player_rx: UnboundedReceiver<bytes::Bytes>,
    other_player_rx: Option<UnboundedReceiver<bytes::Bytes>>,
}

fn insert_template(world: &mut World, npc_id: i32, type_name: &str) {
    let mut template = crate::data::npc_data::default_template(npc_id);
    template.type_name = type_name.into();
    template.level = 20;
    template.base_hp_max = 100_000.0;
    template.base_run_spd = 150.0;
    template.base_atk_range = 40;
    world.data.npc_data.insert_for_test(template);
}

fn fight(boss_npc_id: i32, type_name: &str, player_cell: (i32, i32), player_z: i32) -> Fight {
    let (mut world, _db, _link) = combat_test_world();
    let mut engine = GeoEngine::empty();
    engine.set_region(11, 10, synthetic_region(ground));
    world.geo = Arc::new(engine);
    world.path_finding = 1;
    let (tx, path_requests) = std::sync::mpsc::channel();
    world.path = tx;

    insert_template(&mut world, boss_npc_id, type_name);
    let (x, y, z) = cell_place(&world, BOSS_CELL, 0);
    add_test_npc(&mut world, BOSS, boss_npc_id, type_name, 20, x, y, z);
    make_sturdy(&mut world, BOSS);

    let (x, y, z) = cell_place(&world, player_cell, player_z);
    let player_rx = ingame_player(&mut world, CID, PLAYER, x, y, z);
    make_sturdy(&mut world, PLAYER);
    Fight {
        world,
        path_requests,
        _db,
        _link,
        player_rx,
        other_player_rx: None,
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
        self.hit_victim_for(BOSS, seconds);
    }

    fn hit_victim_for(&mut self, victim: i32, seconds: u64) {
        for _ in 0..seconds {
            self.hit(victim, PLAYER);
            self.run(SECOND);
        }
    }

    fn boss_is_with_player(&self) -> bool {
        self.is_with(BOSS, PLAYER)
    }

    fn is_with(&self, npc: i32, other: i32) -> bool {
        let (npc, other) = (place_of(&self.world, npc), place_of(&self.world, other));
        (npc.0 - other.0).abs() <= 16
            && (npc.1 - other.1).abs() <= 16
            && (npc.2 - other.2).abs() <= 16
    }

    /// A minion of the boss, next to it.
    fn add_minion(&mut self, minion: i32, minion_npc_id: i32) {
        let world = &mut self.world;
        insert_template(world, minion_npc_id, "Monster");
        let (x, y, z) = place_of(world, BOSS);
        add_test_npc(world, minion, minion_npc_id, "Monster", 20, x, y + 50, z);
        make_sturdy(world, minion);
        world.objects.add_components(&minion, MinionOf(BOSS));
        match world.objects.get_component_mut::<Minions>(&BOSS) {
            Some(roster) => roster.0.push(minion),
            None => world.objects.add_components(&BOSS, Minions(vec![minion])),
        }
    }

    fn add_other_player(&mut self, cell: (i32, i32), z: i32) {
        let (x, y, z) = cell_place(&self.world, cell, z);
        self.other_player_rx = Some(ingame_player(&mut self.world, 2, OTHER_PLAYER, x, y, z));
        make_sturdy(&mut self.world, OTHER_PLAYER);
    }

    fn add_hate(&mut self, npc: i32, target: i32, hate: f64) {
        crate::game_loop::npc::minions::add_hate(&mut self.world, npc, target, hate);
    }

    fn hate(&self, npc: i32, target: i32) -> f64 {
        super::grand_boss_fixtures::hate_of(&self.world, npc, target)
    }

    fn set_player_level(&mut self, level: i32) {
        let player = self.world.objects.get_component_mut::<Player>(&PLAYER);
        player.unwrap().level = level;
    }

    /// 8 AI turns without a way are 9 searches of the C4 server, and 9 are 11.
    fn set_failed_ai_turns(&mut self, npc: i32, turns: u32) {
        let ai = self.world.objects.get_component_mut::<NpcAi>(&npc);
        ai.unwrap().failed_path_searches = turns;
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
}

#[test]
fn an_ordinary_monster_jumps_onto_a_player_on_a_rock() {
    assert!(boss_reaches_player_on_rock(39981, "Monster"));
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

/// A fight in which the boss and its minion hate the player on the rock.
fn fight_with_minion() -> Fight {
    let mut fight = fight(RAID_BOSS_NPC, "RaidBoss", ROCK_CELL, 200);
    fight.add_minion(MINION, MINION_NPC);
    fight.hit(BOSS, PLAYER);
    fight.hit(MINION, PLAYER);
    fight
}

#[test]
fn a_minion_jumps_onto_a_player_on_a_rock() {
    let mut fight = fight(RAID_BOSS_NPC, "RaidBoss", ROCK_CELL, 200);
    fight.add_minion(MINION, MINION_NPC);
    fight.hit_victim_for(MINION, 6);
    assert!(!fight.is_with(MINION, PLAYER), "it first looks for a way");
    fight.hit_victim_for(MINION, 12);
    assert!(fight.is_with(MINION, PLAYER));
}

#[test]
fn only_the_minions_with_the_c4_script_jump() {
    let minion_jumps = |boss_npc_id: i32, type_name: &str| {
        let mut fight = fight(boss_npc_id, type_name, ROCK_CELL, 200);
        fight.add_minion(MINION, MINION_NPC);
        fight.hit_victim_for(MINION, 25);
        fight.is_with(MINION, PLAYER)
    };
    assert!(minion_jumps(RAID_BOSS_NPC, "RaidBoss"));
    assert!(minion_jumps(IXION, "RaidBoss"));
    assert!(!minion_jumps(QUEEN_ANT, "GrandBoss"));
    assert!(!minion_jumps(BENOM, "RaidBoss"));
    assert!(
        minion_jumps(39981, "Monster"),
        "an ordinary pack has the ordinary rule"
    );
}

fn make_healer(world: &mut World, npc_id: i32) {
    const BOSS_SHIELD: (i32, i32) = (4212, 1);
    let mut template = world.data.npc_data.get(npc_id).unwrap().clone();
    template.skill_list.push(BOSS_SHIELD);
    world.data.npc_data.insert_for_test(template);
}

#[test]
fn a_healer_minion_never_jumps() {
    let is_brought_along = |is_healer: bool| {
        let mut fight = fight_with_minion();
        if is_healer {
            make_healer(&mut fight.world, MINION_NPC);
        }
        fight.set_failed_ai_turns(MINION, 30);
        fight.hit(MINION, PLAYER);
        safe_spots::on_spell_seen(&mut fight.world, MINION, PLAYER);
        fight.is_with(MINION, PLAYER)
    };
    assert!(is_brought_along(false));
    assert!(!is_brought_along(true));
}

/// The minions with the C4 script `raid_healer`, except those of the shadows of
/// Halisha, which are no raid minions here.
#[test]
fn the_healer_minions_are_the_ones_of_c4() {
    const C4_HEALERS: [i32; 45] = [
        25008, 25017, 25021, 25030, 25045, 25052, 25074, 25080, 25100, 25135, 25144, 25160, 25167,
        25174, 25183, 25203, 25227, 25236, 25239, 25278, 25287, 25292, 25313, 25321, 25359, 25368,
        25377, 25396, 25400, 25417, 25422, 25432, 25449, 25452, 25455, 25458, 25465, 25480, 25483,
        25525, 29031, 29039, 29043, 29057, 29064,
    ];
    let npc_data = crate::data::npc_data::NpcData::load_from(crate::data::DIST_GAME);
    let mut healers: Vec<i32> = npc_data
        .iter()
        .filter(|template| template.type_name == "RaidBoss")
        .flat_map(|boss| boss.minions.iter().map(|minion| minion.npc_id))
        .filter(|&minion| safe_spots::is_healer(npc_data.get(minion).unwrap()))
        .collect();
    healers.sort_unstable();
    healers.dedup();
    assert_eq!(healers, C4_HEALERS);
}

#[test]
fn a_boss_that_is_hit_goes_to_the_attacker_and_not_to_its_top_target() {
    let mut fight = fight(RAID_BOSS_NPC, "RaidBoss", ROCK_CELL, 200);
    fight.add_other_player((BOSS_CELL.0, BOSS_CELL.1 + 20), 0);
    fight.hit(BOSS, PLAYER);
    fight.add_hate(BOSS, OTHER_PLAYER, 1_000_000.0);
    fight.set_failed_ai_turns(BOSS, 9);
    fight.hit(BOSS, PLAYER);
    assert!(fight.boss_is_with_player());
    assert_eq!(fight.hate(BOSS, OTHER_PLAYER), 1_000_000.0);
}

#[test]
fn a_boss_that_jumps_away_from_a_far_top_target_keeps_its_hate() {
    let hate_of_one_hit = |failed_ai_turns: u32| {
        let mut fight = fight(RAID_BOSS_NPC, "RaidBoss", ROCK_CELL, 200);
        fight.add_other_player((BOSS_CELL.0, BOSS_CELL.1 + 80), 0);
        fight.add_hate(BOSS, OTHER_PLAYER, 1_000_000.0);
        fight.set_failed_ai_turns(BOSS, failed_ai_turns);
        fight.hit(BOSS, PLAYER);
        assert_eq!(fight.boss_is_with_player(), failed_ai_turns == 9);
        assert_eq!(fight.hate(BOSS, OTHER_PLAYER), 1_000_000.0);
        fight.hate(BOSS, PLAYER)
    };
    assert_eq!(hate_of_one_hit(9), 2.0 * hate_of_one_hit(8));
}

#[test]
fn a_monster_that_hates_nobody_only_jumps_if_it_is_a_boss_that_is_hit() {
    const TOO_HIGH_LEVEL: i32 = 40;
    for victim in [BOSS, MINION] {
        let mut fight = fight(RAID_BOSS_NPC, "RaidBoss", ROCK_CELL, 200);
        fight.add_minion(MINION, MINION_NPC);
        fight.set_player_level(TOO_HIGH_LEVEL);
        for npc in [BOSS, MINION] {
            ai_intention_test(&mut fight.world, npc, NpcIntention::Attack);
            fight.set_failed_ai_turns(npc, 30);
        }
        fight.hit(victim, PLAYER);
        assert_eq!(fight.hate(victim, PLAYER), 0.0, "it cursed and forgot them");
        assert_eq!(fight.is_with(BOSS, PLAYER), victim == BOSS);
        assert!(!fight.is_with(MINION, PLAYER));
    }
}

#[test]
fn a_minion_goes_to_its_near_top_target() {
    let mut fight = fight_with_minion();
    fight.add_other_player((BOSS_CELL.0, BOSS_CELL.1 + 20), 0);
    fight.add_hate(MINION, OTHER_PLAYER, 1_000_000.0);
    fight.set_failed_ai_turns(MINION, 9);
    fight.hit(MINION, PLAYER);
    assert!(fight.is_with(MINION, OTHER_PLAYER));
    assert!(fight.hate(MINION, PLAYER) > 0.0);
}

#[test]
fn a_hit_on_a_minion_makes_the_pack_forget_a_far_top_target() {
    let mut fight = fight_with_minion();
    fight.add_other_player((BOSS_CELL.0, BOSS_CELL.1 + 80), 0);
    for npc in [BOSS, MINION] {
        fight.add_hate(npc, OTHER_PLAYER, 1_000_000.0);
        fight.set_failed_ai_turns(npc, 30);
    }
    fight.hit(MINION, PLAYER);
    for npc in [BOSS, MINION] {
        assert!(fight.is_with(npc, PLAYER));
        assert_eq!(fight.hate(npc, OTHER_PLAYER), 0.0);
        assert!(fight.hate(npc, PLAYER) > 0.0);
    }
}

/// The other members of the pack wait for 8 to 20 failed searches.
#[test]
fn the_minion_that_is_hit_waits_for_ten_failed_searches_and_the_others_for_a_random_number() {
    let jumps = |victim: i32, failed_ai_turns: u32, roll: i32| {
        let mut fight = fight_with_minion();
        fight.add_minion(OTHER_MINION, MINION_NPC);
        fight.add_hate(OTHER_MINION, PLAYER, 100.0);
        fight.set_failed_ai_turns(MINION, failed_ai_turns);
        fight.world.force_roll(roll);
        fight.hit(victim, PLAYER);
        fight.is_with(MINION, PLAYER)
    };
    assert!(!jumps(MINION, 8, 0));
    assert!(jumps(MINION, 9, 12));
    for victim in [BOSS, OTHER_MINION] {
        assert!(!jumps(victim, 8, 1));
        assert!(jumps(victim, 8, 0));
        assert!(!jumps(victim, 16, 12));
        assert!(jumps(victim, 17, 12));
    }
}

#[test]
fn a_hit_on_a_minion_can_also_make_the_boss_jump() {
    let boss_jumps = |failed_ai_turns: u32| {
        let mut fight = fight_with_minion();
        fight.set_failed_ai_turns(BOSS, failed_ai_turns);
        fight.world.force_roll(12);
        fight.hit(MINION, PLAYER);
        fight.boss_is_with_player()
    };
    assert!(!boss_jumps(16), "19 searches are not more than 8 + 12");
    assert!(boss_jumps(17));
}

/// Its C4 script has no answer to a hit on a minion.
#[test]
fn ixion_only_jumps_when_he_is_hit_himself() {
    let mut fight = fight(IXION, "RaidBoss", ROCK_CELL, 200);
    fight.add_minion(MINION, MINION_NPC);
    fight.hit(BOSS, PLAYER);
    fight.set_failed_ai_turns(BOSS, 30);
    fight.hit(MINION, PLAYER);
    assert!(!fight.boss_is_with_player());
    fight.hit(BOSS, PLAYER);
    assert!(fight.boss_is_with_player());
}

#[test]
fn a_jump_only_needs_a_living_target_in_the_same_instance() {
    let are_brought_along = |prepare: &dyn Fn(&mut Fight)| {
        let mut fight = fight_with_minion();
        prepare(&mut fight);
        fight.set_failed_ai_turns(BOSS, 30);
        fight.set_failed_ai_turns(MINION, 30);
        safe_spots::on_hit(&mut fight.world, BOSS, PLAYER, 10.0);
        let (x, y, _) = place_of(&fight.world, PLAYER);
        [BOSS, MINION].map(|npc| place_of(&fight.world, npc) == (x, y, 200))
    };
    let (both, none) = ([true, true], [false, false]);
    assert_eq!(are_brought_along(&|_| {}), both);
    assert_eq!(
        are_brought_along(&|fight| {
            let position = fight.world.objects.get_component_mut::<Position>(&PLAYER);
            position.unwrap().z = 900;
        }),
        both,
        "they land on the ground below a player in the air"
    );
    assert_eq!(
        are_brought_along(&|fight| {
            let (x, y, _) = cell_place(&fight.world, (1020, 1000), 0);
            Arc::get_mut(&mut fight.world.geo).unwrap().doors.register(
                1,
                [x - 10, x + 10, x + 10, x - 10],
                [y - 300, y - 300, y + 300, y + 300],
                -100,
                300,
                false,
            );
        }),
        both,
        "a player behind a closed door"
    );
    assert_eq!(
        are_brought_along(&|fight| {
            fight
                .world
                .objects
                .add_components(&PLAYER, model::components::space::InstanceId(7));
        }),
        none,
        "a player in another instance"
    );
    assert_eq!(
        are_brought_along(&|fight| {
            fight
                .world
                .objects
                .get_component_mut::<Vitals>(&PLAYER)
                .unwrap()
                .dead = true;
        }),
        none,
        "a dead player"
    );
}

/// The next hit can bring them back before the AI has found its target in reach.
#[test]
fn a_jump_does_not_reset_the_count() {
    let mut fight = fight_with_minion();
    for npc in [BOSS, MINION] {
        fight.set_failed_ai_turns(npc, 30);
        fight.hit(npc, PLAYER);
    }
    fight.add_other_player((BOSS_CELL.0, BOSS_CELL.1 + 20), 0);
    fight.hit(BOSS, OTHER_PLAYER);
    assert!(fight.is_with(BOSS, OTHER_PLAYER));

    fight.hit_for(3);
    assert_eq!(fight.failed_searches(), 0);
}

#[test]
fn a_jump_keeps_the_heading_and_ends_the_cast_the_swing_and_the_walk() {
    use model::components::combat::{AttackState, Casting};
    let mut fight = fight_with_minion();
    let world = &mut fight.world;
    let (x, y, z) = place_of(world, MINION);
    crate::game_loop::npc::ai::move_npc_to(world, MINION, x, y + 400, z);
    world
        .objects
        .get_component_mut::<Position>(&MINION)
        .unwrap()
        .heading = 12_345;
    let cast = model::CastState {
        skill_id: 4212,
        skill_level: 1,
        skill_sub_level: 0,
        target_object_id: MINION,
        seq: 1,
        launched: false,
        cancel_ms: 5000,
        cool_ms: 0,
        ..Default::default()
    };
    world.objects.add_components(&MINION, Casting(cast));
    let swing_seq = |world: &World| {
        let swing = world.objects.get_component::<AttackState>(&MINION);
        swing.unwrap().swing_seq
    };
    let swing_seq_before = swing_seq(world);
    world
        .objects
        .add_components(&PLAYER, model::components::combat::TargetRef(Some(MINION)));
    drain(&mut fight.player_rx);

    fight.set_failed_ai_turns(MINION, 9);
    fight.hit(MINION, PLAYER);
    let world = &fight.world;
    assert!(fight.is_with(MINION, PLAYER));
    assert_eq!(
        world
            .objects
            .get_component::<Position>(&MINION)
            .unwrap()
            .heading,
        12_345
    );
    assert!(!world.objects.has_component::<Casting>(&MINION));
    assert!(
        !world
            .objects
            .has_component::<model::components::space::Movement>(&MINION)
    );
    assert_ne!(swing_seq(world), swing_seq_before);

    let packets = drain(&mut fight.player_rx);
    let count = |opcode: u8| packets.iter().filter(|packet| packet[0] == opcode).count();
    assert_eq!(count(server_packets::opcodes::TELEPORT_TO_LOCATION), 1);
    assert_eq!(
        count(server_packets::opcodes::DELETE_OBJECT),
        0,
        "the player keeps its target"
    );
}

fn failed_searches_after_disabling_the_boss(effect_flags: u32) -> u32 {
    let mut fight = fight_with_minion();
    fight.set_failed_ai_turns(BOSS, 30);
    fight.world.objects.add_components(
        &BOSS,
        Buffs(vec![model::skill::active_buff::ActiveBuff {
            abnormal_type: "ROOT".into(),
            effect_flags,
            ..test_buff()
        }]),
    );
    fight.run(2 * SECOND);
    fight.failed_searches()
}

#[test]
fn a_monster_that_cannot_move_forgets_its_failed_searches() {
    use model::skill::effect_flag::{BLOCK_ACTIONS, ROOTED};
    assert_eq!(failed_searches_after_disabling_the_boss(ROOTED), 0);
    assert_eq!(failed_searches_after_disabling_the_boss(BLOCK_ACTIONS), 0);
    assert!(failed_searches_after_disabling_the_boss(0) > 30);
}

/// The boss of a minion has no leader itself, so it does not do this in C4.
#[test]
fn a_minion_jumps_onto_a_healer_it_hates_most_but_cannot_reach() {
    let mut fight = fight_with_minion();
    fight.set_failed_ai_turns(MINION, 8);
    safe_spots::on_spell_seen(&mut fight.world, MINION, PLAYER);
    assert!(!fight.is_with(MINION, PLAYER));

    fight.set_failed_ai_turns(BOSS, 30);
    fight.set_failed_ai_turns(MINION, 9);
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
    assert!(fight.is_with(MINION, PLAYER));
    assert!(!fight.boss_is_with_player());
}

#[test]
fn a_spell_only_brings_a_wounded_minion_to_its_top_target() {
    let jumps = |prepare: &dyn Fn(&mut Fight)| {
        let mut fight = fight_with_minion();
        fight.set_failed_ai_turns(MINION, 9);
        prepare(&mut fight);
        safe_spots::on_spell_seen(&mut fight.world, MINION, PLAYER);
        fight.is_with(MINION, PLAYER)
    };
    assert!(jumps(&|_| {}));
    assert!(!jumps(&|fight| {
        let vitals = fight
            .world
            .objects
            .get_component_mut::<Vitals>(&MINION)
            .unwrap();
        vitals.cur_hp = f64::from(vitals.max_hp);
    }));
    assert!(!jumps(&|fight| {
        fight.add_other_player((BOSS_CELL.0, BOSS_CELL.1 + 20), 0);
        fight.add_hate(MINION, OTHER_PLAYER, 1_000_000.0);
    }));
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
fn a_pack_that_was_lured_into_town_goes_home() {
    const GIRAN: (i32, i32, i32) = (82698, 148638, -3473);
    let home = (GIRAN.0, GIRAN.1 + 9000, GIRAN.2);
    let set_home = |fight: &mut Fight, npc: i32| {
        let npc = fight
            .world
            .objects
            .get_component_mut::<model::npc::Npc>(&npc);
        npc.unwrap().spawn_loc = home;
    };
    let mut alone = fight_at(GIRAN);
    set_home(&mut alone, BOSS);
    alone.hit(BOSS, PLAYER);
    assert_eq!(place_of(&alone.world, BOSS), home);
    assert!(
        alone.hate(BOSS, PLAYER) > 0.0,
        "a boss without minions still hates them"
    );

    for victim in [BOSS, MINION] {
        let mut pack = fight_at(GIRAN);
        pack.add_minion(MINION, MINION_NPC);
        for npc in [BOSS, MINION] {
            set_home(&mut pack, npc);
        }
        pack.hit(victim, PLAYER);
        for npc in [BOSS, MINION] {
            assert_eq!(place_of(&pack.world, npc), home);
            assert_eq!(pack.hate(npc, PLAYER), 0.0, "it forgot the fight");
        }
    }
}

#[test]
fn a_boss_also_jumps_out_of_its_lair() {
    const SAILREN_LAIR: (i32, i32, i32) = (27549, -6638, -2008);
    let mut fight = fight_at(SAILREN_LAIR);
    fight.hit(BOSS, PLAYER);
    let (x, y, z) = SAILREN_LAIR;
    crate::game_loop::death::teleport_player(&mut fight.world, PLAYER, x + 6000, y, z);
    fight.set_failed_ai_turns(BOSS, 9);
    fight.hit(BOSS, PLAYER);
    assert!(fight.boss_is_with_player());
}

#[test]
fn every_minute_the_idle_minions_far_from_their_boss_are_teleported_to_it() {
    let is_called_back = |cells_away: i32, prepare: &dyn Fn(&mut Fight)| {
        let mut fight = fight(RAID_BOSS_NPC, "RaidBoss", (1300, 1000), 0);
        fight.add_minion(MINION, MINION_NPC);
        let (x, y, z) = cell_place(&fight.world, (BOSS_CELL.0, BOSS_CELL.1 - cells_away), 0);
        crate::game_loop::npc::relocate_npc(&mut fight.world, MINION, x, y, z, 0);
        ai_intention_test(&mut fight.world, MINION, NpcIntention::Active);
        fight.world.boss_spawn_refs.insert(RAID_BOSS_NPC, (0, 0, 0));
        prepare(&mut fight);
        safe_spots::handle_home_check(&mut fight.world);
        fight.is_with(MINION, BOSS)
    };
    assert!(is_called_back(32, &|_| {}));
    assert!(!is_called_back(31, &|_| {}));
    assert!(!is_called_back(32, &|fight| {
        ai_intention_test(&mut fight.world, MINION, NpcIntention::Attack);
    }));
    assert!(!is_called_back(32, &|fight| {
        fight
            .world
            .objects
            .get_component_mut::<Vitals>(&BOSS)
            .unwrap()
            .dead = true;
    }));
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
