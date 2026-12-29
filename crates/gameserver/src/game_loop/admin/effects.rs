//! Commands for things that players see or hear: social actions, effects, earthquakes, the
//! sky, sounds, teams and paralysis.

use crate::game_loop::admin::find_online_player;
use crate::game_loop::combat::target;
use crate::game_loop::helpers::{nth_arg, object_name};
use crate::game_loop::helpers::{send_message, send_sm_bare_to_client};
use crate::game_loop::net::broadcast;
use crate::game_loop::npc;
use crate::game_loop::npc::is_creature;
use crate::game_loop::space::position::maybe_position;
use crate::geo::distance::within_2d_xy;
use crate::model::Player;
use crate::model::components::space::Position;
use crate::network::server_packets::{self, sm_ids};
use crate::session::ClientSession;
use crate::world::World;

/// Plays a social action if its number is allowed for this creature. Returns whether it
/// did.
fn perform_social(world: &World, action: i32, target: i32, gm_client_id: u32) -> bool {
    if !is_creature(world, target) {
        return false;
    }
    let is_npc = world
        .objects
        .has_component::<crate::model::npc::Npc>(&target);
    if is_npc && !(1..=3).contains(&action) {
        send_sm_bare_to_client(world, gm_client_id, sm_ids::NOTHING_HAPPENED);
        return false;
    }
    if !is_npc && (action < 2 || (action > 18 && action != server_packets::SOCIAL_ACTION_LEVEL_UP))
    {
        send_sm_bare_to_client(world, gm_client_id, sm_ids::NOTHING_HAPPENED);
        return false;
    }
    let packet = server_packets::social_action(target, action);
    broadcast::broadcast_including_self(world, target, &packet);
    true
}

/// `//social <id> [player_name|radius]`: plays a social action for the target, a named
/// player or everyone in the radius.
pub(super) fn admin_social(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    match args.len() {
        2 => {
            let Some(social) = args[0].parse::<i32>().ok() else {
                return;
            };
            let who = args[1];
            if let Some(pid) = find_online_player(world, who) {
                if perform_social(world, social, pid, client_id) {
                    let name = object_name(world, pid);
                    send_message(
                        world,
                        client_id,
                        &format!("{name} was affected by your request."),
                    );
                }
            } else if let Ok(radius) = who.parse::<i32>() {
                let Some(center) = maybe_position(world, object_id) else {
                    return;
                };
                for oid in creatures_in_range(world, &center, radius, object_id) {
                    perform_social(world, social, oid, client_id);
                }
                send_message(
                    world,
                    client_id,
                    &format!("{radius} units radius affected by your request."),
                );
            } else {
                send_message(world, client_id, "Incorrect parameter");
            }
        }
        1 => {
            let Some(social) = args[0].parse::<i32>().ok() else {
                return;
            };
            let target = target::current(world, object_id).unwrap_or(object_id);
            if perform_social(world, social, target, client_id) {
                let name = object_name(world, target);
                send_message(
                    world,
                    client_id,
                    &format!("{name} was affected by your request."),
                );
            } else {
                send_sm_bare_to_client(world, client_id, sm_ids::NOTHING_HAPPENED);
            }
        }
        _ => send_message(
            world,
            client_id,
            "Usage: //social <social_id> [player_name|radius]",
        ),
    }
}

/// Every player and NPC around the point, without `exclude`.
fn creatures_in_range(world: &World, center: &Position, radius: i32, exclude: i32) -> Vec<i32> {
    let r = radius as f64;
    let mut out = Vec::new();
    for cs in world.clients.values() {
        if let ClientSession::InGame(s) = cs {
            let oid = s.player_object_id();
            if oid == exclude {
                continue;
            }
            if world
                .objects
                .get_component::<Position>(&oid)
                .is_some_and(|p| center.distance_2d(p) <= r)
            {
                out.push(oid);
            }
        }
    }
    let region = crate::world::region_of(center.x, center.y);
    for oid in world.npcs_visible_from(region) {
        if world
            .objects
            .get_component::<Position>(&oid)
            .is_some_and(|p| center.distance_2d(p) <= r)
        {
            out.push(oid);
        }
    }
    out
}

/// `//effect` and `//npc_use_skill <skill> [level [hittime]]`: the target plays the
/// animation of a skill towards the GM. The skill has no effect.
pub(super) fn admin_effect(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(skill_id) = nth_arg::<i32>(args, 0) else {
        send_message(
            world,
            client_id,
            "Usage: //effect skill [level | level hittime]",
        );
        return;
    };
    let level = nth_arg::<i32>(args, 1).unwrap_or(1);
    let hit_time = nth_arg::<i32>(args, 2).unwrap_or(1);
    // Without a target the GM does it.
    let source = target::current(world, object_id).unwrap_or(object_id);
    if !is_creature(world, source) {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    }
    let (Some(src_pos), Some(gm_pos)) = (
        maybe_position(world, source),
        maybe_position(world, object_id),
    ) else {
        return;
    };
    let packet = server_packets::magic_skill_use_raw(
        (source, src_pos.x, src_pos.y, src_pos.z),
        (object_id, gm_pos.x, gm_pos.y, gm_pos.z),
        skill_id,
        level,
        hit_time,
    );
    broadcast::broadcast_including_self(world, source, &packet);
    let name = object_name(world, source);
    send_message(
        world,
        client_id,
        &format!("{name} performs MSU {skill_id}/{level} by your request."),
    );
}

/// `//earthquake <intensity> <duration>`: shakes the screen of everyone nearby.
pub(super) fn admin_earthquake(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let (Some(intensity), Some(duration)) = (nth_arg::<i32>(args, 0), nth_arg::<i32>(args, 1))
    else {
        send_message(
            world,
            client_id,
            "Usage: //earthquake <intensity> <duration>",
        );
        return;
    };
    let Some(pos) = maybe_position(world, object_id) else {
        return;
    };
    let packet = server_packets::earthquake(pos.x, pos.y, pos.z, intensity, duration);
    broadcast::broadcast_including_self(world, object_id, &packet);
}

/// `//atmosphere <type> <state> <duration>`: changes the sky for all players online. Only
/// `sky day|night|red` does something, `signsky` does not.
pub(super) fn admin_atmosphere(world: &mut World, client_id: u32, args: &[&str]) {
    let usage = "Usage: //atmosphere <signsky dawn|dusk>|<sky day|night|red> <duration>";
    let (Some(&kind), Some(&state)) = (args.first(), args.get(1)) else {
        send_message(world, client_id, usage);
        return;
    };
    let duration = nth_arg::<i32>(args, 2).unwrap_or(0);
    let packet = if kind == "sky" {
        match state {
            "night" => Some(server_packets::sun_set()),
            "day" => Some(server_packets::sun_rise()),
            "red" => Some(server_packets::ex_red_sky(if duration != 0 {
                duration
            } else {
                10
            })),
            _ => None,
        }
    } else {
        None
    };
    let Some(packet) = packet else {
        send_message(world, client_id, usage);
        return;
    };
    world.broadcast_to_all_online(&packet);
}

/// `//play_sound <name>`: plays a sound for everyone nearby.
pub(super) fn admin_play_sound(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(&sound) = args.first() else {
        send_message(world, client_id, "Usage: //play_sound <soundname>");
        return;
    };
    let packet = server_packets::play_sound(sound);
    broadcast::broadcast_including_self(world, object_id, &packet);
    send_message(world, client_id, &format!("Playing {sound}."));
}

/// `//setteam <none|blue|red>` for the target, which can be an NPC, and `//setteam_close
/// <team> [radius=400]` for all players around the GM.
pub(super) fn admin_setteam(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
    close: bool,
) {
    let Some(team) = args.first().and_then(|v| match v.to_lowercase().as_str() {
        "none" => Some(0u8),
        "blue" => Some(1),
        "red" => Some(2),
        _ => None,
    }) else {
        send_message(world, client_id, "Usage: //setteam <none|blue|red>");
        return;
    };
    let targets: Vec<i32> = if close {
        let radius = nth_arg::<i32>(args, 1).unwrap_or(400) as f64;
        let Some(origin) = maybe_position(world, object_id) else {
            return;
        };
        players_in_radius(world, &origin, radius)
    } else {
        vec![target::current(world, object_id).unwrap_or(object_id)]
    };
    let mut set = 0;
    for target in targets {
        if let Some(p) = world.objects.get_component_mut::<Player>(&target) {
            p.team = team;
            set += 1;
            crate::game_loop::character::player_info::broadcast_user_info(world, target);
        } else if let Some(n) = world
            .objects
            .get_component_mut::<crate::model::npc::Npc>(&target)
        {
            n.team = team;
            set += 1;
            // The color is part of `NpcInfo`.
            npc::introduce_npc(world, target);
        }
    }
    send_message(world, client_id, &format!("Team set on {set} target(s)."));
}

/// `//clearteams`: takes the team color away from all players nearby.
pub(super) fn admin_clearteams(world: &mut World, client_id: u32, object_id: i32) {
    let Some(origin) = maybe_position(world, object_id) else {
        return;
    };
    let targets = players_in_radius(world, &origin, 10_000.0);
    for target in targets {
        if let Some(p) = world.objects.get_component_mut::<Player>(&target)
            && p.team != 0
        {
            p.team = 0;
            crate::game_loop::character::player_info::broadcast_user_info(world, target);
        }
    }
    send_message(world, client_id, "Teams cleared.");
}

fn players_in_radius(world: &World, origin: &Position, radius: f64) -> Vec<i32> {
    world
        .in_game_player_oids()
        .filter(|&oid| within_2d_xy(world, oid, origin.x, origin.y, radius))
        .collect()
}

/// `//settargetable`: decides whether others can select the GM.
pub(super) fn admin_settargetable(world: &mut World, client_id: u32, object_id: i32) {
    let mut flags = world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&object_id)
        .copied()
        .unwrap_or_default();
    flags.untargetable = !flags.untargetable;
    let off = flags.untargetable;
    world.objects.add_components(&object_id, flags);
    send_message(
        world,
        client_id,
        if off {
            "You are now untargetable."
        } else {
            "You are targetable again."
        },
    );
}

/// `//para [type]` and `//unpara [type]` for the target, and the `_all` forms for the
/// players nearby. Type 1 looks like paralysis, every other one like petrification.
pub(super) fn admin_para(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
    on: bool,
    all: bool,
) {
    let ave_name = if args.first().copied().unwrap_or("1") == "1" {
        "PARALYZE"
    } else {
        "FLESH_STONE"
    };
    let ave = crate::model::skill::abnormal::abnormal_visual_index(ave_name).expect("known AVE");
    let targets: Vec<i32> = if all {
        let Some(origin) = maybe_position(world, object_id) else {
            return;
        };
        players_in_radius(world, &origin, 10_000.0)
    } else {
        vec![target::current(world, object_id).unwrap_or(object_id)]
    };
    for target in &targets {
        let mut flags = world
            .objects
            .get_component::<crate::model::components::player::AdminFlags>(target)
            .copied()
            .unwrap_or_default();
        flags.paralyzed = on;
        world.objects.add_components(target, flags);
        set_admin_visual(world, *target, ave, on);
        // The player must also see it on their own character.
        super::flags::push_admin_visuals(world, *target);
    }
    send_message(
        world,
        client_id,
        &format!(
            "{} {} target(s).",
            if on { "Paralyzed" } else { "Released" },
            targets.len()
        ),
    );
}

/// `//bighead` and `//shrinkhead`: gives the target a big head or takes it away.
pub(super) fn admin_bighead(world: &mut World, client_id: u32, object_id: i32, on: bool) {
    let ave = crate::model::skill::abnormal::abnormal_visual_index("BIG_HEAD").expect("known AVE");
    let target = target::current(world, object_id).unwrap_or(object_id);
    set_admin_visual(world, target, ave, on);
    super::flags::push_admin_visuals(world, target);
    send_message(
        world,
        client_id,
        if on { "Big head on." } else { "Big head off." },
    );
}

/// Switches one visual effect of `//ave_abnormal` on or off.
fn set_admin_visual(world: &mut World, target: i32, ave: i16, on: bool) {
    use crate::model::components::player::AdminVisuals;
    match world.objects.get_component_mut::<AdminVisuals>(&target) {
        Some(v) => {
            if on {
                if !v.0.contains(&ave) {
                    v.0.push(ave);
                }
            } else {
                v.0.retain(|&x| x != ave);
            }
        }
        None if on => {
            world
                .objects
                .add_components(&target, AdminVisuals(vec![ave]));
        }
        None => {}
    }
}

/// `//event_trigger <id> [true|false]`: switches an effect of the map on or off for
/// everyone nearby.
pub(super) fn admin_event_trigger(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
) {
    let (Some(id), enabled) = (
        nth_arg::<i32>(args, 0),
        args.get(1).is_some_and(|v| v.eq_ignore_ascii_case("true")),
    ) else {
        send_message(world, client_id, "Usage: //event_trigger id [true | false]");
        return;
    };
    let pkt = crate::network::enter_world::event_trigger(id, enabled);
    broadcast::broadcast_including_self(world, object_id, &pkt);
}

/// `//set_displayeffect <state>`: changes how the selected NPC looks. It is stored, so that
/// players who come later see it too.
pub(super) fn admin_set_displayeffect(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
) {
    let Some(state) = nth_arg::<i32>(args, 0) else {
        send_message(world, client_id, "Usage: //set_displayeffect <id>");
        return;
    };
    let Some(target) = target::current(world, object_id) else {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    };
    if !world
        .objects
        .has_component::<crate::model::npc::Npc>(&target)
    {
        send_sm_bare_to_client(world, client_id, sm_ids::INVALID_TARGET);
        return;
    }
    if let Some(n) = world
        .objects
        .get_component_mut::<crate::model::npc::Npc>(&target)
    {
        n.display_effect = state;
    }
}
