//! Commands for clans: create, dissolve, change level, reputation, leader and skills. They
//! work on the clan of the target.

use super::guard::{self, Guard, OrReject, Reject};
use crate::game_loop::clans::clan_name_or_empty;
use crate::game_loop::helpers::nth_arg;
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::{clans, helpers};
use crate::model::Player;
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::world::World;

use super::send_message;
use crate::game_loop::combat::target;

/// Shows the "Game" page again.
fn show_main_page(world: &World, client_id: u32) {
    super::menu::show_admin_html(world, client_id, "game_menu.htm");
}

/// `//pledge <action> <parameter>` with `create`, `info`, `setlevel`, `dismiss` or `rep`,
/// for the target. The "Game" page is shown again afterwards.
pub(super) fn admin_pledge(world: &mut World, client_id: u32, gm_object_id: i32, args: &[&str]) {
    let result = pledge_action(world, client_id, gm_object_id, args);
    // The page is also shown after an error, but not after [`Reject::Abort`].
    let reached_tail = !matches!(result, Err(Reject::Abort(_)));
    guard::finish(world, client_id, result);
    if reached_tail {
        show_main_page(world, client_id);
    }
}

/// Does the action of [`admin_pledge`].
fn pledge_action(world: &mut World, client_id: u32, gm_object_id: i32, args: &[&str]) -> Guard<()> {
    let target = target::current_player(world, gm_object_id).or_sm(sm_ids::INVALID_TARGET)?;

    // Every action needs a parameter, even `info` and `dismiss`, which do not use it. The
    // buttons on the page send none, so these two only answer "Missing parameters!".
    let (Some(action), Some(param)) = (args.first().copied(), args.get(1).copied()) else {
        return Err(Reject::Msg("Missing parameters!".to_string()));
    };

    let clan_id = clans::clan_of(world, target);
    let target_name = helpers::player_name_or_empty(world, target);

    match action {
        "create" => {
            if clan_id.is_some() {
                send_message(world, client_id, "Target player has clan!");
            } else {
                // The waiting time after a dissolved clan does not count here. It comes
                // back if the clan could not be created.
                let penalty = world
                    .objects
                    .get_component::<Player>(&target)
                    .map(|p| p.clan_create_expiry_time)
                    .unwrap_or(0);
                if let Some(p) = world.objects.get_component_mut::<Player>(&target) {
                    p.clan_create_expiry_time = 0;
                }
                match clans::create_clan(world, target, param) {
                    Some(_) => send_message(
                        world,
                        client_id,
                        &format!("Clan {param} created. Leader: {target_name}"),
                    ),
                    None => {
                        if let Some(p) = world.objects.get_component_mut::<Player>(&target) {
                            p.clan_create_expiry_time = penalty;
                        }
                        send_message(
                            world,
                            client_id,
                            "There was a problem while creating the clan.",
                        );
                    }
                }
            }
        }
        "dismiss" => {
            let cid = clan_id.or_msg("Target player has no clan!")?;
            world
                .clans
                .get(&cid)
                .is_some_and(|c| c.leader_id == target)
                .then_some(())
                .or_sm_with(
                    sm_ids::S1_IS_NOT_A_CLAN_LEADER,
                    vec![SmParam::Text(target_name.clone())],
                )?;
            clans::destroy_clan(world, cid);
            let still_in_clan = world
                .objects
                .get_component::<Player>(&target)
                .is_some_and(|p| p.clan_id != 0);
            if still_in_clan {
                send_message(
                    world,
                    client_id,
                    "There was a problem while destroying the clan.",
                );
            } else {
                send_message(world, client_id, "Clan disbanded.");
            }
        }
        "info" => {
            let cid = clan_id.or_msg("Target player has no clan!")?;
            if let Some(clan) = world.clans.get(&cid) {
                let pkt = server_packets::gm_view_pledge_info(
                    clan,
                    crate::game_loop::clans::clan_extras(world, cid),
                    &target_name,
                    &world.objects,
                );
                send_to_client(world, client_id, pkt);
            }
        }
        "setlevel" => {
            let cid = clan_id.or_msg("Target player has no clan!")?;
            // A text instead of a number ends the command without showing the page.
            let level = param.parse::<i32>().ok().or_abort(format!(
                "Exception during execution of 'admin_pledge {}': invalid number.",
                args.join(" ")
            ))?;
            // 0 to 11.
            if (0..12).contains(&level) {
                clans::set_clan_level(world, cid, level);
                let name = clan_name_or_empty(world, cid);
                send_message(
                    world,
                    client_id,
                    &format!("You set level {level} for clan {name}"),
                );
            } else {
                send_message(world, client_id, "Level incorrect.");
            }
        }
        "rep" => {
            let cid = clan_id.or_msg("Target player has no clan!")?;
            if world.clans.get(&cid).is_some_and(|c| c.level < 5) {
                return Err(Reject::Msg(
                    "Only clans of level 5 or above may receive reputation points.".to_string(),
                ));
            }
            match param.parse::<i32>() {
                Ok(points) => {
                    if let Some(score) = clans::add_clan_reputation(world, cid, points) {
                        let name = clan_name_or_empty(world, cid);
                        let (verb, dir) = if points > 0 {
                            ("add", "to")
                        } else {
                            ("remove", "from")
                        };
                        send_message(
                            world,
                            client_id,
                            &format!(
                                "You {verb} {} points {dir} {name}'s reputation. Their current score is {score}",
                                points.abs()
                            ),
                        );
                    }
                }
                Err(_) => send_message(world, client_id, "Usage: //pledge <rep> <number>"),
            }
        }
        // An unknown action only shows the page.
        _ => {}
    }
    Ok(())
}

/// `//clan_show_pending`: lists the clans whose leader will change at the next weekly
/// reset, with a link that does it now.
pub(super) fn admin_clan_show_pending(world: &mut World, client_id: u32) {
    let mut clans: Vec<&crate::model::clan::Clan> = world
        .clans
        .values()
        .filter(|c| c.new_leader_id != 0)
        .collect();
    clans.sort_by_key(|c| c.id);
    let mut data = String::new();
    for clan in clans {
        // Empty if the new leader has left the clan.
        let new_leader = clan
            .members
            .iter()
            .find(|m| m.char_id == clan.new_leader_id)
            .map(|m| m.name.as_str())
            .unwrap_or("");
        data.push_str(&format!(
            "<tr><td>{}</td><td>{new_leader}</td><td><a action=\"bypass -h admin_clan_force_pending {}\">Force</a></td></tr>",
            clan.name, clan.id
        ));
    }
    super::menu::show_admin_html_replace(world, client_id, "clanchanges.htm", &[("data", data)]);
}

/// `//clan_force_pending <clanId>`: changes the leader now instead of at the weekly reset.
pub(super) fn admin_clan_force_pending(world: &mut World, client_id: u32, args: &[&str]) {
    let Some(clan_id) = nth_arg::<i32>(args, 0) else {
        return;
    };
    let Some(new_leader) = world
        .clans
        .get(&clan_id)
        .filter(|c| c.new_leader_id != 0)
        .filter(|c| c.members.iter().any(|m| m.char_id == c.new_leader_id))
        .map(|c| c.new_leader_id)
    else {
        return;
    };
    clans::force_new_leader(world, clan_id, new_leader);
    send_message(world, client_id, "Task have been forcely executed.");
}

/// `//clan_changeleader [name]`: makes the player the leader of their clan at once.
pub(super) fn admin_clan_changeleader(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
) {
    let result = clan_changeleader(world, client_id, object_id, args);
    guard::finish(world, client_id, result);
}

fn clan_changeleader(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
) -> Guard<()> {
    let target = args
        .first()
        .and_then(|name| super::find_online_player(world, name))
        .or_else(|| target::current_player(world, object_id))
        .or_sm(sm_ids::INVALID_TARGET)?;
    let clan_id = clans::clan_of(world, target).or_sm(sm_ids::THE_TARGET_MUST_BE_A_CLAN_MEMBER)?;
    if clans::force_new_leader(world, clan_id, target) {
        send_message(world, client_id, "Clan leader changed.");
    } else {
        send_message(world, client_id, "That player already leads the clan.");
    }
    Ok(())
}

/// `//add_clan_skill <id> <level>`: gives a skill to the clan of the target, who must be
/// its leader.
pub(super) fn admin_add_clan_skill(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
) {
    let result = add_clan_skill(world, client_id, object_id, args);
    guard::finish(world, client_id, result);
}

fn add_clan_skill(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) -> Guard<()> {
    let (Some(skill_id), Some(level)) = (nth_arg::<i32>(args, 0), nth_arg::<i32>(args, 1)) else {
        return Err(Reject::Msg(
            "Usage: //add_clan_skill <skillId> <level>".to_string(),
        ));
    };
    world
        .data
        .skill_data
        .get(skill_id, level)
        .or_msg("No such skill/level.")?;
    let target = target::current_player(world, object_id).or_sm(sm_ids::INVALID_TARGET)?;
    let clan_id = clans::clan_of(world, target).or_sm(sm_ids::THE_TARGET_MUST_BE_A_CLAN_MEMBER)?;
    world
        .clans
        .get(&clan_id)
        .is_some_and(|c| c.leader_id == target)
        .then_some(())
        .or_sm(sm_ids::THE_TARGET_MUST_BE_A_CLAN_MEMBER)?;
    clans::add_clan_skill(world, clan_id, skill_id, level);
    send_message(world, client_id, "Clan skill added.");
    Ok(())
}
