//! Sends html pages to clients. The links of every page are recorded, because a client may
//! only send back a link that it was shown. [`validate_html_action`] checks that.

use super::client_for_player;
use super::send_to_client;
use crate::model::html_actions::HtmlActionScope;
use crate::network::server_packets;
use crate::world::World;

/// Shows a page in the dialog window. `origin_object_id` is the object it belongs to, or 0.
/// The links only work while the player is near this object.
pub(crate) fn send_npc_html(world: &World, client_id: u32, origin_object_id: i32, html: &str) {
    send_item_html(world, client_id, origin_object_id, 0, html);
}

/// Like [`send_npc_html`], but by object id. Does nothing if the player is offline.
pub(crate) fn send_npc_html_to_player(
    world: &World,
    player: i32,
    origin_object_id: i32,
    html: &str,
) {
    if let Some(client_id) = client_for_player(world, player) {
        send_npc_html(world, client_id, origin_object_id, html);
    }
}

/// Like [`send_npc_html`], but if `item_id` is not 0 the window stays open after a click.
/// Used for books and the pages of game masters.
pub(crate) fn send_item_html(
    world: &World,
    client_id: u32,
    origin_object_id: i32,
    item_id: i32,
    html: &str,
) {
    let scope = if item_id == 0 {
        HtmlActionScope::NpcHtml
    } else {
        HtmlActionScope::NpcItemHtml
    };
    record_html_actions(world, client_id, scope, origin_object_id, html);
    send_to_client(
        world,
        client_id,
        server_packets::npc_html_message_item(origin_object_id, item_id, html),
    );
}

/// Sends a dialog without recording its links, as for the clan notice at login and the hero
/// diary. It still replaces the open dialog, so the links of the old page are forgotten.
pub(crate) fn send_npc_html_unvalidated(world: &World, client_id: u32, html: &str) {
    clear_html_actions(world, client_id, HtmlActionScope::NpcHtml);
    send_to_client(world, client_id, server_packets::npc_html_message(0, html));
}

/// `TutorialShowHtml`.
pub(crate) fn send_tutorial_html(world: &World, client_id: u32, html: &str) {
    record_html_actions(world, client_id, HtmlActionScope::TutorialHtml, 0, html);
    send_to_client(world, client_id, server_packets::tutorial_show_html(html));
}

/// `TutorialCloseHtml`: the tutorial page's actions go with the window.
pub(crate) fn send_tutorial_close(world: &World, client_id: u32) {
    clear_html_actions(world, client_id, HtmlActionScope::TutorialHtml);
    send_to_client(world, client_id, server_packets::tutorial_close_html());
}

/// Record the actions of a page sent by other means (the community board's
/// `ShowBoard` chunks).
pub(crate) fn record_html_actions(
    world: &World,
    client_id: u32,
    scope: HtmlActionScope,
    origin_object_id: i32,
    html: &str,
) {
    let Some(cache) = world
        .clients
        .get(&client_id)
        .and_then(|cs| cs.html_actions())
    else {
        return;
    };
    let mut cache = cache.borrow_mut();
    cache.record(scope, origin_object_id, html);
    if world.cfg.general.html_action_cache_debug {
        tracing::info!(
            "Html actions of client {client_id} ({scope:?}, origin {origin_object_id}): {:?}",
            cache.actions(scope)
        );
    }
}

fn clear_html_actions(world: &World, client_id: u32, scope: HtmlActionScope) {
    if let Some(cache) = world
        .clients
        .get(&client_id)
        .and_then(|cs| cs.html_actions())
    {
        cache.borrow_mut().clear(scope);
    }
}

/// The object id of the NPC whose open page offers `action`, which is a bypass command or
/// `link <path>`. `None` if no open page offers it.
pub(crate) fn validate_html_action(world: &World, client_id: u32, action: &str) -> Option<i32> {
    world
        .clients
        .get(&client_id)
        .and_then(|cs| cs.html_actions())
        .and_then(|cache| cache.borrow().validate(action))
}

/// For tests: allows `action` as if an open page of `origin_object_id` offered it. It
/// replaces the action that the last call allowed. Prefer to send the real page.
#[cfg(test)]
pub(crate) fn allow_html_action_for_test(
    world: &World,
    client_id: u32,
    origin_object_id: i32,
    action: &str,
) {
    let html = match action.strip_prefix("link ") {
        Some(path) => format!("<a action=\"link {path}\">test</a>"),
        None => format!("<a action=\"bypass -h {action}\">test</a>"),
    };
    record_html_actions(
        world,
        client_id,
        HtmlActionScope::CommunityBoard,
        origin_object_id,
        &html,
    );
}
