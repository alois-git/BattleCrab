//! Commands that change a character: level, XP, class, title, sex, colors, karma, and the
//! enchant level of worn items.

use super::guard::{self, Guard, OrReject};
use crate::game_loop::admin::target_player;
use crate::game_loop::character::inventory;
use crate::game_loop::combat::target;
use crate::game_loop::helpers;
use crate::model::Player;
use crate::model::inventory::{Inventory, PaperdollSlot};
use crate::network::server_packets::sm_ids;
use crate::world::World;

/// `//add_exp_sp <exp> <sp>`: gives XP and SP to the selected player and shows the page
/// again.
pub(super) fn admin_add_exp_sp(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let result = add_exp_sp(world, client_id, object_id, args);
    guard::finish(world, client_id, result);
}

fn add_exp_sp(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) -> Guard<()> {
    let target = target::current_player(world, object_id).or_sm(sm_ids::INVALID_TARGET)?;
    match (
        args.len(),
        helpers::nth_arg::<i64>(args, 0),
        helpers::nth_arg::<i64>(args, 1),
    ) {
        (2, Some(exp), Some(sp)) if exp != 0 || sp != 0 => {
            let name = helpers::player_name_or_empty(world, target);
            if let Some(tcid) = helpers::client_for_player(world, target) {
                helpers::send_message(
                    world,
                    tcid,
                    &format!("Admin is adding you {exp} xp and {sp} sp."),
                );
            }
            super::death::add_exp_and_sp(world, target, exp as f64, sp as f64);
            helpers::send_message(
                world,
                client_id,
                &format!("Added {exp} xp and {sp} sp to {name}."),
            );
        }
        (2, Some(_), Some(_)) => {}
        _ => helpers::send_message(world, client_id, "Usage: //add_exp_sp exp sp"),
    }
    admin_add_exp_sp_menu(world, client_id, object_id);
    Ok(())
}

/// `//remove_exp_sp <exp> <sp>`: takes XP and SP from the selected player, who can lose
/// levels.
pub(super) fn admin_remove_exp_sp(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
) {
    let result = remove_exp_sp(world, client_id, object_id, args);
    guard::finish(world, client_id, result);
}

fn remove_exp_sp(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) -> Guard<()> {
    let target = target::current_player(world, object_id).or_sm(sm_ids::INVALID_TARGET)?;
    match (
        args.len(),
        helpers::nth_arg::<i64>(args, 0),
        helpers::nth_arg::<i64>(args, 1),
    ) {
        (2, Some(exp), Some(sp)) if exp != 0 || sp != 0 => {
            let name = helpers::player_name_or_empty(world, target);
            if let Some(tcid) = helpers::client_for_player(world, target) {
                helpers::send_message(
                    world,
                    tcid,
                    &format!("Admin is removing you {exp} xp and {sp} sp."),
                );
            }
            super::death::remove_exp_and_sp(world, target, exp, sp);
            helpers::send_message(
                world,
                client_id,
                &format!("Removed {exp} xp and {sp} sp from {name}."),
            );
        }
        (2, Some(_), Some(_)) => {}
        _ => helpers::send_message(world, client_id, "Usage: //remove_exp_sp exp sp"),
    }
    admin_add_exp_sp_menu(world, client_id, object_id);
    Ok(())
}

/// Shows `expsp.htm` for the selected player. The item id 1 in the packet keeps the window
/// open when a button is pressed.
pub(super) fn admin_add_exp_sp_menu(world: &mut World, client_id: u32, object_id: i32) {
    let result = add_exp_sp_menu(world, client_id, object_id);
    guard::finish(world, client_id, result);
}

fn add_exp_sp_menu(world: &mut World, client_id: u32, object_id: i32) -> Guard<()> {
    let target = target::current_player(world, object_id).or_sm(sm_ids::INVALID_TARGET)?;
    let Some(p) = world.objects.get_component::<Player>(&target) else {
        return Ok(());
    };
    // The class is shown as its number.
    let r: Vec<(&str, String)> = vec![
        ("name", p.name.clone()),
        ("level", p.level.to_string()),
        ("xp", p.exp.to_string()),
        ("sp", p.sp.to_string()),
        ("class", p.class_id.to_string()),
    ];
    super::menu::show_admin_html_replace(world, client_id, "expsp.htm", &r);
    Ok(())
}

/// `//add_level <n>` and `//set_level <n>`: changes the level of the target or the GM.
pub(super) fn admin_change_level(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
    set: bool,
) {
    let Some(value) = helpers::nth_arg::<i32>(args, 0) else {
        helpers::send_message(
            world,
            client_id,
            if set {
                "Usage: //set_level <level>"
            } else {
                "Usage: //add_level <levels>"
            },
        );
        return;
    };
    let target = target::current_player(world, object_id).unwrap_or(object_id);
    let Some(current) = world
        .objects
        .get_component::<Player>(&target)
        .map(|p| p.level)
    else {
        return;
    };
    // The highest level that `//set_level` accepts, lower for a subclass. The level is
    // limited once more afterwards, so the highest accepted value ends one level lower.
    let max_level = world.data.experience.max_level as i32;
    let max_level = if world
        .objects
        .get_component::<Player>(&target)
        .is_some_and(|p| p.class_index != 0)
        && world.cfg.character.max_subclass_level < max_level
    {
        world.cfg.character.max_subclass_level
    } else {
        max_level
    };
    if set && !(1..=max_level).contains(&value) {
        helpers::send_message(
            world,
            client_id,
            &format!("You must specify level between 1 and {max_level}."),
        );
        return;
    }
    let new_level = if set { value } else { current + value }.clamp(1, max_level);
    // The XP is set to the start of the level that the player really gets, which can be
    // lower than the one typed.
    let exp = world
        .data
        .experience
        .exp_for_level(super::death::cap_level(world, new_level));
    if let Some(p) = world.objects.get_component_mut::<Player>(&target) {
        p.exp = exp;
    }
    super::death::set_level(world, target, new_level);
}

/// The integer `Player` fields `//editchar` can set directly.
#[derive(Clone, Copy)]
pub(super) enum IntField {
    Karma,
    Pk,
    Pvp,
}

impl IntField {
    fn label(self) -> &'static str {
        match self {
            IntField::Karma => "Karma",
            IntField::Pk => "PK count",
            IntField::Pvp => "PvP count",
        }
    }
}

/// `//setkarma`, `//setpk` and `//setpvp <n>`: sets a number of the target or the GM.
pub(super) fn set_int_field(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    field: IntField,
    args: &[&str],
) {
    let Some(value) = helpers::nth_arg::<i32>(args, 0) else {
        helpers::send_message(
            world,
            client_id,
            &format!("Usage: //set{} <value>", field.label().to_lowercase()),
        );
        return;
    };
    set_field_value(world, client_id, object_id, field, value);
}

pub(super) fn set_field_value(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    field: IntField,
    value: i32,
) {
    let target = target_player(world, object_id);
    if let IntField::Karma = field {
        set_target_karma(world, client_id, target, value);
        return;
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&target) {
        match field {
            IntField::Karma => unreachable!("handled by set_target_karma"),
            IntField::Pk => p.pk_kills = value,
            IntField::Pvp => p.pvp_kills = value,
        }
    }
    crate::game_loop::character::player_info::broadcast_user_info(world, target);
    helpers::send_message(
        world,
        client_id,
        &format!("{} set to {value}.", field.label()),
    );
}

/// `//setkarma <n>` and `//nokarma`: sets the target's karma. Negative values are refused.
fn set_target_karma(world: &mut World, client_id: u32, target: i32, value: i32) {
    if value < 0 {
        helpers::send_message(
            world,
            client_id,
            "You must enter a value for karma greater than or equal to 0.",
        );
        return;
    }
    let Some((old, name)) = world
        .objects
        .get_component::<Player>(&target)
        .map(|p| (p.karma, p.name.clone()))
    else {
        return;
    };
    crate::game_loop::combat::pvp::set_karma(world, target, value);
    helpers::send_sm_to_player(
        world,
        target,
        crate::network::server_packets::sm_ids::YOUR_KARMA_HAS_BEEN_CHANGED_TO_S1,
        &[crate::network::server_packets::SmParam::Int(value)],
    );
    helpers::send_message(
        world,
        client_id,
        &format!("Successfully Changed karma for {name} from ({old}) to ({value})."),
    );
}

/// `//setclass <id>`: changes the class of the target and gives the skills of the new
/// class. Old skills stay, and dyes that the class may not wear are removed. Without an
/// argument a page with all classes opens.
pub(super) fn admin_setclass(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let Some(class_id) = helpers::nth_arg::<i32>(args, 0) else {
        super::menu::show_admin_html(world, client_id, "setclass/human_fighter.htm");
        return;
    };
    if world.data.player_templates.get(class_id).is_none() {
        helpers::send_message(
            world,
            client_id,
            &format!("Class id {class_id} does not exist."),
        );
        return;
    }
    let target = target_player(world, object_id);
    // For a player on a subclass this changes the subclass and not the base class.
    if crate::game_loop::character::subclass::set_class_id(world, target, class_id) {
        helpers::send_message(world, client_id, &format!("Class set to {class_id}."));
    } else {
        helpers::send_message(
            world,
            client_id,
            &format!("Class id {class_id} does not exist."),
        );
    }
}

/// `//settitle <text>`: sets the title of the target.
pub(super) fn admin_set_title(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    let title = args.join(" ");
    let target = target_player(world, object_id);
    if let Some(p) = world.objects.get_component_mut::<Player>(&target) {
        p.title = title;
    }
    crate::game_loop::character::player_info::broadcast_user_info(world, target);
    helpers::send_message(world, client_id, "Title changed.");
}

/// `//setcolor` and `//settcolor <hex>`: sets the color of the target's name or title.
pub(super) fn admin_set_color(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
    title: bool,
) {
    let Some(color) = args
        .first()
        .and_then(|s| i32::from_str_radix(s.trim_start_matches("0x"), 16).ok())
    else {
        helpers::send_message(world, client_id, "Usage: //setcolor <hex, e.g. FF0000>");
        return;
    };
    let target = target_player(world, object_id);
    if let Some(p) = world.objects.get_component_mut::<Player>(&target) {
        if title {
            p.title_color = color;
        } else {
            p.name_color = color;
        }
    }
    crate::game_loop::character::player_info::broadcast_user_info(world, target);
    helpers::send_message(world, client_id, "Color changed.");
}

/// `//setsex`: changes the sex of the target.
pub(super) fn admin_set_sex(world: &mut World, client_id: u32, object_id: i32) {
    let target = target_player(world, object_id);
    if let Some(p) = world.objects.get_component_mut::<Player>(&target) {
        p.is_female = !p.is_female;
    }
    crate::game_loop::character::player_info::broadcast_user_info(world, target);
    helpers::send_message(world, client_id, "Gender flipped.");
}

/// `//set<slot> <value>`: sets the enchant level of the item that the target wears in this
/// slot.
pub(super) fn admin_set_enchant(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    slot: PaperdollSlot,
    args: &[&str],
) {
    let Some(value) = helpers::nth_arg::<i32>(args, 0).filter(|v| (0..=127).contains(v)) else {
        helpers::send_message(world, client_id, "Usage: //set<slot> <0..127>");
        return;
    };
    let target = target::current_player(world, object_id).unwrap_or(object_id);
    let changed = world
        .objects
        .get_component_mut::<Inventory>(&target)
        .and_then(|inv| inv.set_paperdoll_enchant(slot, value));
    let Some(item_oid) = changed else {
        helpers::send_message(world, client_id, "No item equipped in that slot.");
        return;
    };
    let changes = inventory::modified_changes(world, target, &[item_oid]);
    inventory::send_inventory_update(world, target, changes);
    crate::game_loop::character::player_info::broadcast_user_info(world, target);
    helpers::send_message(world, client_id, &format!("Enchant set to +{value}."));
}

/// `//setsubclass <classId>`: gives the target another subclass. Without an argument it
/// lists the ones they have.
pub(super) fn admin_setsubclass(world: &mut World, client_id: u32, object_id: i32, args: &[&str]) {
    use crate::game_loop::character::subclass::{AddError, add_subclass};

    let target = target_player(world, object_id);
    let Some(class_id) = helpers::nth_arg::<i32>(args, 0) else {
        let listing = world
            .objects
            .get_component::<Player>(&target)
            .map(|p| {
                let mut s = format!(
                    "Base class {} (index 0){}",
                    p.base_class_id,
                    if p.class_index == 0 { " [active]" } else { "" }
                );
                for sub in &p.subclasses {
                    s.push_str(&format!(
                        "\nSubclass {} (index {}, level {}){}",
                        sub.class_id,
                        sub.class_index,
                        sub.level,
                        if p.class_index == sub.class_index {
                            " [active]"
                        } else {
                            ""
                        }
                    ));
                }
                s
            })
            .unwrap_or_default();
        helpers::send_message(world, client_id, &listing);
        return;
    };

    match add_subclass(world, target, class_id) {
        Ok(index) => helpers::send_message(
            world,
            client_id,
            &format!("Added subclass {class_id} in slot {index}."),
        ),
        Err(AddError::SlotsFull) => {
            helpers::send_message(world, client_id, "No free subclass slots.")
        }
        Err(AddError::AlreadyHave) => {
            helpers::send_message(world, client_id, "That class is already held.")
        }
        Err(AddError::UnknownClass) => helpers::send_message(
            world,
            client_id,
            &format!("Class id {class_id} does not exist."),
        ),
    }
}

/// `//changesubclass <index>`: switches the target to another of their classes. 0 is the
/// base class.
pub(super) fn admin_changesubclass(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    args: &[&str],
) {
    let Some(index) = helpers::nth_arg::<i32>(args, 0) else {
        helpers::send_message(
            world,
            client_id,
            "Usage: //changesubclass <index> (0 = base class)",
        );
        return;
    };
    let target = target_player(world, object_id);
    if crate::game_loop::character::subclass::set_active_class(world, target, index) {
        helpers::send_message(
            world,
            client_id,
            &format!("Active class index is now {index}."),
        );
    } else {
        helpers::send_message(
            world,
            client_id,
            "No such subclass slot (or it is already active).",
        );
    }
}
