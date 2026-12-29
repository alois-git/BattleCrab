//! `//manor`: the state of the manor.

use crate::game_loop::helpers;
use crate::world::World;

/// `//manor`: shows the state of the manor, its next change, and the cost of seeds and
/// crops for each castle.
pub(super) fn admin_manor(world: &mut World, client_id: u32) {
    use crate::model::manor::ManorMode;

    let now = commons::util::now_millis();
    let status = match world.manor.mode() {
        ManorMode::Disabled => "DISABLED",
        ManorMode::Modifiable => "MODIFIABLE",
        ManorMode::Maintenance => "MAINTENANCE",
        ManorMode::Approved => "APPROVED",
    };
    let change =
        commons::util::format_day_month_time(super::super::manor::next_mode_change_at(world, now));

    let mut castles: Vec<(i32, String)> = world
        .castles
        .iter()
        .map(|c| (c.id, c.name.clone()))
        .collect();
    castles.sort_by_key(|(id, _)| *id);

    let mut info = String::with_capacity(3400);
    for (castle_id, name) in castles {
        let current = super::super::manor::manor_cost(world, castle_id, false);
        let next = super::super::manor::manor_cost(world, castle_id, true);
        info.push_str(&format!(
            "<tr><td>Name:</td><td><font color=008000>{name}</font></td></tr>"
        ));
        info.push_str(&format!(
            "<tr><td>Current period cost:</td><td><font color=FF9900>{} Adena</font></td></tr>",
            helpers::format_amount(current)
        ));
        info.push_str(&format!(
            "<tr><td>Next period cost:</td><td><font color=FF9900>{} Adena</font></td></tr>",
            helpers::format_amount(next)
        ));
        info.push_str(
            "<tr><td><font color=808080>--------------------------</font></td>\
             <td><font color=808080>--------------------------</font></td></tr>",
        );
    }

    super::menu::show_admin_html_replace(
        world,
        client_id,
        "manor.htm",
        &[
            ("status", status.to_string()),
            ("change", change),
            ("castleInfo", info),
        ],
    );
}
