//! The four zone kinds row 10 of the measured-gaps audit restored.
//!
//! `kind_from_type` returned `None` for each, and the loader's comment said
//! plainly what that meant — "`None` for kinds not ported yet, so mixed files
//! can be read without pulling in unported behaviour". The zones were dropped
//! at load, so every rule keyed on them was unenforced with nothing to show
//! for it: no log line, no marker, no failing test.

use super::*;

use crate::data::zone_data::{MotherTreeParams, Zone, ZoneKind};

const PLAYER: i32 = 9701;
const CID: u32 = 1;

/// A cuboid of `kind` covering the origin, ±1000 on each axis.
fn zone_at_origin(kind: ZoneKind, mother_tree: Option<MotherTreeParams>) -> Zone {
    Zone {
        id: 0,
        name: format!("test_{kind:?}"),
        kind,
        territory: Territory {
            form: crate::data::spawn_data::ZoneForm::Cuboid {
                x1: -1000,
                x2: 1000,
                y1: -1000,
                y2: 1000,
            },
            min_z: -1000,
            max_z: 1000,
        },
        castle_id: 0,
        clan_hall_id: 0,
        town_id: 0,
        effect: None,
        damage: None,
        swamp: None,
        condition: None,
        mother_tree,
    }
}

// ---------------------------------------------------------------------------
// MotherTreeZone — the regen bonus
// ---------------------------------------------------------------------------

/// The Elven nursery and the Devil's Isle pool add a **flat** bonus to the
/// regen base, which Java folds in "at last" — after every residence
/// multiplier and before the sitting term.
#[test]
fn a_mother_tree_adds_its_flat_regen_bonus() {
    let (mut world, ..) = test_world();
    let _rx = ingame_player(&mut world, CID, PLAYER, 0, 0, 0);

    let outside = crate::game_loop::stats::regen::mother_tree_regen_bonus(&world, PLAYER);
    assert_eq!(outside, (0.0, 0.0), "no bonus off the zone");

    world.data.zone_data.insert(zone_at_origin(
        ZoneKind::MotherTree,
        Some(MotherTreeParams {
            hp_regen_bonus: 2,
            mp_regen_bonus: 1,
            enter_msg_id: 114,
            leave_msg_id: 115,
        }),
    ));

    assert_eq!(
        crate::game_loop::stats::regen::mother_tree_regen_bonus(&world, PLAYER),
        (2.0, 1.0),
        "the shipped Elven/Devil's Isle pair is 2 HP / 1 MP"
    );
}

/// The real files, so a parse slip in the `<stat>` names is caught: six mother
/// trees ship (five Elven Village + the Devil's Isle pool), each 2 HP / 1 MP.
#[test]
fn the_real_mother_trees_carry_their_bonuses() {
    let data = crate::data::zone_data::ZoneData::load_from(crate::data::DIST_GAME);
    let trees: Vec<_> = data
        .zones
        .iter()
        .filter(|z| z.kind == ZoneKind::MotherTree)
        .collect();
    assert_eq!(trees.len(), 6, "5 Elven Village + 1 Devil's Isle");
    for z in &trees {
        let p = z.mother_tree.expect("params parsed");
        assert_eq!((p.hp_regen_bonus, p.mp_regen_bonus), (2, 1), "{}", z.name);
        assert!(p.enter_msg_id != 0, "{} has an enter message", z.name);
    }
}

// ---------------------------------------------------------------------------
// NoStoreZone
// ---------------------------------------------------------------------------

/// 18 zones forbid a shop. Before this the player simply opened one.
#[test]
fn a_no_store_zone_refuses_a_private_store() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, CID, PLAYER, 0, 0, 0);
    drain(&mut rx);
    assert!(
        crate::game_loop::commerce::private_store::can_open_private_store(&world, CID, PLAYER),
        "a shop opens fine on open ground"
    );

    world
        .data
        .zone_data
        .insert(zone_at_origin(ZoneKind::NoStore, None));

    assert!(
        !crate::game_loop::commerce::private_store::can_open_private_store(&world, CID, PLAYER),
        "and is refused inside a NoStoreZone"
    );
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::SYSTEM_MESSAGE),
        "with Java's own message, not silence"
    );
}

const CRYSTAL_D: i32 = 1458;
const ADENA: i32 = 57;

/// [`PLAYER`] on open ground with 10 crystals to sell and adena to buy with.
fn shopkeeper(world: &mut World) -> UnboundedReceiver<bytes::Bytes> {
    world.data.item_data = dist::items_owned();
    world.id_pool = 0x4000_0000..0x4000_0200;
    let rx = ingame_player(world, CID, PLAYER, 0, 0, 0);
    for (item_id, count) in [(CRYSTAL_D, 10), (ADENA, 1000)] {
        crate::game_loop::character::inventory::add_inventory_item(world, PLAYER, item_id, count)
            .unwrap();
    }
    rx
}

/// `SetPrivateStoreListSell`: 4 crystals at 100 adena each.
fn confirm_sell_store(world: &mut World) {
    let crystal_oid = item_oid(world, PLAYER, CRYSTAL_D);
    let mut w = PacketWriter::new();
    w.write_u8(cop::SET_PRIVATE_STORE_LIST_SELL);
    for value in [0, 1, crystal_oid, 4, 100] {
        w.write_i32(value);
    }
    on_packet(world, CID, w.into_bytes());
}

/// `SetPrivateStoreListBuy`: 4 crystals at 100 adena each.
fn confirm_buy_store(world: &mut World) {
    let mut w = PacketWriter::new();
    w.write_u8(cop::SET_PRIVATE_STORE_LIST_BUY);
    w.write_i32(1);
    w.write_i32(CRYSTAL_D);
    w.write_i16(0);
    w.write_i16(0);
    w.write_i32(4);
    w.write_i32(100);
    on_packet(world, CID, w.into_bytes());
}

fn store_type(world: &World) -> u8 {
    world
        .objects
        .get_component::<crate::model::Player>(&PLAYER)
        .unwrap()
        .store_type
}

const SELL: u8 = 1;
const BUY: u8 = 3;

/// The setup window leaves its owner free to walk, so the zone is checked
/// again when the list is confirmed (CT_0 `SetPrivateStoreListSell` / `Buy`).
#[test]
fn a_store_cannot_be_confirmed_after_walking_into_a_no_store_zone() {
    for (confirm, open_type) in [
        (confirm_sell_store as fn(&mut World), SELL),
        (confirm_buy_store, BUY),
    ] {
        let (mut world, ..) = test_world();
        let _rx = shopkeeper(&mut world);
        world
            .data
            .zone_data
            .insert(zone_at_origin(ZoneKind::NoStore, None));
        confirm(&mut world);
        assert_ne!(store_type(&world), open_type, "refused inside the zone");

        let (mut world, ..) = test_world();
        let _rx = shopkeeper(&mut world);
        confirm(&mut world);
        assert_eq!(store_type(&world), open_type, "fine on open ground");
    }
}

/// `hasAttackStanceTask(player) || isInDuel()`, on both kinds of store.
#[test]
fn a_store_cannot_be_confirmed_during_a_duel() {
    for (confirm, open_type) in [
        (confirm_sell_store as fn(&mut World), SELL),
        (confirm_buy_store, BUY),
    ] {
        let (mut world, ..) = test_world();
        let _rx = shopkeeper(&mut world);
        world
            .objects
            .add_components(&PLAYER, crate::model::components::social::DuelRef(1));
        confirm(&mut world);
        assert_ne!(store_type(&world), open_type);
    }
}

/// `tryOpenPrivateBuyStore` asks `canOpenPrivateStore` like the sell side.
#[test]
fn the_buy_store_window_does_not_open_in_a_no_store_zone() {
    let (mut world, ..) = test_world();
    let _rx = shopkeeper(&mut world);
    world
        .data
        .zone_data
        .insert(zone_at_origin(ZoneKind::NoStore, None));
    crate::game_loop::commerce::private_store::open_manage_buy(&mut world, CID);
    assert_eq!(store_type(&world), 0, "not even in the setup state");
}

// ---------------------------------------------------------------------------
// NoSummonFriendZone
// ---------------------------------------------------------------------------

/// `OpCallPcSkillCondition` — Summon Friend refuses to reach out of one of the
/// 27 no-summon zones. The port had the jail *state* leg only, with a comment
/// saying the zone kinds did not exist.
#[test]
fn a_no_summon_friend_zone_blocks_summon_friend() {
    use crate::model::skill::condition::SkillCondition;
    let (mut world, ..) = test_world();
    let _rx = ingame_player(&mut world, CID, PLAYER, 0, 0, 0);
    let ok = |w: &World| conditions::check_for_test(w, PLAYER, PLAYER, &[SkillCondition::CallPc]);
    assert!(ok(&world), "castable on open ground");

    world
        .data
        .zone_data
        .insert(zone_at_origin(ZoneKind::NoSummonFriend, None));

    assert!(!ok(&world), "refused inside the zone");
}

// ---------------------------------------------------------------------------
// LandingZone
// ---------------------------------------------------------------------------

/// The zone is a *place*: its cuboid decides the answer.
#[test]
fn the_landing_zone_is_geometric() {
    let (mut world, ..) = test_world();
    world
        .data
        .zone_data
        .insert(zone_at_origin(ZoneKind::Landing, None));
    assert!(world.data.zone_data.in_landing_zone(0, 0, 0), "inside");
    assert!(!world.data.zone_data.in_landing_zone(5000, 0, 0), "outside");
}
