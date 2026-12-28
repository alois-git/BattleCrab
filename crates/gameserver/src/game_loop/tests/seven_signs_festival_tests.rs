//! The Festival of Darkness: signing up with a guide, a festival run, the
//! blood offerings, registering a score, and the checks on participants.

use super::*;
use crate::game_loop::seven_signs::festival;
use crate::model::components::space::Position;
use crate::model::festival::{FestivalStep, LEVEL_SCORES, OFFERING_ID};
use crate::model::seven_signs::{Cabal, Period, Seal};
use crate::network::server_packets::sm_ids;

const LEADER: i32 = 100;
const MEMBERS: [i32; 5] = [100, 101, 102, 103, 104];
/// Festival Guide of the Dawn, level 31 or lower.
const DAWN_GUIDE_31: i32 = 31127;
const GUIDE: i32 = 700;
const BLUE_STONE: i32 = 6360;
const ANCIENT_ADENA: i32 = 5575;
const DAWN_ARENA_31: i32 = 20;
const MONDAY_MS: i64 = 1_797_811_200_000;

struct Oracle {
    world: World,
    rxs: Vec<UnboundedReceiver<bytes::Bytes>>,
    next_item_oid: i32,
    _db: db::CmdRx,
}

impl Oracle {
    /// Five level-30 Dawn players in one party led by [`LEADER`], beside a
    /// Dawn guide, during the competition.
    fn new() -> Self {
        let (mut world, db, _link) = quest_test_world();
        world.data.item_data = dist::items_owned();
        world.data.npc_data = dist::npcs_owned();
        world.forced_now_millis = Some(MONDAY_MS + 3_600_000);
        let mut rxs = Vec::new();
        for (index, &member) in MEMBERS.iter().enumerate() {
            let rx = ingame_player(
                &mut world,
                index as u32 + 1,
                member,
                100 * index as i32,
                0,
                0,
            );
            set_level(&mut world, member, 30);
            rxs.push(rx);
        }
        add_test_npc(
            &mut world,
            GUIDE,
            DAWN_GUIDE_31,
            "FestivalGuide",
            70,
            0,
            50,
            0,
        );
        world.seven_signs.loaded = true;
        world.seven_signs.period = Period::Competition;
        world.seven_signs.current_cycle = 1;
        world.seven_signs.next_period_change_ms = MONDAY_MS + 7 * 86_400_000;
        for &member in &MEMBERS {
            world
                .seven_signs
                .sign_up(member, Cabal::Dawn, Seal::Avarice);
        }
        festival::apply_loaded(&mut world, Vec::new());
        festival::start_at_boot(&mut world);
        let mut oracle = Oracle {
            world,
            rxs,
            next_item_oid: 9000,
            _db: db,
        };
        oracle.form_party(&MEMBERS);
        oracle
    }

    fn form_party(&mut self, members: &[i32]) {
        use crate::model::components::social::PartyRef;
        use crate::model::party::{LootRule, Party};
        let party_id = self.world.next_party_id;
        self.world.next_party_id += 1;
        let mut party = Party::new(members[0], LootRule::FindersKeepers, 0);
        party.members.extend_from_slice(&members[1..]);
        self.world.parties.insert(party_id, party);
        for &member in members {
            self.world
                .objects
                .add_components(&member, PartyRef(party_id));
        }
    }

    fn give(&mut self, player: i32, item_id: i32, count: i64) {
        self.next_item_oid += 1;
        give_item(&mut self.world, player, self.next_item_oid, item_id, count);
    }

    fn rx(&mut self, player: i32) -> &mut UnboundedReceiver<bytes::Bytes> {
        let index = MEMBERS.iter().position(|&m| m == player).unwrap();
        &mut self.rxs[index]
    }

    fn link(&mut self, player: i32, command: &str) -> Vec<Vec<u8>> {
        drain(self.rx(player));
        let client_id = MEMBERS.iter().position(|&m| m == player).unwrap() as u32 + 1;
        bypass_from_open_page(&mut self.world, client_id, &format!("npc_{GUIDE}_{command}"));
        drain(self.rx(player))
    }

    fn link_page(&mut self, player: i32, command: &str) -> Option<String> {
        self.link(player, command)
            .iter()
            .find_map(|p| decode_npc_html(p))
    }

    /// Sign the party up with blue stones.
    fn sign_up(&mut self) {
        self.give(LEADER, BLUE_STONE, 900);
        self.link(LEADER, "Festival 2 6360");
    }

    fn step(&mut self, step: FestivalStep) {
        let generation = self.world.festival.manager_generation;
        festival::handle_step(&mut self.world, step, generation);
    }

    /// From the start of a cycle to the monsters' first spawn.
    fn open_arenas(&mut self) {
        festival::start_manager(&mut self.world);
        self.step(FestivalStep::Run);
        self.step(FestivalStep::SignUpOver);
        self.step(FestivalStep::FirstSpawn);
    }

    /// Back beside the guide, from the arena.
    fn walk_to_guide(&mut self, player: i32) {
        crate::game_loop::combat::death::restart::teleport_player(&mut self.world, player, 0, 0, 0);
    }

    fn position(&self, player: i32) -> (i32, i32) {
        let p = self
            .world
            .objects
            .get_component::<Position>(&player)
            .unwrap();
        (p.x, p.y)
    }
}

fn page(file: &str) -> String {
    std::fs::read_to_string(format!(
        "{}data/html/seven_signs/festival/{file}",
        crate::data::DIST_GAME
    ))
    .unwrap_or_else(|_| panic!("{file} ships"))
    .replace("%objectId%", &GUIDE.to_string())
    .replace("%festivalType%", "Level 31 or lower")
}

fn same_page(served: &str, expected: &str) -> bool {
    let squash = |s: &str| s.split_whitespace().collect::<String>();
    squash(served) == squash(expected)
}

fn texts(out: &[Vec<u8>]) -> Vec<String> {
    out.iter().filter_map(|p| system_message_text(p)).collect()
}

#[test]
fn the_leader_signs_the_party_up_by_paying_seal_stones() {
    let mut oracle = Oracle::new();
    let fee_page = oracle
        .link_page(LEADER, "Festival 1")
        .expect("the fee page");
    assert!(fee_page.contains("900 blue seal stones"), "{fee_page}");
    assert!(fee_page.contains("540 green seal stones"));
    assert!(fee_page.contains("270 red seal stones"));

    oracle.give(LEADER, BLUE_STONE, 1000);
    let paid = oracle
        .link_page(LEADER, "Festival 2 6360")
        .expect("the paid page");
    assert!(same_page(&paid, &page("festival_2e.htm")));
    assert_eq!(count_of_item(&oracle.world, LEADER, BLUE_STONE), 100);
    assert!(festival::is_participant(&oracle.world, 103));
    assert_eq!(
        oracle.world.seven_signs.festival_accumulated_bonus[0],
        900 * 3,
        "the stones go to the level range's bonus at their Ancient Adena value"
    );
    let again = oracle.link_page(LEADER, "Festival 1").expect("a page");
    assert!(
        same_page(&again, &page("festival_2f.htm")),
        "already signed up"
    );
}

/// CT_0 let the second payer replace the party that had already paid.
#[test]
fn a_paid_place_cannot_be_taken_over() {
    let mut oracle = Oracle::new();
    oracle.sign_up();
    oracle.form_party(&[101, 102]);
    oracle.give(101, BLUE_STONE, 900);
    let out = oracle.link(101, "Festival 2 6360");
    assert!(
        texts(&out)
            .iter()
            .any(|t| t == "A party has already signed up for this festival.")
    );
    assert_eq!(count_of_item(&oracle.world, 101, BLUE_STONE), 900);
    assert!(festival::is_participant(&oracle.world, LEADER));
}

#[test]
fn the_fee_is_refused_once_the_festival_has_started() {
    let mut oracle = Oracle::new();
    oracle.world.festival.initialized = true;
    oracle.give(LEADER, BLUE_STONE, 900);
    oracle.link(LEADER, "Festival 2 6360");
    assert_eq!(count_of_item(&oracle.world, LEADER, BLUE_STONE), 900);
    assert!(!festival::is_participant(&oracle.world, LEADER));
}

#[test]
fn only_a_full_party_of_the_guides_side_and_level_can_sign_up() {
    let mut oracle = Oracle::new();
    let not_leader = oracle.link_page(101, "Festival 1").expect("a page");
    assert!(same_page(&not_leader, &page("festival_2c.htm")));

    set_level(&mut oracle.world, 102, 32);
    let too_high = oracle.link_page(LEADER, "Festival 1").expect("a page");
    assert!(same_page(&too_high, &page("festival_2d.htm")), "{too_high}");
    set_level(&mut oracle.world, 102, 30);

    oracle
        .world
        .seven_signs
        .players
        .get_mut(&103)
        .unwrap()
        .cabal = Cabal::Dusk;
    let out = oracle.link(LEADER, "Festival 1");
    let name = crate::game_loop::social::char_names::char_name_by_id(&oracle.world, 103);
    assert!(texts(&out).contains(&format!(
        "{name} does not belong to the cabal of this Oracle."
    )));
    oracle
        .world
        .seven_signs
        .players
        .get_mut(&103)
        .unwrap()
        .cabal = Cabal::Dawn;

    let party_id =
        crate::game_loop::party::command_channel::party_id_of(&oracle.world, LEADER).unwrap();
    oracle
        .world
        .parties
        .get_mut(&party_id)
        .unwrap()
        .members
        .retain(|&m| m != 104);
    let too_few = oracle.link_page(LEADER, "Festival 1").expect("a page");
    assert!(same_page(
        &too_few,
        &page("festival_2b.htm").replace("%minFestivalPartyMembers%", "5")
    ));

    oracle.world.seven_signs.period = Period::SealValidation;
    let closed = oracle.link_page(LEADER, "Festival 1").expect("a page");
    assert!(same_page(&closed, &page("festival_2a.htm")));
}

#[test]
fn a_festival_takes_the_party_into_the_arena_and_back() {
    let mut oracle = Oracle::new();
    oracle.sign_up();
    oracle.give(102, OFFERING_ID, 3);
    let before = oracle.position(102);
    oracle.open_arenas();

    assert!(oracle.world.festival.initialized);
    assert!(oracle.world.festival.in_progress);
    let arena = &oracle.world.festival.arenas[&DAWN_ARENA_31];
    assert!(arena.witch_oid.is_some(), "the witch is out");
    assert!(!arena.monsters.is_empty(), "the first monsters are out");
    let (x, y) = oracle.position(102);
    let start = arena.start;
    assert!(
        (x - start.0).abs() < 400 && (y - start.1).abs() < 400,
        "inside the arena"
    );
    assert_eq!(
        count_of_item(&oracle.world, 102, OFFERING_ID),
        0,
        "stray offerings are destroyed"
    );

    for step in [
        FestivalStep::FirstSwarm,
        FestivalStep::SecondSpawn,
        FestivalStep::SecondSwarm,
        FestivalStep::ChestSpawn,
    ] {
        oracle.step(step);
    }
    drain(oracle.rx(102));
    oracle.step(FestivalStep::End);
    let out = drain(oracle.rx(102));
    assert!(!oracle.world.festival.initialized && !oracle.world.festival.in_progress);
    assert!(
        oracle.world.festival.arenas[&DAWN_ARENA_31]
            .monsters
            .is_empty()
    );
    let (x, y) = oracle.position(102);
    assert!(
        (x - before.0).abs() < 100 && (y - before.1).abs() < 100,
        "back where they stood"
    );
    assert!(
        texts(&out)
            .iter()
            .any(|t| t.starts_with("The festival has ended."))
    );
    assert_eq!(
        oracle.world.festival.dawn_previous[&0]
            .as_ref()
            .map(Vec::len),
        Some(5),
        "the party may now register its score"
    );
    assert!(oracle.world.festival.dawn_participants.is_empty());
}

#[test]
fn a_kill_gives_the_party_leader_blood_offerings_and_the_spot_refills() {
    let mut oracle = Oracle::new();
    oracle.sign_up();
    oracle.open_arenas();
    let monster = oracle.world.festival.arenas[&DAWN_ARENA_31].monsters[0]
        .oid
        .unwrap();

    festival::on_monster_killed(&mut oracle.world, monster, Some(103));
    assert_eq!(count_of_item(&oracle.world, LEADER, OFFERING_ID), 1);
    assert_eq!(count_of_item(&oracle.world, 103, OFFERING_ID), 0);

    let generation = oracle.world.festival.arenas[&DAWN_ARENA_31].generation;
    festival::handle_respawn(&mut oracle.world, DAWN_ARENA_31, 0, generation);
    let refilled = oracle.world.festival.arenas[&DAWN_ARENA_31].monsters[0]
        .oid
        .unwrap();
    assert_ne!(refilled, monster);
    assert!(oracle.world.festival.monster_spots.contains_key(&refilled));

    oracle.step(FestivalStep::End);
    festival::handle_respawn(&mut oracle.world, DAWN_ARENA_31, 0, generation);
    assert!(
        oracle.world.festival.arenas[&DAWN_ARENA_31]
            .monsters
            .is_empty(),
        "no respawn once the arena is emptied"
    );
}

#[test]
fn the_increased_challenge_spawns_more_monsters_once() {
    let mut oracle = Oracle::new();
    oracle.sign_up();
    oracle.open_arenas();
    let before = oracle.world.festival.arenas[&DAWN_ARENA_31].monsters.len();
    oracle.walk_to_guide(LEADER);
    let first = oracle.link_page(LEADER, "Festival 8").expect("a page");
    assert!(same_page(&first, &page("festival_8b.htm")));
    let monsters = &oracle.world.festival.arenas[&DAWN_ARENA_31].monsters;
    assert!(monsters.len() > before);
    assert!(monsters[before..].iter().all(|m| m.offering_bonus == 2));
    let second = oracle.link_page(LEADER, "Festival 8").expect("a page");
    assert!(same_page(&second, &page("festival_8c.htm")));
}

#[test]
fn the_best_score_gives_the_side_the_level_ranges_points() {
    let mut oracle = Oracle::new();
    oracle.sign_up();
    oracle.open_arenas();
    oracle.step(FestivalStep::End);
    oracle.give(LEADER, OFFERING_ID, 10);

    let out = oracle.link(LEADER, "Festival 3");
    let served = out.iter().find_map(|p| decode_npc_html(p)).expect("a page");
    assert!(same_page(&served, &page("festival_3c.htm")));
    assert!(
        out.iter()
            .any(|p| sysmsg_id(p) == Some(sm_ids::YOUR_CONTRIBUTION_SCORE_IS_INCREASED_BY_S1))
    );
    assert_eq!(count_of_item(&oracle.world, LEADER, OFFERING_ID), 0);
    assert_eq!(
        oracle.world.seven_signs.dawn_festival_score,
        LEVEL_SCORES[0]
    );
    let record = oracle.world.festival.highest_record(Cabal::Dawn, 0);
    assert_eq!(record.score, 50);
    assert_eq!(record.members.split(',').count(), 5);

    oracle.give(LEADER, OFFERING_ID, 4);
    let lower = oracle.link_page(LEADER, "Festival 3").expect("a page");
    assert!(same_page(&lower, &page("festival_3d.htm")));
    assert_eq!(
        oracle.world.seven_signs.dawn_festival_score, LEVEL_SCORES[0],
        "no points twice"
    );
}

#[test]
fn a_member_who_was_not_the_leader_cannot_register() {
    let mut oracle = Oracle::new();
    oracle.sign_up();
    oracle.open_arenas();
    oracle.step(FestivalStep::End);
    oracle.give(101, OFFERING_ID, 10);
    let served = oracle.link_page(101, "Festival 3").expect("a page");
    assert!(same_page(&served, &page("festival_3b.htm")));
    assert_eq!(count_of_item(&oracle.world, 101, OFFERING_ID), 10);
}

#[test]
fn the_points_move_from_the_side_that_loses_the_lead() {
    let mut world = Oracle::new().world;
    world.festival.dusk_previous.insert(0, Some(vec![200]));
    world.festival.dawn_previous.insert(0, Some(vec![100]));
    assert!(festival::set_final_score(&mut world, Cabal::Dusk, 0, 30));
    assert_eq!(world.seven_signs.dusk_festival_score, 60);
    assert!(festival::set_final_score(&mut world, Cabal::Dawn, 0, 40));
    assert_eq!(world.seven_signs.dawn_festival_score, 60);
    assert_eq!(world.seven_signs.dusk_festival_score, 0);
}

#[test]
fn nobody_signed_up_means_waiting_a_cycle() {
    let mut oracle = Oracle::new();
    festival::start_manager(&mut oracle.world);
    oracle.step(FestivalStep::Run);
    oracle.step(FestivalStep::SignUpOver);
    assert!(!oracle.world.festival.initialized);
    assert!(oracle.world.festival.arenas.is_empty());
    oracle.sign_up();
    oracle.step(FestivalStep::NobodyWaitOver);
    assert!(
        oracle.world.festival.initialized,
        "the wait ends with a party signed up"
    );
}

#[test]
fn participants_cannot_leave_the_game_once_sign_ups_close() {
    let mut oracle = Oracle::new();
    oracle.sign_up();
    drain(oracle.rx(101));
    assert!(festival::may_leave_world(&oracle.world, 102, false));
    let name = crate::game_loop::social::char_names::char_name_by_id(&oracle.world, 102);
    let out = drain(oracle.rx(101));
    assert!(texts(&out).contains(&format!(
        "{name} has been removed from the upcoming Festival."
    )));

    oracle.open_arenas();
    drain(oracle.rx(102));
    assert!(!festival::may_leave_world(&oracle.world, 102, true));
    let out = drain(oracle.rx(102));
    assert!(
        texts(&out)
            .contains(&"You cannot restart while you are a participant in a festival.".to_string())
    );
}

/// CT_0 means to strike off a party left below five, but signs up the members
/// still in it first and then looks for the one who left: the four stay on.
#[test]
fn a_member_who_leaves_the_party_is_sent_out_of_the_arena() {
    let mut oracle = Oracle::new();
    oracle.sign_up();
    oracle.open_arenas();
    let party_id =
        crate::game_loop::party::command_channel::party_id_of(&oracle.world, LEADER).unwrap();
    crate::game_loop::party::remove_party_member(
        &mut oracle.world,
        party_id,
        104,
        crate::game_loop::party::LeaveType::Left,
    );
    assert_eq!(
        oracle.world.festival.dawn_participants.get(&0),
        Some(&Some(vec![100, 101, 102, 103]))
    );
    assert!(!festival::is_participant(&oracle.world, 104));
    let arena_start = oracle.world.festival.arenas[&DAWN_ARENA_31].start;
    let (x, _) = oracle.position(104);
    assert!(
        (x - arena_start.0).abs() > 1000,
        "the leaver is out of the arena"
    );
    let (x, _) = oracle.position(LEADER);
    assert!((x - arena_start.0).abs() < 400, "the others fight on");
}

#[test]
fn ct0_finds_dusk_participants_one_level_range_off() {
    let mut world = Oracle::new().world;
    world.festival.dusk_participants.insert(0, Some(vec![300]));
    world.festival.dusk_participants.insert(1, Some(vec![301]));
    world.festival.dawn_participants.insert(1, Some(vec![302]));
    assert_eq!(festival::festival_of(&world, 300), None);
    assert_eq!(festival::festival_of(&world, 301), Some((Cabal::Dusk, 1)));
    assert_eq!(festival::festival_of(&world, 302), None);
}

#[test]
fn the_bonus_share_leaves_the_pool_without_being_paid() {
    let mut oracle = Oracle::new();
    oracle.world.seven_signs.period = Period::SealValidation;
    oracle.world.seven_signs.dawn_stone_score = 100;
    oracle.world.seven_signs.festival_accumulated_bonus[0] = 1000;
    let names: Vec<String> = MEMBERS
        .iter()
        .map(|&m| crate::game_loop::social::char_names::char_name_by_id(&oracle.world, m))
        .collect();
    let cycle = oracle.world.festival.signs_cycle;
    let record = oracle
        .world
        .festival
        .records
        .get_mut(&cycle)
        .unwrap()
        .get_mut(&5)
        .unwrap();
    record.score = 50;
    record.members = names.join(",");

    let served = oracle.link_page(LEADER, "Festival 0").expect("a page");
    assert!(
        served.contains("festival_0a.htm"),
        "CT_0 ships no such page: {served}"
    );
    assert_eq!(oracle.world.seven_signs.festival_accumulated_bonus[0], 800);
    assert_eq!(
        count_of_item(&oracle.world, LEADER, ANCIENT_ADENA),
        0,
        "kept from CT_0"
    );
}

#[test]
fn the_high_scores_page_counts_months_from_zero() {
    let mut oracle = Oracle::new();
    let cycle = oracle.world.festival.signs_cycle;
    let record = oracle
        .world
        .festival
        .records
        .get_mut(&cycle)
        .unwrap()
        .get_mut(&5)
        .unwrap();
    record.score = 50;
    record.members = "Alpha,Beta".into();
    record.date_ms = MONDAY_MS;
    let served = oracle.link_page(LEADER, "Festival 4").expect("a page");
    // MONDAY_MS is 2026-12-21.
    assert!(
        served.contains("Dawn: 2026/11/21. Score 50<br>Alpha,Beta<br>"),
        "{served}"
    );
    assert!(served.contains("Dusk: No record exists. Score 0<br>"));
    assert!(served.contains("Affilated side: Children of Dawn"));
}

#[test]
fn the_record_window_shows_the_festival_high_scores() {
    let mut oracle = Oracle::new();
    let cycle = oracle.world.festival.signs_cycle;
    let record = oracle
        .world
        .festival
        .records
        .get_mut(&cycle)
        .unwrap()
        .get_mut(&5)
        .unwrap();
    record.score = 50;
    record.members = "Alpha,Beta".into();
    let packet =
        server_packets::ssq_status(&oracle.world.seven_signs, &oracle.world.festival, LEADER, 2);
    let mut r = commons::network::PacketReader::new(&packet[3..]);
    assert_eq!(r.read_i16(), Some(1));
    assert_eq!(r.read_u8(), Some(5));
    assert_eq!(r.read_u8(), Some(1));
    assert_eq!(r.read_i32(), Some(LEVEL_SCORES[0]));
    assert_eq!(
        (r.read_i32(), r.read_u8(), r.read_string()),
        (Some(0), Some(1), Some(String::new()))
    );
    assert_eq!(r.read_i32(), Some(50));
    assert_eq!(r.read_u8(), Some(2));
    assert_eq!(r.read_string().as_deref(), Some("Alpha"));
    assert_eq!(r.read_string().as_deref(), Some("Beta"));
}

#[test]
fn the_best_party_ever_earns_its_clans_reputation() {
    let mut oracle = Oracle::new();
    let clan_id = 1;
    let mut clan = test_clan(clan_id, LEADER);
    clan.level = 5;
    oracle.world.clans.insert(clan_id, clan);
    oracle
        .world
        .objects
        .get_component_mut::<crate::model::Player>(&LEADER)
        .unwrap()
        .clan_id = clan_id;
    let leader_name = crate::game_loop::social::char_names::char_name_by_id(&oracle.world, LEADER);
    let cycle = oracle.world.festival.signs_cycle;
    let record = oracle
        .world
        .festival
        .records
        .get_mut(&cycle)
        .unwrap()
        .get_mut(&5)
        .unwrap();
    record.score = 50;
    record.members = leader_name;
    festival::reward_highest_ranked(&mut oracle.world);
    assert_eq!(oracle.world.clans[&clan_id].reputation_score, 200);
}

#[test]
fn the_seven_signs_periods_start_stop_and_reset_the_festival() {
    let mut oracle = Oracle::new();
    oracle.world.seven_signs.period = Period::Recruiting;
    crate::game_loop::seven_signs::handle_period_change(&mut oracle.world);
    assert!(oracle.world.festival.manager_started);
    assert!(!oracle.world.festival.manager_cancelled);

    crate::game_loop::seven_signs::handle_period_change(&mut oracle.world);
    assert!(
        oracle.world.festival.manager_cancelled,
        "stopped when the competition ends"
    );

    oracle.world.seven_signs.festival_accumulated_bonus = [5; 5];
    oracle.world.seven_signs.period = Period::SealValidation;
    crate::game_loop::seven_signs::handle_period_change(&mut oracle.world);
    assert_eq!(oracle.world.seven_signs.festival_accumulated_bonus, [0; 5]);
    assert_eq!(oracle.world.seven_signs.festival_cycle, 0);
    let cycle = oracle.world.seven_signs.current_cycle;
    assert_eq!(oracle.world.festival.signs_cycle, cycle);
    assert_eq!(oracle.world.festival.records[&cycle].len(), 10);
}

#[test]
fn festival_monsters_are_always_aggressive() {
    let npcs = dist::npcs();
    let template = npcs.get(18009).expect("a festival monster");
    assert_eq!(template.type_name, "FestivalMonster");
    assert!(template.is_aggressive);
    assert!(!template.random_animation);
}
