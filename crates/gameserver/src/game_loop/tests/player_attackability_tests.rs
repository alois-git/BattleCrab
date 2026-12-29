//! Which players can be attacked without Ctrl.

use super::*;
use crate::data::zone_data::ZoneKind;
use crate::game_loop::combat::pvp::{is_player_auto_attackable, update_pvp_flag};
use crate::game_loop::servitor::summon_servitor;
use crate::model::components::player::AdminFlags;
use crate::model::components::social::DuelRef;

const ATTACKER: i32 = 7501;
const TARGET: i32 = 7502;
const ATTACKER_CLAN: i32 = 71;
const TARGET_CLAN: i32 = 72;
const CASTLE_ID: i32 = 3;

/// The target is flagged, so a stranger may attack.
fn flagged_target_world() -> World {
    let (mut world, ..) = cast_test_world();
    let _attacker_rx = ingame_caster(&mut world, 1, ATTACKER, 0, 0);
    let _target_rx = ingame_caster(&mut world, 2, TARGET, 100, 0);
    pvp_flag(&mut world, TARGET);
    world
}

fn put_in_clan(world: &mut World, player: i32, clan_id: i32, ally_id: i32) {
    let mut clan = test_clan(clan_id, player);
    clan.ally_id = ally_id;
    world.clans.insert(clan_id, clan);
    world
        .objects
        .get_component_mut::<Player>(&player)
        .unwrap()
        .clan_id = clan_id;
}

fn can_attack(world: &World) -> bool {
    is_player_auto_attackable(world, ATTACKER, TARGET)
}

#[test]
fn a_flagged_friend_needs_ctrl() {
    let mut world = flagged_target_world();
    assert!(can_attack(&world), "a stranger");
    make_party(&mut world, &[ATTACKER, TARGET], LootRule::FindersKeepers);
    assert!(!can_attack(&world), "a party member");

    let mut world = flagged_target_world();
    put_in_clan(&mut world, ATTACKER, ATTACKER_CLAN, 0);
    put_in_clan(&mut world, TARGET, ATTACKER_CLAN, 0);
    assert!(!can_attack(&world), "a clan member");

    let mut world = flagged_target_world();
    put_in_clan(&mut world, ATTACKER, ATTACKER_CLAN, 70);
    put_in_clan(&mut world, TARGET, TARGET_CLAN, 70);
    assert!(!can_attack(&world), "an alliance member");
    world.clans.get_mut(&TARGET_CLAN).unwrap().ally_id = 0;
    assert!(can_attack(&world), "a member of another clan");
}

/// An arena opens clan members to each other, but not party members.
#[test]
fn an_arena_comes_before_the_clan_and_after_the_party() {
    let mut world = flagged_target_world();
    insert_zone(&mut world, ZoneKind::Pvp, -500, 500, -500, 500);
    refresh_zone_masks(&mut world);
    put_in_clan(&mut world, ATTACKER, ATTACKER_CLAN, 0);
    put_in_clan(&mut world, TARGET, ATTACKER_CLAN, 0);
    assert!(can_attack(&world));
    make_party(&mut world, &[ATTACKER, TARGET], LootRule::FindersKeepers);
    assert!(!can_attack(&world));
}

/// On a battlefield, clan members stay safe from each other and strangers do
/// not.
#[test]
fn a_battlefield_comes_after_the_clan() {
    let mut world = flagged_target_world();
    insert_siege_zone(&mut world, CASTLE_ID, -500, 500, -500, 500);
    let mut siege = model::siege::Siege::new(CASTLE_ID);
    siege.in_progress = true;
    world.sieges.insert(CASTLE_ID, siege);
    refresh_zone_masks(&mut world);
    assert!(can_attack(&world));
    put_in_clan(&mut world, ATTACKER, ATTACKER_CLAN, 0);
    put_in_clan(&mut world, TARGET, ATTACKER_CLAN, 0);
    assert!(!can_attack(&world));
}

/// A duel opens party members to each other once the countdown has ended.
#[test]
fn a_running_duel_comes_before_the_party() {
    let mut world = flagged_target_world();
    make_party(&mut world, &[ATTACKER, TARGET], LootRule::FindersKeepers);
    let (mut w, name) = (PacketWriter::new(), format!("P{TARGET}"));
    for oid in [ATTACKER, TARGET] {
        let v = world.objects.get_component_mut::<Vitals>(&oid).unwrap();
        (v.cur_hp, v.cur_mp) = (f64::from(v.max_hp), f64::from(v.max_mp));
    }
    world
        .objects
        .remove_component::<model::components::combat::PvpState>(&TARGET);
    w.write_string(&name);
    w.write_i32(0);
    combat::duel::handle_request_duel_start(&mut world, 1, &w.into_bytes());
    let mut w = PacketWriter::new();
    for field in [0, 0, 1] {
        w.write_i32(field);
    }
    combat::duel::handle_request_duel_answer(&mut world, 2, &w.into_bytes());
    let duel_id = world.objects.get_component::<DuelRef>(&TARGET).unwrap().0;
    assert_eq!(world.duels[&duel_id].ends_at_tick, 0, "the countdown runs");
    assert!(!can_attack(&world));
    advance_ticks(&mut world, 100);
    assert!(world.duels[&duel_id].ends_at_tick > 0, "the duel runs");
    assert!(can_attack(&world));
}

#[test]
fn a_hidden_gm_cannot_be_attacked() {
    let (mut world, ..) = admin_world();
    let _attacker_rx = ingame_player_access(&mut world, 1, ATTACKER, 0);
    let _gm_rx = ingame_player_access(&mut world, 2, TARGET, 100);
    pvp_flag(&mut world, TARGET);
    assert!(can_attack(&world));
    let hidden = AdminFlags {
        hidden: true,
        ..Default::default()
    };
    world.objects.add_components(&TARGET, hidden);
    assert!(!can_attack(&world));
}

/// A servitor follows its owner's relations, like the owner's own swing.
#[test]
fn a_servitor_attacks_as_its_owner() {
    let mut world = flagged_target_world();
    register_npc_vitals(&mut world, 14799, "Servitor", 20, 400.0, 200.0);
    let servitor = summon_servitor(&mut world, ATTACKER, 14799, 1, 1200, 0, 0).unwrap();
    assert!(is_player_auto_attackable(&world, servitor, TARGET));
    assert!(!is_player_auto_attackable(&world, servitor, ATTACKER));
    world
        .objects
        .remove_component::<model::components::combat::PvpState>(&TARGET);
    assert!(
        !is_player_auto_attackable(&world, servitor, TARGET),
        "clean"
    );
    pvp_flag(&mut world, TARGET);
    make_party(&mut world, &[ATTACKER, TARGET], LootRule::FindersKeepers);
    assert!(
        !is_player_auto_attackable(&world, servitor, TARGET),
        "party"
    );
}

/// The flag packet tells each onlooker whether they may attack.
#[test]
fn a_new_flag_is_shown_to_each_onlooker_in_their_own_way() {
    let (mut world, ..) = cast_test_world();
    let mut friend_rx = ingame_caster(&mut world, 1, ATTACKER, 0, 0);
    let _target_rx = ingame_caster(&mut world, 2, TARGET, 100, 0);
    let mut stranger_rx = ingame_caster(&mut world, 3, TARGET + 1, 50, 0);
    make_party(&mut world, &[ATTACKER, TARGET], LootRule::FindersKeepers);
    drain(&mut friend_rx);
    drain(&mut stranger_rx);
    update_pvp_flag(&mut world, TARGET, 1);
    let attackable_in_packet = |packets: Vec<Vec<u8>>| {
        let packet = packets
            .into_iter()
            .rfind(|p| p[0] == server_packets::opcodes::RELATION_CHANGED)
            .expect("RelationChanged");
        i32::from_le_bytes(packet[9..13].try_into().unwrap())
    };
    assert_eq!(attackable_in_packet(drain(&mut friend_rx)), 0);
    assert_eq!(attackable_in_packet(drain(&mut stranger_rx)), 1);
}
