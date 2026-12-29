//! Tests of the radar marker of the Newbie Guides. The tests of the tutorial are in
//! `ct0_q222_q263.rs` and `ct0_q999.rs`.

use super::*;

/// Adds the Newbie Guide of Talking Island (30598), who is Human.
fn add_newbie_guide(world: &mut World) {
    let mut t = crate::data::npc_data::default_template(30598);
    t.type_name = "Folk".into();
    t.name = "Newbie Guide".into();
    t.race = Some(0); // HUMAN
    world.data.npc_data.insert_for_test(t);
    add_test_npc(world, NPC_OID, 30598, "Folk", 70, 0, 0, 0);
}

/// `NpcLocationInfo`: the bare bypass opens the profession list, a page name
/// navigates, and a whitelisted npc id drops a radar marker on its spawn.
#[test]
fn npc_location_info_marks_the_requested_npc_on_the_radar() {
    let (mut world, ..) = quest_test_world();
    add_newbie_guide(&mut world);
    // Gatekeeper Roxxy, one of the NPCs the tutorial may point to.
    add_test_npc(
        &mut world,
        NPC_OID + 1,
        30006,
        "Teleporter",
        70,
        500,
        600,
        700,
    );
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    world.objects.add_components(&3001, LastFolkNpc(NPC_OID));
    drain(&mut rx);

    bypass_from_open_page(&mut world, 1, "Quest NpcLocationInfo");
    let html = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("profession list");
    assert!(html.contains("Teleporter"), "30598.htm: {html}");

    bypass_from_open_page(&mut world, 1, "Quest NpcLocationInfo 30598-1.htm");
    let html = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("teleporter page");
    assert!(html.contains("Gatekeeper Roxxy"), "30598-1.htm: {html}");

    bypass_from_open_page(&mut world, 1, "Quest NpcLocationInfo 30006");
    let pkts = drain(&mut rx);
    let html = pkts
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("MoveToLoc page");
    assert!(
        html.contains("direction of the arrow"),
        "MoveToLoc.htm: {html}"
    );
    // The first packet removes a marker that is already at this place, and the second shows
    // the new one.
    let legs = radar_markers(&pkts);
    assert_eq!(legs.len(), 2, "addMarker sends two RadarControl packets");
    assert_eq!(legs[0], (2, 2, 500, 600, 700), "clear leg, at the spawn");
    assert_eq!(legs[1], (0, 1, 500, 600, 700), "show leg, at the spawn");

    // Nothing is sent for an NPC that is not on the list.
    bypass_from_open_page(&mut world, 1, "Quest NpcLocationInfo 99999");
    assert!(drain(&mut rx).is_empty(), "no window for an unlisted npc");
}
