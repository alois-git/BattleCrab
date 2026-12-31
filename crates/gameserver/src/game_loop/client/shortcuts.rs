//! Shortcuts and macros. The client runs macros itself. The server only stores them, and
//! refuses those that could repeat forever (see [`handle_request_make_macro`]).

use crate::game_loop::helpers::send_to_client as send;
use crate::model::components::player::{Macros, Shortcuts};
use crate::model::shortcut::{MacroType, Shortcut, ShortcutType};
use crate::network::client_packets as cp;
use crate::network::server_packets::{self, sm_ids, system_message_with};
use crate::session::ClientSession;
use crate::world::World;

fn ingame_object_id(world: &World, client_id: u32) -> Option<i32> {
    match world.clients.get(&client_id) {
        Some(ClientSession::InGame(s)) => Some(s.player_object_id()),
        _ => None,
    }
}

/// Stores a shortcut on pages 0 to 10 and confirms it. A shortcut to an item is only stored
/// if the player has the item, but still confirmed. One to a skill needs the skill, and
/// always gets the level that the player knows.
pub(crate) fn handle_request_short_cut_reg(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::shortcuts::RequestShortCutReg::read(body) else {
        return;
    };
    if !(0..=10).contains(&pkt.page) {
        return;
    }
    let Some(object_id) = ingame_object_id(world, client_id) else {
        return;
    };

    let level = match pkt.kind {
        ShortcutType::Item | ShortcutType::Action | ShortcutType::Macro | ShortcutType::Recipe => {
            -1
        }
        ShortcutType::Skill => {
            let level = world
                .objects
                .get_component::<crate::model::components::skills::SkillBook>(&object_id)
                .and_then(|b| b.0.get(&pkt.id).copied())
                .unwrap_or(0);
            if level <= 0 {
                return;
            }
            level
        }
        ShortcutType::None | ShortcutType::Bookmark => return,
    };
    let sc = Shortcut {
        slot: pkt.slot,
        page: pkt.page,
        kind: pkt.kind,
        id: pkt.id,
        level,
        character_type: 1,
        shared_reuse_group: -1,
    };
    let store = sc.kind != ShortcutType::Item
        || world
            .objects
            .get_component::<crate::model::inventory::Inventory>(&object_id)
            .is_some_and(|inv| inv.items().iter().any(|i| i.object_id == sc.id));
    if store && let Some(shortcuts) = world.objects.get_component_mut::<Shortcuts>(&object_id) {
        shortcuts.put(sc);
    }
    send(world, client_id, server_packets::shortcut_register(&sc));
}

pub(crate) fn handle_request_short_cut_del(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::shortcuts::RequestShortCutDel::read(body) else {
        return;
    };
    if !(0..=10).contains(&pkt.page) {
        return;
    }
    let Some(object_id) = ingame_object_id(world, client_id) else {
        return;
    };
    delete_shortcut(world, client_id, object_id, pkt.slot, pkt.page);
}

/// Removes every shortcut to a recipe that the player no longer has.
pub(crate) fn delete_recipe_shortcuts(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    recipe_id: i32,
) {
    let Some(shortcuts) = world.objects.get_component::<Shortcuts>(&object_id) else {
        return;
    };
    let places: Vec<(i32, i32)> = shortcuts
        .0
        .values()
        .filter(|s| s.kind == ShortcutType::Recipe && s.id == recipe_id)
        .map(|s| (s.slot, s.page))
        .collect();
    for (slot, page) in places {
        delete_shortcut(world, client_id, object_id, slot, page);
    }
}

/// Deletes a shortcut. If it was for a shot that is used automatically, that stops. The
/// client is told again which shots are automatic, as in aCis.
fn delete_shortcut(world: &mut World, client_id: u32, object_id: i32, slot: i32, page: i32) {
    let removed = world
        .objects
        .get_component_mut::<Shortcuts>(&object_id)
        .and_then(|shortcuts| shortcuts.remove(slot, page));
    let Some(removed) = removed else {
        return;
    };
    if removed.kind == ShortcutType::Item
        && let Some(item_id) =
            crate::game_loop::character::inventory::item_id_of(world, object_id, removed.id)
        && crate::game_loop::items::remove_auto_shot(world, object_id, item_id)
    {
        send(
            world,
            client_id,
            crate::network::enter_world::ex_auto_soul_shot(item_id, false),
        );
    }
    send(
        world,
        client_id,
        server_packets::shortcut_delete(removed.client_slot()),
    );
    for shot_id in crate::game_loop::items::auto_shots(world, object_id) {
        send(
            world,
            client_id,
            crate::network::enter_world::ex_auto_soul_shot(shot_id, true),
        );
    }
}

/// Sends all macros again.
fn send_macro_update(world: &mut World, client_id: u32, object_id: i32) {
    let Some(macros) = world.objects.get_component_mut::<Macros>(&object_id) else {
        return;
    };
    macros.revision += 1;
    let packets = server_packets::send_all_macros(macros);
    for packet in packets {
        send(world, client_id, packet);
    }
}

/// Stores a macro. Macros that press a shortcut are refused, because such a macro could
/// call itself and repeat forever. The client runs the macros, so this is the only place to
/// stop it.
pub(crate) fn handle_request_make_macro(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::shortcuts::RequestMakeMacro::read(body) else {
        return;
    };
    let Some(object_id) = ingame_object_id(world, client_id) else {
        return;
    };

    let reject =
        |world: &World, sm_id: i16| send(world, client_id, system_message_with(sm_id, &[]));
    let name = &pkt.macro_.name;
    if name.is_empty() {
        return reject(world, sm_ids::ENTER_THE_NAME_OF_THE_MACRO);
    }
    if pkt.commands_length > 255
        || name.chars().count() > 40
        || pkt.macro_.acronym.chars().count() > 4
    {
        return reject(
            world,
            sm_ids::INVALID_MACRO_REFER_TO_THE_HELP_FILE_FOR_INSTRUCTIONS,
        );
    }
    let is_new_macro = |m: &Macros| !m.entries.iter().any(|e| e.id == pkt.macro_.id);
    let (macro_count, name_taken) =
        world
            .objects
            .get_component::<Macros>(&object_id)
            .map_or((0, false), |m| {
                (
                    m.entries.len(),
                    m.entries
                        .iter()
                        .any(|e| e.name.eq_ignore_ascii_case(name) && e.id != pkt.macro_.id),
                )
            });
    let is_new = world
        .objects
        .get_component::<Macros>(&object_id)
        .is_some_and(is_new_macro);
    if is_new && macro_count >= 24 {
        return reject(world, sm_ids::YOU_MAY_CREATE_UP_TO_24_MACROS);
    }
    if name_taken {
        return reject(
            world,
            sm_ids::THAT_NAME_IS_ALREADY_ASSIGNED_TO_ANOTHER_MACRO,
        );
    }
    if pkt.macro_.descr.chars().count() > 32 {
        return reject(
            world,
            sm_ids::MACRO_DESCRIPTIONS_MAY_CONTAIN_UP_TO_32_CHARACTERS,
        );
    }
    // The no-recurring-macros deviation (see the fn doc).
    if pkt
        .macro_
        .commands
        .iter()
        .any(|c| c.kind == MacroType::Shortcut)
    {
        return reject(
            world,
            sm_ids::INVALID_MACRO_REFER_TO_THE_HELP_FILE_FOR_INSTRUCTIONS,
        );
    }

    let Some(macros) = world.objects.get_component_mut::<Macros>(&object_id) else {
        return;
    };
    macros.register(pkt.macro_);
    send_macro_update(world, client_id, object_id);
}

/// Deletes a macro and all shortcuts to it.
pub(crate) fn handle_request_delete_macro(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::shortcuts::RequestDeleteMacro::read(body) else {
        return;
    };
    let Some(object_id) = ingame_object_id(world, client_id) else {
        return;
    };

    if let Some(m) = world.objects.get_component_mut::<Macros>(&object_id) {
        m.delete(pkt.id);
    }

    let slots = world
        .objects
        .get_component::<Shortcuts>(&object_id)
        .map(|s| s.slots_of_macro(pkt.id))
        .unwrap_or_default();
    for (slot, page) in slots {
        delete_shortcut(world, client_id, object_id, slot, page);
    }

    send_macro_update(world, client_id, object_id);
}

/// Sets the new level of a skill in all shortcuts to it.
pub(crate) fn update_skill_shortcuts(
    world: &mut World,
    object_id: i32,
    skill_id: i32,
    skill_level: i32,
) {
    let Some(shortcuts) = world.objects.get_component_mut::<Shortcuts>(&object_id) else {
        return;
    };
    let mut updated = Vec::new();
    for sc in shortcuts.0.values_mut() {
        if sc.kind == ShortcutType::Skill && sc.id == skill_id {
            sc.level = skill_level;
            updated.push(*sc);
        }
    }
    if updated.is_empty() {
        return;
    }
    let client_id = crate::game_loop::helpers::client_for_player(world, object_id);
    for sc in updated {
        if let Some(client_id) = client_id {
            send(world, client_id, server_packets::shortcut_register(&sc));
        }
    }
}

/// Deletes all shortcuts to a skill the player lost. Transformation skills (3080 to 3259)
/// keep theirs.
pub(crate) fn remove_skill_shortcuts(world: &mut World, object_id: i32, skill_id: i32) {
    if (3080..=3259).contains(&skill_id) {
        return;
    }
    let Some(shortcuts) = world.objects.get_component::<Shortcuts>(&object_id) else {
        return;
    };
    let victims: Vec<(i32, i32)> = shortcuts
        .0
        .values()
        .filter(|sc| sc.kind == ShortcutType::Skill && sc.id == skill_id)
        .map(|sc| (sc.slot, sc.page))
        .collect();
    if victims.is_empty() {
        return;
    }
    if let Some(shortcuts) = world.objects.get_component_mut::<Shortcuts>(&object_id) {
        for &(slot, page) in &victims {
            shortcuts.remove(slot, page);
        }
    }
    if let (Some(client_id), Some(shortcuts)) = (
        crate::game_loop::helpers::client_for_player(world, object_id),
        world.objects.get_component::<Shortcuts>(&object_id),
    ) {
        send(world, client_id, server_packets::shortcut_init(shortcuts));
    }
}
