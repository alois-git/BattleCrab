//! Wyvern riding & flight: the ride-speed substitution, the movement/
//! `ValidatePosition` flight exemptions, the dismount gates, and the
//! `WyvernManager` NPC script (`ai/others/WyvernManager`).

use super::*;

use crate::data::spawn_data::{Territory, ZoneForm};
use crate::data::zone_data::{Zone, ZoneKind};
use crate::game_loop::admin::mounts;
use crate::game_loop::skills::cast::known_skill_level;
use crate::game_loop::skills::conditions::can_cast_on_mount;
use crate::model::Player;
use crate::model::inventory::{Inventory, PaperdollSlot};
use crate::network::server_packets::sm_ids;

const CRYSTAL_B: i32 = 1460;
const WYVERN_BREATH: i32 = 4289;

/// The speed is the 250 of the wyvern. The rider cannot dismount above a height of 10000.
#[test]
fn admin_ride_wyvern_flies_at_ride_speed_and_gates_dismount() {
    let (mut world, ..) = admin_world();
    world.data.pet_data = dist::pets_owned();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8920, 100);
    drain(&mut gm_rx);

    on_packet(&mut world, 1, build_admin("ride_wyvern"));
    {
        let p = world.objects.get_component::<Player>(&8920).unwrap();
        assert_eq!(p.mount_type, 2, "wyvern = MountType 2");
        assert_eq!(p.mount_npc_id, 12621);
        assert!(p.is_flying(), "a wyvern rider is flying");
    }
    assert_eq!(
        world
            .objects
            .get_component::<Speeds>(&8920)
            .unwrap()
            .run_spd,
        250.0,
        "speed_on_ride 250 replaces the class run speed"
    );
    assert!(
        drain(&mut gm_rx)
            .iter()
            .any(|pk| pk[0] == server_packets::opcodes::RIDE),
        "Ride broadcast sent"
    );

    // Hanging in the sky (z > 10000, no water below): dismount refused.
    world
        .objects
        .get_component_mut::<Position>(&8920)
        .unwrap()
        .z = 15000;
    on_packet(&mut world, 1, build_admin("unride"));
    assert!(
        world
            .objects
            .get_component::<Player>(&8920)
            .unwrap()
            .is_flying(),
        "mid-air dismount is refused"
    );
    assert!(
        drain(&mut gm_rx)
            .iter()
            .any(|pk| pk[0] == server_packets::opcodes::SYSTEM_MESSAGE
                && i16::from_le_bytes(pk[1..3].try_into().unwrap())
                    == sm_ids::YOU_ARE_NOT_ALLOWED_TO_DISMOUNT_AT_THIS_LOCATION),
        "the Java refusal SM is sent"
    );

    // Landed: the dismount goes through and the class speed comes back.
    world
        .objects
        .get_component_mut::<Position>(&8920)
        .unwrap()
        .z = 0;
    on_packet(&mut world, 1, build_admin("unride"));
    let p = world.objects.get_component::<Player>(&8920).unwrap();
    assert_eq!(p.mount_type, 0, "dismounted on the ground");
    assert_ne!(
        world
            .objects
            .get_component::<Speeds>(&8920)
            .unwrap()
            .run_spd,
        285.0,
        "class speed restored"
    );
}

/// A rider with a weapon in the hand is drawn wrongly by the client. A player with a cursed
/// weapon cannot mount at all.
#[test]
fn mounting_disarms_the_weapon_and_cursed_refuses() {
    let (mut world, ..) = admin_world();
    world.data.item_data = dist::items_owned();
    world.data.pet_data = dist::pets_owned();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8920, 100);

    // Give + equip a Squire's Sword (2369).
    world
        .objects
        .get_component_mut::<Inventory>(&8920)
        .unwrap()
        .add_item(&world.data.item_data, 991_001, 2369, 1);
    let changed = world
        .objects
        .get_component_mut::<Inventory>(&8920)
        .unwrap()
        .equip_item(&world.data.item_data, 991_001);
    assert!(!changed.is_empty(), "the sword equips");
    drain(&mut gm_rx);

    world
        .objects
        .get_component_mut::<Player>(&8920)
        .unwrap()
        .cursed_weapon_equipped_id = 8190;
    on_packet(&mut world, 1, build_admin("ride_wyvern"));
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&8920)
            .unwrap()
            .mount_type,
        0,
        "cursed weapon refuses the mount"
    );
    world
        .objects
        .get_component_mut::<Player>(&8920)
        .unwrap()
        .cursed_weapon_equipped_id = 0;
    drain(&mut gm_rx);

    on_packet(&mut world, 1, build_admin("ride_wyvern"));
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&8920)
            .unwrap()
            .paperdoll_item_id(PaperdollSlot::RHand),
        0,
        "the weapon is disarmed by the mount"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&8920)
            .unwrap()
            .mount_type,
        2,
        "mounted after the disarm"
    );
    let pkts = drain(&mut gm_rx);
    assert!(
        pkts.iter()
            .any(|pk| pk[0] == server_packets::opcodes::SYSTEM_MESSAGE
                && i16::from_le_bytes(pk[1..3].try_into().unwrap())
                    == sm_ids::S1_HAS_BEEN_DISARMED),
        "the unequip SM reaches the rider"
    );
    assert!(
        pkts.iter().any(|pk| pk[0] == server_packets::opcodes::RIDE),
        "Ride still broadcast after the disarm"
    );
}

/// A flying player needs no path around walls and can also move straight up or down.
#[test]
fn flying_move_ignores_geodata_and_allows_vertical_flight() {
    let (mut world, ..) = test_world();
    install_wall_region(&mut world);
    let mut rx = ingame_player(&mut world, 1, 4001, 8, 8, 0);
    {
        let speeds = world.objects.get_component_mut::<Speeds>(&4001).unwrap();
        speeds.run_spd = 100.0;
        speeds.running = true;
    }
    {
        let p = world.objects.get_component_mut::<Player>(&4001).unwrap();
        p.mount_type = 2;
        p.mount_npc_id = 12621;
    }
    drain(&mut rx);

    // Across the wall at cell 10 — a walker would get PathWait, no Movement.
    handle_move_backward_to_location(&mut world, 1, &move_body((328, 8, 0), (8, 8, 0), 1));
    let md = world
        .objects
        .get_component::<Movement>(&4001)
        .map(|m| m.0.clone())
        .expect("the flight starts immediately");
    assert_eq!(
        (md.dest_x, md.dest_y),
        (328, 8),
        "no geodata clamp while flying"
    );
    assert!(
        !world
            .objects
            .has_component::<model::components::space::PathWait>(&4001),
        "no path-worker handoff while flying"
    );
    assert_eq!(
        drain(&mut rx)
            .iter()
            .filter(|pk| pk[0] == server_packets::opcodes::CHAR_MOVE_TO_LOCATION)
            .count(),
        1,
        "MoveToLocation broadcast to the mover"
    );

    world.objects.remove_component::<Movement>(&4001);
    handle_move_backward_to_location(&mut world, 1, &move_body((8, 8, 500), (8, 8, 0), 1));
    let md = world
        .objects
        .get_component::<Movement>(&4001)
        .map(|m| m.0.clone())
        .expect("vertical flight starts");
    assert!(md.dest_z >= 500, "climbing to the requested z (head level)");
}

/// The server accepts any height that a flying client reports. A walking player would be
/// put back.
#[test]
fn validate_position_trusts_flying_client_z() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 4001, 1000, 1000, 0);
    {
        let speeds = world.objects.get_component_mut::<Speeds>(&4001).unwrap();
        speeds.run_spd = 600.0;
        speeds.running = true;
    }
    {
        let p = world.objects.get_component_mut::<Player>(&4001).unwrap();
        p.mount_type = 2;
        p.mount_npc_id = 12621;
    }
    zones::revalidate_zone(&mut world, 4001, true);
    drain(&mut rx);

    handle_validate_position(&mut world, 1, &validate_position_body(1000, 1000, 3000, 0));
    let pos = world.objects.get_component::<Position>(&4001).unwrap();
    assert_eq!(
        (pos.x, pos.y, pos.z),
        (1000, 1000, 3000),
        "the flying client's z is adopted verbatim"
    );
    assert!(
        rx.try_recv().is_err(),
        "no ValidateLocation pushback for a climbing wyvern"
    );
}

// ---------------------------------------------------------------------------
// WyvernManager NPC script
// ---------------------------------------------------------------------------

/// Player 100 and Gludio's wyvern manager (object 701) on Gludio's battlefield.
fn wyvern_manager_world() -> (World, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, _db, _link) = quest_test_world();
    add_test_npc(&mut world, 701, 35101, "Folk", 75, 0, 0, 0);
    insert_square_zone(&mut world, ZoneKind::Siege, 1, 0);
    world.castles = vec![castle_row(1, "Gludio")];
    world.data.pet_data = dist::pets_owned();
    let rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    (world, rx)
}

fn insert_square_zone(world: &mut World, kind: ZoneKind, castle_id: i32, clan_hall_id: i32) {
    world.data.zone_data.insert(Zone {
        id: 0,
        name: "test".into(),
        kind,
        territory: Territory {
            form: ZoneForm::Cuboid {
                x1: -300,
                x2: 300,
                y1: -300,
                y2: 300,
            },
            min_z: -1000,
            max_z: 1000,
        },
        castle_id,
        clan_hall_id,
        town_id: 0,
        effect: None,
        damage: None,
        swamp: None,
        condition: None,
        mother_tree: None,
        no_restart: None,
    });
}

fn wyvern_manager(world: &mut World, event: &str) {
    let link = format!("npc_701_Script WyvernManager {event}");
    bypass_from_open_page(world, 1, &link);
}

fn sit_on_strider(world: &mut World, level: i32) {
    let p = world.objects.get_component_mut::<Player>(&100).unwrap();
    p.mount_type = 1;
    p.mount_npc_id = 12526;
    p.mount_level = level;
}

fn give_wyvern_fee(world: &mut World) {
    crate::game_loop::character::inventory::add_inventory_item(world, 100, CRYSTAL_B, 25);
}

fn mount_type_of(world: &World, player: i32) -> u8 {
    world
        .objects
        .get_component::<Player>(&player)
        .unwrap()
        .mount_type
}

#[test]
fn a_castle_wyvern_manager_serves_only_the_castle_lord() {
    let (mut world, mut rx) = wyvern_manager_world();

    wyvern_manager(&mut world, "Return");
    let html = served_html(&mut rx).expect("a page for the clanless");
    assert!(html.contains("Only you, my lord"), "{html}");

    own_castle(&mut world, 1);
    wyvern_manager(&mut world, "Return");
    let html = served_html(&mut rx).expect("a page for the lord");
    assert!(html.contains("Greetings, my lord Gludio"), "{html}");

    world.clans.get_mut(&500).unwrap().castle_id = 2;
    wyvern_manager(&mut world, "Return");
    let html = served_html(&mut rx).expect("a page for another castle's lord");
    assert!(html.contains("Only you, my lord"), "{html}");
}

#[test]
fn a_wyvern_costs_a_grown_strider_and_25_crystals() {
    let (mut world, mut rx) = wyvern_manager_world();
    own_castle(&mut world, 1);

    wyvern_manager(&mut world, "RideWyvern");
    let packets = drain(&mut rx);
    assert!(
        ids_after_opcode(&packets, server_packets::opcodes::SYSTEM_MESSAGE).contains(
            &server_packets::sm_ids::YOU_MAY_ONLY_RIDE_A_WYVERN_WHILE_YOU_RE_RIDING_A_STRIDER
        )
    );
    let html = packets.iter().find_map(|p| decode_npc_html(p)).unwrap();
    assert!(html.contains("Strider of at least level 55"), "{html}");

    give_wyvern_fee(&mut world);
    sit_on_strider(&mut world, 54);
    wyvern_manager(&mut world, "RideWyvern");
    assert_eq!(mount_type_of(&world, 100), 1, "the strider is too young");

    sit_on_strider(&mut world, 55);
    drain(&mut rx);
    wyvern_manager(&mut world, "RideWyvern");
    let p = world.objects.get_component::<Player>(&100).unwrap();
    assert_eq!((p.mount_type, p.mount_npc_id), (2, 12621));
    assert!(p.is_flying());
    assert_eq!(item_count(&world, 100, CRYSTAL_B), 0, "the fee was taken");
    assert_eq!(
        world.objects.get_component::<Speeds>(&100).unwrap().run_spd,
        250.0,
        "wyvern ride speed applied (250, no boost, at the 250 cap)"
    );
    let packets = drain(&mut rx);
    assert!(
        packets
            .iter()
            .any(|p| p[0] == server_packets::opcodes::RIDE)
    );
    let html = packets.iter().find_map(|p| decode_npc_html(p)).unwrap();
    assert!(html.contains("You have ridden the wyvern!"), "{html}");
    assert_eq!(known_skill_level(&world, 100, WYVERN_BREATH), Some(1));
    mounts::dismount(&mut world, 100);
    assert_eq!(known_skill_level(&world, 100, WYVERN_BREATH), None);

    sit_on_strider(&mut world, 55);
    wyvern_manager(&mut world, "RideWyvern");
    assert_eq!(mount_type_of(&world, 100), 1, "no crystals left");
}

#[test]
fn the_mount_decides_which_skills_can_be_used() {
    const POWER_STRIKE: i32 = 3;
    const SONG_OF_EARTH: i32 = 264;
    const WIND_STRIKE: i32 = 1177;
    const SUMMON_FRIEND: i32 = 1403;

    let (mut world, _rx) = wyvern_manager_world();
    world.data.skill_data = crate::data::SkillData::load_from(crate::data::DIST_GAME);
    let mut can_cast_on = |mount_type: u8, skill_id: i32| {
        let player = world.objects.get_component_mut::<Player>(&100).unwrap();
        player.mount_type = mount_type;
        let skill = world.data.skill_data.get(skill_id, 1).unwrap();
        can_cast_on_mount(world.objects.get_component::<Player>(&100).unwrap(), skill)
    };
    for (skill_id, on_strider, on_wyvern) in [
        (POWER_STRIKE, false, false),
        (SONG_OF_EARTH, false, false),
        (WIND_STRIKE, true, true),
        (SUMMON_FRIEND, true, false),
        (WYVERN_BREATH, false, true),
    ] {
        assert!(can_cast_on(0, skill_id));
        assert_eq!(
            can_cast_on(mounts::STRIDER, skill_id),
            on_strider,
            "{skill_id}"
        );
        assert_eq!(
            can_cast_on(mounts::WYVERN, skill_id),
            on_wyvern,
            "{skill_id}"
        );
    }
}

/// The lord of the besieged castle still gets a wyvern. The leader of an
/// attacking clan is told that there are none during a siege.
#[test]
fn only_the_lord_gets_a_wyvern_during_the_siege() {
    let (mut world, mut rx) = wyvern_manager_world();
    own_castle(&mut world, 1);
    let mut siege = crate::model::siege::Siege::new(1);
    siege.in_progress = true;
    world.sieges.insert(1, siege);
    give_wyvern_fee(&mut world);
    sit_on_strider(&mut world, 55);

    world.clans.get_mut(&500).unwrap().castle_id = 0;
    drain(&mut rx);
    wyvern_manager(&mut world, "RideWyvern");
    assert_eq!(mount_type_of(&world, 100), 1);
    assert!(served_html(&mut rx).is_none(), "a chat line, no page");

    world.clans.get_mut(&500).unwrap().castle_id = 1;
    wyvern_manager(&mut world, "RideWyvern");
    assert_eq!(mount_type_of(&world, 100), 2);
}

/// Hephaeston serves the owner of the siegable hall nearby, the Aden gatekeepers
/// the owner of their own hall.
#[test]
fn clan_hall_wyvern_managers_serve_the_owner_of_their_hall() {
    const DEVASTATED_CASTLE: i32 = 34;
    const ADEN_HALL: i32 = 42;
    for (npc_id, kind, hall_id) in [
        (35419, ZoneKind::SiegableHall, DEVASTATED_CASTLE),
        (35440, ZoneKind::ClanHall, ADEN_HALL),
    ] {
        let (mut world, _db, _link) = quest_test_world();
        add_test_npc(&mut world, 701, npc_id, "Folk", 75, 0, 0, 0);
        insert_square_zone(&mut world, kind, 0, hall_id);
        let halls = crate::data::clan_hall_data::load_clan_halls(crate::data::DIST_GAME);
        let mut hall = halls[&hall_id].clone();
        hall.owner_id = 500;
        let greeting = format!("Greetings, my lord {}", hall.name);
        world.clan_halls.insert(hall_id, hall);
        let mut rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
        own_castle(&mut world, 0);

        wyvern_manager(&mut world, "Return");
        let html = served_html(&mut rx).expect("the owner's page");
        assert!(html.contains(&greeting), "{npc_id}: {html}");

        world.clan_halls.get_mut(&hall_id).unwrap().owner_id = 0;
        wyvern_manager(&mut world, "Return");
        let html = served_html(&mut rx).expect("the refusal");
        assert!(html.contains("Only you, my lord"), "{npc_id}: {html}");
    }
}

/// The position of the hero glow in `UserInfo` and `CharInfo`. It is found by building each
/// packet with and without the glow and comparing them, so it stays right when the packet
/// changes.
fn glow_offsets(world: &mut World, oid: i32) -> (usize, usize) {
    let build = |world: &World| {
        let v = model::PlayerView::of(&world.objects, oid).unwrap();
        let state = crate::game_loop::character::player_info::char_info_state(world, oid);
        (
            crate::network::user_info::user_info(&v, &world.data, &state),
            server_packets::char_info(&v, &state),
        )
    };
    let was = world
        .objects
        .get_component::<Player>(&oid)
        .unwrap()
        .hero_aura;
    world
        .objects
        .get_component_mut::<Player>(&oid)
        .unwrap()
        .hero_aura = true;
    let (ui_on, ci_on) = build(world);
    world
        .objects
        .get_component_mut::<Player>(&oid)
        .unwrap()
        .hero_aura = false;
    let (ui_off, ci_off) = build(world);
    world
        .objects
        .get_component_mut::<Player>(&oid)
        .unwrap()
        .hero_aura = was;
    let only_diff = |a: &[u8], b: &[u8]| {
        let d: Vec<usize> = moved_bytes(a, b);
        assert_eq!(d.len(), 1, "the glow flag moves exactly one byte");
        d[0]
    };
    (only_diff(&ui_on, &ui_off), only_diff(&ci_on, &ci_off))
}

/// The glow is shown for heroes, and for GMs if `GMHeroAura` is on.
#[test]
fn hero_glow_survives_mount_for_gm_and_hero() {
    let (mut world, ..) = admin_world();
    world.data.pet_data = dist::pets_owned();
    world.data.npc_data = dist::npcs_owned();
    world.data.gm.hero_aura = true;

    // The GM (glow from GMHeroAura) and a plain player crowned hero, plus an
    // onlooker whose client receives their CharInfo.
    let mut gm_rx = ingame_player_access(&mut world, 1, 8940, 100);
    let mut hero_rx = ingame_player_access(&mut world, 2, 8941, 0);
    let mut ob_rx = ingame_player_access(&mut world, 3, 8942, 0);
    crate::game_loop::admin::hero::set_hero(&mut world, 8941, true);
    assert!(
        world
            .objects
            .get_component::<Player>(&8941)
            .unwrap()
            .hero_aura,
        "a crowned hero glows without being a GM"
    );
    drain(&mut gm_rx);
    drain(&mut hero_rx);
    drain(&mut ob_rx);

    // The GM uses `//ride_wyvern`. The hero mounts like at the wyvern manager.
    for (is_gm, oid, own_rx) in [(true, 8940i32, &mut gm_rx), (false, 8941, &mut hero_rx)] {
        let (ui_off, ci_off) = glow_offsets(&mut world, oid);
        // Unmounted baseline. (`CharInfo` is coalesced 50 ms out, so tick
        // the scheduler before draining the onlooker.)
        crate::game_loop::character::player_info::broadcast_user_info(&mut world, oid);
        advance_ticks(&mut world, 1);
        let (ui, ci) = (
            drain(own_rx)
                .into_iter()
                .find(|p| p[0] == server_packets::opcodes::USER_INFO)
                .unwrap(),
            drain(&mut ob_rx)
                .into_iter()
                .find(|p| p[0] == server_packets::opcodes::CHAR_INFO)
                .unwrap(),
        );
        assert_eq!((ui[ui_off], ci[ci_off]), (1, 1), "{oid}: glows on foot");

        // On the wyvern: the mount swaps speeds/collision, the glow stays.
        if is_gm {
            on_packet(&mut world, 1, build_admin("ride_wyvern"));
        } else {
            crate::game_loop::admin::mounts::mount_player(&mut world, oid, 12621, 2);
        }
        assert!(
            world
                .objects
                .get_component::<Player>(&oid)
                .unwrap()
                .is_flying(),
            "{oid}: on the wyvern"
        );
        fn drain_ob_and_own(
            own_rx: &mut UnboundedReceiver<bytes::Bytes>,
            ob_rx: &mut UnboundedReceiver<bytes::Bytes>,
        ) -> (Vec<u8>, Vec<u8>) {
            (
                drain(own_rx)
                    .into_iter()
                    .rev()
                    .find(|p| p[0] == server_packets::opcodes::USER_INFO)
                    .unwrap(),
                drain(ob_rx)
                    .into_iter()
                    .rev()
                    .find(|p| p[0] == server_packets::opcodes::CHAR_INFO)
                    .unwrap(),
            )
        }
        advance_ticks(&mut world, 1);
        let (ui, ci) = drain_ob_and_own(own_rx, &mut ob_rx);
        assert_eq!(
            (ui[ui_off], ci[ci_off]),
            (1, 1),
            "{oid}: the glow byte is still set while mounted"
        );

        // And after landing.
        if is_gm {
            on_packet(&mut world, 1, build_admin("unride"));
        } else {
            crate::game_loop::admin::mounts::dismount(&mut world, oid);
        }
        assert_eq!(
            world
                .objects
                .get_component::<Player>(&oid)
                .unwrap()
                .mount_type,
            0,
            "{oid}: dismounted"
        );
        advance_ticks(&mut world, 1);
        let (ui, ci) = drain_ob_and_own(own_rx, &mut ob_rx);
        assert_eq!(
            (ui[ui_off], ci[ci_off]),
            (1, 1),
            "{oid}: the glow byte survives the dismount"
        );
    }
}

fn moved_bytes(base: &[u8], sitting: &[u8]) -> Vec<usize> {
    base.iter()
        .zip(sitting)
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(i, _)| i)
        .collect()
}
#[test]
fn char_info_reflects_live_player_state() {
    let (mut world, ..) = admin_world();
    let _gm = ingame_player_access(&mut world, 1, 8960, 100);
    let mut ob_rx = ingame_player_access(&mut world, 2, 8961, 0);
    drain(&mut ob_rx);

    // Content test, not a timing one — call the coalesced task's body
    // directly rather than waiting out the 50 ms window.
    let snapshot = |world: &mut World, rx: &mut UnboundedReceiver<bytes::Bytes>| {
        crate::game_loop::character::player_info::broadcast_char_info_now(world, 8960);
        drain(rx)
            .into_iter()
            .rev()
            .find(|p| p[0] == server_packets::opcodes::CHAR_INFO)
            .expect("CharInfo")
    };
    let base = snapshot(&mut world, &mut ob_rx);

    // Sit down + flag for PvP: both bytes must move.
    {
        let p = world.objects.get_component_mut::<Player>(&8960).unwrap();
        p.sitting = true;
        p.is_noble = true;
    }
    world.objects.add_components(
        &8960,
        model::components::combat::PvpState {
            flag: 1,
            ..Default::default()
        },
    );
    let sitting = snapshot(&mut world, &mut ob_rx);
    let moved: Vec<usize> = moved_bytes(&base, &sitting);
    // `CharInfo` contains the PvP flag twice.
    assert_eq!(
        moved.len(),
        4,
        "exactly the sitting, both pvp-flag and the noble bytes changed"
    );
    assert!(
        moved.iter().all(|&i| sitting[i] == 1 || base[i] == 1),
        "each flipped between 0 and 1"
    );

    world
        .objects
        .get_component_mut::<Vitals>(&8960)
        .unwrap()
        .dead = true;
    let dead = snapshot(&mut world, &mut ob_rx);
    let dead_moved: Vec<usize> = moved_bytes(&sitting, &dead);
    assert_eq!(dead_moved.len(), 1, "only the alike-dead byte changed");
    assert_eq!(dead[dead_moved[0]], 1);
}

/// The client forgets the visual effects when a character mounts or dismounts. They must
/// therefore be sent again a moment later, here the stealth of a hidden GM.
#[test]
fn mounting_and_dismounting_resend_the_visual_effects() {
    use crate::model::skill::abnormal::STEALTH_MASK;
    let (mut world, ..) = admin_world();
    world.data.pet_data = dist::pets_owned();
    world.data.npc_data = dist::npcs_owned();
    let mut gm_rx = ingame_player_access(&mut world, 1, 8980, 100);

    // Hide: the GM is invisible and their client knows to draw STEALTH.
    on_packet(&mut world, 1, build_admin("hide"));
    drain(&mut gm_rx);

    let stealth_packet = |pkts: &[Vec<u8>]| {
        pkts.iter().any(|p| {
            p[0] == server_packets::opcodes::USER_INFO
                && crate::network::user_info::abnormal_mask_of(p) & STEALTH_MASK != 0
        })
    };

    for step in ["ride_strider", "unride"] {
        on_packet(&mut world, 1, build_admin(step));
        drain(&mut gm_rx);
        // They are sent again one tick later.
        advance_ticks(&mut world, 1);
        assert!(
            stealth_packet(&drain(&mut gm_rx)),
            "{step}: the visual list is re-sent after the actor is rebuilt"
        );
        assert!(
            world
                .objects
                .get_component::<AdminFlags>(&8980)
                .is_some_and(|f| f.hidden),
            "{step}: still invisible throughout"
        );
    }
}

/// Player 100 on Gludio's battlefield while the siege runs.
fn battlefield_world() -> (World, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, rx) = wyvern_manager_world();
    let mut siege = crate::model::siege::Siege::new(1);
    siege.in_progress = true;
    world.sieges.insert(1, siege);
    register_npc(&mut world, 12526, "Npc", 55);
    zones::refresh_siege_zone_flag(&mut world, 100);
    (world, rx)
}

#[test]
fn only_the_lord_mounts_a_strider_on_a_battlefield() {
    use crate::game_loop::admin::mounts::siege_forbids_mounting;
    const STRIDER: u8 = 1;
    const OTHER_MOUNT: u8 = 3;

    let (mut world, _rx) = battlefield_world();
    assert!(siege_forbids_mounting(&world, 100, STRIDER));

    own_castle(&mut world, 1);
    assert!(!siege_forbids_mounting(&world, 100, STRIDER));
    assert!(siege_forbids_mounting(&world, 100, OTHER_MOUNT));

    world.cfg.feature.allow_ride_mounts_during_siege = true;
    assert!(!siege_forbids_mounting(&world, 100, OTHER_MOUNT));
}

#[test]
fn entering_a_battlefield_dismounts_everyone_but_the_lord() {
    use crate::game_loop::admin::mounts::{enter_battlefield, mount_player};

    let (mut world, mut rx) = battlefield_world();
    mount_player(&mut world, 100, 12526, 1);
    enter_battlefield(&mut world, 100);
    assert_eq!(mount_type_of(&world, 100), 0, "off the strider at once");

    mount_player(&mut world, 100, 12621, 2);
    drain(&mut rx);
    enter_battlefield(&mut world, 100);
    assert!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE).contains(
            &server_packets::sm_ids::THIS_AREA_CANNOT_BE_ENTERED_WHILE_MOUNTED_ATOP_OF_A_WYVERN_YOU_WILL_BE_DISMOUNTED_FROM_YOUR_WYVERN_IF_YOU_DO_NOT_LEAVE
        )
    );
    advance_ticks(&mut world, 45);
    assert_eq!(mount_type_of(&world, 100), 2, "5 seconds to leave");
    advance_ticks(&mut world, 10);
    assert_eq!(mount_type_of(&world, 100), 0);

    own_castle(&mut world, 1);
    mount_player(&mut world, 100, 12526, 1);
    enter_battlefield(&mut world, 100);
    assert_eq!(mount_type_of(&world, 100), 1, "the lord rides on");
}

/// A strider template with a feed row, so the mount feed clock has data.
fn register_strider_with_feed(world: &mut World, max_meal: i32, normal: i32, battle: i32) {
    register_npc(world, 12526, "Npc", 55);

    let mut levels = std::collections::HashMap::new();
    levels.insert(
        55,
        crate::data::pet_data::PetLevel {
            max_meal,
            consume_meal_in_normal: normal,
            consume_meal_in_battle: battle,
            ride_run_spd: 180.0,
            ride_walk_spd: 90.0,
            ..Default::default()
        },
    );
    world
        .data
        .pet_data
        .insert_for_test(crate::data::pet_data::PetTemplate {
            npc_id: 12526,
            hungry_limit: 55,
            levels,
            ..Default::default()
        });
}

/// The food goes down every 10 s. When it does not cover the next step, the player is
/// dismounted with "You are out of feed."
#[test]
fn the_mount_feed_gauge_drains_and_force_dismounts() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    // The level of the rider decides how much food the mount needs.
    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .level = 55;
    // 25 meal, 10 per tick: full → 15 → 5 → out of feed on the third tick.
    register_strider_with_feed(&mut world, 25, 10, 20);

    assert!(crate::game_loop::admin::mounts::mount_player(
        &mut world, 3001, 12526, 1
    ));
    let feed = |w: &World| w.objects.get_component::<Player>(&3001).unwrap().mount_feed;
    assert_eq!(feed(&world), 25, "the bar starts full with no pet out");
    // The gauge goes out with the mount.
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::SETUP_GAUGE),
        "SetupGauge sent on mounting"
    );

    crate::game_loop::admin::mounts::handle_mount_feed_tick(&mut world, 3001);
    assert_eq!(feed(&world), 15, "one tick burns the normal rate");
    crate::game_loop::admin::mounts::handle_mount_feed_tick(&mut world, 3001);
    assert_eq!(feed(&world), 5);

    // 5 left, 10 needed → the mount is cancelled.
    drain(&mut rx);
    crate::game_loop::admin::mounts::handle_mount_feed_tick(&mut world, 3001);
    assert!(
        !world
            .objects
            .get_component::<Player>(&3001)
            .unwrap()
            .is_mounted(),
        "out of feed → dismounted"
    );
    assert!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::YOU_ARE_OUT_OF_FEED_MOUNT_STATUS_CANCELED),
        "the cancellation message is sent"
    );
}

/// The `ride` value of the food counts for a mount and the `normal` value for a summoned
/// pet.
#[test]
fn mount_food_refills_the_riders_gauge() {
    let (mut world, _tx, _db, _l) = test_world();
    let _rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .level = 55;
    register_strider_with_feed(&mut world, 25, 10, 20);
    crate::game_loop::admin::mounts::mount_player(&mut world, 3001, 12526, 1);
    crate::game_loop::admin::mounts::handle_mount_feed_tick(&mut world, 3001);
    crate::game_loop::admin::mounts::handle_mount_feed_tick(&mut world, 3001);
    let feed = |w: &World| w.objects.get_component::<Player>(&3001).unwrap().mount_feed;
    assert_eq!(feed(&world), 5, "two ticks burned");

    // The food item's skill: `<effect name="Feed" normal=… ride=… wyvern=…/>`.
    let food = Skill {
        id: 9100,
        level: 1,
        effects: vec![model::skill::effects::SkillEffect::Feed {
            normal: 100,
            ride: 12,
            wyvern: 99,
        }],
        ..Default::default()
    };
    effects::apply_skill_effects(&mut world, 3001, 3001, &food);
    assert_eq!(feed(&world), 17, "the `ride` param, not `normal`");

    // A second helping clamps at the maximum rather than overfilling.
    effects::apply_skill_effects(&mut world, 3001, 3001, &food);
    assert_eq!(feed(&world), 25, "clamped to max_meal");
}

/// During the seal validation, while Dusk holds the Seal of Strife, a castle's
/// wyvern manager refuses; a clan hall's does not ask.
#[test]
fn dusk_grounds_the_castle_wyverns() {
    use crate::model::seven_signs::{Cabal, Period, Seal};
    let (mut world, mut rx) = wyvern_manager_world();
    own_castle(&mut world, 1);
    sit_on_strider(&mut world, 55);
    give_wyvern_fee(&mut world);
    world.seven_signs.period = Period::SealValidation;
    world.seven_signs.seal_owners[Seal::Strife.index()] = Cabal::Dusk;

    wyvern_manager(&mut world, "Return");
    let html = served_html(&mut rx).expect("the refusal");
    assert!(html.contains("Revolutionaries of Dusk"), "{html}");
    wyvern_manager(&mut world, "RideWyvern");
    assert_eq!(mount_type_of(&world, 100), 1, "still on the strider");

    world.seven_signs.period = Period::Competition;
    wyvern_manager(&mut world, "RideWyvern");
    assert_eq!(
        mount_type_of(&world, 100),
        2,
        "a wyvern outside the validation"
    );
}

#[test]
fn a_hungry_mount_is_slow_and_the_mount_button_keeps_it() {
    let (mut world, _tx, _db, _l) = test_world();
    let mut rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .level = 55;
    register_strider_with_feed(&mut world, 100, 10, 20);
    assert!(crate::game_loop::admin::mounts::mount_player(
        &mut world, 3001, 12526, 1
    ));
    let run_speed = |w: &World| {
        w.objects
            .get_component::<model::components::stats::Speeds>(&3001)
            .unwrap()
            .run_spd
    };
    let fed_speed = run_speed(&world);

    crate::game_loop::admin::mounts::set_current_feed(&mut world, 3001, 50);
    assert_eq!(run_speed(&world) as i32, fed_speed as i32 / 2);

    drain(&mut rx);
    crate::game_loop::client::user_commands::handle_bypass_user_cmd(
        &mut world,
        1,
        &61i32.to_le_bytes(),
    );
    assert!(
        world
            .objects
            .get_component::<Player>(&3001)
            .unwrap()
            .is_mounted()
    );
}

/// A hungry mount eats from the rider's bag. It takes any food of its list, not only the
/// first one.
#[test]
fn a_hungry_mount_eats_carried_food() {
    const SECOND_FOOD: i32 = 5168;
    let (mut world, _tx, _db, _l) = test_world();
    let _rx = ingame_player(&mut world, 1, 3001, 0, 0, 0);
    world
        .objects
        .get_component_mut::<Player>(&3001)
        .unwrap()
        .level = 55;
    register_strider_with_feed(&mut world, 100, 10, 20);
    let mut strider = world.data.pet_data.get(12526).unwrap().clone();
    strider.food_item_ids = vec![5169, SECOND_FOOD];
    world.data.pet_data.insert_for_test(strider);
    give_item(&mut world, 3001, 7001, SECOND_FOOD, 3);
    crate::game_loop::admin::mounts::mount_player(&mut world, 3001, 12526, 1);
    let food_count = |w: &World| {
        w.objects
            .get_component::<Inventory>(&3001)
            .unwrap()
            .count_of(SECOND_FOOD)
    };

    crate::game_loop::admin::mounts::handle_mount_feed_tick(&mut world, 3001);
    assert_eq!(food_count(&world), 3, "90 % is not hungry");
    crate::game_loop::admin::mounts::set_current_feed(&mut world, 3001, 60);
    crate::game_loop::admin::mounts::handle_mount_feed_tick(&mut world, 3001);
    assert_eq!(food_count(&world), 2);
}
