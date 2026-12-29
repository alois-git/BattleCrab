//! The merchant board: multisell, sell and the merchant page.

use super::finalize_custom;
use super::read_html;
use super::send_cb_html;
use crate::game_loop::helpers::send_to_client;
use crate::model::inventory::Inventory;
use crate::world::World;
use tracing::warn;
/// `_bbsmultisell;<id>,<page>` and `_bbsexcmultisell;<id>,<page>`: opens the multisell
/// window and shows the named page again. The menu sends `_bbstop` as the page, which has
/// no file, so the board stays as it is.
pub(super) fn do_multisell(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    command: &str,
    exchange: bool,
) {
    let prefix = if exchange {
        "_bbsexcmultisell;"
    } else {
        "_bbsmultisell;"
    };
    let Some(rest) = command.strip_prefix(prefix) else {
        return;
    };
    let mut opts = rest.split(',');
    let Some(list_id) = opts.next().and_then(|s| s.trim().parse::<i32>().ok()) else {
        warn!("CommunityBoard: bad multisell command [{command}].");
        return;
    };
    let page = opts.next().map(str::trim);
    render_merchant_page(world, client_id, object_id, page);
    crate::game_loop::commerce::multisell::separate_and_send(
        world, client_id, object_id, None, list_id, exchange,
    );
}

/// `_bbssell;<page>`: opens the window to sell items and shows the page again.
pub(super) fn do_sell(world: &mut World, client_id: u32, object_id: i32, command: &str) {
    let page = command.strip_prefix("_bbssell;").map(str::trim);
    render_merchant_page(world, client_id, object_id, page);
    let collar = crate::game_loop::servitor::active_pet_collar(world, object_id);
    if let Some(inv) = world.objects.get_component::<Inventory>(&object_id) {
        send_to_client(
            world,
            client_id,
            crate::network::trade::sell_list(inv, &world.data, collar),
        );
    }
}

/// Like [`serve_page`], but silent if the file is missing, as it is for `_bbstop`.
pub(super) fn render_merchant_page(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    page: Option<&str>,
) {
    let Some(page) = page.filter(|p| !p.is_empty()) else {
        return;
    };
    let file = if page.ends_with(".html") {
        page.to_string()
    } else {
        format!("{page}.html")
    };
    let rel = format!("data/html/CommunityBoard/Custom/{file}");
    let Some(html) = read_html(world, client_id, &rel) else {
        return;
    };
    let html = finalize_custom(world, object_id, html, "");
    send_cb_html(world, client_id, &html);
}
