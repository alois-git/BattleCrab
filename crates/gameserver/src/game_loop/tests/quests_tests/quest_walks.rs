//! Quests walked the way a client plays them: a page is opened by talking, and only
//! a link that the open page contains can be clicked. This finds the dead ends that
//! tests which send events directly cannot see.

use super::ct0_q222_q263::{give, kill_with, quest_rows, setup};
use super::*;

struct Walk {
    world: World,
    rx: Rx,
    quest: &'static str,
    /// Npc id and object id.
    npcs: Vec<(i32, i32)>,
    page: String,
}

impl Walk {
    fn new(quest: &'static str, level: i32, items: &[(i32, &str, bool)], npcs: &[i32]) -> Self {
        let (world, rx, oids) = setup(level, items, npcs);
        let npcs = npcs.iter().copied().zip(oids).collect();
        Self {
            world,
            rx,
            quest,
            npcs,
            page: String::new(),
        }
    }

    fn talk(&mut self, npc_id: i32) {
        let npc = self.npcs.iter().find(|(id, _)| *id == npc_id).unwrap().1;
        self.page = talk(&mut self.world, &mut self.rx, npc, self.quest).unwrap_or_default();
    }

    fn links(&self) -> Vec<String> {
        let start = format!("action=\"bypass Script {} ", self.quest);
        // `-h` only tells the client to hide the window.
        self.page
            .replace("bypass -h ", "bypass ")
            .split(&start)
            .skip(1)
            .map(|rest| rest.split('"').next().unwrap().to_string())
            .collect()
    }

    fn click(&mut self, link: &str) {
        assert!(
            self.links().iter().any(|offered| offered == link),
            "step {:?}: no link {link} on this page: {}",
            self.cond(),
            self.page
        );
        drain(&mut self.rx);
        let command = format!("Script {} {link}", self.quest);
        handle_request_bypass_to_server(&mut self.world, 1, &bypass_body(&command));
        self.page = last_html(&drain(&mut self.rx)).unwrap_or_default();
    }

    /// Talk to an NPC, then click one page link after the other (without `.htm`).
    fn visit(&mut self, npc_id: i32, pages: &[&str]) {
        self.talk(npc_id);
        for page in pages {
            self.click(&format!("{npc_id}-{page}.htm"));
        }
    }

    fn cond(&self) -> Option<i32> {
        quest_cond(&self.world, PLAYER, self.quest)
    }

    fn assert_cond(&self, cond: i32) {
        assert_eq!(self.cond(), Some(cond), "last page: {}", self.page);
    }

    fn count(&self, item: i32) -> i64 {
        item_count(&self.world, PLAYER, item)
    }

    fn is_completed(&self) -> bool {
        quest_completed(&self.world, PLAYER, self.quest)
    }

    /// Plays at random: opens pages, closes them, clicks any of their links. Whatever
    /// the player did before, the quest must still come to its end.
    fn wander_to_the_end(&mut self, seed: u64, mut other_action: impl FnMut(&mut Self)) {
        const MAX_ACTIONS: usize = 200_000;
        let mut state = seed;
        let mut random_below = move |bound: usize| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) as usize % bound
        };
        for _ in 0..MAX_ACTIONS {
            if self.is_completed() {
                return;
            }
            let links = self.links();
            if links.is_empty() || random_below(20) == 0 {
                let npc = self.npcs[random_below(self.npcs.len())].0;
                self.talk(npc);
            } else {
                let link = links[random_below(links.len())].clone();
                self.click(&link);
            }
            other_action(self);
        }
        panic!(
            "{} (seed {seed}) is stuck at step {:?}, page: {}",
            self.quest,
            self.cond(),
            self.page
        );
    }
}

const SEEDS: std::ops::Range<u64> = 1..9;

fn complete(world: &mut World, quest: &str) {
    let quests = world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap();
    quests.0.entry(quest.to_string()).or_default().state = model::quest::state::COMPLETED;
}

fn player_exp(world: &World) -> i64 {
    world.objects.get_component::<Player>(&PLAYER).unwrap().exp
}

/// A second player, in a party with the first one, with the quest at `cond`.
fn add_party_member(walk: &mut Walk, member: i32, cond: i32) -> Rx {
    let rx = ingame_player(&mut walk.world, 2, member, 0, 0, 0);
    seed_started(&mut walk.world, member, walk.quest, cond);
    make_party(&mut walk.world, &[PLAYER, member], LootRule::FindersKeepers);
    rx
}

// Q111

const MARQUEZ: i32 = 32113;
const MUSHIKA: i32 = 32114;
const ASAMAH: i32 = 32115;
const KIRIKASHIN: i32 = 32116;

#[test]
fn q00111_can_be_finished() {
    let mut items = quest_rows(8768..=8773);
    items.extend([(8763, "Elrokian Trap", false), (8764, "Trap Stone", false)]);
    let mut walk = Walk::new(
        "Q00111_ElrokianHuntersProof",
        75,
        &items,
        &[MARQUEZ, MUSHIKA, ASAMAH, KIRIKASHIN],
    );
    walk.visit(MARQUEZ, &["001a", "001b", "002"]);
    walk.talk(MUSHIKA);
    walk.visit(ASAMAH, &["002"]);
    walk.visit(MARQUEZ, &["004", "005", "006", "007", "008", "009"]);
    walk.assert_cond(4);
    kill_with(&mut walk.world, 22201, &[0]);
    assert_eq!(
        walk.count(8770),
        0,
        "no trophies before Asamah asks for them"
    );
    for _ in 0..50 {
        kill_with(&mut walk.world, 22197, &[0]);
    }
    walk.assert_cond(5);
    walk.visit(
        MARQUEZ,
        &["011", "012", "013", "014", "015", "016", "017", "018"],
    );
    walk.talk(KIRIKASHIN);
    assert_eq!(
        walk.count(8769),
        1,
        "a closed window does not cost the letter"
    );
    walk.visit(KIRIKASHIN, &["002", "003"]);
    assert_eq!(walk.count(8769), 0);
    walk.visit(KIRIKASHIN, &["005"]);
    walk.visit(ASAMAH, &["004", "005", "006"]);
    walk.assert_cond(10);
    for monster in [22202, 22205, 22221] {
        for _ in 0..10 {
            kill_with(&mut walk.world, monster, &[0]);
        }
    }
    walk.assert_cond(11);
    walk.talk(ASAMAH);
    walk.visit(KIRIKASHIN, &["007"]);
    assert!(walk.is_completed());
    assert_eq!((walk.count(8763), walk.count(8764)), (1, 100));
}

// Q114

const YUMI: i32 = 32041;
const STONES: i32 = 32046;
const WENDY: i32 = 32047;
const BOX: i32 = 32050;
const NEWYEAR: i32 = 31961;
const GOLEM: i32 = 27318;
const STARSTONE_FOR_THE_STONES: i32 = 8289;

fn old_manager() -> Walk {
    let mut walk = Walk::new(
        "Q00114_ResurrectionOfAnOldManager",
        49,
        &quest_rows([8288, 8090, 8091, 8287, STARSTONE_FOR_THE_STONES]),
        &[YUMI, WENDY, BOX, STONES, NEWYEAR],
    );
    register_npc(&mut walk.world, GOLEM, "Monster", 50);
    complete(&mut walk.world, "Q00121_PavelTheGiant");
    give(&mut walk.world, 57, 3000);
    walk
}

/// From the start to Wendy's question, with the given answer.
fn answer_wendy(walk: &mut Walk, answer: &str) {
    walk.visit(YUMI, &["02", "03", "04", "05", "06", "07"]);
    walk.visit(WENDY, &["02"]);
    walk.visit(WENDY, &["02", "01", "03", "01", answer]);
    let after_the_answer = [
        "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
    ];
    walk.visit(YUMI, &after_the_answer[..1]);
    for page in &after_the_answer[1..] {
        walk.click(&format!("{YUMI}-{page}.htm"));
    }
    walk.assert_cond(6);
}

/// Dr. Chaos's box and the Starstone, then back to Wendy.
fn fetch_the_starstone(walk: &mut Walk) {
    walk.assert_cond(13);
    walk.visit(BOX, &["02"]);
    walk.visit(BOX, &["04"]);
    walk.visit(WENDY, &["25"]);
    walk.talk(WENDY);
    walk.assert_cond(16);
}

fn find_the_stones(walk: &mut Walk) {
    walk.visit(YUMI, &["23", "24", "25"]);
    walk.assert_cond(17);
    walk.talk(STONES);
    walk.visit(STONES, &["02"]);
    walk.assert_cond(19);
    walk.visit(YUMI, &["28"]);
    assert_eq!(walk.count(8091), 0, "Yumi has the detector back");
    walk.visit(YUMI, &["29", "30"]);
}

fn take_the_letter_to_newyear(walk: &mut Walk) {
    walk.assert_cond(21);
    walk.visit(NEWYEAR, &["02"]);
}

fn place_the_starstone(walk: &mut Walk) {
    assert_eq!(walk.count(STARSTONE_FOR_THE_STONES), 1);
    walk.talk(YUMI);
    let exp = player_exp(&walk.world);
    walk.visit(STONES, &["04", "05", "06"]);
    assert!(walk.is_completed());
    assert_eq!(player_exp(&walk.world), exp, "no XP, as in aCis");
}

#[test]
fn q00114_speaking_up_for_wendy_and_asking_about_the_golem() {
    let mut walk = old_manager();
    answer_wendy(&mut walk, "05");
    walk.visit(WENDY, &["11", "12", "13"]);
    walk.visit(
        WENDY,
        &["15", "16", "15", "17", "15", "18", "19", "15", "20"],
    );
    walk.visit(WENDY, &["21", "22", "23"]);
    fetch_the_starstone(&mut walk);
    find_the_stones(&mut walk);
    walk.click("32041-31.htm");
    walk.click("32041-36.htm");
    walk.visit(WENDY, &["36", "37", "39"]);
    walk.visit(WENDY, &["36", "37", "38"]);
    assert_eq!(walk.count(57), 0, "Wendy sells her Starstone for 3,000");
    place_the_starstone(&mut walk);
}

#[test]
fn q00114_speaking_up_for_wendy_and_asking_about_her_past() {
    let mut walk = old_manager();
    answer_wendy(&mut walk, "05");
    walk.visit(WENDY, &["11", "28", "29", "30", "31", "30", "32", "30"]);
    walk.visit(WENDY, &["33", "34"]);
    walk.assert_cond(9);
    find_the_stones(&mut walk);
    walk.click("32041-32.htm");
    take_the_letter_to_newyear(&mut walk);
    place_the_starstone(&mut walk);
}

#[test]
fn q00114_threatening_wendy_and_fighting_the_golem() {
    let mut walk = old_manager();
    answer_wendy(&mut walk, "06");
    walk.visit(WENDY, &["11a", "12a", "13a", "15a"]);
    let golem = npcs_of(&mut walk.world, GOLEM)[0];
    walk.visit(WENDY, &["15a"]);
    assert_eq!(
        npcs_of(&mut walk.world, GOLEM),
        [golem],
        "one golem at a time"
    );
    // Somebody else kills it, so Wendy calls another one.
    npc::npc_do_die(&mut walk.world, golem, NPC_OID);
    walk.assert_cond(10);
    walk.visit(WENDY, &["15a"]);
    let golem = npcs_of(&mut walk.world, GOLEM)
        .into_iter()
        .find(|&oid| oid != golem)
        .expect("a second golem");
    npc::npc_do_die(&mut walk.world, golem, PLAYER);
    walk.assert_cond(11);
    walk.visit(WENDY, &["17a"]);
    find_the_stones(&mut walk);
    walk.click("32041-31.htm");
    walk.click("32041-32.htm");
    take_the_letter_to_newyear(&mut walk);
    place_the_starstone(&mut walk);
}

#[test]
fn q00114_the_golem_leaves_after_five_minutes_and_can_be_called_again() {
    let mut walk = old_manager();
    answer_wendy(&mut walk, "06");
    walk.visit(WENDY, &["11a", "12a", "13a", "15a"]);
    advance_ticks(&mut walk.world, 2_990);
    assert_eq!(npcs_of(&mut walk.world, GOLEM).len(), 1);
    advance_ticks(&mut walk.world, 20);
    assert!(npcs_of(&mut walk.world, GOLEM).is_empty());
    walk.visit(WENDY, &["15a"]);
    assert_eq!(npcs_of(&mut walk.world, GOLEM).len(), 1);
}

#[test]
fn q00114_telling_wendy_the_truth() {
    let mut walk = old_manager();
    answer_wendy(&mut walk, "07");
    walk.visit(WENDY, &["15", "20", "21", "22", "23"]);
    fetch_the_starstone(&mut walk);
    find_the_stones(&mut walk);
    walk.click("32041-32.htm");
    take_the_letter_to_newyear(&mut walk);
    place_the_starstone(&mut walk);
}

#[test]
fn q00114_has_no_dead_end() {
    for seed in SEEDS {
        old_manager().wander_to_the_end(seed, |walk| {
            for golem in npcs_of(&mut walk.world, GOLEM) {
                npc::npc_do_die(&mut walk.world, golem, PLAYER);
            }
        });
    }
}

// Q115

const RAFFORTY: i32 = 32020;
const MISA: i32 = 32018;
const KIERRE: i32 = 32022;
const SCULPTURES: [i32; 4] = [32021, 32077, 32078, 32079];
const TABLET: i32 = 8081;

fn other_side_of_truth() -> Walk {
    let mut npcs = vec![RAFFORTY, MISA, KIERRE];
    npcs.extend(SCULPTURES);
    Walk::new(
        "Q00115_TheOtherSideOfTruth",
        53,
        &quest_rows(8079..=8082),
        &npcs,
    )
}

fn go_to_the_sculptures(walk: &mut Walk) {
    walk.visit(RAFFORTY, &["02"]);
    walk.talk(MISA);
    walk.visit(RAFFORTY, &["05", "07", "08", "12"]);
    walk.talk(RAFFORTY);
    walk.visit(MISA, &["04"]);
    walk.assert_cond(7);
}

fn return_with_the_report(walk: &mut Walk) {
    walk.visit(KIERRE, &["02"]);
    walk.visit(RAFFORTY, &["16"]);
    walk.assert_cond(10);
}

#[test]
fn q00115_the_tablet_lies_under_the_third_sculpture_in_any_order() {
    for order in [[0, 1, 2, 3], [3, 2, 1, 0], [2, 0, 3, 1], [1, 3, 0, 2]] {
        let mut walk = other_side_of_truth();
        go_to_the_sculptures(&mut walk);
        let [first, second, third, fourth] = order.map(|i| SCULPTURES[i]);
        for sculpture in [first, second, first] {
            walk.talk(sculpture);
            assert!(walk.links().is_empty(), "nothing under {sculpture}");
        }
        // The window can be closed before the choice.
        walk.talk(third);
        walk.talk(third);
        walk.click("Sculpture-04.htm");
        assert_eq!(walk.count(TABLET), 1);
        walk.talk(third);
        assert!(walk.links().is_empty(), "only one tablet");
        walk.talk(fourth);
        walk.click("Sculpture-04a.htm");
        walk.assert_cond(8);
        return_with_the_report(&mut walk);
        walk.visit(RAFFORTY, &["18"]);
        assert!(walk.is_completed());
        assert_eq!(walk.count(57), 115_673);
    }
}

#[test]
fn q00115_a_player_who_denies_having_the_tablet_is_paid_too() {
    let mut walk = other_side_of_truth();
    go_to_the_sculptures(&mut walk);
    for sculpture in &SCULPTURES[..3] {
        walk.talk(*sculpture);
    }
    walk.click("Sculpture-04.htm");
    walk.talk(SCULPTURES[3]);
    walk.click("Sculpture-04a.htm");
    return_with_the_report(&mut walk);
    walk.visit(RAFFORTY, &["19"]);
    assert!(walk.page.contains("What's that in your pocket?"));
    assert!(walk.is_completed());
}

#[test]
fn q00115_the_tablet_can_be_ignored_and_fetched_later() {
    for answer in ["18", "19"] {
        let mut walk = other_side_of_truth();
        go_to_the_sculptures(&mut walk);
        for sculpture in &SCULPTURES[..3] {
            walk.talk(*sculpture);
        }
        walk.click("Sculpture-05.htm");
        walk.talk(SCULPTURES[3]);
        walk.click("Sculpture-04a.htm");
        assert_eq!(walk.count(TABLET), 0);
        return_with_the_report(&mut walk);
        walk.visit(RAFFORTY, &[answer]);
        walk.assert_cond(11);
        walk.talk(SCULPTURES[1]);
        walk.talk(RAFFORTY);
        assert!(walk.is_completed());
    }
}

#[test]
fn q00115_a_player_stuck_before_the_fix_goes_on() {
    let mut walk = other_side_of_truth();
    seed_started(&mut walk.world, PLAYER, walk.quest, 7);
    for sculpture in SCULPTURES {
        set_quest_var(&mut walk.world, walk.quest, &sculpture.to_string());
    }
    walk.talk(SCULPTURES[0]);
    walk.click("Sculpture-04a.htm");
    walk.assert_cond(8);
}

fn set_quest_var(world: &mut World, quest: &str, var: &str) {
    let quests = world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap();
    quests
        .0
        .get_mut(quest)
        .unwrap()
        .vars
        .insert(var.into(), "1".into());
}

#[test]
fn q00115_has_no_dead_end() {
    for seed in SEEDS {
        other_side_of_truth().wander_to_the_end(seed, |_| {});
    }
}

// Q117

const ABEY: i32 = 32053;
const GHOST: i32 = 32054;
const ANCIENT_GHOST: i32 = 32055;
const OBI: i32 = 32052;
const HAMMER_BOX: i32 = 32076;
const GREY_STAR: i32 = 8495;
const BANDIT_WARRIOR: i32 = 22023;

fn distant_stars() -> Walk {
    let npcs = [ABEY, GHOST, ANCIENT_GHOST, OBI, HAMMER_BOX];
    Walk::new(
        "Q00117_TheOceanOfDistantStars",
        39,
        &quest_rows([8488, GREY_STAR]),
        &npcs,
    )
}

#[test]
fn q00117_can_be_finished_in_a_party() {
    const MEMBER: i32 = 3002;
    let mut walk = distant_stars();
    walk.visit(ABEY, &["02"]);
    walk.visit(ANCIENT_GHOST, &["02"]);
    walk.visit(OBI, &["02"]);
    walk.visit(ABEY, &["04"]);
    walk.visit(HAMMER_BOX, &["02"]);
    walk.visit(ABEY, &["06"]);
    walk.visit(OBI, &["04"]);
    let quest = walk.quest;
    let _member_rx = add_party_member(&mut walk, MEMBER, 7);
    kill_with(&mut walk.world, BANDIT_WARRIOR, &[200_001]);
    walk.assert_cond(7);
    kill_with(&mut walk.world, BANDIT_WARRIOR, &[200_000]);
    walk.assert_cond(8);
    assert_eq!(walk.count(GREY_STAR), 1);
    assert_eq!(
        quest_cond(&walk.world, MEMBER, quest),
        Some(7),
        "the star and the step go to the same player"
    );
    walk.visit(OBI, &["06"]);
    walk.visit(ANCIENT_GHOST, &["04"]);
    let exp = player_exp(&walk.world);
    walk.visit(GHOST, &["02", "03"]);
    assert!(walk.is_completed());
    assert_eq!((player_exp(&walk.world) - exp, walk.count(57)), (63_591, 0));
}

#[test]
fn q00117_a_player_left_without_the_star_can_still_get_one() {
    let mut walk = distant_stars();
    seed_started(&mut walk.world, PLAYER, walk.quest, 8);
    kill_with(&mut walk.world, BANDIT_WARRIOR, &[0]);
    kill_with(&mut walk.world, BANDIT_WARRIOR, &[0]);
    assert_eq!(walk.count(GREY_STAR), 1);
    walk.assert_cond(8);
}

// Q120

const NORTH_DEVICE: i32 = 32042;
const EAST_DEVICE: i32 = 32043;
const WEST_DEVICE: i32 = 32044;
const BOOKSHELF: i32 = 32045;
const LOCKED_REPORT: i32 = 8058;
const OPENED_REPORT: i32 = 8059;
const KEY_OF_ENIGMA: i32 = 8060;

/// With the real items and skills, because the key opens the report by a skill.
fn last_research() -> Walk {
    let npcs = [
        STONES,
        YUMI,
        WENDY,
        NORTH_DEVICE,
        EAST_DEVICE,
        WEST_DEVICE,
        BOOKSHELF,
    ];
    let mut walk = Walk::new("Q00120_PavelsLastResearch", 50, &[], &npcs);
    walk.world.data.item_data = dist::items_owned();
    walk.world.data.skill_data = dist::skills_owned();
    complete(&mut walk.world, "Q00114_ResurrectionOfAnOldManager");
    walk
}

fn use_key(walk: &mut Walk) {
    let inventory = walk
        .world
        .objects
        .get_component::<Inventory>(&PLAYER)
        .unwrap();
    let Some(key) = inventory
        .first_of_item(KEY_OF_ENIGMA)
        .map(|item| item.object_id)
    else {
        return;
    };
    items::handle_use_item(&mut walk.world, 1, &use_item_body(key));
    advance_ticks(&mut walk.world, 30);
}

fn enter_password(walk: &mut Walk, device: i32, letters: [&str; 3]) {
    walk.visit(device, &["02"]);
    for letter in letters {
        walk.click(letter);
    }
}

fn finish_last_research(walk: &mut Walk) {
    walk.assert_cond(5);
    walk.visit(STONES, &["11", "12"]);
    walk.visit(WENDY, &["09", "10"]);
    walk.visit(YUMI, &["08", "09", "10", "11", "12"]);
    walk.visit(WENDY, &["13", "14", "15"]);
    walk.visit(
        STONES,
        &[
            "15", "16", "17", "18", "19", "20", "21", "22", "24", "23", "25",
        ],
    );
    enter_password(walk, NORTH_DEVICE, ["w1_1", "w1_2", "32042-06.htm"]);
    walk.visit(
        NORTH_DEVICE,
        &[
            "07", "06", "08", "09", "10", "11", "10", "12", "10", "13", "10", "15",
        ],
    );
    walk.visit(STONES, &["27", "28", "28a", "28c", "28", "28b", "28", "29"]);
    walk.visit(WENDY, &["17", "18"]);
    walk.visit(BOOKSHELF, &["02"]);
    assert_eq!(
        (walk.count(LOCKED_REPORT), walk.count(OPENED_REPORT)),
        (1, 0)
    );
    walk.visit(YUMI, &["15", "16"]);
    walk.talk(YUMI);
    assert!(walk.links().is_empty(), "the report must be opened first");
    use_key(walk);
    assert_eq!(
        (walk.count(LOCKED_REPORT), walk.count(OPENED_REPORT)),
        (0, 1),
        "opened with the key"
    );
    walk.visit(YUMI, &["19", "21", "22", "24", "25"]);
    enter_password(walk, EAST_DEVICE, ["w2_1", "w2_2", "32043-06.htm"]);
    walk.visit(
        EAST_DEVICE,
        &[
            "11", "12", "13", "14", "15", "18", "19", "20", "15", "25", "28", "25", "15", "30",
        ],
    );
    walk.visit(STONES, &["32", "33", "34", "35"]);
    enter_password(walk, WEST_DEVICE, ["w3_1", "w3_2", "32044-06.htm"]);
    walk.visit(
        WEST_DEVICE,
        &[
            "07", "08", "09", "08", "10", "08", "12", "13", "14", "15", "16", "17",
        ],
    );
    walk.visit(STONES, &["38"]);
    walk.visit(
        WENDY,
        &[
            "22", "23", "24", "25", "26", "27", "28", "29", "30", "31", "32",
        ],
    );
    let exp = player_exp(&walk.world);
    walk.visit(YUMI, &["27", "28", "29", "30", "31", "32"]);
    assert!(walk.is_completed());
    assert_eq!(
        (walk.count(854), walk.count(57)),
        (1, 0),
        "the earring only"
    );
    assert_eq!(player_exp(&walk.world), exp);
}

#[test]
fn q00120_can_be_finished_with_either_answer_to_yumi() {
    for answer in ["03", "04"] {
        let mut walk = last_research();
        walk.visit(STONES, &["02", "03", "06", "07", "08"]);
        walk.visit(YUMI, &["02", answer]);
        walk.visit(WENDY, &["02", "03", "04", "05", "06"]);
        finish_last_research(&mut walk);
    }
}

#[test]
fn q00120_has_no_dead_end() {
    for seed in SEEDS {
        last_research().wander_to_the_end(seed, |walk| {
            if walk.count(LOCKED_REPORT) > 0 {
                use_key(walk);
            }
        });
    }
}

// Q126

const ULU_KAIMU: i32 = 32119;
const BALU_KAIMU: i32 = 32120;
const CHUTA_KAIMU: i32 = 32121;
const WARRIORS_GRAVE: i32 = 32122;
const SHILEN_STATUE: i32 = 32109;

fn name_of_evil_2() -> Walk {
    let npcs = [
        ASAMAH,
        MUSHIKA,
        ULU_KAIMU,
        BALU_KAIMU,
        CHUTA_KAIMU,
        WARRIORS_GRAVE,
        SHILEN_STATUE,
    ];
    let items = [
        (8783, "Bone Powder", true),
        (729, "Enchant Weapon A", false),
    ];
    let mut walk = Walk::new("Q00126_TheNameOfEvil2", 77, &items, &npcs);
    complete(&mut walk.world, "Q00125_TheNameOfEvil1");
    walk
}

fn sing(walk: &mut Walk, notes: &[&str]) {
    walk.talk(WARRIORS_GRAVE);
    for note in notes {
        walk.click(note);
        let next_page = walk.links()[0].clone();
        walk.click(&next_page);
    }
}

fn finish_name_of_evil_2(does_close_windows: bool) {
    let mut walk = name_of_evil_2();
    walk.visit(ASAMAH, &["05", "06", "07", "08", "09", "10"]);
    walk.visit(
        ULU_KAIMU,
        &["03", "04", "05", "06", "07", "08", "09", "10", "11"],
    );
    walk.visit(
        BALU_KAIMU,
        &["03", "04", "05", "06", "07", "08", "09", "10", "11"],
    );
    walk.visit(
        CHUTA_KAIMU,
        &[
            "03", "04", "05", "06", "07", "08", "09", "10", "11", "12", "13", "14", "15",
        ],
    );
    walk.assert_cond(11);
    if does_close_windows {
        walk.visit(WARRIORS_GRAVE, &["03"]);
        walk.visit(WARRIORS_GRAVE, &["16"]);
        walk.visit(WARRIORS_GRAVE, &["21", "24"]);
    } else {
        walk.visit(
            WARRIORS_GRAVE,
            &[
                "03", "04", "05", "06", "07", "08", "09", "10", "11", "12", "13", "14", "15", "16",
                "17", "18", "21", "24",
            ],
        );
    }
    walk.assert_cond(14);
    sing(&mut walk, &["DOOne", "MIOne", "FAOne", "SOLOne", "FA_2One"]);
    walk.assert_cond(15);
    sing(
        &mut walk,
        &["FATwo", "SOLTwo", "TITwo", "SOL_2Two", "FA_2Two"],
    );
    walk.assert_cond(16);
    assert_eq!(
        quest_var_int(&walk.world, PLAYER, walk.quest, "FA_2"),
        0,
        "the third verse starts without notes"
    );
    sing(
        &mut walk,
        &["SOLTri", "FATri", "MITri", "FA_2Tri", "MI_2Tri"],
    );
    walk.assert_cond(17);
    walk.visit(WARRIORS_GRAVE, &["87", "88", "90"]);
    walk.visit(
        SHILEN_STATUE,
        &[
            "05", "07", "08", "09", "10", "11", "12", "13", "15", "16", "17", "18", "19",
        ],
    );
    walk.assert_cond(20);
    walk.visit(
        ASAMAH,
        &[
            "15", "16", "17", "18", "19", "20", "21", "22", "23", "24", "25", "26", "28",
        ],
    );
    walk.visit(MUSHIKA, &["03", "08", "09"]);
    assert!(walk.is_completed());
    assert_eq!(walk.count(729), 1);
}

#[test]
fn q00126_can_be_finished() {
    finish_name_of_evil_2(false);
}

#[test]
fn q00126_can_be_finished_after_closed_windows() {
    finish_name_of_evil_2(true);
}

#[test]
fn q00126_has_no_dead_end() {
    for seed in SEEDS {
        name_of_evil_2().wander_to_the_end(seed, |_| {});
    }
}

// Q330

const JONAS: i32 = 30469;
const SONIA: i32 = 30062;
const GLYVKA: i32 = 30067;
const JACOB: i32 = 30073;

#[test]
fn q00330_a_mix_of_roots_makes_the_plain_ingredient() {
    const RED_ROOT: i32 = 1422;
    const WHITE_ROOT: i32 = 1423;
    const RED_SAP: i32 = 1424;
    const WHITE_SAP: i32 = 1425;
    const GREEN_MOSS: i32 = 1435;
    const BROWN_MOSS: i32 = 1436;
    const GREEN_BUNDLE: i32 = 1437;
    let mut walk = Walk::new(
        "Q00330_AdeptOfTaste",
        24,
        &quest_rows(1420..=1451),
        &[JONAS, SONIA, GLYVKA, JACOB],
    );
    walk.visit(JONAS, &["03"]);
    walk.talk(SONIA);
    give(&mut walk.world, RED_ROOT, 38);
    give(&mut walk.world, WHITE_ROOT, 1);
    walk.talk(SONIA);
    assert!(walk.links().is_empty(), "39 roots are not enough");
    // 20154: red under 70, white under 77.
    kill_with(&mut walk.world, 20154, &[76]);
    walk.visit(SONIA, &["04"]);
    assert_eq!(
        walk.count(RED_ROOT),
        38,
        "the player may look for more white roots"
    );
    walk.visit(SONIA, &["05"]);
    assert_eq!(
        (
            walk.count(RED_SAP),
            walk.count(WHITE_SAP),
            walk.count(RED_ROOT)
        ),
        (1, 0, 0)
    );
    walk.talk(GLYVKA);
    give(&mut walk.world, GREEN_MOSS, 15);
    give(&mut walk.world, BROWN_MOSS, 5);
    walk.visit(GLYVKA, &["05"]);
    assert_eq!(walk.count(GREEN_BUNDLE), 1);
}

#[test]
fn q00330_forty_white_roots_make_the_special_ingredient() {
    let mut walk = Walk::new(
        "Q00330_AdeptOfTaste",
        24,
        &quest_rows(1420..=1451),
        &[JONAS, SONIA],
    );
    walk.visit(JONAS, &["03"]);
    walk.talk(SONIA);
    give(&mut walk.world, 1423, 40);
    walk.talk(SONIA);
    assert_eq!(walk.count(1425), 1);
}

// Q333

const SOPHYA: i32 = 30735;
const REDFOOT: i32 = 30736;
const BLACK_LION_MARK: i32 = 1369;
const DELU_FANG: i32 = 3850;
const STAKATO_TALON: i32 = 3851;
const DELU_HEADHUNTER: i32 = 27151;
const STAKATO_MARQUESS: i32 = 27152;

fn black_lion() -> Walk {
    let mut items = quest_rows([
        3675,
        3676,
        3677,
        3848,
        3849,
        DELU_FANG,
        STAKATO_TALON,
        3671,
        3672,
        3673,
        3674,
    ]);
    items.extend([BLACK_LION_MARK, 3442, 3443, 1061].map(|id| (id, "Item", false)));
    let mut walk = Walk::new("Q00333_HuntOfTheBlackLion", 25, &items, &[SOPHYA, REDFOOT]);
    give(&mut walk.world, BLACK_LION_MARK, 1);
    walk
}

#[test]
fn q00333_redfoot_gives_tips_again_after_new_trophies() {
    let mut walk = black_lion();
    walk.visit(SOPHYA, &["04", "05", "08", "12"]);
    give(&mut walk.world, 57, 10_000);
    for _ in 0..3 {
        walk.visit(REDFOOT, &["07"]);
        assert!(!walk.page.is_empty());
    }
    let adena = walk.count(57);
    walk.visit(REDFOOT, &["07"]);
    assert_eq!(walk.count(57), adena, "no fourth tip");
    give(&mut walk.world, DELU_FANG, 1);
    walk.talk(SOPHYA);
    let adena = walk.count(57);
    walk.visit(REDFOOT, &["07"]);
    assert_eq!(walk.count(57), adena - 200, "a new tip at the first price");
}

#[test]
fn q00333_rare_hunters_come_and_pay_in_bulk() {
    let mut walk = black_lion();
    for npc_id in [DELU_HEADHUNTER, STAKATO_MARQUESS] {
        register_npc(&mut walk.world, npc_id, "Monster", 30);
    }
    walk.visit(SOPHYA, &["04", "05", "08", "12"]);
    // No fang, no box, then the roll of 3 %.
    kill_with(&mut walk.world, 20251, &[999_999, 999_999, 3]);
    assert!(npcs_of(&mut walk.world, DELU_HEADHUNTER).is_empty());
    kill_with(&mut walk.world, 20251, &[999_999, 999_999, 2]);
    let headhunters = npcs_of(&mut walk.world, DELU_HEADHUNTER);
    assert_eq!(headhunters.len(), 2);
    npc::npc_do_die(&mut walk.world, headhunters[0], PLAYER);
    assert_eq!(walk.count(DELU_FANG), 4);
    kill_with(&mut walk.world, STAKATO_MARQUESS, &[]);
    assert_eq!(walk.count(STAKATO_TALON), 0, "no letter for the Cruma area");
    walk.visit(SOPHYA, &["20", "05", "09", "13"]);
    kill_with(&mut walk.world, 20157, &[999_999, 999_999, 1]);
    let marquess = *npcs_of(&mut walk.world, STAKATO_MARQUESS).last().unwrap();
    npc::npc_do_die(&mut walk.world, marquess, PLAYER);
    assert_eq!(walk.count(STAKATO_TALON), 8);
}

#[test]
fn q00333_sophya_leaves_a_player_eight_lion_eyes() {
    let mut walk = black_lion();
    walk.visit(SOPHYA, &["04", "05", "08", "12"]);
    for (eyes, page, eyes_after) in [
        (3, "20", 4),
        (4, "25", 5),
        (7, "25", 8),
        (8, "50", 8),
        (9, "50", 8),
    ] {
        let held = walk.count(3676);
        give(&mut walk.world, 3676, eyes - held);
        give(&mut walk.world, 3675, 10);
        let potions = walk.count(1061);
        walk.talk(SOPHYA);
        walk.world.force_rolls([0]);
        walk.click("30735-16.htm");
        assert_eq!(
            (walk.count(1061) - potions).to_string(),
            page,
            "potions with {eyes} eyes"
        );
        assert_eq!(walk.count(3676), eyes_after);
    }
}
