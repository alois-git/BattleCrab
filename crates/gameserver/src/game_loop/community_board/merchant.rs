//! The merchant board: multisell, sell and the merchant page.

use super::finalize_custom;
use super::read_html;
use super::send_cb_html;
use crate::game_loop::helpers::send_to_client;
use crate::model::inventory::Inventory;
use crate::world::World;
use tracing::warn;
/// `HomeBoard`'s `_bbsmultisell;<id>,<page>` / `_bbsexcmultisell;<id>,<page>`
/// branch: open the multisell window, then re-render the named Custom page (the
/// nav pages pass `_bbstop`, whose file is absent → no re-render, exactly like
/// Java's null `returnHtml`).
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

/// `HomeBoard`'s `_bbssell;<page>` branch: re-render the named page and open
/// the merchant `SellList` window (CT_0 sends `new SellList(player)`).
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

/// The accompanying-page render for the merchant branches: like [`serve_page`]
/// but silent when the file is missing (the `_bbstop` sentinel names no file
/// and is hit on every purchase — Java just leaves the board unchanged).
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
