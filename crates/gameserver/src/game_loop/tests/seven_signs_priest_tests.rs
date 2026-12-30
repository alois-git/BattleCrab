//! The Seven Signs priests: landing pages, joining a side, seal stones, the
//! record, the Ancient Adena exchanges and the hunting-ground teleport.

use super::*;
use crate::model::seven_signs::{Cabal, Period, Seal, SignsPlayer, StoneCounts};
use crate::network::server_packets::sm_ids;

const CID: u32 = 1;
const PLAYER: i32 = 100;
const DAWN_PRIEST: i32 = 700;
const DUSK_PRIEST: i32 = 701;
const MAMMON: i32 = 702;
const HUMAN_FIGHTER: i32 = 0;
const WARRIOR: i32 = 1;
const GLADIATOR: i32 = 2;
const ADENA: i32 = 57;
const ANCIENT_ADENA: i32 = 5575;
const BLUE_STONE: i32 = 6360;
const GREEN_STONE: i32 = 6361;
const RED_STONE: i32 = 6362;
const RECORD: i32 = 5707;
const MANORS_AGREEMENT: i32 = 6388;

struct Town {
    world: World,
    rx: UnboundedReceiver<bytes::Bytes>,
    next_item_oid: i32,
    _db: db::CmdRx,
}

impl Town {
    fn new(class_id: i32) -> Self {
        let (mut world, db, _link) = quest_test_world();
        world.data.item_data = dist::items_owned();
        world.data.categories = crate::data::CategoryData::load_from(crate::data::DIST_GAME);
        let rx = ingame_player(&mut world, CID, PLAYER, 0, 0, 0);
        set_level_class(&mut world, PLAYER, 40, class_id);
        add_test_npc(&mut world, DAWN_PRIEST, 31078, "DawnPriest", 70, 50, 0, 0);
        add_test_npc(&mut world, DUSK_PRIEST, 31085, "DuskPriest", 70, -50, 0, 0);
        add_test_npc(&mut world, MAMMON, 31092, "SignsPriest", 70, 0, 50, 0);
        world.seven_signs.loaded = true;
        world.seven_signs.current_cycle = 1;
        world.seven_signs.period = Period::Competition;
        Town {
            world,
            rx,
            next_item_oid: 9000,
            _db: db,
        }
    }

    fn give(&mut self, item_id: i32, count: i64) {
        self.next_item_oid += 1;
        give_item(&mut self.world, PLAYER, self.next_item_oid, item_id, count);
    }

    fn count(&self, item_id: i32) -> i64 {
        count_of_item(&self.world, PLAYER, item_id)
    }

    fn talk(&mut self, npc: i32) -> String {
        drain(&mut self.rx);
        handle_action(&mut self.world, CID, &action_body(npc, 0));
        handle_action(&mut self.world, CID, &action_body(npc, 0));
        served_html(&mut self.rx).expect("a page")
    }

    fn link(&mut self, npc: i32, command: &str) -> Vec<Vec<u8>> {
        drain(&mut self.rx);
        bypass_from_open_page(&mut self.world, CID, &format!("npc_{npc}_{command}"));
        drain(&mut self.rx)
    }

    fn link_page(&mut self, npc: i32, command: &str) -> Option<String> {
        self.link(npc, command)
            .iter()
            .find_map(|p| decode_npc_html(p))
    }

    fn sign(&mut self, cabal: Cabal, seal: Seal) {
        self.world.seven_signs.sign_up(PLAYER, cabal, seal);
    }
}

/// A page of `data/html/seven_signs/` as the priest serves it.
fn page(npc: i32, file: &str) -> String {
    let path = format!("{}data/html/seven_signs/{file}", crate::data::DIST_GAME);
    std::fs::read_to_string(path)
        .unwrap_or_else(|_| panic!("{file} ships"))
        .replace("%objectId%", &npc.to_string())
}

fn messages(out: &[Vec<u8>]) -> Vec<i16> {
    out.iter().filter_map(|p| sysmsg_id(p)).collect()
}

fn same_page(served: &str, expected: &str) -> bool {
    let squash = |s: &str| s.split_whitespace().collect::<String>();
    squash(served) == squash(expected)
}

#[test]
fn a_dead_player_can_neither_open_nor_use_an_npc_window() {
    let mut town = Town::new(WARRIOR);
    let _open_page = town.talk(DAWN_PRIEST);
    town.world
        .objects
        .get_component_mut::<Vitals>(&PLAYER)
        .unwrap()
        .dead = true;

    assert_eq!(town.link_page(DAWN_PRIEST, "SevenSignsDesc 1"), None);
    handle_action(&mut town.world, CID, &action_body(DAWN_PRIEST, 0));
    assert_eq!(served_html(&mut town.rx), None);
    assert!(!town.world.objects.has_component::<Intent>(&PLAYER));
}

#[test]
fn the_landing_page_follows_the_period_and_the_players_side() {
    let mut town = Town::new(WARRIOR);
    let cases: &[(Period, Option<Cabal>, Cabal, &str)] = &[
        (Period::Competition, None, Cabal::None, "dawn_priest_1a.htm"),
        (
            Period::Competition,
            Some(Cabal::Dawn),
            Cabal::None,
            "dawn_priest_1b.htm",
        ),
        (
            Period::Competition,
            Some(Cabal::Dusk),
            Cabal::None,
            "dawn_priest_3b.htm",
        ),
        (
            Period::SealValidation,
            Some(Cabal::Dusk),
            Cabal::Dawn,
            "dawn_priest_3a.htm",
        ),
        (Period::Recruiting, None, Cabal::None, "dawn_priest_6.htm"),
        (
            Period::Results,
            Some(Cabal::Dawn),
            Cabal::None,
            "dawn_priest_5.htm",
        ),
        (
            Period::SealValidation,
            None,
            Cabal::Dawn,
            "dawn_priest_4.htm",
        ),
        (
            Period::SealValidation,
            None,
            Cabal::None,
            "dawn_priest_2d.htm",
        ),
        (
            Period::SealValidation,
            Some(Cabal::Dawn),
            Cabal::Dusk,
            "dawn_priest_2b.htm",
        ),
        (
            Period::SealValidation,
            Some(Cabal::Dawn),
            Cabal::Dawn,
            "dawn_priest_2c.htm",
        ),
    ];
    for &(period, side, winner, file) in cases {
        let state = &mut town.world.seven_signs;
        state.players.clear();
        state.period = period;
        state.dawn_stone_score = i64::from(winner == Cabal::Dawn);
        state.dusk_stone_score = i64::from(winner == Cabal::Dusk);
        if let Some(cabal) = side {
            state.players.insert(
                PLAYER,
                SignsPlayer {
                    cabal,
                    ..Default::default()
                },
            );
        }
        let served = town.talk(DAWN_PRIEST);
        assert!(
            same_page(&served, &page(DAWN_PRIEST, file)),
            "{period:?} {side:?} {winner:?} → {file}"
        );
    }
    town.world.seven_signs.seal_owners[Seal::Gnosis.index()] = Cabal::Dawn;
    let served = town.talk(DAWN_PRIEST);
    assert!(
        same_page(&served, &page(DAWN_PRIEST, "dawn_priest_2a.htm")),
        "the winner holds Gnosis"
    );
}

#[test]
fn the_dusk_priestess_mirrors_the_dawn_priest() {
    let mut town = Town::new(WARRIOR);
    town.sign(Cabal::Dusk, Seal::Strife);
    let served = town.talk(DUSK_PRIEST);
    assert!(same_page(&served, &page(DUSK_PRIEST, "dusk_priest_1b.htm")));
}

#[test]
fn any_chat_link_reopens_the_landing_page() {
    let mut town = Town::new(WARRIOR);
    let served = town.link_page(DAWN_PRIEST, "Chat 3").expect("a page");
    assert!(same_page(&served, &page(DAWN_PRIEST, "dawn_priest_1a.htm")));
}

#[test]
fn the_record_costs_500_adena() {
    let mut town = Town::new(WARRIOR);
    town.give(ADENA, 600);
    let out = town.link(DAWN_PRIEST, "SevenSigns 2");
    assert_eq!((town.count(ADENA), town.count(RECORD)), (100, 1));
    assert!(messages(&out).contains(&sm_ids::YOU_HAVE_EARNED_S1));
    let out = town.link(DAWN_PRIEST, "SevenSigns 2");
    assert!(messages(&out).contains(&sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA));
    assert_eq!(town.count(RECORD), 1);
}

#[test]
fn a_second_class_player_pays_the_dawn_fee_to_join() {
    let mut town = Town::new(GLADIATOR);
    town.give(ADENA, 60_000);
    let ask = town
        .link_page(DAWN_PRIEST, "SevenSigns 33 2")
        .expect("a page");
    assert!(same_page(&ask, &page(DAWN_PRIEST, "signs_33_dawn_fee.htm")));
    let out = town.link(DAWN_PRIEST, "SevenSigns 4 2 1");
    assert_eq!(town.count(ADENA), 10_000);
    assert_eq!(town.world.seven_signs.player_cabal(PLAYER), Cabal::Dawn);
    assert_eq!(town.world.seven_signs.dawn_seal_votes, [1, 0, 0]);
    let sent = messages(&out);
    assert!(sent.contains(
        &sm_ids::YOU_WILL_PARTICIPATE_IN_THE_SEVEN_SIGNS_AS_A_MEMBER_OF_THE_LORDS_OF_DAWN
    ));
    assert!(sent.contains(
        &sm_ids::YOU_VE_CHOSEN_TO_FIGHT_FOR_THE_SEAL_OF_AVARICE_DURING_THIS_QUEST_EVENT_PERIOD
    ));
    let served = out.iter().find_map(|p| decode_npc_html(p)).expect("a page");
    assert!(same_page(&served, &page(DAWN_PRIEST, "signs_4_dawn.htm")));
}

#[test]
fn the_lords_certificate_pays_the_dawn_fee_instead_of_adena() {
    let mut town = Town::new(GLADIATOR);
    town.give(ADENA, 60_000);
    town.give(MANORS_AGREEMENT, 1);
    town.link(DAWN_PRIEST, "SevenSigns 4 2 3");
    assert_eq!(
        (town.count(ADENA), town.count(MANORS_AGREEMENT)),
        (60_000, 0)
    );
    assert_eq!(town.world.seven_signs.player_cabal(PLAYER), Cabal::Dawn);
}

#[test]
fn without_the_fee_dawn_refuses() {
    let mut town = Town::new(GLADIATOR);
    let served = town
        .link_page(DAWN_PRIEST, "SevenSigns 4 2 1")
        .expect("a page");
    assert!(same_page(
        &served,
        &page(DAWN_PRIEST, "signs_33_dawn_no.htm")
    ));
    assert_eq!(town.world.seven_signs.player_cabal(PLAYER), Cabal::None);
}

#[test]
fn a_first_class_player_joins_dawn_for_free() {
    let mut town = Town::new(WARRIOR);
    town.link(DAWN_PRIEST, "SevenSigns 4 2 2");
    assert_eq!(town.world.seven_signs.player_cabal(PLAYER), Cabal::Dawn);
}

#[test]
fn joining_needs_a_class_transfer_and_the_competition() {
    let mut town = Town::new(HUMAN_FIGHTER);
    let served = town
        .link_page(DUSK_PRIEST, "SevenSigns 4 1 1")
        .expect("a page");
    assert!(same_page(
        &served,
        &page(DUSK_PRIEST, "signs_33_dusk_firstclass.htm")
    ));

    let mut town = Town::new(WARRIOR);
    town.world.seven_signs.period = Period::SealValidation;
    town.link(DUSK_PRIEST, "SevenSigns 4 1 1");
    assert_eq!(town.world.seven_signs.player_cabal(PLAYER), Cabal::None);
}

#[test]
fn a_member_cannot_join_again_or_join_the_other_priests_side() {
    let mut town = Town::new(WARRIOR);
    town.sign(Cabal::Dusk, Seal::Gnosis);
    let served = town
        .link_page(DUSK_PRIEST, "SevenSigns 4 1 1")
        .expect("a page");
    assert!(same_page(
        &served,
        &page(DUSK_PRIEST, "signs_33_dusk_member.htm")
    ));
    town.link(DAWN_PRIEST, "SevenSigns 4 1 1");
    assert_eq!(
        town.world.seven_signs.dusk_seal_votes,
        [0, 1, 0],
        "a Dusk link at a Dawn priest does nothing"
    );
}

/// A clan of an alliance that owns a castle.
fn allied_clan(
    id: i32,
    castle_id: i32,
    members: Vec<crate::model::clan::ClanMember>,
) -> crate::model::clan::Clan {
    const ALLIANCE: i32 = 9;
    crate::model::clan::Clan {
        id,
        name: "Owners".into(),
        leader_id: 0,
        level: 5,
        reputation_score: 0,
        castle_id,
        members,
        skills: Default::default(),
        warehouse: Default::default(),
        char_penalty_expiry_time: 0,
        dissolving_expiry_time: 0,
        rank_privs: Default::default(),
        new_leader_id: 0,
        sub_pledges: Default::default(),
        ally_id: ALLIANCE,
        ally_name: String::new(),
        ally_penalty_expiry_time: 0,
        ally_penalty_type: 0,
        crest_id: 0,
        crest_large_id: 0,
        ally_crest_id: 0,
    }
}

#[test]
fn an_ally_of_a_castle_owner_joins_dawn_for_free_and_never_dusk() {
    let mut town = Town::new(WARRIOR);
    let member = clan_member(PLAYER, "Ally");
    town.world.clans.insert(5, allied_clan(5, 3, Vec::new()));
    town.world.clans.insert(6, allied_clan(6, 0, vec![member]));
    town.world.seven_signs.period = Period::Recruiting;
    crate::game_loop::seven_signs::handle_period_change(&mut town.world);
    // Leaving the clan now changes nothing
    town.world.clans.clear();

    let served = town
        .link_page(DUSK_PRIEST, "SevenSigns 4 1 1")
        .expect("a page");
    assert!(same_page(
        &served,
        &page(DUSK_PRIEST, "signs_33_dusk_no.htm")
    ));
    assert_eq!(town.world.seven_signs.player_cabal(PLAYER), Cabal::None);
    town.link(DAWN_PRIEST, "SevenSigns 4 2 1");
    assert_eq!(town.world.seven_signs.player_cabal(PLAYER), Cabal::Dawn);
}

#[test]
fn turning_in_every_stone_counts_a_red_one_as_ten_others() {
    let mut town = Town::new(WARRIOR);
    town.sign(Cabal::Dawn, Seal::Avarice);
    town.give(BLUE_STONE, 10);
    town.give(GREEN_STONE, 4);
    town.give(RED_STONE, 2);
    let out = town.link(DAWN_PRIEST, "SevenSigns 6 4");
    assert_eq!(
        (
            town.count(BLUE_STONE),
            town.count(GREEN_STONE),
            town.count(RED_STONE)
        ),
        (0, 0, 0)
    );
    let player = &town.world.seven_signs.players[&PLAYER];
    assert_eq!(player.contribution_score, 10 + 4 + 20);
    assert_eq!(player.dawn_stones.ancient_adena(), 70);
    assert_eq!(
        player.dawn_stones,
        StoneCounts {
            blue: 10,
            green: 4,
            red: 2
        }
    );
    assert_eq!(town.world.seven_signs.dawn_stone_score, 34);
    assert!(messages(&out).contains(&sm_ids::YOUR_CONTRIBUTION_SCORE_IS_INCREASED_BY_S1));
}

#[test]
fn stones_have_no_limit_but_the_size_of_the_counters() {
    let mut town = Town::new(WARRIOR);
    town.sign(Cabal::Dusk, Seal::Avarice);
    town.give(RED_STONE, 200_000);
    town.link(DUSK_PRIEST, "SevenSigns 21 6362 200000");
    assert_eq!(town.count(RED_STONE), 0);
    assert_eq!(town.world.seven_signs.dusk_stone_score, 2_000_000);

    town.world
        .seven_signs
        .players
        .get_mut(&PLAYER)
        .unwrap()
        .contribution_score = i64::from(i32::MAX) - 15;
    town.give(RED_STONE, 2);
    let out = town.link(DUSK_PRIEST, "SevenSigns 6 4");
    assert!(
        messages(&out)
            .contains(&sm_ids::CONTRIBUTION_LEVEL_HAS_EXCEEDED_THE_LIMIT_YOU_MAY_NOT_CONTINUE)
    );
    assert_eq!(town.count(RED_STONE), 2, "all or none");
}

#[test]
fn a_wrong_number_of_stones_is_refused() {
    let mut town = Town::new(WARRIOR);
    town.sign(Cabal::Dawn, Seal::Avarice);
    town.give(GREEN_STONE, 5);
    for (count, refusal) in [
        ("0", "signs_6_dawn_failure.htm"),
        ("-5", "signs_6_dawn_failure.htm"),
        ("abc", "signs_6_dawn_failure.htm"),
        ("6", "signs_6_dawn_low_stones.htm"),
    ] {
        let served = town
            .link_page(DAWN_PRIEST, &format!("SevenSigns 21 6361 {count}"))
            .expect("a page");
        assert!(same_page(&served, &page(DAWN_PRIEST, refusal)), "{count}");
    }
    assert_eq!(town.count(GREEN_STONE), 5);
}

#[test]
fn stones_are_only_taken_during_the_competition() {
    let mut town = Town::new(WARRIOR);
    town.sign(Cabal::Dawn, Seal::Avarice);
    town.give(GREEN_STONE, 5);
    town.world.seven_signs.period = Period::SealValidation;
    for link in ["SevenSigns 21 6361 5", "SevenSigns 6 4"] {
        let out = town.link(DAWN_PRIEST, link);
        assert!(
            messages(&out).contains(
                &sm_ids::SEAL_STONES_MAY_ONLY_BE_TRANSFERRED_DURING_THE_QUEST_EVENT_PERIOD
            )
        );
    }
    assert_eq!(town.count(GREEN_STONE), 5);
}

#[test]
fn the_contribution_page_names_the_colour_and_count() {
    let mut town = Town::new(WARRIOR);
    town.sign(Cabal::Dawn, Seal::Avarice);
    town.give(GREEN_STONE, 7);
    let served = town
        .link_page(DAWN_PRIEST, "SevenSigns 6 2")
        .expect("a page");
    assert!(served.contains("6361"), "{served}");
    assert!(!served.contains("%stoneCount%"));
}

#[test]
fn winners_exchange_stones_for_ancient_adena() {
    let mut town = Town::new(WARRIOR);
    town.sign(Cabal::Dawn, Seal::Avarice);
    town.world.seven_signs.period = Period::SealValidation;
    town.world.seven_signs.dawn_stone_score = 1;
    town.give(BLUE_STONE, 2);
    town.give(RED_STONE, 3);
    town.link(DAWN_PRIEST, "SevenSigns 18 6362 2");
    assert_eq!((town.count(RED_STONE), town.count(ANCIENT_ADENA)), (1, 20));
    town.link(DAWN_PRIEST, "SevenSigns 17 4");
    assert_eq!((town.count(RED_STONE), town.count(BLUE_STONE)), (0, 0));
    assert_eq!(town.count(ANCIENT_ADENA), 20 + 10 + 6);
}

#[test]
fn losers_and_the_competition_cannot_exchange_stones() {
    let mut town = Town::new(WARRIOR);
    town.sign(Cabal::Dawn, Seal::Avarice);
    town.give(RED_STONE, 3);
    let served = town
        .link_page(DAWN_PRIEST, "SevenSigns 17 4")
        .expect("the landing page");
    assert!(same_page(&served, &page(DAWN_PRIEST, "dawn_priest_1b.htm")));
    town.world.seven_signs.period = Period::SealValidation;
    town.world.seven_signs.dusk_stone_score = 1;
    town.link(DAWN_PRIEST, "SevenSigns 18 6362 3");
    assert_eq!(town.count(RED_STONE), 3);
}

#[test]
fn a_winner_collects_the_ancient_adena_their_stones_earned() {
    let mut town = Town::new(WARRIOR);
    town.sign(Cabal::Dusk, Seal::Strife);
    town.world
        .seven_signs
        .players
        .get_mut(&PLAYER)
        .unwrap()
        .dusk_stones
        .red = 5;
    town.world.seven_signs.period = Period::SealValidation;
    town.world.seven_signs.dusk_stone_score = 50;
    let served = town.link_page(DUSK_PRIEST, "SevenSigns 9").expect("a page");
    assert!(same_page(&served, &page(DUSK_PRIEST, "signs_9_dusk_a.htm")));
    assert_eq!(town.count(ANCIENT_ADENA), 50);
    assert_eq!(
        town.world.seven_signs.players[&PLAYER].dusk_stones,
        StoneCounts::default()
    );
}

#[test]
fn a_winner_without_a_reward_is_told_so() {
    let mut town = Town::new(WARRIOR);
    town.sign(Cabal::Dusk, Seal::Strife);
    town.world.seven_signs.dusk_stone_score = 2;
    let out = town.link(DUSK_PRIEST, "SevenSigns 9");
    assert!(
        messages(&out)
            .contains(&sm_ids::ONLY_DURING_THE_SEAL_VALIDATION_PERIOD_MAY_YOU_SETTLE_YOUR_ACCOUNT)
    );
    town.world.seven_signs.period = Period::SealValidation;
    let served = town.link_page(DUSK_PRIEST, "SevenSigns 9").expect("a page");
    assert!(same_page(&served, &page(DUSK_PRIEST, "signs_9_dusk_b.htm")));
    assert_eq!(town.count(ANCIENT_ADENA), 0);
}

#[test]
fn a_winner_rejoining_gets_last_cycles_reward_first() {
    let mut town = Town::new(WARRIOR);
    town.world.seven_signs.previous_winner = Cabal::Dawn;
    town.world.seven_signs.players.insert(
        PLAYER,
        SignsPlayer {
            dawn_stones: StoneCounts {
                red: 4,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    town.link(DAWN_PRIEST, "SevenSigns 4 2 1");
    assert_eq!(town.count(ANCIENT_ADENA), 40);
    let player = &town.world.seven_signs.players[&PLAYER];
    assert_eq!(player.dawn_stones, StoneCounts::default());
    assert_eq!(player.contribution_score, 0);
}

#[test]
fn the_stones_of_a_losing_side_count_again_when_the_player_rejoins_it() {
    let mut town = Town::new(WARRIOR);
    town.world.seven_signs.previous_winner = Cabal::Dawn;
    let stones = StoneCounts {
        blue: 5,
        green: 0,
        red: 4,
    };
    town.world.seven_signs.players.insert(
        PLAYER,
        SignsPlayer {
            dusk_stones: stones,
            ..Default::default()
        },
    );
    town.link(DUSK_PRIEST, "SevenSigns 4 1 1");
    let state = &town.world.seven_signs;
    assert_eq!(state.players[&PLAYER].contribution_score, 45);
    assert_eq!(state.players[&PLAYER].dusk_stones, stones);
    assert_eq!(state.dusk_stone_score, 45);
    assert_eq!(town.count(ANCIENT_ADENA), 0);
}

#[test]
fn a_player_with_too_much_ancient_adena_cannot_rejoin_the_winner() {
    let mut town = Town::new(WARRIOR);
    town.world.seven_signs.previous_winner = Cabal::Dawn;
    town.give(ANCIENT_ADENA, i64::from(i32::MAX) - 10);
    town.world.seven_signs.players.insert(
        PLAYER,
        SignsPlayer {
            dawn_stones: StoneCounts {
                red: 1,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    let served = town
        .link_page(DAWN_PRIEST, "SevenSigns 4 2 1")
        .expect("a page");
    assert!(same_page(
        &served,
        &page(DAWN_PRIEST, "signs_too_many_dawn.htm")
    ));
    assert_eq!(town.world.seven_signs.player_cabal(PLAYER), Cabal::None);
}

#[test]
fn mammon_pays_one_adena_per_ancient_adena() {
    let mut town = Town::new(WARRIOR);
    town.give(ANCIENT_ADENA, 150);
    let served = town.link_page(MAMMON, "SevenSigns 7 100").expect("a page");
    assert!(same_page(&served, &page(MAMMON, "blkmrkt_5.htm")));
    assert_eq!((town.count(ANCIENT_ADENA), town.count(ADENA)), (50, 100));
    let served = town.link_page(MAMMON, "SevenSigns 7 100").expect("a page");
    assert!(same_page(&served, &page(MAMMON, "blkmrkt_4.htm")));
    let served = town.link_page(MAMMON, "SevenSigns 7 abc").expect("a page");
    assert!(same_page(&served, &page(MAMMON, "blkmrkt_3.htm")));
}

#[test]
fn a_priest_teleports_its_own_side_and_the_winners_for_less() {
    const REFUSED: &str = "Door of Dimension";
    const FULL_PRICE: &str = "5500 Ancient Adena";
    const LOW_PRICE: &str = "3300 Ancient Adena";
    let mut town = Town::new(WARRIOR);
    let expect = |town: &mut Town, npc: i32, text: &str| {
        town.talk(npc);
        drain(&mut town.rx);
        bypass_from_open_page(&mut town.world, CID, "Script HuntingGroundsTeleport");
        let served = served_html(&mut town.rx).expect("a page");
        assert!(served.contains(text), "{npc}: {served}");
    };
    expect(&mut town, DAWN_PRIEST, REFUSED);
    town.sign(Cabal::Dawn, Seal::Avarice);
    expect(&mut town, DAWN_PRIEST, FULL_PRICE);
    expect(&mut town, DUSK_PRIEST, REFUSED);

    town.world.seven_signs.period = Period::SealValidation;
    town.world.seven_signs.dawn_stone_score = 1;
    expect(&mut town, DAWN_PRIEST, LOW_PRICE);
    town.world.seven_signs.dawn_stone_score = 0;
    town.world.seven_signs.dusk_stone_score = 1;
    expect(&mut town, DAWN_PRIEST, REFUSED);
}

#[test]
fn the_hunting_ground_teleport_costs_ancient_adena() {
    let mut town = Town::new(WARRIOR);
    town.give(ANCIENT_ADENA, 500);
    let out = town.link(DAWN_PRIEST, "SevenSigns 11 0 0 0 600");
    assert!(messages(&out).contains(&sm_ids::INCORRECT_ITEM_COUNT_2));
    assert_eq!(town.count(ANCIENT_ADENA), 500);
    town.link(DAWN_PRIEST, "SevenSigns 11 1000 2000 -300 300");
    assert_eq!(town.count(ANCIENT_ADENA), 200);
    let pos = town
        .world
        .objects
        .get_component::<crate::model::components::space::Position>(&PLAYER)
        .copied()
        .unwrap();
    assert_eq!((pos.x, pos.y), (1000, 2000));
}

#[test]
fn the_seal_status_page_names_each_holder() {
    let mut town = Town::new(WARRIOR);
    town.world.seven_signs.seal_owners[Seal::Strife.index()] = Cabal::Dusk;
    let served = town
        .link_page(DAWN_PRIEST, "SevenSigns 20")
        .expect("a page");
    assert!(served.contains("[Seal of Avarice: Nothingness]"));
    assert!(served.contains("[Seal of Strife: Revolutionaries of Dusk]"));
    assert!(served.contains(&format!("npc_{DAWN_PRIEST}_Chat 0")));
}

#[test]
fn the_seal_and_description_pages_are_named_from_the_link() {
    let mut town = Town::new(WARRIOR);
    let served = town
        .link_page(DAWN_PRIEST, "SevenSigns 19 2 3")
        .expect("a page");
    assert!(same_page(
        &served,
        &page(DAWN_PRIEST, "signs_19_Strife_dawn.htm")
    ));
    let served = town
        .link_page(DAWN_PRIEST, "SevenSignsDesc 12")
        .expect("a page");
    assert!(same_page(&served, &page(DAWN_PRIEST, "desc_12.htm")));
    let served = town
        .link_page(DUSK_PRIEST, "SevenSigns 3 1")
        .expect("a page");
    assert!(same_page(&served, &page(DUSK_PRIEST, "signs_3_dusk.htm")));
}
