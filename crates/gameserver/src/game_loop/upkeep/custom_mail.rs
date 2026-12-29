//! Custom mail: gives players the items that an operator or a web shop wrote into the table
//! `custom_mail`. The server reads the table every `DatabaseQueryDelay` seconds. It
//! whispers the subject and text to the player, puts the items into the bag and deletes the
//! row.
//!
//! A row waits until its receiver is online.

use crate::db::{CustomMailRow, DbCommand};
use crate::world::World;

use crate::game_loop::helpers::{client_for_player, send_to_player};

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
        // An offline receiver's row stays in the table.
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

/// Shows the mail as a whisper, with the subject as the name of the sender, and gives the
/// items.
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

/// Parses `itemId count enchant;itemId count;itemId;...`. The count is 1 and the enchant
/// level 0 if missing. Entries that cannot be read are skipped.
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
