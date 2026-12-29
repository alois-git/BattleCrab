//! Shows the pages that scripts return.

use super::QuestScript;
use crate::game_loop::helpers::{send_action_failed, send_npc_html};
use crate::world::World;
use std::sync::Arc;
use tracing::warn;
/// Shows what a script returned. A file name opens that page, `<html>` opens a window with
/// the text, and any other text becomes a system message.
pub(super) fn show_result(
    world: &mut World,
    client_id: u32,
    npc_oid: i32,
    script: &Arc<dyn QuestScript>,
    res: Option<String>,
) {
    let Some(res) = res else { return };
    if res.is_empty() {
        return;
    }
    if res.ends_with(".htm") || res.ends_with(".html") {
        show_html_file(world, client_id, npc_oid, script, &res);
    } else if res.starts_with("<html") {
        let player_name = player_name_of_client(world, client_id);
        let content = res
            .replace("%objectId%", &npc_oid.to_string())
            .replace("%playername%", &player_name)
            .replace("%questname%", script.name());
        send_npc_html(world, client_id, npc_oid, &content);
        send_action_failed(world, client_id);
    } else {
        crate::game_loop::helpers::send_message(world, client_id, &res);
    }
}

/// Sends a page. A `.htm` page of a real quest (id 1 to 19999, but not 999) opens in the
/// quest window, any other in the chat window. A missing file sends nothing.
pub(super) fn show_html_file(
    world: &mut World,
    client_id: u32,
    npc_oid: i32,
    script: &Arc<dyn QuestScript>,
    filename: &str,
) {
    let quest_window = !filename.ends_with(".html");
    let viewer = world.player_oid(client_id).unwrap_or(0);
    let Some(content) = load_quest_html(world, viewer, script, filename) else {
        warn!("Quest {}: missing html [{filename}].", script.name());
        return;
    };
    let player_name = player_name_of_client(world, client_id);
    let content = content
        .replace("%objectId%", &npc_oid.to_string())
        .replace("%playername%", &player_name)
        // The shared Saga htmls are quest-agnostic; their bypass buttons carry
        // `%questname%` so one html set serves all 31 Sagas.
        .replace("%questname%", script.name());
    // Interlude has no quest-window html packet: everything is an
    // `NpcHtmlMessage`.
    let _ = quest_window;
    send_npc_html(world, client_id, npc_oid, &content);
    send_action_failed(world, client_id);
}

/// Reads a page from the script's own folder, or else from `data/scripts/quests/<Name>/`.
///
/// Some scripts name a `.html` page that only exists as `.htm`. That file is then read
/// instead, but [`show_html_file`] still chooses the window by the name the script
/// returned.
pub(super) fn load_quest_html(
    world: &World,
    viewer_oid: i32,
    script: &Arc<dyn QuestScript>,
    filename: &str,
) -> Option<String> {
    // Scripts often return the client's event as the name of the page, so the client
    // controls the name. It must not lead out of the script's folder.
    if filename.contains("..") || filename.starts_with('/') || filename.contains('\\') {
        warn!("Quest {}: refused html path [{filename}].", script.name());
        return None;
    }
    load_quest_html_exact(world, viewer_oid, script, filename).or_else(|| {
        let htm = filename.strip_suffix(".html")?;
        load_quest_html_exact(world, viewer_oid, script, &format!("{htm}.htm"))
    })
}

fn load_quest_html_exact(
    world: &World,
    viewer_oid: i32,
    script: &Arc<dyn QuestScript>,
    filename: &str,
) -> Option<String> {
    let root = &world.data.root;
    crate::data::htm_cache::read_htm_for(
        world,
        viewer_oid,
        format!("{root}data/scripts/{}/{filename}", script.html_dir()),
    )
    .or_else(|| {
        crate::data::htm_cache::read_htm_for(
            world,
            viewer_oid,
            format!("{root}data/scripts/quests/{}/{filename}", script.name()),
        )
    })
}

/// The page `data/html/noquest.htm`, or a default text if the file is missing.
pub(super) fn no_quest_html(world: &World, viewer_oid: i32) -> String {
    crate::data::htm_cache::read_htm_for(
        world,
        viewer_oid,
        format!("{}data/html/noquest.htm", world.data.root),
    )
        .unwrap_or_else(|| "<html><body>You are either not on a quest that involves this NPC, or you don't meet this NPC's minimum quest requirements.</body></html>".to_string())
}

pub(super) fn send_no_quest_html(world: &mut World, client_id: u32, npc_oid: i32) {
    let viewer = world.player_oid(client_id).unwrap_or(0);
    let content = no_quest_html(world, viewer).replace("%objectId%", &npc_oid.to_string());
    send_npc_html(world, client_id, npc_oid, &content);
}

pub(super) fn player_name_of_client(world: &World, client_id: u32) -> String {
    if let Some(crate::session::ClientSession::InGame(session)) = world.clients.get(&client_id) {
        world
            .objects
            .get_component::<crate::model::Player>(&session.player_object_id())
            .map(|p| p.name.clone())
            .unwrap_or_default()
    } else {
        String::new()
    }
}
