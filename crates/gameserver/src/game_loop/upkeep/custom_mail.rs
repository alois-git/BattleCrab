//! Custom mail — port of `managers/CustomMailManager`, gated on
//! `Custom/CustomMailManager.ini`.
//!
//! The `custom_mail` table is an **inbound** interface: an operator, a web shop
//! or a support tool writes a row, and the game server polls it. Interlude has
//! no in-game post, so CT_0 delivers a row as a whisper carrying the subject
//! and text, followed by the items straight into the inventory, then deletes
//! the row. Nothing in the game ever writes to the table.
//!
//! **A row is only delivered while its recipient is online.** Java looks the
//! player up in `World` and skips the row entirely otherwise, leaving it for a
//! later poll — so an offline character's gift waits rather than being lost,
//! and the delete only happens on the delivering pass.

use crate::db::{CustomMailRow, DbCommand};
use crate::world::World;

use crate::game_loop::helpers::{client_for_player, send_to_player};

/// Java `CUSTOM_MAIL_MANAGER_DELAY` is `DatabaseQueryDelay * 1000`, so the
/// ini's `30` is thirty **seconds** — three hundred game-loop ticks.
pub(crate) fn poll_period_ticks(world: &World) -> u64 {
    (world.cfg.custom_mail.query_delay_secs.max(1) as u64) * 10
}

/// Ask the DB thread for the pending rows. The reply arrives as
/// [`crate::db::DbEvent::CustomMailLoaded`].
pub(crate) fn poll(world: &mut World) {
    if !world.cfg.custom_mail.enabled {
        return;
    }
    let _ = world.db.send(DbCommand::LoadCustomMail);
}

/// Handle the poll's reply: deliver what we can, delete what we delivered.
pub(crate) fn apply_loaded(world: &mut World, rows: Vec<CustomMailRow>) {
    for row in rows {
        // `World.getPlayer(playerId)` + `isOnline()`: an offline recipient's row
        // is left in the table for a later pass.
        let Some(client_id) = client_for_player(world, row.receiver) else {
            continue;
        };
        deliver(world, client_id, &row);
        let _ = world.db.send(DbCommand::DeleteCustomMail {
            date: row.date.clone(),
            receiver: row.receiver,
        });
        tracing::info!(
            "CustomMailManager: Message sent to character {}.",
            row.receiver
        );
    }
}

/// `new CreatureSay(null, ChatType.WHISPER, subject, message)` — a sender-less
/// whisper whose name slot is the subject — then
/// `player.addItem(TRANSFER, id, count, enchant, null, true)` per item.
fn deliver(world: &mut World, client_id: u32, row: &CustomMailRow) {
    send_to_player(
        world,
        row.receiver,
        crate::network::server_packets::creature_say(
            0,
            crate::enums::ChatType::Whisper,
            &row.subject,
            &row.message,
        ),
    );
    for (item_id, count, enchant) in parse_item_list(&row.items) {
        crate::game_loop::character::inventory::give_item_with_earned_message_enchanted(
            world,
            client_id,
            row.receiver,
            item_id,
            count,
            enchant,
        );
    }
}

/// `itemId count enchant;itemId count;itemId;…` — Java's parser, quirks
/// included: a bare id means one of it, a two-field entry defaults the enchant
/// to 0, and anything unparseable is silently skipped rather than failing the
/// whole row.
fn parse_item_list(raw: &str) -> Vec<(i32, i64, i32)> {
    let mut out = Vec::new();
    for entry in raw.split(';') {
        let entry = entry.trim();
        if entry.is_empty() {
            continue;
        }
        if entry.contains(' ') {
            let parts: Vec<&str> = entry.split_whitespace().collect();
            let (Some(Ok(id)), Some(Ok(count))) = (
                parts.first().map(|p| p.parse::<i32>()),
                parts.get(1).map(|p| p.parse::<i64>()),
            ) else {
                continue;
            };
            let enchant = parts.get(2).and_then(|p| p.parse().ok()).unwrap_or(0);
            out.push((id, count, enchant));
        } else if let Ok(id) = entry.parse::<i32>() {
            out.push((id, 1, 0));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::parse_item_list;

    /// The three shapes Java accepts, and the junk it drops.
    #[test]
    fn the_item_list_parses_each_shape() {
        assert_eq!(
            parse_item_list("57 1000;5592 3 0;1540"),
            vec![(57, 1000, 0), (5592, 3, 0), (1540, 1, 0)],
            "id+count, id+count+enchant, and a bare id"
        );
        assert_eq!(
            parse_item_list("6364 1 6"),
            vec![(6364, 1, 6)],
            "the third field is the enchant"
        );
        assert!(parse_item_list("").is_empty());
        assert_eq!(
            parse_item_list("junk;57 abc;;57 5"),
            vec![(57, 5, 0)],
            "unparseable entries are skipped, not fatal"
        );
    }
}
