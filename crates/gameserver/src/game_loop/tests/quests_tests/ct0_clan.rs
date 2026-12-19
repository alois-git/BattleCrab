//! Tests of the CT_0 clan quests (Q501–Q510). Same patterns as
//! `ct0_q222_q263.rs`: real bypasses, pages compared with the shipped files.

use super::ct0_q222_q263::{event_page, kill_with, quest_rows, setup, talk_page};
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
            blood_alliance_count: 0,
        },
    );
    let p = world.objects.get_component_mut::<Player>(&PLAYER).unwrap();
    p.clan_id = CLAN_ID;
    p.clan_leader = leader;
}

/// An online clan member (not the leader) standing next to `PLAYER`.
fn add_member(world: &mut World) -> Rx {
    let rx = ingame_player(world, 2, MEMBER, 20, 0, 0);
    world.objects.get_component_mut::<Player>(&MEMBER).unwrap().clan_id = CLAN_ID;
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

fn reputation(world: &World) -> i32 {
    world.clans[&CLAN_ID].reputation_score
}

// ---------------------------------------------------------------------------
// Q510 A Clan's Reputation (Valdis, claws)
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// Q508 A Clan's Reputation (Sir Eric Rodemai, raid trophies)
// ---------------------------------------------------------------------------

const Q508: &str = "Q00508_AClansReputation";
const HEKATON_PRIME: i32 = 25140;
const NUCLEUS_OF_HEKATON_PRIME: i32 = 8279;

#[test]
fn q00508_gates() {
    let (mut w, mut rx, n) = setup(40, &quest_rows([8276, 8277, 8278, 8279, 8280, 8281, 8282, 8494]), &[30868]);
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
    let (mut w, mut rx, n) = setup(40, &quest_rows([8276, 8277, 8278, 8279, 8280, 8281, 8282, 8494]), &[30868]);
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
    assert_eq!(item_count(&w, PLAYER, NUCLEUS_OF_HEKATON_PRIME), 1, "one at a time");
    talk_page!(w, rx, n[0], Q508, "30868-2b.htm");
    assert_eq!(reputation(&w), 150);
    assert_eq!(item_count(&w, PLAYER, NUCLEUS_OF_HEKATON_PRIME), 0);
    assert!(quest_started(&w, PLAYER, Q508), "repeatable while started");
}

// ---------------------------------------------------------------------------
// Q509 The Clan's Prestige (Valdis, raid trophies, level 6)
// ---------------------------------------------------------------------------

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
    talk_page!(w, rx, n[0], Q509, "31331-5b.htm");
    assert_eq!(reputation(&w), 300);
    event_page!(w, rx, n[0], Q509, "31331-7.htm", "31331-7.htm");
    assert!(quest_of(&w, PLAYER, Q509).is_none());
}

// ---------------------------------------------------------------------------
// Q504 Competition for the Bandit Stronghold
// ---------------------------------------------------------------------------

const Q504: &str = "Q00504_CompetitionForTheBanditStronghold";

/// The gates before the siege check. Clan-hall sieges are not built yet, so
/// the hall is never waiting for a battle and the quest does not start.
#[test]
fn q00504_gates_and_no_siege_yet() {
    let (mut w, mut rx, n) = setup(40, &quest_rows([4332, 5009]), &[35437]);
    talk_page!(w, rx, n[0], Q504, "35437-05.htm");
    make_clan(&mut w, 3, true);
    talk_page!(w, rx, n[0], Q504, "35437-04.htm");
    make_clan(&mut w, 4, true);
    w.clans.get_mut(&CLAN_ID).unwrap().castle_id = 1;
    talk_page!(w, rx, n[0], Q504, "35437-10.htm");
    w.clans.get_mut(&CLAN_ID).unwrap().castle_id = 0;
    let page = talk(&mut w, &mut rx, n[0], Q504).unwrap();
    assert!(page.contains("Preliminary tryouts begin one hour before"), "{page}");
    assert!(!page.contains("%nextSiege%"));
    assert!(!quest_started(&w, PLAYER, Q504));
}

/// A started tryout (as if the hall were waiting for its battle): 30 Tarlk
/// amulets at 60% for one Trophy of Alliance.
#[test]
fn q00504_amulets_for_the_trophy() {
    let (mut w, mut rx, n) = setup(40, &quest_rows([4332, 5009]), &[35437]);
    make_clan(&mut w, 4, true);
    seed_quest(&mut w, Q504, true, &[("cond", "1"), ("siege", "0")]);
    kill_with(&mut w, 20570, &[6]);
    assert_eq!(item_count(&w, PLAYER, 4332), 0, "roll 6 misses");
    for _ in 0..30 {
        kill_with(&mut w, 20571, &[5]);
    }
    kill_with(&mut w, 20571, &[0]);
    assert_eq!(item_count(&w, PLAYER, 4332), 30, "never more than 30");
    talk_page!(w, rx, n[0], Q504, "35437-03.htm");
    assert_eq!(item_count(&w, PLAYER, 5009), 1);
    assert_eq!(item_count(&w, PLAYER, 4332), 0);
}

// ---------------------------------------------------------------------------
// Q505 Blood Offering
// ---------------------------------------------------------------------------

const Q505: &str = "Q00505_BloodOffering";

/// Festival guides send the player to the rift entrance and into Q635;
/// witches to their room; rift posts need a cabal, which nobody has until
/// the Seven Signs exist.
#[test]
fn q00505_teleports() {
    let (mut w, mut rx, n) = setup(40, &[], &[31127]);
    seed_quest(&mut w, "Q00635_IntoTheDimensionalRift", false, &[]);
    talk_page!(w, rx, n[0], Q505, "guide.htm");
    assert_eq!(player_xy(&w), (-114796, -179334));
    assert_eq!(quest_cond(&w, PLAYER, "Q00635_IntoTheDimensionalRift"), Some(1));
    assert!(quest_started(&w, PLAYER, "Q00635_IntoTheDimensionalRift"));
    // `exitQuest` leaves a quest that never started alone.
    assert!(!quest_started(&w, PLAYER, Q505));

    let (mut w, mut rx, n) = setup(40, &[], &[31135]);
    talk_page!(w, rx, n[0], Q505, "witch.htm");
    assert_eq!(player_xy(&w), (-76945, 86602));

    let (mut w, mut rx, n) = setup(40, &[], &[31488]);
    talk_page!(w, rx, n[0], Q505, "riftpost-2.htm");
    assert_eq!(player_xy(&w), (0, 0), "no cabal, no teleport");
}
