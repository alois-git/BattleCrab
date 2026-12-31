//! Packets about clans and alliances.

use crate::model::clan_hall::HallFunction;
use commons::network::PacketWriter;

use super::opcodes;
use crate::model::clan::{Clan, ClanMember, SUBUNIT_ACADEMY};

/// What the clan window shows besides the [`Clan`] itself: the clan hall, its place among
/// all clans by reputation (0 if it is not in the first 99), and whether this clan has
/// declared war on another one.
#[derive(Debug, Clone, Copy, Default)]
pub struct ClanExtras {
    pub hideout_id: i32,
    pub rank: i32,
    pub at_war: bool,
}

/// The status block shared by `PledgeShowInfoUpdate`, `PledgeShowMemberListAll`
/// and `GMViewPledgeInfo`: crest … at-war.
fn write_clan_status(w: &mut PacketWriter, clan: &Clan, extras: ClanExtras) {
    w.write_i32(clan.crest_id);
    w.write_i32(clan.level);
    w.write_i32(clan.castle_id);
    w.write_i32(extras.hideout_id);
    w.write_i32(extras.rank);
    w.write_i32(clan.reputation_score);
    // The client shows that the clan is being dissolved.
    w.write_i32(if clan.dissolving_expiry_time > 0 {
        3
    } else {
        0
    });
    w.write_i32(0);
    w.write_i32(clan.ally_id);
    w.write_string(&clan.ally_name);
    w.write_i32(clan.ally_crest_id);
    w.write_i32(i32::from(extras.at_war));
}

/// The new data of the clan (0x88), after a change of its level, reputation, castle, hall
/// or alliance.
pub fn pledge_show_info_update(clan: &Clan, extras: ClanExtras) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PLEDGE_SHOW_INFO_UPDATE);
    w.write_i32(clan.id);
    write_clan_status(&mut w, clan, extras);
    w.into_bytes()
}

/// The names of a clan and its alliance (0x83), as the answer to `RequestPledgeInfo`.
pub fn pledge_info(clan: &Clan) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PLEDGE_INFO);
    w.write_i32(clan.id);
    w.write_string(&clan.name);
    w.write_string(&clan.ally_name);
    w.into_bytes()
}

/// The leader, crest and alliance of the clan (0xCD). Sent after the list of members when
/// entering the world.
pub fn pledge_status_changed(clan: &Clan) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PLEDGE_STATUS_CHANGED);
    w.write_i32(clan.leader_id);
    w.write_i32(clan.id);
    w.write_i32(clan.crest_id);
    w.write_i32(clan.ally_id);
    w.write_i32(clan.ally_crest_id);
    w.write_i32(0);
    w.write_i32(0);
    w.into_bytes()
}

/// The members of the main clan, without those in its units (0x53). A member who is offline
/// is sent with sex and race 1.
pub fn pledge_show_member_list_all(
    clan: &Clan,
    extras: ClanExtras,
    objects: &crate::store::EntityStore,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PLEDGE_SHOW_MEMBER_LIST_ALL);
    w.write_i32(0); // main pledge
    w.write_i32(clan.id);
    w.write_i32(0); // pledge type
    w.write_string(&clan.name);
    w.write_string(clan.leader_name());
    write_clan_status(&mut w, clan, extras);
    let main: Vec<&ClanMember> = clan.members.iter().filter(|m| m.pledge_type == 0).collect();
    w.write_i32(main.len() as i32);
    for m in main {
        w.write_string(&m.name);
        w.write_i32(m.level);
        w.write_i32(m.class_id);
        match objects.get_component::<crate::model::Player>(&m.char_id) {
            Some(_) => {
                w.write_i32(m.sex);
                w.write_i32(m.race);
                w.write_i32(m.char_id);
            }
            None => {
                w.write_i32(1);
                w.write_i32(1);
                w.write_i32(0);
            }
        }
        w.write_i32(i32::from(m.sponsor != 0));
    }
    w.into_bytes()
}

/// All packets for the clan window: the members of the main clan, then each unit and its
/// members. The caller also sends `UserInfo`.
pub fn pledge_show_member_list_all_burst(
    clan: &Clan,
    extras: ClanExtras,
    objects: &crate::store::EntityStore,
) -> Vec<Vec<u8>> {
    let mut out = vec![pledge_show_member_list_all(clan, extras, objects)];
    let mut units: Vec<_> = clan.sub_pledges.values().collect();
    units.sort_by_key(|sp| sp.id);
    for sp in units {
        let leader = if sp.id == SUBUNIT_ACADEMY || sp.leader_id == 0 {
            ""
        } else {
            clan.member(sp.leader_id).map_or("", |m| m.name.as_str())
        };
        out.push(pledge_receive_sub_pledge_created(sp.id, &sp.name, leader));
    }
    for m in clan.members.iter().filter(|m| m.pledge_type != 0) {
        let online = objects.has_component::<crate::model::Player>(&m.char_id);
        out.push(pledge_show_member_list_add(m, online));
    }
    out
}

/// The level and online state of one member (0x54). Only a member of the academy can have a
/// sponsor.
pub fn pledge_show_member_list_update(m: &ClanMember, online: bool) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PLEDGE_SHOW_MEMBER_LIST_UPDATE);
    w.write_string(&m.name);
    w.write_i32(m.level);
    w.write_i32(m.class_id);
    w.write_i32(m.sex);
    w.write_i32(m.race);
    if online {
        w.write_i32(m.char_id);
        w.write_i32(m.pledge_type);
    } else {
        w.write_i32(0);
        w.write_i32(0);
    }
    w.write_i32(i32::from(
        m.pledge_type == SUBUNIT_ACADEMY && m.sponsor != 0,
    ));
    w.into_bytes()
}

/// Asks a player to join the clan (0x32). `sub_pledge_name` is the name of the unit, or
/// `None` for the main clan. The packet then has the name of the unit, its type and the
/// name of the clan. For the academy the clan's name replaces that of the unit.
pub fn ask_join_pledge(
    requestor_oid: i32,
    sub_pledge_name: Option<&str>,
    pledge_type: i32,
    pledge_name: &str,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::ASK_JOIN_PLEDGE);
    w.write_i32(requestor_oid);
    if let Some(sub) = sub_pledge_name {
        w.write_string(if pledge_type > 0 { sub } else { pledge_name });
    }
    if pledge_type != 0 {
        w.write_i32(pledge_type);
    }
    w.write_string(pledge_name);
    w.into_bytes()
}

/// Tells a player which clan they have joined (0x33).
pub fn join_pledge(clan_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::JOIN_PLEDGE);
    w.write_i32(clan_id);
    w.into_bytes()
}

/// Adds a member to the clan window (0x55).
pub fn pledge_show_member_list_add(m: &ClanMember, online: bool) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PLEDGE_SHOW_MEMBER_LIST_ADD);
    w.write_string(&m.name);
    w.write_i32(m.level);
    w.write_i32(m.class_id);
    w.write_i32(0);
    w.write_i32(1);
    w.write_i32(if online { m.char_id } else { 0 });
    w.write_i32(m.pledge_type);
    w.into_bytes()
}

/// Removes a member from the clan window (0x56).
pub fn pledge_show_member_list_delete(name: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PLEDGE_SHOW_MEMBER_LIST_DELETE);
    w.write_string(name);
    w.into_bytes()
}

/// Empties the clan window (0x82). It has no content.
pub fn pledge_show_member_list_delete_all() -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PLEDGE_SHOW_MEMBER_LIST_DELETE_ALL);
    w.into_bytes()
}

/// The skills of the clan as `(id, level)` (0xFE 0x39).
pub fn pledge_skill_list(skills: &[(i32, i32)]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::PLEDGE_SKILL_LIST);
    w.write_i32(skills.len() as i32);
    for &(id, level) in skills {
        w.write_i32(id);
        w.write_i32(level);
    }
    w.into_bytes()
}

/// The clan has learned a skill (0xFE 0x3A).
pub fn pledge_skill_list_add(skill_id: i32, level: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::PLEDGE_SKILL_LIST_ADD);
    w.write_i32(skill_id);
    w.write_i32(level);
    w.into_bytes()
}

/// Shows a GM the clan of a player (0x90). `viewer_name` is the name of that player.
pub fn gm_view_pledge_info(
    clan: &Clan,
    extras: ClanExtras,
    viewer_name: &str,
    objects: &crate::store::EntityStore,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::GM_VIEW_PLEDGE_INFO);
    w.write_string(viewer_name);
    w.write_i32(clan.id);
    w.write_i32(0);
    w.write_string(&clan.name);
    w.write_string(clan.leader_name());
    write_clan_status(&mut w, clan, extras);
    w.write_i32(clan.members.len() as i32);
    for m in &clan.members {
        let online = objects.has_component::<crate::model::Player>(&m.char_id);
        w.write_string(&m.name);
        w.write_i32(m.level);
        w.write_i32(m.class_id);
        w.write_i32(m.sex);
        w.write_i32(m.race);
        w.write_i32(if online { m.char_id } else { 0 });
        w.write_i32(0); // which unit of the clan
    }
    w.into_bytes()
}

/// The rights of one clan rank (0x30), for the window in which the leader changes them.
pub fn manage_pledge_power(privs: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::MANAGE_PLEDGE_POWER);
    w.write_i32(0);
    w.write_i32(0);
    w.write_i32(privs);
    w.into_bytes()
}

/// The ranks of the clan (0xFE 0x3B). The second number of each is always 0.
pub fn pledge_power_grade_list(ranks: &[i32]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::PLEDGE_POWER_GRADE_LIST);
    w.write_i32(ranks.len() as i32);
    for &rank in ranks {
        w.write_i32(rank);
        w.write_i32(0); // party
    }
    w.into_bytes()
}

/// The rank of a member and the rights of that rank (0xFE 0x3C).
pub fn pledge_receive_power_info(power_grade: i32, name: &str, privs: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::PLEDGE_RECEIVE_POWER_INFO);
    w.write_i32(power_grade);
    w.write_string(name);
    w.write_i32(privs);
    w.into_bytes()
}

/// The details of one clan member (0xFE 0x3D). `unit_name` is the name of the clan or of
/// the member's unit, and `partner_name` that of the sponsor or academy member.
pub fn pledge_receive_member_info(m: &ClanMember, unit_name: &str, partner_name: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::PLEDGE_RECEIVE_MEMBER_INFO);
    w.write_i32(m.pledge_type);
    w.write_string(&m.name);
    w.write_string(&m.title);
    w.write_i32(m.power_grade);
    w.write_string(unit_name);
    w.write_string(partner_name);
    w.into_bytes()
}

/// The wars of the clan (0xFE 0x3E). Tab 0 has the clans it declared war on, and tab 1
/// those that declared war on it. The number of the tab follows each name twice.
pub fn pledge_receive_war_list(tab: i32, clan_names: &[String]) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::PLEDGE_RECEIVE_WAR_LIST);
    w.write_i32(tab);
    w.write_i32(0); // page
    w.write_i32(clan_names.len() as i32);
    for name in clan_names {
        w.write_string(name);
        w.write_i32(tab);
        w.write_i32(tab);
    }
    w.into_bytes()
}

/// Asks a clan leader to join an alliance (0xA8). The text is the name of the alliance.
pub fn ask_join_ally(requestor_oid: i32, ally_name: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::ASK_JOIN_ALLIANCE);
    w.write_i32(requestor_oid);
    w.write_string(ally_name);
    w.into_bytes()
}

/// The alliance window (0xB4): its name, how many members it has and how many are online,
/// its leader, and one row for each clan.
pub fn alliance_info(
    ally_name: &str,
    total: i32,
    online: i32,
    leader_clan: &str,
    leader_player: &str,
    clans: &[(String, i32, String, i32, i32)],
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::ALLIANCE_INFO);
    w.write_string(ally_name);
    w.write_i32(total);
    w.write_i32(online);
    w.write_string(leader_clan);
    w.write_string(leader_player);
    w.write_i32(clans.len() as i32);
    for (name, level, leader, c_total, c_online) in clans {
        w.write_string(name);
        w.write_i32(0);
        w.write_i32(*level);
        w.write_string(leader);
        w.write_i32(*c_total);
        w.write_i32(*c_online);
    }
    w.into_bytes()
}

/// One unit of the clan (0xFE 0x3F). `leader_name` is empty for the academy and for a unit
/// without a leader.
pub fn pledge_receive_sub_pledge_created(pledge_id: i32, name: &str, leader_name: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::PLEDGE_RECEIVE_SUB_PLEDGE_CREATED);
    w.write_i32(1);
    w.write_i32(pledge_id);
    w.write_string(name);
    w.write_string(leader_name);
    w.into_bytes()
}

/// Crest id + length-prefixed bitmap (`0` length for a missing crest).
fn write_crest(w: &mut PacketWriter, crest_id: i32, data: Option<&[u8]>) {
    w.write_i32(crest_id);
    match data {
        Some(d) => {
            w.write_i32(d.len() as i32);
            w.write_bytes(d);
        }
        None => w.write_i32(0),
    }
}

/// The small crest of a clan (0x6C), as the answer to `RequestPledgeCrest`.
pub fn pledge_crest(crest_id: i32, data: Option<&[u8]>) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::PLEDGE_CREST);
    write_crest(&mut w, crest_id, data);
    w.into_bytes()
}

/// The crest of an alliance (0xAE), as the answer to `RequestAllyCrest`.
pub fn ally_crest(crest_id: i32, data: Option<&[u8]>) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::ALLIANCE_CREST);
    write_crest(&mut w, crest_id, data);
    w.into_bytes()
}

/// The large crest of a clan (0xFE 0x28), in one packet.
pub fn ex_pledge_emblem(crest_id: i32, data: Option<&[u8]>) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::EX);
    w.write_i16(opcodes::EX_PLEDGE_EMBLEM);
    w.write_i32(0);
    write_crest(&mut w, crest_id, data);
    w.into_bytes()
}

/// `ClanHallDecoration`: the furniture of a clan hall. `depth_of` tells how richly
/// a function is decorated, 0 for one that the hall does not have.
pub fn clan_hall_decoration(hall_id: i32, depth_of: impl Fn(HallFunction) -> u8) -> Vec<u8> {
    let slots = [
        Some(HallFunction::HpRecovery),
        Some(HallFunction::MpRecovery),
        None,
        Some(HallFunction::ExpRecovery),
        Some(HallFunction::Teleport),
        None,
        Some(HallFunction::Curtains),
        None,
        Some(HallFunction::SupportMagic),
        None,
        Some(HallFunction::Fixtures),
        Some(HallFunction::ItemCreation),
    ];
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::AGIT_DECO_INFO);
    w.write_i32(hall_id);
    for function in slots {
        w.write_u8(function.map_or(0, &depth_of));
    }
    w.into_bytes()
}
