//! CT_0 `ai/others/ManorManager`: the Manor Managers' chat window.

use super::*;

const PLAYER: i32 = 3001;
const GLUDIO_MANOR_MANAGER: i32 = 35103;
const GLUDIO_CASTLE: i32 = 1;
const CLAN_ID: i32 = 500;

struct Market {
    world: World,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    rx: UnboundedReceiver<bytes::Bytes>,
}

fn market() -> Market {
    let (mut world, _db, _link) = quest_test_world();
    world.cfg.general.allow_manor = true;
    let mut template = crate::data::npc_data::default_template(GLUDIO_MANOR_MANAGER);
    template.type_name = "Merchant".into();
    template
        .ai_params
        .insert("manor_id".into(), GLUDIO_CASTLE.to_string());
    world.data.npc_data.insert_for_test(template);
    let rx = ingame_player(&mut world, 1, PLAYER, 0, 0, 0);
    add_test_npc(
        &mut world,
        NPC_OID,
        GLUDIO_MANOR_MANAGER,
        "Merchant",
        70,
        50,
        0,
        0,
    );
    Market {
        world,
        _db,
        _link,
        rx,
    }
}

fn page(file: &str) -> String {
    crate::data::htm_cache::read_htm(format!(
        "{}data/scripts/ai/others/ManorManager/{file}",
        crate::data::DIST_GAME
    ))
    .unwrap_or_else(|| panic!("missing {file}"))
    .replace("%objectId%", &NPC_OID.to_string())
}

fn talk(market: &mut Market) -> Option<String> {
    drain(&mut market.rx);
    handle_action(&mut market.world, 1, &action_body(NPC_OID, 0));
    handle_action(&mut market.world, 1, &action_body(NPC_OID, 0));
    served_html(&mut market.rx)
}

fn lead_the_castle_clan(market: &mut Market) {
    let mut clan = test_clan(CLAN_ID, PLAYER);
    clan.castle_id = GLUDIO_CASTLE;
    market.world.clans.insert(CLAN_ID, clan);
    if let Some(p) = market.world.objects.get_component_mut::<Player>(&PLAYER) {
        p.clan_id = CLAN_ID;
        p.clan_leader = true;
    }
}

#[test]
fn the_manager_greets_and_explains() {
    let mut market = market();
    assert_eq!(talk(&mut market), Some(page("manager.htm")));
    drain(&mut market.rx);
    handle_request_bypass_to_server(
        &mut market.world,
        1,
        &bypass_body("Script ManorManager manager-help-02.htm"),
    );
    assert_eq!(
        served_html(&mut market.rx),
        Some(page("manager-help-02.htm"))
    );
    handle_request_bypass_to_server(
        &mut market.world,
        1,
        &bypass_body("Script ManorManager manager-lord.htm"),
    );
    assert_eq!(served_html(&mut market.rx), None);
}

#[test]
fn the_lord_of_the_castle_gets_his_own_page_but_not_a_gm() {
    let mut market = market();
    lead_the_castle_clan(&mut market);
    assert_eq!(talk(&mut market), Some(page("manager-lord.htm")));
    market.world.data.admin = crate::data::AdminData::load_from(crate::data::DIST_GAME);
    market
        .world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .access_level = 100;
    assert_eq!(talk(&mut market), Some(page("manager.htm")));
}

#[test]
fn without_the_manor_he_has_nothing_to_say() {
    let mut market = market();
    market.world.cfg.general.allow_manor = false;
    let npc_default = crate::data::htm_cache::read_htm(format!(
        "{}data/html/npcdefault.htm",
        crate::data::DIST_GAME
    ))
    .unwrap()
    .replace("%objectId%", &NPC_OID.to_string());
    assert_eq!(talk(&mut market), Some(npc_default));
}
