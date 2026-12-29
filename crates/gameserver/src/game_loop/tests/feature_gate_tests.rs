//! The settings of `General.ini` that turn a whole feature off. All of them are on by
//! default, so the tests check the off state.

use super::*;
use crate::config::general::ChatScope;
use crate::enums::ChatType;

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
    // The chat ranges compare map regions. Without the real regions all players would seem
    // to be in the same one.
    world.data.map_region =
        crate::data::map_region::MapRegionData::load_from(crate::data::DIST_GAME);
    (world, db_rx)
}

/// A GM with the exception `DROP_ALL_ITEMS` can still drop items.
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

/// `on` reaches the region and `global` the whole server. `gm` reaches the region, but only
/// a player with the exception `CHAT_CONDITIONS` can write. Everyone else gets no answer.
#[test]
fn the_chat_scopes_route_by_region_globally_or_not_at_all() {
    // Two players in different map regions.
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
        // The trade chat needs level 20.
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

/// The level 20 for the trade chat is fixed and does not come from `MinimumChatLevel`.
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

/// Each channel has its own message. The trade chat has its own fixed level instead.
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
