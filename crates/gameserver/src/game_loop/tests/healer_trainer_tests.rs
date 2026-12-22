//! CT_0 `ai/others/HealerTrainer`.

use super::*;

const PLAYER: i32 = 3001;
const ZIGAUNT: i32 = 30022;
const ADENA: i32 = 57;
const BISHOP: i32 = 16;
const CARDINAL: i32 = 97;
const WARRIOR: i32 = 1;

struct Chapel {
    world: World,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    rx: UnboundedReceiver<bytes::Bytes>,
}

fn chapel(level: i32, class_id: i32) -> Chapel {
    let (mut world, _db, _link) = quest_test_world();
    world.data.item_data = dist::items_owned();
    world.data.skill_learn.insert_for_test(ZIGAUNT, &[BISHOP]);
    let rx = ingame_player(&mut world, 1, PLAYER, 0, 0, 0);
    if let Some(p) = world.objects.get_component_mut::<Player>(&PLAYER) {
        p.level = level;
        p.class_id = class_id;
        p.base_class_id = class_id;
    }
    add_test_npc(&mut world, NPC_OID, ZIGAUNT, "Folk", 70, 50, 0, 0);
    let mut chapel = Chapel {
        world,
        _db,
        _link,
        rx,
    };
    handle_action(&mut chapel.world, 1, &action_body(NPC_OID, 0));
    handle_action(&mut chapel.world, 1, &action_body(NPC_OID, 0));
    chapel
}

fn page(file: &str) -> String {
    crate::data::htm_cache::read_htm(format!(
        "{}data/scripts/ai/others/HealerTrainer/{file}",
        crate::data::DIST_GAME
    ))
    .unwrap_or_else(|| panic!("missing {file}"))
    .replace("%objectId%", &NPC_OID.to_string())
}

fn click(chapel: &mut Chapel, event: &str) -> Vec<Vec<u8>> {
    drain(&mut chapel.rx);
    handle_request_bypass_to_server(
        &mut chapel.world,
        1,
        &bypass_body(&format!("Script HealerTrainer {event}")),
    );
    drain(&mut chapel.rx)
}

fn html_of(pkts: &[Vec<u8>]) -> Option<String> {
    pkts.iter().rev().find_map(|p| decode_npc_html(p))
}

#[test]
fn the_priest_greets_with_his_own_page() {
    let mut chapel = chapel(40, BISHOP);
    drain(&mut chapel.rx);
    handle_action(&mut chapel.world, 1, &action_body(NPC_OID, 0));
    assert_eq!(served_html(&mut chapel.rx), Some(page("30022.html")));
    assert_eq!(
        html_of(&click(&mut chapel, "SkillTransfer")),
        Some(page("main.html"))
    );
    assert_eq!(
        html_of(&click(&mut chapel, "30032-1.html")),
        Some(page("30032-1.html"))
    );
    assert_eq!(
        html_of(&click(&mut chapel, "30022.html")),
        None,
        "not one of his pages"
    );
}

#[test]
fn there_is_never_a_transfer_skill_to_learn() {
    let mut chapel = chapel(40, WARRIOR);
    assert_eq!(
        html_of(&click(&mut chapel, "SkillTransferLearn")),
        Some(page("30022-noteach.html"))
    );
    chapel
        .world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .class_id = BISHOP;
    assert_eq!(
        html_of(&click(&mut chapel, "SkillTransferLearn")),
        Some(page("learn-lowlevel.html"))
    );
    if let Some(p) = chapel.world.objects.get_component_mut::<Player>(&PLAYER) {
        p.class_id = CARDINAL;
        p.level = 76;
    }
    let pkts = click(&mut chapel, "SkillTransferLearn");
    assert_eq!(html_of(&pkts), None);
    assert!(has_system_message(
        &pkts,
        server_packets::sm_ids::THERE_ARE_NO_OTHER_SKILLS_TO_LEARN
    ));
}

#[test]
fn the_cleansing_asks_ten_million_adena_then_finds_nothing() {
    let mut chapel = chapel(76, BISHOP);
    assert_eq!(
        html_of(&click(&mut chapel, "SkillTransferCleanse")),
        Some(page("cleanse-no.html")),
        "not a third class"
    );
    chapel
        .world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .class_id = CARDINAL;
    let pkts = click(&mut chapel, "SkillTransferCleanse");
    assert_eq!(html_of(&pkts), None);
    assert!(
        pkts.iter()
            .filter_map(|p| system_message_text(p))
            .any(|text| text.contains("not enough Adena")),
        "the adena message"
    );
    inventory::add_inventory_item(&mut chapel.world, PLAYER, ADENA, 10_000_000).unwrap();
    assert_eq!(
        html_of(&click(&mut chapel, "SkillTransferCleanse")),
        Some(page("cleanse-no_skills.html"))
    );
    assert_eq!(
        item_count(&chapel.world, PLAYER, ADENA),
        10_000_000,
        "nothing is taken"
    );
}
