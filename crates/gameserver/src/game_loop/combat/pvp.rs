//! PvP flagging — the ported subset of `Player.updatePvPStatus` /
//! `updatePvPFlag` / `isAutoAttackable` plus the `PvpFlagTaskManager` sweep.
//!
//! Systems that don't exist yet (clans, parties, duels, olympiad, sieges,
//! faction, dark-side) are dropped from the ported checks, so the relations
//! reduce to karma (`Player.karma`) + the runtime flag. PVP-zone (arena)
//! exemptions land with Phase 2, when those zones are loaded.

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

/// Java `Player.karma > 0` ⇒ the player is a PK (red name).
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

/// In an `ArenaZone` (`ZoneId.PVP`): free-for-all, and hostile actions there
/// don't raise a flag.
pub(crate) fn in_pvp_zone(world: &World, oid: i32) -> bool {
    crate::game_loop::space::zones::has_zone_flag(world, oid, crate::data::zone_data::ZoneKind::Pvp)
}

/// The castle id of the active siege zone the creature stands in, if any. A
/// `SiegeZone` is only "active" (PvP) while its castle's siege runs, so — unlike
/// the static arena flag — this is a position + siege-state lookup.
pub(crate) fn active_siege_castle(world: &World, oid: i32) -> Option<i32> {
    let pos = world
        .objects
        .get_component::<crate::model::components::space::Position>(&oid)?;
    siege::active_siege_castle_at(world, pos.x, pos.y, pos.z)
}

/// The battlefield (castle or clan hall) whose battle runs where the creature
/// stands: CT_0's `isInsideZone(ZoneId.SIEGE)`, which an active `SiegeZone`
/// of either kind hands out.
pub(crate) fn active_siege_field(world: &World, oid: i32) -> Option<i32> {
    let pos = world
        .objects
        .get_component::<crate::model::components::space::Position>(&oid)?;
    siege::active_siege_field_at(world, pos.x, pos.y, pos.z)
}

/// Java `Player.isInSiege()` as the UserInfo relation reads it: the player is a
/// registered participant of an active siege *and* stands in that castle's siege
/// zone. This sets the in-siege bit (0x80) that puts the siege crown on their
/// character — Java `Siege.updatePlayerSiegeStateFlags` does `setInSiege(true)`
/// only for attacker/defender clan members inside the zone (`checkIfInZone`).
/// Java `Player.getSiegeState() != 0` — **not** [`is_in_siege`].
///
/// The two differ in exactly one way, and it matters for `PeaceZoneMode = 1`.
/// `_siegeState` is set by `EnterWorld` for any member of a registered clan
/// while that castle's siege runs, and cleared by `Siege` when it ends — it is
/// **not** location-dependent. `isInSiege()` additionally requires standing in
/// the siege zone, which is what puts the crown on the character.
///
/// A siege participant standing in a *town* peace zone is therefore exempt
/// under mode 1 even though they are nowhere near the castle, which is the
/// behaviour the mode exists for ("PVP possible during siege, for siege
/// participants only") and which the zone-scoped predicate would not give.
pub(crate) fn has_siege_state(world: &World, oid: i32) -> bool {
    let clan_id = clan_of_or_zero(world, oid);
    clan_id != 0
        && (world
            .sieges
            .values()
            .any(|s| s.in_progress && s.is_registered(clan_id))
            || crate::game_loop::hall_siege::attacks_running_hall(world, clan_id))
}

///
/// On a clan hall's battlefield CT_0's `SiegeZone.onEnter` asks
/// `isRegisteredOnThisSiegeField(hallId)`, the player's siege side. A hall
/// siege sets that side only for players who log in while it runs.
pub(crate) fn is_in_siege(world: &World, oid: i32) -> bool {
    let Some(castle_id) = active_siege_field(world, oid) else {
        return false;
    };
    if world.hall_sieges.contains_key(&castle_id) {
        return world.objects.get_component::<Player>(&oid).is_some_and(|p| {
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

/// Both creatures stand in the *same* castle's active siege zone (Java
/// `SiegeZone` active → siege PvP).
fn in_active_siege_together(world: &World, a_oid: i32, b_oid: i32) -> bool {
    matches!(
        (active_siege_field(world, a_oid), active_siege_field(world, b_oid)),
        (Some(a), Some(b)) if a == b
    )
}

/// Java `Playable.checkIfPvP(target)`: is this a *legitimate* PvP engagement —
/// one that shortens the attacker's flag to `PVP_PVP_TIME`, and (on a kill)
/// costs them no karma?
///
/// True only when the target is flagged and has no karma; the karma of the
/// attacker does not matter (C4). A summon on either side stands for its owner
/// (`Summon.asPlayer()`). A PK target is *not* lawful here: killing one goes
/// through `onKillUpdatePvPKarma`'s karma leg instead. CT_0's `checkIfPvP` has
/// no clan-war leg: a kill in a war fought both ways is a PvP kill through
/// `onKillUpdatePvPKarma`'s own war test.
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

/// CT_0 `Player.isAutoAttackable(attacker)`, in its order: may this attacker
/// hit this player without Ctrl? A pet or a servitor counts as its owner.
/// Members of the same party, clan or alliance are safe from each other even
/// when flagged, unless a duel, an arena or a siege says otherwise. An NPC
/// attacker always may.
pub(crate) fn is_player_auto_attackable(world: &World, attacker_oid: i32, target_oid: i32) -> bool {
    let attacker_oid =
        crate::game_loop::servitor::owner_of(world, attacker_oid).unwrap_or(attacker_oid);
    if attacker_oid == target_oid || is_invisible_gm(world, target_oid) {
        return false;
    }
    if combat::is_npc_oid(attacker_oid) {
        return true;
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

    let attacker_clan = clan_of_or_zero(world, attacker_oid);
    let target_clan = clan_of_or_zero(world, target_oid);
    if attacker_clan != 0 && target_clan != 0 {
        if attacker_clan != target_clan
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
        // A war fought both ways: neither player wants peace and the target
        // is not an academy member (the attacker may be one).
        let wants_peace = |oid: i32| {
            world
                .objects
                .get_component::<Player>(&oid)
                .map_or(0, |p| p.wants_peace)
        };
        if wants_peace(target_oid) == 0
            && wants_peace(attacker_oid) == 0
            && !clans::academy::is_academy_member(world, target_oid)
            && clans::mutual_war_between(world, attacker_clan, target_clan)
        {
            return true;
        }
    }
    if is_siege_enemy(world, target_oid, attacker_oid) {
        return true;
    }

    // Java's siege zone is a PvP zone too. An arena comes before the clan and
    // alliance checks, a siege battlefield after them.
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

fn is_invisible_gm(world: &World, oid: i32) -> bool {
    crate::game_loop::helpers::is_gm(world, oid)
        && world
            .objects
            .get_component::<crate::model::components::player::AdminFlags>(&oid)
            .is_some_and(|flags| flags.hidden)
}

/// Java `Creature.getActingPlayer()` — the player behind an actor.
///
/// A player is their own acting player; a **summon's** is its owner (Java
/// `Summon.getActingPlayer()` returns `_owner`). Everything else has none, and
/// is returned unchanged so caller guards still reject it.
///
/// The port had no equivalent, so every rule expressed in Java as "do X to
/// `getActingPlayer()`" silently skipped summons. PvP flagging was the case
/// with teeth: a player could attack through their pet and never go purple,
/// leaving the victim unable to retaliate without taking the karma.
/// Java `PlayableAI`'s Blessing of Protection pair, shared by the attack and
/// bad-cast intentions: a chaotic character 10+ levels above a blessed newbie
/// cannot touch them, and the blessed newbie cannot touch a chaotic character
/// 10+ levels above either. Both ends resolve through [`acting_player`] (a
/// summon fights with its owner's karma and blessing), the blessing is the
/// `PK_PROTECT` abnormal Blessing of Protection (5182) lands, and a PVP zone
/// on the target suspends the whole thing — exactly Java's four conditions.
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
        // A symbol totem (`EffectPoint`) also acts as its summoner — Java's
        // `EffectPoint.getActingPlayer()` returns `_owner`.
        .or_else(|| {
            world
                .objects
                .get_component::<crate::model::components::summons::SummonerRef>(&object_id)
                .map(|s| s.0)
        })
        .unwrap_or(object_id)
}

/// Java `Player.updatePvPStatus()` (no target): self-flag from a "supporting"
/// action (buffing a monster or a flagged/PK player). No-op inside a PVP zone.
/// A servitor that helps flags its owner.
pub(crate) fn update_pvp_status(world: &mut World, object_id: i32) {
    let object_id = acting_player(world, object_id);
    // `if (isInsideZone(ZoneId.PVP)) return;` — no flag inside an arena, nor in
    // an active siege zone (siege participants use siege relations, not flags).
    if in_pvp_zone(world, object_id) || active_siege_field(world, object_id).is_some() {
        return;
    }
    raise_flag(world, object_id, false);
}

/// Java `Player.updatePvPStatus(Creature target)`: flag the actor for a hostile
/// action toward a player, or toward a player's pet or servitor. The flag
/// lasts longer when the target was not flagged itself. The zones are read where
/// the target itself stands; the duel and the karma are the owner's.
pub(crate) fn update_pvp_status_target(world: &mut World, object_id: i32, target_oid: i32) {
    // Java flags `getActingPlayer()`, and a `Summon`'s is its **owner** — so
    // setting your pet or servitor on another player flags *you*. Resolving
    // here rather than at each call site is what `getActingPlayer()` buys:
    // every flagging path gets the summon case for free.
    let object_id = acting_player(world, object_id);
    let target_player = acting_player(world, target_oid);

    // The target must resolve to a player, and can't be the actor itself.
    if object_id == target_player || !world.objects.has_component::<Player>(&target_player) {
        return;
    }
    // `if (_isInDuel && targetPlayer.getDuelId() == getDuelId()) return;` —
    // hitting your own duel opponent raises no flag.
    if combat::duel::are_dueling(world, object_id, target_player) {
        return;
    }
    // `(!isInsideZone(PVP) || !target.isInsideZone(PVP)) && target.karma == 0`:
    // no flag when both stand in an arena, and no flag for attacking a PK
    // (a PK is freely attackable).
    if in_pvp_zone(world, object_id) && in_pvp_zone(world, target_oid) {
        return;
    }
    // Same carve-out for a shared active siege zone.
    if in_active_siege_together(world, object_id, target_oid) {
        return;
    }
    if is_pk(world, target_player) {
        return;
    }
    let target_is_unflagged = flag_of(world, target_player) == 0;
    raise_flag(world, object_id, target_is_unflagged);
}

/// Java `Player.sendInfo`'s `RelationChanged` half: how `subject` relates to
/// `viewer` right now — the clan-leader crown (`RELATION_LEADER`), clan/party
/// bits, the siege enemy state — plus whether `subject` is attackable by
/// `viewer`. Emitted next to every `CharInfo` so a clan leader's crown shows the
/// moment they come into view, not only inside a siege zone (the crown rides
/// `RelationChanged`, since `CharInfo` carries no is-leader field).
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

/// The two viewer-**independent** halves of a `RelationChanged` — karma
/// and pvp flag. The relation bitmask itself is not here: it depends on who is
/// looking (`player_info::relation_to`), so hoisting it out of a per-viewer loop is
/// what made every onlooker see a player's party membership.
fn relation_parts(world: &World, oid: i32) -> (i32, u8) {
    let Some(p) = world.objects.get_component::<Player>(&oid) else {
        return (0, 0);
    };
    (p.karma, flag_of(world, oid))
}

/// Java `Player.broadcastRelationChanged`, for the siege case: refresh how
/// `object_id` and every nearby player relate now, per-viewer (siege enemy/ally
/// is viewer-dependent). Sent on siege-zone enter/exit so the client shows — or
/// clears — the attackable state that neither `CharInfo` nor the pvp-flag path
/// carries. Without it, a combatant entering the zone never appears attackable.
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
        // How `object_id` relates to (and is attackable by) this viewer.
        cs.send(server_packets::relation_changed(
            object_id,
            player_info::relation_to(world, object_id, viewer),
            is_player_auto_attackable(world, viewer, object_id),
            my_rep,
            my_flag,
        ));
        // The reverse, so `object_id`'s own client sees the viewer too.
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

/// Leaving a battle zone (a running siege or an arena) flags the player. One
/// whose flag is still solid keeps his timer.
pub(crate) fn flag_on_leaving_a_battle_zone(world: &mut World, object_id: i32) {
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

/// Java `Player.updatePvPFlag(value)`: set the flag byte (if changed) and
/// broadcast the new state — `StatusUpdate(PVP_FLAG)` to self + nearby, and a
/// `RelationChanged` to nearby players so the name recolors. The per-viewer
/// `RelationCache` de-dup is skipped (flag changes are rare: on, 1→2, →0).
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
    // StatusUpdate(PVP_FLAG) → self + everyone nearby.
    broadcast::broadcast_including_self(
        world,
        object_id,
        &server_packets::status_update(
            object_id,
            &[(server_packets::status_update_type::PVP_FLAG, value as i32)],
        ),
    );
    // RelationChanged → nearby players. Carry the player's real relation bits
    // (Java `broadcastRelationChanged` sends `getRelation`), not 0 — otherwise a
    // flag change would strip a clan leader's on-head crown.
    //
    // Java's `broadcastRelationChanged` recomputes `getRelation(player)` and
    // `isAutoAttackable(player)` **inside** its visible-player loop, so this
    // cannot be one packet shared by everyone: the party and clan-mate bits
    // differ per onlooker, and a flagged player stays unattackable for theirs.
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

/// The `RelationChanged` CT_0 sends for a player's pet or servitor right after
/// the player's own. It carries the owner's relation, karma and flag, so the
/// summon becomes attackable for the viewer together with its owner.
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

/// Java `PvpFlagTaskManager.run` (1 s cadence): expire flags whose time ran
/// out, and blink (value 2) those about to end. Presence-filtered to
/// players carrying a live flag.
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
        // stopPvPFlag → updatePvPFlag(0). The expiry stays; flag == 0 is the
        // "not flagged" state.
        update_pvp_flag(world, oid, 0);
    }
    for oid in blink {
        update_pvp_flag(world, oid, 2);
    }
    for oid in solid {
        update_pvp_flag(world, oid, 1);
    }
}

// ---------------------------------------------------------------------------
// Kill consequences (`Player.onKillUpdatePvPKarma`) and `Player.setKarma`
// ---------------------------------------------------------------------------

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

/// Java `Player.setKarma(value)`: clamp to `>= 0`, store, then
/// `broadcastKarma()` — a `StatusUpdate(KARMA)` to the player and a per-viewer
/// `RelationChanged` (which carries the karma that colours the name) to every
/// player in view. Dropping back to 0 also runs `setKarmaFlag()`, whose
/// `updateUserInfo` repaints the player's own name.
///
/// A player who has karma loses his PvP flag (C4).
///
/// Java's other branch — waking idle guards in view when karma first goes
/// above 0 — has no counterpart here: guards rescan for PKs on every AI tick
/// (`perception::guard_aggro_scan`), so a fresh PK is noticed without it.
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

/// Java `Player.broadcastKarma()`.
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

/// Java `Player.onKillUpdatePvPKarma(target)` — the counters and karma a kill
/// of a playable moves. `target` is the dead player, or a dead **summon**
/// (Java's `Playable.doDie` calls this for both; a summon resolves to its
/// owner through `asPlayer()`).
///
/// In CT_0's order:
/// 1. a cursed-weapon wielder killing a *player* scores the weapon, nothing
///    else;
/// 2. nothing in the olympiad, in a duel between duellists, inside a siege
///    zone (both sides) or between siege enemies, or in a PVP zone;
/// 3. a **flagged** victim (`checkIfPvP && pvpFlag != 0`) is a pvp kill;
/// 4. a victim with karma is nothing, even in a war (C4) — a pvp kill only
///    with `AwardPKKillPVPPoint`;
/// 5. a MUTUAL clan war (no academy members) is a pvp kill;
/// 6. an unflagged, clean victim makes a PK: karma up
///    (`calculateKarmaGain`), and `pk_kills + 1` when the victim was a player.
pub(crate) fn on_kill_update_pvp_karma(world: &mut World, killer_oid: i32, target_oid: i32) {
    let victim_oid = acting_player(world, target_oid);
    let target_is_player = victim_oid == target_oid;
    if killer_oid == victim_oid
        || !world.objects.has_component::<Player>(&killer_oid)
        || !world.objects.has_component::<Player>(&victim_oid)
    {
        return;
    }
    // Cursed weapons progress — a player kill only; a wielder killing a summon
    // falls through to the ordinary rules, as in Java.
    if target_is_player && cursed_weapon::on_player_kill(world, killer_oid, victim_oid) {
        return;
    }
    // Olympiad support.
    if crate::game_loop::olympiad::in_match(world, killer_oid)
        || crate::game_loop::olympiad::in_match(world, victim_oid)
    {
        return;
    }
    // Duel support.
    if combat::duel::is_in_duel(world, killer_oid) && combat::duel::is_in_duel(world, victim_oid) {
        return;
    }
    // Both in a SIEGE zone, or siege enemies anywhere: Java only moves the
    // clans' siege kill/death counters, which are not modelled.
    if target_is_player
        && ((active_siege_field(world, killer_oid).is_some()
            && active_siege_field(world, victim_oid).is_some())
            || is_siege_enemy(world, killer_oid, victim_oid))
    {
        return;
    }
    // "Do nothing when in PVP zone."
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
    // 'Both way war' -> 'PvP Kill' (academy members excluded on either side).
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
    // 'No war' or 'One way war' -> 'Normal PK'.
    if victim_flag == 0 {
        increase_pk_kills_and_karma(world, killer_oid, target_is_player);
        // `checkItemRestriction()` — a fresh PK can push the killer past a
        // `pkCount` or `chaotic` gate on something they are wearing.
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

/// Java `Player.isSiegeEnemy(target)`: both in a siege, on the same castle's
/// side (`siegeSide`), on opposite sides (`siegeState`).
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

/// Java `Player.increasePvpKills(target)`: players only (`target.isPlayer()`),
/// then `updatePvpTitleAndColor(true)` and `updateUserInfo()`.
fn increase_pvp_kills(world: &mut World, killer_oid: i32, target_is_player: bool) {
    if !target_is_player {
        return;
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&killer_oid) {
        p.pvp_kills += 1;
    }
    // `updatePvpTitleAndColor(true)` — the `Custom/PvpTitleColor.ini` ladder,
    // applied right after the counter moves so a player crossing a threshold
    // is renamed on the spot; the broadcast below carries it.
    update_pvp_title_and_color(world, killer_oid, false);
    player_info::broadcast_user_info(world, killer_oid);
}

/// Java `Player.increasePkKillsAndKarma(target)`: a player victim adds one to
/// the PK count, then the karma is computed from the new count, as on C4.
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
    // `updateUserInfo()`; the port broadcasts so onlookers' CharInfo (karma,
    // name colour) follows at once.
    player_info::broadcast_user_info(world, killer_oid);
}

/// Java `Player.updatePvpTitleAndColor` — the five-rung ladder from
/// `Custom/PvpTitleColor.ini`. Java wraps each title in `®` and only ever
/// *raises* a player (there is no arm that clears the title back), so a
/// demotion is impossible and a player below the first rung keeps whatever
/// title they had.
///
/// `broadcast` mirrors Java's parameter: the kill path broadcasts through its
/// own `broadcastUserInfo` a line later, the enter-world path does not.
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

/// Java `Player.doDie`'s reward block: on a PvP or PK kill the killer is paid a
/// configured item. **A sibling of the karma update, not part of it** —
/// `on_kill_update_pvp_karma` returns early inside a PvP zone, so hanging
/// the reward off it would make `DisableRewardsInPvpZones` unreachable and the
/// config key meaningless (which is exactly what a sabotage run caught). The victim's **flag** picks the arm — a flagged victim is a
/// PvP kill, an unflagged one makes the killer a PK — and one shared guard
/// covers both (`DisableRewardsInInstances` / `DisableRewardsInPvpZones`, both
/// on here, tested against the **victim**).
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

/// CT_0 `Player.isSiegeFriend(target)`: both registered on the same side of
/// the same castle's siege, the caster inside an active siege zone. Two
/// attacker clans are friends until the castle's first mid victory, and after
/// it only while the castle has no owner; two defenders always are.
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

/// The access-level permission that skips `checkPvpSkill`
/// (`getAccessLevel().allowPeaceAttack()`).
pub(crate) fn allows_peace_attack(world: &World, player_oid: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.access_level_def(&world.data).allow_peace_attack)
}

/// CT_0 `Player.checkPvpSkill(target, skill)`: may this player aim `skill` at
/// `target`? Anything but a playable passes; a playable passes a skill that
/// is neither a debuff nor bad (`hasNegativeEffect`); otherwise the duel,
/// olympiad, peace zone, PvP-only, siege friend, party, arena, clan war, clan
/// and ally legs decide, and a peaceful (unflagged, karma 0) player is
/// refused.
///
/// Holding Ctrl lets a damage skill hit the selected target even when it is a
/// clean stranger, a party member or a clanmate; a pure debuff still needs an
/// enemy.
/// CT_0 means the same but reads the Ctrl key from a field nothing ever sets.
/// The `STEAL_ABNORMAL` leg is left out (no CT_0 skill has that effect). The
/// siege-friend leg sends its literal line, as Java does.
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
    // Duel: both in the same duel.
    if combat::duel::are_dueling(world, player_oid, target_player) {
        return true;
    }
    // Olympiad: both fighting in the same game.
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
    // Party: same party, or the target's party is in our command channel.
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
    // "You can debuff anyone except party members while in an arena..."
    if has_zone_flag(world, player_oid, ZoneKind::Pvp)
        && has_zone_flag(world, target_player, ZoneKind::Pvp)
    {
        return true;
    }
    let my_clan = clans::clan_of(world, player_oid);
    let their_clan = clans::clan_of(world, target_player);
    if let (Some(mine), Some(theirs)) = (my_clan, their_clan) {
        if clans::wars::mutual_war_between(world, mine, theirs) {
            // "Always return true at war."
            return true;
        }
        let ally_of = |clan_id: i32| world.clans.get(&clan_id).map_or(0, |c| c.ally_id);
        let my_ally = ally_of(mine);
        if mine == theirs || (my_ally > 0 && my_ally == ally_of(theirs)) {
            return ctrl_damage_on_selection;
        }
    }
    // "On retail, it is impossible to debuff a 'peaceful' player."
    if target_flag == 0 && target_karma == 0 {
        return ctrl_damage_on_selection;
    }
    true
}
