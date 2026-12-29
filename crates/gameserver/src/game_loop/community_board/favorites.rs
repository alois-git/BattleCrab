//! Favorites and the homepage board.

use super::read_html;
use super::send_cb_html;
use crate::world::World;
use tracing::warn;
/// `_bbslink`: shows the static homepage.
pub(super) fn show_homepage(world: &World, client_id: u32) {
    let Some(html) = read_html(world, client_id, "data/html/CommunityBoard/homepage.html") else {
        warn!("CommunityBoard: missing html [homepage.html].");
        return;
    };
    send_cb_html(world, client_id, &html);
}

/// `_bbsgetfav`: lists the player's favorites, the newest first.
pub(super) fn show_favorites(world: &World, client_id: u32, object_id: i32) {
    let (Some(page), Some(row_tpl)) = (
        read_html(
            world,
            client_id,
            "data/html/CommunityBoard/favorite/favorite.html",
        ),
        read_html(
            world,
            client_id,
            "data/html/CommunityBoard/favorite/favorite_list.html",
        ),
    ) else {
        warn!("CommunityBoard: missing favorite html.");
        return;
    };
    let mut list = String::new();
    if let Some(favs) = world.bbs_favorites.get(&object_id) {
        for fav in favs {
            let row = row_tpl
                .replace("%fav_bypass%", &fav.bypass)
                .replace("%fav_title%", &fav.title)
                .replace("%fav_add_date%", &fav.add_date)
                .replace("%fav_id%", &fav.fav_id.to_string());
            list.push_str(&row);
        }
    }
    send_cb_html(world, client_id, &page.replace("%fav_list%", &list));
}

/// `bbs_add_fav`: saves the last visited page as a favorite, then shows the list again.
pub(super) fn add_favorite(world: &mut World, client_id: u32, object_id: i32) {
    let Some((title, bypass)) = world.cb_last_bypass.remove(&object_id) else {
        return;
    };
    let fav_id = world.next_fav_id;
    world.next_fav_id += 1;
    let add_date = format_fav_date(commons::util::now_millis());
    world.bbs_favorites.entry(object_id).or_default().insert(
        0,
        crate::world::Favorite {
            fav_id,
            title: title.clone(),
            bypass: bypass.clone(),
            add_date: add_date.clone(),
        },
    );
    let _ = world.db.send(crate::db::DbCommand::StoreFavorite {
        fav_id,
        player_id: object_id,
        title,
        bypass,
        add_date,
    });
    show_favorites(world, client_id, object_id);
}

/// `_bbsdelfav_<id>`: deletes a favorite, then shows the list again.
pub(super) fn del_favorite(world: &mut World, client_id: u32, object_id: i32, command: &str) {
    let Some(fav_id) = command
        .strip_prefix("_bbsdelfav_")
        .and_then(|s| s.parse::<i32>().ok())
    else {
        warn!("CommunityBoard: [{command}] is not a valid favorite id.");
        return;
    };
    if let Some(favs) = world.bbs_favorites.get_mut(&object_id) {
        favs.retain(|f| f.fav_id != fav_id);
    }
    let _ = world.db.send(crate::db::DbCommand::DeleteFavorite {
        player_id: object_id,
        fav_id,
    });
    show_favorites(world, client_id, object_id);
}

/// Formats as `yyyy-MM-dd HH:mm:ss`.
pub(super) fn format_fav_date(millis: i64) -> String {
    let (year, month, day, hour, minute, second) =
        commons::util::civil_from_millis(crate::game_loop::time::wall_clock(millis));
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}")
}
