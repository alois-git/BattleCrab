//! Player-info views shared far beyond the party system: the UserInfo/CharInfo
//! relation bitmask, the broadcast helpers that push a changed player to
//! everyone who can see them, and the CharInfo state block. Extracted from
//! `party.rs`, whose 30+ external callers only ever wanted these.

use crate::game_loop::helpers::{is_dead, send_to_player};
use crate::game_loop::net::broadcast;
use crate::model::Player;
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// CT_0 `Player.getRelation(target)` — the bitmask the **`RelationChanged`**
/// packet carries, as `subject` appears *to* `viewer`:
///
/// - `RELATION_PVP_FLAG` (0x2) while the subject is flagged, `RELATION_HAS_KARMA`
///   (0x4) while they carry karma, `RELATION_LEADER` (0x80) for a clan leader;
/// - a siege participant gets `RELATION_INSIEGE` (0x200) plus `RELATION_ENEMY`
///   (0x1000) when the two sides differ or the viewer wields a cursed weapon,
///   else `RELATION_ALLY` (0x800), and `RELATION_ATTACKER` (0x400) on the
///   attacking side;
/// - the clan-war swords (see [`crate::game_loop::clans::war_relation_bits`]).
///
/// CT_0 has no party or clan-membership bits.
pub(crate) fn relation_to(world: &World, subject_oid: i32, viewer_oid: i32) -> i32 {
    const RELATION_PVP_FLAG: i32 = 0x2;
    const RELATION_HAS_KARMA: i32 = 0x4;
    const RELATION_LEADER: i32 = 0x80;
    const RELATION_INSIEGE: i32 = 0x200;
    const RELATION_ATTACKER: i32 = 0x400;
    const RELATION_ALLY: i32 = 0x800;
    const RELATION_ENEMY: i32 = 0x1000;
    const SIEGE_ATTACKER: u8 = 1;

    let Some(p) = world.objects.get_component::<Player>(&subject_oid) else {
        return 0;
    };
    let mut relation = 0;
    if world
        .objects
        .get_component::<crate::model::components::combat::PvpState>(&subject_oid)
        .is_some_and(|st| st.flag != 0)
    {
        relation |= RELATION_PVP_FLAG;
    }
    // Karma is the port's negative reputation.
    if p.reputation < 0 {
        relation |= RELATION_HAS_KARMA;
    }
    if p.clan_leader {
        relation |= RELATION_LEADER;
    }
    if p.siege_state != 0 {
        relation |= RELATION_INSIEGE;
        let viewer = world.objects.get_component::<Player>(&viewer_oid);
        let viewer_state = viewer.map_or(0, |v| v.siege_state);
        let viewer_cursed = viewer.is_some_and(|v| v.cursed_weapon_equipped_id != 0);
        if p.siege_state != viewer_state || viewer_cursed {
            relation |= RELATION_ENEMY;
        } else {
            relation |= RELATION_ALLY;
        }
        if p.siege_state == SIEGE_ATTACKER {
            relation |= RELATION_ATTACKER;
        }
    }
    relation | crate::game_loop::clans::war_relation_bits(world, subject_oid, viewer_oid)
}

/// Build the player's own fresh `UserInfo` packet — the self half of
/// [`broadcast_user_info`], for callers that send it alongside other packets.
/// `None` when the player has no live view (mid-teleport, logging out).
pub(crate) fn user_info_packet(world: &World, object_id: i32) -> Option<Vec<u8>> {
    let v = crate::model::PlayerView::of_world(world, object_id)?;
    Some(crate::network::user_info::user_info(
        &v,
        &world.data,
        &char_info_state(world, object_id),
    ))
}

/// Send the player their own fresh `UserInfo` — Java's plain
/// `sendPacket(new UserInfo(player))`, without [`broadcast_user_info`]'s
/// CharInfo half.
pub(crate) fn send_user_info(world: &World, object_id: i32) {
    if let Some(pkt) = user_info_packet(world, object_id) {
        send_to_player(world, object_id, pkt);
    }
}

/// `Player.broadcastUserInfo()` — fresh `UserInfo` to self, and Java's
/// **coalesced** `CharInfo` to everyone who can see them:
/// `broadcastCharInfo` never sends inline, it schedules
/// `_broadcastCharInfoTask` 50 ms out and folds every call made in that
/// window into one packet — which both spares onlookers a `CharInfo` per
/// update in a burst and lands the packet *after* whatever actor swap (a
/// `Ride`, a transform) preceded it.
pub(crate) fn broadcast_user_info(world: &mut World, object_id: i32) {
    let Some(pkt) = user_info_packet(world, object_id) else {
        return;
    };
    send_to_player(world, object_id, pkt);
    // `if (_broadcastCharInfoTask == null) { schedule(50ms) }`.
    let pending = world
        .objects
        .get_component::<Player>(&object_id)
        .is_none_or(|p| p.char_info_pending);
    if pending {
        return;
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
        p.char_info_pending = true;
    }
    world.scheduler.schedule(
        world.tick + crate::scheduler::ms_to_ticks(50),
        ScheduledTask::BroadcastCharInfo { object_id },
    );
}

/// The `_broadcastCharInfoTask` body: build the `CharInfo` **now** (state can
/// have moved since the calls that scheduled it) and send it to onlookers.
pub(crate) fn broadcast_char_info_now(world: &mut World, object_id: i32) {
    if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
        p.char_info_pending = false;
    }
    let Some(v) = crate::model::PlayerView::of_world(world, object_id) else {
        return;
    };
    // A hidden GM's CharInfo must not reach other players: Java's
    // `broadcastCharInfo` checks `isVisibleFor` per recipient; the port
    // suppresses wholesale, same as `visibility::send_char_info` (the
    // SEE_ALL_PLAYERS cond-override isn't modeled). Without this gate any
    // UserInfo-broadcasting action (transform, title, store, buff…) popped a
    // hidden GM back onto every nearby client.
    if world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&object_id)
        .is_some_and(|f| f.hidden)
    {
        return;
    }
    let char_info = server_packets::char_info(&v, &char_info_state(world, object_id));
    broadcast::broadcast_to_others(world, object_id, &char_info);
}

/// Gather the manager-sourced `CharInfo` fields Java reads inside the packet
/// ctor (`CursedWeaponsManager`, `AttackStanceTaskManager`, the clan, death,
/// the fishing session) — see [`server_packets::CharInfoState`].
pub(crate) fn char_info_state(world: &World, object_id: i32) -> server_packets::CharInfoState {
    let p = world.objects.get_component::<Player>(&object_id);
    let clan = p
        .filter(|p| p.clan_id != 0)
        .and_then(|p| world.clans.get(&p.clan_id));
    let inventory = world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&object_id);
    let base_p_atk_spd = p
        .and_then(|p| world.data.player_templates.get(p.class_id))
        .map_or(300, |t| t.base_p_atk_spd)
        .max(1);
    let p_atk_spd = world
        .objects
        .get_component::<crate::model::components::stats::CombatStats>(&object_id)
        .map_or(0, |c| c.p_atk_spd);
    server_packets::CharInfoState {
        vehicle: world
            .objects
            .get_component::<crate::model::boat::InVehicle>(&object_id)
            .map(|v| (v.boat_object_id, (v.seat_x, v.seat_y, v.seat_z))),
        in_combat: crate::game_loop::combat::has_attack_stance(world, object_id),
        // Java gates the byte on `!isInOlympiadMode()` so a downed Olympiad
        // fighter keeps standing until the match ends.
        alike_dead: !world.olympiad.is_in_competition(object_id) && is_dead(world, object_id),
        cursed_weapon_level: p
            .filter(|p| p.cursed_weapon_equipped_id != 0)
            .and_then(|p| {
                world
                    .cursed_weapons
                    .iter()
                    .find(|w| w.item_id == p.cursed_weapon_equipped_id)
            })
            .map_or(0, |w| w.level() as u8),
        clan_crest_large_id: clan.map_or(0, |c| c.crest_large_id),
        fishing_bait: world
            .objects
            .get_component::<crate::model::components::player::FishingSession>(&object_id)
            .filter(|f| f.is_fishing)
            .map(|f| (f.bait_x, f.bait_y, f.bait_z)),
        abnormal_mask: crate::model::skill::abnormal::AveMasks::of(
            &crate::game_loop::abnormal::visual_effects(world, object_id),
        )
        .normal,
        cubics: world
            .objects
            .get_component::<crate::game_loop::skills::cubic::Cubics>(&object_id)
            .map(|c| c.ids())
            .unwrap_or_default(),
        invisible: world
            .objects
            .get_component::<crate::model::components::player::AdminFlags>(&object_id)
            .is_some_and(|f| f.hidden),
        max_load: crate::game_loop::stats::weight::max_load(world, object_id),
        current_load: inventory.map_or(0, |inv| {
            crate::game_loop::stats::weight::total_load(inv, &world.data) as i32
        }),
        inventory_limit: p.map_or(0, |p| {
            let mods = world
                .objects
                .get_component::<crate::model::components::stats::StatModifiers>(&object_id);
            let base = world
                .cfg
                .character
                .inventory_limit_for(p.race, p.is_gm(&world.data)) as f64;
            match mods {
                Some(m) => crate::model::stat_finalize::finalize(
                    m,
                    crate::model::stats::Stat::InventoryNormal,
                    base,
                ) as i32,
                None => base as i32,
            }
        }),
        atk_speed_multiplier: 1.1 * p_atk_spd as f64 / base_p_atk_spd as f64,
    }
}
