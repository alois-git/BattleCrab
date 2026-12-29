//! Helpers for the pages of the community board: who may use it, taking fees, and loading
//! pages.

use super::send_cb_html;
use crate::game_loop::character::inventory;
use crate::game_loop::client::user_commands::in_combat;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::helpers::send_message;
use crate::model::Player;
use crate::model::components::combat::Casting;
use crate::model::inventory::Inventory;
use crate::session::ClientSession;
use crate::world::World;
use tracing::warn;

/// Re-render a Custom sub-page after an action (the `page` tail the action
/// bypasses carry, e.g. `buffer/main` or `buffer/schemes.html`), with an
/// optional error banner. No-op if the tail is missing.
pub(super) fn serve_page(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    page: Option<&str>,
    error_message: &str,
) {
    let Some(page) = page.filter(|p| !p.is_empty()) else {
        return;
    };
    // Some commands name the page without ".html".
    let file = if page.ends_with(".html") {
        page.to_string()
    } else {
        format!("{page}.html")
    };
    let rel = format!("data/html/CommunityBoard/Custom/{file}");
    let Some(html) = read_html(world, client_id, &rel) else {
        warn!("CommunityBoard: missing sub-page [{rel}].");
        return;
    };
    let html = finalize_custom(world, object_id, html, error_message);
    send_cb_html(world, client_id, &html);
}

/// Fills in the navigation and the error message.
pub(super) fn finalize_custom(
    world: &World,
    object_id: i32,
    html: String,
    error_message: &str,
) -> String {
    let navigation = read_html_for(
        world,
        object_id,
        "data/html/CommunityBoard/Custom/navigation.html",
    )
    .unwrap_or_default();
    html.replace("%navigation%", &navigation)
        .replace("%errorMessage%", error_message)
}

/// The `_bbs*` commands `HomeBoard.CUSTOM_COMMANDS` guards behind the combat
/// check (everything but `_bbshome`/`_bbstop`).
pub(super) fn is_custom_action(command: &str) -> bool {
    let c = first_token(command);
    matches!(
        c,
        "_bbspremium"
            | "_bbsexcmultisell"
            | "_bbsmultisell"
            | "_bbssell"
            | "_bbsteleport"
            | "_bbsbuff"
            | "_bbsheal"
            | "_bbsdelevel"
    )
}

/// The command word up to the first `;` or space (`_bbsteleport;1 2 3` →
/// `_bbsteleport`).
pub(super) fn first_token(command: &str) -> &str {
    command.split([';', ' ']).next().unwrap_or(command)
}

/// Whether the player is fighting, casting, dead, in a duel or match, or in a siege or PvP
/// zone.
pub(super) fn is_busy(world: &World, object_id: i32) -> bool {
    let casting = world.objects.has_component::<Casting>(&object_id);
    let pvp = world
        .objects
        .get_component::<crate::model::components::combat::PvpState>(&object_id)
        .is_some_and(|s| s.flag > 0);
    let dead = is_dead(world, object_id);
    // The combat stance, which lasts 15 seconds after the last attack.
    let is_in_combat = in_combat(world, object_id);
    let in_duel = crate::game_loop::combat::duel::is_in_duel(world, object_id);
    let in_olympiad = crate::game_loop::olympiad::in_match(world, object_id);
    // The zone counts even while no siege is running.
    let in_pvp_zone = crate::game_loop::combat::pvp::is_in_siege(world, object_id)
        || crate::game_loop::space::zones::has_zone_flag(
            world,
            object_id,
            crate::data::zone_data::ZoneKind::Siege,
        )
        || crate::game_loop::space::zones::has_zone_flag(
            world,
            object_id,
            crate::data::zone_data::ZoneKind::Pvp,
        );
    let on_event = crate::game_loop::events::is_on_event(world, object_id);
    casting || pvp || dead || is_in_combat || in_duel || in_olympiad || in_pvp_zone || on_event
}

pub(super) fn karma(world: &World, object_id: i32) -> i32 {
    world
        .objects
        .get_component::<Player>(&object_id)
        .map(|p| p.karma)
        .unwrap_or(0)
}

pub(super) fn account_of(world: &World, client_id: u32) -> Option<String> {
    match world.clients.get(&client_id) {
        Some(ClientSession::InGame(s)) => Some(s.account().to_string()),
        _ => None,
    }
}

/// Takes the price of an action. Tells the player if it is too much.
pub(super) fn charge(world: &mut World, client_id: u32, object_id: i32, price: i64) -> bool {
    let currency = world.cfg.community_board.currency_id;
    charge_item(world, client_id, object_id, currency, price)
}

/// Takes items as the price of an action and returns whether the player could pay. A price
/// of 0 or less is free.
pub(super) fn charge_item(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    item_id: i32,
    price: i64,
) -> bool {
    if price <= 0 {
        return true;
    }
    let have = world
        .objects
        .get_component::<Inventory>(&object_id)
        .map(|inv| inv.count_of(item_id))
        .unwrap_or(0);
    if have < price || !inventory::take_items(world, client_id, object_id, item_id, price) {
        send_message(world, client_id, "Not enough currency!");
        return false;
    }
    true
}

/// Reads a page for this client. Game masters can be shown the path of the file
/// (`GMDebugHtmlPaths`).
pub(super) fn read_html(world: &World, client_id: u32, rel: &str) -> Option<String> {
    crate::data::htm_cache::read_htm_for_client(
        world,
        client_id,
        format!("{}{rel}", world.data.root),
    )
}

/// [`read_html`] for the handlers that hold the viewer's object id instead.
pub(super) fn read_html_for(world: &World, object_id: i32, rel: &str) -> Option<String> {
    crate::data::htm_cache::read_htm_for(world, object_id, format!("{}{rel}", world.data.root))
}
