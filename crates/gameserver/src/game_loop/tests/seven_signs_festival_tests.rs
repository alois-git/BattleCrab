//! The Festival of Darkness: the clock, entering, the monsters and their
//! offerings, registering a score, and the shares of the fees.

use super::*;
use crate::game_loop::seven_signs::festival;
use crate::game_loop::seven_signs::festival::rooms;
use crate::model::components::space::{Movement, Position};
use crate::model::festival::{
    BLOOD_OFFERING, FestivalMonster, FestivalRecord, LEVEL_SCORES, MonsterKind, RoomKey, SpawnSlot,
    record_index,
};
use crate::model::npc::{AggroList, Npc, NpcAi, NpcIntention};
use crate::model::seven_signs::{ANCIENT_ADENA, Cabal, Period, Seal};
use crate::network::server_packets::sm_ids;

const LEADER: i32 = 100;
const MEMBERS: [i32; 5] = [100, 101, 102, 103, 104];
/// A player of Dawn who is not in the party.
const STRANGER: i32 = 105;
const GUIDE: i32 = 700;
const DAWN_GUIDE_31: i32 = 31127;
const DAWN_WITCH_31: i32 = 31136;
const BLUE_STONE: i32 = 6360;
const DIMENSIONAL_FRAGMENT: i32 = 7079;
/// 2026-12-21, midnight.
const MONDAY_MS: i64 = 1_797_811_200_000;
const MINUTE_MS: i64 = 60_000;
/// The festival these tests take part in opens at one o'clock.
const OPENING_MS: i64 = MONDAY_MS + 60 * MINUTE_MS;
const HALL: RoomKey = RoomKey {
    side: Cabal::Dawn,
    festival_id: 0,
};
/// Beside the guide of [`HALL`].
const GUIDE_PLACE: (i32, i32, i32) = (-78936, 111274, -4895);

struct Oracle {
    world: World,
    rxs: Vec<UnboundedReceiver<bytes::Bytes>>,
    next_item_oid: i32,
    db: db::CmdRx,
}

impl Oracle {
    /// Five level-30 players of Dawn in one party led by [`LEADER`], and a
    /// stranger, beside a guide of Dawn, two minutes before the opening.
    fn new() -> Self {
        let (mut world, db, _link) = quest_test_world();
        world.data.item_data = dist::items_owned();
        world.data.npc_data = dist::npcs_owned();
        world.data.skill_data = dist::skills_owned();
        world.data.categories =
            crate::data::category_data::CategoryData::load_from(crate::data::DIST_GAME);
        world.forced_now_millis = Some(OPENING_MS - 2 * MINUTE_MS);
        let (x, y, z) = GUIDE_PLACE;
        let mut rxs = Vec::new();
        for (index, player) in MEMBERS.into_iter().chain([STRANGER]).enumerate() {
            rxs.push(ingame_player(&mut world, index as u32 + 1, player, x, y, z));
            set_level(&mut world, player, 30);
        }
        add_test_npc(
            &mut world,
            GUIDE,
            DAWN_GUIDE_31,
            "FestivalGuide",
            70,
            x,
            y,
            z,
        );
        world.seven_signs.loaded = true;
        world.seven_signs.period = Period::Competition;
        world.seven_signs.current_cycle = 1;
        world.seven_signs.next_period_change_ms = MONDAY_MS + 7 * 24 * 60 * MINUTE_MS;
        for player in MEMBERS.into_iter().chain([STRANGER]) {
            world
                .seven_signs
                .sign_up(player, Cabal::Dawn, Seal::Avarice);
        }
        festival::apply_loaded(&mut world, Vec::new());
        let mut oracle = Oracle {
            world,
            rxs,
            next_item_oid: 9000,
            db,
        };
        oracle.form_party(&MEMBERS);
        oracle
    }

    /// The party has paid and stands in the hall, which has just opened.
    fn in_the_hall() -> Self {
        let mut oracle = Self::new();
        oracle.enter();
        assert!(oracle.is_in_hall(LEADER), "the party got in");
        oracle.go_to_second(0);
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

    fn leave_party(&mut self, player: i32) {
        use crate::game_loop::party;
        let party_id = party::command_channel::party_id_of(&self.world, player).unwrap();
        party::remove_party_member(&mut self.world, party_id, player, party::LeaveType::Left);
    }

    fn give(&mut self, player: i32, item_id: i32, count: i64) {
        self.next_item_oid += 1;
        give_item(&mut self.world, player, self.next_item_oid, item_id, count);
    }

    fn count(&self, player: i32, item_id: i32) -> i64 {
        count_of_item(&self.world, player, item_id)
    }

    fn client_index(player: i32) -> usize {
        (player - LEADER) as usize
    }

    fn received(&mut self, player: i32) -> Vec<Vec<u8>> {
        drain(&mut self.rxs[Self::client_index(player)])
    }

    /// Clicks a link of the guide or the witch.
    fn click_at(&mut self, player: i32, npc: i32, choice: &str) -> Vec<Vec<u8>> {
        self.received(player);
        let client_id = Self::client_index(player) as u32 + 1;
        let command = format!("npc_{npc}_Festival {choice}");
        bypass_from_open_page(&mut self.world, client_id, &command);
        self.received(player)
    }

    /// The text of the guide's answer, or nothing when no page opened.
    fn click(&mut self, player: i32, choice: &str) -> String {
        let answer = self.click_at(player, GUIDE, choice);
        answer
            .iter()
            .find_map(|packet| decode_npc_html(packet))
            .unwrap_or_default()
    }

    fn click_witch(&mut self, player: i32, choice: &str) -> String {
        let witch = self.world.festival.runs[&HALL].witch;
        let answer = self.click_at(player, witch, choice);
        answer
            .iter()
            .find_map(|packet| decode_npc_html(packet))
            .unwrap_or_default()
    }

    /// Pays with blue stones and asks for the teleport.
    fn enter(&mut self) -> String {
        self.give(LEADER, BLUE_STONE, 900);
        self.click(LEADER, "Teleport 6360")
    }

    fn set_time(&mut self, now_ms: i64) {
        self.world.forced_now_millis = Some(now_ms);
    }

    /// Lets the festival run, one second at a time, until this second after
    /// the opening.
    fn go_to_second(&mut self, second: i64) {
        let end_ms = OPENING_MS + second * 1000;
        let mut now_ms = self.world.now_millis();
        while now_ms < end_ms {
            now_ms = (now_ms + 1000).min(end_ms);
            self.set_time(now_ms);
            festival::update(&mut self.world);
        }
    }

    fn is_in_hall(&self, creature: i32) -> bool {
        rooms::room_around(&self.world, creature) == Some(HALL)
    }

    fn witch_count(&self) -> usize {
        self.world
            .npcs_by_id
            .get(&DAWN_WITCH_31)
            .map_or(0, Vec::len)
    }

    fn monsters(&self, kind: MonsterKind) -> Vec<i32> {
        let all = self.world.festival.monsters.iter();
        let mut of_kind: Vec<i32> = all
            .filter(|(_, m)| m.room == HALL && m.kind == kind)
            .map(|(&oid, _)| oid)
            .collect();
        of_kind.sort_unstable();
        of_kind
    }

    /// The places of a group whose monster is alive or on its way.
    fn used_slots(&self, is_in_group: fn(SpawnSlot) -> bool) -> usize {
        let pending = self.world.festival.runs[&HALL]
            .pending_spawns
            .iter()
            .map(|p| p.slot);
        let living = self
            .world
            .festival
            .monsters
            .values()
            .filter(|m| m.room == HALL);
        let slots = living.filter_map(|m| m.slot).chain(pending);
        slots.filter(|&slot| is_in_group(slot)).count()
    }

    fn details(&mut self, monster: i32) -> &mut FestivalMonster {
        self.world.festival.monsters.get_mut(&monster).unwrap()
    }

    fn put(&mut self, creature: i32, (x, y): (i32, i32)) {
        let position = self
            .world
            .objects
            .get_component_mut::<Position>(&creature)
            .unwrap();
        (position.x, position.y) = (x, y);
    }

    fn place_of(&self, creature: i32) -> (i32, i32) {
        let position = self
            .world
            .objects
            .get_component::<Position>(&creature)
            .unwrap();
        (position.x, position.y)
    }

    fn hit(&mut self, attacker: i32, monster: i32) {
        use crate::game_loop::combat::npc_receive_damage;
        npc_receive_damage(&mut self.world, monster, attacker, 1.0, true);
    }

    fn kill(&mut self, killer: i32, monster: i32) {
        crate::game_loop::npc::npc_do_die(&mut self.world, monster, killer);
    }

    fn target_of(&self, monster: i32) -> Option<i32> {
        self.world
            .objects
            .get_component::<AggroList>(&monster)
            .unwrap()
            .most_hated()
    }

    fn is_fighting(&self, monster: i32) -> bool {
        let ai = self.world.objects.get_component::<NpcAi>(&monster).unwrap();
        ai.intention == NpcIntention::Attack
    }

    fn force_rolls(&mut self, rolls: &[i32]) {
        let mut forced = self.world.forced_rolls.borrow_mut();
        forced.clear();
        forced.extend(rolls);
    }

    /// A monster of the hall that no wave has sent, beside the witch.
    fn add_monster(&mut self, npc_id: i32, kind: MonsterKind, place: (i32, i32)) -> i32 {
        festival::monsters::spawn(&mut self.world, HALL, npc_id, place, kind).unwrap()
    }

    fn record(&mut self, key: RoomKey) -> &mut FestivalRecord {
        let cycle = self.world.festival.signs_cycle;
        let records = self.world.festival.records.get_mut(&cycle).unwrap();
        records
            .get_mut(&record_index(key.side, key.festival_id))
            .unwrap()
    }

    /// Back beside the guide with this many offerings.
    fn come_back_with(&mut self, offerings: i64) {
        for member in MEMBERS {
            self.put(member, (GUIDE_PLACE.0, GUIDE_PLACE.1));
        }
        self.give(LEADER, BLOOD_OFFERING, offerings);
    }
}

fn witch_place() -> (i32, i32) {
    let witch = rooms::room(dist::npcs(), HALL).unwrap().witch;
    (witch.0, witch.1)
}

fn beside_the_witch(dx: i32, dy: i32) -> (i32, i32) {
    let (x, y) = witch_place();
    (x + dx, y + dy)
}

fn has_text(packets: &[Vec<u8>], text: &str) -> bool {
    let wanted: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
    packets
        .iter()
        .any(|packet| packet.windows(wanted.len()).any(|part| part == wanted))
}

// --- the clock ----------------------------------------------------------------------

#[test]
fn every_hall_opens_at_minutes_0_20_and_40_even_without_a_party() {
    let mut oracle = Oracle::new();
    for minute in [0, 20, 40] {
        oracle.go_to_second(minute * 60 - 1);
        assert!(
            oracle.world.festival.runs.is_empty(),
            "before minute {minute}"
        );
        oracle.go_to_second(minute * 60);
        assert_eq!(oracle.world.festival.runs.len(), 10, "at minute {minute}");
    }
}

#[test]
fn a_hall_never_opens_twice() {
    let mut oracle = Oracle::new();
    oracle.go_to_second(0);
    let witch = oracle.world.festival.runs[&HALL].witch;
    for now_ms in [
        OPENING_MS + 500,
        OPENING_MS + 59_000,
        OPENING_MS - 1000,
        OPENING_MS,
    ] {
        oracle.set_time(now_ms);
        festival::update(&mut oracle.world);
    }
    assert_eq!(oracle.witch_count(), 1);
    assert_eq!(oracle.world.festival.runs[&HALL].witch, witch);
}

#[test]
fn a_server_started_during_a_festival_waits_for_the_next_opening() {
    let mut oracle = Oracle::new();
    oracle.set_time(OPENING_MS + MINUTE_MS);
    festival::update(&mut oracle.world);
    oracle.go_to_second(20 * 60 - 1);
    assert_eq!(oracle.witch_count(), 0);
    oracle.go_to_second(20 * 60);
    assert_eq!(oracle.witch_count(), 1);
}

#[test]
fn a_hall_opened_late_still_closes_on_time() {
    let mut oracle = Oracle::new();
    oracle.set_time(OPENING_MS - 1000);
    festival::update(&mut oracle.world);
    // The server was busy for more than a minute.
    oracle.set_time(OPENING_MS + 70_000);
    festival::update(&mut oracle.world);
    assert_eq!(oracle.witch_count(), 1);
    oracle.go_to_second(1071);
    assert_eq!(oracle.witch_count(), 0);
}

#[test]
fn the_last_festival_opens_20_minutes_before_the_competition_ends() {
    let mut oracle = Oracle::new();
    oracle.world.seven_signs.next_period_change_ms = OPENING_MS + 20 * MINUTE_MS;
    oracle.go_to_second(0);
    assert_eq!(oracle.world.festival.runs.len(), 10);
    oracle.go_to_second(18 * 60);
    oracle.give(LEADER, BLUE_STONE, 900);
    assert!(
        oracle
            .click(LEADER, "Teleport 6360")
            .contains("You cannot apply now")
    );
    assert_eq!(oracle.count(LEADER, BLUE_STONE), 900);
    oracle.go_to_second(20 * 60);
    assert!(oracle.world.festival.runs.is_empty());
}

#[test]
fn nobody_pays_for_a_festival_that_will_not_open() {
    let mut oracle = Oracle::new();
    // 17 minutes are left at the opening, one too few.
    oracle.world.seven_signs.next_period_change_ms = OPENING_MS + 17 * MINUTE_MS;
    let answer = oracle.enter();
    assert!(answer.contains("You cannot apply now"), "{answer}");
    assert_eq!(oracle.count(LEADER, BLUE_STONE), 900);
    oracle.go_to_second(0);
    assert!(oracle.world.festival.runs.is_empty());
}

#[test]
fn the_guide_announces_each_stage_of_the_festival() {
    let mut oracle = Oracle::new();
    let stages = [
        (-120, "Please register now."),
        (0, "The main event is now starting."),
        (13 * 60, "The main event will close in 5 minutes."),
        (16 * 60, "Please prepare for the next game."),
    ];
    for (second, text) in stages {
        oracle.go_to_second(second - 1);
        oracle.received(STRANGER);
        oracle.set_time(OPENING_MS + second * 1000);
        festival::update(&mut oracle.world);
        assert!(has_text(&oracle.received(STRANGER), text), "{text}");
        oracle.go_to_second(second + 5);
        assert!(
            !has_text(&oracle.received(STRANGER), text),
            "only once: {text}"
        );
    }
}

#[test]
fn the_guide_says_when_parties_can_register() {
    use crate::game_loop::seven_signs::festival::guide::next_registration_text;
    let mut oracle = Oracle::new();
    assert!(next_registration_text(&oracle.world).contains("can take part in the festival now"));
    oracle.set_time(OPENING_MS + 3 * MINUTE_MS);
    assert!(next_registration_text(&oracle.world).contains("begins in 15 minute(s)"));
}

#[test]
fn every_link_of_the_guide_leads_to_a_page() {
    let mut oracle = Oracle::new();
    let greeting = std::fs::read_to_string(format!(
        "{}data/html/seven_signs/festival/dawn_guide.htm",
        oracle.world.data.root
    ));
    let greeting = greeting.unwrap();
    let choices: Vec<&str> = greeting
        .split("_Festival ")
        .skip(1)
        .map(|rest| rest.split('"').next().unwrap())
        .collect();
    assert!(choices.len() >= 5, "{choices:?}");
    for choice in choices {
        let page = oracle.click(LEADER, choice);
        assert!(page.contains("Festival Guide:"), "{choice}: {page}");
        // The rules speak of 25%, which is no unfilled value.
        let page = page.replace("25%", "");
        assert!(
            !page.contains('%'),
            "{choice} has an unfilled value: {page}"
        );
    }
}

// --- entering -----------------------------------------------------------------------

#[test]
fn the_leader_pays_seal_stones_and_the_party_is_in_the_hall_at_once() {
    let mut oracle = Oracle::new();
    let fee_page = oracle.click(LEADER, "Participate");
    for fee in [
        "900 Blue Seal Stones",
        "540 Green Seal Stones",
        "270 Red Seal Stones",
    ] {
        assert!(fee_page.contains(fee), "{fee_page}");
    }
    assert!(
        oracle
            .click(LEADER, "Pay 6360")
            .contains("Festival Teleport 6360")
    );
    oracle.give(LEADER, BLUE_STONE, 1000);
    oracle.click(LEADER, "Teleport 6360");
    assert_eq!(oracle.count(LEADER, BLUE_STONE), 100);
    assert_eq!(
        oracle.world.seven_signs.festival_accumulated_bonus,
        [2700, 0, 0, 0, 0]
    );
    for member in MEMBERS {
        assert_eq!(oracle.place_of(member), witch_place());
    }
}

#[test]
fn a_party_enters_only_in_the_two_minutes_before_an_opening() {
    let mut oracle = Oracle::new();
    for (second, is_open) in [(-121, false), (-120, true), (-1, true), (0, false)] {
        oracle.set_time(OPENING_MS + second * 1000);
        let page = oracle.click(LEADER, "Participate");
        assert_eq!(
            page.contains("Blue Seal Stones"),
            is_open,
            "{second}: {page}"
        );
    }
}

/// The fee was once forgotten when the party was faster than the clock, which
/// looks at the time only once a second.
#[test]
fn a_party_that_pays_in_the_first_second_keeps_the_hall() {
    let mut oracle = Oracle::new();
    oracle.enter();
    festival::update(&mut oracle.world);
    assert!(oracle.world.festival.parties.contains_key(&HALL));
    oracle.come_back_with(0);
    assert!(
        oracle
            .enter()
            .contains("Another party is already taking part")
    );
}

#[test]
fn a_hall_takes_only_one_party() {
    let mut oracle = Oracle::in_the_hall();
    oracle.set_time(OPENING_MS - MINUTE_MS);
    oracle.come_back_with(0);
    let answer = oracle.enter();
    assert!(
        answer.contains("Another party is already taking part"),
        "{answer}"
    );
    assert_eq!(oracle.count(LEADER, BLUE_STONE), 900);
}

/// Checks that the party is refused with this page and keeps its stones.
fn assert_refused(oracle: &mut Oracle, expected: &str) {
    let answer = oracle.enter();
    assert!(
        answer.contains(expected),
        "expected {expected:?} in {answer}"
    );
    assert!(!oracle.is_in_hall(LEADER));
    let stones = oracle.count(LEADER, BLUE_STONE);
    assert!(stones > 0 && stones % 900 == 0, "nothing was paid");
}

#[test]
fn a_member_of_the_other_side_keeps_the_party_out() {
    let mut oracle = Oracle::new();
    oracle
        .world
        .seven_signs
        .players
        .get_mut(&103)
        .unwrap()
        .cabal = Cabal::Dusk;
    assert_refused(&mut oracle, "P103</font> from your party has not joined");
}

#[test]
fn a_member_above_the_level_range_keeps_the_party_out() {
    let mut oracle = Oracle::new();
    set_level(&mut oracle.world, 102, 32);
    assert_refused(
        &mut oracle,
        "P102</font> from your party is level 32 or higher",
    );
}

#[test]
fn a_summon_keeps_the_party_out() {
    let mut oracle = Oracle::new();
    let (x, y, z) = GUIDE_PLACE;
    add_test_npc(&mut oracle.world, 800, 12077, "Pet", 15, x, y, z);
    let summon = crate::model::components::summons::SummonRef {
        pet: Some(800),
        servitor: None,
    };
    oracle.world.objects.add_components(&104, summon);
    assert_refused(&mut oracle, "accompanied by a pet or a servitor");
}

#[test]
fn a_party_of_four_is_too_small() {
    let mut oracle = Oracle::new();
    oracle.leave_party(104);
    assert_refused(&mut oracle, "Only parties of");
}

#[test]
fn a_party_without_enough_stones_stays_outside() {
    let mut oracle = Oracle::new();
    oracle.give(LEADER, BLUE_STONE, 899);
    let answer = oracle.click(LEADER, "Teleport 6360");
    assert!(answer.contains("enough seal stones"), "{answer}");
    assert_eq!(oracle.count(LEADER, BLUE_STONE), 899);
    assert!(oracle.world.festival.parties.is_empty());
}

#[test]
fn a_member_cannot_destroy_the_offerings_of_the_leader() {
    let mut oracle = Oracle::new();
    oracle.give(LEADER, BLOOD_OFFERING, 7);
    let answer = oracle.click(101, "Teleport 6360");
    assert!(answer.contains("leader of a party"), "{answer}");
    assert_eq!(oracle.count(LEADER, BLOOD_OFFERING), 7);
}

#[test]
fn old_offerings_and_buffs_do_not_come_into_the_hall() {
    let mut oracle = Oracle::new();
    oracle.give(102, BLOOD_OFFERING, 3);
    land_skill_on_target(&mut oracle.world, 1204, 102);
    let has_wind_walk =
        |oracle: &Oracle| crate::game_loop::abnormal::has_buff(&oracle.world, 102, 1204);
    assert!(has_wind_walk(&oracle));
    oracle.enter();
    assert_eq!(oracle.count(102, BLOOD_OFFERING), 0);
    assert!(!has_wind_walk(&oracle));
}

#[test]
fn a_member_far_from_the_leader_stays_behind() {
    let mut oracle = Oracle::new();
    let far_place = (GUIDE_PLACE.0, GUIDE_PLACE.1 - 301);
    oracle.put(103, far_place);
    oracle.enter();
    assert!(oracle.is_in_hall(LEADER));
    assert_eq!(oracle.place_of(103), far_place);
}

// --- the run -----------------------------------------------------------------------

#[test]
fn the_waves_grow_as_the_festival_goes_on() {
    let mut oracle = Oracle::in_the_hall();
    let wanted_at = |oracle: &Oracle| {
        [
            oracle.used_slots(|slot| matches!(slot, SpawnSlot::MiddleArcher(_))),
            oracle.used_slots(|slot| matches!(slot, SpawnSlot::Heavy(_))),
            oracle.used_slots(|slot| matches!(slot, SpawnSlot::LightSetA(_))),
            oracle.used_slots(|slot| matches!(slot, SpawnSlot::LightSetB(_))),
        ]
    };
    for (second, expected) in [
        (299, [1, 0, 0, 0]),
        (359, [1, 1, 1, 1]),
        (479, [2, 2, 2, 2]),
        (599, [3, 4, 3, 3]),
        (1000, [4, 4, 4, 4]),
    ] {
        oracle.go_to_second(second);
        assert_eq!(wanted_at(&oracle), expected, "after {second} seconds");
    }
}

#[test]
fn a_dead_monster_frees_its_place_for_another() {
    let mut oracle = Oracle::in_the_hall();
    oracle.go_to_second(60);
    let archer = oracle.monsters(MonsterKind::MiddleArcher)[0];
    oracle.kill(LEADER, archer);
    assert!(oracle.monsters(MonsterKind::MiddleArcher).is_empty());
    oracle.go_to_second(80);
    assert_eq!(oracle.monsters(MonsterKind::MiddleArcher).len(), 1);
}

#[test]
fn a_leader_with_two_privates_stands_in_each_corner() {
    let mut oracle = Oracle::in_the_hall();
    oracle.go_to_second(10);
    assert!(oracle.monsters(MonsterKind::CornerLeader).is_empty());
    oracle.go_to_second(15);
    assert_eq!(oracle.monsters(MonsterKind::CornerLeader).len(), 4);
    assert_eq!(oracle.monsters(MonsterKind::Private).len(), 8);
}

#[test]
fn a_dead_corner_leader_returns_until_the_270th_second() {
    for (death_second, returns) in [(200, true), (271, false)] {
        let mut oracle = Oracle::in_the_hall();
        oracle.go_to_second(death_second);
        let leader = oracle.monsters(MonsterKind::CornerLeader)[0];
        oracle.kill(LEADER, leader);
        assert_eq!(oracle.monsters(MonsterKind::CornerLeader).len(), 3);
        assert_eq!(
            oracle.monsters(MonsterKind::Private).len(),
            6,
            "his idle privates leave"
        );
        oracle.go_to_second(death_second + 16);
        let expected_count = if returns { 4 } else { 3 };
        assert_eq!(
            oracle.monsters(MonsterKind::CornerLeader).len(),
            expected_count
        );
    }
}

#[test]
fn the_corners_empty_after_five_minutes_except_for_fighting_leaders() {
    let mut oracle = Oracle::in_the_hall();
    oracle.go_to_second(299);
    let fighting_leader = oracle.monsters(MonsterKind::CornerLeader)[0];
    oracle.hit(LEADER, fighting_leader);
    oracle.go_to_second(301);
    assert_eq!(
        oracle.monsters(MonsterKind::CornerLeader),
        [fighting_leader]
    );
}

#[test]
fn ten_chests_appear_after_ten_minutes_and_stay_for_two() {
    let mut oracle = Oracle::in_the_hall();
    oracle.go_to_second(600);
    assert!(oracle.monsters(MonsterKind::Chest).is_empty());
    oracle.go_to_second(604);
    assert_eq!(oracle.monsters(MonsterKind::Chest).len(), 10);
    oracle.go_to_second(725);
    assert!(oracle.monsters(MonsterKind::Chest).is_empty());
}

/// The whole festival with the scheduler, the monsters' own thinking and their
/// attacks, instead of single steps.
#[test]
fn the_game_loop_runs_a_festival_from_the_payment_to_the_exit() {
    let mut oracle = Oracle::new();
    festival::start_at_boot(&mut oracle.world);
    oracle.enter();
    const ENDLESS_HP: f64 = 1_000_000.0;
    let mut lost_hp = 0.0;
    let mut kinds_seen = std::collections::HashSet::new();
    for second in -120..=1080_i64 {
        oracle.set_time(OPENING_MS + second * 1000);
        advance_world(&mut oracle.world, 10);
        for member in MEMBERS {
            let vitals = oracle
                .world
                .objects
                .get_component_mut::<Vitals>(&member)
                .unwrap();
            if second > -120 {
                lost_hp += ENDLESS_HP - vitals.cur_hp;
            }
            vitals.max_hp = ENDLESS_HP as i32;
            vitals.cur_hp = ENDLESS_HP;
        }
        kinds_seen.extend(
            oracle
                .world
                .festival
                .monsters
                .values()
                .map(|m| format!("{:?}", m.kind)),
        );
        if second > 0 && second % 60 == 0 {
            for kind in [
                MonsterKind::CornerLeader,
                MonsterKind::Heavy,
                MonsterKind::Light,
            ] {
                for monster in oracle.monsters(kind) {
                    oracle.kill(LEADER, monster);
                }
            }
        }
    }
    assert!(lost_hp > 0.0, "the monsters fight");
    for kind in [
        "CornerLeader",
        "Private",
        "MiddleArcher",
        "Heavy",
        "Light",
        "Chest",
    ] {
        assert!(kinds_seen.contains(kind), "{kind} never appeared");
    }
    assert!(oracle.count(LEADER, BLOOD_OFFERING) > 0);
    assert!(MEMBERS.iter().all(|&member| !oracle.is_in_hall(member)));
    assert!(oracle.world.festival.monsters.is_empty());
}

#[test]
fn everybody_leaves_at_the_end_and_nothing_appears_afterwards() {
    let mut oracle = Oracle::in_the_hall();
    oracle.go_to_second(1070);
    assert!(oracle.is_in_hall(LEADER));
    assert!(!oracle.monsters(MonsterKind::Heavy).is_empty());
    let monster_ids: Vec<i32> = oracle.world.festival.monsters.keys().copied().collect();
    oracle.go_to_second(1071);
    for member in MEMBERS {
        let (x, y) = oracle.place_of(member);
        assert!((x - GUIDE_PLACE.0).abs() <= 100 && (y - GUIDE_PLACE.1).abs() <= 100);
    }
    oracle.go_to_second(1199);
    assert_eq!(oracle.witch_count(), 0);
    assert!(oracle.world.festival.runs.is_empty() && oracle.world.festival.parties.is_empty());
    assert!(oracle.world.festival.monsters.is_empty());
    assert!(
        monster_ids
            .iter()
            .all(|oid| !oracle.world.objects.contains_id(oid))
    );
}

#[test]
fn the_end_of_the_competition_empties_the_halls() {
    let mut oracle = Oracle::in_the_hall();
    oracle.go_to_second(400);
    crate::game_loop::seven_signs::handle_period_change(&mut oracle.world);
    assert!(!oracle.is_in_hall(LEADER));
    assert!(oracle.world.festival.runs.is_empty() && oracle.world.festival.monsters.is_empty());
}

#[test]
fn the_party_can_call_one_more_monster_again_and_again() {
    let mut oracle = Oracle::in_the_hall();
    assert!(
        oracle
            .click_witch(LEADER, "HarderNow")
            .contains("sure you're ready"),
        "too early"
    );
    for expected_count in 1..=6 {
        oracle.go_to_second(expected_count as i64 * 10);
        oracle.click_witch(LEADER, "HarderNow");
        assert_eq!(
            oracle.monsters(MonsterKind::Supporter).len(),
            expected_count
        );
        assert!(
            oracle
                .click_witch(LEADER, "HarderNow")
                .contains("sure you're ready")
        );
    }
    oracle.go_to_second(100);
    oracle.click_witch(LEADER, "HarderNow");
    assert_eq!(
        oracle.monsters(MonsterKind::Supporter).len(),
        6,
        "six at most"
    );
}

#[test]
fn the_leader_can_take_the_party_out_before_the_end() {
    let mut oracle = Oracle::in_the_hall();
    oracle.go_to_second(100);
    assert!(
        oracle
            .click_witch(LEADER, "Leave")
            .contains("Are you sure you want to quit?")
    );
    oracle.click_witch(LEADER, "LeaveNow");
    oracle.go_to_second(106);
    assert!(oracle.is_in_hall(102));
    oracle.go_to_second(107);
    assert!(MEMBERS.iter().all(|&member| !oracle.is_in_hall(member)));
    assert!(
        !oracle.world.festival.parties.contains_key(&HALL),
        "the hall is free"
    );
    assert_eq!(oracle.witch_count(), 1, "the witch stays until the end");
}

#[test]
fn a_member_can_neither_leave_for_the_party_nor_make_it_harder() {
    let mut oracle = Oracle::in_the_hall();
    oracle.go_to_second(100);
    for choice in ["Leave", "LeaveNow", "Harder", "HarderNow"] {
        assert!(
            oracle.click_witch(101, choice).contains("party leader"),
            "{choice}"
        );
    }
    oracle.go_to_second(110);
    assert!(oracle.is_in_hall(101));
    assert!(oracle.monsters(MonsterKind::Supporter).is_empty());
}

#[test]
fn a_member_who_leaves_the_party_stays_until_the_witch_sends_him_out() {
    let mut oracle = Oracle::in_the_hall();
    oracle.leave_party(103);
    assert!(oracle.is_in_hall(103));
    oracle.click_witch(103, "Leave");
    assert!(!oracle.is_in_hall(103));
    assert!(oracle.is_in_hall(LEADER));
}

#[test]
fn a_player_who_logs_in_inside_a_hall_appears_beside_the_guide() {
    let mut oracle = Oracle::in_the_hall();
    crate::game_loop::seven_signs::on_enter_world(&mut oracle.world, 3, 102);
    assert!(!oracle.is_in_hall(102));
}

#[test]
fn a_player_in_a_hall_may_log_out() {
    let mut oracle = Oracle::in_the_hall();
    handle_logout(&mut oracle.world, 3);
    assert!(!oracle.world.objects.contains_id(&102));
}

// --- the offerings ------------------------------------------------------------------

#[test]
fn a_kill_gives_the_leader_offerings_and_tells_the_party() {
    let mut oracle = Oracle::in_the_hall();
    oracle.go_to_second(15);
    let monster = oracle.monsters(MonsterKind::CornerLeader)[0];
    oracle.received(104);
    oracle.force_rolls(&[0]);
    oracle.kill(103, monster);
    assert_eq!(oracle.count(LEADER, BLOOD_OFFERING), 20);
    assert_eq!(oracle.count(103, BLOOD_OFFERING), 0);
    let told = has_system_message(
        &oracle.received(104),
        sm_ids::THE_PARTY_LEADER_HAS_OBTAINED_S2_OF_S1,
    );
    assert!(told);
}

#[test]
fn a_leader_beside_the_corpse_receives_more() {
    let mut oracle = Oracle::in_the_hall();
    oracle.go_to_second(15);
    let monster = oracle.monsters(MonsterKind::CornerLeader)[0];
    let place = oracle.place_of(monster);
    oracle.put(LEADER, place);
    oracle.force_rolls(&[0]);
    oracle.kill(103, monster);
    assert_eq!(oracle.count(LEADER, BLOOD_OFFERING), 26);
}

/// The table of section 3.3 of the festival's specification.
#[test]
fn every_kind_of_monster_has_its_own_value() {
    use MonsterKind::*;
    // Kind, strong, then far lucky, far unlucky, near lucky, near unlucky.
    let expected = [
        (CornerLeader, false, [20, 17, 26, 22]),
        (Private, false, [11, 10, 14, 13]),
        (CornerArcher, false, [3, 3, 3, 3]),
        (MiddleArcher, false, [8, 7, 10, 9]),
        (Heavy, false, [13, 12, 17, 14]),
        (Heavy, true, [20, 17, 26, 22]),
        (Light, false, [9, 8, 11, 10]),
        (Light, true, [11, 10, 14, 13]),
        (Supporter, false, [3, 3, 3, 3]),
        (Supporter, true, [8, 7, 10, 9]),
        (Chest, false, [42, 35, 55, 45]),
        (Flame, false, [42, 35, 55, 45]),
        (EvokedSpirit, false, [0, 0, 0, 0]),
    ];
    let mut oracle = Oracle::in_the_hall();
    let archer = oracle.add_monster(18066, CornerArcher, witch_place());
    let mut monster = oracle.details(archer).clone();
    for (kind, is_strong, values) in expected {
        (monster.kind, monster.is_strong) = (kind, is_strong);
        let value = |is_near, is_lucky| {
            festival::offerings::offerings_for(&monster, false, is_near, is_lucky)
        };
        let all = [
            value(false, true),
            value(false, false),
            value(true, true),
            value(true, false),
        ];
        assert_eq!(all, values, "{kind:?}, strong: {is_strong}");
    }
}

#[test]
fn a_stranger_who_touches_a_monster_makes_it_worth_less() {
    let mut oracle = Oracle::in_the_hall();
    oracle.go_to_second(15);
    let monster = oracle.monsters(MonsterKind::CornerLeader)[0];
    oracle.put(STRANGER, witch_place());
    oracle
        .world
        .objects
        .get_component_mut::<Position>(&STRANGER)
        .unwrap()
        .z = -4895;
    oracle.hit(STRANGER, monster);
    oracle.kill(LEADER, monster);
    assert_eq!(oracle.count(LEADER, BLOOD_OFFERING), 3);
}

#[test]
fn a_stranger_who_sees_the_fight_and_casts_makes_the_monsters_worth_less() {
    let mut oracle = Oracle::in_the_hall();
    oracle.go_to_second(15);
    let monster = oracle.monsters(MonsterKind::CornerLeader)[0];
    festival::monsters::on_skill_seen(&mut oracle.world, monster, LEADER);
    assert!(!oracle.details(monster).is_spoiled, "the party may cast");
    festival::monsters::on_skill_seen(&mut oracle.world, monster, STRANGER);
    assert!(oracle.details(monster).is_spoiled);
}

#[test]
fn a_kill_by_a_stranger_gives_nothing() {
    let mut oracle = Oracle::in_the_hall();
    oracle.go_to_second(15);
    let monster = oracle.monsters(MonsterKind::CornerLeader)[0];
    oracle.kill(STRANGER, monster);
    assert_eq!(oracle.count(LEADER, BLOOD_OFFERING), 0);
    assert_eq!(oracle.count(STRANGER, BLOOD_OFFERING), 0);
}

// --- how the monsters behave ----------------------------------------------------------

#[test]
fn a_monster_ignores_an_attacker_outside_the_hall() {
    let mut oracle = Oracle::in_the_hall();
    oracle.go_to_second(15);
    let monster = oracle.monsters(MonsterKind::CornerLeader)[0];
    oracle.hit(STRANGER, monster);
    assert_eq!(oracle.target_of(monster), None);
    assert!(!oracle.is_fighting(monster));
    assert!(oracle.details(monster).is_spoiled);
}

#[test]
fn an_archer_shoots_from_its_post_and_forgets_whoever_goes_too_far() {
    let mut oracle = Oracle::in_the_hall();
    let archer = oracle.add_monster(18066, MonsterKind::MiddleArcher, beside_the_witch(0, 0));
    assert!(crate::game_loop::abnormal::is_movement_disabled(
        &oracle.world,
        archer
    ));
    for (index, member) in MEMBERS.into_iter().enumerate() {
        oracle.put(member, beside_the_witch(0, 450 + 10 * index as i32));
    }
    oracle.go_to_second(4);
    assert!(oracle.is_fighting(archer));
    for member in MEMBERS {
        oracle.put(member, beside_the_witch(0, 800));
    }
    oracle.go_to_second(5);
    assert_eq!(oracle.target_of(archer), None);
    assert!(!oracle.is_fighting(archer));
}

#[test]
fn an_archer_put_to_sleep_disappears() {
    let mut oracle = Oracle::in_the_hall();
    let archer = oracle.add_monster(18066, MonsterKind::MiddleArcher, witch_place());
    // Sleep, which lands.
    oracle.force_rolls(&[0; 10]);
    land_skill_on_target(&mut oracle.world, 1069, archer);
    oracle.force_rolls(&[]);
    oracle.go_to_second(4);
    assert!(oracle.world.objects.contains_id(&archer));
    oracle.go_to_second(7);
    assert!(!oracle.world.objects.contains_id(&archer));
}

#[test]
fn a_weak_corner_leader_calls_archers_once() {
    let mut oracle = Oracle::in_the_hall();
    oracle.go_to_second(15);
    let leader = oracle.monsters(MonsterKind::CornerLeader)[0];
    oracle.hit(LEADER, leader);
    assert!(
        oracle.monsters(MonsterKind::CornerArcher).is_empty(),
        "he is still strong"
    );
    let vitals = oracle
        .world
        .objects
        .get_component_mut::<Vitals>(&leader)
        .unwrap();
    vitals.cur_hp = f64::from(vitals.max_hp) * 0.4;
    oracle.hit(LEADER, leader);
    let archer_count = oracle.monsters(MonsterKind::CornerArcher).len();
    assert!((1..=2).contains(&archer_count));
    for _ in 0..5 {
        oracle.hit(LEADER, leader);
    }
    assert_eq!(
        oracle.monsters(MonsterKind::CornerArcher).len(),
        archer_count
    );
}

#[test]
fn a_chest_runs_away_from_every_skill() {
    let mut oracle = Oracle::in_the_hall();
    let chest = oracle.add_monster(18114, MonsterKind::Chest, beside_the_witch(100, 0));
    festival::monsters::on_attacked(&mut oracle.world, chest, LEADER, true);
    let movement = oracle.world.objects.get_component::<Movement>(&chest);
    assert!(movement.is_some(), "it runs");
    assert!(!oracle.is_fighting(chest));
}

#[test]
fn a_flame_explodes_beside_the_witch_and_hurts_the_party() {
    let mut oracle = Oracle::in_the_hall();
    let flame = oracle.add_monster(18309, MonsterKind::Flame, beside_the_witch(0, 0));
    let hp_before = oracle
        .world
        .objects
        .get_component::<Vitals>(&101)
        .unwrap()
        .cur_hp;
    for second in 1..=15 {
        oracle.go_to_second(second);
        for _ in 0..10 {
            advance_ticks(&mut oracle.world, 1);
        }
    }
    let hp_after = oracle
        .world
        .objects
        .get_component::<Vitals>(&101)
        .unwrap()
        .cur_hp;
    assert!(
        oracle.monsters(MonsterKind::Flame).is_empty(),
        "it dies of its explosion"
    );
    assert!(
        crate::game_loop::helpers::is_dead(&oracle.world, flame)
            || !oracle.world.objects.contains_id(&flame)
    );
    assert!(hp_after < hp_before, "{hp_before} then {hp_after}");
    assert_eq!(oracle.count(LEADER, BLOOD_OFFERING), 0);
}

#[test]
fn a_flame_walks_to_the_witch() {
    let mut oracle = Oracle::in_the_hall();
    let flame = oracle.add_monster(18309, MonsterKind::Flame, beside_the_witch(300, 300));
    oracle.go_to_second(1);
    assert!(oracle.world.objects.has_component::<Movement>(&flame));
}

#[test]
fn a_heavy_monster_sends_all_light_troops_after_one_player() {
    let mut oracle = Oracle::in_the_hall();
    let heavy = oracle.add_monster(18062, MonsterKind::Heavy, witch_place());
    let light = oracle.add_monster(18063, MonsterKind::Light, beside_the_witch(300, 0));
    // Neither does the light monster change places nor the heavy one speak.
    oracle.force_rolls(&[99; 10]);
    oracle.hit(101, light);
    assert_ne!(oracle.target_of(light), Some(LEADER));
    oracle.received(102);
    // The heavy monster speaks, rests for 90 seconds and says the first line.
    oracle.force_rolls(&[0, 0, 0]);
    festival::monsters::on_attacked(&mut oracle.world, heavy, LEADER, false);
    assert!(has_text(&oracle.received(102), "Everyone, attack P100!"));
    assert_eq!(oracle.target_of(light), Some(LEADER));
    oracle.force_rolls(&[0, 0, 0]);
    festival::monsters::on_attacked(&mut oracle.world, heavy, 101, false);
    assert_eq!(oracle.target_of(light), Some(LEADER), "not twice in a row");
}

#[test]
fn a_light_monster_swaps_places_with_a_distant_attacker() {
    let mut oracle = Oracle::in_the_hall();
    let (old_place, attacker_place) = (beside_the_witch(400, 0), beside_the_witch(-400, 0));
    let light = oracle.add_monster(18065, MonsterKind::Light, old_place);
    oracle.put(LEADER, attacker_place);
    oracle.force_rolls(&[0]);
    festival::monsters::on_attacked(&mut oracle.world, light, LEADER, false);
    assert_eq!(oracle.place_of(LEADER), old_place);
    assert_eq!(oracle.place_of(light), attacker_place);
    let spirits = oracle.monsters(MonsterKind::EvokedSpirit);
    assert_eq!(spirits.len(), 2);
    assert!(
        spirits
            .iter()
            .all(|&spirit| oracle.target_of(spirit) == Some(LEADER))
    );
}

#[test]
fn idle_troops_gather_around_the_witch() {
    let mut oracle = Oracle::in_the_hall();
    for member in MEMBERS {
        oracle.put(member, (GUIDE_PLACE.0, GUIDE_PLACE.1));
    }
    let heavy = oracle.add_monster(18062, MonsterKind::Heavy, beside_the_witch(700, 700));
    oracle.go_to_second(4);
    assert!(oracle.world.objects.has_component::<Movement>(&heavy));
}

#[test]
fn archers_let_a_leaving_party_go() {
    let mut oracle = Oracle::in_the_hall();
    let archer = oracle.add_monster(18066, MonsterKind::MiddleArcher, witch_place());
    oracle.go_to_second(4);
    assert!(oracle.is_fighting(archer));
    oracle.click_witch(LEADER, "LeaveNow");
    oracle.go_to_second(9);
    assert!(!oracle.is_fighting(archer));
    assert!(
        oracle
            .world
            .objects
            .get_component::<Npc>(&archer)
            .unwrap()
            .core_ai_disabled
    );
}

// --- registering a score ---------------------------------------------------------------

#[test]
fn the_best_score_gives_the_side_the_points_of_the_level_range() {
    let mut oracle = Oracle::in_the_hall();
    oracle.come_back_with(301);
    oracle.set_time(OPENING_MS + 20 * MINUTE_MS);
    oracle.received(STRANGER);
    assert!(
        oracle
            .click(LEADER, "Register")
            .contains("week's top score")
    );
    let record = oracle.record(HALL).clone();
    assert_eq!(record.score, 301, "one point per offering");
    assert_eq!(record.members, "P100,P101,P102,P103,P104");
    assert_eq!(record.member_ids, MEMBERS);
    assert_eq!(record.elapsed_seconds, 22 * 60);
    assert_eq!(
        oracle.world.seven_signs.dawn_festival_score,
        LEVEL_SCORES[0]
    );
    assert_eq!(oracle.count(LEADER, BLOOD_OFFERING), 0);
    let shout = "P100 has obtained 301 Blood Offerings in the festival for levels below 32.";
    assert!(has_text(&oracle.received(STRANGER), shout));
    assert!(
        oracle
            .click(LEADER, "Register")
            .contains("must first participate"),
        "only once"
    );
}

#[test]
fn a_score_that_only_equals_the_record_is_not_registered() {
    let mut oracle = Oracle::in_the_hall();
    oracle.record(HALL).score = 50;
    oracle.come_back_with(50);
    assert!(
        oracle
            .click(LEADER, "Register")
            .contains("isn't high enough")
    );
    assert_eq!(oracle.record(HALL).members, "");
    assert_eq!(
        oracle.count(LEADER, BLOOD_OFFERING),
        0,
        "the offerings are used up"
    );
}

#[test]
fn the_points_go_to_the_side_that_is_ahead_and_a_tie_gives_none() {
    let dusk_hall = RoomKey {
        side: Cabal::Dusk,
        ..HALL
    };
    for (dusk_score, dawn_points) in [(100, 0), (99, LEVEL_SCORES[0])] {
        let mut oracle = Oracle::in_the_hall();
        oracle.record(dusk_hall).score = dusk_score;
        oracle.world.seven_signs.dusk_festival_score = LEVEL_SCORES[0];
        oracle.come_back_with(100);
        oracle.click(LEADER, "Register");
        assert_eq!(oracle.world.seven_signs.dawn_festival_score, dawn_points);
        assert_eq!(oracle.world.seven_signs.dusk_festival_score, 0);
    }
}

#[test]
fn a_score_expires_40_minutes_after_entering() {
    for (minutes, expected) in [(40, "week's top score"), (41, "Too late!")] {
        let mut oracle = Oracle::in_the_hall();
        oracle.come_back_with(10);
        oracle.set_time(OPENING_MS + (minutes - 2) * MINUTE_MS);
        assert!(
            oracle.click(LEADER, "Register").contains(expected),
            "after {minutes} minutes"
        );
    }
}

#[test]
fn only_the_leader_who_entered_can_register() {
    let mut oracle = Oracle::in_the_hall();
    oracle.come_back_with(10);
    assert!(oracle.click(101, "Register").contains("party leader"));
    oracle.form_party(&[101, 100, 102, 103, 104]);
    oracle.give(101, BLOOD_OFFERING, 10);
    assert!(
        oracle
            .click(101, "Register")
            .contains("brought your party into the festival")
    );
    assert_eq!(oracle.count(101, BLOOD_OFFERING), 10);
}

#[test]
fn a_member_who_was_not_in_the_festival_cannot_share_the_record() {
    let mut oracle = Oracle::in_the_hall();
    oracle.come_back_with(10);
    oracle.form_party(&[100, 101, 102, 103, STRANGER]);
    assert!(
        oracle
            .click(LEADER, "Register")
            .contains("all took part in the same festival")
    );
    assert_eq!(oracle.count(LEADER, BLOOD_OFFERING), 10);
}

#[test]
fn a_score_is_registered_in_the_room_where_it_was_made() {
    let mut oracle = Oracle::in_the_hall();
    oracle.come_back_with(10);
    let (x, y, z) = GUIDE_PLACE;
    add_test_npc(&mut oracle.world, 701, 31128, "FestivalGuide", 70, x, y, z);
    let answer = oracle.click_at(LEADER, 701, "Register");
    let page = answer
        .iter()
        .find_map(|packet| decode_npc_html(packet))
        .unwrap();
    assert!(page.contains("the room where you fought"), "{page}");
}

#[test]
fn a_very_good_party_receives_20_fragments_each_and_only_once() {
    let mut oracle = Oracle::in_the_hall();
    assert_eq!(
        oracle.click(LEADER, "RiftFragments"),
        "",
        "nobody has been invited"
    );
    oracle.come_back_with(3000);
    assert!(
        oracle
            .click(LEADER, "Register")
            .contains("Rift of Dimension")
    );
    for _ in 0..2 {
        oracle.click(LEADER, "RiftFragments");
        assert_eq!(oracle.count(LEADER, DIMENSIONAL_FRAGMENT), 20);
        assert_eq!(oracle.count(104, DIMENSIONAL_FRAGMENT), 20);
    }
    oracle.click(LEADER, "RiftParty");
    let place = (GUIDE_PLACE.0, GUIDE_PLACE.1);
    assert_eq!(
        oracle.place_of(LEADER),
        place,
        "and cannot go to the Rift as well"
    );
}

#[test]
fn a_very_good_party_can_go_to_the_rift() {
    let mut oracle = Oracle::in_the_hall();
    oracle.come_back_with(3000);
    oracle.click(LEADER, "Register");
    oracle.click(LEADER, "RiftParty");
    assert_eq!(oracle.place_of(103), (-114_796, -179_334));
}

#[test]
fn the_high_scores_page_shows_the_date_of_the_record() {
    let mut oracle = Oracle::new();
    let record = oracle.record(HALL);
    (record.score, record.members, record.date_ms) = (50, "Alpha,Beta".into(), MONDAY_MS);
    let page = oracle.click(LEADER, "HighScores");
    assert!(
        page.contains("2026/12/21. Score 50<br1>Alpha, Beta"),
        "{page}"
    );
    assert!(page.contains("Dusk</font>: No record exists."));
    assert!(page.contains("Side: Lords of Dawn"));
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
    let packet = server_packets::ssq_status(
        &oracle.world.seven_signs,
        &oracle.world.festival,
        LEADER,
        2,
        false,
    );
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

// --- the fees ------------------------------------------------------------------------

#[test]
fn the_fees_of_the_lost_level_ranges_move_to_the_won_ones() {
    let mut oracle = Oracle::new();
    oracle
        .record(RoomKey {
            side: Cabal::Dawn,
            festival_id: 0,
        })
        .score = 10;
    oracle
        .record(RoomKey {
            side: Cabal::Dawn,
            festival_id: 1,
        })
        .score = 10;
    oracle
        .record(RoomKey {
            side: Cabal::Dusk,
            festival_id: 2,
        })
        .score = 10;
    oracle.world.seven_signs.dawn_festival_score = 500;
    oracle.world.seven_signs.festival_accumulated_bonus = [1000, 1000, 8000, 0, 0];
    crate::game_loop::seven_signs::handle_period_change(&mut oracle.world);
    assert_eq!(oracle.world.seven_signs.previous_winner, Cabal::Dawn);
    let fees = oracle.world.seven_signs.festival_accumulated_bonus;
    assert_eq!(fees, [1000 + 3000, 1000 + 5000, 0, 0, 0]);
}

#[test]
fn a_draw_leaves_the_fees_where_they_are() {
    let mut oracle = Oracle::new();
    oracle.world.seven_signs.festival_accumulated_bonus = [1000, 0, 8000, 0, 0];
    festival::pools::move_fees_to_won_ranges(&mut oracle.world, Cabal::None);
    assert_eq!(
        oracle.world.seven_signs.festival_accumulated_bonus,
        [1000, 0, 8000, 0, 0]
    );
}

/// The party holds the record, Dawn has won and the shares are paid out.
fn seal_validation_with_a_winning_party() -> Oracle {
    let mut oracle = Oracle::new();
    oracle.world.seven_signs.period = Period::SealValidation;
    oracle.world.seven_signs.previous_winner = Cabal::Dawn;
    oracle.world.seven_signs.festival_accumulated_bonus = [2700, 0, 0, 0, 0];
    let record = oracle.record(HALL);
    (record.score, record.member_ids) = (50, MEMBERS.to_vec());
    record.members = "P100,P101,P102,P103,P104".into();
    oracle
}

#[test]
fn every_member_of_the_best_party_receives_an_equal_share_once() {
    let mut oracle = seal_validation_with_a_winning_party();
    for member in MEMBERS {
        assert!(
            oracle
                .click(member, "Claim")
                .contains("Please accept this reward")
        );
        assert!(
            oracle
                .click(member, "Claim")
                .contains("already get your bonus")
        );
        assert_eq!(oracle.count(member, ANCIENT_ADENA), 540);
    }
    assert_eq!(oracle.world.seven_signs.festival_accumulated_bonus[0], 2700);
}

#[test]
fn nobody_else_receives_a_share() {
    let mut oracle = seal_validation_with_a_winning_party();
    assert!(oracle.click(STRANGER, "Claim").contains("aren't eligible"));
    oracle.world.seven_signs.previous_winner = Cabal::Dusk;
    assert!(
        oracle
            .click(LEADER, "Claim")
            .contains("only given to winners")
    );
    oracle.world.seven_signs.period = Period::Competition;
    assert!(
        oracle
            .click(LEADER, "Claim")
            .contains("week after the competition")
    );
    assert_eq!(
        oracle.count(LEADER, ANCIENT_ADENA) + oracle.count(STRANGER, ANCIENT_ADENA),
        0
    );
}

#[test]
fn a_new_cycle_starts_without_records_fees_or_offerings() {
    let mut oracle = seal_validation_with_a_winning_party();
    oracle.give(LEADER, BLOOD_OFFERING, 5);
    for _ in 0..2 {
        crate::game_loop::seven_signs::handle_period_change(&mut oracle.world);
    }
    assert_eq!(oracle.world.seven_signs.festival_accumulated_bonus, [0; 5]);
    assert_eq!(oracle.world.festival.signs_cycle, 2);
    assert_eq!(oracle.record(HALL).score, 0);
    assert_eq!(oracle.count(LEADER, BLOOD_OFFERING), 0);
}

// --- the database -----------------------------------------------------------------------

struct SavedOracle {
    oracle: Oracle,
    test_db: commons::db::testing::TestDb,
    conn: models::sea_orm::DatabaseConnection,
}

impl SavedOracle {
    async fn new(tag: &str, oracle: Oracle) -> Self {
        use models::sea_orm::{ConnectionTrait, Statement};
        let test_db = migrated_db(tag).await;
        let conn = commons::db::connect(&test_db.url, 1).await.unwrap();
        for member in MEMBERS {
            let insert = format!(
                "INSERT INTO characters (account_name, \"charId\", char_name) VALUES ('a{member}', {member}, 'P{member}')"
            );
            conn.execute_raw(Statement::from_string(conn.get_database_backend(), insert))
                .await
                .unwrap();
            let save = crate::game_loop::net::build_save_data(&oracle.world, member).unwrap();
            db::store_player(&conn, &save).await;
        }
        SavedOracle {
            oracle,
            test_db,
            conn,
        }
    }

    /// Writes only what the festival itself saved, as if the server crashed
    /// right afterwards, and starts a new server from the database.
    async fn crash_and_restart(&mut self) {
        while let Ok(command) = self.oracle.db.try_recv() {
            if let db::DbCommand::StorePlayersWithFestival {
                saves,
                records,
                status,
            } = command
            {
                db::store_players_with_festival(&self.conn, saves, records, status).await;
            }
        }
        let now_ms = self.oracle.world.now_millis();
        let next_period_change_ms = self.oracle.world.seven_signs.next_period_change_ms;
        let mut restarted = Oracle::new();
        restarted.set_time(now_ms);
        restarted.world.id_pool = self.oracle.world.id_pool.clone();
        restarted.next_item_oid = self.oracle.next_item_oid;
        restarted.world.festival = Default::default();
        restarted.world.seven_signs = Default::default();
        let db::DbEvent::SevenSignsLoaded {
            status,
            players,
            festival,
        } = db::load_seven_signs(&self.conn).await
        else {
            panic!("expected the Seven Signs state");
        };
        crate::game_loop::seven_signs::apply_loaded(&mut restarted.world, status, players);
        festival::apply_loaded(&mut restarted.world, festival);
        restarted.world.seven_signs.next_period_change_ms = next_period_change_ms;
        for member in MEMBERS {
            restarted
                .world
                .seven_signs
                .sign_up(member, Cabal::Dawn, Seal::Avarice);
            let (event_tx, event_rx) = std::sync::mpsc::channel();
            let client_id = Oracle::client_index(member) as u32 + 1;
            let event_tx = db::EventTx(event_tx);
            db::reload(
                &self.conn,
                &event_tx,
                client_id,
                format!("a{member}"),
                false,
            )
            .await;
            let crate::events::GameEvent::Db(db::DbEvent::CharactersLoaded { mut chars, .. }) =
                event_rx.recv().unwrap()
            else {
                panic!("expected the character list");
            };
            restarted.world.objects.despawn(&member);
            let bundle = Player::from_char(&restarted.world.data, &chars.remove(0));
            let rx = ingame_bundle(&mut restarted.world, client_id, vec![], bundle);
            restarted.rxs[Oracle::client_index(member)] = rx;
        }
        restarted.form_party(&MEMBERS);
        self.oracle = restarted;
    }

    async fn finish(self) {
        self.conn.close().await.unwrap();
        self.test_db.remove().await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_payment_and_the_right_to_register_survive_a_crash() {
    let mut saved = SavedOracle::new("festival_entry", Oracle::new()).await;
    saved.oracle.give(LEADER, BLUE_STONE, 1000);
    saved.oracle.give(102, BLOOD_OFFERING, 4);
    saved.oracle.click(LEADER, "Teleport 6360");
    saved.crash_and_restart().await;
    let oracle = &mut saved.oracle;
    assert_eq!(oracle.count(LEADER, BLUE_STONE), 100);
    assert_eq!(oracle.count(102, BLOOD_OFFERING), 0);
    assert_eq!(oracle.world.seven_signs.festival_accumulated_bonus[0], 2700);
    oracle.come_back_with(12);
    assert!(
        oracle
            .click(LEADER, "Register")
            .contains("week's top score")
    );
    saved.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_registered_score_survives_a_crash_and_cannot_be_registered_again() {
    let mut saved = SavedOracle::new("festival_record", Oracle::in_the_hall()).await;
    saved.oracle.come_back_with(3000);
    saved.oracle.click(LEADER, "Register");
    let record = saved.oracle.record(HALL).clone();
    saved.crash_and_restart().await;
    let oracle = &mut saved.oracle;
    assert_eq!(*oracle.record(HALL), record);
    assert_eq!(record.member_ids, MEMBERS);
    assert_eq!(
        oracle.world.seven_signs.dawn_festival_score,
        LEVEL_SCORES[0]
    );
    assert_eq!(oracle.count(LEADER, BLOOD_OFFERING), 0);
    assert!(
        oracle
            .click(LEADER, "Register")
            .contains("must first participate")
    );

    oracle.click(LEADER, "RiftFragments");
    saved.crash_and_restart().await;
    let oracle = &mut saved.oracle;
    assert_eq!(oracle.count(103, DIMENSIONAL_FRAGMENT), 20);
    oracle.click(LEADER, "RiftFragments");
    assert_eq!(
        oracle.count(103, DIMENSIONAL_FRAGMENT),
        20,
        "the gift is used up"
    );
    saved.finish().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_share_of_the_fees_is_not_paid_again_after_a_crash() {
    let oracle = seal_validation_with_a_winning_party();
    let mut saved = SavedOracle::new("festival_claim", oracle).await;
    festival::save(&saved.oracle.world);
    while let Ok(command) = saved.oracle.db.try_recv() {
        if let db::DbCommand::SaveSevenSignsFestival { rows } = command {
            db::save_festival(&saved.conn, rows).await;
        }
    }
    saved.oracle.click(LEADER, "Claim");
    saved.crash_and_restart().await;
    let oracle = &mut saved.oracle;
    assert_eq!(oracle.count(LEADER, ANCIENT_ADENA), 540);
    assert!(
        oracle
            .click(LEADER, "Claim")
            .contains("already get your bonus")
    );
    assert_eq!(oracle.count(LEADER, ANCIENT_ADENA), 540);
    let answer = oracle.click(101, "Claim");
    assert!(answer.contains("Please accept this reward"), "{answer}");
    saved.crash_and_restart().await;
    assert_eq!(saved.oracle.count(101, ANCIENT_ADENA), 540);
    assert_eq!(saved.oracle.record(HALL).claimed_ids, [100, 101]);
    saved.finish().await;
}

#[test]
fn festival_monsters_are_always_aggressive() {
    let npcs = dist::npcs();
    let template = npcs.get(18009).expect("a festival monster");
    assert_eq!(template.type_name, "FestivalMonster");
    assert!(template.is_aggressive);
    assert!(!template.random_animation);
}
