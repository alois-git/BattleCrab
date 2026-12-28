//! `Npc.onBypassFeedback` verb routing.
//!
//! Java resolves an NPC bypass through `BypassHandler.getHandler`, which
//! lower-cases both the registry keys and the incoming command — so every
//! `bypasshandlers/` verb is case-insensitive, and this dist relies on it:
//! Giran's luxury shop (Galladucci 30097 / Alexandria 30098, plus five more
//! merchant htmls) spells the verb `Multisell`, while the rest of the dist
//! writes `multisell`.
//!
//! The same handler set includes `Link`, which the dist reaches in *both*
//! forms — bare (`Link <page>`, the support-magic pages) and NPC-scoped
//! (`npc_<id>_Link <page>`, the fisherman manuals, warehouse and pet-manager
//! info pages, craft and skill-enchant help: 73 files).

use super::*;
use crate::data::multisell_data::MultisellData;

const DIST: &str = crate::data::DIST_GAME;

/// Galladucci — the Giran luxury shop's weapon trader. `merchant/30097.htm`:
/// `bypass -h npc_%objectId%_multisell 300974001`.
const GALLADUCCI_ID: i32 = 30097;
/// Alexandria, his wife — the armor half of the same shop, two lists.
const ALEXANDRIA_ID: i32 = 30098;
/// Any fisherman: a plain folk NPC to anchor the `Link` windows on.
const FISHERMAN_ID: i32 = 30845;

const NPC_OID: i32 = 5101;
const PLAYER_OID: i32 = 3101;

/// The real item catalog and multisell lists — the lists are the thing under
/// test's payload, so a synthetic pair would prove nothing about the dist.
fn shop_world(npc_id: i32) -> (World, db::CmdRx, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, db_rx, _link_rx) = quest_test_world();
    world.data.item_data = dist::items_owned();
    world.data.multisells = MultisellData::load_from(DIST, &world.data.item_data, true, true);
    add_test_npc(&mut world, NPC_OID, npc_id, "Merchant", 70, 100, 0, 0);
    let mut rx = ingame_player(&mut world, 1, PLAYER_OID, 0, 0, 0);
    drain(&mut rx);
    (world, db_rx, rx)
}

/// `MultiSellList`'s list id: CT_0 writes it straight after the opcode.
fn multisell_list_id(pkt: &[u8]) -> i32 {
    i32::from_le_bytes(pkt[1..5].try_into().unwrap())
}

fn opened_list(pkts: &[Vec<u8>]) -> Option<i32> {
    pkts.iter()
        .find(|p| p[0] == server_packets::opcodes::MULTI_SELL_LIST)
        .map(|p| multisell_list_id(p))
}

// ---------------------------------------------------------------------------
// The reported bug: the Giran luxury shop's buttons did nothing
// ---------------------------------------------------------------------------

/// Every button on the two luxury-shop htmls, verbatim as the client sends it.
#[test]
fn the_giran_luxury_shop_buttons_open_their_exchange_windows() {
    for (npc_id, command, expected) in [
        // CT_0's list ids (dist/game/data/html/merchant/30097.htm, 30098.htm;
        // multisell/300974001.xml, 300984001.xml, 300984002.xml).
        (GALLADUCCI_ID, "multisell 300974001", 300974001),
        (ALEXANDRIA_ID, "multisell 300984001", 300984001),
        (ALEXANDRIA_ID, "multisell 300984002", 300984002),
    ] {
        let (mut world, _db_rx, mut rx) = shop_world(npc_id);
        bypass_from_open_page(&mut world, 1, &format!("npc_{NPC_OID}_{command}"));
        assert_eq!(
            opened_list(&drain(&mut rx)),
            Some(expected),
            "npc {npc_id}: [{command}] should open the exchange window"
        );
    }
}

/// `BypassHandler` is a lower-cased map lookup, so the spelling in the html is
/// free. Both dist spellings must land, and so must anything in between.
#[test]
fn a_registered_handler_verb_routes_whatever_its_casing() {
    for spelling in ["multisell", "Multisell", "MULTISELL", "MuLtIsElL"] {
        let (mut world, _db_rx, mut rx) = shop_world(GALLADUCCI_ID);
        bypass_from_open_page(&mut world, 1, &format!("npc_{NPC_OID}_{spelling} 300974001"));
        assert_eq!(
            opened_list(&drain(&mut rx)),
            Some(300974001),
            "[{spelling}] is the same handler as `multisell`"
        );
    }
}

/// A verb an NPC class answers itself (`Teleporter.onBypassFeedback`) is not
/// in that map, so its case matters.
#[test]
fn an_npc_instance_verb_stays_case_sensitive() {
    let (mut world, mut rx) = teleporter_world(10_000);
    let gatekeeper = super::NPC_OID;
    let mut html_count = |world: &mut World, verb: &str| {
        bypass_from_open_page(world, 1, &format!("npc_{gatekeeper}_{verb}"));
        drain(&mut rx)
            .iter()
            .filter(|p| p[0] == server_packets::opcodes::NPC_HTML_MESSAGE)
            .count()
    };
    assert_eq!(html_count(&mut world, "showTeleports"), 1);
    assert_eq!(html_count(&mut world, "ShowTeleports"), 0);
}

// ---------------------------------------------------------------------------
// `Link` in its NPC-scoped form
// ---------------------------------------------------------------------------

/// The private-warehouse page's own buttons. (CT_0 ships no fisherman
/// manual; `warehouse/privatewh.htm` is on both the port's whitelist and CT_0's
/// `handlers/bypass/npc/Link.java` VALID_LINKS.) Java routes `npc_<id>_Link` and
/// bare `Link` to the same `bypasshandlers/Link`, and the window belongs to
/// the NPC that was clicked (`%objectId%` must be substituted or the page's
/// own buttons come back inert).
#[test]
fn an_npc_scoped_link_serves_the_whitelisted_page() {
    let (mut world, _db_rx, mut rx) = shop_world(FISHERMAN_ID);
    bypass_from_open_page(&mut world, 1, &format!("npc_{NPC_OID}_Link warehouse/privatewh.htm"));
    let html = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("the link page is sent");
    assert!(
        html.contains("Deposit an item in the Private Warehouse"),
        "served the requested page, got: {html}"
    );
    assert!(
        html.contains(&format!("npc_{NPC_OID}_DepositP")),
        "the page's %objectId% is substituted with the clicked NPC, got: {html}"
    );
}

/// `Link.java` answers a page outside its whitelist with an empty html — the
/// window opens blank rather than serving an arbitrary file.
#[test]
fn an_npc_scoped_link_refuses_a_page_outside_the_whitelist() {
    let (mut world, _db_rx, mut rx) = shop_world(FISHERMAN_ID);
    bypass_from_open_page(&mut world, 1, &format!("npc_{NPC_OID}_Link merchant/30097.htm"));
    let html = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("a window is still sent");
    assert!(html.is_empty(), "off-whitelist page is not served: {html}");
}

// ---------------------------------------------------------------------------
// `player_help` and `TerritoryStatus` (measured-gaps rows 7 and 8)
// ---------------------------------------------------------------------------

/// The text a `NpcHtmlMessage` carries: opcode, object id, then the string.
fn html_body(pkt: &[u8]) -> String {
    let mut r = commons::network::PacketReader::new(&pkt[1..]);
    let _object_id = r.read_i32().unwrap();
    r.read_string().unwrap()
}

fn html_packet(pkts: &[Vec<u8>]) -> Option<String> {
    pkts.iter()
        .find(|p| p[0] == server_packets::opcodes::NPC_HTML_MESSAGE)
        .map(|p| html_body(p))
}

/// `bypasshandlers/PlayerHelp` — the help book's pages link to each other
/// through this bypass, and 92 files under `data/html/help/` use it. It was
/// unhandled, so every "Next Page" button in the book was dead.
#[test]
fn player_help_opens_a_help_page() {
    let (mut world, _db_rx, mut rx) = shop_world(FISHERMAN_ID);
    world.data.root = DIST.to_string();
    drain(&mut rx);

    bypass_from_open_page(&mut world, 1, "player_help 7100.htm");

    let html = html_packet(&drain(&mut rx)).expect("the page opens");
    assert!(!html.is_empty(), "and carries the file's text");
}

/// The `#<itemId>` suffix — Java turns it into `NpcHtmlMessage(0, itemId)`, an
/// item-bound dialog the client keeps open when a button inside is pressed.
/// That is what lets the book page through its own links.
#[test]
fn player_help_marks_the_dialog_item_bound() {
    let (mut world, _db_rx, mut rx) = shop_world(FISHERMAN_ID);
    world.data.root = DIST.to_string();
    drain(&mut rx);

    bypass_from_open_page(&mut world, 1, "player_help classchange/7096-2.htm#7096");

    let pkt = drain(&mut rx)
        .into_iter()
        .find(|p| p[0] == server_packets::opcodes::NPC_HTML_MESSAGE)
        .expect("the page opens");
    // …objectId, html string, then the item id.
    let mut r = commons::network::PacketReader::new(&pkt[1..]);
    let _object_id = r.read_i32().unwrap();
    let _html = r.read_string().unwrap();
    assert_eq!(
        r.read_i32().unwrap(),
        7096,
        "bound to the book that opened it"
    );
}

/// Java's traversal guard: a path with `..` is refused outright.
#[test]
fn player_help_refuses_a_traversal_path() {
    let (mut world, _db_rx, mut rx) = shop_world(FISHERMAN_ID);
    world.data.root = DIST.to_string();
    drain(&mut rx);

    bypass_from_open_page(&mut world, 1, "player_help ../../config/Server.ini");

    assert!(
        html_packet(&drain(&mut rx)).is_none(),
        "nothing is served for a traversal attempt"
    );
}

/// `bypasshandlers/TerritoryStatus` — the "local lord and tax rate" button that
/// 254 of the dist's folk htmls carry. Unowned castle → the no-clan page.
#[test]
fn territory_status_answers_for_an_unowned_castle() {
    let (mut world, _db_rx, mut rx) = shop_world(FISHERMAN_ID);
    world.data.root = DIST.to_string();
    world.data.zone_data = crate::data::zone_data::ZoneData::load_from(DIST);
    drain(&mut rx);

    bypass_from_open_page(&mut world, 1, &format!("npc_{NPC_OID}_TerritoryStatus"));

    let html = html_packet(&drain(&mut rx)).expect("the page opens");
    // `territorynoclan.htm` — Java's other branch, and it words itself
    // differently from the owned page (CT_0 wording:
    // dist/game/data/html/territorynoclan.htm).
    assert!(
        html.contains("Currently, this area is not ruled by any clan."),
        "the no-clan page, got: {html}"
    );
    // A literal `%` survives in the owned page's "Tax Rate : N %", so the
    // check names the placeholders rather than banning the character.
    for token in ["%castlename%", "%territory%", "%objectId%"] {
        assert!(!html.contains(token), "{token} is still unfilled: {html}");
    }
}

/// With an owner, the page names the clan and its leader, and fills the tax
/// rate and kingdom in.
#[test]
fn territory_status_names_the_lord_of_an_owned_castle() {
    let (mut world, _db_rx, mut rx) = shop_world(FISHERMAN_ID);
    world.data.root = DIST.to_string();
    world.data.zone_data = crate::data::zone_data::ZoneData::load_from(DIST);
    // The NPC sits at (0,0,0); `findNearestCastle` picks whichever that is.
    let castle_id = world.data.zone_data.nearest_castle_at(0, 0, 0).unwrap();
    world.castles = vec![castle_row(castle_id, "Giran")];
    let mut clan = Clan {
        id: 900,
        name: "Holders".into(),
        leader_id: 4242,
        level: 5,
        reputation_score: 0,
        castle_id,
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
    };
    clan.members.push(model::clan::ClanMember {
        level: 80,
        power_grade: 1,
        ..clan_member(4242, "Lordy")
    });
    world.clans.insert(900, clan);
    drain(&mut rx);

    bypass_from_open_page(&mut world, 1, &format!("npc_{NPC_OID}_TerritoryStatus"));

    let html = html_packet(&drain(&mut rx)).expect("the page opens");
    assert!(html.contains("Lordy"), "the lord is named: {html}");
    assert!(html.contains("Holders"), "and their clan: {html}");
    assert!(html.contains("Giran"), "and the castle: {html}");
    for token in [
        "%castlename%",
        "%clanname%",
        "%clanleadername%",
        "%taxpercent%",
        "%territory%",
        "%objectId%",
    ] {
        assert!(!html.contains(token), "{token} is still unfilled: {html}");
    }
}

#[test]
fn the_adventurer_guildsman_opens_the_quest_list() {
    for (npc_type, opens_the_list) in [("Adventurer", true), ("Merchant", false)] {
        let (mut world, _db_rx, mut rx) = shop_world(GALLADUCCI_ID);
        let mut template = crate::data::npc_data::default_template(GALLADUCCI_ID);
        template.type_name = npc_type.into();
        world.data.npc_data.insert_for_test(template);
        bypass_from_open_page(&mut world, 1, &format!("npc_{NPC_OID}_questlist"));
        let is_open = drain(&mut rx)
            .iter()
            .any(|p| is_ex(p, server_packets::opcodes::EX_QUEST_INFO));
        assert_eq!(is_open, opens_the_list, "{npc_type}");
    }
}

/// The merchant's page follows the player's level, and its link opens the shop.
#[test]
fn the_shadow_weapon_button_leads_to_the_shop_of_the_players_level() {
    const GRAHAM: i32 = 30084;
    for (level, expected_list) in [
        (39, None),
        (40, Some(319463001)),
        (45, Some(319463001)),
        (46, Some(319463002)),
        (51, Some(319463002)),
        (52, Some(319463003)),
    ] {
        let (mut world, _db_rx, mut rx) = shop_world(GRAHAM);
        set_level(&mut world, PLAYER_OID, level);
        drain(&mut rx);
        bypass_from_open_page(&mut world, 1, &format!("npc_{NPC_OID}_BuyShadowItem"));
        let page = drain(&mut rx)
            .iter()
            .find_map(|p| decode_npc_html(p))
            .expect("a page");
        let link = page
            .split("bypass -h ")
            .nth(1)
            .and_then(|rest| rest.split('"').next());
        assert_eq!(link.is_some(), expected_list.is_some(), "level {level}");
        if let Some(link) = link {
            let mut body = PacketWriter::new();
            body.write_string(link);
            let packet = [vec![cop::REQUEST_BYPASS_TO_SERVER], body.into_bytes()].concat();
            on_packet(&mut world, 1, packet);
        }
        assert_eq!(opened_list(&drain(&mut rx)), expected_list, "level {level}");
    }
}
