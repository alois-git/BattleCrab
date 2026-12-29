//! Tests of the clan quests (501 to 510).

use super::ct0_q222_q263::{event_page, give, kill_with, quest_rows, setup, talk_page};
use super::*;
use crate::model::clan::Clan;

const CLAN_ID: i32 = 77;
/// A clan member who is not the leader.
const MEMBER: i32 = 2002;

/// Put `PLAYER` in a clan of `level`, as its leader when `leader`.
fn make_clan(world: &mut World, level: i32, leader: bool) {
    world.clans.insert(
        CLAN_ID,
        Clan {
            id: CLAN_ID,
            name: "Crabs".into(),
            leader_id: if leader { PLAYER } else { MEMBER },
            level,
            reputation_score: 0,
            castle_id: 0,
            members: Vec::new(),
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
        },
    );
    let p = world.objects.get_component_mut::<Player>(&PLAYER).unwrap();
    p.clan_id = CLAN_ID;
    p.clan_leader = leader;
}

/// An online clan member (not the leader) standing next to `PLAYER`.
fn add_member(world: &mut World) -> Rx {
    let rx = ingame_player(world, 2, MEMBER, 20, 0, 0);
    world
        .objects
        .get_component_mut::<Player>(&MEMBER)
        .unwrap()
        .clan_id = CLAN_ID;
    rx
}

/// `npc_id` killed by `killer`.
fn killed_by(world: &mut World, npc_id: i32, killer: i32) {
    let oid = world.next_npc_object_id;
    world.next_npc_object_id += 1;
    add_test_npc(world, oid, npc_id, "Monster", 40, 30, 0, 0);
    npc::npc_do_die(world, oid, killer);
}

/// Give `PLAYER` a state for `quest`: `started` or created, with `vars`.
fn seed_quest(world: &mut World, quest: &str, started: bool, vars: &[(&str, &str)]) {
    let qs = world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap()
        .0
        .entry(quest.to_string())
        .or_default();
    qs.state = if started {
        crate::model::quest::state::STARTED
    } else {
        crate::model::quest::state::CREATED
    };
    for (k, v) in vars {
        qs.vars.insert((*k).into(), (*v).into());
    }
}

fn player_xy(world: &World) -> (i32, i32) {
    let p = world.objects.get_component::<Position>(&PLAYER).unwrap();
    (p.x, p.y)
}

/// `npc_id` killed by `killer`, with forced `rolls`.
fn killed_by_with(world: &mut World, npc_id: i32, killer: i32, rolls: &[i32]) {
    world.force_rolls(rolls.iter().copied());
    killed_by(world, npc_id, killer);
}

fn reputation(world: &World) -> i32 {
    world.clans[&CLAN_ID].reputation_score
}

// Q510 A Clan's Reputation (Valdis, claws)

const Q510: &str = "Q00510_AClansPrestige";
const CLAW: i32 = 8767;

#[test]
fn q00510_only_the_leader_of_a_level_5_clan() {
    let (mut w, mut rx, n) = setup(40, &quest_rows([CLAW]), &[31331]);
    talk_page!(w, rx, n[0], Q510, "31331-0.htm");
    make_clan(&mut w, 5, false);
    talk_page!(w, rx, n[0], Q510, "31331-0.htm");
    make_clan(&mut w, 4, true);
    talk_page!(w, rx, n[0], Q510, "31331-0.htm");
    event(&mut w, &mut rx, Q510, "31331-3.htm");
    assert!(!quest_started(&w, PLAYER, Q510));
    make_clan(&mut w, 5, true);
    talk_page!(w, rx, n[0], Q510, "31331-1.htm");
    event_page!(w, rx, n[0], Q510, "31331-3.htm", "31331-3.htm");
    assert!(quest_started(&w, PLAYER, Q510));
}

/// Any member's kill near the leader gives the leader a claw; each claw is
/// worth 100 reputation.
#[test]
fn q00510_claws_for_reputation() {
    let (mut w, mut rx, n) = setup(40, &quest_rows([CLAW]), &[31331]);
    make_clan(&mut w, 5, true);
    talk(&mut w, &mut rx, n[0], Q510);
    event(&mut w, &mut rx, Q510, "31331-3.htm");
    talk_page!(w, rx, n[0], Q510, "31331-4.htm");
    let _member_rx = add_member(&mut w);
    killed_by(&mut w, 22215, PLAYER);
    killed_by(&mut w, 22217, MEMBER);
    assert_eq!(item_count(&w, PLAYER, CLAW), 2);
    assert_eq!(item_count(&w, MEMBER, CLAW), 0);
    talk_page!(w, rx, n[0], Q510, "31331-7.htm");
    assert_eq!(reputation(&w), 200);
    assert_eq!(item_count(&w, PLAYER, CLAW), 0);
    event_page!(w, rx, n[0], Q510, "31331-6.htm", "31331-6.htm");
    assert!(quest_of(&w, PLAYER, Q510).is_none());
}

// Q508 A Clan's Reputation (Sir Eric Rodemai, raid trophies)

const Q508: &str = "Q00508_AClansReputation";
const HEKATON_PRIME: i32 = 25140;
const NUCLEUS_OF_HEKATON_PRIME: i32 = 8279;

#[test]
fn q00508_gates() {
    let (mut w, mut rx, n) = setup(
        40,
        &quest_rows([8276, 8277, 8278, 8279, 8280, 8281, 8282, 8494]),
        &[30868],
    );
    talk_page!(w, rx, n[0], Q508, "30868-0a.htm");
    make_clan(&mut w, 4, true);
    talk_page!(w, rx, n[0], Q508, "30868-0b.htm");
    make_clan(&mut w, 5, true);
    talk_page!(w, rx, n[0], Q508, "30868-0c.htm");
    event(&mut w, &mut rx, Q508, "9");
    assert!(!quest_started(&w, PLAYER, Q508), "only choices 1 to 8");
}

/// The chosen boss's trophy, once, and only from that boss.
#[test]
fn q00508_raid_trophy_for_reputation() {
    let (mut w, mut rx, n) = setup(
        40,
        &quest_rows([8276, 8277, 8278, 8279, 8280, 8281, 8282, 8494]),
        &[30868],
    );
    make_clan(&mut w, 5, true);
    talk(&mut w, &mut rx, n[0], Q508);
    event_page!(w, rx, n[0], Q508, "2", "30868-2.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q508), Some(1));
    talk_page!(w, rx, n[0], Q508, "30868-2a.htm");
    killed_by(&mut w, 25252, PLAYER);
    assert_eq!(item_count(&w, PLAYER, 8277), 0, "not the chosen boss");
    let _member_rx = add_member(&mut w);
    killed_by(&mut w, HEKATON_PRIME, MEMBER);
    killed_by(&mut w, HEKATON_PRIME, PLAYER);
    assert_eq!(
        item_count(&w, PLAYER, NUCLEUS_OF_HEKATON_PRIME),
        1,
        "one at a time"
    );
    w.force_rolls([35]);
    talk_page!(w, rx, n[0], Q508, "30868-2b.htm");
    assert_eq!(reputation(&w), 75, "40 to 75 points");
    assert_eq!(item_count(&w, PLAYER, NUCLEUS_OF_HEKATON_PRIME), 0);
    assert!(quest_started(&w, PLAYER, Q508), "repeatable while started");
}

// Q509 The Clan's Prestige (Valdis, raid trophies, level 6)

const Q509: &str = "Q00509_AClansFame";

#[test]
fn q00509_level_6_raid_trophy() {
    let (mut w, mut rx, n) = setup(40, &quest_rows(8489..=8494), &[31331]);
    talk_page!(w, rx, n[0], Q509, "31331-0a.htm");
    make_clan(&mut w, 5, true);
    talk_page!(w, rx, n[0], Q509, "31331-0b.htm");
    make_clan(&mut w, 6, true);
    talk_page!(w, rx, n[0], Q509, "31331-0c.htm");
    event_page!(w, rx, n[0], Q509, "5", "31331-5.htm");
    talk_page!(w, rx, n[0], Q509, "31331-5a.htm");
    killed_by(&mut w, 25514, PLAYER);
    w.force_rolls([0]);
    talk_page!(w, rx, n[0], Q509, "31331-5b.htm");
    assert_eq!(reputation(&w), 130, "130 to 165 points");
    event_page!(w, rx, n[0], Q509, "31331-7.htm", "31331-7.htm");
    assert!(quest_of(&w, PLAYER, Q509).is_none());
}

// Q504 Competition for the Bandit Stronghold

const Q504: &str = "Q00504_CompetitionForTheBanditStronghold";

/// The conditions that are checked before the siege. The hall is not waiting for a battle
/// here, so the quest does not start.
#[test]
fn q00504_gates_and_no_siege_yet() {
    let (mut w, mut rx, n) = setup(40, &quest_rows([4332, 5009]), &[35437]);
    talk_page!(w, rx, n[0], Q504, "35437-05.htm");
    make_clan(&mut w, 3, true);
    talk_page!(w, rx, n[0], Q504, "35437-04.htm");
    make_clan(&mut w, 4, true);
    // The owner of a castle may try out, the owner of a clan hall may not.
    w.clans.get_mut(&CLAN_ID).unwrap().castle_id = 1;
    let page = talk(&mut w, &mut rx, n[0], Q504).unwrap();
    assert!(
        page.contains("Preliminary tryouts begin one hour before"),
        "{page}"
    );
    assert!(!page.contains("%nextSiege%"));
    assert!(!quest_started(&w, PLAYER, Q504));
}

/// A started tryout (as if the hall were waiting for its battle): 30 Tarlk
/// amulets at 60 to 90 % for one Trophy of Alliance.
#[test]
fn q00504_amulets_for_the_trophy() {
    let (mut w, mut rx, n) = setup(40, &quest_rows([4332, 5009]), &[35437]);
    make_clan(&mut w, 4, true);
    seed_quest(&mut w, Q504, true, &[("cond", "1"), ("siege", "0")]);
    kill_with(&mut w, 20570, &[6]);
    assert_eq!(item_count(&w, PLAYER, 4332), 0, "roll 6 misses");
    add_test_npc(&mut w, NPC_OID + 50, 20570, "Monster", 40, 30, 0, 0);
    w.force_rolls([5]);
    quests::notify_kill(&mut w, PLAYER, NPC_OID + 50, 20570, true);
    assert_eq!(item_count(&w, PLAYER, 4332), 1, "the kill of a pet counts");
    for _ in 0..29 {
        kill_with(&mut w, 20573, &[8]);
    }
    kill_with(&mut w, 20571, &[0]);
    assert_eq!(item_count(&w, PLAYER, 4332), 30, "never more than 30");
    talk_page!(w, rx, n[0], Q504, "35437-03.htm");
    assert_eq!(item_count(&w, PLAYER, 5009), 1);
    assert_eq!(item_count(&w, PLAYER, 4332), 0);
}

// Q505 Blood Offering

const Q505: &str = "Q00505_BloodOffering";

/// Festival guides send the player to the rift entrance and into Q635. Rift
/// posts need a cabal.
#[test]
fn q00505_teleports() {
    let (mut w, mut rx, n) = setup(40, &[], &[31127]);
    seed_quest(&mut w, "Q00635_IntoTheDimensionalRift", false, &[]);
    talk_page!(w, rx, n[0], Q505, "guide.htm");
    assert_eq!(player_xy(&w), (-114796, -179334));
    assert_eq!(
        quest_cond(&w, PLAYER, "Q00635_IntoTheDimensionalRift"),
        Some(1)
    );
    assert!(quest_started(&w, PLAYER, "Q00635_IntoTheDimensionalRift"));
    // Leaving a quest that never started changes nothing.
    assert!(!quest_started(&w, PLAYER, Q505));

    let (mut w, mut rx, n) = setup(40, &[], &[31488]);
    talk_page!(w, rx, n[0], Q505, "riftpost-2.htm");
    assert_eq!(player_xy(&w), (0, 0), "no cabal, no teleport");
}

// Q501 Proof of Clan Alliance

const Q501: &str = "Q00501_ProofOfClanAlliance";
const SYMBOL_OF_LOYALTY: i32 = 3837;
const BLOOD_OF_EVA: i32 = 3835;
const PROOF_OF_ALLIANCE: i32 = 3874;
const HERBS: [i32; 3] = [3832, 3833, 3834];

/// What `MEMBER` (client 2) is served talking to `npc_oid`.
fn member_talk(world: &mut World, rx: &mut Rx, npc_oid: i32, quest: &str) -> Option<String> {
    drain(rx);
    bypass_from_open_page(world, 2, &format!("npc_{npc_oid}_Script {quest}"));
    last_html(&drain(rx))
}

/// `MEMBER`'s quest-page button.
fn member_event(world: &mut World, rx: &mut Rx, quest: &str, ev: &str) -> Option<String> {
    drain(rx);
    bypass_from_open_page(world, 2, &format!("Script {quest} {ev}"));
    last_html(&drain(rx))
}

fn q501_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows([3832, 3833, 3834, 3835, 3836, 3837, 3872, 3873]);
    items.extend([
        (PROOF_OF_ALLIANCE, "Proof of Alliance", false),
        (3889, "Potion of Recovery", false),
    ]);
    items
}

fn load_kalis_poison(world: &mut World) {
    let poison = crate::data::skill_data::SkillData::load_from(crate::data::DIST_GAME)
        .get(4082, 1)
        .cloned()
        .expect("Poison of Death");
    world.data.skill_data.insert_for_test(poison);
}

#[test]
fn q00501_rodemai_gates() {
    let (mut w, mut rx, n) = setup(40, &q501_items(), &[30756]);
    make_clan(&mut w, 3, false);
    talk_page!(w, rx, n[0], Q501, "30756-05.htm");
    make_clan(&mut w, 2, true);
    talk_page!(w, rx, n[0], Q501, "30756-01.htm");
    make_clan(&mut w, 4, true);
    talk_page!(w, rx, n[0], Q501, "30756-02.htm");
    event(&mut w, &mut rx, Q501, "30756-07.htm");
    assert!(!quest_started(&w, PLAYER, Q501), "level 3 only");
    make_clan(&mut w, 3, true);
    give(&mut w, PROOF_OF_ALLIANCE, 1);
    talk_page!(w, rx, n[0], Q501, "30756-03.htm");
}

/// The whole proof: the member's symbols, the leader's poison and Kalis's
/// herbs, Athrea's chests and the Blood of Eva, the cure and the proof. The
/// members' items reach the leader by trade, done here with `give`.
#[test]
fn q00501_full_proof() {
    let (mut w, mut rx, n) = setup(40, &q501_items(), &[30756, 30757, 30759, 30758]);
    let (rodemai, statue, kalis, athrea) = (n[0], n[1], n[2], n[3]);
    load_kalis_poison(&mut w);
    for chest in 27173..=27177 {
        register_npc(&mut w, chest, "Monster", 40);
    }
    make_clan(&mut w, 3, true);
    let mut member_rx = add_member(&mut w);
    w.objects
        .get_component_mut::<Player>(&MEMBER)
        .unwrap()
        .level = 40;

    talk_page!(w, rx, rodemai, Q501, "30756-04.htm");
    event_page!(w, rx, rodemai, Q501, "30756-07.htm", "30756-07.htm");
    talk_page!(w, rx, kalis, Q501, "30759-01.htm");
    event_page!(w, rx, kalis, Q501, "30759-03.htm", "30759-03.htm");
    talk_page!(w, rx, kalis, Q501, "30759-05.htm");

    // A member's lucky offering (roll > 5) at the statue.
    assert_eq!(
        member_talk(&mut w, &mut member_rx, statue, Q501),
        Some(page(Q501, "30757-01.htm", statue))
    );
    w.force_rolls([6]);
    assert_eq!(
        member_event(&mut w, &mut member_rx, Q501, "30757-03.htm"),
        Some(page(Q501, "30757-04.htm", statue))
    );
    assert_eq!(item_count(&w, MEMBER, SYMBOL_OF_LOYALTY), 1);
    assert_eq!(
        member_talk(&mut w, &mut member_rx, statue, Q501),
        Some(page(Q501, "30757-01b.htm", statue))
    );

    give(&mut w, SYMBOL_OF_LOYALTY, 3);
    talk_page!(w, rx, kalis, Q501, "30759-06.htm");
    event_page!(w, rx, kalis, Q501, "30759-07.htm", "30759-07.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q501), Some(3));
    assert!(
        w.objects
            .get_component::<model::components::skills::Buffs>(&PLAYER)
            .unwrap()
            .0
            .iter()
            .any(|b| b.abnormal_type == "FATAL_POISON"),
        "Kalis poisons the leader"
    );
    talk_page!(w, rx, kalis, Q501, "30759-10.htm");

    assert_eq!(
        member_talk(&mut w, &mut member_rx, kalis, Q501),
        Some(page(Q501, "30759-12.htm", kalis))
    );

    // The herbs drop to the member at 1 in 10, as many as the clan likes.
    for (mob, herb) in [(20644, 3832), (20685, 3833), (20576, 3834)] {
        killed_by_with(&mut w, mob, MEMBER, &[0]);
        assert_eq!(item_count(&w, MEMBER, herb), 0, "roll 0 misses");
        killed_by_with(&mut w, mob, MEMBER, &[1]);
        killed_by_with(&mut w, mob, MEMBER, &[1]);
        assert_eq!(item_count(&w, MEMBER, herb), 2);
    }

    // Athrea's chests: four bingos win the Blood of Eva.
    assert_eq!(
        member_talk(&mut w, &mut member_rx, athrea, Q501),
        Some(page(Q501, "30758-01.htm", athrea))
    );
    w.force_rolls([0; 16]);
    assert_eq!(
        member_event(&mut w, &mut member_rx, Q501, "30758-03.htm"),
        Some(page(Q501, "30758-03.htm", athrea))
    );
    w.clear_forced_rolls();
    let chests = npcs_of(&mut w, 27173);
    assert_eq!(chests.len(), 16);
    assert_eq!(
        member_talk(&mut w, &mut member_rx, athrea, Q501),
        Some(page(Q501, "30758-05.htm", athrea))
    );
    let leader_var =
        |w: &World, var: &str| quest_of(w, PLAYER, Q501).unwrap().vars.get(var).cloned();
    for (i, &chest) in chests.iter().take(4).enumerate() {
        w.force_rolls([0]);
        npc::npc_do_die(&mut w, chest, MEMBER);
        assert_eq!(
            leader_var(&w, "bingo"),
            Some((i + 1).to_string()),
            "chest {i}"
        );
    }
    assert_eq!(leader_var(&w, "chests").as_deref(), Some("4"));
    assert_eq!(
        member_talk(&mut w, &mut member_rx, athrea, Q501),
        Some(page(Q501, "30758-08.htm", athrea))
    );
    assert_eq!(item_count(&w, MEMBER, BLOOD_OF_EVA), 1);

    // The member trades the herbs and the blood to the leader.
    for item in HERBS.into_iter().chain([BLOOD_OF_EVA]) {
        give(&mut w, item, 1);
    }
    talk_page!(w, rx, kalis, Q501, "30759-08.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q501), Some(4));
    talk_page!(w, rx, kalis, Q501, "30759-11.htm");
    talk_page!(w, rx, rodemai, Q501, "30756-09.htm");
    assert_eq!(item_count(&w, PLAYER, PROOF_OF_ALLIANCE), 1);
    assert!(quest_of(&w, PLAYER, Q501).is_none());
}

/// A member's failed offering is worth a symbol only when it killed him.
#[test]
fn q00501_the_deadly_offering() {
    let (mut w, _rx, n) = setup(40, &q501_items(), &[30757]);
    make_clan(&mut w, 3, true);
    seed_quest(&mut w, Q501, true, &[("cond", "2"), ("state", "2")]);
    let mut member_rx = add_member(&mut w);
    w.objects
        .get_component_mut::<Player>(&MEMBER)
        .unwrap()
        .level = 40;
    let mut offer = |w: &mut World| {
        assert_eq!(
            member_talk(w, &mut member_rx, n[0], Q501),
            Some(page(Q501, "30757-01.htm", n[0]))
        );
        w.force_rolls([5]);
        assert_eq!(
            member_event(w, &mut member_rx, Q501, "30757-03.htm"),
            Some(page(Q501, "30757-03.htm", n[0]))
        );
    };
    offer(&mut w);
    advance_ticks(&mut w, 50);
    assert_eq!(item_count(&w, MEMBER, SYMBOL_OF_LOYALTY), 0, "still alive");
    offer(&mut w);
    w.objects
        .get_component_mut::<model::components::stats::Vitals>(&MEMBER)
        .unwrap()
        .dead = true;
    advance_ticks(&mut w, 50);
    assert_eq!(item_count(&w, MEMBER, SYMBOL_OF_LOYALTY), 1);
}

/// Three symbols were given, the poison ran out: the statue takes offerings again.
#[test]
fn q00501_second_try_after_the_poison() {
    let (mut w, mut rx, n) = setup(40, &q501_items(), &[30757, 30759]);
    let (statue, kalis) = (n[0], n[1]);
    load_kalis_poison(&mut w);
    make_clan(&mut w, 3, true);
    seed_quest(
        &mut w,
        Q501,
        true,
        &[("cond", "2"), ("state", "2"), ("symbols", "3")],
    );
    give(&mut w, SYMBOL_OF_LOYALTY, 3);
    talk_page!(w, rx, kalis, Q501, "30759-06.htm");
    event_page!(w, rx, kalis, Q501, "30759-07.htm", "30759-07.htm");
    w.objects
        .get_component_mut::<model::components::skills::Buffs>(&PLAYER)
        .unwrap()
        .0
        .clear();
    talk_page!(w, rx, kalis, Q501, "30759-09.htm");
    give(&mut w, SYMBOL_OF_LOYALTY, 1);
    talk_page!(w, rx, kalis, Q501, "30759-01.htm");
    event_page!(w, rx, kalis, Q501, "30759-03.htm", "30759-03.htm");
    let mut member_rx = add_member(&mut w);
    w.objects
        .get_component_mut::<Player>(&MEMBER)
        .unwrap()
        .level = 40;
    assert_eq!(
        member_talk(&mut w, &mut member_rx, statue, Q501),
        Some(page(Q501, "30757-01.htm", statue))
    );
    // Blood of Eva won in the first try still counts.
    give(&mut w, SYMBOL_OF_LOYALTY, 2);
    talk_page!(w, rx, kalis, Q501, "30759-06.htm");
    event_page!(w, rx, kalis, Q501, "30759-07.htm", "30759-07.htm");
    for item in HERBS.into_iter().chain([BLOOD_OF_EVA]) {
        give(&mut w, item, 1);
    }
    talk_page!(w, rx, kalis, Q501, "30759-08.htm");
}

/// The chests go after five minutes, whoever called them, and then the clan can
/// pay for new ones.
#[test]
fn q00501_chests_go_and_come_back() {
    let (mut w, _rx, n) = setup(40, &q501_items(), &[30758]);
    let athrea = n[0];
    for chest in 27173..=27177 {
        register_npc(&mut w, chest, "Monster", 40);
    }
    insert_adena_template(&mut w);
    make_clan(&mut w, 3, true);
    seed_quest(&mut w, Q501, true, &[("cond", "3"), ("state", "3")]);
    give(&mut w, 3872, 1);
    let mut member_rx = add_member(&mut w);
    let chests = |w: &mut World| {
        (27173..=27177)
            .map(|id| npcs_of(w, id).len())
            .sum::<usize>()
    };
    assert_eq!(
        member_talk(&mut w, &mut member_rx, athrea, Q501),
        Some(page(Q501, "30758-01.htm", athrea)),
        "no herb needed"
    );
    assert_eq!(
        member_event(&mut w, &mut member_rx, Q501, "30758-02.htm"),
        Some(page(Q501, "30758-02.htm", athrea))
    );
    assert_eq!(
        member_event(&mut w, &mut member_rx, Q501, "30758-03.htm"),
        Some(page(Q501, "30758-03.htm", athrea))
    );
    assert_eq!(chests(&mut w), 16);
    advance_ticks(&mut w, 3001);
    assert_eq!(chests(&mut w), 0);
    inventory::add_inventory_item(&mut w, MEMBER, 57, 10_000).unwrap();
    assert_eq!(
        member_talk(&mut w, &mut member_rx, athrea, Q501),
        Some(page(Q501, "30758-05.htm", athrea))
    );
    assert_eq!(
        member_event(&mut w, &mut member_rx, Q501, "30758-07.htm"),
        Some(page(Q501, "30758-07.htm", athrea))
    );
    assert_eq!(adena_of(&w, MEMBER), 0);
    assert_eq!(
        member_event(&mut w, &mut member_rx, Q501, "30758-03.htm"),
        Some(page(Q501, "30758-03.htm", athrea))
    );
    assert_eq!(chests(&mut w), 16);
}

/// Older saved data can hold a quest that an offering started for a member.
#[test]
fn q00501_a_former_helper_can_take_the_quest() {
    let (mut w, mut rx, n) = setup(40, &q501_items(), &[30756]);
    make_clan(&mut w, 3, true);
    seed_quest(&mut w, Q501, true, &[("symbol", "1")]);
    talk_page!(w, rx, n[0], Q501, "30756-04.htm");
    event_page!(w, rx, n[0], Q501, "30756-07.htm", "30756-07.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q501), Some(1));
}

/// Without the poison, Kalis sends the leader back to state 1.
#[test]
fn q00501_kalis_restarts_an_unpoisoned_leader() {
    let (mut w, mut rx, n) = setup(40, &q501_items(), &[30759]);
    make_clan(&mut w, 3, true);
    seed_quest(
        &mut w,
        Q501,
        true,
        &[("cond", "3"), ("state", "3"), ("need_harit", "1")],
    );
    give(&mut w, 3872, 1);
    talk_page!(w, rx, n[0], Q501, "30759-09.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q501), Some(1));
    assert_eq!(
        item_count(&w, PLAYER, 3872),
        0,
        "antidote recipe list taken"
    );
}

// Q503 Pursuit of Clan Ambition!

const Q503: &str = "Q00503_PursuitOfClanAmbition";
const SEAL_OF_ASPIRATION: i32 = 3870;
const SCEPTER_OF_JUDGMENT: i32 = 3869;
const IMPERIAL_KEY: i32 = 3847;

fn q503_items() -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows([
        3838, 3839, 3840, 3841, 3842, 3843, 3844, 3845, 3846, 3847, 3866, 3867, 3868, 3869, 3871,
    ]);
    items.push((SEAL_OF_ASPIRATION, "Seal of Aspiration", false));
    items
}

#[test]
fn q00503_gustav_gates() {
    let (mut w, mut rx, n) = setup(40, &q503_items(), &[30760]);
    talk_page!(w, rx, n[0], Q503, "30760-01.htm");
    make_clan(&mut w, 4, false);
    talk_page!(w, rx, n[0], Q503, "30760-04t.htm");
    make_clan(&mut w, 3, true);
    talk_page!(w, rx, n[0], Q503, "30760-02.htm");
    make_clan(&mut w, 4, true);
    give(&mut w, SEAL_OF_ASPIRATION, 1);
    talk_page!(w, rx, n[0], Q503, "30760-03.htm");
}

/// The three parts, with a clan member online who gets the leader's quest
/// and whose kills count for the leader.
#[test]
fn q00503_full_pursuit() {
    let npcs = [
        30760, 30645, 30763, 30762, 30761, 30512, 30764, 30868, 30766,
    ];
    let (mut w, mut rx, n) = setup(40, &q503_items(), &npcs);
    let (gustav, martien, kurtz, lutz, fritz, kusto, balthazar, rodemai, cleo) =
        (n[0], n[1], n[2], n[3], n[4], n[5], n[6], n[7], n[8]);
    for (id, kind) in [
        (27178, "Monster"),
        (27179, "Monster"),
        (30765, "Folk"),
        (30759, "Folk"),
        (30758, "Folk"),
    ] {
        register_npc(&mut w, id, kind, 40);
    }
    make_clan(&mut w, 4, true);
    let mut member_rx = add_member(&mut w);
    w.clans.get_mut(&CLAN_ID).unwrap().members = [PLAYER, MEMBER]
        .into_iter()
        .map(|char_id| crate::model::clan::ClanMember {
            char_id,
            name: format!("P{char_id}"),
            level: 40,
            class_id: 0,
            sex: 0,
            race: 0,
            power_grade: 5,
            title: String::new(),
            pledge_type: 0,
            apprentice: 0,
            sponsor: 0,
        })
        .collect();

    // Part 1: the eggs.
    talk_page!(w, rx, gustav, Q503, "30760-04.htm");
    event_page!(w, rx, gustav, Q503, "30760-08.htm", "30760-08.htm");
    talk_page!(w, rx, martien, Q503, "30645-02.htm");
    event_page!(w, rx, martien, Q503, "30645-03.htm", "30645-03.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q503), Some(2));
    assert_eq!(
        quest_cond(&w, MEMBER, Q503),
        Some(2),
        "the member gets the leader's quest"
    );
    assert_eq!(
        member_talk(&mut w, &mut member_rx, martien, Q503),
        Some(page(Q503, "30645-01.htm", martien))
    );
    talk_page!(w, rx, kurtz, Q503, "30763-01.htm");
    event_page!(w, rx, kurtz, Q503, "30763-02.htm", "30763-02.htm");
    talk_page!(w, rx, lutz, Q503, "30762-01.htm");
    event_page!(w, rx, lutz, Q503, "30762-02.htm", "30762-02.htm");
    talk_page!(w, rx, fritz, Q503, "30761-01.htm");
    event_page!(w, rx, fritz, Q503, "30761-02.htm", "30761-02.htm");
    assert_eq!(
        npcs_of(&mut w, 27178).len(),
        4,
        "two Blitz Wyrms from each corpse"
    );
    for _ in 0..4 {
        killed_by(&mut w, 27178, MEMBER);
    }
    assert_eq!(
        item_count(&w, PLAYER, 3840),
        10,
        "Blitz Wyrm eggs, to the leader"
    );
    assert_eq!(
        item_count(&w, PLAYER, 3839),
        10,
        "Mist Drake eggs from the corpses"
    );
    // Ten Mist Drake eggs already: that drop stops before its roll.
    killed_by_with(&mut w, 20137, MEMBER, &[0]);
    assert_eq!(item_count(&w, PLAYER, 3841), 1, "a drake egg");
    assert_eq!(w.forced_rolls_front(), None);
    give(&mut w, 3841, 9);
    give(&mut w, 3842, 10);
    talk_page!(w, rx, martien, Q503, "30645-05.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q503), Some(3));

    // Part 2: the Titan's powerstones.
    assert_eq!(
        member_talk(&mut w, &mut member_rx, gustav, Q503),
        Some(page(Q503, "30760-11t.htm", gustav))
    );
    talk_page!(w, rx, gustav, Q503, "30760-11.htm");
    event_page!(w, rx, gustav, Q503, "30760-12.htm", "30760-12.htm");
    talk_page!(w, rx, kusto, Q503, "30512-02.htm");
    event_page!(w, rx, kusto, Q503, "30512-03.htm", "30512-03.htm");
    talk_page!(w, rx, balthazar, Q503, "30764-04.htm");
    event_page!(w, rx, balthazar, Q503, "30764-05.htm", "30764-05.htm");
    event_page!(w, rx, balthazar, Q503, "30764-06.htm", "30764-06.htm");
    assert_eq!(item_count(&w, PLAYER, 3838), 1, "the powerstone recipe");
    killed_by_with(&mut w, 20654, MEMBER, &[9]);
    killed_by_with(&mut w, 20656, MEMBER, &[29]);
    killed_by_with(&mut w, 20656, MEMBER, &[79]);
    killed_by_with(&mut w, 20656, MEMBER, &[80]);
    assert_eq!(
        (
            item_count(&w, PLAYER, 3846),
            item_count(&w, PLAYER, 3844),
            item_count(&w, PLAYER, 3845)
        ),
        (1, 1, 1)
    );
    give(&mut w, 3846, 9);
    give(&mut w, 3844, 9);
    talk_page!(w, rx, balthazar, Q503, "30764-08.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q503), Some(6));

    // Part 3: the Imperial Tomb.
    talk_page!(w, rx, gustav, Q503, "30760-15.htm");
    event_page!(w, rx, gustav, Q503, "30760-16.htm", "30760-16.htm");
    talk_page!(w, rx, rodemai, Q503, "30868-02.htm");
    event_page!(w, rx, rodemai, Q503, "30868-04.htm", "30868-04.htm");
    talk_page!(w, rx, cleo, Q503, "30766-02.htm");
    event_page!(w, rx, cleo, Q503, "30766-04.htm", "30766-04.htm");
    assert_eq!(
        (npcs_of(&mut w, 30759).len(), npcs_of(&mut w, 30758).len()),
        (1, 1),
        "Kalis and Athrea"
    );
    talk_page!(w, rx, rodemai, Q503, "30868-06.htm");
    event_page!(w, rx, rodemai, Q503, "30868-06a.htm", "30868-06a.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q503), Some(10));
    for _ in 0..4 {
        killed_by(&mut w, 20668, MEMBER);
    }
    killed_by_with(&mut w, 20668, MEMBER, &[50]);
    assert!(npcs_of(&mut w, 27179).is_empty(), "5th guard: 50 misses");
    killed_by_with(&mut w, 20668, MEMBER, &[49]);
    assert_eq!(npcs_of(&mut w, 27179).len(), 1, "a Grave Keymaster");
    for _ in 0..7 {
        killed_by(&mut w, 27179, MEMBER);
    }
    assert_eq!(item_count(&w, PLAYER, IMPERIAL_KEY), 6, "never more than 6");
    killed_by(&mut w, 27181, MEMBER);
    let coffer = npcs_of(&mut w, 30765);
    assert_eq!(coffer.len(), 1, "the Imperial Coffer");
    assert_eq!(
        member_talk(&mut w, &mut member_rx, coffer[0], Q503),
        Some(page(Q503, "30765-02.htm", coffer[0]))
    );
    talk_page!(w, rx, coffer[0], Q503, "30765-01.htm");
    event_page!(w, rx, coffer[0], Q503, "OPEN", "30765-03.htm");
    assert_eq!(item_count(&w, PLAYER, SCEPTER_OF_JUDGMENT), 1);
    talk_page!(w, rx, gustav, Q503, "30760-19.htm");
    event_page!(w, rx, gustav, Q503, "30760-20.htm", "30760-20.htm");
    assert_eq!(item_count(&w, PLAYER, SEAL_OF_ASPIRATION), 1);
    assert!(
        quest_of(&w, PLAYER, Q503).is_none(),
        "the leader's next clan can do it again"
    );
    assert!(quest_of(&w, MEMBER, Q503).is_none(), "finishQuestToClan");
}

/// Wyrms that were lost can be called again, without more eggs from the bag.
/// They leave after three minutes, the corpse after ten seconds.
#[test]
fn q00503_the_corpses_call_more_wyrms() {
    let (mut w, mut rx, n) = setup(40, &q503_items(), &[30762, 30761]);
    register_npc(&mut w, 27178, "Monster", 40);
    make_clan(&mut w, 4, true);
    seed_quest(
        &mut w,
        Q503,
        true,
        &[("cond", "2"), ("kurt", "0"), ("lutz", "1"), ("fritz", "1")],
    );
    give(&mut w, 3840, 9);
    for (corpse, id) in [(n[0], 30762), (n[1], 30761)] {
        talk_page!(w, rx, corpse, Q503, &format!("{id}-01.htm"));
        event_page!(
            w,
            rx,
            corpse,
            Q503,
            &format!("{id}-02.htm"),
            &format!("{id}-03.htm")
        );
    }
    assert_eq!(item_count(&w, PLAYER, 3840), 9);
    assert_eq!(npcs_of(&mut w, 27178).len(), 4);
    advance_ticks(&mut w, 101);
    assert!(
        npcs_of(&mut w, 30762).is_empty(),
        "the corpse is gone for a while"
    );
    let wyrm = npcs_of(&mut w, 27178)[0];
    quests::notify_kill(&mut w, PLAYER, wyrm, 27178, true);
    assert_eq!(
        item_count(&w, PLAYER, 3840),
        10,
        "a kill by the leader's pet counts"
    );
    advance_ticks(&mut w, 1700);
    assert!(npcs_of(&mut w, 27178).is_empty());
}

#[test]
fn q00503_a_seal_for_the_next_clan() {
    let (mut w, mut rx, n) = setup(40, &q503_items(), &[30760]);
    make_clan(&mut w, 4, true);
    seed_quest(&mut w, Q503, false, &[]);
    w.objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER)
        .unwrap()
        .0
        .get_mut(Q503)
        .unwrap()
        .state = crate::model::quest::state::COMPLETED;
    talk_page!(w, rx, n[0], Q503, "30760-04.htm");
    event_page!(w, rx, n[0], Q503, "30760-08.htm", "30760-08.htm");
    assert!(quest_started(&w, PLAYER, Q503));
}

/// The Imperial Gravekeeper calls 4 slaves at 80/40/20% HP and teleports at
/// 50/30%, while the leader is at cond 10.
#[test]
fn q00503_imperial_gravekeeper() {
    let (mut w, _rx, _n) = setup(40, &q503_items(), &[]);
    register_npc(&mut w, 27180, "Monster", 40);
    make_clan(&mut w, 4, true);
    seed_quest(&mut w, Q503, true, &[("cond", "10")]);
    let keeper = 9100;
    add_test_npc(&mut w, keeper, 27181, "Monster", 40, 30, 0, 0);
    let set_hp = |w: &mut World, hp: f64| {
        w.objects
            .get_component_mut::<model::components::stats::Vitals>(&keeper)
            .unwrap()
            .cur_hp = hp;
    };
    let max_hp = f64::from(
        w.objects
            .get_component::<model::components::stats::Vitals>(&keeper)
            .unwrap()
            .max_hp,
    );
    set_hp(&mut w, max_hp * 0.9);
    quests::notify_attack(&mut w, PLAYER, keeper, 27181, None, false);
    assert!(npcs_of(&mut w, 27180).is_empty());
    set_hp(&mut w, max_hp * 0.8);
    quests::notify_attack(&mut w, PLAYER, keeper, 27181, None, false);
    assert_eq!(npcs_of(&mut w, 27180).len(), 4);
    quests::notify_attack(&mut w, PLAYER, keeper, 27181, None, false);
    assert_eq!(npcs_of(&mut w, 27180).len(), 4, "once per threshold");
    set_hp(&mut w, max_hp * 0.5);
    quests::notify_attack(&mut w, PLAYER, keeper, 27181, None, false);
    let p = w.objects.get_component::<Position>(&keeper).unwrap();
    assert_eq!((p.x, p.y), (179520, 6464), "teleported");
    assert!(
        !w.objects
            .get_component::<crate::model::npc::Npc>(&keeper)
            .unwrap()
            .can_return_to_spawn_point
    );
}
