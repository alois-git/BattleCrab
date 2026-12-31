//! Commands to move: teleports, recalls, speed, and the pages for them.

use super::guard::{self, Guard, OrReject, Reject};
use crate::enums::AdminTeleportType;
use crate::game_loop::admin::find_online_player;
use crate::game_loop::combat::target;
use crate::game_loop::helpers::player_name_or_empty;
use crate::game_loop::helpers::{nth_arg, send_message, send_sm_bare_to_client};
use crate::game_loop::net::broadcast;
use crate::game_loop::npc;
use crate::game_loop::skills::skill_by_id;
use crate::game_loop::space::position;
use crate::game_loop::space::position::region_cell_of;
use crate::model::Player;
use crate::model::components::stats::Speeds;
use crate::model::npc::Npc;
use crate::network::server_packets::sm_ids;
use crate::world::World;

/// `//gmspeed <n>`: multiplies the speed of the target or the GM. 1 is the normal speed, 0
/// removes the change, and 10 is the maximum. The target can be an NPC.
pub(super) fn admin_gmspeed(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    // With `UseSuperHasteAsGMSpeed` this is the same as `//superhaste`.
    if world.cfg.general.use_super_haste_as_gm_speed {
        admin_superhaste(world, client_id, object_id, args);
        return;
    }
    let Some(mult) = nth_arg::<f64>(args, 0).filter(|b| (0.0..=10.0).contains(b)) else {
        send_message(world, client_id, "//gmspeed [0...10]");
        return;
    };
    // A door or an item does not count as a target.
    let target = target::current(world, object_id)
        .filter(|oid| {
            world.objects.has_component::<Player>(oid) || world.objects.has_component::<Npc>(oid)
        })
        .unwrap_or(object_id);
    if let Some(speeds) = world.objects.get_component_mut::<Speeds>(&target) {
        speeds.move_multiplier = if mult > 0.0 { mult } else { 1.0 };
    }
    let name = if let Some(p) = world.objects.get_component::<Player>(&target) {
        p.name.clone()
    } else {
        world
            .objects
            .get_component::<Npc>(&target)
            .and_then(|n| n.template(world).map(|t| t.name.clone()))
            .unwrap_or_default()
    };
    if world.objects.has_component::<Player>(&target) {
        crate::game_loop::character::player_info::broadcast_user_info(world, target);
    } else if let Some(pkt) = crate::game_loop::space::visibility::npc_info_bytes(world, target) {
        broadcast::broadcast_including_self(world, target, &pkt);
    }
    send_message(
        world,
        client_id,
        &format!("[{name}] speed is [{}0]% fast.", mult * 100.0),
    );
}

/// `//move_to <x> <y> <z>`: the "Teleport" button of the menu. Without coordinates, or with
/// wrong ones, `teleports.htm` opens.
pub(super) fn admin_move_to(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    if args.is_empty() {
        super::menu::show_admin_html(world, client_id, "teleports.htm");
        return;
    }
    let mut coords = [0i32; 3];
    for (i, slot) in coords.iter_mut().enumerate() {
        match args.get(i) {
            None => {
                send_message(world, client_id, "Wrong or no Coordinates given.");
                return;
            }
            Some(tok) => match tok.parse::<i32>() {
                Ok(v) => *slot = v,
                Err(_) => {
                    send_message(world, client_id, "Usage: //move_to <x> <y> <z>");
                    super::menu::show_admin_html(world, client_id, "teleports.htm");
                    return;
                }
            },
        }
    }
    super::death::teleport_player(world, object_id, coords[0], coords[1], coords[2]);
    send_message(
        world,
        client_id,
        &format!("You have been teleported to {}", args.join(" ")),
    );
}

/// `//teleport x y z`: teleports the GM to this place. [`admin_teleportto`] goes to a named
/// player and [`admin_teleto`] to the target.
pub(super) fn admin_teleport_coords(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
) {
    let coords = (
        nth_arg::<i32>(args, 0),
        nth_arg::<i32>(args, 1),
        nth_arg::<i32>(args, 2),
    );
    let (Some(x), Some(y), Some(z)) = coords else {
        send_message(world, client_id, "Usage: //teleport <x> <y> <z>");
        return;
    };
    super::death::teleport_player(world, object_id, x, y, z);
}

/// `//recall <name>`: teleports a player to the GM, without a name the target.
pub(super) fn admin_recall(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let result = recall(world, object_id, args);
    guard::finish(world, client_id, result);
}

fn recall(world: &mut World, object_id: i32, args: &[&str]) -> Guard<()> {
    let target = match args.first() {
        Some(name) => find_online_player(world, name),
        None => target::current_player(world, object_id),
    }
    .or_msg("Usage: //recall <player name>")?;
    super::death::teleport_to_object(world, target, object_id);
    Ok(())
}

/// `//teleto`: teleports the GM to the target. With one of the words of
/// [`admin_teleto_mode`] it changes the way of moving instead.
pub(super) fn admin_teleto(world: &mut World, client_id: u32, object_id: i32) {
    let result = teleto(world, object_id);
    guard::finish(world, client_id, result);
}

fn teleto(world: &mut World, object_id: i32) -> Guard<()> {
    let target = target::current(world, object_id).or_msg("Select a target first.")?;
    super::death::teleport_to_object(world, object_id, target);
    Ok(())
}

/// `//teleportto <name>`: teleports the GM to a named player.
pub(super) fn admin_teleportto(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let name = args.join(" ");
    // Without a name the answer is the one for wrong coordinates.
    if name.trim().is_empty() {
        admin_teleport_coords(world, client_id, object_id, args);
        return;
    }
    let Some(target) = find_online_player(world, name.trim()) else {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    };
    if target == object_id {
        send_sm_bare_to_client(world, client_id, sm_ids::YOU_CANNOT_USE_THIS_ON_YOURSELF);
        return;
    }
    let target_name = player_name_or_empty(world, target);
    super::death::teleport_to_object(world, object_id, target);
    send_message(
        world,
        client_id,
        &format!("You have teleported to character {target_name}."),
    );
}

/// Changes what the next click on the ground does, see
/// [`position::handle_move_backward_to_location`]:
///
/// - `//instant_move`: teleports ("Demonic mode").
/// - `//teleto sayune` and `//teleto charge`: moves with this animation.
/// - `//teleto end`: normal walking.
pub(super) fn admin_teleto_mode(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    mode: AdminTeleportType,
) {
    if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
        p.tele_mode = mode;
    } else {
        return;
    }
    let msg = match mode {
        AdminTeleportType::Demonic => "Instant move ready. Click where you want to go.",
        AdminTeleportType::Sayune => "Sayune move ready. Click where you want to go.",
        AdminTeleportType::Charge => "Charge move ready. Click where you want to go.",
        // Going back to normal has no message.
        AdminTeleportType::Normal | AdminTeleportType::ZoneBuild => return,
    };
    send_message(world, client_id, msg);
}

/// The "Go To" button on the page of a character. It goes to the named character and not to
/// the target, except when the name is empty. Afterwards the page is shown again.
pub(super) fn admin_goto_char(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let result = goto_char(world, client_id, object_id, args);
    // The page is not shown if there is no such player.
    let reached_tail = result.is_ok();
    guard::finish(world, client_id, result);
    if reached_tail {
        super::menu::show_admin_html(world, client_id, "charmanage.htm");
    }
}

fn goto_char(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) -> Guard<()> {
    let target = match args.first() {
        Some(name) => find_online_player(world, name),
        None => target::current_player(world, object_id),
    }
    .or_sm(sm_ids::INVALID_TARGET)?;
    if target == object_id {
        send_sm_bare_to_client(world, client_id, sm_ids::YOU_CANNOT_USE_THIS_ON_YOURSELF);
    } else if super::death::teleport_to_object(world, object_id, target) {
        let name = player_name_or_empty(world, target);
        send_message(
            world,
            client_id,
            &format!("You're teleporting yourself to character {name}"),
        );
    }
    Ok(())
}

/// `//gonorth`, `//gosouth`, `//goeast`, `//gowest`, `//goup` and `//godown [offset]`:
/// moves the GM by 150 or the given distance and shows `move.htm` again. North is -y and
/// east is +x.
pub(super) fn admin_go(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    dir: &str,
    args: &[&str],
) {
    let offset = nth_arg::<i32>(args, 0).unwrap_or(150);
    let Some(mut pos) = position::maybe_position(world, object_id) else {
        return;
    };
    match dir {
        "east" => pos.x += offset,
        "west" => pos.x -= offset,
        "north" => pos.y -= offset,
        "south" => pos.y += offset,
        "up" => pos.z += offset,
        "down" => pos.z -= offset,
        _ => {
            send_message(
                world,
                client_id,
                "Usage: //go<north|south|east|west|up|down> [offset]",
            );
            return;
        }
    }
    super::death::teleport_player(world, object_id, pos.x, pos.y, pos.z);
    super::menu::show_admin_html(world, client_id, "move.htm");
}

/// `//walk <x> <y> <z>`: the GM walks there like any player. Wrong coordinates are ignored.
pub(super) fn admin_walk(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let (Some(x), Some(y), Some(z)) = (
        nth_arg::<i32>(args, 0),
        nth_arg::<i32>(args, 1),
        nth_arg::<i32>(args, 2),
    ) else {
        return;
    };
    let Some(cur) = position::maybe_position(world, object_id) else {
        return;
    };
    position::intention_move_to(world, client_id, object_id, cur, (x, y, z), false);
}

/// `//sendhome [name]`: teleports the player to their town.
pub(super) fn admin_sendhome(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let result = sendhome(world, object_id, args);
    guard::finish(world, client_id, result);
}

fn sendhome(world: &mut World, object_id: i32, args: &[&str]) -> Guard<()> {
    // The two cases have different messages.
    let target = match args.first() {
        Some(name) => find_online_player(world, name).or_sm(sm_ids::THAT_PLAYER_IS_NOT_ONLINE)?,
        None => target::current_player(world, object_id).or_sm(sm_ids::INVALID_TARGET)?,
    };
    super::death::teleport_to_town(world, target, 0);
    Ok(())
}

/// `//teleport_character <x> <y> <z>`: teleports the target to this point.
pub(super) fn admin_teleport_character(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
) {
    let result = teleport_character(world, object_id, args);
    guard::finish(world, client_id, result);
}

fn teleport_character(world: &mut World, object_id: i32, args: &[&str]) -> Guard<()> {
    let (Some(x), Some(y), Some(z)) = (
        nth_arg::<i32>(args, 0),
        nth_arg::<i32>(args, 1),
        nth_arg::<i32>(args, 2),
    ) else {
        return Err(Reject::Msg("Wrong or no Coordinates given.".to_string()));
    };
    let target = target::current_player(world, object_id).or_sm(sm_ids::INVALID_TARGET)?;
    super::death::teleport_player(world, target, x, y, z);
    Ok(())
}

/// `//recall_npc`: brings the selected NPC to the GM. It is removed and placed again, so
/// its object id changes.
pub(super) fn admin_recall_npc(world: &mut World, client_id: u32, object_id: i32) {
    let result = recall_npc(world, client_id, object_id);
    guard::finish(world, client_id, result);
}

fn recall_npc(world: &mut World, client_id: u32, object_id: i32) -> Guard<()> {
    let target = target::current_npc(world, object_id).or_sm(sm_ids::INVALID_TARGET)?;
    let npc_id = world
        .objects
        .get_component::<Npc>(&target)
        .map_or(0, |n| n.npc_id);
    let region = region_cell_of(world, target).or_silent()?;
    let gm_pos = position::maybe_position(world, object_id).or_silent()?;
    npc::despawn_npc(world, target, region);
    if let Some(spawned) =
        npc::spawn_unseen_npc_at(world, npc_id, gm_pos.x, gm_pos.y, gm_pos.z, gm_pos.heading)
    {
        npc::introduce_npc(world, spawned);
        let name = npc::npc_template_name(world, npc_id);
        send_message(world, client_id, &format!("Recalled {name}."));
    }
    Ok(())
}

/// The pages for teleports: `//show_moves`, `//show_moves_other`, `//show_teleport` and
/// `//tele`. The last one opens `move.htm` with the arrows, the speed and the coordinates.
pub(super) fn admin_teleport_menu(world: &mut World, client_id: u32, command: &str) {
    let page = match command {
        "admin_show_moves_other" => "tele/other.html",
        "admin_tele" => "move.htm",
        _ => "teleports.htm",
    };
    super::menu::show_admin_html(world, client_id, page);
}

/// The buff of `//superhaste`.
const SUPER_HASTE_ID: i32 = 7029;

/// `//superhaste` and `//speed <0-4>`: gives the GM the super haste buff of this level. 0
/// removes it.
pub(super) fn admin_superhaste(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(level) = nth_arg::<i32>(args, 0).filter(|v| (0..=4).contains(v)) else {
        send_message(world, client_id, "Usage: //superhaste <Effect level (0-4)>");
        return;
    };
    // An older effect of this kind goes first.
    crate::game_loop::skills::effects::handle_buff_expire(world, object_id, SUPER_HASTE_ID);
    if level == 0 {
        return;
    }
    let Some(skill) = skill_by_id(world, SUPER_HASTE_ID, level) else {
        send_message(world, client_id, "Super-haste skill not found.");
        return;
    };
    crate::game_loop::skills::effects::apply_skill_effects(world, object_id, object_id, &skill);
}
