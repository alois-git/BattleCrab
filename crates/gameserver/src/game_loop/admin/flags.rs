//! Commands that switch a state of a GM or player on or off, such as invisible or
//! invulnerable. The states are in [`AdminFlags`](AdminFlags).

use crate::game_loop::combat::target;
use crate::game_loop::helpers;
use crate::game_loop::helpers::{nth_arg, send_sm_bare_to_client};
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::model::Player;
use crate::model::components::player::AdminFlags;
use crate::network::server_packets;
use crate::world::World;
#[derive(Clone, Copy)]
pub(super) enum GmFlag {
    Invul,
    Undying,
}

impl GmFlag {
    fn label(self) -> &'static str {
        match self {
            GmFlag::Invul => "Invulnerability",
            GmFlag::Undying => "Undying",
        }
    }
}

/// Switches a GM flag and returns its new state.
fn set_flag(world: &mut World, target: i32, flag: GmFlag) -> bool {
    let mut now = false;
    helpers::update_admin_flags(world, target, |flags| {
        let bit = match flag {
            GmFlag::Invul => &mut flags.invul,
            GmFlag::Undying => &mut flags.undying,
        };
        *bit = !*bit;
        now = *bit;
    });
    now
}

/// The client shows an invisible GM by a flag in `UserInfo`.
fn send_invisible_visual(world: &World, _client_id: u32, object_id: i32, _invisible: bool) {
    crate::game_loop::character::player_info::send_user_info(world, object_id);
}

/// `//hide`: makes the GM invisible or visible for other players. The GM's own client shows
/// it on the character.
pub(super) fn admin_hide(world: &mut World, client_id: u32, object_id: i32) {
    let hidden = !world
        .objects
        .get_component::<AdminFlags>(&object_id)
        .is_some_and(|f| f.hidden);
    set_hidden(world, client_id, object_id, hidden);
}

/// The "Invis" button of the menu, which opens the menu again.
pub(super) fn admin_invis_menu(world: &mut World, client_id: u32, object_id: i32) {
    admin_hide(world, client_id, object_id);
    super::menu::show_admin_html(world, client_id, "gm_menu.htm");
}

/// Makes the selected player invisible or visible. It does not work for NPCs.
pub(super) fn admin_setinvis(world: &mut World, client_id: u32, object_id: i32) {
    let Some(target) = target::current_player(world, object_id) else {
        helpers::send_message(world, client_id, "Invalid target.");
        return;
    };
    let hidden = !world
        .objects
        .get_component::<AdminFlags>(&target)
        .is_some_and(|f| f.hidden);
    let target_client = helpers::client_for_player(world, target).unwrap_or(0);
    set_hidden(world, target_client, target, hidden);
}

/// Makes a GM invisible or visible. Players who have the GM selected lose the target before
/// the GM disappears. Monsters do not notice an invisible GM.
///
/// `//invis` always hides and `//vis` always shows, so neither of them switches.
pub(super) fn set_hidden(world: &mut World, client_id: u32, object_id: i32, hidden: bool) {
    let mut flags = world
        .objects
        .get_component::<AdminFlags>(&object_id)
        .copied()
        .unwrap_or_default();
    flags.hidden = hidden;
    world.objects.add_components(&object_id, flags);
    if hidden {
        // Everyone with the GM selected loses the selection first.
        target::release_target_holders(world, object_id);
        broadcast::broadcast_to_others(world, object_id, &server_packets::delete_object(object_id));
        helpers::send_message(world, client_id, "Now, you cannot be seen.");
    } else {
        super::visibility::on_enter_world(world, client_id, object_id);
        helpers::send_message(world, client_id, "Now, you can be seen.");
    }
    send_invisible_visual(world, client_id, object_id, hidden);
}

/// `//silence`: refuses private messages to the GM, or accepts them again.
pub(super) fn admin_silence(world: &mut World, client_id: u32, object_id: i32) {
    let mut flags = world
        .objects
        .get_component::<AdminFlags>(&object_id)
        .copied()
        .unwrap_or_default();
    flags.silence = !flags.silence;
    let on = flags.silence;
    world.objects.add_components(&object_id, flags);
    send_sm_bare_to_client(
        world,
        client_id,
        if on {
            server_packets::sm_ids::MESSAGE_REFUSAL_MODE
        } else {
            server_packets::sm_ids::MESSAGE_ACCEPTANCE_MODE
        },
    );
    // Updates the icon for the blocked chat.
    helpers::send_etc_status_update(world, client_id, object_id);
    super::menu::show_admin_html(world, client_id, "gm_menu.htm");
}

/// `//invul` and `//undying`: for the GM.
pub(super) fn toggle_flag(world: &mut World, client_id: u32, object_id: i32, flag: GmFlag) {
    let on = set_flag(world, object_id, flag);
    helpers::send_message(
        world,
        client_id,
        &format!(
            "{} {}.",
            flag.label(),
            if on { "enabled" } else { "disabled" }
        ),
    );
}

/// Applies the states that the settings give a GM at login, such as invisible or
/// invulnerable. Each needs the right for the matching command.
///
/// It runs before the GM is shown to anybody, so an invisible GM is never seen.
pub(crate) fn apply_gm_startup(world: &mut World, client_id: u32, object_id: i32) {
    let gm = world.data.gm;
    let Some(access_level) = world
        .objects
        .get_component::<Player>(&object_id)
        .map(|p| p.access_level)
    else {
        return;
    };
    let mut flags = world
        .objects
        .get_component::<AdminFlags>(&object_id)
        .copied()
        .unwrap_or_default();

    // `GMStartupBuilderHide` only hides the GM. The other settings are skipped then.
    if gm.startup_builder_hide && world.data.admin.has_access("admin_hide", access_level) {
        flags.hidden = true;
        world.objects.add_components(&object_id, flags);
        helpers::send_message(world, client_id, "hide is default for builder.");
        helpers::send_message(world, client_id, "FriendAddOff is default for builder.");
        helpers::send_message(world, client_id, "whisperoff is default for builder.");
        send_invisible_visual(world, client_id, object_id, true);
        register_gm(world, object_id, access_level);
        return;
    }

    if gm.startup_invulnerable && world.data.admin.has_access("admin_invul", access_level) {
        flags.invul = true;
    }
    if gm.startup_invisible && world.data.admin.has_access("admin_invisible", access_level) {
        flags.hidden = true;
    }
    if gm.startup_silence && world.data.admin.has_access("admin_silence", access_level) {
        flags.silence = true;
    }
    if gm.startup_diet_mode && world.data.admin.has_access("admin_diet", access_level) {
        flags.diet = true;
    }
    world.objects.add_components(&object_id, flags);
    if flags.hidden {
        send_invisible_visual(world, client_id, object_id, true);
    }
    if flags.silence {
        // Shows the icon for blocked chat to a GM who logs in silenced.
        helpers::send_etc_status_update(world, client_id, object_id);
    }
    register_gm(world, object_id, access_level);
    grant_special_skills(world, client_id, object_id);
}

/// Gives a GM the extra skills from the settings. They are only for this session, and
/// `is_gm_skill` keeps them out of the database.
fn grant_special_skills(world: &mut World, client_id: u32, object_id: i32) {
    let gm = &world.data.gm;
    let mut granted = false;
    for aura in [false, true] {
        if !(if aura {
            gm.give_special_aura_skills
        } else {
            gm.give_special_skills
        }) {
            continue;
        }
        let skills: Vec<(i32, i32)> = world.data.skill_trees.gm_skills(aura).to_vec();
        if skills.is_empty() {
            continue;
        }
        if let Some(book) = world
            .objects
            .get_component_mut::<crate::model::components::skills::SkillBook>(&object_id)
        {
            for (id, level) in skills {
                book.0.insert(id, level);
            }
            granted = true;
        }
    }
    if granted {
        let _ = client_id;
        super::refresh_skill_list(world, object_id);
    }
}

/// Registers a GM who has logged in. Without `GMStartupAutoList` or the right for
/// `//gmliston` the GM is hidden, and players do not find them with `/gmlist`, see
/// [`super::handle_request_gm_list`].
fn register_gm(world: &mut World, object_id: i32, access_level: i32) {
    let hidden = !world.data.gm.startup_auto_list
        || !world.data.admin.has_access("admin_gmliston", access_level);
    if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
        p.gm_hidden = hidden;
    }
}

/// `//setinvul` and `//setundying`: for the target.
pub(super) fn toggle_flag_on_target(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    flag: GmFlag,
) {
    let Some(target) = target::current_player(world, object_id) else {
        helpers::send_message(world, client_id, "Select a player first.");
        return;
    };
    let on = set_flag(world, target, flag);
    helpers::send_message(
        world,
        client_id,
        &format!(
            "Target {} {}.",
            flag.label().to_lowercase(),
            if on { "enabled" } else { "disabled" }
        ),
    );
}

/// Shows the visual effects of the GM commands to the player and everyone nearby.
pub(super) fn push_admin_visuals(world: &mut World, target: i32) {
    crate::game_loop::character::player_info::broadcast_user_info(world, target);
}

/// `//ave_abnormal <NAME> [radius]`: switches a visual effect on or off, for the target,
/// for the GM, or for everyone in the radius. Afterwards its page is shown again.
pub(super) fn admin_ave_abnormal(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    use crate::model::components::player::AdminVisuals;

    let Some(&name) = args.first() else {
        helpers::send_message(
            world,
            client_id,
            "Usage: //ave_abnormal <AbnormalVisualEffect> [radius]",
        );
        super::menu::show_admin_html(world, client_id, "ave_abnormal.htm");
        return;
    };
    let Some(ave) = crate::model::skill::abnormal::abnormal_visual_index(&name.to_uppercase())
    else {
        helpers::send_message(
            world,
            client_id,
            &format!("Unknown abnormal visual effect: {name}"),
        );
        return;
    };
    let radius = nth_arg::<i32>(args, 1).unwrap_or(0);

    let targets: Vec<i32> = if radius > 0 {
        let Some(origin) = maybe_position(world, object_id) else {
            return;
        };
        let mut out = Vec::new();
        for cs in world.clients.values() {
            if let crate::session::ClientSession::InGame(s) = cs {
                let oid = s.player_object_id();
                if crate::geo::distance::within_2d_xy(world, oid, origin.x, origin.y, radius as f64)
                {
                    out.push(oid);
                }
            }
        }
        out
    } else {
        vec![target::current(world, object_id).unwrap_or(object_id)]
    };

    for target in &targets {
        {
            let entry = world.objects.get_component_mut::<AdminVisuals>(target);
            match entry {
                Some(v) => {
                    if let Some(pos) = v.0.iter().position(|&x| x == ave) {
                        v.0.remove(pos);
                    } else {
                        v.0.push(ave);
                    }
                }
                None => {
                    world
                        .objects
                        .add_components(target, AdminVisuals(vec![ave]));
                }
            }
        }
        push_admin_visuals(world, *target);
    }
    let line = if radius > 0 {
        format!("Affected all characters in radius {radius} by {name} abnormal visual effect.")
    } else {
        let who = targets
            .first()
            .map(|&t| crate::game_loop::helpers::object_name(world, t))
            .unwrap_or_default();
        format!("{who} affected by {name} abnormal visual effect.")
    };
    helpers::send_message(world, client_id, &line);
    super::menu::show_admin_html(world, client_id, "ave_abnormal.htm");
}
