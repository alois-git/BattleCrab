//! Shortcut-panel and macro handlers (G9.6, plan:
//! `PLAN_MACROS_SHORTCUTS.md`) — ports of `RequestShortCutReg`/`Del`,
//! `RequestMakeMacro`/`DeleteMacro`, and the `ShortCuts.updateShortCuts`
//! skill-upgrade hook. Macro execution is client-side; the only server-side
//! control point is registration, which is where the no-recurring-macros
//! deviation lives (see `handle_request_make_macro`).

use crate::game_loop::helpers::send_to_client as send;
use crate::model::components::player::{Macros, Shortcuts};
use crate::model::shortcut::{MacroType, Shortcut, ShortcutType};
use crate::network::client_packets as cp;
use crate::network::server_packets::{self, sm_ids, system_message_with};
use crate::session::ClientSession;
use crate::world::World;

/// The in-game player behind a client, or `None` (Java's `getPlayer() ==
/// null` gate).
fn ingame_object_id(world: &World, client_id: u32) -> Option<i32> {
    match world.clients.get(&client_id) {
        Some(ClientSession::InGame(s)) => Some(s.player_object_id()),
        _ => None,
    }
}

/// CT_0 `RequestShortcutReg.runImpl` + `Shortcuts.registerShortcut`: pages
/// 0-10 only. An ITEM/ACTION/MACRO/RECIPE slot is stored (an ITEM only when
/// the object is in the inventory) and echoed with `ShortcutRegister` either
/// way; a SKILL slot takes the player's own level of that skill and is stored
/// and echoed only when they know it.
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

/// CT_0 `RequestShortcutDel.runImpl` (pages 0-10).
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

/// CT_0 `Shortcuts.deleteShortcut`: remove + persist; an ITEM slot holding an
/// auto-used shot disarms it (`ExAutoSoulShot(id, 0)`); then the whole panel
/// is re-sent (`ShortcutInit`, there is no per-slot delete packet) followed by
/// an `ExAutoSoulShot(id, 1)` per still-armed shot, since the fresh panel
/// clears the client's auto-use glow.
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
    if let Some(shortcuts) = world.objects.get_component::<Shortcuts>(&object_id) {
        send(world, client_id, server_packets::shortcut_init(shortcuts));
    }
    for shot_id in crate::game_loop::items::auto_shots(world, object_id) {
        send(
            world,
            client_id,
            crate::network::enter_world::ex_auto_soul_shot(shot_id, true),
        );
    }
}

/// CT_0 `MacroList.sendUpdate`: bump the revision, then re-send every macro.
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

/// CT_0 `RequestMakeMacro.runImpl` + `MacroList.registerMacro` (which ends in
/// `sendUpdate`, the full list re-send), with one deliberate deviation: macros
/// carrying
/// a `SHORTCUT`-type command are rejected (SM 810 "Invalid macro"). That
/// command type ("press panel slot X") is what enables the classic
/// recurring/looping AFK macro — a macro whose last command presses a slot
/// holding a macro, possibly its own — and since execution is client-side,
/// refusing to register it is the only enforcement point. Java accepts them.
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
    if pkt.macro_.id == 0 && macro_count >= 24 {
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

/// CT_0 `RequestDeleteMacro.runImpl` + `MacroList.deleteMacro`: remove +
/// persist, cascade-delete every panel slot holding the macro, then
/// `sendUpdate` (the full list re-send) — all three even for an unknown id.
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

/// Port of `ShortCuts.updateShortCuts` — a learned/auto-granted skill
/// upgrade rewrites every SKILL slot holding it (new level, `ShortCutRegister`
/// echo per slot, row upsert). Called from `RequestAcquireSkill` and the
/// level-up `rewardSkills` grants.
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

/// Port of the `Player.removeSkill` shortcut cascade: drop every panel slot
/// holding `skill_id` as a SKILL shortcut (transform skills 3080–3259 are left
/// in place, per Java), persist each deletion, and re-send the panel once
/// (Java's `deleteShortCut` → `ShortCutInit`). Used when a delevel removes a
/// skill outright.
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
