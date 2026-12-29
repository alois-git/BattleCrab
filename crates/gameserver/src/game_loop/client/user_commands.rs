//! `BypassUserCmd` (0xB3) — the client `/command` bar — routed to ports of
//! `handlers/usercommandhandlers/*` (G15.5). Unknown ids answer the Java
//! GM-only "not implemented" message.
//!
//! Every handler CT_0 registers is ported: `/loc` 0, `/unstuck` 52,
//! `/mount` 61, `/dismount` 62, `/time` 77, `/partyinfo` 81, the clan-war lists
//! 88/89/90, the command-channel trio 93/96/97, `/siegestatus` 99,
//! `/clanpenalty` 100 and `/olympiadstat` 109.

use crate::game_loop::clans::clan_of;
use crate::game_loop::helpers::{send_message, send_npc_html, send_sm_to_client as send_sm};
use crate::game_loop::{helpers, npc, skills};

use crate::model::components::combat::Casting;
use crate::model::components::space::Position;
use crate::network::client_packets as cp;
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::session::ClientSession;
use crate::world::World;

/// `Util.checkIfInRange(200, this, pet, true)` — how close the mount must be.
const MOUNT_RANGE: f64 = 200.0;

const USER_CMD_LOC: i32 = 0;
const USER_CMD_UNSTUCK: i32 = 52;
/// `usercommandhandlers/Mount.java` — `/mount` (id 61): ride the summoned pet.
const USER_CMD_MOUNT: i32 = 61;
/// `usercommandhandlers/Dismount.java` — `/dismount` (id 62).
const USER_CMD_DISMOUNT: i32 = 62;
const USER_CMD_TIME: i32 = 77;
const USER_CMD_PARTY_INFO: i32 = 81;
/// `ClanWarsList` — 88 attack list, 89 under-attack list. Its third id (90) is
/// shadowed by `InstanceZone` (see the module docs).
const USER_CMD_CLAN_WAR_ATTACK: i32 = 88;
const USER_CMD_CLAN_WAR_UNDER_ATTACK: i32 = 89;
const USER_CMD_CLAN_WAR_LIST: i32 = 90;
const USER_CMD_CHANNEL_DELETE: i32 = 93;
const USER_CMD_CHANNEL_LEAVE: i32 = 96;
const USER_CMD_CHANNEL_INFO: i32 = 97;
const USER_CMD_SIEGE_STATUS: i32 = 99;
const USER_CMD_CLAN_PENALTY: i32 = 100;
const USER_CMD_OLYMPIAD_STAT: i32 = 109;

/// The 5-minute escape (`SkillData.getSkill(2099, 1)`) and the GM 1-second
/// escape (2100) — both `SELF`-targeted static skills with the
/// `Escape TOWN` effect.
const ESCAPE_SKILL_ID: i32 = 2099;
const GM_ESCAPE_SKILL_ID: i32 = 2100;

pub(crate) fn handle_bypass_user_cmd(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(command_id) = cp::social::read_user_command(body) else {
        return;
    };
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };

    match command_id {
        USER_CMD_LOC => loc(world, client_id, object_id),
        USER_CMD_UNSTUCK => unstuck(world, client_id, object_id),
        // Java `Dismount.useUserCommand` -> `player.dismount()` (only when
        // riding; silently ignored otherwise, same as Java's isRentedPet=false
        // + isMounted=false fallthrough).
        USER_CMD_DISMOUNT => crate::game_loop::admin::mounts::dismount(world, object_id),
        USER_CMD_MOUNT => mount(world, client_id, object_id),
        USER_CMD_TIME => time(world, client_id),
        USER_CMD_PARTY_INFO => party_info(world, client_id, object_id),
        USER_CMD_CLAN_WAR_ATTACK | USER_CMD_CLAN_WAR_UNDER_ATTACK | USER_CMD_CLAN_WAR_LIST => {
            clan_wars_list(world, client_id, object_id, command_id)
        }
        USER_CMD_CHANNEL_DELETE => channel_delete(world, client_id, object_id),
        USER_CMD_CHANNEL_LEAVE => channel_leave(world, client_id, object_id),
        USER_CMD_CHANNEL_INFO => channel_info(world, client_id, object_id),
        USER_CMD_SIEGE_STATUS => siege_status(world, client_id, object_id),
        USER_CMD_CLAN_PENALTY => clan_penalty(world, client_id, object_id),
        USER_CMD_OLYMPIAD_STAT => olympiad_stat(world, client_id, object_id),
        _ => {
            // `BypassUserCmd.runImpl`'s missing-handler branch: GMs get told,
            // players get silence.
            let is_gm = world
                .objects
                .get_component::<crate::model::Player>(&object_id)
                .is_some_and(|p| p.is_gm(&world.data));
            if is_gm {
                send_message(
                    world,
                    client_id,
                    &format!("User commandID {command_id} not implemented yet."),
                );
            }
        }
    }
}

/// Port of `usercommandhandlers/Loc.java`: the map region's `locId` is itself
/// the "Current location: $s1 / $s2 / $s3 (near …)" system-message id.
/// Simplifications: no `RespawnZone` redirect (zone type unported), and the
/// three coordinate params are always attached — every `locId` this dist's
/// mapregion files reference is a 3-param location message (Java checks
/// `getParamCount() == 3` against its message table, which isn't ported).
fn loc(world: &World, client_id: u32, object_id: i32) {
    let Some(pos) = world.objects.get_component::<Position>(&object_id) else {
        return;
    };
    let loc_id = world
        .data
        .map_region
        .region_at(pos.x, pos.y)
        .map(|r| r.loc_id)
        .unwrap_or(0);
    if loc_id > 0 {
        let packet = server_packets::system_message_with(
            loc_id as i16,
            &[
                SmParam::Int(pos.x),
                SmParam::Int(pos.y),
                SmParam::Int(pos.z),
            ],
        );
        helpers::send_to_client(world, client_id, packet);
    } else {
        let line = format!("Current location: {}, {}, {}", pos.x, pos.y, pos.z);
        helpers::send_message(world, client_id, &line);
    }
}

/// Port of `usercommandhandlers/Unstuck.java`: cast the escape skill and let
/// its `Escape TOWN` effect do the teleport on landing. Skipped guards
/// (systems don't exist): jail, faction, mute, combat
/// flag, `isMovementDisabled` beyond death.
fn unstuck(world: &mut World, client_id: u32, object_id: i32) {
    if crate::game_loop::olympiad::in_match(world, object_id)
        || crate::game_loop::olympiad::is_observing(world, object_id)
        || crate::game_loop::space::observation::is_observing(world, object_id)
    {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::AT_THE_CURRENT_TIME_THE_UNSTUCK_COMMAND_CANNOT_BE_USED_PLEASE_SEND_IN_A_PETITION,
        );
        return;
    }
    // `isCastingNow || isAlikeDead || cannotEscape` → refuse silently (Java returns false).
    if world.objects.has_component::<Casting>(&object_id)
        || helpers::is_dead(world, object_id)
        || skills::abnormal::cannot_escape(world, object_id)
    {
        return;
    }
    let (is_gm, interval) = {
        let Some(p) = world
            .objects
            .get_component::<crate::model::Player>(&object_id)
        else {
            return;
        };
        (p.is_gm(&world.data), world.cfg.character.unstuck_interval)
    };

    if is_gm {
        // GM: the stock 1-second escape.
        if let Some(skill) = skills::skill_by_id(world, GM_ESCAPE_SKILL_ID, 1) {
            skills::cast::start_casting(
                world,
                client_id,
                object_id,
                &skill,
                object_id,
                skills::cast::CastOrigin::Skill,
            );
        } else {
            send_message(world, client_id, "You use Escape: 1 second.");
        }
        return;
    }
    let Some(mut skill) = skills::skill_by_id(world, ESCAPE_SKILL_ID, 1) else {
        return;
    };
    if interval == 300 {
        // The stock 5-minute skill matches the config — cast unmodified.
        skills::cast::start_casting(
            world,
            client_id,
            object_id,
            &skill,
            object_id,
            skills::cast::CastOrigin::Skill,
        );
        return;
    }
    // Custom interval (30 s on this dist): Java forces the cast time via
    // `SkillCaster.castSkill(..., unstuckTimer)`. The skill is static
    // (`isMagic=2`), so the overridden hitTime is used verbatim.
    let unstuck_ms = interval * 1000;
    skill.hit_time = unstuck_ms;
    // The cast goes FIRST. Java's `SkillCaster.castSkill` runs phase 0
    // synchronously (`skillCaster.run()`), so `startCasting`'s YOU_USE_S1 +
    // SetupGauge reach the client *before* the handler's own chat line — the
    // player reads "You use Escape (5-minute)." (the client's own name for
    // skill 2099; the 5 minutes is a lie, the forced hit time is 30 s) and
    // then "You use Escape: 30 seconds." Sending the chat line first inverts
    // the pair.
    skills::cast::start_casting(
        world,
        client_id,
        object_id,
        &skill,
        object_id,
        skills::cast::CastOrigin::Skill,
    );
    // ...and the chat line is gated on the cast having started: Java answers a
    // null `SkillCaster` with ActionFailed + `setIntention(AI_INTENTION_ACTIVE)`
    // and *no* message, so a refused escape never claims to have worked.
    // `start_casting` returns `()`, but it is the only thing that adds
    // `Casting` and the guard at the top of this fn already proved the slot
    // was empty — so the component is the "cast started" signal.
    if !world.objects.has_component::<Casting>(&object_id) {
        helpers::send_action_failed(world, client_id);
        world
            .objects
            .remove_component::<crate::model::components::combat::Intent>(&object_id);
        return;
    }
    if interval > 100 {
        send_message(
            world,
            client_id,
            &format!("You use Escape: {} minutes.", unstuck_ms / 60000),
        );
    } else {
        send_message(
            world,
            client_id,
            &format!("You use Escape: {} seconds.", unstuck_ms / 1000),
        );
    }
}

/// Port of `usercommandhandlers/Time.java` — the in-game clock, in the client's
/// own "current time is $s1:$s2" message (a night variant of the same string).
/// `DisplayServerTime`'s extra line is config-gated off on this dist.
fn time(world: &World, client_id: u32) {
    let (message, hour, minute) = time_message(commons::util::now_millis());
    // Java pads the minutes to two digits and passes both as *strings*.
    let packet =
        server_packets::system_message_with(message, &[SmParam::Text(hour), SmParam::Text(minute)]);
    helpers::send_to_client(world, client_id, packet);
}

/// The message id and the two string params `/time` sends for `now_millis`:
/// the hour, the zero-padded minute, and the night variant of the string after
/// dark (Java `GameTimeTaskManager.isNight()`).
pub(in crate::game_loop) fn time_message(now_millis: i64) -> (i16, String, String) {
    let t = crate::game_loop::upkeep::game_time::game_time_minutes_at(now_millis);
    let message = if crate::game_loop::upkeep::game_time::is_night_at(now_millis) {
        sm_ids::THE_CURRENT_TIME_IS_S1_S2_IN_THE_NIGHT
    } else {
        sm_ids::THE_CURRENT_TIME_IS_S1_S2_IN_THE_DAY
    };
    (
        message,
        ((t / 60) % 24).to_string(),
        format!("{:02}", t % 60),
    )
}

/// Port of `usercommandhandlers/PartyInfo.java`: the header, the loot rule (only
/// when in a party), and Java's trailing blank line.
fn party_info(world: &World, client_id: u32, object_id: i32) {
    use crate::model::party::LootRule;

    let mut messages = vec![sm_ids::PARTY_INFORMATION];
    if let Some(rule) = crate::game_loop::party::command_channel::party_id_of(world, object_id)
        .and_then(|id| world.parties.get(&id))
        .map(|p| p.distribution)
    {
        messages.push(match rule {
            LootRule::FindersKeepers => sm_ids::LOOTING_METHOD_FINDERS_KEEPERS,
            LootRule::Random => sm_ids::LOOTING_METHOD_RANDOM,
            LootRule::RandomIncludingSpoil => sm_ids::LOOTING_METHOD_RANDOM_INCLUDING_SPOIL,
            LootRule::ByTurn => sm_ids::LOOTING_METHOD_BY_TURN,
            LootRule::ByTurnIncludingSpoil => sm_ids::LOOTING_METHOD_BY_TURN_INCLUDING_SPOIL,
        });
    }
    messages.push(sm_ids::EMPTY_3);
    for id in messages {
        send_sm(world, client_id, id, &[]);
    }
}

/// Port of `usercommandhandlers/ClanWarsList.java` (ids 88/89 — 90 is shadowed,
/// see the module docs). Java's SQL reads the war rows and excludes the mutual
/// ones; the port filters `World.clan_wars` the same way. Each row is one
/// system message naming the other clan, with its alliance when it has one.
fn clan_wars_list(world: &World, client_id: u32, object_id: i32, command_id: i32) {
    let Some(clan_id) = clan_of(world, object_id) else {
        send_sm(world, client_id, sm_ids::NOT_JOINED_IN_ANY_CLAN, &[]);
        return;
    };
    // Java's three queries: 88 one-way wars we declared, 89 one-way wars
    // declared on us, 90 mutual wars (`clan2 IN (SELECT clan1 …)`).
    let declared = |a: i32, b: i32| crate::game_loop::clans::wars::has_declared_war_on(world, a, b);
    let others: Vec<i32> = world
        .clan_wars
        .iter()
        .filter_map(|w| match command_id {
            USER_CMD_CLAN_WAR_ATTACK
                if w.declarer_id == clan_id && !declared(w.target_id, clan_id) =>
            {
                Some(w.target_id)
            }
            USER_CMD_CLAN_WAR_UNDER_ATTACK
                if w.target_id == clan_id && !declared(clan_id, w.declarer_id) =>
            {
                Some(w.declarer_id)
            }
            USER_CMD_CLAN_WAR_LIST
                if w.declarer_id == clan_id && declared(w.target_id, clan_id) =>
            {
                Some(w.target_id)
            }
            _ => None,
        })
        .collect();

    let header = match command_id {
        USER_CMD_CLAN_WAR_ATTACK => sm_ids::CLANS_YOU_VE_DECLARED_WAR_ON,
        USER_CMD_CLAN_WAR_UNDER_ATTACK => sm_ids::CLANS_THAT_HAVE_DECLARED_WAR_ON_YOU,
        _ => sm_ids::WAR_LIST,
    };
    send_sm(world, client_id, header, &[]);
    for other in others {
        let Some(clan) = world.clans.get(&other) else {
            continue;
        };
        let packet = if clan.ally_id > 0 {
            server_packets::system_message_with(
                sm_ids::S1_S2_ALLIANCE,
                &[
                    SmParam::Text(clan.name.clone()),
                    SmParam::Text(clan.ally_name.clone()),
                ],
            )
        } else {
            server_packets::system_message_with(
                sm_ids::S1_NO_ALLIANCE_EXISTS,
                &[SmParam::Text(clan.name.clone())],
            )
        };
        helpers::send_to_client(world, client_id, packet);
    }
    send_sm(world, client_id, sm_ids::EMPTY_3, &[]);
}

/// Port of `usercommandhandlers/ChannelDelete.java`: only the channel leader,
/// who must also lead their own party, may disband it.
fn channel_delete(world: &mut World, client_id: u32, object_id: i32) {
    let Some(cc_id) = leading_channel(world, object_id) else {
        return;
    };
    crate::game_loop::party::command_channel::broadcast_sm_to_cc(
        world,
        cc_id,
        sm_ids::THE_COMMAND_CHANNEL_HAS_BEEN_DISBANDED,
        &[],
    );
    crate::game_loop::party::command_channel::disband_channel(world, cc_id);
    let _ = client_id;
}

/// Port of `usercommandhandlers/ChannelLeave.java`: a *party* leader takes their
/// party out of the channel.
fn channel_leave(world: &mut World, client_id: u32, object_id: i32) {
    let party_id = crate::game_loop::party::command_channel::party_id_of(world, object_id);
    let is_party_leader = party_id
        .and_then(|id| world.parties.get(&id))
        .is_some_and(|p| p.leader() == object_id);
    if !is_party_leader {
        send_sm(
            world,
            client_id,
            sm_ids::ONLY_A_PARTY_LEADER_CAN_CHOOSE_THE_OPTION_TO_LEAVE_A_CHANNEL,
            &[],
        );
        return;
    }
    let party_id = party_id.expect("checked above");
    let Some(cc_id) = crate::game_loop::party::command_channel::cc_id_of_party(world, party_id)
    else {
        return;
    };
    let leader_name = helpers::player_name_or_empty(world, object_id);
    // Java: the leaving party's leader is told, and the channel is told whose
    // party left — both *before* the party is unhooked.
    send_sm(
        world,
        client_id,
        sm_ids::YOU_HAVE_QUIT_THE_COMMAND_CHANNEL,
        &[],
    );
    crate::game_loop::party::command_channel::broadcast_sm_to_cc(
        world,
        cc_id,
        sm_ids::S1_S_PARTY_HAS_LEFT_THE_COMMAND_CHANNEL,
        &[SmParam::PlayerName(leader_name)],
    );
    crate::game_loop::party::command_channel::remove_party_from_channel(world, cc_id, party_id);
}

/// Port of `usercommandhandlers/ChannelInfo.java` — the channel roster window.
/// Silent when the player isn't in a channel (Java returns false).
fn channel_info(world: &World, client_id: u32, object_id: i32) {
    let Some(cc_id) = crate::game_loop::party::command_channel::party_id_of(world, object_id)
        .and_then(|party_id| {
            crate::game_loop::party::command_channel::cc_id_of_party(world, party_id)
        })
    else {
        return;
    };
    let Some(cc) = world.command_channels.get(&cc_id) else {
        return;
    };
    let parties: Vec<(String, i32, i32)> = cc
        .parties
        .iter()
        .filter_map(|party_id| world.parties.get(party_id))
        .map(|p| {
            let leader = p.leader();
            let name = world
                .objects
                .get_component::<crate::model::Player>(&leader)
                .map(|pl| pl.name.clone())
                .unwrap_or_default();
            (name, leader, p.members.len() as i32)
        })
        .collect();
    let leader_name = world
        .objects
        .get_component::<crate::model::Player>(&cc.leader)
        .map(|p| p.name.clone())
        .unwrap_or_default();
    let member_count = parties.iter().map(|(_, _, n)| n).sum::<i32>();
    let packet =
        server_packets::ex_multi_party_command_channel_info(&leader_name, member_count, &parties);
    helpers::send_to_client(world, client_id, packet);
}

/// The command channel this player leads — Java's compound guard for
/// `/channeldelete`: in a party, leading it, in a channel, and leading that.
fn leading_channel(world: &World, object_id: i32) -> Option<u32> {
    let party_id = crate::game_loop::party::command_channel::party_id_of(world, object_id)?;
    if world.parties.get(&party_id)?.leader() != object_id {
        return None;
    }
    let cc_id = crate::game_loop::party::command_channel::cc_id_of_party(world, party_id)?;
    world
        .command_channels
        .get(&cc_id)
        .filter(|cc| cc.is_leader(object_id))
        .map(|_| cc_id)
}

/// Port of `usercommandhandlers/SiegeStatus.java`: a noble clan leader whose
/// clan is attacking or defending a running siege sees where each online member
/// stands relative to the battlefield.
///
/// The kill/death counters are Java's `Clan.getSiegeKills()`/`getSiegeDeaths()`,
/// which **nothing in this build ever increments** (`increaseSiegeKills` has no
/// caller), so the page reports 0/0 there exactly as Java does.
fn siege_status(world: &World, client_id: u32, object_id: i32) {
    let refuse = |world: &World| {
        send_sm(
            world,
            client_id,
            sm_ids::ONLY_A_CLAN_LEADER_THAT_IS_A_NOBLESSE_CAN_VIEW_THE_SIEGE_WAR_STATUS_WINDOW_DURING_A_SIEGE_WAR,
            &[],
        );
    };
    let Some(player) = world
        .objects
        .get_component::<crate::model::Player>(&object_id)
    else {
        return;
    };
    let (clan_id, is_noble, is_leader) = (player.clan_id, player.is_noble, player.clan_leader);
    if !is_noble || !is_leader || clan_id == 0 {
        refuse(world);
        return;
    }
    // The first running siege this clan is registered in, either side.
    let Some(castle_id) = world
        .sieges
        .values()
        .filter(|s| s.in_progress)
        .find(|s| {
            s.clans.iter().any(|c| {
                c.clan_id == clan_id
                    && matches!(
                        c.kind,
                        crate::model::siege::SiegeClanType::Attacker
                            | crate::model::siege::SiegeClanType::Defender
                            | crate::model::siege::SiegeClanType::Owner
                    )
            })
        })
        .map(|s| s.castle_id)
    else {
        refuse(world);
        return;
    };
    let Some(page) = crate::data::htm_cache::read_htm_for(
        world,
        object_id,
        format!("{}data/html/siege/siege_status.htm", world.data.root),
    ) else {
        return;
    };
    let mut rows = String::new();
    for (name, inside) in online_clan_members(world, clan_id, castle_id) {
        rows.push_str(&format!(
            "<tr><td width=170>{name}</td><td width=100>{}</td></tr>",
            if inside {
                "In the siege zone"
            } else {
                "Not in the siege zone"
            }
        ));
    }
    let page = page
        .replace("%kill_count%", "0")
        .replace("%death_count%", "0")
        .replace("%member_list%", &rows);
    send_npc_html(world, client_id, 0, &page);
}

/// Every online member of `clan_id` with whether they stand in **this castle's**
/// siege zone (Java `siege.getCastle().getZone().isInsideZone(member)`).
fn online_clan_members(world: &World, clan_id: i32, castle_id: i32) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    for session in world.clients.values() {
        let ClientSession::InGame(s) = session else {
            continue;
        };
        let oid = s.player_object_id();
        let Some(p) = world.objects.get_component::<crate::model::Player>(&oid) else {
            continue;
        };
        if p.clan_id != clan_id {
            continue;
        }
        let inside = world
            .objects
            .get_component::<Position>(&oid)
            .is_some_and(|pos| {
                world.data.zone_data.zones_at(pos.x, pos.y, pos.z).any(|z| {
                    z.kind == crate::data::zone_data::ZoneKind::Siege && z.castle_id == castle_id
                })
            });
        out.push((p.name.clone(), inside));
    }
    out
}

/// Port of `usercommandhandlers/ClanPenalty.java` — the clan penalty table,
/// built as raw html (Java composes the same string inline).
fn clan_penalty(world: &World, client_id: u32, object_id: i32) {
    let now = commons::util::now_millis();
    let Some(player) = world
        .objects
        .get_component::<crate::model::Player>(&object_id)
    else {
        return;
    };
    let mut rows = String::new();
    let mut penalty = false;
    let add = |label: &str, expiry: i64, rows: &mut String| {
        if expiry > now {
            rows.push_str(&format!(
                "<td width=170>{label}</td><td width=100 align=center>{}</td>",
                commons::util::format_date(crate::game_loop::time::wall_clock(expiry))
            ));
            true
        } else {
            false
        }
    };
    penalty |= add(
        "Unable to join a clan.",
        player.clan_join_expiry_time,
        &mut rows,
    );
    penalty |= add(
        "Unable to create a clan.",
        player.clan_create_expiry_time,
        &mut rows,
    );
    let clan_penalty_expiry = world
        .clans
        .get(&player.clan_id)
        .map_or(0, |c| c.char_penalty_expiry_time);
    penalty |= add(
        "Unable to invite a clan member.",
        clan_penalty_expiry,
        &mut rows,
    );
    if !penalty {
        rows.push_str("<td width=170>No penalty is imposed.</td><td width=100 align=center></td>");
    }
    let html = format!(
        "<html><body><center><table width=270 border=0 bgcolor=111111><tr>\
<td width=170>Penalty</td><td width=100 align=center>Expiration Date</td></tr></table>\
<table width=270 border=0><tr>{rows}</tr></table>\
<img src=\"L2UI.SquareWhite\" width=270 height=1></center></body></html>"
    );
    send_npc_html(world, client_id, 0, &html);
}

/// CT_0 `handlers/chat/commands/user/OlympiadStat` (command 109): the noble's
/// own record this round.
fn olympiad_stat(world: &World, client_id: u32, object_id: i32) {
    if !world.cfg.olympiad.enabled {
        send_sm(
            world,
            client_id,
            sm_ids::THE_GRAND_OLYMPIAD_GAMES_ARE_NOT_CURRENTLY_IN_PROGRESS,
            &[],
        );
        return;
    }
    let is_noble = world
        .objects
        .get_component::<crate::model::Player>(&object_id)
        .is_some_and(|p| p.is_noble);
    if !is_noble {
        send_sm(
            world,
            client_id,
            sm_ids::THIS_COMMAND_CAN_ONLY_BE_USED_BY_A_NOBLESSE,
            &[],
        );
        return;
    }
    let (done, won, lost, points) = world
        .olympiad
        .nobles
        .get(&object_id)
        .map_or((0, 0, 0, 0), |n| {
            (n.comp_done, n.comp_won, n.comp_lost, n.points)
        });
    send_sm(
        world,
        client_id,
        sm_ids::YOUR_CURRENT_RECORD_FOR_THIS_GRAND_OLYMPIAD_IS_S1_MATCH_ES_S2_WIN_S_AND_S3_DEFEAT_S_YOU_HAVE_EARNED_S4_OLYMPIAD_POINT_S,
        &[
            SmParam::Int(done),
            SmParam::Int(won),
            SmParam::Int(lost),
            SmParam::Int(points),
        ],
    );
}

/// CT_0 `Player.mountPlayer(getSummon())` — the `/mount` user command and
/// `RequestActionUse` 38 (Mount/Dismount). With a mountable pet out and not
/// riding: the gate ladder below, in Java's order, then mount. Already riding:
/// dismount, unless a wyvern is over a no-landing zone or the mount is hungry.
pub(crate) fn mount(world: &mut World, client_id: u32, object_id: i32) {
    use crate::model::Player;

    let mounted = world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(Player::is_mounted);
    // `pet != null && pet.isMountable() && !isMounted() && !isBetrayed()`.
    let mountable = crate::game_loop::servitor::summon_of(world, object_id).and_then(|pet| {
        let npc_id = npc::npc_id_of(world, pet)?;
        let mount_type = mount_type_of(world, npc_id)?;
        Some((pet, npc_id, mount_type))
    });
    let player_betrayed = crate::game_loop::abnormal::flags_of(world, object_id)
        & crate::model::skill::effect_flag::BETRAYED
        != 0;
    let Some((pet, pet_npc_id, mount_type)) = mountable.filter(|_| !mounted && !player_betrayed)
    else {
        if mounted {
            dismount_checked(world, client_id, object_id);
        }
        return;
    };

    let refuse = |world: &World, sm: i16| {
        helpers::send_action_failed(world, client_id);
        send_sm(world, client_id, sm, &[]);
    };
    let dead = |world: &World, oid: i32| helpers::is_dead(world, oid);
    if dead(world, object_id) {
        refuse(world, sm_ids::A_STRIDER_CANNOT_BE_RIDDEN_WHEN_DEAD);
        return;
    }
    if dead(world, pet) {
        refuse(world, sm_ids::A_DEAD_STRIDER_CANNOT_BE_RIDDEN);
        return;
    }
    // `pet.isInCombat() || pet.isRooted()`.
    if in_combat(world, pet) || crate::game_loop::abnormal::is_movement_disabled(world, pet) {
        refuse(world, sm_ids::A_STRIDER_IN_BATTLE_CANNOT_BE_RIDDEN);
        return;
    }
    if in_combat(world, object_id) {
        refuse(world, sm_ids::A_STRIDER_CANNOT_BE_RIDDEN_WHILE_IN_BATTLE);
        return;
    }
    if crate::game_loop::character::sit_stand::is_sitting(world, object_id) {
        refuse(world, sm_ids::A_STRIDER_CAN_BE_RIDDEN_ONLY_WHEN_STANDING);
        return;
    }
    if crate::game_loop::activities::fishing::is_fishing(world, object_id) {
        refuse(world, sm_ids::YOU_CANNOT_DO_THAT_WHILE_FISHING_2);
        return;
    }
    // "No message needed, player while transformed doesn't have mount action."
    if world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.cursed_weapon_equipped_id != 0)
    {
        helpers::send_action_failed(world, client_id);
        return;
    }
    if crate::game_loop::servitor::is_hungry(world, pet) {
        refuse(
            world,
            sm_ids::A_HUNGRY_STRIDER_CANNOT_BE_MOUNTED_OR_DISMOUNTED,
        );
        return;
    }
    if !crate::geo::distance::within_3d(world, object_id, pet, MOUNT_RANGE) {
        refuse(
            world,
            sm_ids::YOU_ARE_TOO_FAR_AWAY_FROM_THE_STRIDER_TO_MOUNT_IT,
        );
        return;
    }

    // Java `Player.mount(pet)`: mount on the pet's template, then unsummon it.
    // `setMountObjectID(pet.getControlObjectId())` — remembered so the
    // dismount can `storePetFood` the drained gauge back onto the collar row.
    let collar = world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&pet)
        .map_or(0, |p| p.collar_object_id);
    if crate::game_loop::admin::mounts::siege_forbids_mounting(world, object_id, mount_type) {
        helpers::send_message(world, client_id, "You cannot mount during a siege.");
        return;
    }
    if crate::game_loop::admin::mounts::mount_player(world, object_id, pet_npc_id, mount_type) {
        if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
            p.mount_collar_object_id = collar;
        }
        // Capture the pet's state before the entity goes away, like every
        // other unsummon site — without this the ride dropped the pet's
        // hp/exp/fed deltas since its summon.
        crate::game_loop::servitor::sync_pet_row(world, object_id);
        crate::game_loop::servitor::unsummon_servitor(world, object_id);
    }
}

/// `mountPlayer`'s `else if (isMounted())` branch: a wyvern rider over a
/// NO_LANDING zone (the airspace around the grand-boss lairs) stays up, a
/// hungry mount cannot be dismounted, anything else dismounts.
fn dismount_checked(world: &mut World, client_id: u32, object_id: i32) {
    const MOUNT_WYVERN: u8 = 2;
    let over_no_landing = world
        .objects
        .get_component::<crate::model::components::space::Position>(&object_id)
        .is_some_and(|p| world.data.zone_data.in_no_landing_zone(p.x, p.y, p.z));
    let wyvern = world
        .objects
        .get_component::<crate::model::Player>(&object_id)
        .is_some_and(|p| p.mount_type == MOUNT_WYVERN);
    if wyvern && over_no_landing && !helpers::is_gm(world, object_id) {
        helpers::send_action_failed(world, client_id);
        send_sm(
            world,
            client_id,
            sm_ids::YOU_ARE_NOT_ALLOWED_TO_DISMOUNT_AT_THIS_LOCATION,
            &[],
        );
        return;
    }
    if crate::game_loop::admin::mounts::is_hungry(world, object_id) {
        helpers::send_action_failed(world, client_id);
        send_sm(
            world,
            client_id,
            sm_ids::A_HUNGRY_STRIDER_CANNOT_BE_MOUNTED_OR_DISMOUNTED,
            &[],
        );
        return;
    }
    crate::game_loop::admin::mounts::dismount(world, object_id);
}

/// Java `MountType.findByNpcId` — the pet template's mount category
/// (`STRIDER` / `WYVERN_GROUP` / `WOLF_GROUP`), `None` for an unrideable pet.
fn mount_type_of(world: &World, npc_id: i32) -> Option<u8> {
    let c = &world.data.categories;
    if c.contains("STRIDER", npc_id) {
        Some(1)
    } else if c.contains("WYVERN_GROUP", npc_id) {
        Some(2)
    } else if c.contains("WOLF_GROUP", npc_id) {
        Some(3)
    } else {
        None
    }
}

/// `Creature.isInCombat()` — the attack stance is still up.
pub(crate) fn in_combat(world: &World, object_id: i32) -> bool {
    // A summon shares the combat stance of its owner.
    let object_id = crate::game_loop::servitor::owner_of(world, object_id).unwrap_or(object_id);
    world
        .objects
        .get_component::<crate::model::components::combat::AttackState>(&object_id)
        .is_some_and(|a| a.stance_until_tick > world.tick)
}
