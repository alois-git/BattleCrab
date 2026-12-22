//! CT_0 clan wars (`ClanTable.storeClanWars` / `deleteClanWars`, `Clan`'s
//! `_atWarWith` / `_atWarAttackers`, the `Request*PledgeWar` packets).
//!
//! A war is a one-way declaration: clan A declares war on clan B. It is
//! fought both ways only when B has declared war on A as well. There are no
//! states, no answer window, no kill counters and no history: a declaration
//! exists until the declaring clan stops it (or surrenders, which is the same
//! deletion with another message), or one of the clans is destroyed.

use super::academy;
use super::add_clan_reputation;
use super::broadcast_clan_status;
use super::broadcast_to_clan;
use super::by_name;
use super::clan_membership;
use super::clan_name_or_empty;
use super::online_members;
use crate::db::DbCommand;
use crate::game_loop::clans::clan_of_or_zero;
use crate::game_loop::helpers::send_action_failed;
use crate::game_loop::helpers::send_message;
use crate::game_loop::helpers::send_sm_to_player as send_sm_with;
use crate::game_loop::helpers::send_to_client;
use crate::model::Player;
use crate::model::clan::{CL_PLEDGE_WAR, ClanWarDeclaration, SUBUNIT_ACADEMY};
use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;
use commons::network::PacketReader;
use commons::util::now_millis;

/// `RequestStartPledgeWar`'s cap on `getWarList().size()`.
const MAX_DECLARED_WARS: usize = 30;

/// CT_0 `Clan.isAtWarWith(other)`: `clan_id` has declared war on `other`.
pub(crate) fn has_declared_war_on(world: &World, clan_id: i32, other: i32) -> bool {
    clan_id != 0
        && other != 0
        && world
            .clan_wars
            .iter()
            .any(|w| w.declarer_id == clan_id && w.target_id == other)
}

/// Both clans have declared war on each other (CT_0's
/// `a.isAtWarWith(b) && b.isAtWarWith(a)`): the war that makes kills PvP and
/// both sides freely attackable.
pub(crate) fn mutual_war_between(world: &World, a: i32, b: i32) -> bool {
    has_declared_war_on(world, a, b) && has_declared_war_on(world, b, a)
}

/// Either clan has declared war on the other (the alliance-invite gate,
/// `leaderClan.isAtWarWith(target) || targetClan.isAtWarWith(leader)`).
pub(crate) fn any_war_between(world: &World, a: i32, b: i32) -> bool {
    has_declared_war_on(world, a, b) || has_declared_war_on(world, b, a)
}

/// CT_0 `Clan.getWarList()`: the clans `clan_id` has declared war on.
pub(crate) fn declared_war_targets(world: &World, clan_id: i32) -> Vec<i32> {
    world
        .clan_wars
        .iter()
        .filter(|w| w.declarer_id == clan_id)
        .map(|w| w.target_id)
        .collect()
}

/// CT_0 `Clan.getAttackerList()`: the clans that have declared war on
/// `clan_id`.
pub(crate) fn war_attackers(world: &World, clan_id: i32) -> Vec<i32> {
    world
        .clan_wars
        .iter()
        .filter(|w| w.target_id == clan_id)
        .map(|w| w.declarer_id)
        .collect()
}

/// CT_0 `Clan.isAtWar()`: the clan has declared war on someone (the pledge
/// windows' flag and the dissolve gate). Being declared on does not count.
pub(crate) fn clan_has_declared_war(world: &World, clan_id: i32) -> bool {
    world.clan_wars.iter().any(|w| w.declarer_id == clan_id)
}

/// CT_0 `Player.isAtWarWith(target)`: `player`'s clan has declared war on
/// `target`'s, neither of them an academy member. One-way: the quarter death
/// penalty and the NPC buffers ask it.
pub(crate) fn player_at_war_with(world: &World, player_oid: i32, target_oid: i32) -> bool {
    if academy::is_academy_member(world, player_oid)
        || academy::is_academy_member(world, target_oid)
    {
        return false;
    }
    has_declared_war_on(
        world,
        clan_of_or_zero(world, player_oid),
        clan_of_or_zero(world, target_oid),
    )
}

/// `ClanTable.restoreClanWars`: every stored declaration whose two clans
/// exist (Java logs and skips the others).
pub(crate) fn restore_clan_wars(
    world: &World,
    rows: Vec<ClanWarDeclaration>,
) -> Vec<ClanWarDeclaration> {
    rows.into_iter()
        .filter(|w| {
            let known =
                world.clans.contains_key(&w.declarer_id) && world.clans.contains_key(&w.target_id);
            if !known {
                tracing::warn!(
                    "restore clan wars: one of the clans is missing, clan1 {} clan2 {}",
                    w.declarer_id,
                    w.target_id
                );
            }
            known
        })
        .collect()
}

/// `ClanTable.destroyClan`'s war part: every declaration made by or on the
/// clan is forgotten (the rows go with the `DestroyClan` command).
pub(crate) fn forget_wars_of(world: &mut World, clan_id: i32) {
    world
        .clan_wars
        .retain(|w| w.declarer_id != clan_id && w.target_id != clan_id);
}

/// CT_0 `Player.getRelation(target)`'s war bits, `this` = the subject: when
/// neither side is in the academy subunit and the **viewer's** clan has
/// declared war on the subject's, one fist (`RELATION_1SIDED_WAR`); if the
/// subject's clan has declared back, both (`RELATION_MUTUAL_WAR`) as well.
pub(crate) fn war_relation_bits(world: &World, subject_oid: i32, viewer_oid: i32) -> i32 {
    const RELATION_MUTUAL_WAR: i32 = 0x8000;
    const RELATION_1SIDED_WAR: i32 = 0x10000;
    let pledge_type = |oid: i32| {
        world
            .objects
            .get_component::<Player>(&oid)
            .map_or(0, |p| p.pledge_type)
    };
    let subject_clan = clan_of_or_zero(world, subject_oid);
    let viewer_clan = clan_of_or_zero(world, viewer_oid);
    if subject_clan == 0
        || viewer_clan == 0
        || pledge_type(subject_oid) == SUBUNIT_ACADEMY
        || pledge_type(viewer_oid) == SUBUNIT_ACADEMY
        || !has_declared_war_on(world, viewer_clan, subject_clan)
    {
        return 0;
    }
    if has_declared_war_on(world, subject_clan, viewer_clan) {
        RELATION_1SIDED_WAR | RELATION_MUTUAL_WAR
    } else {
        RELATION_1SIDED_WAR
    }
}

/// `broadcastUserInfo()` to every online member of both clans; the relation
/// refresh carries the war fists to the onlookers.
fn broadcast_user_info_of_both(world: &mut World, clan_a: i32, clan_b: i32) {
    for clan_id in [clan_a, clan_b] {
        for oid in online_members(world, clan_id) {
            crate::game_loop::character::player_info::broadcast_user_info(world, oid);
            crate::game_loop::combat::pvp::broadcast_siege_relation(world, oid);
        }
    }
}

/// `ClanTable.storeClanWars(declarer, target)`: record the declaration, send
/// both clans their member list again, persist, and tell both clans.
pub(crate) fn store_clan_wars(world: &mut World, declarer: i32, target: i32) {
    if !has_declared_war_on(world, declarer, target) {
        world.clan_wars.push(ClanWarDeclaration {
            declarer_id: declarer,
            target_id: target,
        });
    }
    broadcast_clan_status(world, declarer);
    broadcast_clan_status(world, target);
    let _ = world.db.send(DbCommand::SaveClanWar { declarer, target });
    let declared = server_packets::system_message_with(
        sm_ids::A_CLAN_WAR_HAS_BEEN_DECLARED_AGAINST_THE_CLAN_S1_IF_YOU_ARE_KILLED_DURING_THE_CLAN_WAR_BY_MEMBERS_OF_THE_OPPOSING_CLAN_YOU_WILL_ONLY_LOSE_A_QUARTER_OF_THE_NORMAL_EXPERIENCE_FROM_DEATH,
        &[SmParam::Text(clan_name_or_empty(world, target))],
    );
    broadcast_to_clan(world, declarer, &declared);
    let warned = server_packets::system_message_with(
        sm_ids::THE_CLAN_S1_HAS_DECLARED_A_CLAN_WAR,
        &[SmParam::Text(clan_name_or_empty(world, declarer))],
    );
    broadcast_to_clan(world, target, &warned);
}

/// `ClanTable.deleteClanWars(declarer, target)`: only this declaration ends;
/// one the other clan made stays as a one-way war. Both clans get their
/// member list again and a message.
pub(crate) fn delete_clan_wars(world: &mut World, declarer: i32, target: i32) {
    world
        .clan_wars
        .retain(|w| !(w.declarer_id == declarer && w.target_id == target));
    broadcast_clan_status(world, declarer);
    broadcast_clan_status(world, target);
    let _ = world.db.send(DbCommand::DeleteClanWar { declarer, target });
    let stopped = server_packets::system_message_with(
        sm_ids::THE_WAR_AGAINST_S1_CLAN_HAS_BEEN_STOPPED,
        &[SmParam::Text(clan_name_or_empty(world, target))],
    );
    broadcast_to_clan(world, declarer, &stopped);
    let decided = server_packets::system_message_with(
        sm_ids::THE_CLAN_S1_HAS_DECIDED_TO_STOP_THE_WAR,
        &[SmParam::Text(clan_name_or_empty(world, declarer))],
    );
    broadcast_to_clan(world, target, &decided);
}

/// A system message and `ActionFailed`, the refusal shape of the war packets.
fn refuse(world: &World, client_id: u32, player: i32, message_id: i16, params: &[SmParam]) {
    send_sm_with(world, player, message_id, params);
    send_action_failed(world, client_id);
}

/// Whether the clan is level 3 or more with `AltClanMembersForWar` members.
fn can_wage_war(world: &World, clan_id: i32) -> bool {
    world.clans.get(&clan_id).is_some_and(|c| {
        c.level >= 3 && c.members.len() >= world.cfg.character.clan_members_for_war
    })
}

/// `RequestPledgeWarList` (ex 0x1E): tab 0 lists the clans we declared war
/// on, tab 1 the clans that declared war on us.
pub(crate) fn handle_request_pledge_war_list(world: &World, client_id: u32, ex_body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let mut r = PacketReader::new(ex_body);
    let _unk = r.read_i32();
    let tab = r.read_i32().unwrap_or(0);
    let Some((clan_id, _, _)) = clan_membership(world, player) else {
        return;
    };
    let ids = if tab == 0 {
        declared_war_targets(world, clan_id)
    } else {
        war_attackers(world, clan_id)
    };
    let names: Vec<String> = ids
        .iter()
        .filter_map(|id| world.clans.get(id).map(|c| c.name.clone()))
        .collect();
    send_to_client(
        world,
        client_id,
        server_packets::pledge_receive_war_list(tab, &names),
    );
}

/// `RequestStartPledgeWar` (0x03): declare war on a clan by name.
pub(crate) fn handle_request_start_pledge_war(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(name) = PacketReader::new(body).read_string() else {
        return;
    };
    let Some((clan_id, privs, _)) = clan_membership(world, player) else {
        return;
    };
    let Some(clan) = world.clans.get(&clan_id) else {
        return;
    };
    if !can_wage_war(world, clan_id) {
        refuse(
            world,
            client_id,
            player,
            sm_ids::A_CLAN_WAR_CAN_BE_DECLARED_ONLY_IF_THE_CLAN_IS_LEVEL_THREE_OR_ABOVE_AND_THE_NUMBER_OF_CLAN_MEMBERS_IS_FIFTEEN_OR_GREATER,
            &[],
        );
        return;
    }
    if !clan.has_privilege(player, privs, CL_PLEDGE_WAR) {
        refuse(
            world,
            client_id,
            player,
            sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT,
            &[],
        );
        return;
    }
    let own_dissolving = clan.dissolving_expiry_time > now_millis();
    let own_ally = clan.ally_id;
    let Some(target) = by_name(world, &name) else {
        refuse(
            world,
            client_id,
            player,
            sm_ids::A_CLAN_WAR_CANNOT_BE_DECLARED_AGAINST_A_CLAN_THAT_DOES_NOT_EXIST,
            &[],
        );
        return;
    };
    let target_id = target.id;
    let target_name = target.name.clone();
    if target_id == clan_id || target.dissolving_expiry_time > now_millis() || own_dissolving {
        refuse(
            world,
            client_id,
            player,
            sm_ids::THE_TARGET_FOR_DECLARATION_IS_WRONG,
            &[],
        );
        return;
    }
    if own_ally != 0 && own_ally == target.ally_id {
        refuse(
            world,
            client_id,
            player,
            sm_ids::A_DECLARATION_OF_CLAN_WAR_AGAINST_AN_ALLIED_CLAN_CAN_T_BE_MADE,
            &[],
        );
        return;
    }
    // A clan that declared first can always be answered.
    if !has_declared_war_on(world, target_id, clan_id) && !can_wage_war(world, target_id) {
        refuse(
            world,
            client_id,
            player,
            sm_ids::A_CLAN_WAR_CAN_BE_DECLARED_ONLY_IF_THE_CLAN_IS_LEVEL_THREE_OR_ABOVE_AND_THE_NUMBER_OF_CLAN_MEMBERS_IS_FIFTEEN_OR_GREATER,
            &[],
        );
        return;
    }
    if has_declared_war_on(world, clan_id, target_id) {
        refuse(
            world,
            client_id,
            player,
            sm_ids::YOU_HAVE_ALREADY_BEEN_AT_WAR_WITH_THE_S1_CLAN_5_DAYS_MUST_PASS_BEFORE_YOU_CAN_DECLARE_WAR_AGAIN,
            &[SmParam::Text(target_name)],
        );
        return;
    }
    if declared_war_targets(world, clan_id).len() >= MAX_DECLARED_WARS {
        refuse(
            world,
            client_id,
            player,
            sm_ids::A_DECLARATION_OF_WAR_AGAINST_MORE_THAN_30_CLANS_CAN_T_BE_MADE_AT_THE_SAME_TIME,
            &[],
        );
        return;
    }
    store_clan_wars(world, clan_id, target_id);
    broadcast_user_info_of_both(world, clan_id, target_id);
}

/// `RequestStopPledgeWar` (0x05): withdraw our own declaration. Free, but
/// refused while any online member has an attack stance.
pub(crate) fn handle_request_stop_pledge_war(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(name) = PacketReader::new(body).read_string() else {
        return;
    };
    let Some((clan_id, privs, _)) = clan_membership(world, player) else {
        return;
    };
    let Some(target_id) = by_name(world, &name).map(|c| c.id) else {
        send_message(world, client_id, "No such clan.");
        send_action_failed(world, client_id);
        return;
    };
    if !has_declared_war_on(world, clan_id, target_id) {
        send_message(world, client_id, "You aren't at war with this clan.");
        send_action_failed(world, client_id);
        return;
    }
    let has_priv = world
        .clans
        .get(&clan_id)
        .is_some_and(|c| c.has_privilege(player, privs, CL_PLEDGE_WAR));
    if !has_priv {
        send_sm_with(
            world,
            player,
            sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT,
            &[],
        );
        return;
    }
    let member_in_combat = online_members(world, clan_id)
        .iter()
        .any(|&oid| crate::game_loop::combat::has_attack_stance(world, oid));
    if member_in_combat {
        send_sm_with(
            world,
            player,
            sm_ids::A_CEASE_FIRE_DURING_A_CLAN_WAR_CAN_NOT_BE_CALLED_WHILE_MEMBERS_OF_YOUR_CLAN_ARE_ENGAGED_IN_BATTLE,
            &[],
        );
        return;
    }
    delete_clan_wars(world, clan_id, target_id);
    broadcast_user_info_of_both(world, clan_id, target_id);
}

/// `RequestSurrenderPledgeWar` (0x07): the same deletion as a stop, with a
/// "you have surrendered" line first. CT_0 checks neither the war privilege
/// nor the attack stance here, names the clan as typed in the message, and
/// sends no user info afterwards; all kept.
pub(crate) fn handle_request_surrender_pledge_war(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let Some(name) = PacketReader::new(body).read_string() else {
        return;
    };
    let Some((clan_id, _, _)) = clan_membership(world, player) else {
        return;
    };
    let Some(target_id) = by_name(world, &name).map(|c| c.id) else {
        send_message(world, client_id, "No such clan.");
        send_action_failed(world, client_id);
        return;
    };
    if !has_declared_war_on(world, clan_id, target_id) {
        send_message(world, client_id, "You aren't at war with this clan.");
        send_action_failed(world, client_id);
        return;
    }
    send_sm_with(
        world,
        player,
        sm_ids::YOU_HAVE_SURRENDERED_TO_THE_S1_CLAN,
        &[SmParam::Text(name)],
    );
    delete_clan_wars(world, clan_id, target_id);
}

/// `Player.doDie`'s clan reputation block, `pk` being the killer's acting
/// player: outside a PvP zone that is not also a siege zone, neither side in
/// the academy, a mutual war (or both in a siege) moves
/// `ReputationScorePerKill`. The killer's clan gains it while the victim's
/// clan has a positive score; then the victim's clan loses it while the
/// killer's clan, checked after its gain, has a positive score. The AntiFeed
/// check is not ported (`AntiFeedEnable` is off on this dist, where Java's
/// check passes).
pub(crate) fn reputation_on_player_kill(world: &mut World, pk: i32, victim: i32) {
    let in_zone = |oid: i32, kind| crate::game_loop::space::zones::has_zone_flag(world, oid, kind);
    let inside_pvp_zone = in_zone(victim, crate::data::zone_data::ZoneKind::Pvp);
    let inside_siege_zone = in_zone(victim, crate::data::zone_data::ZoneKind::Siege);
    if inside_pvp_zone && !inside_siege_zone {
        return;
    }
    if !world.objects.has_component::<Player>(&pk) {
        return;
    }
    let (pk_clan, victim_clan) = (clan_of_or_zero(world, pk), clan_of_or_zero(world, victim));
    if pk_clan == 0
        || victim_clan == 0
        || academy::is_academy_member(world, victim)
        || academy::is_academy_member(world, pk)
    {
        return;
    }
    let both_in_siege = crate::game_loop::combat::pvp::is_in_siege(world, victim)
        && crate::game_loop::combat::pvp::is_in_siege(world, pk);
    if !mutual_war_between(world, victim_clan, pk_clan) && !both_in_siege {
        return;
    }
    let per_kill = world.cfg.feature.reputation_score_per_kill;
    let score =
        |world: &World, clan_id: i32| world.clans.get(&clan_id).map_or(0, |c| c.reputation_score);
    if score(world, victim_clan) > 0 {
        add_clan_reputation(world, pk_clan, per_kill);
    }
    if score(world, pk_clan) > 0 {
        add_clan_reputation(world, victim_clan, -per_kill);
    }
}
