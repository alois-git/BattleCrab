//! The Seven Signs dungeons: the gatekeepers, who may stay inside at a period
//! change and at login, summoning out of a dungeon, the dungeon guards, and
//! the scripts that read the seals.

use super::*;
use crate::game_loop::seven_signs::dungeons;
use crate::model::components::space::Position;
use crate::model::seven_signs::{Cabal, Period, Seal};

const CID: u32 = 1;
const PLAYER: i32 = 100;
const GATEKEEPER: i32 = 700;
/// Gatekeeper Ziggurat of the Necropolis of Sacrifice: its `OTHER` list's
/// first location is the necropolis entrance.
const SACRIFICE_GATEKEEPER: i32 = 31095;
const SACRIFICE_ENTRANCE: (i32, i32) = (-41570, 209785);
const GUARD: i32 = 701;
const CRYPT_GUARDIAN: i32 = 21248;
const GUARD_SEND_OFF: (i32, i32, i32) = (137453, 79665, -3696);
const MONDAY_MS: i64 = 1_797_811_200_000;

struct Dungeon {
    world: World,
    rx: UnboundedReceiver<bytes::Bytes>,
    _db: db::CmdRx,
}

impl Dungeon {
    fn new(period: Period) -> Self {
        let (mut world, db, _link) = quest_test_world();
        world.data.teleporters = crate::data::TeleporterData::load_from(crate::data::DIST_GAME);
        let rx = ingame_player(&mut world, CID, PLAYER, 0, 0, 0);
        set_level(&mut world, PLAYER, 40);
        add_test_npc(
            &mut world,
            GATEKEEPER,
            SACRIFICE_GATEKEEPER,
            "DungeonGatekeeper",
            70,
            50,
            0,
            0,
        );
        world.seven_signs.loaded = true;
        world.seven_signs.period = period;
        Dungeon { world, rx, _db: db }
    }

    fn link(&mut self, command: &str) -> Vec<Vec<u8>> {
        drain(&mut self.rx);
        bypass_from_open_page(&mut self.world, CID, &format!("npc_{GATEKEEPER}_{command}"));
        drain(&mut self.rx)
    }

    fn sign(&mut self, cabal: Cabal) {
        self.world.seven_signs.sign_up(PLAYER, cabal, Seal::Avarice);
    }

    fn inside(&self) -> bool {
        dungeons::is_in_dungeon(&self.world, PLAYER)
    }

    fn put_inside(&mut self) {
        dungeons::set_in_dungeon(&mut self.world, PLAYER, true);
    }

    fn position(&self) -> (i32, i32) {
        let p = self
            .world
            .objects
            .get_component::<Position>(&PLAYER)
            .unwrap();
        (p.x, p.y)
    }
}

fn page(file: &str) -> String {
    std::fs::read_to_string(format!(
        "{}data/html/seven_signs/{file}",
        crate::data::DIST_GAME
    ))
    .unwrap()
}

fn same_page(served: &str, expected: &str) -> bool {
    let squash = |s: &str| s.split_whitespace().collect::<String>();
    squash(served) == squash(expected)
}

#[test]
fn an_unsigned_player_is_refused_the_necropolis_during_the_competition() {
    let mut dungeon = Dungeon::new(Period::Competition);
    let out = dungeon.link("necro 0");
    let served = out.iter().find_map(|p| decode_npc_html(p)).expect("a page");
    assert!(same_page(&served, &page("necro_no.htm")));
    assert!(!dungeon.inside());
}

#[test]
fn a_signed_player_enters_and_leaves_through_the_gatekeeper() {
    let mut dungeon = Dungeon::new(Period::Competition);
    dungeon.sign(Cabal::Dusk);
    dungeon.link("necro 0");
    assert!(dungeon.inside());
    assert_eq!(dungeon.position(), SACRIFICE_ENTRANCE);
    // Back beside the gatekeeper, as at the exit gatekeeper inside.
    crate::game_loop::death::handle_appearing(&mut dungeon.world, CID);
    crate::game_loop::death::teleport_player(&mut dungeon.world, PLAYER, 0, 0, 0);
    crate::game_loop::death::handle_appearing(&mut dungeon.world, CID);
    dungeon.link("exit 0");
    assert!(!dungeon.inside());
}

#[test]
fn alt_open_necropolis_lets_anyone_in() {
    let mut dungeon = Dungeon::new(Period::Competition);
    dungeon.world.cfg.feature.seven_signs_open_necropolises = true;
    dungeon.link("necro 0");
    assert!(dungeon.inside());
}

#[test]
fn after_the_competition_the_seal_decides_who_enters() {
    let mut dungeon = Dungeon::new(Period::SealValidation);
    let world = &mut dungeon.world;
    world
        .seven_signs
        .sign_up(PLAYER, Cabal::Dusk, Seal::Avarice);
    assert!(
        dungeons::can_enter(world, PLAYER, Seal::Avarice),
        "nobody holds Avarice"
    );
    world.seven_signs.seal_owners[Seal::Avarice.index()] = Cabal::Dawn;
    assert!(!dungeons::can_enter(world, PLAYER, Seal::Avarice));
    assert!(dungeons::can_enter(world, PLAYER, Seal::Gnosis));
    world.seven_signs.period = Period::Recruiting;
    world.seven_signs.players.clear();
    assert!(
        dungeons::can_enter(world, PLAYER, Seal::Avarice),
        "open to all while recruiting"
    );
}

#[test]
fn the_seal_validation_sends_the_losers_out() {
    let mut dungeon = Dungeon::new(Period::Results);
    dungeon.world.forced_now_millis = Some(MONDAY_MS);
    dungeon.sign(Cabal::Dusk);
    dungeon.world.seven_signs.dawn_stone_score = 100;
    dungeon.put_inside();
    drain(&mut dungeon.rx);
    crate::game_loop::seven_signs::handle_period_change(&mut dungeon.world);
    assert_eq!(dungeon.world.seven_signs.period, Period::SealValidation);
    assert!(!dungeon.inside());
    let said = drain(&mut dungeon.rx);
    assert!(
        said.iter()
            .any(|p| contains_utf16(p, "due to the beginning of the Seal Validation period"))
    );
}

#[test]
fn the_winners_stay_inside() {
    let mut dungeon = Dungeon::new(Period::Results);
    dungeon.world.forced_now_millis = Some(MONDAY_MS);
    dungeon.sign(Cabal::Dawn);
    dungeon.world.seven_signs.dawn_stone_score = 100;
    dungeon.put_inside();
    crate::game_loop::seven_signs::handle_period_change(&mut dungeon.world);
    assert!(dungeon.inside());
}

/// During the competition, the players who signed up are sent out, not the others.
#[test]
fn the_competition_sends_out_only_the_players_who_did_not_sign_up() {
    let mut dungeon = Dungeon::new(Period::Recruiting);
    dungeon.world.forced_now_millis = Some(MONDAY_MS);
    dungeon.sign(Cabal::Dawn);
    dungeon.put_inside();
    crate::game_loop::seven_signs::handle_period_change(&mut dungeon.world);
    assert_eq!(dungeon.world.seven_signs.period, Period::Competition);
    assert!(dungeon.inside(), "signed up");

    let mut dungeon = Dungeon::new(Period::Recruiting);
    dungeon.world.forced_now_millis = Some(MONDAY_MS);
    dungeon.put_inside();
    crate::game_loop::seven_signs::handle_period_change(&mut dungeon.world);
    assert!(!dungeon.inside(), "not signed up");
}

#[test]
fn logging_in_inside_without_a_side_sends_the_player_to_town() {
    let mut dungeon = Dungeon::new(Period::Competition);
    dungeon.put_inside();
    dungeons::on_enter_world(&mut dungeon.world, PLAYER);
    assert!(!dungeon.inside());

    let mut dungeon = Dungeon::new(Period::Competition);
    dungeon.sign(Cabal::Dusk);
    dungeon.put_inside();
    dungeons::on_enter_world(&mut dungeon.world, PLAYER);
    assert!(dungeon.inside());
}

#[test]
fn from_inside_only_a_signed_player_can_be_summoned() {
    let mut dungeon = Dungeon::new(Period::Competition);
    let friend = 200;
    let _friend_rx = ingame_player(&mut dungeon.world, 2, friend, 0, 0, 0);
    dungeon.put_inside();
    assert!(dungeons::blocks_summon(&dungeon.world, PLAYER, friend));
    dungeon
        .world
        .seven_signs
        .sign_up(friend, Cabal::Dawn, Seal::Gnosis);
    assert!(!dungeons::blocks_summon(&dungeon.world, PLAYER, friend));
    dungeons::set_in_dungeon(&mut dungeon.world, PLAYER, false);
    dungeon.world.seven_signs.players.clear();
    assert!(
        !dungeons::blocks_summon(&dungeon.world, PLAYER, friend),
        "outside, no check"
    );
}

fn guard_world(period: Period) -> Dungeon {
    let mut dungeon = Dungeon::new(period);
    let template = crate::data::spawn_data::SpawnTemplate {
        banned_territories: Vec::new(),
        name: Some("ssq13_2420_ssq01".into()),
        file: "test.xml".into(),
        ai: None,
        parameters: [
            ("SSQLoserTeleport", "2"),
            ("SSQTelPosX", "137453"),
            ("SSQTelPosY", "79665"),
            ("SSQTelPosZ", "-3696"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect(),
        territories: Vec::new(),
        groups: Vec::new(),
    };
    dungeon.world.data.spawn_data.spawns.push(template);
    let index = dungeon.world.data.spawn_data.spawns.len() - 1;
    add_test_npc(
        &mut dungeon.world,
        GUARD,
        CRYPT_GUARDIAN,
        "Monster",
        70,
        0,
        50,
        0,
    );
    dungeon
        .world
        .objects
        .get_component_mut::<crate::model::npc::Npc>(&GUARD)
        .unwrap()
        .spawn_template = Some(index);
    dungeon
}

#[test]
fn a_dungeon_guard_sends_an_unsigned_attacker_out_during_the_competition() {
    let mut dungeon = guard_world(Period::Competition);
    crate::game_loop::quests::dispatch::notify_attack(
        &mut dungeon.world,
        PLAYER,
        GUARD,
        CRYPT_GUARDIAN,
        None,
        false,
    );
    assert_eq!(dungeon.position(), (GUARD_SEND_OFF.0, GUARD_SEND_OFF.1));
}

#[test]
fn a_dungeon_guard_lets_the_seal_holders_be() {
    let mut dungeon = guard_world(Period::SealValidation);
    dungeon.world.seven_signs.seal_owners[Seal::Gnosis.index()] = Cabal::Dawn;
    dungeon.sign(Cabal::Dawn);
    crate::game_loop::quests::dispatch::notify_attack(
        &mut dungeon.world,
        PLAYER,
        GUARD,
        CRYPT_GUARDIAN,
        None,
        false,
    );
    assert_eq!(dungeon.position(), (0, 0));

    let mut dungeon = guard_world(Period::SealValidation);
    dungeon.world.seven_signs.seal_owners[Seal::Gnosis.index()] = Cabal::Dawn;
    dungeon.sign(Cabal::Dusk);
    crate::game_loop::quests::dispatch::notify_attack(
        &mut dungeon.world,
        PLAYER,
        GUARD,
        CRYPT_GUARDIAN,
        None,
        false,
    );
    assert_eq!(dungeon.position(), (GUARD_SEND_OFF.0, GUARD_SEND_OFF.1));
}

#[test]
fn a_guard_without_spawn_parameters_guards_nothing() {
    let mut dungeon = Dungeon::new(Period::Competition);
    add_test_npc(
        &mut dungeon.world,
        GUARD,
        CRYPT_GUARDIAN,
        "Monster",
        70,
        0,
        50,
        0,
    );
    crate::game_loop::quests::dispatch::notify_attack(
        &mut dungeon.world,
        PLAYER,
        GUARD,
        CRYPT_GUARDIAN,
        None,
        false,
    );
    assert_eq!(dungeon.position(), (0, 0));
}

/// Casts a buff on the player, with the guard at this height, and returns where the player
/// is afterwards.
fn position_after_a_cast_with_the_guard_at(guard_z: i32) -> (i32, i32) {
    const SOME_BUFF: i32 = 1040;
    let mut dungeon = guard_world(Period::Competition);
    dungeon
        .world
        .objects
        .get_component_mut::<Position>(&GUARD)
        .unwrap()
        .z = guard_z;
    let buff = crate::model::skill::Skill {
        id: SOME_BUFF,
        level: 1,
        target_type: crate::model::skill::target::TargetType::Self_,
        hit_time: 100,
        activate_rate: -1,
        ..Default::default()
    };
    dungeon.world.data.skill_data.insert_for_test(buff.clone());
    crate::game_loop::skills::cast::begin_cast(
        &mut dungeon.world,
        PLAYER,
        PLAYER,
        &buff,
        1,
        100,
        0,
        0,
    );
    advance_ticks(&mut dungeon.world, 20);
    dungeon.position()
}

/// The Disciple's Necropolis lies 2000 units below the Fields of Massacre.
#[test]
fn a_dungeon_guard_does_not_see_a_cast_on_the_field_above_it() {
    assert_eq!(position_after_a_cast_with_the_guard_at(-2000), (0, 0));
    assert_eq!(
        position_after_a_cast_with_the_guard_at(0),
        (GUARD_SEND_OFF.0, GUARD_SEND_OFF.1)
    );
}
