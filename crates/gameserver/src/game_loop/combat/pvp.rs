//! The rules of PvP: who can attack whom, the purple flag, and the karma and counters after
//! a kill.

use crate::game_loop::character::inventory;
use crate::game_loop::clans::clan_of_or_zero;
use crate::model::Player;
use crate::model::components::combat::PvpState;
use crate::network::server_packets;
use crate::session::ClientSession;
use crate::world::{World, regions_adjacent};

use crate::game_loop::character::player_info;
use crate::game_loop::helpers::{client_for_player, send_sm_to_player, send_to_client};
use crate::game_loop::items::cursed_weapon;
use crate::game_loop::net::broadcast;
use crate::game_loop::party::command_channel;
use crate::game_loop::space::position::region_cell_of;
use crate::game_loop::{clans, combat, siege};

/// The name blinks during the last 6 seconds of the flag, as on C4.
const PVP_BLINK_TICKS: u64 = 60;

/// Nobles hit the enemies of their war or siege this much harder.
const NOBLE_DAMAGE_FACTOR_AGAINST_ENEMIES: f64 = 1.1;

/// Whether the player has karma (red name).
fn is_pk(world: &World, oid: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&oid)
        .is_some_and(|p| p.karma > 0)
}

pub(crate) fn flag_of(world: &World, oid: i32) -> u8 {
    world
        .objects
        .get_component::<PvpState>(&oid)
        .map_or(0, |s| s.flag)
}

fn in_peace(world: &World, oid: i32) -> bool {
    crate::game_loop::space::zones::has_zone_flag(
        world,
        oid,
        crate::data::zone_data::ZoneKind::Peace,
    )
}

/// Whether the creature is in an arena, where everybody may fight without a flag.
pub(crate) fn in_pvp_zone(world: &World, oid: i32) -> bool {
    crate::game_loop::space::zones::has_zone_flag(world, oid, crate::data::zone_data::ZoneKind::Pvp)
}

/// The castle whose siege is running where the creature stands, if any.
pub(crate) fn active_siege_castle(world: &World, oid: i32) -> Option<i32> {
    let pos = world
        .objects
        .get_component::<crate::model::components::space::Position>(&oid)?;
    siege::active_siege_castle_at(world, pos.x, pos.y, pos.z)
}

/// The castle or clan hall whose battle is running where the creature stands.
pub(crate) fn active_siege_field(world: &World, oid: i32) -> Option<i32> {
    let pos = world
        .objects
        .get_component::<crate::model::components::space::Position>(&oid)?;
    siege::active_siege_field_at(world, pos.x, pos.y, pos.z)
}

/// Whether the player's clan takes part in a running siege, wherever the player is.
/// [`is_in_siege`] also asks for the position.
///
/// `PeaceZoneMode = 1` uses this, so that participants of a siege can fight each other even
/// in a town.
pub(crate) fn has_siege_state(world: &World, oid: i32) -> bool {
    let clan_id = clan_of_or_zero(world, oid);
    clan_id != 0
        && (world
            .sieges
            .values()
            .any(|s| s.in_progress && s.is_registered(clan_id))
            || crate::game_loop::hall_siege::attacks_running_hall(world, clan_id))
}

/// Whether the player takes part in the siege that is running where they stand. They then
/// wear the siege crown.
///
/// For a clan hall the player's siege side decides.
pub(crate) fn is_in_siege(world: &World, oid: i32) -> bool {
    let Some(castle_id) = active_siege_field(world, oid) else {
        return false;
    };
    if world.hall_sieges.contains_key(&castle_id) {
        return world
            .objects
            .get_component::<Player>(&oid)
            .is_some_and(|p| {
                p.siege_state != 0
                    && (p.siege_side == castle_id || (81..=89).contains(&p.siege_side))
            });
    }
    let clan_id = clan_of_or_zero(world, oid);
    clan_id != 0
        && world
            .sieges
            .get(&castle_id)
            .is_some_and(|s| s.is_registered(clan_id))
}

/// Whether both stand on the battlefield of the same siege.
fn in_active_siege_together(world: &World, a_oid: i32, b_oid: i32) -> bool {
    matches!(
        (active_siege_field(world, a_oid), active_siege_field(world, b_oid)),
        (Some(a), Some(b)) if a == b
    )
}

/// Whether attacking the target is a fair PvP fight. It then gives only the shorter flag,
/// and a kill costs no karma.
///
/// The target must be flagged and have no karma. The attacker's karma does not matter (C4).
/// A summon counts as its owner. Kills of red players and in clan wars are handled in
/// [`on_kill_update_pvp_karma`].
pub(crate) fn check_if_pvp(world: &World, self_oid: i32, target_oid: i32) -> bool {
    if self_oid == target_oid {
        return false;
    }
    let player = acting_player(world, self_oid);
    let target_player = acting_player(world, target_oid);
    if !world.objects.has_component::<Player>(&player)
        || !world.objects.has_component::<Player>(&target_player)
        || target_player == self_oid
    {
        return false;
    }
    !is_pk(world, target_player) && flag_of(world, target_player) > 0
}

fn in_seven_signs_zone(world: &World, oid: i32) -> bool {
    crate::game_loop::space::position::maybe_position(world, oid)
        .is_some_and(|p| world.data.zone_data.in_seven_signs_zone(p.x, p.y, p.z))
}

/// Whether the attacker may hit this player without Ctrl. A pet or a servitor counts as its
/// owner, and an NPC always may. Members of the same party, clan or alliance are safe from
/// each other even when flagged, unless a duel, an arena or a siege says otherwise.
pub(crate) fn is_player_auto_attackable(world: &World, attacker_oid: i32, target_oid: i32) -> bool {
    let attacker_oid =
        crate::game_loop::servitor::owner_of(world, attacker_oid).unwrap_or(attacker_oid);
    if attacker_oid == target_oid || is_invisible_gm(world, target_oid) {
        return false;
    }
    if combat::is_npc_oid(attacker_oid) {
        return true;
    }
    if may_never_attack(world, attacker_oid, target_oid) {
        return false;
    }
    if combat::duel::is_running_duel_opponent(world, attacker_oid, target_oid) {
        return true;
    }
    if crate::game_loop::party::same_party(world, attacker_oid, target_oid) {
        return false;
    }
    // An attacker in an Olympiad stadium may only attack the opponent, and
    // only once the fight has started.
    if let Some(allowed) =
        crate::game_loop::olympiad::matches::match_attack_rule(world, attacker_oid, target_oid)
    {
        return allowed;
    }
    if crate::game_loop::events::is_on_event(world, target_oid) {
        return !crate::game_loop::events::same_team(world, target_oid, attacker_oid);
    }
    if in_peace(world, target_oid) {
        return false;
    }
    if in_seven_signs_zone(world, attacker_oid) || in_seven_signs_zone(world, target_oid) {
        return true;
    }

    let attacker_clan = clan_of_or_zero(world, attacker_oid);
    let target_clan = clan_of_or_zero(world, target_oid);
    if attacker_clan != 0
        && target_clan != 0
        && attacker_clan != target_clan
        && let Some(siege) = active_siege_castle(world, target_oid)
            .and_then(|castle_id| world.sieges.get(&castle_id))
    {
        if siege.is_defender(attacker_clan) && siege.is_defender(target_clan) {
            return false;
        }
        // Attackers are allies until the castle's first mid victory.
        if siege.is_attacker(attacker_clan) && siege.is_attacker(target_clan) {
            let target_siege_side = world
                .objects
                .get_component::<Player>(&target_oid)
                .map_or(0, |p| p.siege_side);
            return world
                .castles
                .iter()
                .any(|c| c.id == target_siege_side && c.first_mid_victory)
                && !are_allied_clans(world, attacker_clan, target_clan);
        }
    }
    // A war gives no free attack: as on C4 an enemy of the war who is neither
    // flagged nor red is attacked with Ctrl.
    if is_siege_enemy(world, target_oid, attacker_oid) {
        return true;
    }

    // An arena comes before the clan and alliance checks, a siege battlefield after them.
    let on_battlefield = |oid: i32| active_siege_field(world, oid).is_some();
    let in_pvp_area = |oid: i32| in_pvp_zone(world, oid) || on_battlefield(oid);
    let both_in_pvp_area = in_pvp_area(attacker_oid) && in_pvp_area(target_oid);
    let both_on_battlefield = on_battlefield(attacker_oid) && on_battlefield(target_oid);
    if both_in_pvp_area && !both_on_battlefield {
        return true;
    }
    if attacker_clan != 0 && attacker_clan == target_clan {
        return false;
    }
    if are_allied_clans(world, attacker_clan, target_clan) {
        return false;
    }
    both_on_battlefield || is_pk(world, target_oid) || flag_of(world, target_oid) > 0
}

/// Two clans in the same alliance.
fn are_allied_clans(world: &World, a: i32, b: i32) -> bool {
    let ally_of = |clan_id: i32| world.clans.get(&clan_id).map_or(0, |c| c.ally_id);
    ally_of(a) != 0 && ally_of(a) == ally_of(b)
}

pub(crate) fn is_invisible_gm(world: &World, oid: i32) -> bool {
    crate::game_loop::helpers::is_gm(world, oid)
        && world
            .objects
            .get_component::<crate::model::components::player::AdminFlags>(&oid)
            .is_some_and(|flags| flags.hidden)
}

/// Whether two players may not fight, whatever the zone and even with Ctrl. A summon counts
/// as its owner.
///
/// - A fighter in an Olympiad stadium cannot be attacked before the start and after the end
///   of the fight.
/// - The holder of a cursed weapon and a player of level 20 or lower cannot attack each
///   other.
pub(crate) fn may_never_attack(world: &World, attacker: i32, target: i32) -> bool {
    const MIN_LEVEL_AGAINST_CURSED_WEAPON: i32 = 21;

    let attacker = acting_player(world, attacker);
    let target = acting_player(world, target);
    let (Some(a), Some(t)) = (
        world.objects.get_component::<Player>(&attacker),
        world.objects.get_component::<Player>(&target),
    ) else {
        return false;
    };
    if attacker == target {
        return false;
    }
    if crate::game_loop::olympiad::matches::is_waiting_in_stadium(world, target) {
        return true;
    }
    (a.cursed_weapon_equipped_id != 0 && t.level < MIN_LEVEL_AGAINST_CURSED_WEAPON)
        || (t.cursed_weapon_equipped_id != 0 && a.level < MIN_LEVEL_AGAINST_CURSED_WEAPON)
}

/// Whether the Blessing of Protection (5182) stops this attack. A character with karma who
/// is at least 10 levels higher cannot attack the blessed player, and the blessed player
/// cannot attack such a character either. In a PvP zone it does not count.
///
/// A summon counts as its owner on both sides.
pub(crate) fn protection_blessing_blocks(world: &World, actor: i32, target: i32) -> bool {
    let a = acting_player(world, actor);
    let t = acting_player(world, target);
    let (Some(ap), Some(tp)) = (
        world.objects.get_component::<Player>(&a),
        world.objects.get_component::<Player>(&t),
    ) else {
        return false;
    };
    if crate::game_loop::space::zones::has_zone_flag(
        world,
        t,
        crate::data::zone_data::ZoneKind::Pvp,
    ) {
        return false;
    }
    let blessed = |oid: i32| {
        world
            .objects
            .get_component::<crate::model::components::skills::Buffs>(&oid)
            .is_some_and(|b| b.0.iter().any(|x| x.abnormal_type == "PK_PROTECT"))
    };
    (blessed(t) && ap.level - tp.level >= 10 && ap.karma > 0)
        || (blessed(a) && tp.level - ap.level >= 10 && tp.karma > 0)
}

pub(crate) fn acting_player(world: &World, object_id: i32) -> i32 {
    crate::game_loop::servitor::owner_of(world, object_id)
        // A totem on the ground acts for the player who placed it.
        .or_else(|| {
            world
                .objects
                .get_component::<crate::model::components::summons::SummonerRef>(&object_id)
                .map(|s| s.0)
        })
        .unwrap_or(object_id)
}

/// Flags a player who helps a monster or a flagged or red player. A summon flags its owner.
/// Nothing happens in a PvP zone.
pub(crate) fn update_pvp_status(world: &mut World, object_id: i32) {
    let object_id = acting_player(world, object_id);
    // There are no flags in an arena or on a siege battlefield.
    if in_pvp_zone(world, object_id) || active_siege_field(world, object_id).is_some() {
        return;
    }
    raise_flag(world, object_id, false);
}

/// Flags a player who attacks another player, or that player's pet or servitor. The flag
/// lasts longer when the target was not flagged. The zones count where the target itself
/// stands, the duel and the karma are those of its owner.
pub(crate) fn update_pvp_status_target(world: &mut World, object_id: i32, target_oid: i32) {
    // A summon that attacks flags its owner.
    let object_id = acting_player(world, object_id);
    let target_player = acting_player(world, target_oid);

    if object_id == target_player || !world.objects.has_component::<Player>(&target_player) {
        return;
    }
    // The opponent in a duel can be attacked without a flag.
    if combat::duel::are_dueling(world, object_id, target_player) {
        return;
    }
    // No flag either when both are in an arena, or for attacking a red player.
    if in_pvp_zone(world, object_id) && in_pvp_zone(world, target_oid) {
        return;
    }
    if in_active_siege_together(world, object_id, target_oid) {
        return;
    }
    if is_pk(world, target_player) {
        return;
    }
    let target_is_unflagged = flag_of(world, target_player) == 0;
    raise_flag(world, object_id, target_is_unflagged);
}

/// Tells the viewer how the other player relates to them: clan leader, same clan or party,
/// siege enemy, and whether they can be attacked. It is sent with every `CharInfo`, which
/// does not contain any of this.
pub(crate) fn sendinfo_relation_changed(
    world: &World,
    subject_oid: i32,
    viewer_oid: i32,
) -> Vec<u8> {
    let relation = player_info::relation_to(world, subject_oid, viewer_oid);
    let karma = world
        .objects
        .get_component::<Player>(&subject_oid)
        .map_or(0, |p| p.karma);
    server_packets::relation_changed(
        subject_oid,
        relation,
        is_player_auto_attackable(world, viewer_oid, subject_oid),
        karma,
        flag_of(world, subject_oid),
    )
}

/// The karma and the PvP flag, which are the same for every viewer. The relation is not,
/// see `player_info::relation_to`.
fn relation_parts(world: &World, oid: i32) -> (i32, u8) {
    let Some(p) = world.objects.get_component::<Player>(&oid) else {
        return (0, 0);
    };
    (p.karma, flag_of(world, oid))
}

/// Updates how a player and everybody nearby relate to each other. It is sent when somebody
/// enters or leaves a siege zone, so that the clients show who can be attacked there.
pub(crate) fn broadcast_siege_relation(world: &World, object_id: i32) {
    let Some(my_region) = region_cell_of(world, object_id) else {
        return;
    };
    let my_client = client_for_player(world, object_id);
    let (my_rep, my_flag) = relation_parts(world, object_id);
    for cs in world.clients.values() {
        let ClientSession::InGame(s) = cs else {
            continue;
        };
        let viewer = s.player_object_id();
        if viewer == object_id {
            continue;
        }
        let Some(vr) = region_cell_of(world, viewer) else {
            continue;
        };
        if !regions_adjacent(my_region, vr) {
            continue;
        }
        cs.send(server_packets::relation_changed(
            object_id,
            player_info::relation_to(world, object_id, viewer),
            is_player_auto_attackable(world, viewer, object_id),
            my_rep,
            my_flag,
        ));
        // And how the viewer relates to the player.
        if let Some(mc) = my_client {
            let (v_rep, v_flag) = relation_parts(world, viewer);
            send_to_client(
                world,
                mc,
                server_packets::relation_changed(
                    viewer,
                    player_info::relation_to(world, viewer, object_id),
                    is_player_auto_attackable(world, object_id, viewer),
                    v_rep,
                    v_flag,
                ),
            );
        }
    }
}

/// Leaving a running siege flags the player. One whose flag is still solid keeps
/// his timer.
pub(crate) fn flag_on_leaving_a_siege(world: &mut World, object_id: i32) {
    if flag_of(world, object_id) != 1 {
        raise_flag(world, object_id, false);
    }
}

/// Start or refresh the flag. Attacking somebody who was not flagged gives the
/// long flag, and every later act keeps it long until the flag ends. A red
/// player is never flagged.
fn raise_flag(world: &mut World, object_id: i32, attacks_an_unflagged_player: bool) {
    if is_pk(world, object_id) {
        return;
    }
    let (long_ticks, short_ticks) = (world.cfg.pvp.normal_ticks(), world.cfg.pvp.pvp_ticks());
    let now = world.tick;
    let Some(st) = world.objects.get_component_mut::<PvpState>(&object_id) else {
        return;
    };
    st.attacked_an_unflagged_player |= attacks_an_unflagged_player;
    st.expires_tick = now
        + if st.attacked_an_unflagged_player {
            long_ticks
        } else {
            short_ticks
        };
    if st.flag == 0 {
        update_pvp_flag(world, object_id, 1);
    }
}

/// Changes the PvP flag of a player and shows the new name color to everyone nearby.
pub(crate) fn update_pvp_flag(world: &mut World, object_id: i32, value: u8) {
    {
        let Some(st) = world.objects.get_component_mut::<PvpState>(&object_id) else {
            return;
        };
        if st.flag == value {
            return;
        }
        st.flag = value;
        if value == 0 {
            st.attacked_an_unflagged_player = false;
        }
    }
    let karma = world
        .objects
        .get_component::<Player>(&object_id)
        .map_or(0, |p| p.karma);
    broadcast::broadcast_including_self(
        world,
        object_id,
        &server_packets::status_update(
            object_id,
            &[(server_packets::status_update_type::PVP_FLAG, value as i32)],
        ),
    );
    // Each viewer needs their own packet, because the party, the clan and the right to
    // attack differ.
    let Some(region) = region_cell_of(world, object_id) else {
        return;
    };
    let viewers: Vec<i32> = world
        .players_visible_from(region)
        .filter(|&v| v != object_id)
        .collect();
    for viewer in viewers {
        let Some(client_id) = client_for_player(world, viewer) else {
            continue;
        };
        let auto_attackable = is_player_auto_attackable(world, viewer, object_id);
        send_to_client(
            world,
            client_id,
            server_packets::relation_changed(
                object_id,
                player_info::relation_to(world, object_id, viewer),
                auto_attackable,
                karma,
                value,
            ),
        );
        send_summon_relation_changed(world, client_id, object_id, viewer, auto_attackable);
    }
}

/// Tells the viewer that a player's pet or servitor can be attacked like its owner. It is
/// sent right after the owner's own packet.
fn send_summon_relation_changed(
    world: &World,
    client_id: u32,
    owner_oid: i32,
    viewer_oid: i32,
    auto_attackable: bool,
) {
    let Some(summon_oid) = crate::game_loop::servitor::summon_of(world, owner_oid) else {
        return;
    };
    let (karma, flag) = relation_parts(world, owner_oid);
    send_to_client(
        world,
        client_id,
        server_packets::relation_changed(
            summon_oid,
            player_info::relation_to(world, owner_oid, viewer_oid),
            auto_attackable,
            karma,
            flag,
        ),
    );
}

/// Runs every second. It ends PvP flags whose time is over, and lets those that are about
/// to end blink (value 2).
pub(crate) fn pvp_flag_tick(world: &mut World) {
    let now = world.tick;
    let mut ended: Vec<i32> = Vec::new();
    let mut blink: Vec<i32> = Vec::new();
    let mut solid: Vec<i32> = Vec::new();
    world
        .objects
        .for_each_mut::<(&Player, &PvpState)>(|(p, st)| {
            if st.flag == 0 {
                return;
            }
            if now >= st.expires_tick {
                ended.push(p.object_id);
            } else if now >= st.expires_tick.saturating_sub(PVP_BLINK_TICKS) {
                if st.flag != 2 {
                    blink.push(p.object_id);
                }
            } else if st.flag != 1 {
                solid.push(p.object_id);
            }
        });
    for oid in ended {
        update_pvp_flag(world, oid, 0);
    }
    for oid in blink {
        update_pvp_flag(world, oid, 2);
    }
    for oid in solid {
        update_pvp_flag(world, oid, 1);
    }
}

/// The karma an unlawful kill adds on C4, from the PK count after the kill. A
/// summon does not raise that count and costs a quarter.
pub(crate) fn calculate_karma_gain(pk_count: i32, is_summon: bool) -> i32 {
    let pk_count = f64::from(pk_count);
    let karma = if pk_count < 100.0 {
        ((pk_count - 1.0) * 0.5 + 1.0) * 240.0
    } else if pk_count < 180.0 {
        ((pk_count + 1.0) * 0.125 + 37.5) * 240.0
    } else {
        14_400.0
    } as i32;
    if is_summon { karma / 4 } else { karma }
}

pub(crate) fn get_karma_and_pk(world: &mut World, oid: i32) -> Option<(i32, i32)> {
    let p = world.objects.get_component::<Player>(&oid)?;
    Some((p.karma, p.pk_kills))
}

/// Sets a player's karma, at least 0, and shows it to everyone nearby. A player who gets
/// karma loses the PvP flag (C4).
///
/// Guards need no notice, because they look for red players on every AI tick.
pub(crate) fn set_karma(world: &mut World, oid: i32, value: i32) {
    let karma = value.max(0);
    let Some(old) = world
        .objects
        .get_component_mut::<Player>(&oid)
        .map(|p| std::mem::replace(&mut p.karma, karma))
    else {
        return;
    };
    if old > 0 && karma == 0 {
        player_info::send_user_info(world, oid);
    }
    if karma > 0 {
        update_pvp_flag(world, oid, 0);
    }
    broadcast_karma(world, oid);
}

fn broadcast_karma(world: &mut World, oid: i32) {
    let karma = world
        .objects
        .get_component::<Player>(&oid)
        .map_or(0, |p| p.karma);
    if let Some(client_id) = client_for_player(world, oid) {
        send_to_client(
            world,
            client_id,
            server_packets::status_update(
                oid,
                &[(server_packets::status_update_type::KARMA, karma)],
            ),
        );
    }
    let Some(region) = region_cell_of(world, oid) else {
        return;
    };
    let flag = flag_of(world, oid);
    let viewers: Vec<i32> = world
        .players_visible_from(region)
        .filter(|&v| v != oid)
        .collect();
    for viewer in viewers {
        let Some(client_id) = client_for_player(world, viewer) else {
            continue;
        };
        let auto_attackable = is_player_auto_attackable(world, viewer, oid);
        let packet = server_packets::relation_changed(
            oid,
            player_info::relation_to(world, oid, viewer),
            auto_attackable,
            karma,
            flag,
        );
        send_to_client(world, client_id, packet);
        send_summon_relation_changed(world, client_id, oid, viewer, auto_attackable);
    }
}

/// Updates the PvP and PK counters and the karma after a player killed another one, or
/// somebody's summon. The first rule that fits decides:
///
/// 1. The bearer of a cursed weapon who kills a player only feeds the weapon.
/// 2. Nothing changes in the Olympiad, in a duel, on a siege battlefield, between siege
///    enemies or in a PvP zone.
/// 3. A flagged victim is a PvP kill.
/// 4. A victim with karma does not count, even in a war (C4), unless `AwardPKKillPVPPoint`
///    is on.
/// 5. A kill in a war that both clans have declared is a PvP kill. Academy members do not
///    count.
/// 6. Any other victim gives karma, and a PK point if it was a player.
pub(crate) fn on_kill_update_pvp_karma(world: &mut World, killer_oid: i32, target_oid: i32) {
    let victim_oid = acting_player(world, target_oid);
    let target_is_player = victim_oid == target_oid;
    if killer_oid == victim_oid
        || !world.objects.has_component::<Player>(&killer_oid)
        || !world.objects.has_component::<Player>(&victim_oid)
    {
        return;
    }
    // Killing a summon does not feed the weapon.
    if target_is_player && cursed_weapon::on_player_kill(world, killer_oid, victim_oid) {
        return;
    }
    if crate::game_loop::olympiad::in_match(world, killer_oid)
        || crate::game_loop::olympiad::in_match(world, victim_oid)
    {
        return;
    }
    if combat::duel::is_in_duel(world, killer_oid) && combat::duel::is_in_duel(world, victim_oid) {
        return;
    }
    if target_is_player && is_siege_enemy(world, killer_oid, victim_oid) {
        count_siege_kill(world, killer_oid, victim_oid);
    }
    if target_is_player
        && ((active_siege_field(world, killer_oid).is_some()
            && active_siege_field(world, victim_oid).is_some())
            || is_siege_enemy(world, killer_oid, victim_oid))
    {
        return;
    }
    if in_pvp_zone(world, killer_oid) || in_pvp_zone(world, target_oid) {
        return;
    }

    let victim_flag = flag_of(world, victim_oid);
    let victim_karma = world
        .objects
        .get_component::<Player>(&victim_oid)
        .map_or(0, |p| p.karma);
    if check_if_pvp(world, killer_oid, victim_oid) && victim_flag != 0 {
        increase_pvp_kills(world, killer_oid, target_is_player);
        return;
    }
    if victim_karma > 0 {
        if world.cfg.pvp.karma_award_pk_kill {
            increase_pvp_kills(world, killer_oid, target_is_player);
        }
        return;
    }
    // A war declared by both clans makes this a lawful kill, except for academy members.
    let clan_of = |oid: i32| {
        world
            .objects
            .get_component::<Player>(&oid)
            .filter(|p| p.pledge_type != -1)
            .map_or(0, |p| p.clan_id)
    };
    if clans::mutual_war_between(world, clan_of(killer_oid), clan_of(victim_oid)) {
        increase_pvp_kills(world, killer_oid, target_is_player);
        return;
    }
    // Without a war of both clans, killing an unflagged player is a PK.
    if victim_flag == 0 {
        increase_pk_kills_and_karma(world, killer_oid, target_is_player);
        // Some items cannot be worn with karma or many PKs.
        crate::game_loop::items::check_item_restriction(world, killer_oid);
    }
}

/// How much harder `attacker` hits `target`: on C4 a noble deals a tenth more
/// to the players of a clan at war with his own (declared by either side) and
/// to his siege enemies.
pub(crate) fn noble_damage_factor(world: &World, attacker: i32, target: i32) -> f64 {
    let (Some(a), Some(t)) = (
        world.objects.get_component::<Player>(&attacker),
        world.objects.get_component::<Player>(&target),
    ) else {
        return 1.0;
    };
    let is_enemy = is_siege_enemy(world, attacker, target)
        || (a.clan_id != 0
            && t.clan_id != 0
            && clans::wars::any_war_between(world, a.clan_id, t.clan_id));
    if a.is_noble && is_enemy {
        NOBLE_DAMAGE_FACTOR_AGAINST_ENEMIES
    } else {
        1.0
    }
}

/// For `/siegestatus`. Only kills on the battlefield count.
fn count_siege_kill(world: &mut World, killer_oid: i32, victim_oid: i32) {
    let killer_castle = active_siege_field(world, killer_oid);
    if killer_castle.is_none() || killer_castle != active_siege_field(world, victim_oid) {
        return;
    }
    let clan_id_of = |oid: i32| {
        let player = world.objects.get_component::<Player>(&oid);
        player.map_or(0, |p| p.clan_id)
    };
    let (killer_clan, victim_clan) = (clan_id_of(killer_oid), clan_id_of(victim_oid));
    let siege = killer_castle.and_then(|castle_id| world.sieges.get_mut(&castle_id));
    let Some(siege) = siege else {
        return;
    };
    siege.kills_and_deaths.entry(killer_clan).or_default().0 += 1;
    siege.kills_and_deaths.entry(victim_clan).or_default().1 += 1;
}

/// Whether both take part in the same siege on opposite sides.
fn is_siege_enemy(world: &World, a: i32, b: i32) -> bool {
    let (Some(pa), Some(pb)) = (
        world.objects.get_component::<Player>(&a),
        world.objects.get_component::<Player>(&b),
    ) else {
        return false;
    };
    pa.siege_state != 0
        && pb.siege_state != 0
        && pa.siege_side == pb.siege_side
        && pa.siege_state != pb.siege_state
}

/// Counts a PvP kill, if the victim was a player and not a summon.
fn increase_pvp_kills(world: &mut World, killer_oid: i32, target_is_player: bool) {
    if !target_is_player {
        return;
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&killer_oid) {
        p.pvp_kills += 1;
    }
    // Sent with the packet below.
    update_pvp_title_and_color(world, killer_oid, false);
    player_info::broadcast_user_info(world, killer_oid);
}

/// Counts a PK if the victim was a player. The karma is then computed from the new count,
/// as on C4.
fn increase_pk_kills_and_karma(world: &mut World, killer_oid: i32, target_is_player: bool) {
    if target_is_player && let Some(p) = world.objects.get_component_mut::<Player>(&killer_oid) {
        p.pk_kills += 1;
    }
    let Some((karma, pk_kills)) = get_karma_and_pk(world, killer_oid) else {
        return;
    };
    set_karma(
        world,
        killer_oid,
        karma.saturating_add(calculate_karma_gain(pk_kills, !target_is_player)),
    );
    // Everyone nearby sees the new karma and name color.
    player_info::broadcast_user_info(world, killer_oid);
}

/// Gives a player the title and color for their number of PvP kills (`PvpTitleColor.ini`).
/// A player below the first step keeps the title they have.
pub(crate) fn update_pvp_title_and_color(world: &mut World, player_oid: i32, broadcast: bool) {
    let Some(kills) = world
        .objects
        .get_component::<Player>(&player_oid)
        .map(|p| p.pvp_kills)
    else {
        return;
    };
    let Some(rank) = world.cfg.pvp_title_color.rank_for(kills) else {
        return;
    };
    let (title, color) = (format!("® {} ®", rank.title), rank.color);
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.title = title;
        p.title_color = color;
    }
    if broadcast {
        player_info::broadcast_user_info(world, player_oid);
    }
}

/// Gives the killer an item for a PvP or PK kill, depending on whether the victim was
/// flagged. Settings can exclude instances and PvP zones, judged by where the victim is.
///
/// This is separate from the karma, which does not change in a PvP zone at all.
pub(crate) fn pay_kill_reward(world: &mut World, killer_oid: i32, victim_oid: i32) {
    let cfg = world.cfg.pvp_reward.clone();
    if !cfg.reward_pvp && !cfg.reward_pk {
        return;
    }
    if cfg.disable_in_instances
        && world
            .objects
            .get_component::<crate::model::components::space::InstanceId>(&victim_oid)
            .is_some_and(|i| i.0 != 0)
    {
        return;
    }
    if cfg.disable_in_pvp_zones && in_pvp_zone(world, victim_oid) {
        return;
    }
    let victim_flagged = world
        .objects
        .get_component::<PvpState>(&victim_oid)
        .is_some_and(|f| f.flag != 0);
    let (enabled, item_id, amount, message) = if victim_flagged {
        (
            cfg.reward_pvp,
            cfg.pvp_item_id,
            cfg.pvp_item_amount,
            cfg.pvp_message,
        )
    } else {
        (
            cfg.reward_pk,
            cfg.pk_item_id,
            cfg.pk_item_amount,
            cfg.pk_message,
        )
    };
    if !enabled || amount <= 0 {
        return;
    }
    inventory::add_inventory_item(world, killer_oid, item_id, amount);
    if message {
        send_sm_to_player(
            world,
            killer_oid,
            server_packets::sm_ids::YOU_HAVE_OBTAINED_S2_S1,
            &[
                server_packets::SmParam::ItemName(item_id),
                server_packets::SmParam::Long(amount),
            ],
        );
    }
}

/// Whether both are on the same side of the same siege. Two attacking clans are friends
/// until the castle is captured for the first time, and after that only while nobody owns
/// it. Two defenders are always friends.
pub(crate) fn is_siege_friend(world: &World, player_oid: i32, target_oid: i32) -> bool {
    let Some(p) = world.objects.get_component::<Player>(&player_oid) else {
        return false;
    };
    if p.siege_state == 0
        || !crate::game_loop::space::zones::has_zone_flag(
            world,
            player_oid,
            crate::data::zone_data::ZoneKind::Siege,
        )
    {
        return false;
    }
    let Some(castle) = world.castles.iter().find(|c| c.id == p.siege_side) else {
        return false;
    };
    let target_player = acting_player(world, target_oid);
    if target_player == player_oid {
        return false;
    }
    let Some(t) = world.objects.get_component::<Player>(&target_player) else {
        return false;
    };
    if t.siege_side != p.siege_side || t.siege_state != p.siege_state {
        return false;
    }
    if p.siege_state == 1 {
        if !castle.first_mid_victory {
            return true;
        }
        return siege::owner_clan_id_opt(world, castle.id).is_none();
    }
    true
}

/// Whether the player's access level allows attacks in peace zones.
pub(crate) fn allows_peace_attack(world: &World, player_oid: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.access_level_def(&world.data).allow_peace_attack)
}

/// Whether the player may use this skill on the target. Skills that do no harm are always
/// allowed, and so is every target that is not a player or a summon.
///
/// With Ctrl a damage skill can hit the selected target even if it is a peaceful player, a
/// party member or a clan member. A debuff without damage needs an enemy. In a war declared
/// by both clans Ctrl is enough for a debuff too (C4).
pub(crate) fn check_pvp_skill(
    world: &World,
    player_oid: i32,
    target_oid: i32,
    skill: &crate::model::skill::Skill,
    is_ctrl_pressed: bool,
) -> bool {
    use crate::data::zone_data::ZoneKind;
    use crate::game_loop::space::zones::has_zone_flag;

    if !crate::game_loop::helpers::is_playable(world, target_oid) {
        return true;
    }
    if !(skill.is_debuff || skill.is_bad()) {
        return true;
    }
    let target_player = acting_player(world, target_oid);
    let Some(t) = world.objects.get_component::<Player>(&target_player) else {
        return false;
    };
    if player_oid == target_oid {
        return false;
    }
    if combat::duel::are_dueling(world, player_oid, target_player) {
        return true;
    }
    if world
        .olympiad
        .matches
        .iter()
        .any(|m| m.in_arena && m.has(player_oid) && m.has(target_player))
    {
        return true;
    }
    if has_zone_flag(world, target_oid, ZoneKind::Peace) {
        return false;
    }
    let target_flag = flag_of(world, target_player);
    let target_karma = t.karma;
    if skill.is_pvp_only
        && target_flag == 0
        && target_karma == 0
        && !has_zone_flag(world, player_oid, ZoneKind::Pvp)
        && !has_zone_flag(world, player_oid, ZoneKind::Siege)
    {
        return false;
    }
    if is_siege_friend(world, player_oid, target_player) {
        crate::game_loop::helpers::send_message_to_player(
            world,
            player_oid,
            "Force attack is impossible against a temporary allied member during a siege.",
        );
        return false;
    }
    let ctrl_damage_on_selection = skill.effect_range > 0
        && is_ctrl_pressed
        && combat::target::current(world, player_oid) == Some(target_oid)
        && skill.is_damage();
    let party_of = command_channel::party_id_of;
    if let (Some(my_party), Some(their_party)) =
        (party_of(world, player_oid), party_of(world, target_player))
    {
        let same_channel = command_channel::cc_id_of_party(world, my_party)
            .is_some_and(|cc| command_channel::cc_id_of_party(world, their_party) == Some(cc));
        if my_party == their_party || same_channel {
            return ctrl_damage_on_selection;
        }
    }
    // In an arena everybody except the own party can be attacked.
    if has_zone_flag(world, player_oid, ZoneKind::Pvp)
        && has_zone_flag(world, target_player, ZoneKind::Pvp)
    {
        return true;
    }
    let my_clan = clans::clan_of(world, player_oid);
    let their_clan = clans::clan_of(world, target_player);
    if let (Some(mine), Some(theirs)) = (my_clan, their_clan) {
        if is_ctrl_pressed && clans::wars::mutual_war_between(world, mine, theirs) {
            return true;
        }
        let ally_of = |clan_id: i32| world.clans.get(&clan_id).map_or(0, |c| c.ally_id);
        let my_ally = ally_of(mine);
        if mine == theirs || (my_ally > 0 && my_ally == ally_of(theirs)) {
            return ctrl_damage_on_selection;
        }
    }
    // A debuff cannot hit a peaceful player.
    if target_flag == 0 && target_karma == 0 {
        return ctrl_damage_on_selection;
    }
    true
}
