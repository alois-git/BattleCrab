//! CT_0 `ai/others/ClassMaster` (Mr. Cat, the Test Server Helper).

use super::*;

use crate::data::class_master_data::{ClassChangeOption, ClassMasterData};

const CLASS_MASTER: i32 = 31756;
const PLAYER: i32 = 3001;
const CLAN_ID: i32 = 500;
const ADENA: i32 = 57;
const BOOK_OF_GIANTS: i32 = 6622;

const HUMAN_FIGHTER: i32 = 0;
const WARRIOR: i32 = 1;
const GLADIATOR: i32 = 2;
const WIZARD: i32 = 11;
const DUELIST: i32 = 88;

struct Shop {
    world: World,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    rx: UnboundedReceiver<bytes::Bytes>,
    npc: i32,
}

fn option(
    name: &str,
    category: &str,
    required: &[(i32, i64)],
    rewarded: &[(i32, i64)],
) -> ClassChangeOption {
    ClassChangeOption {
        name: name.into(),
        categories: vec![category.into()],
        required_items: required.to_vec(),
        rewarded_items: rewarded.to_vec(),
        ..ClassChangeOption::default()
    }
}

/// BattleCrab's former Classic file: free first and second transfers, one
/// million adena for the third.
fn enabled_config() -> ClassMasterData {
    ClassMasterData {
        enabled: true,
        spawn_class_masters: false,
        show_popup_window: true,
        options: vec![
            option("Free", "FIRST_CLASS_GROUP", &[], &[]),
            option("Free", "SECOND_CLASS_GROUP", &[], &[]),
            option("Pay Adena", "THIRD_CLASS_GROUP", &[(ADENA, 1_000_000)], &[]),
        ],
    }
}

fn shop(config: ClassMasterData, level: i32, class_id: i32) -> Shop {
    let (mut world, _db, _link) = quest_test_world();
    world.data.categories = crate::data::CategoryData::load_from(crate::data::DIST_GAME);
    world.data.class_list =
        crate::data::class_list_data::ClassListData::load_from(crate::data::DIST_GAME);
    world.data.item_data = dist::items_owned();
    world.data.class_master = config;
    let rx = ingame_player(&mut world, 1, PLAYER, 0, 0, 0);
    if let Some(p) = world.objects.get_component_mut::<Player>(&PLAYER) {
        p.level = level;
        p.class_id = class_id;
        p.base_class_id = class_id;
    }
    add_test_npc(&mut world, NPC_OID, CLASS_MASTER, "Folk", 70, 50, 0, 0);
    Shop {
        world,
        _db,
        _link,
        rx,
        npc: NPC_OID,
    }
}

fn page(file: &str, npc_oid: i32) -> String {
    crate::data::htm_cache::read_htm(format!(
        "{}data/scripts/ai/others/ClassMaster/{file}",
        crate::data::DIST_GAME
    ))
    .unwrap_or_else(|| panic!("missing {file}"))
    .replace("%objectId%", &npc_oid.to_string())
}

fn last_html(pkts: &[Vec<u8>]) -> Option<String> {
    pkts.iter().rev().find_map(|p| decode_npc_html(p))
}

fn talk(shop: &mut Shop) -> Option<String> {
    drain(&mut shop.rx);
    handle_action(&mut shop.world, 1, &action_body(shop.npc, 0));
    handle_action(&mut shop.world, 1, &action_body(shop.npc, 0));
    last_html(&drain(&mut shop.rx))
}

/// A button on Mr. Cat's page; every html the click served.
fn click(shop: &mut Shop, event: &str) -> Vec<String> {
    drain(&mut shop.rx);
    handle_request_bypass_to_server(
        &mut shop.world,
        1,
        &bypass_body(&format!("Script ClassMaster {event}")),
    );
    drain(&mut shop.rx)
        .iter()
        .filter_map(|p| decode_npc_html(p))
        .collect()
}

fn tutorial_bypass(shop: &mut Shop, bypass: &str) -> Vec<Vec<u8>> {
    let mut body = PacketWriter::new();
    body.write_string(bypass);
    drain(&mut shop.rx);
    on_packet(
        &mut shop.world,
        1,
        [
            vec![cop::REQUEST_TUTORIAL_PASS_CMD_TO_SERVER],
            body.into_bytes(),
        ]
        .concat(),
    );
    drain(&mut shop.rx)
}

fn tutorial_mark_click(shop: &mut Shop, mark_id: i32) -> Vec<Vec<u8>> {
    let mut body = PacketWriter::new();
    body.write_i32(mark_id);
    drain(&mut shop.rx);
    on_packet(
        &mut shop.world,
        1,
        [vec![cop::REQUEST_TUTORIAL_QUESTION_MARK], body.into_bytes()].concat(),
    );
    drain(&mut shop.rx)
}

fn question_marks(pkts: &[Vec<u8>]) -> Vec<i32> {
    pkts.iter()
        .filter(|p| p[0] == server_packets::opcodes::TUTORIAL_SHOW_QUESTION_MARK)
        .map(|p| i32::from_le_bytes(p[1..5].try_into().unwrap()))
        .collect()
}

fn class_of(shop: &Shop) -> i32 {
    shop.world
        .objects
        .get_component::<Player>(&PLAYER)
        .unwrap()
        .class_id
}

fn is_noble(shop: &Shop) -> bool {
    shop.world
        .objects
        .get_component::<Player>(&PLAYER)
        .unwrap()
        .is_noble
}

fn walk_away(shop: &mut Shop) {
    shop.world
        .objects
        .get_component_mut::<Position>(&PLAYER)
        .unwrap()
        .x = 5000;
}

#[test]
fn the_ct0_config_leaves_him_greeting_only() {
    let mut shop = shop(ClassMasterData::default(), 40, HUMAN_FIGHTER);
    let npc = shop.npc;
    assert_eq!(
        talk(&mut shop),
        Some(page("test_server_helper001.html", npc))
    );
    assert!(click(&mut shop, "firstclass").is_empty());
    assert!(click(&mut shop, "setclass 1").is_empty());
    assert_eq!(class_of(&shop), HUMAN_FIGHTER);
}

#[test]
fn a_fighter_picks_his_first_class() {
    let mut shop = shop(enabled_config(), 20, HUMAN_FIGHTER);
    let npc = shop.npc;
    talk(&mut shop);
    // The NPC page runs the event, then CT_0's bypass listener runs it again
    // without an NPC.
    assert_eq!(
        click(&mut shop, "firstclass"),
        [
            page("test_server_helper026a.html", npc),
            page("test_server_helper026a.html", 0)
        ]
    );
    assert!(
        click(&mut shop, &format!("setclass {WIZARD}")).is_empty(),
        "not his class tree"
    );
    assert!(
        click(&mut shop, &format!("setclass {GLADIATOR}")).is_empty(),
        "the second transfer needs level 40"
    );
    assert_eq!(class_of(&shop), HUMAN_FIGHTER);

    let pages = click(&mut shop, &format!("setclass {WARRIOR}"));
    assert_eq!(
        pages,
        [page("test_server_helper021.html", npc)],
        "the second run finds nothing to change"
    );
    assert_eq!(class_of(&shop), WARRIOR);
    assert_eq!(
        shop.world
            .objects
            .get_component::<Player>(&PLAYER)
            .unwrap()
            .base_class_id,
        WARRIOR
    );
}

#[test]
fn level_40_skips_the_first_transfer() {
    let mut shop = shop(enabled_config(), 40, HUMAN_FIGHTER);
    talk(&mut shop);
    assert_eq!(
        click(&mut shop, "secondclass").last(),
        Some(&page("test_server_helper012.html", 0))
    );
    click(&mut shop, &format!("setclass {GLADIATOR}"));
    assert_eq!(class_of(&shop), GLADIATOR);
}

#[test]
fn the_third_transfer_costs_its_option() {
    let mut shop = shop(enabled_config(), 76, GLADIATOR);
    talk(&mut shop);
    let pages = click(&mut shop, "thirdclass");
    let options = pages.first().expect("the payment page");
    assert!(options.contains("Duelist Class Master"), "{options}");
    assert!(
        options.contains(&format!(
            "bypass -h Script ClassMaster setclass {DUELIST} 2\">Pay Adena:"
        )),
        "{options}"
    );
    assert!(options.contains("1000000</font> Adena"), "{options}");

    click(&mut shop, &format!("setclass {DUELIST} 2"));
    assert_eq!(class_of(&shop), GLADIATOR, "no adena, no change");

    inventory::add_inventory_item(&mut shop.world, PLAYER, ADENA, 1_500_000).unwrap();
    click(&mut shop, &format!("setclass {DUELIST} 2"));
    assert_eq!(class_of(&shop), DUELIST);
    assert_eq!(item_count(&shop.world, PLAYER, ADENA), 500_000);
}

#[test]
fn a_free_option_index_skips_the_payment_as_in_ct0() {
    let mut shop = shop(enabled_config(), 76, GLADIATOR);
    talk(&mut shop);
    click(&mut shop, &format!("setclass {DUELIST} 0"));
    assert_eq!(class_of(&shop), DUELIST);
}

#[test]
fn the_third_class_without_payment_goes_straight_to_the_next_class() {
    let mut config = enabled_config();
    config.options[2] = option("Giants", "THIRD_CLASS_GROUP", &[], &[(BOOK_OF_GIANTS, 1)]);
    let mut shop = shop(config, 76, GLADIATOR);
    let npc = shop.npc;
    talk(&mut shop);
    let pages = click(&mut shop, "thirdclass");
    assert_eq!(
        pages,
        [
            page("test_server_helper021.html", npc),
            page("test_server_helper011.html", 0)
        ]
    );
    assert_eq!(class_of(&shop), DUELIST);
    assert_eq!(item_count(&shop.world, PLAYER, BOOK_OF_GIANTS), 1);
}

#[test]
fn noblesse_from_level_75_and_the_second_run_says_already() {
    let mut shop = shop(enabled_config(), 74, WARRIOR);
    let npc = shop.npc;
    talk(&mut shop);
    assert_eq!(
        click(&mut shop, "setnoble").first(),
        Some(&page("test_server_helper025a.html", npc))
    );
    assert!(!is_noble(&shop));
    shop.world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .level = 75;
    assert_eq!(
        click(&mut shop, "setnoble"),
        [
            page("test_server_helper025.html", npc),
            page("test_server_helper025b.html", 0)
        ]
    );
    assert!(is_noble(&shop));
}

#[test]
fn a_clan_leader_gains_two_levels_per_click_as_in_ct0() {
    let mut shop = shop(enabled_config(), 40, WARRIOR);
    let npc = shop.npc;
    talk(&mut shop);
    assert_eq!(
        click(&mut shop, "clanlevel").first(),
        Some(&page("pl014.html", npc))
    );
    shop.world.clans.insert(
        CLAN_ID,
        Clan {
            id: CLAN_ID,
            name: "Cats".into(),
            leader_id: PLAYER,
            level: 1,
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
            blood_alliance_count: 0
        },
    );
    if let Some(p) = shop.world.objects.get_component_mut::<Player>(&PLAYER) {
        p.clan_id = CLAN_ID;
        p.clan_leader = true;
    }
    assert_eq!(
        click(&mut shop, "clanlevel").first(),
        Some(&page("test_server_helper022.html", npc))
    );
    click(&mut shop, "clanlevelup");
    assert_eq!(shop.world.clans[&CLAN_ID].level, 3);
    shop.world.clans.get_mut(&CLAN_ID).unwrap().level = 7;
    assert_eq!(
        click(&mut shop, "clanlevelup"),
        [
            page("test_server_helper022c.html", npc),
            page("test_server_helper022a.html", 0)
        ]
    );
    assert_eq!(shop.world.clans[&CLAN_ID].level, 8);
}

#[test]
fn learn_skills_teaches_the_whole_tree_of_the_level() {
    let mut shop = shop(enabled_config(), 40, WARRIOR);
    talk(&mut shop);
    let expected = shop.world.data.skill_trees.all_available_skills(
        WARRIOR,
        40,
        &Default::default(),
        true,
        true,
    );
    assert!(click(&mut shop, "learnskills").is_empty());
    let book = shop
        .world
        .objects
        .get_component::<SkillBook>(&PLAYER)
        .unwrap();
    for (skill_id, skill_level) in expected {
        assert!(
            book.0
                .get(&skill_id)
                .is_some_and(|&known| known >= skill_level),
            "skill {skill_id}"
        );
    }
}

#[test]
fn the_question_mark_offers_the_transfer_anywhere() {
    let mut shop = shop(enabled_config(), 19, HUMAN_FIGHTER);
    walk_away(&mut shop);
    drain(&mut shop.rx);
    crate::game_loop::death::set_level(&mut shop.world, PLAYER, 20);
    assert_eq!(question_marks(&drain(&mut shop.rx)), [1001]);

    let pkts = tutorial_mark_click(&mut shop, 1001);
    assert_eq!(
        last_html(&pkts),
        Some(page("test_server_helper026a.html", 0))
    );

    let pkts = tutorial_bypass(&mut shop, &format!("Script ClassMaster setclass {WARRIOR}"));
    assert!(
        pkts.iter()
            .any(|p| p[0] == server_packets::opcodes::TUTORIAL_CLOSE_HTML)
    );
    assert_eq!(
        last_html(&pkts),
        Some(page("test_server_helper021.html", 0))
    );
    assert_eq!(class_of(&shop), WARRIOR);
}

#[test]
fn no_question_mark_without_the_popup_switch() {
    let mut config = enabled_config();
    config.show_popup_window = false;
    let mut shop = shop(config, 19, HUMAN_FIGHTER);
    drain(&mut shop.rx);
    crate::game_loop::death::set_level(&mut shop.world, PLAYER, 20);
    assert!(question_marks(&drain(&mut shop.rx)).is_empty());
    assert!(last_html(&tutorial_mark_click(&mut shop, 1001)).is_none());
}

#[test]
fn the_spawn_switch_places_sixteen_masters() {
    let mut config = enabled_config();
    config.spawn_class_masters = true;
    let mut shop = shop(config, 1, HUMAN_FIGHTER);
    let before = npcs_of(&mut shop.world, CLASS_MASTER).len();
    crate::game_loop::quests::notify_load(&mut shop.world);
    assert_eq!(npcs_of(&mut shop.world, CLASS_MASTER).len(), before + 16);
}
