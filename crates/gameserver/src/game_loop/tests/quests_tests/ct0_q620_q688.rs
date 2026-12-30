//! Tests of quests 620 to 661 and 688.

use super::ct0_q222_q263::{event_page, give, kill_with, quest_rows, setup, talk_page};
use super::*;
use crate::model::components::space::Position;

fn items(quest: impl IntoIterator<Item = i32>, rewards: &[i32]) -> Vec<(i32, &'static str, bool)> {
    let mut items = quest_rows(quest);
    items.extend(rewards.iter().map(|&id| (id, "Reward", false)));
    items
}

fn done(world: &World, quest: &str) -> bool {
    quest_of(world, PLAYER, quest).is_none()
}

fn player_xyz(world: &World) -> (i32, i32, i32) {
    let p = world.objects.get_component::<Position>(&PLAYER).unwrap();
    (p.x, p.y, p.z)
}

/// Kill the live NPC `oid` (a quest-spawned boss) next to the player.
fn kill_oid(world: &mut World, oid: i32, rolls: &[i32]) {
    let at = *world.objects.get_component::<Position>(&PLAYER).unwrap();
    *world.objects.get_component_mut::<Position>(&oid).unwrap() = Position { x: at.x + 30, ..at };
    world.force_rolls(rolls.iter().copied());
    npc::npc_do_die(world, oid, PLAYER);
}

#[test]
fn q00620_four_goblets() {
    const Q: &str = "Q00620_FourGoblets";
    let goblets = [7256, 7257, 7258, 7259];
    let mut quest = vec![7255, 7261];
    quest.extend(goblets);
    let (mut w, mut rx, n) = setup(
        74,
        &items(quest, &[7254, 7262, 6881, 1884]),
        &[31453, 31454, 31921],
    );
    let (spirit, wigoth, manager) = (n[0], n[1], n[2]);
    talk_page!(w, rx, spirit, Q, "31453-01.htm");
    event_page!(w, rx, spirit, Q, "31453-13.htm", "31453-13.htm");
    // 151 boxes for 100 of the strong room bosses, 58 for 100 of the last bombs.
    kill_with(&mut w, 18120, &[50]);
    assert_eq!(item_count(&w, PLAYER, 7255), 2);
    kill_with(&mut w, 18120, &[51]);
    assert_eq!(item_count(&w, PLAYER, 7255), 3);
    kill_with(&mut w, 18230, &[58]);
    kill_with(&mut w, 18150, &[]);
    assert_eq!(item_count(&w, PLAYER, 7255), 3, "a victim gives none");
    // Wigoth opens boxes only for who has beaten Halisha in this visit.
    let no_quest = talk(&mut w, &mut rx, wigoth, Q).unwrap();
    assert!(!no_quest.contains("Ghost of Wigoth"), "{no_quest}");
    set_quest_var(&mut w, Q, "halisha_defeated", "1");
    talk_page!(w, rx, wigoth, Q, "31454-01.htm");
    // The box: kind 1, its first draw pays row 0 (1884 x42), the second
    // misses.
    w.force_rolls([1, 0, 0, 999]);
    event_page!(w, rx, wigoth, Q, "boxes", "31454-08.htm");
    assert_eq!(item_count(&w, PLAYER, 1884), 42);
    // 1000 relics buy a chosen recipe.
    give(&mut w, 7254, 1000);
    talk_page!(w, rx, wigoth, Q, "31454-03.htm");
    event_page!(w, rx, wigoth, Q, "6881", "31454-12.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 6881), item_count(&w, PLAYER, 7254)),
        (1, 0)
    );
    // The four goblets buy the brooch. With it, the player passes for free.
    for g in goblets {
        give(&mut w, g, 1);
    }
    talk_page!(w, rx, spirit, Q, "31453-15.htm");
    event_page!(w, rx, spirit, Q, "31453-16.htm", "31453-16.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 7262), quest_cond(&w, PLAYER, Q)),
        (1, Some(2))
    );
    talk_page!(w, rx, manager, Q, "31921-01.htm");
    assert_eq!(event(&mut w, &mut rx, Q, "TELEPORT_TO_4S"), None);
    let (x, y, _) = player_xyz(&w);
    assert_eq!((x, y), (178298, -84574));
}

fn set_quest_var(world: &mut World, quest: &str, name: &str, value: &str) {
    let quests = world
        .objects
        .get_component_mut::<model::components::social::Quests>(&PLAYER);
    quests
        .unwrap()
        .0
        .get_mut(quest)
        .unwrap()
        .vars
        .insert(name.into(), value.into());
}

#[test]
fn q00620_the_chamberlain_ruins_every_second_box() {
    const Q: &str = "Q00620_FourGoblets";
    let (mut w, mut rx, n) = setup(74, &items([7255], &[1884]), &[31919]);
    seed_started(&mut w, PLAYER, Q, 1);
    give(&mut w, 7255, 2);
    let (crumbles, holds) = (0, 1);
    talk_page!(w, rx, n[0], Q, "31919-01.htm");
    w.force_rolls([crumbles]);
    event_page!(w, rx, n[0], Q, "31919-06.htm", "31919-05.htm");
    talk_page!(w, rx, n[0], Q, "31919-01.htm");
    w.force_rolls([holds, 1, 0, 0, 999]);
    event_page!(w, rx, n[0], Q, "31919-06.htm", "31919-03.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 7255), item_count(&w, PLAYER, 1884)),
        (0, 42)
    );
}

#[test]
fn q00620_leaving_keeps_the_goblets_and_the_brooch_still_counts() {
    const Q: &str = "Q00620_FourGoblets";
    const GOBLET: i32 = 7256;
    const BROOCH: i32 = 7262;
    let (mut w, mut rx, n) = setup(74, &items([7255, GOBLET], &[BROOCH]), &[31453]);
    seed_started(&mut w, PLAYER, Q, 2);
    give(&mut w, GOBLET, 1);
    give(&mut w, 7255, 1);
    give(&mut w, BROOCH, 1);
    talk_page!(w, rx, n[0], Q, "31453-17.htm");
    event_page!(w, rx, n[0], Q, "31453-18.htm", "31453-18.htm");
    assert!(done(&w, Q));
    assert_eq!(
        (item_count(&w, PLAYER, GOBLET), item_count(&w, PLAYER, 7255)),
        (1, 0)
    );
    talk_page!(w, rx, n[0], Q, "31453-01.htm");
    event_page!(w, rx, n[0], Q, "31453-13.htm", "31453-19.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
}

#[test]
fn q00621_an_old_link_of_jeremy_does_not_cancel_the_quest() {
    const Q: &str = "Q00621_EggDelivery";
    let (mut w, mut rx, n) = setup(68, &items([7195, 7196], &[]), &[31521]);
    seed_started(&mut w, PLAYER, Q, 6);
    give(&mut w, 7196, 5);
    talk_page!(w, rx, n[0], Q, "31521-05.htm");
    event_page!(w, rx, n[0], Q, "31521-06.htm", "31521-06.htm");
    event(&mut w, &mut rx, Q, "31521-06.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(7));
}

#[test]
fn q00621_egg_delivery_goes_round_the_five_stops() {
    const Q: &str = "Q00621_EggDelivery";
    let stops = [31543, 31544, 31545, 31546, 31547];
    let mut npcs = vec![31521];
    npcs.extend(stops);
    npcs.push(31584);
    let (mut w, mut rx, n) = setup(68, &items([7195, 7196], &[734, 6847]), &npcs);
    talk_page!(w, rx, n[0], Q, "31521-01.htm");
    event_page!(w, rx, n[0], Q, "31521-02.htm", "31521-02.htm");
    assert_eq!(item_count(&w, PLAYER, 7195), 5);
    for (i, &stop) in stops.iter().enumerate() {
        talk_page!(w, rx, n[i + 1], Q, &format!("{stop}-01.htm"));
        event_page!(
            w,
            rx,
            n[i + 1],
            Q,
            &format!("{stop}-02.htm"),
            &format!("{stop}-02.htm")
        );
        assert_eq!(quest_cond(&w, PLAYER, Q), Some(i as i32 + 2));
    }
    assert_eq!(
        (item_count(&w, PLAYER, 7195), item_count(&w, PLAYER, 7196)),
        (0, 5)
    );
    talk_page!(w, rx, n[0], Q, "31521-05.htm");
    event_page!(w, rx, n[0], Q, "31521-06.htm", "31521-06.htm");
    talk_page!(w, rx, n[6], Q, "31584-01.htm");
    w.force_rolls([0, 0]);
    event_page!(w, rx, n[6], Q, "31584-02.htm", "31584-02.htm");
    assert_eq!(item_count(&w, PLAYER, 6847), 1, "a recipe, 1 in 5");
    assert!(done(&w, Q));
}

#[test]
fn q00623_the_finest_food_needs_all_three() {
    const Q: &str = "Q00623_TheFinestFood";
    let (mut w, mut rx, n) = setup(71, &items([7199, 7200, 7201], &[]), &[31521]);
    talk_page!(w, rx, n[0], Q, "31521-01.htm");
    event_page!(w, rx, n[0], Q, "31521-02.htm", "31521-02.htm");
    give(&mut w, 7199, 100);
    give(&mut w, 7200, 100);
    give(&mut w, 7201, 99);
    kill_with(&mut w, 21316, &[]);
    assert_eq!(item_count(&w, PLAYER, 7199), 100, "no leaf past 100");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(1));
    kill_with(&mut w, 21318, &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    talk_page!(w, rx, n[0], Q, "31521-04.htm");
    let adena = adena_of(&w, PLAYER);
    w.force_rolls([12]);
    event_page!(w, rx, n[0], Q, "31521-05.htm", "31521-05.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 65000);
    assert!(done(&w, Q));
}

#[test]
fn q00625_the_icicle_emperor_comes_for_the_food() {
    const Q: &str = "Q00625_TheFinestIngredientsPart2";
    let (mut w, mut rx, n) = setup(73, &items([7209, 7210], &[7205, 4589]), &[31521, 31542]);
    let (jeremy, table) = (n[0], n[1]);
    register_npc(&mut w, 25296, "RaidBoss", 75);
    talk_page!(w, rx, jeremy, Q, "31521-02.htm");
    give(&mut w, 7205, 1);
    talk_page!(w, rx, jeremy, Q, "31521-01.htm");
    event_page!(w, rx, jeremy, Q, "31521-04.htm", "31521-04.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 7205), item_count(&w, PLAYER, 7209)),
        (0, 1)
    );
    talk_page!(w, rx, table, Q, "31542-01.html");
    event_page!(w, rx, table, Q, "31542-02.html", "31542-02.html");
    let boss = npcs_of(&mut w, 25296);
    assert_eq!(boss.len(), 1, "Bumbalump comes");
    assert!(
        npcs_of(&mut w, 31542).is_empty(),
        "the table goes with the summon"
    );
    kill_oid(&mut w, boss[0], &[0]);
    assert_eq!(
        (quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, 7210)),
        (Some(3), 1)
    );
    let table_time = "ICICLE_EMPEROR_BUMBALUMP_RESPAWN_TIME";
    assert_eq!(
        super::ct0_q601_q619::hours_until_global_time(&w, table_time),
        36
    );
    talk_page!(w, rx, jeremy, Q, "31521-07.html");
    w.force_rolls([0]);
    event_page!(w, rx, jeremy, Q, "31521-08.html", "31521-08.html");
    assert_eq!(item_count(&w, PLAYER, 4589), 5);
    assert!(done(&w, Q));
}

/// Bumbalump leaves after 20 minutes, whatever became of his caller. At the next table
/// the food that was laid down still counts.
#[test]
fn q00625_a_lost_boss_can_be_called_again() {
    const Q: &str = "Q00625_TheFinestIngredientsPart2";
    const BUMBALUMP: i32 = 25296;
    const TABLE: i32 = 31542;
    let (mut w, mut rx, n) = setup(73, &items([7209, 7210], &[]), &[TABLE]);
    register_npc(&mut w, BUMBALUMP, "RaidBoss", 75);
    seed_started(&mut w, PLAYER, Q, 1);
    give(&mut w, 7209, 1);
    talk_page!(w, rx, n[0], Q, "31542-01.html");
    event_page!(w, rx, n[0], Q, "31542-02.html", "31542-02.html");
    assert_eq!(
        (item_count(&w, PLAYER, 7209), quest_cond(&w, PLAYER, Q)),
        (0, Some(2))
    );
    advance_ticks(&mut w, 20 * 60 * 10 + 1);
    assert!(npcs_of(&mut w, BUMBALUMP).is_empty());

    w.global_vars
        .insert("ICICLE_EMPEROR_BUMBALUMP_RESPAWN_TIME".into(), "1".into());
    let new_table = NPC_OID + 20;
    add_test_npc(&mut w, new_table, TABLE, "Folk", 70, 50, 0, 0);
    talk_page!(w, rx, new_table, Q, "31542-02.html");
    let boss = npcs_of(&mut w, BUMBALUMP);
    assert_eq!(boss.len(), 1);
    kill_oid(&mut w, boss[0], &[]);
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
}

#[test]
fn q00625_a_member_who_did_not_call_the_boss_pays_with_his_food() {
    const Q: &str = "Q00625_TheFinestIngredientsPart2";
    const BUMBALUMP: i32 = 25296;
    for food in [0, 1] {
        let (mut w, _rx, _) = setup(73, &items([7209, 7210], &[]), &[]);
        let _rx2 = ingame_player(&mut w, 2, 3002, 10, 0, 0);
        make_party(&mut w, &[PLAYER, 3002], LootRule::FindersKeepers);
        seed_started(&mut w, PLAYER, Q, 2);
        seed_started(&mut w, 3002, Q, 1);
        if food == 1 {
            inventory::add_inventory_item(&mut w, 3002, 7209, 1).unwrap();
        }
        kill_with(&mut w, BUMBALUMP, &[]);
        assert_eq!(quest_cond(&w, PLAYER, Q), Some(3));
        assert_eq!(quest_cond(&w, 3002, Q), Some(if food == 1 { 3 } else { 1 }));
        assert_eq!(
            (item_count(&w, 3002, 7209), item_count(&w, 3002, 7210)),
            (0, food)
        );
    }
}

#[test]
fn q00627_a_party_member_gets_the_bead_and_an_old_link_takes_none() {
    const Q: &str = "Q00627_HeartInSearchOfPower";
    const BEAD: i32 = 7171;
    const SEAL: i32 = 7170;
    let (mut w, mut rx, n) = setup(60, &items([BEAD], &[SEAL, 7172, 4041]), &[31518]);
    let _rx2 = ingame_player(&mut w, 2, 3002, 10, 0, 0);
    make_party(&mut w, &[PLAYER, 3002], LootRule::FindersKeepers);
    seed_started(&mut w, 3002, Q, 1);
    kill_with(&mut w, 21520, &[549_999]);
    assert_eq!(item_count(&w, 3002, BEAD), 1);

    seed_started(&mut w, PLAYER, Q, 2);
    give(&mut w, BEAD, 300);
    talk_page!(w, rx, n[0], Q, "31518-02.htm");
    event_page!(w, rx, n[0], Q, "31518-03.htm", "31518-03.htm");
    event(&mut w, &mut rx, Q, "31518-03.htm");
    assert_eq!(
        (quest_cond(&w, PLAYER, Q), item_count(&w, PLAYER, SEAL)),
        (Some(3), 1)
    );

    set_quest_cond(&mut w, PLAYER, Q, 4);
    give(&mut w, 7172, 1);
    talk_page!(w, rx, n[0], Q, "31518-05.htm");
    event_page!(w, rx, n[0], Q, "mold", "31518-07.htm");
    assert_eq!(item_count(&w, PLAYER, 4041), 3);
}

#[test]
fn q00632_vampires_give_hearts_and_undead_give_brains() {
    const Q: &str = "Q00632_NecromancersRequest";
    const HEART: i32 = 7542;
    const BRAIN: i32 = 7543;
    let (mut w, _rx, _) = setup(63, &items([HEART], &[BRAIN]), &[]);
    seed_started(&mut w, PLAYER, Q, 1);
    kill_with(&mut w, 21569, &[358]);
    kill_with(&mut w, 21569, &[359]);
    kill_with(&mut w, 21550, &[497]);
    kill_with(&mut w, 21550, &[498]);
    assert_eq!(
        (item_count(&w, PLAYER, HEART), item_count(&w, PLAYER, BRAIN)),
        (1, 1)
    );
}

#[test]
fn q00633_requiem_lords_and_priests_give_bones() {
    const Q: &str = "Q00633_InTheForgottenVillage";
    const BONE: i32 = 7544;
    const LIVER: i32 = 7545;
    let (mut w, _rx, _) = setup(65, &items([BONE, LIVER], &[]), &[]);
    seed_started(&mut w, PLAYER, Q, 1);
    kill_with(&mut w, 21596, &[358_999]);
    kill_with(&mut w, 21599, &[394_999]);
    kill_with(&mut w, 21570, &[404_999]);
    assert_eq!(
        (item_count(&w, PLAYER, BONE), item_count(&w, PLAYER, LIVER)),
        (2, 1)
    );
}

#[test]
fn q00634_stalkers_carry_fragments_and_seven_others_do_not() {
    const FRAGMENT: i32 = 7079;
    let (mut w, _rx, _) = setup(40, &items([], &[FRAGMENT]), &[]);
    seed_started(&mut w, PLAYER, "Q00634_InSearchOfFragmentsOfDimension", 1);
    for npc_id in [21212, 21216, 21220, 21232, 21235] {
        kill_with(&mut w, npc_id, &[0]);
    }
    assert_eq!(item_count(&w, PLAYER, FRAGMENT), 0);
    for npc_id in [21144, 21156] {
        kill_with(&mut w, npc_id, &[0]);
    }
    assert!(item_count(&w, PLAYER, FRAGMENT) >= 2);
}

#[test]
fn q00628_and_q00629_golden_ram() {
    const Q8: &str = "Q00628_HuntGoldenRam";
    const Q9: &str = "Q00629_CleanUpTheSwampOfScreams";
    let (mut w, mut rx, n) = setup(
        66,
        &items([7248, 7249, 7246, 7247, 7250], &[7251]),
        &[31554, 31553],
    );
    let (kahman, pierce) = (n[0], n[1]);
    talk_page!(w, rx, pierce, Q9, "31553-6.htm");
    talk_page!(w, rx, kahman, Q8, "31554-01.htm");
    event_page!(w, rx, kahman, Q8, "31554-02.htm", "31554-02.htm");
    kill_with(&mut w, 21513, &[0]);
    assert_eq!(
        item_count(&w, PLAYER, 7249),
        0,
        "needle chitin waits for cond 2"
    );
    give(&mut w, 7248, 99);
    kill_with(&mut w, 21508, &[499_999]);
    talk_page!(w, rx, kahman, Q8, "31554-03.htm");
    event_page!(w, rx, kahman, Q8, "31554-03a.htm", "31554-04.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 7246), quest_cond(&w, PLAYER, Q8)),
        (1, Some(2))
    );
    // The recruit badge opens Pierce's quest.
    talk_page!(w, rx, pierce, Q9, "31553-0.htm");
    event_page!(w, rx, pierce, Q9, "31553-1.htm", "31553-1.htm");
    give(&mut w, 7250, 100);
    event_page!(w, rx, pierce, Q9, "31553-3.htm", "31553-3.htm");
    assert_eq!(item_count(&w, PLAYER, 7251), 20);
}

#[test]
fn q00634_fragments_scale_with_the_monster_level() {
    const Q: &str = "Q00634_InSearchOfFragmentsOfDimension";
    let (mut w, mut rx, n) = setup(40, &items([], &[7079]), &[31494]);
    talk_page!(w, rx, n[0], Q, "01.htm");
    event_page!(w, rx, n[0], Q, "02.htm", "02.htm");
    kill_with(&mut w, 21208, &[9]);
    assert_eq!(item_count(&w, PLAYER, 7079), 7, "level 40: 40 * 0.15 + 1.6");
}

#[test]
fn q00635_into_the_rift_and_back() {
    const Q: &str = "Q00635_IntoTheDimensionalRift";
    let (mut w, mut rx, n) = setup(40, &items([], &[7079]), &[31494, 31488]);
    let (gatekeeper, guide) = (n[0], n[1]);
    talk_page!(w, rx, gatekeeper, Q, "3.htm");
    give(&mut w, 7079, 1);
    talk_page!(w, rx, gatekeeper, Q, "4.htm");
    assert_eq!(event(&mut w, &mut rx, Q, "TELEPORT"), None);
    let (x, y, _) = player_xyz(&w);
    assert_eq!((x, y), (-114790, -180576), "the waiting room");
    *w.objects.get_component_mut::<Position>(&PLAYER).unwrap() = Position {
        x: 0,
        y: 0,
        z: 0,
        heading: 0,
    };
    talk_page!(w, rx, guide, Q, "7.htm");
    let (x, y, _) = player_xyz(&w);
    assert_eq!(
        (x, y),
        (-41572, 209731),
        "the Necropolis of Sacrifice, where he came from"
    );
}

#[test]
fn q00635_every_gatekeeper_gets_his_visitors_back() {
    const Q: &str = "Q00635_IntoTheDimensionalRift";
    const NEAR: i64 = 1000;
    for gatekeeper_id in 31494..=31507 {
        let (mut w, mut rx, n) = setup(40, &items([], &[7079]), &[gatekeeper_id, 31488]);
        give(&mut w, 7079, 1);
        talk_page!(w, rx, n[0], Q, "4.htm");
        event(&mut w, &mut rx, Q, "TELEPORT");
        *w.objects.get_component_mut::<Position>(&PLAYER).unwrap() = Position {
            x: 0,
            y: 0,
            z: 0,
            heading: 0,
        };
        talk_page!(w, rx, n[1], Q, "7.htm");
        let (x, y, _) = player_xyz(&w);
        let (gx, gy) = crate::data::dist::spawns()
            .spawns
            .iter()
            .flat_map(|template| &template.groups)
            .flat_map(|group| &group.npcs)
            .find(|npc| npc.npc_id == gatekeeper_id)
            .and_then(|npc| npc.loc.as_ref())
            .map(|loc| (loc.x, loc.y))
            .unwrap();
        let distance_squared = i64::from(x - gx).pow(2) + i64::from(y - gy).pow(2);
        assert!(
            distance_squared < NEAR * NEAR,
            "gatekeeper {gatekeeper_id}: {x}, {y}"
        );
    }
}

#[test]
fn q00636_and_q00637_the_pagan_mark() {
    const Q6: &str = "Q00636_TruthBeyondTheGate";
    const Q7: &str = "Q00637_ThroughOnceMore";
    let (mut w, mut rx, n) = setup(
        73,
        &items([8066], &[8064, 8065, 8067, 8273]),
        &[31329, 32010],
    );
    let (eliyah, flauron) = (n[0], n[1]);
    talk_page!(w, rx, eliyah, Q6, "31329-02.htm");
    event_page!(w, rx, eliyah, Q6, "31329-04.htm", "31329-04.htm");
    talk_page!(w, rx, flauron, Q6, "32010-01.htm");
    // Closing the window does not lose the mark.
    talk_page!(w, rx, flauron, Q6, "32010-01.htm");
    event_page!(w, rx, flauron, Q6, "32010-02.htm", "32010-02.htm");
    assert_eq!(item_count(&w, PLAYER, 8064), 1, "the visitor mark");
    assert!(done(&w, Q6));
    // Stepping on the mark spot fades it.
    w.data.zone_data.insert(crate::data::zone_data::Zone {
        id: 30100,
        name: "Pagans mark".into(),
        kind: crate::data::zone_data::ZoneKind::Script,
        territory: Territory {
            form: crate::data::spawn_data::ZoneForm::Cuboid {
                x1: -16600,
                x2: -16100,
                y1: -37100,
                y2: -36820,
            },
            min_z: -10735,
            max_z: -10720,
        },
        castle_id: 0,
        clan_hall_id: 0,
        town_id: 0,
        effect: None,
        damage: None,
        swamp: None,
        condition: None,
        mother_tree: None,
        no_restart: None,
    });
    *w.objects.get_component_mut::<Position>(&PLAYER).unwrap() = Position {
        x: -16300,
        y: -36900,
        z: -10730,
        heading: 0,
    };
    crate::game_loop::space::zones::revalidate_zone(&mut w, PLAYER, true);
    assert_eq!(
        (item_count(&w, PLAYER, 8064), item_count(&w, PLAYER, 8065)),
        (0, 1)
    );
    // Back to the NPCs.
    *w.objects.get_component_mut::<Position>(&PLAYER).unwrap() = Position {
        x: 0,
        y: 0,
        z: 0,
        heading: 0,
    };
    // The faded mark opens Q637.
    talk_page!(w, rx, flauron, Q7, "32010-01.htm");
    event_page!(w, rx, flauron, Q7, "32010-04.htm", "32010-04.htm");
    give(&mut w, 8066, 9);
    kill_with(&mut w, 21565, &[350]);
    assert_eq!(quest_cond(&w, PLAYER, Q7), Some(2));
    talk_page!(w, rx, flauron, Q7, "32010-06.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 8067), item_count(&w, PLAYER, 8273)),
        (1, 10)
    );
}

#[test]
fn q00639_guardians_of_the_holy_grail() {
    const Q: &str = "Q00639_GuardiansOfTheHolyGrail";
    let (mut w, mut rx, n) = setup(73, &items([8069, 8070, 8071], &[]), &[31350, 32008, 32028]);
    let (dominic, gremory, grail) = (n[0], n[1], n[2]);
    talk_page!(w, rx, dominic, Q, "31350-01.htm");
    event_page!(w, rx, dominic, Q, "31350-04.htm", "31350-04.htm");
    talk_page!(w, rx, gremory, Q, "32008-01.htm");
    event_page!(w, rx, gremory, Q, "32008-05.htm", "32008-05.htm");
    talk_page!(w, rx, grail, Q, "32028-01.htm");
    event_page!(w, rx, grail, Q, "32028-02.htm", "32028-02.htm");
    talk_page!(w, rx, gremory, Q, "32008-08.htm");
    event_page!(w, rx, gremory, Q, "32008-09.htm", "32008-09.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(4));
    kill_with(&mut w, 22122, &[51, 0]);
    let scriptures = item_count(&w, PLAYER, 8069);
    assert!(scriptures >= 1);
    give(&mut w, 8069, 10 - scriptures);
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, dominic, Q, "31350-08.htm", "31350-08.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 16250 + 33940);
}

#[test]
fn q00642_dinn_trades_a_chosen_recipe() {
    const Q: &str = "Q00642_APowerfulPrimevalCreature";
    let (mut w, mut rx, n) = setup(75, &items([8774, 8775], &[8700]), &[32105]);
    talk_page!(w, rx, n[0], Q, "32105-01.htm");
    event_page!(w, rx, n[0], Q, "32105-04.htm", "32105-04.htm");
    kill_with(&mut w, 18344, &[1]);
    assert_eq!(item_count(&w, PLAYER, 8775), 0);
    kill_with(&mut w, 18344, &[0]);
    assert_eq!(
        item_count(&w, PLAYER, 8775),
        1,
        "an egg from the ancient egg"
    );
    give(&mut w, 8774, 150);
    event_page!(w, rx, n[0], Q, "32105-08.htm", "32105-06.htm");
    event_page!(w, rx, n[0], Q, "event_5", "32105-07.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 8700), item_count(&w, PLAYER, 8774)),
        (1, 0)
    );
}

#[test]
fn q00645_every_ghost_drops_one_good_three_times_in_four() {
    const Q: &str = "Q00645_GhostsOfBatur";
    let (mut w, mut rx, n) = setup(23, &items([], &[8089, 1883]), &[32017]);
    talk_page!(w, rx, n[0], Q, "32017-01.htm");
    event_page!(w, rx, n[0], Q, "32017-03.htm", "32017-03.htm");
    give(&mut w, 8089, 178);
    kill_with(&mut w, 22011, &[75]);
    kill_with(&mut w, 22011, &[74]);
    kill_with(&mut w, 22007, &[74]);
    assert_eq!(
        (item_count(&w, PLAYER, 8089), quest_cond(&w, PLAYER, Q)),
        (180, Some(2))
    );
    talk_page!(w, rx, n[0], Q, "32017-05.htm");
    event_page!(w, rx, n[0], Q, "5", "32017-07.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 1883), item_count(&w, PLAYER, 8089)),
        (2, 0)
    );
    assert!(done(&w, Q));
}

#[test]
fn q00643_and_q00644_pay_one_piece_to_one_member() {
    const ELROKI: &str = "Q00643_RiseAndFallOfTheElrokiTribe";
    const ROBBERS: &str = "Q00644_GraveRobberAnnihilation";
    const BONES: i32 = 8776;
    const GOODS: i32 = 8088;
    let (mut w, _rx, _) = setup(75, &items([BONES, GOODS], &[]), &[]);
    let _rx2 = ingame_player(&mut w, 2, 3002, 10, 0, 0);
    make_party(&mut w, &[PLAYER, 3002], LootRule::FindersKeepers);
    for quest in [ELROKI, ROBBERS] {
        seed_started(&mut w, PLAYER, quest, 1);
        seed_started(&mut w, 3002, quest, 1);
    }
    let (killer, other) = (0, 1);
    kill_with(&mut w, 22208, &[other, 74]);
    kill_with(&mut w, 22208, &[killer, 75]);
    assert_eq!(
        (item_count(&w, PLAYER, BONES), item_count(&w, 3002, BONES)),
        (0, 1)
    );
    kill_with(&mut w, 22004, &[other, 49]);
    kill_with(&mut w, 22004, &[killer, 50]);
    assert_eq!(
        (item_count(&w, PLAYER, GOODS), item_count(&w, 3002, GOODS)),
        (0, 1)
    );
}

#[test]
fn q00647_shards_come_in_twos_and_every_party_member_has_a_roll() {
    const Q: &str = "Q00647_InfluxOfMachines";
    const SHARD: i32 = 8100;
    let (mut w, _rx, _) = setup(46, &items([SHARD], &[]), &[]);
    seed_started(&mut w, PLAYER, Q, 1);
    kill_with(&mut w, 22050, &[39]);
    kill_with(&mut w, 22050, &[40]);
    assert_eq!(item_count(&w, PLAYER, SHARD), 2);

    let _rx2 = ingame_player(&mut w, 2, 3002, 10, 0, 0);
    make_party(&mut w, &[PLAYER, 3002], LootRule::FindersKeepers);
    seed_started(&mut w, 3002, Q, 1);
    kill_with(&mut w, 22052, &[20, 19]);
    kill_with(&mut w, 22052, &[19, 19]);
    assert_eq!(
        (item_count(&w, PLAYER, SHARD), item_count(&w, 3002, SHARD)),
        (4, 4)
    );
    give(&mut w, SHARD, 494);
    kill_with(&mut w, 22052, &[0, 20]);
    assert_eq!(
        (quest_cond(&w, PLAYER, Q), quest_cond(&w, 3002, Q)),
        (Some(2), Some(1))
    );
}

#[test]
fn q00648_carving_the_ice() {
    const Q: &str = "Q00648_AnIceMerchantsDream";
    let (mut w, mut rx, n) = setup(53, &items([], &[8077, 8078]), &[32020, 32023]);
    let (rafforty, shelf) = (n[0], n[1]);
    talk_page!(w, rx, rafforty, Q, "32020-03.htm");
    event_page!(w, rx, rafforty, Q, "32020-04.htm", "32020-04.htm");
    give(&mut w, 8077, 3);
    talk_page!(w, rx, shelf, Q, "32023-03.htm");
    // The target is 2 (roll 1). The chisel and the knife give 1 + 0, which fails. The
    // hammer and the knife give 2 + 0, a black crystal.
    w.force_rolls([1]);
    event_page!(w, rx, shelf, Q, "32023-05.htm", "32023-05.htm");
    event_page!(w, rx, shelf, Q, "32023-06-chisel", "32023-06.htm");
    event_page!(w, rx, shelf, Q, "32023-07-knife", "32023-08.htm");
    w.force_rolls([1]);
    event_page!(w, rx, shelf, Q, "32023-05.htm", "32023-05.htm");
    event_page!(w, rx, shelf, Q, "32023-06-hammer", "32023-06.htm");
    event_page!(w, rx, shelf, Q, "32023-07-knife", "32023-07.htm");
    assert_eq!(
        (item_count(&w, PLAYER, 8077), item_count(&w, PLAYER, 8078)),
        (1, 1)
    );
    let adena = adena_of(&w, PLAYER);
    event_page!(w, rx, rafforty, Q, "32020-14.htm", "32020-14.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 300 + 1200);
}

#[test]
fn q00651_ivan_runs_off_on_the_scroll() {
    const Q: &str = "Q00651_RunawayYouth";
    let (mut w, mut rx, n) = setup(26, &items([], &[736]), &[32014, 31989]);
    let (ivan, batidae) = (n[0], n[1]);
    talk_page!(w, rx, ivan, Q, "32014-02.htm");
    event_page!(w, rx, ivan, Q, "32014-04.htm", "32014-04.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(0), "no scroll: not started");
    give(&mut w, 736, 1);
    talk_page!(w, rx, ivan, Q, "32014-02.htm");
    event_page!(w, rx, ivan, Q, "32014-04.htm", "32014-03.htm");
    assert_eq!(item_count(&w, PLAYER, 736), 0);
    // A second helper keeps his scroll.
    let mut rx2 = ingame_player(&mut w, 2, 3002, 10, 0, 0);
    w.objects.get_component_mut::<Player>(&3002).unwrap().level = 26;
    inventory::add_inventory_item(&mut w, 3002, 736, 1).unwrap();
    drain(&mut rx2);
    bypass_from_open_page(&mut w, 2, &format!("npc_{ivan}_Script {Q}"));
    drain(&mut rx2);
    bypass_from_open_page(&mut w, 2, &format!("Script {Q} 32014-04.htm"));
    assert_eq!(
        last_html(&drain(&mut rx2)),
        Some(page(Q, "32014-06.htm", ivan))
    );
    assert_eq!(item_count(&w, 3002, 736), 1);
    assert!(!quest_started(&w, 3002, Q));

    advance_ticks(&mut w, 41);
    let is_there = |w: &mut World| npcs_of(w, 32014).contains(&ivan);
    assert!(!is_there(&mut w), "he is gone");
    let ivans_elsewhere = npcs_of(&mut w, 32014).len();
    advance_ticks(&mut w, 50 * 60 * 10 - 60);
    assert_eq!(
        npcs_of(&mut w, 32014).len(),
        ivans_elsewhere,
        "not back within 50 minutes"
    );
    advance_ticks(&mut w, 20 * 60 * 10 + 120);
    assert_eq!(
        npcs_of(&mut w, 32014).len(),
        ivans_elsewhere + 1,
        "back within 70 minutes"
    );

    let adena = adena_of(&w, PLAYER);
    talk_page!(w, rx, batidae, Q, "31989-01.htm");
    assert_eq!(adena_of(&w, PLAYER) - adena, 2883);
    assert!(done(&w, Q));
}

#[test]
fn q00655_waits_for_clan_hall_sieges() {
    const Q: &str = "Q00655_AGrandPlanForTamingWildBeasts";
    let (mut w, mut rx, n) = setup(60, &[], &[35627]);
    talk_page!(w, rx, n[0], Q, "35627-05.htm");
}

#[test]
fn q00655_ends_when_the_registration_is_over() {
    const Q: &str = "Q00655_AGrandPlanForTamingWildBeasts";
    let (mut w, mut rx, n) = setup(60, &items([8084], &[]), &[35627]);
    seed_started(&mut w, PLAYER, Q, 1);
    talk_page!(w, rx, n[0], Q, "35627-07.htm");
    assert!(done(&w, Q));
}

#[test]
fn q00660_alex_pays_a_bonus_from_45_proofs_on() {
    const Q: &str = "Q00660_AidingTheFloranVillage";
    let (mut w, mut rx, n) = setup(30, &items([8074, 8075, 8076], &[]), &[30291]);
    seed_started(&mut w, PLAYER, Q, 2);
    for (proofs, price) in [(44, 4400), (45, 13_500)] {
        give(&mut w, 8074, proofs);
        let adena = adena_of(&w, PLAYER);
        talk_page!(w, rx, n[0], Q, "30291-04.htm");
        event_page!(w, rx, n[0], Q, "30291-05.htm", "30291-05.htm");
        assert_eq!(adena_of(&w, PLAYER) - adena, price);
    }
}

#[test]
fn q00662_doom_knights_and_antelopes_drop_gems_too() {
    const Q: &str = "Q00662_AGameOfCards";
    const GEM: i32 = 8765;
    let (mut w, _rx, _) = setup(61, &items([GEM], &[]), &[]);
    seed_started(&mut w, PLAYER, Q, 1);
    for npc_id in [20674, 21278, 21526] {
        kill_with(&mut w, npc_id, &[349_999]);
    }
    assert_eq!(item_count(&w, PLAYER, GEM), 3);
}

/// Wilbert's winning five ends the game; the next one starts with an empty hand.
#[test]
fn q00663_a_lost_game_leaves_no_card_behind() {
    const Q: &str = "Q00663_SeductiveWhispers";
    let (mut w, mut rx, _) = setup(50, &items([8766], &[]), &[30846]);
    seed_started(&mut w, PLAYER, Q, 1);
    set_quest_var(&mut w, Q, "state", "6");
    set_quest_var(&mut w, Q, "stateEx", "13");
    w.objects.add_components(&PLAYER, LastFolkNpc(NPC_OID));
    let (moon, five) = (1, 4);
    w.force_rolls([moon, five]);
    event(&mut w, &mut rx, Q, "30846-19.htm");
    let quest = quest_of(&w, PLAYER, Q).unwrap();
    assert_eq!((quest.get_int("state"), quest.get_int("stateEx")), (1, 0));
}

#[test]
fn q00660_proofs_are_taken_eyes_first() {
    const Q: &str = "Q00660_AidingTheFloranVillage";
    let (mut w, mut rx, n) = setup(30, &items([8074, 8075, 8076], &[956]), &[30291]);
    talk_page!(w, rx, n[0], Q, "30291-01.htm");
    event_page!(w, rx, n[0], Q, "30291-02.htm", "30291-02.htm");
    assert_eq!(quest_cond(&w, PLAYER, Q), Some(2));
    give(&mut w, 8074, 60);
    give(&mut w, 8076, 30);
    give(&mut w, 8075, 20);
    w.force_rolls([51]);
    event_page!(w, rx, n[0], Q, "30291-11.htm", "30291-11.htm");
    assert_eq!(
        (
            item_count(&w, PLAYER, 8074),
            item_count(&w, PLAYER, 8076),
            item_count(&w, PLAYER, 8075),
            item_count(&w, PLAYER, 956)
        ),
        (0, 0, 10, 1)
    );
}
