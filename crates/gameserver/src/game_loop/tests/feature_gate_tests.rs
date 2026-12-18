//! `General.ini`'s feature gates — the keys that switch a whole subsystem off.
//!
//! All of them ship **on**, so none changes behaviour today. What the tests pin
//! is the off branch, which is the one an operator reaches and the one nothing
//! else in the suite exercises: `apply_dist_general_config` turns them on for
//! every other fixture precisely so those fixtures do not measure a disabled
//! server by accident.

use super::*;
use crate::config::general::ChatScope;
use crate::enums::ChatType;
use crate::model::boat::Boat;

/// `Darin's Letter` — undroppable and quest-bound, so it exercises the *other*
/// drop gates; adena is the droppable control.
const ADENA: i32 = 57;

/// `RequestDropItem` body.
fn drop_packet_for(item_oid: i32, count: i64, x: i32, y: i32, z: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(cop::REQUEST_DROP_ITEM);
    w.write_i32(item_oid);
    w.write_i32(count as i32);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.into_bytes()
}

fn gated_world() -> (World, db::CmdRx) {
    let (mut world, _tx, db_rx, _link) = test_world();
    world.data.item_data = crate::data::dist::items_owned();
    world.id_pool = 0x7000_0000..0x7000_0100;
    // The chat-scope tests compare *map regions*, and `GameData::for_test`
    // ships none — every position would answer `None` and share Java's `0`
    // bucket, making "two players far apart" indistinguishable from "two
    // players in one town".
    world.data.map_region =
        crate::data::map_region::MapRegionData::load_from(crate::data::DIST_GAME);
    (world, db_rx)
}

/// `AllowDiscardItem` (**True** here) gates `RequestDropItem` wholesale, and
/// Java exempts a `DROP_ALL_ITEMS` override holder — the same override the
/// bound-item gates read, so the two must not be conflated.
#[test]
fn allow_discard_item_off_refuses_the_drop_unless_overridden() {
    for (key, overrides, expect_dropped) in [
        (true, false, true),
        (false, false, false),
        (false, true, true),
    ] {
        let (mut world, _rx) = gated_world();
        world.cfg.general.allow_discard_item = key;
        install_wall_region(&mut world);
        let mut rx = ingame_player(&mut world, 1, 100, 1000, 1000, 0);
        give_item(&mut world, 100, 90_101, ADENA, 10);
        if overrides {
            world
                .objects
                .get_component_mut::<Player>(&100)
                .unwrap()
                .cond_overrides |= 1u64 << crate::game_loop::admin::DROP_ALL_ITEMS_ORDINAL;
        }
        drain(&mut rx);

        let pos = *world.objects.get_component::<Position>(&100).unwrap();
        on_packet(
            &mut world,
            1,
            drop_packet_for(90_101, 10, pos.x, pos.y, pos.z),
        );
        let gone = world
            .objects
            .get_component::<crate::model::inventory::Inventory>(&100)
            .map(|i| i.by_object_id(90_101).is_none())
            .unwrap_or(false);
        assert_eq!(
            gone, expect_dropped,
            "AllowDiscardItem = {key}, override = {overrides}"
        );
    }
}

/// `AllowBoat` (**True**) gates `BoatManager.load()`, so with it off no boat is
/// registered at all — the ferries do not exist rather than existing and
/// standing still.
#[test]
fn allow_boat_off_registers_no_ferries() {
    let (mut world, _rx) = gated_world();
    world.cfg.general.allow_boat = false;
    crate::game_loop::space::boats::spawn_boats(&mut world);
    assert_eq!(
        world.objects.count::<Boat>(),
        0,
        "no boat exists with AllowBoat off"
    );

    let (mut world, _rx) = gated_world();
    crate::game_loop::space::boats::spawn_boats(&mut world);
    assert!(
        world.objects.count::<Boat>() > 0,
        "…and the ferries are back with it on"
    );
}

/// **`TradeChat`/`GlobalChat` are not on/off switches.** Three values each:
/// `on` is region-scoped, `global` is server-wide, and `gm` is region-scoped
/// *only* for a `CHAT_CONDITIONS` holder — everyone else falls through and the
/// line is dropped in silence, which is Java's own shape and the reason "off"
/// has no spelling of its own.
#[test]
fn the_chat_scopes_route_by_region_globally_or_not_at_all() {
    // Two players in deliberately different map regions.
    let far = (-80_000, 250_000);
    for (scope, overrides, expect_heard) in [
        (ChatScope::Region, false, false),
        (ChatScope::Global, false, true),
        (ChatScope::GmOnly, false, false),
        (ChatScope::GmOnly, true, false),
        (ChatScope::Off, false, false),
    ] {
        let (mut world, _rx) = gated_world();
        world.cfg.general.trade_chat = scope;
        let mut speaker_rx = ingame_player(&mut world, 1, 100, 83_400, 148_500, -3_400);
        let mut listener_rx = ingame_player(&mut world, 2, 101, far.0, far.1, 0);
        if overrides {
            world
                .objects
                .get_component_mut::<Player>(&100)
                .unwrap()
                .cond_overrides |= 1u64 << 8;
        }
        // Trade needs level 20 (Java's own literal).
        for oid in [100, 101] {
            world
                .objects
                .get_component_mut::<Player>(&oid)
                .unwrap()
                .level = 40;
        }
        drain(&mut speaker_rx);
        drain(&mut listener_rx);

        crate::game_loop::social::chat::handle_say2(
            &mut world,
            1,
            &say2_body("hi", ChatType::Trade as i32, None),
        );
        let heard = drain(&mut listener_rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::CREATURE_SAY);
        assert_eq!(
            heard, expect_heard,
            "scope {scope:?}, override {overrides}: a far-region listener"
        );
    }
}

/// `ChatTrade` carries a **hard-coded** level 20 — not `MinimumChatLevel`, and
/// Shout has no equivalent. Found while reading the scope branch; the port had
/// neither gate.
#[test]
fn trade_chat_needs_level_twenty_and_shout_does_not() {
    for (chat_type, level, expect_heard) in [
        (ChatType::Trade, 19, false),
        (ChatType::Trade, 20, true),
        (ChatType::Shout, 19, true),
    ] {
        let (mut world, _rx) = gated_world();
        let mut speaker_rx = ingame_player(&mut world, 1, 100, 83_400, 148_500, -3_400);
        let mut listener_rx = ingame_player(&mut world, 2, 101, 83_410, 148_510, -3_400);
        for oid in [100, 101] {
            world
                .objects
                .get_component_mut::<Player>(&oid)
                .unwrap()
                .level = level;
        }
        drain(&mut speaker_rx);
        drain(&mut listener_rx);

        crate::game_loop::social::chat::handle_say2(
            &mut world,
            1,
            &say2_body("hi", chat_type as i32, None),
        );
        let heard = drain(&mut listener_rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::CREATURE_SAY);
        assert_eq!(heard, expect_heard, "{chat_type:?} at level {level}");
    }
}

/// `MinimumChatLevel` gates General and Shout — CT_0's `ChatGeneral` and
/// `ChatShout` each answer with **their own literal line** naming the channel,
/// which is why it cannot be written once and shared. Trade is deliberately
/// absent: it has its own literal 20 instead.
#[test]
fn minimum_chat_level_gates_three_channels_with_their_own_messages() {
    for (chat_type, line) in [
        (
            ChatType::General,
            "Players can use general chat after Lv. 30.",
        ),
        (ChatType::Shout, "Players can Shout after Lv. 30."),
    ] {
        let (mut world, _rx) = gated_world();
        world.cfg.general.minimum_chat_level = 30;
        let mut rx = ingame_player(&mut world, 1, 100, 83_400, 148_500, -3_400);
        world
            .objects
            .get_component_mut::<Player>(&100)
            .unwrap()
            .level = 29;
        drain(&mut rx);

        crate::game_loop::social::chat::handle_say2(
            &mut world,
            1,
            &say2_body("hi", chat_type as i32, None),
        );
        assert!(
            drain(&mut rx)
                .iter()
                .filter_map(|p| sysmsg_text(p))
                .any(|t| t == line),
            "{chat_type:?} must refuse with its own message"
        );
    }
}

/// A GM is exempt from the level gate (CT_0 `!activeChar.isGM()`), so a GM is
/// not silenced by a level floor meant for new accounts.
#[test]
fn the_chat_level_gate_exempts_a_chat_conditions_holder() {
    let (mut world, _rx) = gated_world();
    world.cfg.general.minimum_chat_level = 30;
    // `GameData::for_test` has no GM access level: load the real table.
    world.data.admin = crate::data::AdminData::load_from(crate::data::DIST_GAME);
    let mut rx = ingame_player(&mut world, 1, 100, 83_400, 148_500, -3_400);
    {
        let p = world.objects.get_component_mut::<Player>(&100).unwrap();
        p.level = 29;
        p.access_level = world.data.admin.highest_level();
    }
    drain(&mut rx);
    crate::game_loop::social::chat::handle_say2(
        &mut world,
        1,
        &say2_body("hi", ChatType::General as i32, None),
    );
    assert!(
        !drain(&mut rx)
            .iter()
            .filter_map(|p| sysmsg_text(p))
            .any(|t| t.starts_with("Players can use general chat")),
        "the GM is not refused"
    );
}
