//! Clan wars. A clan declares war on another one, and that alone is one-sided. Only when
//! the other clan has declared war too can both freely attack each other.
//!
//! A declaration stays until the clan that made it stops the war or surrenders, or until
//! one of the clans is gone.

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
use crate::model::clan::{CL_PLEDGE_WAR, ClanWarDeclaration, SUBUNIT_ACADEMY, StoredClanWar};
use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;
use commons::network::PacketReader;
use commons::util::now_millis;

const MAX_DECLARED_WARS: usize = 30;

pub(crate) fn has_declared_war_on(world: &World, clan_id: i32, other: i32) -> bool {
    clan_id != 0
        && other != 0
        && world
            .clan_wars
            .iter()
            .any(|w| w.declarer_id == clan_id && w.target_id == other)
}

/// Whether both clans have declared war on each other. Only then can their members freely
/// attack each other.
pub(crate) fn mutual_war_between(world: &World, a: i32, b: i32) -> bool {
    has_declared_war_on(world, a, b) && has_declared_war_on(world, b, a)
}

/// Whether one of the two clans has declared war on the other.
pub(crate) fn any_war_between(world: &World, a: i32, b: i32) -> bool {
    has_declared_war_on(world, a, b) || has_declared_war_on(world, b, a)
}

/// The clans on which this clan has declared war.
pub(crate) fn declared_war_targets(world: &World, clan_id: i32) -> Vec<i32> {
    world
        .clan_wars
        .iter()
        .filter(|w| w.declarer_id == clan_id)
        .map(|w| w.target_id)
        .collect()
}

/// The clans that have declared war on this clan.
pub(crate) fn war_attackers(world: &World, clan_id: i32) -> Vec<i32> {
    world
        .clan_wars
        .iter()
        .filter(|w| w.target_id == clan_id)
        .map(|w| w.declarer_id)
        .collect()
}

/// Whether the clan has declared war on anyone. Being the target of a war does not count.
pub(crate) fn clan_has_declared_war(world: &World, clan_id: i32) -> bool {
    world.clan_wars.iter().any(|w| w.declarer_id == clan_id)
}

/// Whether the player's clan has declared war on the target's clan. Academy members do not
/// count.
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

/// Takes over the wars from the database, without those of clans that do not exist any more.
pub(crate) fn restore_clan_wars(world: &mut World, rows: Vec<StoredClanWar>) {
    world.clan_wars.clear();
    world.stopped_clan_wars.clear();
    for row in rows {
        let war = row.declaration;
        if !world.clans.contains_key(&war.declarer_id) || !world.clans.contains_key(&war.target_id)
        {
            tracing::warn!(
                "restore clan wars: one of the clans is missing, clan1 {} clan2 {}",
                war.declarer_id,
                war.target_id
            );
            continue;
        }
        match row.can_declare_again_at_millis {
            Some(time) => {
                world.stopped_clan_wars.insert(war, time);
            }
            None => world.clan_wars.push(war),
        }
    }
}

/// Forgets all wars of a destroyed clan. The database deletes them with the clan.
pub(crate) fn forget_wars_of(world: &mut World, clan_id: i32) {
    world
        .clan_wars
        .retain(|w| w.declarer_id != clan_id && w.target_id != clan_id);
    world
        .stopped_clan_wars
        .retain(|w, _| w.declarer_id != clan_id && w.target_id != clan_id);
}

/// Whether the clan stopped a war against the other one a short time ago and cannot declare
/// it again yet.
fn must_wait_for_same_war(world: &World, declarer_id: i32, target_id: i32) -> bool {
    let war = ClanWarDeclaration {
        declarer_id,
        target_id,
    };
    world
        .stopped_clan_wars
        .get(&war)
        .is_some_and(|&can_declare_again_at| can_declare_again_at > now_millis())
}

/// The swords that the viewer sees next to the name of `subject`: one if the viewer's clan
/// has declared war on the subject's clan, and both if the war is mutual. Academy members
/// have none.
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

fn broadcast_user_info_of_both(world: &mut World, clan_a: i32, clan_b: i32) {
    for clan_id in [clan_a, clan_b] {
        for oid in online_members(world, clan_id) {
            crate::game_loop::character::player_info::broadcast_user_info(world, oid);
            crate::game_loop::combat::pvp::broadcast_siege_relation(world, oid);
        }
    }
}

/// Saves a declaration of war and tells both clans.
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

/// Ends the war that `declarer` has declared. If the other clan has declared war too, that
/// one goes on. The clan has to wait some days before it can declare this war again.
pub(crate) fn delete_clan_wars(world: &mut World, declarer: i32, target: i32) {
    let days_to_wait = i64::from(world.cfg.character.days_before_same_clan_war);
    let can_declare_again_at_millis =
        now_millis() + days_to_wait * crate::game_loop::time::MILLIS_PER_DAY;
    let war = ClanWarDeclaration {
        declarer_id: declarer,
        target_id: target,
    };
    world
        .stopped_clan_wars
        .insert(war, can_declare_again_at_millis);
    world
        .clan_wars
        .retain(|w| !(w.declarer_id == declarer && w.target_id == target));
    broadcast_clan_status(world, declarer);
    broadcast_clan_status(world, target);
    let _ = world.db.send(DbCommand::StopClanWar {
        declarer,
        target,
        can_declare_again_at_millis,
    });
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
    match war_target(world, player, clan_id, privs, &name) {
        Ok(target_id) => {
            store_clan_wars(world, clan_id, target_id);
            broadcast_user_info_of_both(world, clan_id, target_id);
        }
        Err((message_id, clan_name)) => {
            let params: Vec<SmParam> = clan_name.into_iter().map(SmParam::Text).collect();
            refuse(world, client_id, player, message_id, &params);
        }
    }
}

/// The clan with this name if war can be declared on it. Otherwise the message that says why
/// not, and the clan name that belongs into it.
fn war_target(
    world: &World,
    player: i32,
    clan_id: i32,
    privs: i32,
    name: &str,
) -> Result<i32, (i16, Option<String>)> {
    let refusal = |message_id: i16| Err((message_id, None));
    let has_privilege = world
        .clans
        .get(&clan_id)
        .is_some_and(|c| c.has_privilege(player, privs, CL_PLEDGE_WAR));
    if !has_privilege {
        return refusal(sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT);
    }
    let (Some(clan), Some(target)) = (world.clans.get(&clan_id), by_name(world, name)) else {
        return refusal(sm_ids::A_CLAN_WAR_CANNOT_BE_DECLARED_AGAINST_A_CLAN_THAT_DOES_NOT_EXIST);
    };
    if target.id == clan_id {
        return refusal(sm_ids::FOOL_YOU_CANNOT_DECLARE_WAR_AGAINST_YOUR_OWN_CLAN);
    }
    if declared_war_targets(world, clan_id).len() >= MAX_DECLARED_WARS {
        return refusal(
            sm_ids::A_DECLARATION_OF_WAR_AGAINST_MORE_THAN_30_CLANS_CAN_T_BE_MADE_AT_THE_SAME_TIME,
        );
    }
    if !can_wage_war(world, clan_id) {
        return refusal(sm_ids::A_CLAN_WAR_CAN_BE_DECLARED_ONLY_IF_THE_CLAN_IS_LEVEL_THREE_OR_ABOVE_AND_THE_NUMBER_OF_CLAN_MEMBERS_IS_FIFTEEN_OR_GREATER);
    }
    // A clan that declared first can always be answered.
    if !has_declared_war_on(world, target.id, clan_id) && !can_wage_war(world, target.id) {
        return Err((sm_ids::THE_CLAN_S1_CANNOT_DECLARE_A_CLAN_WAR_BECAUSE_THEIR_CLAN_IS_LESS_THAN_LEVEL_THREE_AND_OR_THEY_DO_NOT_HAVE_ENOUGH_MEMBERS, Some(target.name.clone())));
    }
    if clan.ally_id != 0 && clan.ally_id == target.ally_id {
        return refusal(sm_ids::A_DECLARATION_OF_CLAN_WAR_AGAINST_AN_ALLIED_CLAN_CAN_T_BE_MADE);
    }
    let now = now_millis();
    if clan.dissolving_expiry_time > now || target.dissolving_expiry_time > now {
        return refusal(
            sm_ids::A_CLAN_WAR_CAN_NOT_BE_DECLARED_AGAINST_A_CLAN_THAT_IS_BEING_DISSOLVED,
        );
    }
    if has_declared_war_on(world, clan_id, target.id) {
        return refusal(sm_ids::WAR_HAS_ALREADY_BEEN_DECLARED_AGAINST_THAT_CLAN_BUT_I_LL_MAKE_NOTE_THAT_YOU_REALLY_DON_T_LIKE_THEM);
    }
    if must_wait_for_same_war(world, clan_id, target.id) {
        return Err((sm_ids::YOU_HAVE_ALREADY_BEEN_AT_WAR_WITH_THE_S1_CLAN_5_DAYS_MUST_PASS_BEFORE_YOU_CAN_DECLARE_WAR_AGAIN, Some(target.name.clone())));
    }
    Ok(target.id)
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
        send_action_failed(world, client_id);
        return;
    };
    let has_priv = world
        .clans
        .get(&clan_id)
        .is_some_and(|c| c.has_privilege(player, privs, CL_PLEDGE_WAR));
    if !has_priv {
        let message_id = sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_DO_THAT;
        refuse(world, client_id, player, message_id, &[]);
        return;
    }
    if !has_declared_war_on(world, clan_id, target_id) {
        let message_id = sm_ids::YOU_ARE_NOT_INVOLVED_IN_A_CLAN_WAR_2;
        refuse(world, client_id, player, message_id, &[]);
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

/// `RequestSurrenderPledgeWar` (0x07): ends the war like a stop, but with the message that
/// the clan surrendered. Any member can do it, and even in combat.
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

/// Moves reputation between the clans after a player killed another one in a mutual war or
/// in a siege. It does not happen in a PvP zone outside sieges, or if one of the two is in
/// the academy.
///
/// The killer's clan only gains if the victim's clan has a positive reputation, and the
/// victim's clan only loses if the killer's clan has one.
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
