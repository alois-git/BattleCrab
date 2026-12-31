//! The menu of the GMs, `//admin`. Its buttons send the same commands that a GM can type.

use crate::game_loop::helpers::send_item_html;
use crate::world::World;

/// `//admin` and `admin_admin1` to `admin_admin7`: opens one of the menus.
pub(super) fn admin_admin(world: &mut World, client_id: u32, gm: i32, command: &str) {
    // "admin_admin" has 11 characters. The number behind it chooses the page.
    let filename = match command.get(11..).and_then(|s| s.trim().parse::<i32>().ok()) {
        Some(1) => "main",
        Some(2) => "game",
        Some(3) => "effects",
        Some(4) => "server",
        Some(5) => "mods",
        Some(6) => "char",
        Some(7) => "gm",
        _ => "main",
    };
    let target = super::player_page::target_line(world, gm);
    show_admin_html_replace(
        world,
        client_id,
        &format!("{filename}_menu.htm"),
        &[("target", target)],
    );
}

/// Shows a page from `data/html/admin/`. The item id 1 in the packet keeps the window open
/// when a button is clicked.
pub(super) fn show_admin_html(world: &World, client_id: u32, path: &str) {
    show_admin_html_replace(world, client_id, path, &[]);
}

/// Like [`show_admin_html`], but every `%token%` is replaced by its value first.
pub(super) fn show_admin_html_replace(
    world: &World,
    client_id: u32,
    path: &str,
    replacements: &[(&str, String)],
) {
    let full = format!("{}data/html/admin/{path}", world.data.root);
    let mut content = crate::data::htm_cache::read_htm_for_client(world, client_id, &full)
        .unwrap_or_else(|| {
            format!("<html><body>My text is missing:<br>data/html/admin/{path}</body></html>")
        });
    for (token, value) in replacements {
        content = content.replace(&format!("%{token}%"), value);
    }
    send_item_html(world, client_id, 0, 1, &content);
}

/// Shows a page that was made by the code and not read from a file.
pub(super) fn send_admin_html_content(world: &World, client_id: u32, html: &str) {
    send_item_html(world, client_id, 0, 1, html);
}
