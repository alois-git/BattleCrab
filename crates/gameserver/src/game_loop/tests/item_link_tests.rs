//! Shift-clicked chat item links: `Say2.parseAndPublishItem`. (CT_0 has no
//! `RequestExRqItemLink` / `ExRpItemLink` pair; only the publish side exists.)

use super::*;
use crate::game_loop::character::inventory;

const LINKED_ITEM: i32 = 9101;

/// The markup the client wraps around a shift-clicked item: `\x08` … `\x08`,
/// with the inventory object id in the `ID=` field.
fn item_link(object_id: i32, title: &str) -> String {
    format!("\u{8}\tType=1\tID={object_id}\tColor=0\tUnderline=0\tTitle={title}\u{8}")
}

fn link_world() -> (
    World,
    db::CmdTx,
    db::CmdRx,
    UnboundedReceiver<LoginLinkCommand>,
) {
    let (mut world, db_tx, db_rx, link_rx) = test_world();
    world.id_pool = 0x2000_0000..0x2000_1000; // object ids for the granted items
    world
        .data
        .item_data
        .insert_for_test(crate::data::item_data::template::ItemTemplate {
            item_id: LINKED_ITEM,
            name: "Squire's Sword".into(),
            kind: crate::data::item_data::kinds::ItemKind::Weapon,
            type2: 0,
            body_part: 0x0080, // R-hand
            is_stackable: false,
            is_infinite: false,
            is_sellable: true,
            price: 100,
            ..Default::default()
        });
    (world, db_tx, db_rx, link_rx)
}

fn say(world: &mut World, client_id: u32, text: &str) {
    on_packet(
        world,
        client_id,
        [vec![cop::SAY2], say2_body(text, 0, None)].concat(),
    );
}

/// A shift-clicks an item into general chat: B hears the line and the item is
/// published by its owner.
#[test]
fn a_shift_clicked_item_is_published_by_its_owner() {
    let (mut world, ..) = link_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 100, 0, 0);
    let item_oid =
        inventory::add_inventory_item(&mut world, 3001, LINKED_ITEM, 1).expect("granted")[0];
    drain(&mut a_rx);
    drain(&mut b_rx);

    say(
        &mut world,
        1,
        &format!("look {}", item_link(item_oid, "Squire's Sword")),
    );
    assert!(
        has_opcode(&drain(&mut b_rx), server_packets::opcodes::CREATURE_SAY),
        "the line carrying the link is broadcast"
    );
    assert_eq!(
        world.published_items.get(&item_oid),
        Some(&3001),
        "the linked item is published by its owner"
    );
}

/// Java logs "trying publish item which does not own" and returns false, which
/// drops the whole line — a player cannot link someone else's item.
#[test]
fn linking_an_item_you_do_not_own_drops_the_line() {
    let (mut world, ..) = link_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 100, 0, 0);
    let other_oid =
        inventory::add_inventory_item(&mut world, 3002, LINKED_ITEM, 1).expect("granted")[0];
    drain(&mut a_rx);
    drain(&mut b_rx);

    say(
        &mut world,
        1,
        &format!("mine {}", item_link(other_oid, "Squire's Sword")),
    );

    assert!(
        !has_opcode(&drain(&mut b_rx), server_packets::opcodes::CREATURE_SAY),
        "the line is dropped whole"
    );
    assert!(
        !world.published_items.contains_key(&other_oid),
        "and nothing is published"
    );
}

/// Java: "Allow higher limit if player shift some item (text is longer then)"
/// — 500 chars with a link, 105 without.
#[test]
fn an_item_link_raises_the_chat_length_cap() {
    let (mut world, ..) = link_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 100, 0, 0);
    let item_oid =
        inventory::add_inventory_item(&mut world, 3001, LINKED_ITEM, 1).expect("granted")[0];
    drain(&mut a_rx);
    drain(&mut b_rx);

    // A link plus enough padding to clear the 105-char cap but stay under 500.
    let line = format!(
        "{}{}",
        "x".repeat(120),
        item_link(item_oid, "Squire's Sword")
    );
    assert!(line.chars().count() > 105 && line.chars().count() < 500);
    say(&mut world, 1, &line);
    assert!(
        has_opcode(&drain(&mut b_rx), server_packets::opcodes::CREATURE_SAY),
        "a linked line over 105 chars is still said"
    );
    drain(&mut a_rx);

    // Past 500 even a linked line is spam.
    let long = format!(
        "{}{}",
        "x".repeat(500),
        item_link(item_oid, "Squire's Sword")
    );
    say(&mut world, 1, &long);
    assert_eq!(
        ids_after_opcode(&drain(&mut a_rx), server_packets::opcodes::SYSTEM_MESSAGE),
        vec![server_packets::sm_ids::WHEN_A_USER_S_KEYBOARD_INPUT_EXCEEDS_A_CERTAIN_CUMULATIVE_SCORE_A_CHAT_BAN_WILL_BE_APPLIED_THIS_IS_DONE_TO_DISCOURAGE_SPAMMING_PLEASE_AVOID_POSTING_THE_SAME_MESSAGE_MULTIPLE_TIMES_DURING_A_SHORT_PERIOD]
    );
    assert!(
        !has_opcode(&drain(&mut b_rx), server_packets::opcodes::CREATURE_SAY),
        "and it is not broadcast"
    );
}

/// The publish flag dies with the player, as Java's per-`Item` `_published`
/// does when the instance is dropped at logout.
#[test]
fn logging_out_kills_the_publishers_links() {
    let (mut world, ..) = link_world();
    let mut a_rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    let mut b_rx = ingame_player(&mut world, 2, 3002, 100, 0, 0);
    let item_oid =
        inventory::add_inventory_item(&mut world, 3001, LINKED_ITEM, 1).expect("granted")[0];
    drain(&mut a_rx);
    drain(&mut b_rx);
    say(
        &mut world,
        1,
        &format!("wts {}", item_link(item_oid, "Squire's Sword")),
    );
    drain(&mut a_rx);
    drain(&mut b_rx);

    on_disconnect(&mut world, 1);

    assert!(
        !world.published_items.contains_key(&item_oid),
        "the publisher's links are forgotten"
    );
}
