//! Tests of quests 348 to 362.

use super::ct0_q222_q263::{event_page, give, kill_with, quest_rows, set_level, setup, talk_page};
use super::*;
use crate::data::soul_crystal_data::{AbsorbType, LevelingInfo};

fn items(quest: impl IntoIterator<Item = i32>, rewards: &[i32]) -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows(quest);
    items.extend(rewards.iter().map(|&id| (id, "Reward", false)));
    items
}

fn done(world: &World, quest: &str) -> bool {
    quest_of(world, PLAYER, quest).is_none()
}

fn var(world: &World, quest: &str, name: &str) -> Option<String> {
    quest_of(world, PLAYER, quest).and_then(|q| q.vars.get(name).cloned())
}

/// Set `oid` to `hp` of 1000 HP.
fn set_hp(world: &mut World, oid: i32, hp: f64) {
    let vitals = world
        .objects
        .get_component_mut::<crate::model::components::stats::Vitals>(&oid)
        .unwrap();
    vitals.max_hp = 1000;
    vitals.cur_hp = hp;
}

#[test]
fn q00348_an_arrogant_search_first_ark() {
    const Q: &str = "Q00348_AnArrogantSearch";
    let quest = [
        4287, 4288, 4289, 4290, 4291, 4292, 4293, 4294, 4397, 4398, 4399,
    ];
    let (mut w, mut rx, n) = setup(60, &items(quest, &[]), &[30864, 30144, 30980, 30977]);
    let (hanellin, harne, corpse, ark) = (n[0], n[1], n[2], n[3]);
    register_npc(&mut w, 27184, "Monster", 60);
    talk_page!(w, rx, hanellin, Q, "30864-02.htm");
    event_page!(w, rx, hanellin, Q, "30864-05.htm", "30864-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, hanellin, Q, "30864-06.htm");
    kill_with(&mut w, 20657, &[64]);
    kill_with(&mut w, 20657, &[63]);
    assert_eq!(item_count(&w, PLAYER, 4287), 1, "the titan powerstone");
    talk_page!(w, rx, hanellin, Q, "30864-07.htm");
    event_page!(w, rx, hanellin, Q, "30864-09.htm", "30864-09.htm");
    talk_page!(w, rx, hanellin, Q, "30864-17.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 4288), quest_cond(&w, PLAYER, Q)),
        (1, Some(5)),
        "three letters"
    );
    talk_page!(w, rx, harne, Q, "30144-01.htm");
    talk_page!(w, rx, harne, Q, "30144-03.htm");
    // The corpse calls the Angel Killer; beaten below 30% HP it flees.
    talk_page!(w, rx, corpse, Q, "30980-01.htm");
    let killers = npcs_of(&mut w, 27184);
    assert_eq!(killers.len(), 1, "one Angel Killer");
    talk_page!(w, rx, corpse, Q, "30980-01.htm");
    assert_eq!(npcs_of(&mut w, 27184).len(), 1, "never two");
    set_hp(&mut w, killers[0], 1.0);
    quests::notify_attack(&mut w, PLAYER, killers[0], 27184, None, false);
    assert!(npcs_of(&mut w, 27184).is_empty(), "the Angel Killer fled");
    talk_page!(w, rx, corpse, Q, "30980-02.htm");
    assert_eq!(item_count(&w, PLAYER, 4291), 1, "the first key");
    talk_page!(w, rx, ark, Q, "30977-02.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 4398), item_count(&w, PLAYER, 4291)),
        (1, 0),
        "the blood of the saint"
    );
    assert_eq!(var(&w, Q, "memoState").as_deref(), Some("6"));
    assert_eq!(var(&w, Q, "memoStateEx1").as_deref(), Some("0"));
    talk_page!(w, rx, harne, Q, "30144-05.htm");
}

#[test]
fn q00348_the_fabrics() {
    const Q: &str = "Q00348_AnArrogantSearch";
    let quest = [4294, 4397, 4398, 4399];
    let (mut w, mut rx, n) = setup(
        60,
        &items(quest, &[4295, 1831, 1061, 4107, 1888]),
        &[30864, 30760],
    );
    let (hanellin, gustav) = (n[0], n[1]);
    talk_page!(w, rx, hanellin, Q, "30864-02.htm");
    event_page!(w, rx, hanellin, Q, "30864-05.htm", "30864-05.htm");
    seed_started(&mut w, PLAYER, Q, 21);
    quest_of_mut(&mut w, Q)
        .vars
        .insert("memoState".into(), "8".into());
    talk_page!(w, rx, hanellin, Q, "30864-29t.htm");
    for relic in [4397, 4398, 4399] {
        give(&mut w, relic, 1);
    }
    talk_page!(w, rx, hanellin, Q, "30864-29.htm");
    talk_page!(w, rx, hanellin, Q, "30864-30.htm");
    give(&mut w, 1831, 5);
    give(&mut w, 1061, 1);
    talk_page!(w, rx, hanellin, Q, "30864-31.htm");
    assert_eq!(item_count(&w, PLAYER, 4294), 1, "a white fabric");
    event_page!(w, rx, hanellin, Q, "30864-33.htm", "30864-33.htm");
    event_page!(w, rx, hanellin, Q, "30864-37.htm", "30864-37.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(25));
    // Platinum tribe blood soaks it: 20,000 + 700 per kill, done past 100,000.
    for _ in 0..113 {
        kill_with(&mut w, 20829, &[]);
    }
    assert_eq!(item_count(&w, PLAYER, 4294), 1, "not soaked yet");
    kill_with(&mut w, 20829, &[]);
    assert_eq!(
        (item_count(&w, PLAYER, 4295), item_count(&w, PLAYER, 4294)),
        (1, 0),
        "a blooded fabric"
    );
    // A swordsman (class 0 counts as none: 49000 adena).
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, hanellin, Q, "30864-49.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 49000);
    event_page!(w, rx, hanellin, Q, "30864-51.htm", "30864-51.htm");
    assert_eq!(
        item_count(&w, PLAYER, 4294),
        9,
        "nine more fabrics, one blooded held"
    );
    give(&mut w, 4295, 9);
    event_page!(w, rx, hanellin, Q, "30864-58.htm", "30864-58.htm");
    talk_page!(w, rx, gustav, Q, "30760-01.htm");
    talk_page!(w, rx, gustav, Q, "30760-02.htm");
    assert_eq!(item_count(&w, PLAYER, 4295), 7);
    // Seven fabrics left and three given to Gustav: still enough for all.
    talk_page!(w, rx, hanellin, Q, "30864-59.htm");
    inventory::take_items(&mut w, 1, PLAYER, 4295, 1);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, hanellin, Q, "30864-61.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 12000, "one delivery of three");
    assert!(done(&w, Q));
}

fn quest_of_mut<'a>(world: &'a mut World, quest: &str) -> &'a mut crate::model::quest::QuestState {
    world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap()
        .0
        .get_mut(quest)
        .unwrap()
}

#[test]
fn q00350_enhance_your_weapon() {
    const Q: &str = "Q00350_EnhanceYourWeapon";
    const RED0: i32 = 4629;
    const RED1: i32 = 4630;
    const MOB: i32 = 20583;
    let (mut w, mut rx, n) = setup(39, &items([], &[RED0, RED1]), &[30115]);
    let rolento = n[0];
    w.data
        .soul_crystal_data
        .insert_crystal_for_test(RED0, 0, RED1);
    w.data
        .soul_crystal_data
        .insert_crystal_for_test(RED1, 1, 4631);
    w.data.soul_crystal_data.insert_npc_level_for_test(
        MOB,
        0,
        LevelingInfo {
            absorb_type: AbsorbType::LastHit,
            skill_needed: true,
            chance: 50,
            kill_chance_per_mille: None,
        },
    );
    w.quests = std::sync::Arc::new(crate::scripts::build_registry(vec![MOB], Vec::new()));
    talk_page!(w, rx, rolento, Q, "30115-lvl.htm");
    set_level(&mut w, 40);
    talk_page!(w, rx, rolento, Q, "30115-01.htm");
    event_page!(w, rx, rolento, Q, "30115-04.htm", "30115-04.htm");
    talk_page!(w, rx, rolento, Q, "30115-21.htm");
    event_page!(w, rx, rolento, Q, "30115-09.htm", "30115-09.htm");
    event_page!(w, rx, rolento, Q, "30115-10.htm", "30115-10.htm");
    assert_eq!(item_count(&w, PLAYER, RED0), 1, "one crystal only");
    assert_eq!(item_count(&w, PLAYER, 4640), 0);
    talk_page!(w, rx, rolento, Q, "30115-03.htm");
    let mob = |w: &mut World| {
        let oid = w.next_npc_object_id;
        w.next_npc_object_id += 1;
        add_test_npc(w, oid, MOB, "Monster", 40, 30, 0, 0);
        oid
    };
    // No absorb: nothing.
    let m = mob(&mut w);
    npc::npc_do_die(&mut w, m, PLAYER);
    assert_eq!(item_count(&w, PLAYER, RED0), 1);
    // Hit with the skill at full HP, which does not count.
    let m = mob(&mut w);
    quests::notify_skill_see(&mut w, PLAYER, m, MOB, 2096, true);
    npc::npc_do_die(&mut w, m, PLAYER);
    assert_eq!(item_count(&w, PLAYER, RED0), 1);
    // Absorbed below half HP, a failed roll, then a good one.
    let m = mob(&mut w);
    set_hp(&mut w, m, 1.0);
    quests::notify_skill_see(&mut w, PLAYER, m, MOB, 2096, true);
    w.force_rolls([51]);
    npc::npc_do_die(&mut w, m, PLAYER);
    assert_eq!(item_count(&w, PLAYER, RED0), 1, "the roll failed");
    let m = mob(&mut w);
    set_hp(&mut w, m, 1.0);
    quests::notify_skill_see(&mut w, PLAYER, m, MOB, 2096, true);
    w.force_rolls([50]);
    npc::npc_do_die(&mut w, m, PLAYER);
    assert_eq!(
        (item_count(&w, PLAYER, RED0), item_count(&w, PLAYER, RED1)),
        (0, 1),
        "stage 1"
    );
    // The stage-1 crystal is refused by this monster.
    let m = mob(&mut w);
    set_hp(&mut w, m, 1.0);
    quests::notify_skill_see(&mut w, PLAYER, m, MOB, 2096, true);
    npc::npc_do_die(&mut w, m, PLAYER);
    assert_eq!(item_count(&w, PLAYER, RED1), 1);
    let exit = event(&mut w, &mut rx, Q, "exit.htm").unwrap();
    assert!(!exit.contains("%npcname%"), "the npc name is filled in");
    assert!(done(&w, Q));
}

#[test]
fn q00350_a_raid_boss_rolls_once_and_draws_a_member_with_the_quest() {
    const Q: &str = "Q00350_EnhanceYourWeapon";
    const RED10: i32 = 4639;
    const RED11: i32 = 5577;
    const RED12: i32 = 5580;
    const RED13: i32 = 5908;
    const CLOE: i32 = 25109;
    const ANAKAZEL: i32 = 25338;
    const EMBER: i32 = 25319;
    const TYRANNOSAURUS: i32 = 22216;
    const MEMBER: i32 = 3002;
    let (mut w, _rx, _) = setup(75, &items([], &[RED10, RED11, RED12, RED13]), &[]);
    w.data.soul_crystal_data =
        crate::data::soul_crystal_data::SoulCrystalData::load_from(crate::data::DIST_GAME);
    let bosses = vec![CLOE, ANAKAZEL, EMBER, TYRANNOSAURUS];
    w.quests = std::sync::Arc::new(crate::scripts::build_registry(bosses, Vec::new()));
    let _member_rx = ingame_player(&mut w, 2, MEMBER, 0, 0, 0);
    make_party(&mut w, &[PLAYER, MEMBER], LootRule::FindersKeepers);
    seed_started(&mut w, MEMBER, Q, 1);
    let give_member =
        |w: &mut World, item| inventory::add_inventory_item(w, MEMBER, item, 1).unwrap();
    give_member(&mut w, RED10);
    kill_with(&mut w, CLOE, &[164]);
    assert_eq!(item_count(&w, MEMBER, RED10), 1, "16.4 %");
    // The killer has no quest and is never drawn, whatever the draw says.
    kill_with(&mut w, CLOE, &[163, 0, 100]);
    assert_eq!(
        (item_count(&w, MEMBER, RED10), item_count(&w, MEMBER, RED11)),
        (0, 1)
    );
    kill_with(&mut w, TYRANNOSAURUS, &[0, 100]);
    assert_eq!(
        (item_count(&w, MEMBER, RED11), item_count(&w, MEMBER, RED12)),
        (0, 1),
        "certain"
    );
    // Anakazel and Ember raise the crystals of the whole party.
    seed_started(&mut w, PLAYER, Q, 1);
    give(&mut w, RED12, 1);
    kill_with(&mut w, ANAKAZEL, &[130]);
    kill_with(&mut w, EMBER, &[18]);
    assert_eq!(item_count(&w, PLAYER, RED13), 0);
    kill_with(&mut w, ANAKAZEL, &[129, 100, 100]);
    assert_eq!(
        (item_count(&w, PLAYER, RED13), item_count(&w, MEMBER, RED13)),
        (1, 1)
    );
}

#[test]
fn q00351_black_swan() {
    const Q: &str = "Q00351_BlackSwan";
    let (mut w, mut rx, n) = setup(
        32,
        &items([4296, 4297, 4298], &[4407]),
        &[30916, 30969, 30897],
    );
    let (gosta, iason, roman) = (n[0], n[1], n[2]);
    talk_page!(w, rx, gosta, Q, "30916-01.htm");
    event_page!(w, rx, gosta, Q, "30916-03.htm", "30916-03.htm");
    kill_with(&mut w, 20784, &[2, 4]);
    assert_eq!(
        (item_count(&w, PLAYER, 4297), item_count(&w, PLAYER, 4298)),
        (2, 1)
    );
    kill_with(&mut w, 21640, &[3, 2]);
    kill_with(&mut w, 21640, &[3, 3]);
    kill_with(&mut w, 20784, &[3, 4]);
    assert_eq!(
        item_count(&w, PLAYER, 4298),
        2,
        "3% from a shaman, 4% from the others"
    );
    talk_page!(w, rx, iason, Q, "30969-01.htm");
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, iason, Q, "30969-02a.htm", "30969-02.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 40);
    event_page!(w, rx, iason, Q, "30969-03a.htm", "30969-03.htm");
    assert_eq!(
        adena_of(&w, PLAYER) - adena,
        80,
        "20 for each fang and barrel"
    );
    assert_eq!(
        (item_count(&w, PLAYER, 4407), quest_cond(&w, PLAYER, Q)),
        (2, Some(2))
    );
    talk_page!(w, rx, roman, Q, "30897-01.htm");
    for (goods, link, page) in [
        (4297, "30969-02a.htm", "30969-02.htm"),
        (4298, "30969-03a.htm", "30969-03.htm"),
    ] {
        give(&mut w, goods, 10);
        let adena = adena_of(&w, PLAYER);
        talk_page!(w, rx, iason, Q, "30969-01.htm");
        event_page!(w, rx, iason, Q, link, page);
        assert_eq!(adena_of(&w, PLAYER) - adena, 200 + 3880);
    }
    event_page!(w, rx, iason, Q, "30969-06.htm", "30969-07.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00352_to_q00353_egg_and_stone_hunts() {
    let (mut w, mut rx, n) = setup(55, &items([5860, 5861, 5862], &[]), &[31067, 31044]);
    let (rood, galman) = (n[0], n[1]);
    const Q352: &str = "Q00352_HelpRoodRaiseANewPet";
    talk_page!(w, rx, rood, Q352, "31067-01.htm");
    event_page!(w, rx, rood, Q352, "31067-04.htm", "31067-04.htm");
    talk_page!(w, rx, rood, Q352, "31067-05.htm");
    kill_with(&mut w, 20786, &[43]);
    kill_with(&mut w, 20786, &[47]);
    kill_with(&mut w, 20786, &[48]);
    assert_eq!(
        (item_count(&w, PLAYER, 5860), item_count(&w, PLAYER, 5861)),
        (1, 1)
    );
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, rood, Q352, "31067-08.htm");
    assert_eq!(
        adena_of(&w, PLAYER) - adena,
        2000 + 34 + 1025 + 2000,
        "both eggs pay the bonus twice"
    );
    const Q353: &str = "Q00353_PowerOfDarkness";
    talk_page!(w, rx, galman, Q353, "31044-02.htm");
    event_page!(w, rx, galman, Q353, "31044-04.htm", "31044-04.htm");
    kill_with(&mut w, 20244, &[47]);
    kill_with(&mut w, 20245, &[49]);
    assert_eq!(item_count(&w, PLAYER, 5862), 2);
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, galman, Q353, "31044-06.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 2500 + 460);
    event_page!(w, rx, galman, Q353, "31044-08.htm", "31044-08.htm");
    assert!(done(&w, Q353));
}

#[test]
fn q00354_conquest_of_alligator_island() {
    const Q: &str = "Q00354_ConquestOfAlligatorIsland";
    let (mut w, mut rx, n) = setup(38, &items([5863, 5864], &[5915]), &[30895]);
    talk_page!(w, rx, n[0], Q, "30895-01.htm");
    event_page!(w, rx, n[0], Q, "30895-02.htm", "30895-02.htm");
    // giveItemRandomly rolls of 1,000,000: tooth, then map fragment.
    kill_with(&mut w, 20804, &[489_999, 99_999]);
    assert_eq!(
        (item_count(&w, PLAYER, 5863), item_count(&w, PLAYER, 5864)),
        (1, 1)
    );
    kill_with(&mut w, 20991, &[600_001, 100_001]);
    kill_with(&mut w, 20991, &[600_000, 100_001]);
    assert_eq!(item_count(&w, PLAYER, 5863), 2, "never more than one tooth");
    talk_page!(w, rx, n[0], Q, "30895-03a.htm");
    give(&mut w, 5864, 9);
    event_page!(w, rx, n[0], Q, "30895-07.htm", "30895-08.htm");
    assert_eq!(item_count(&w, PLAYER, 5915), 1, "the pirate's map");
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, n[0], Q, "30895-05.htm", "30895-05a.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 2 * 220 + 3100);
    event_page!(w, rx, n[0], Q, "30895-09.htm", "30895-09.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00354_the_member_with_the_quest_gets_the_teeth() {
    const Q: &str = "Q00354_ConquestOfAlligatorIsland";
    let (mut w, _rx, _n) = setup(38, &items([5863, 5864], &[]), &[30895]);
    let _rx2 = ingame_player(&mut w, 2, 3002, 30, 0, 0);
    make_party(&mut w, &[PLAYER, 3002], LootRule::FindersKeepers);
    seed_started(&mut w, 3002, Q, 1);
    kill_with(&mut w, 20804, &[0, 999_999]);
    assert_eq!(
        (item_count(&w, PLAYER, 5863), item_count(&w, 3002, 5863)),
        (0, 1)
    );
}

#[test]
fn q00355_family_honor() {
    const Q: &str = "Q00355_FamilyHonor";
    let (mut w, mut rx, n) = setup(
        36,
        &items([4252], &[4350, 4351, 4352, 4353, 4354]),
        &[30181, 30929],
    );
    let (galibredo, patrin) = (n[0], n[1]);
    talk_page!(w, rx, galibredo, Q, "30181-0.htm");
    event_page!(w, rx, galibredo, Q, "30181-2.htm", "30181-2.htm");
    kill_with(&mut w, 20767, &[43, 0]);
    kill_with(&mut w, 20767, &[44, 0]);
    kill_with(&mut w, 20767, &[54]);
    assert_eq!(
        (item_count(&w, PLAYER, 4252), item_count(&w, PLAYER, 4350)),
        (1, 1)
    );
    talk_page!(w, rx, patrin, Q, "30929-0.htm");
    w.force_rolls([60]);
    event_page!(w, rx, patrin, Q, "30929-7.htm", "30929-5.htm");
    assert_eq!(item_count(&w, PLAYER, 4354), 1, "a forgery");
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, galibredo, Q, "30181-4b.htm", "30181-4.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 2800 + 120);
    give(&mut w, 4252, 3);
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, galibredo, Q, "30181-6.htm", "30181-6.htm");
    assert_eq!(
        adena_of(&w, PLAYER) - adena,
        3 * 120,
        "the busts are paid when he leaves"
    );
    assert!(done(&w, Q));
}

#[test]
fn q00356_dig_up_the_sea_of_spores() {
    const Q: &str = "Q00356_DigUpTheSeaOfSpores";
    let (mut w, mut rx, n) = setup(43, &items([5865, 5866], &[]), &[30717]);
    talk_page!(w, rx, n[0], Q, "30717-02.htm");
    event_page!(w, rx, n[0], Q, "30717-06.htm", "30717-06.htm");
    give(&mut w, 5866, 49);
    kill_with(&mut w, 20558, &[62]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2), "fifty herb spores");
    talk_page!(w, rx, n[0], Q, "30717-08.htm");
    give(&mut w, 5865, 49);
    kill_with(&mut w, 20562, &[75]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
    talk_page!(w, rx, n[0], Q, "30717-10.htm");
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, n[0], Q, "30717-15.htm", "30717-15.htm");
    w.force_rolls([20]);
    event_page!(w, rx, n[0], Q, "30717-16.htm", "30717-16.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 20950);
    assert!(done(&w, Q));
}

/// One kind sold and collected again is not both kinds.
#[test]
fn q00356_selling_one_pouch() {
    const Q: &str = "Q00356_DigUpTheSeaOfSpores";
    let (mut w, mut rx, n) = setup(43, &items([5865, 5866], &[]), &[30717]);
    seed_started(&mut w, PLAYER, Q, 1);
    for _ in 0..2 {
        give(&mut w, 5866, 49);
        kill_with(&mut w, 20558, &[0]);
        assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
        talk_page!(w, rx, n[0], Q, "30717-08.htm");
        event_page!(w, rx, n[0], Q, "30717-12.htm", "30717-12.htm");
        assert_eq!(
            (quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 5866)),
            (Some(1), 0)
        );
    }
    event_page!(w, rx, n[0], Q, "30717-17.htm", "30717-17.htm");
    assert!(done(&w, Q), "he quits");
}

#[test]
fn q00357_to_q00360_hunts() {
    let (mut w, mut rx, n) = setup(
        63,
        &items([5867, 5868, 5869, 5870, 5871, 5872], &[6329, 6341]),
        &[30686, 30862, 30857, 30873],
    );
    let (silva, oltlin, orven, coleman) = (n[0], n[1], n[2], n[3]);
    const Q357: &str = "Q00357_WarehouseKeepersAmbition";
    talk_page!(w, rx, silva, Q357, "30686-0.htm");
    event_page!(w, rx, silva, Q357, "30686-2.htm", "30686-2.htm");
    kill_with(&mut w, 20594, &[400_000]);
    kill_with(&mut w, 20594, &[400_001]);
    assert_eq!(item_count(&w, PLAYER, 5867), 1);
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, silva, Q357, "30686-7.htm", "30686-7.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 425 + 3500);
    const Q358: &str = "Q00358_IllegitimateChildOfTheGoddess";
    talk_page!(w, rx, oltlin, Q358, "30862-02.htm");
    event_page!(w, rx, oltlin, Q358, "30862-05.htm", "30862-05.htm");
    give(&mut w, 5868, 107);
    kill_with(&mut w, 20672, &[67]);
    assert_eq!(quest_cond(&w, PLAYER, Q358), Some(2));
    w.force_rolls([0]);
    talk_page!(w, rx, oltlin, Q358, "30862-07.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 6329), item_count(&w, PLAYER, 5868)),
        (1, 0)
    );
    assert!(quest_of(&w, PLAYER, Q358).is_none());
    const Q359: &str = "Q00359_ForASleeplessDeadman";
    talk_page!(w, rx, orven, Q359, "30857-02.htm");
    event_page!(w, rx, orven, Q359, "30857-06.htm", "30857-06.htm");
    give(&mut w, 5869, 59);
    kill_with(&mut w, 21008, &[419_999]);
    talk_page!(w, rx, orven, Q359, "30857-08.htm");
    w.force_rolls([0]);
    event_page!(w, rx, orven, Q359, "30857-10.htm", "30857-10.htm");
    assert_eq!(item_count(&w, PLAYER, 6341), 4);
    const Q360: &str = "Q00360_PlunderTheirSupplies";
    talk_page!(w, rx, coleman, Q360, "30873-0.htm");
    event_page!(w, rx, coleman, Q360, "30873-2.htm", "30873-2.htm");
    give(&mut w, 5871, 4);
    kill_with(&mut w, 20669, &[65, 4]);
    assert_eq!(
        (
            item_count(&w, PLAYER, 5872),
            item_count(&w, PLAYER, 5870),
            item_count(&w, PLAYER, 5871)
        ),
        (1, 1, 0)
    );
    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, coleman, Q360, "30873-5.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 6000 + 100 + 6000);
}

#[test]
fn q00362_bards_mandolin() {
    const Q: &str = "Q00362_BardsMandolin";
    let (mut w, mut rx, n) = setup(
        15,
        &items([4316, 4317], &[4410]),
        &[30957, 30837, 30958, 30956],
    );
    let (swan, woodrow, galion, nanarin) = (n[0], n[1], n[2], n[3]);
    talk_page!(w, rx, swan, Q, "30957-1.htm");
    event_page!(w, rx, swan, Q, "30957-3.htm", "30957-3.htm");
    talk_page!(w, rx, woodrow, Q, "30837-1.htm");
    talk_page!(w, rx, galion, Q, "30958-1.htm");
    talk_page!(w, rx, swan, Q, "30957-5.htm");
    talk_page!(w, rx, nanarin, Q, "30956-1.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 4316), item_count(&w, PLAYER, 4317)),
        (0, 0)
    );
    talk_page!(w, rx, swan, Q, "30957-6.htm");
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, swan, Q, "30957-8.htm", "30957-8.htm");
    assert_eq!(
        (adena_of(&w, PLAYER) - adena, item_count(&w, PLAYER, 4410)),
        (10000, 1)
    );
    assert!(done(&w, Q));
}

#[test]
fn q00362_the_reward_link_needs_cond_5() {
    const Q: &str = "Q00362_BardsMandolin";
    let (mut w, mut rx, n) = setup(15, &items([4316, 4317], &[4410]), &[30957]);
    talk_page!(w, rx, n[0], Q, "30957-1.htm");
    event_page!(w, rx, n[0], Q, "30957-7.htm", "30957-7.htm");
    event_page!(w, rx, n[0], Q, "30957-3.htm", "30957-3.htm");
    event_page!(w, rx, n[0], Q, "30957-7.htm", "30957-7.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 4410), adena_of(&w, PLAYER)),
        (0, 0),
        "nothing before cond 5"
    );
}
