//! The window of the community board (0x6E). Its content is sent in up to three packets
//! with the ids 101, 102 and 103, which the client puts together.
//! [`crate::game_loop::community_board::send_cb_html`] splits it.

use commons::network::PacketWriter;

use super::opcodes;

/// The commands of the buttons at the top of the board. The client expects all eight before
/// the content.
const NAV_BYPASSES: [&str; 8] = [
    "bypass _bbshome",    // top
    "bypass _bbsgetfav",  // favorite
    "bypass _bbsloc",     // region
    "bypass _bbsclan",    // clan
    "bypass _bbsmemo",    // memo
    "bypass _bbsmail",    // mail
    "bypass _bbsfriends", // friends
    "bypass bbs_add_fav", // add fav.
];

/// One part of the content. `id` is 101, 102 or 103, or 1001 for a form. `None` is sent as
/// the text "null", which the client treats as empty.
pub fn show_board(id: &str, html: Option<&str>) -> Vec<u8> {
    write(1, &format!("{id}\u{0008}{}", html.unwrap_or("null")))
}

/// Closes the community board.
pub fn show_board_hide() -> Vec<u8> {
    write(0, "")
}

fn write(show_board: u8, content: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SHOW_BOARD);
    w.write_u8(show_board); // 1 = show community, 0 = hide
    for s in NAV_BYPASSES {
        w.write_string(s);
    }
    w.write_string(content);
    w.into_bytes()
}

/// Shows or removes a mark on the map (0xEB). `show_radar` is 0 to show, 1 to delete and 2
/// to add. The drop search uses it to show a monster.
pub fn radar_control(show_radar: i32, radar_type: i32, x: i32, y: i32, z: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::RADAR_CONTROL);
    w.write_i32(show_radar);
    w.write_i32(radar_type);
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.into_bytes()
}
