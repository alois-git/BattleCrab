//! The clan academy, for characters before their second class change.
//!
//! An academy member always has rank 9, cannot lead the clan and does not count in clan
//! wars. On the second class change the member graduates ([`graduate`]): the clan gets
//! reputation, and the character leaves the clan without the usual wait before joining
//! another one.
//!
//! The reward depends on the level at which the member joined, so `lvl_joined_academy` is
//! stored. It is above 0 exactly while the character is an academy member.
//!
//! A full member can be the sponsor of one academy member, the apprentice. Each of the two
//! stores the object id of the other.

use crate::game_loop::character::inventory;
use crate::game_loop::clans::clan_of;
use tracing::info;

use crate::db::DbCommand;
use crate::game_loop::helpers::send_sm_bare_to_player;
use crate::model::Player;
use crate::model::clan::SUBUNIT_ACADEMY;
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::world::World;

/// The Clan Academy Circlet, a gift for graduates.
const ACADEMY_CIRCLET: i32 = 8181;

pub(crate) fn is_academy_member(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.lvl_joined_academy > 0)
}

/// Whether the clan member (online or not) is an academy member, for the checks
/// that run against a roster row rather than a live player.
pub(crate) fn member_is_academy(world: &World, clan_id: i32, char_id: i32) -> bool {
    if is_academy_member(world, char_id) {
        return true;
    }
    world
        .clans
        .get(&clan_id)
        .and_then(|c| c.members.iter().find(|m| m.char_id == char_id))
        .is_some_and(|m| m.pledge_type == SUBUNIT_ACADEMY)
}

/// Notes the level at which a new academy member joined.
pub(crate) fn on_join(world: &mut World, player_oid: i32, pledge_type: i32) {
    if pledge_type != SUBUNIT_ACADEMY {
        return;
    }
    let level = world
        .objects
        .get_component::<Player>(&player_oid)
        .map(|p| p.level)
        .unwrap_or(0);
    set_academy_level(world, player_oid, level);
}

/// Clears the academy level and the link between sponsor and apprentice when a character
/// leaves the clan.
pub(crate) fn on_leave_clan(world: &mut World, player_oid: i32) {
    let (was_academy, apprentice, sponsor) = world
        .objects
        .get_component::<Player>(&player_oid)
        .map(|p| (p.lvl_joined_academy > 0, p.apprentice, p.sponsor))
        .unwrap_or((false, 0, 0));
    if was_academy {
        set_academy_level(world, player_oid, 0);
    }
    if apprentice != 0 || sponsor != 0 {
        clear_mentorship(world, player_oid, apprentice, sponsor);
    }
}

/// Sets the level at which the member joined the academy, in memory and in the database.
fn set_academy_level(world: &mut World, player_oid: i32, level: i32) {
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.lvl_joined_academy = level;
    }
    let _ = world.db.send(DbCommand::UpdateCharAcademyLevel {
        char_id: player_oid,
        lvl_joined_academy: level,
    });
}

/// Graduates an academy member: pays the clan, removes the member and gives the circlet.
/// Returns whether it happened.
///
/// Call it before the class changes, and only if the new class is one of the second class
/// change.
pub(crate) fn graduate(world: &mut World, player_oid: i32) -> bool {
    let (clan_id, joined_at, name) = match world.objects.get_component::<Player>(&player_oid) {
        Some(p) => (p.clan_id, p.lvl_joined_academy, p.name.clone()),
        None => return false,
    };
    if joined_at == 0 || clan_id == 0 || !world.clans.contains_key(&clan_id) {
        return false;
    }

    // The full reward for a member who joined at level 16 or lower, the least for level 39
    // or higher, and 20 points less per level in between.
    let cfg = &world.cfg.feature;
    let points = if joined_at <= 16 {
        cfg.complete_academy_max_points
    } else if joined_at >= 39 {
        cfg.complete_academy_min_points
    } else {
        cfg.complete_academy_max_points - (joined_at - 16) * 20
    };
    crate::game_loop::clans::add_clan_reputation(world, clan_id, points);

    set_academy_level(world, player_oid, 0);

    // "Clan member $s1 has been expelled." + the roster delete, to the clan.
    let expelled = server_packets::system_message_with(
        sm_ids::CLAN_MEMBER_S1_HAS_BEEN_EXPELLED,
        &[SmParam::Text(name.clone())],
    );
    crate::game_loop::clans::broadcast_to_clan(world, clan_id, &expelled);
    crate::game_loop::clans::broadcast_to_clan(
        world,
        clan_id,
        &server_packets::pledge_show_member_list_delete(&name),
    );

    // With an expiry of 0 the graduate may join another clan at once.
    crate::game_loop::clans::remove_clan_member_for_academy(world, clan_id, player_oid);

    send_sm_bare_to_player(
        world,
        player_oid,
        sm_ids::CONGRATULATIONS_YOU_WILL_NOW_GRADUATE_FROM_THE_CLAN_ACADEMY_AND_LEAVE_YOUR_CURRENT_CLAN_AS_A_GRADUATE_OF_THE_ACADEMY_YOU_CAN_IMMEDIATELY_JOIN_A_CLAN_AS_A_REGULAR_MEMBER_WITHOUT_BEING_SUBJECT_TO_ANY_PENALTIES,
    );
    // The graduation gift.
    let _ = inventory::add_inventory_item(world, player_oid, ACADEMY_CIRCLET, 1);

    info!("GameLoop: '{name}' graduated from clan {clan_id}'s academy (+{points} rep).");
    true
}

/// Both ends of the mentorship, written to memory and straight to the rows.
fn set_mentorship(world: &mut World, char_id: i32, apprentice: i32, sponsor: i32) {
    if let Some(p) = world.objects.get_component_mut::<Player>(&char_id) {
        p.apprentice = apprentice;
        p.sponsor = sponsor;
    }
    // The clan window also shows the pair for offline members, so the member list needs it
    // too.
    for clan in world.clans.values_mut() {
        if let Some(m) = clan.members.iter_mut().find(|m| m.char_id == char_id) {
            m.apprentice = apprentice;
            m.sponsor = sponsor;
        }
    }
    // Saved at once, because the two characters must always agree.
    let _ = world.db.send(DbCommand::UpdateCharApprenticeSponsor {
        char_id,
        apprentice,
        sponsor,
    });
}

/// Break the link from `player_oid`'s side, and from whichever partner it named.
fn clear_mentorship(world: &mut World, player_oid: i32, apprentice: i32, sponsor: i32) {
    set_mentorship(world, player_oid, 0, 0);
    for partner in [apprentice, sponsor] {
        if partner != 0 {
            set_mentorship(world, partner, 0, 0);
        }
    }
}

/// `RequestPledgeSetAcademyMaster`: links an academy member with a sponsor (`set` = 1) or
/// ends the link (0). The packet has two names in any order; the one in the academy is the
/// apprentice.
pub(crate) fn handle_set_academy_master(world: &mut World, client_id: u32, body: &[u8]) {
    use commons::network::PacketReader;

    let Some(player_oid) = world.player_oid(client_id) else {
        return;
    };
    let mut r = PacketReader::new(body);
    let (Some(set), Some(current_name), Some(target_name)) =
        (r.read_i32(), r.read_string(), r.read_string())
    else {
        return;
    };
    let Some(clan_id) = clan_of(world, player_oid) else {
        return;
    };
    // `ClanPrivilege.CL_APPRENTICE`.
    if !crate::game_loop::clans::has_clan_privilege(
        world,
        player_oid,
        crate::model::clan::CL_APPRENTICE,
    ) {
        send_sm_bare_to_player(
            world,
            player_oid,
            sm_ids::YOU_DO_NOT_HAVE_THE_RIGHT_TO_DISMISS_AN_APPRENTICE,
        );
        return;
    }
    let find = |world: &World, name: &str| -> Option<(i32, i32)> {
        world.clans.get(&clan_id).and_then(|c| {
            c.members
                .iter()
                .find(|m| m.name.eq_ignore_ascii_case(name))
                .map(|m| (m.char_id, m.pledge_type))
        })
    };
    let (Some(current), Some(target)) = (find(world, &current_name), find(world, &target_name))
    else {
        return;
    };
    // An apprentice is in the academy and a sponsor is not.
    if set != 0 && (current.1 == SUBUNIT_ACADEMY) == (target.1 == SUBUNIT_ACADEMY) {
        return;
    }
    let (apprentice, sponsor) = if current.1 == SUBUNIT_ACADEMY {
        (current.0, target.0)
    } else {
        (target.0, current.0)
    };
    let (apprentice_name, sponsor_name) = if apprentice == current.0 {
        (current_name.clone(), target_name.clone())
    } else {
        (target_name.clone(), current_name.clone())
    };

    // The clan's list also knows the links of members who are offline.
    let links_of = |world: &World, id: i32| -> (i32, i32) {
        world
            .clans
            .get(&clan_id)
            .and_then(|c| c.member(id))
            .map_or((0, 0), |m| (m.apprentice, m.sponsor))
    };
    if set == 0 && links_of(world, apprentice).1 != sponsor {
        return;
    }

    let message = if set == 0 {
        clear_mentorship(world, apprentice, links_of(world, apprentice).0, sponsor);
        set_mentorship(world, sponsor, 0, 0);
        server_packets::system_message_with(
            sm_ids::S2_CLAN_MEMBER_S1_S_APPRENTICE_HAS_BEEN_REMOVED,
            &[
                SmParam::Text(sponsor_name.clone()),
                SmParam::Text(apprentice_name.clone()),
            ],
        )
    } else {
        // Neither of the two may already have a sponsor or an apprentice.
        let (a_app, a_spon) = links_of(world, apprentice);
        let (s_app, s_spon) = links_of(world, sponsor);
        if a_spon != 0 || s_app != 0 || a_app != 0 || s_spon != 0 {
            crate::game_loop::clans::send_to_member(
                world,
                player_oid,
                server_packets::system_message_with(
                    sm_ids::S1_2,
                    &[SmParam::Text("Remove previous connections first.".into())],
                ),
            );
            return;
        }
        set_mentorship(world, apprentice, 0, sponsor);
        set_mentorship(world, sponsor, apprentice, 0);
        server_packets::system_message_with(
            sm_ids::S2_HAS_BEEN_DESIGNATED_AS_THE_APPRENTICE_OF_CLAN_MEMBER_S1,
            &[
                SmParam::Text(sponsor_name.clone()),
                SmParam::Text(apprentice_name.clone()),
            ],
        )
    };

    if player_oid != sponsor && player_oid != apprentice {
        crate::game_loop::clans::send_to_member(world, player_oid, message.clone());
    }
    crate::game_loop::clans::send_to_member(world, sponsor, message.clone());
    crate::game_loop::clans::send_to_member(world, apprentice, message);
}

/// Tells the sponsor or apprentice of a character that it logged in.
pub(crate) fn notify_partner_on_login(world: &mut World, player_oid: i32) {
    let (apprentice, sponsor, name) = match world.objects.get_component::<Player>(&player_oid) {
        Some(p) => (p.apprentice, p.sponsor, p.name.clone()),
        None => return,
    };
    if sponsor != 0 {
        let msg = server_packets::system_message_with(
            sm_ids::YOUR_APPRENTICE_S1_HAS_LOGGED_IN,
            &[SmParam::Text(name)],
        );
        crate::game_loop::clans::send_to_member(world, sponsor, msg);
    } else if apprentice != 0 {
        let msg = server_packets::system_message_with(
            sm_ids::YOUR_SPONSOR_S1_HAS_LOGGED_IN,
            &[SmParam::Text(name)],
        );
        crate::game_loop::clans::send_to_member(world, apprentice, msg);
    }
}

/// The name of the member's apprentice or sponsor for the clan window, or an empty text.
pub(crate) fn partner_name(world: &World, clan_id: i32, char_id: i32) -> String {
    let (apprentice, sponsor) = match world.objects.get_component::<Player>(&char_id) {
        Some(p) => (p.apprentice, p.sponsor),
        // For an offline member the clan's member list has the link.
        None => world
            .clans
            .get(&clan_id)
            .and_then(|c| c.members.iter().find(|m| m.char_id == char_id))
            .map_or((0, 0), |m| (m.apprentice, m.sponsor)),
    };
    let partner = if apprentice != 0 { apprentice } else { sponsor };
    if partner == 0 {
        return String::new();
    }
    world
        .clans
        .get(&clan_id)
        .and_then(|c| c.members.iter().find(|m| m.char_id == partner))
        .map(|m| m.name.clone())
        // The linked character is not in the clan any more.
        .unwrap_or_else(|| "Error".to_string())
}
