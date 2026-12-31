use super::broadcast_clan_status;
use crate::db::DbCommand;
use crate::game_loop::admin::refresh_skill_list;
use crate::game_loop::helpers;
use crate::game_loop::siege::SIEGE_CLAN_MIN_LEVEL;
use crate::model::Player;
use crate::model::clan::{ALL_CLAN_PRIVILEGES, LEADER_RANK, default_rank_of_unit};
use crate::model::components::skills::ClanSkills;
use crate::model::skill::active_buff::ActiveBuff;
use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;

/// The clan's member object-ids that are currently online (leader included).
pub(crate) fn online_members(world: &World, clan_id: i32) -> Vec<i32> {
    let Some(clan) = world.clans.get(&clan_id) else {
        return Vec::new();
    };
    clan.members
        .iter()
        .map(|m| m.char_id)
        .filter(|&oid| helpers::client_for_player(world, oid).is_some())
        .collect()
}

// --- Clan skills (pledge skill tree): `//give_clan_skills` + login re-apply ---

/// Clan skills only work while the clan has reputation, and some require a social rank.
fn member_qualifies_for_clan_skill(
    world: &World,
    clan_id: i32,
    member_oid: i32,
    skill_id: i32,
    level: i32,
) -> bool {
    if world
        .clans
        .get(&clan_id)
        .is_none_or(|c| c.reputation_score <= 0)
    {
        return false;
    }
    let Some(req) = world
        .data
        .pledge_skill_trees
        .social_class_of(skill_id, level)
    else {
        return true;
    };
    let clan_rank = world
        .clans
        .get(&clan_id)
        .map(|c| c.pledge_class_of(member_oid))
        .unwrap_or(0);
    let status_rank = world
        .objects
        .get_component::<Player>(&member_oid)
        .map_or(0, Player::minimum_social_rank);
    i32::from(clan_rank.max(status_rank)) + 1 >= i32::from(req)
}

/// Gives a member the effect of a clan skill, as a permanent buff without an icon. It is
/// not saved with the character. A lower level of the same skill is replaced.
fn apply_clan_skill_to_member(world: &mut World, member_oid: i32, skill_id: i32, level: i32) {
    let existing = world
        .objects
        .get_component::<ClanSkills>(&member_oid)
        .and_then(|c| c.0.get(&skill_id).copied());
    if existing == Some(level) {
        return;
    }
    if existing.is_some() {
        // Drop the old level's passive buff before re-adding (EffectList single slot).
        crate::game_loop::skills::effects::handle_buff_expire(world, member_oid, skill_id);
    }
    if let Some(c) = world.objects.get_component_mut::<ClanSkills>(&member_oid) {
        c.0.insert(skill_id, level);
    }
    let effects = world
        .data
        .skill_data
        .get(skill_id, level)
        .map(|s| s.stat_modifier_effects())
        .unwrap_or_default();
    if effects.is_empty() {
        return; // known for the skill list, but nothing to fold into stats
    }
    let buff = ActiveBuff::passive_pump(skill_id, level, effects);
    apply_permanent_passive_buff(world, member_oid, buff);
}

/// Adds the bonuses of a passive clan skill to a member. Such a skill has no icon.
fn apply_permanent_passive_buff(world: &mut World, oid: i32, buff: ActiveBuff) {
    crate::game_loop::stats::context::with_stat_ctx(world, oid, |ctx| ctx.apply(buff));
    // The maximum HP, MP and CP are computed separately.
    crate::game_loop::skills::effects::recompute_max_vitals(world, oid);
    crate::game_loop::character::player_info::broadcast_user_info(world, oid);
}

/// The clan's full skill set as an `(id, level)` list (for `PledgeSkillList`).
pub(crate) fn clan_skill_pairs(world: &World, clan_id: i32) -> Vec<(i32, i32)> {
    world
        .clans
        .get(&clan_id)
        .map(|c| c.skills.iter().map(|(&k, &v)| (k, v)).collect())
        .unwrap_or_default()
}

/// Gives a member all clan skills that the member qualifies for, and sends the skill lists.
pub(crate) fn apply_clan_skills_to_member(world: &mut World, clan_id: i32, member_oid: i32) {
    let mut applied = false;
    for (id, level) in clan_skill_pairs(world, clan_id) {
        if member_qualifies_for_clan_skill(world, clan_id, member_oid, id, level) {
            apply_clan_skill_to_member(world, member_oid, id, level);
            applied = true;
        }
    }
    if applied {
        on_clan_skills_changed(world, member_oid);
    }
    // The skill tab of the clan window.
    if let Some(cid) = helpers::client_for_player(world, member_oid) {
        let pkt = server_packets::pledge_skill_list(&clan_skill_pairs(world, clan_id));
        helpers::send_to_client(world, cid, pkt);
    }
}

fn on_clan_skills_changed(world: &mut World, member_oid: i32) {
    crate::game_loop::skills::effects::refresh_passive_traits(world, member_oid);
    refresh_skill_list(world, member_oid);
}

/// Computes the social rank again after the noble or hero status has changed, and updates
/// the clan skills and worn items that depend on it.
pub(crate) fn refresh_social_rank(world: &mut World, player_oid: i32) {
    let Some(player) = world.objects.get_component::<Player>(&player_oid) else {
        return;
    };
    let (clan_id, old_rank) = (player.clan_id, player.pledge_class);
    let clan_rank = world
        .clans
        .get(&clan_id)
        .map_or(0, |clan| clan.pledge_class_of(player_oid));
    let Some(player) = world.objects.get_component_mut::<Player>(&player_oid) else {
        return;
    };
    player.set_clan_rank(clan_rank);
    if player.pledge_class == old_rank {
        return;
    }
    if world.clans.contains_key(&clan_id)
        && !crate::game_loop::olympiad::matches::in_match(world, player_oid)
    {
        remove_clan_skills_above_rank(world, clan_id, player_oid);
        apply_clan_skills_to_member(world, clan_id, player_oid);
    }
    crate::game_loop::items::check_item_restriction(world, player_oid);
}

fn remove_clan_skills_above_rank(world: &mut World, clan_id: i32, member_oid: i32) {
    let held: Vec<(i32, i32)> = world
        .objects
        .get_component::<ClanSkills>(&member_oid)
        .map(|skills| skills.0.iter().map(|(&id, &level)| (id, level)).collect())
        .unwrap_or_default();
    for (id, level) in held {
        if member_qualifies_for_clan_skill(world, clan_id, member_oid, id, level) {
            continue;
        }
        crate::game_loop::skills::effects::handle_buff_expire(world, member_oid, id);
        if let Some(skills) = world.objects.get_component_mut::<ClanSkills>(&member_oid) {
            skills.0.remove(&id);
        }
    }
    on_clan_skills_changed(world, member_oid);
}

/// The skills that a clan leader gets for sieges.
const SEAL_OF_RULER: i32 = 246;
const BUILD_HEADQUARTERS: i32 = 247;
const BUILD_ADVANCED_HEADQUARTERS: i32 = 326;
const OUTPOST_CONSTRUCTION: i32 = 844;
const OUTPOST_DEMOLITION: i32 = 845;

/// Gives the leader the siege skills if the clan has at least level
/// [`SIEGE_CLAN_MIN_LEVEL`]. They are not saved.
pub(crate) fn apply_siege_skills_to_leader(world: &mut World, clan_id: i32, member_oid: i32) {
    let Some(clan) = world.clans.get(&clan_id) else {
        return;
    };
    if clan.leader_id != member_oid || clan.level < SIEGE_CLAN_MIN_LEVEL {
        return;
    }
    let has_castle = clan.castle_id > 0;
    let is_noble = world
        .objects
        .get_component::<Player>(&member_oid)
        .is_some_and(|p| p.is_noble);
    let mut ids = vec![SEAL_OF_RULER, BUILD_HEADQUARTERS];
    if is_noble {
        ids.push(BUILD_ADVANCED_HEADQUARTERS);
    }
    if has_castle {
        ids.extend([OUTPOST_CONSTRUCTION, OUTPOST_DEMOLITION]);
    }
    for id in ids {
        apply_clan_skill_to_member(world, member_oid, id, 1);
    }
    on_clan_skills_changed(world, member_oid);
}

/// Takes the siege skills away after the clan fell below the level or got a new leader.
pub(crate) fn remove_siege_skills_from_leader(world: &mut World, member_oid: i32) {
    let Some(skills) = world.objects.get_component_mut::<ClanSkills>(&member_oid) else {
        return;
    };
    for id in [
        SEAL_OF_RULER,
        BUILD_HEADQUARTERS,
        BUILD_ADVANCED_HEADQUARTERS,
        OUTPOST_CONSTRUCTION,
        OUTPOST_DEMOLITION,
    ] {
        skills.0.remove(&id);
    }
    on_clan_skills_changed(world, member_oid);
}

/// Takes all clan skills from a member who leaves the clan.
pub(crate) fn remove_clan_skills_from_member(world: &mut World, member_oid: i32) {
    let ids: Vec<i32> = world
        .objects
        .get_component::<ClanSkills>(&member_oid)
        .map(|c| c.0.keys().copied().collect())
        .unwrap_or_default();
    if ids.is_empty() {
        return;
    }
    for id in ids {
        crate::game_loop::skills::effects::handle_buff_expire(world, member_oid, id);
    }
    if let Some(c) = world.objects.get_component_mut::<ClanSkills>(&member_oid) {
        c.0.clear();
    }
    on_clan_skills_changed(world, member_oid);
}

/// Turns the clan skills of all online members on or off, after the reputation of the clan
/// has risen above 0 or fallen to 0.
pub(super) fn switch_clan_skills(world: &mut World, clan_id: i32, active: bool) {
    let message = if active {
        sm_ids::CLAN_SKILLS_WILL_NOW_BE_ACTIVATED_SINCE_THE_CLAN_S_REPUTATION_SCORE_IS_0_OR_HIGHER
    } else {
        sm_ids::SINCE_THE_CLAN_REPUTATION_SCORE_HAS_DROPPED_TO_0_OR_LOWER_YOUR_CLAN_SKILL_S_WILL_BE_DE_ACTIVATED
    };
    for oid in online_members(world, clan_id) {
        helpers::send_sm_bare_to_player(world, oid, message);
        if !active {
            remove_clan_skills_from_member(world, oid);
        } else if !crate::game_loop::olympiad::in_match(world, oid) {
            apply_clan_skills_to_member(world, clan_id, oid);
        }
    }
}

/// Makes another member the leader of the clan.
pub(crate) fn force_new_leader(world: &mut World, clan_id: i32, new_leader: i32) -> bool {
    let Some(old_leader) = world.clans.get(&clan_id).map(|c| c.leader_id) else {
        return false;
    };
    if old_leader == new_leader {
        return false;
    }
    if world
        .objects
        .get_component::<Player>(&old_leader)
        .is_some_and(Player::is_flying)
    {
        crate::game_loop::admin::mounts::dismount(world, old_leader);
    }
    remove_siege_skills_from_leader(world, old_leader);
    if let Some(c) = world.clans.get_mut(&clan_id) {
        c.leader_id = new_leader;
        c.new_leader_id = 0;
    }
    let _ = world.db.send(DbCommand::UpdateClanLeader {
        clan_id,
        leader_id: new_leader,
    });
    // The leader belongs to the main clan and cannot be the captain of a unit.
    super::membership::vacate_units_led_by(world, clan_id, new_leader);
    super::ranks::store_unit_and_rank(world, clan_id, new_leader, 0, LEADER_RANK);
    let old_leader_rank = default_rank_of_unit(0);
    super::ranks::store_unit_and_rank(world, clan_id, old_leader, 0, old_leader_rank);
    let old_leader_privs = world
        .clans
        .get(&clan_id)
        .map_or(0, |c| c.rank_privs_of(old_leader_rank));
    for (oid, is_leader) in [(old_leader, false), (new_leader, true)] {
        let clan_privs = if is_leader {
            ALL_CLAN_PRIVILEGES
        } else {
            old_leader_privs
        };
        // Both the old and the new leader get a new social rank.
        let clan_rank = world
            .clans
            .get(&clan_id)
            .map_or(0, |c| c.pledge_class_of(oid));
        if let Some(p) = world.objects.get_component_mut::<Player>(&oid) {
            p.clan_leader = is_leader;
            p.clan_privs = clan_privs;
            p.set_clan_rank(clan_rank);
        } else {
            let _ = world.db.send(DbCommand::UpdateCharClan {
                char_id: oid,
                clan_id,
                clan_privs,
            });
        }
        if world.objects.has_component::<Player>(&oid) {
            // Some items can only be worn with a certain rank.
            crate::game_loop::items::check_item_restriction(world, oid);
            crate::game_loop::character::player_info::broadcast_user_info(world, oid);
        }
    }
    apply_siege_skills_to_leader(world, clan_id, new_leader);
    broadcast_clan_status(world, clan_id);
    let name = world
        .clans
        .get(&clan_id)
        .map(|c| c.leader_name().to_string())
        .unwrap_or_default();
    for oid in online_members(world, clan_id) {
        helpers::send_sm_to_player(
            world,
            oid,
            sm_ids::CLAN_LORD_PRIVILEGES_HAVE_BEEN_TRANSFERRED_TO_S1,
            &[SmParam::Text(name.clone())],
        );
    }
    true
}

/// Adds a skill to the clan, saves it and gives it to every online member who qualifies.
pub(crate) fn add_clan_skill(world: &mut World, clan_id: i32, skill_id: i32, level: i32) {
    if let Some(c) = world.clans.get_mut(&clan_id) {
        c.skills.insert(skill_id, level);
    }
    let name = world
        .data
        .skill_data
        .get(skill_id, level)
        .map(|s| s.name.clone())
        .unwrap_or_default();
    let _ = world.db.send(DbCommand::SaveClanSkill {
        clan_id,
        skill_id,
        skill_level: level,
        skill_name: name,
    });
    for oid in online_members(world, clan_id) {
        if !member_qualifies_for_clan_skill(world, clan_id, oid, skill_id, level) {
            continue;
        }
        apply_clan_skill_to_member(world, oid, skill_id, level);
        helpers::send_to_player(
            world,
            oid,
            server_packets::pledge_skill_list_add(skill_id, level),
        );
        helpers::send_sm_to_player(
            world,
            oid,
            sm_ids::THE_CLAN_SKILL_S1_HAS_BEEN_ADDED,
            &[SmParam::SkillName {
                id: skill_id,
                level,
            }],
        );
        refresh_skill_list(world, oid);
    }
}

/// Gives the clan every skill its level allows, and the squad skills if `include_squad` is
/// set. Returns how many skills the clan has now.
pub(crate) fn give_clan_skills(world: &mut World, clan_id: i32, include_squad: bool) -> usize {
    let clan_level = world.clans.get(&clan_id).map(|c| c.level).unwrap_or(0);

    let current: std::collections::HashMap<i32, i32> = world
        .clans
        .get(&clan_id)
        .map(|c| c.skills.clone())
        .unwrap_or_default();
    let to_add =
        world
            .data
            .pledge_skill_trees
            .max_pledge_skills(clan_level, &current, include_squad);
    for &(skill_id, level) in &to_add {
        add_clan_skill(world, clan_id, skill_id, level);
    }
    // Also covers skills that the clan already had but a member did not have yet.
    for oid in online_members(world, clan_id) {
        apply_clan_skills_to_member(world, clan_id, oid);
    }
    let pkt = server_packets::pledge_skill_list(&clan_skill_pairs(world, clan_id));
    for oid in online_members(world, clan_id) {
        helpers::send_to_player(world, oid, pkt.clone());
    }
    // The number of all clan skills, not only of the new ones.
    world
        .clans
        .get(&clan_id)
        .map(|c| c.skills.len())
        .unwrap_or(0)
}
