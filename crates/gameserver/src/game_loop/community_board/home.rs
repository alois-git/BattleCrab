//! The home page and the shell wrapper the custom boards render into.

use super::finalize_custom;
use super::read_html;
use super::send_cb_html;
use crate::world::World;
use tracing::warn;
/// A page that is only text. Mail, memos and friends do nothing yet.
pub(super) fn show_shell(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    file: &str,
    command: &str,
) {
    world
        .cb_last_bypass
        .insert(object_id, ("Board".to_string(), command.to_string()));
    if let Some(html) = read_html(
        world,
        client_id,
        &format!("data/html/CommunityBoard/{file}"),
    ) {
        send_cb_html(world, client_id, &html);
    }
}

/// `//bbs`: opens the home page for a game master.
pub(crate) fn open_home_for_admin(world: &mut World, client_id: u32, object_id: i32) {
    show_home(world, client_id, object_id, "_bbshome");
}

/// Shows the home page with the navigation.
pub(super) fn show_home(world: &mut World, client_id: u32, object_id: i32, command: &str) {
    let custom = world.cfg.community_board.custom_enabled;

    // `_bbstop;<page>.html` serves a Custom sub-page (the nav buttons post
    // back through this); bare `_bbshome`/`_bbstop` is the landing page.
    let page = command
        .strip_prefix("_bbstop;")
        .filter(|p| p.ends_with(".html"));
    // The toolbar button "add favorite" can only save the start page.
    if page.is_none() {
        world
            .cb_last_bypass
            .insert(object_id, ("Home".to_string(), command.to_string()));
    }
    let rel = match page {
        Some(p) if custom => format!("data/html/CommunityBoard/Custom/{p}"),
        Some(p) => format!("data/html/CommunityBoard/{p}"),
        None if custom => "data/html/CommunityBoard/Custom/home.html".to_string(),
        None => "data/html/CommunityBoard/home.html".to_string(),
    };

    let Some(mut html) = read_html(world, client_id, &rel) else {
        warn!("CommunityBoard: missing html [{rel}].");
        return;
    };

    if custom {
        html = finalize_custom(world, object_id, html, "");
    } else {
        // The home page shows how many favorites the player has. The numbers for the region
        // and the clan are always 0.
        let favs = world.bbs_favorites.get(&object_id).map_or(0, |f| f.len());
        html = html.replace("%fav_count%", &favs.to_string());
        // The page always shows 0 regions.
        html = html.replace("%region_count%", "0");
        html = html.replace("%clan_count%", &world.clans.len().to_string());
    }

    send_cb_html(world, client_id, &html);
}
