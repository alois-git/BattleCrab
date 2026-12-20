//! The NPC radar the newbie guide points at (the CT_0 Q255 tutorial's tests
//! are in `ct0_q222_q263.rs`, Q999 and the guide's own scripts in
//! `ct0_q999.rs`).

use super::*;

/// Register a Newbie Guide (30598, Talking Island / Human) as a live NPC,
/// with the `<race>HUMAN</race>` its dist template declares.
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
    // Gatekeeper Roxxy — a whitelisted target, spawned so the lookup lands.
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

    handle_request_bypass_to_server(&mut world, 1, &bypass_body("Quest NpcLocationInfo"));
    let html = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("profession list");
    assert!(html.contains("Teleporter"), "30598.htm: {html}");

    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body("Quest NpcLocationInfo 30598-1.htm"),
    );
    let html = drain(&mut rx)
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("teleporter page");
    assert!(html.contains("Gatekeeper Roxxy"), "30598-1.htm: {html}");

    handle_request_bypass_to_server(&mut world, 1, &bypass_body("Quest NpcLocationInfo 30006"));
    let pkts = drain(&mut rx);
    let html = pkts
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("MoveToLoc page");
    assert!(
        html.contains("direction of the arrow"),
        "MoveToLoc.htm: {html}"
    );
    // `Radar.addMarker` sends a *pair*: `RadarControl(2, 2, …)` clears whatever
    // marker already stands at the spot, then `(0, 1, …)` shows the new one.
    // This assertion used to be a bare "some RadarControl arrived", which is
    // why it kept passing while `add_radar` sent only the second leg — the
    // community-board path sent both and the quest path did not. Assert the
    // shape, not its presence.
    let legs = radar_markers(&pkts);
    assert_eq!(legs.len(), 2, "addMarker sends two RadarControl packets");
    assert_eq!(legs[0], (2, 2, 500, 600, 700), "clear leg, at the spawn");
    assert_eq!(legs[1], (0, 1, 500, 600, 700), "show leg, at the spawn");

    // Off-whitelist id: Java returns null, so nothing is sent.
    handle_request_bypass_to_server(&mut world, 1, &bypass_body("Quest NpcLocationInfo 99999"));
    assert!(drain(&mut rx).is_empty(), "no window for an unlisted npc");
}
