//! Door and static-object packets.

use commons::network::PacketWriter;

use super::opcodes;

/// The state of a door (0x4D): closed or open, its damage from 0 to 6, whether it is an
/// enemy, and its HP. `enemy` is true if the door shows its HP and the siege of its castle
/// is running.
pub fn door_status_update(door: &crate::model::door::Door, open: bool, enemy: bool) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::DOOR_STATUS_UPDATE);
    w.write_i32(door.object_id);
    w.write_i32(i32::from(!open)); // isClosed
    // How damaged the door looks, from 0 to 6.
    w.write_i32(damage_grade(door.current_hp, door.max_hp));
    w.write_i32(i32::from(enemy));
    w.write_i32(door.door_id);
    w.write_i32(door.max_hp);
    w.write_i32(door.current_hp);
    w.into_bytes()
}

/// A door appears (0x4C). It can always be targeted, and its HP and damage are sent as 0.
pub fn door_info(door: &crate::model::door::Door, open: bool, enemy: bool) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::DOOR_INFO);
    w.write_i32(door.object_id);
    w.write_i32(door.door_id);
    w.write_i32(i32::from(enemy));
    w.write_i32(1); // can target
    w.write_i32(i32::from(!open)); // isClosed
    w.write_i32(door.max_hp);
    w.write_i32(door.current_hp);
    w.write_i32(0); // show HP
    w.write_i32(0); // damage
    w.into_bytes()
}

/// A throne, sign or town map appears (0x99).
pub fn static_object_info(static_id: i32, object_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::STATIC_OBJECT);
    w.write_i32(static_id);
    w.write_i32(object_id);
    w.into_bytes()
}

/// Opens the map of a town with a mark at `map_x`, `map_y` (0xDE).
pub fn show_town_map(texture: &str, map_x: i32, map_y: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SHOW_TOWN_MAP);
    w.write_string(texture);
    w.write_i32(map_x);
    w.write_i32(map_y);
    w.into_bytes()
}

/// How damaged a door looks: 0 with full HP and 6 when destroyed. This is `6 - ceil(current
/// / max * 6)`.
fn damage_grade(current_hp: i32, max_hp: i32) -> i32 {
    if max_hp <= 0 {
        return 0;
    }
    let ratio = current_hp as f64 / max_hp as f64;
    ((6.0 - (ratio * 6.0).ceil()) as i32).clamp(0, 6)
}

#[cfg(test)]
mod tests {
    use super::damage_grade;

    /// The damage goes up with each lost sixth of the HP. The first one shows below 5/6,
    /// and a door with 1 HP still has 5.
    #[test]
    fn the_damage_grade_walks_zero_to_six() {
        assert_eq!(damage_grade(1000, 1000), 0, "untouched");
        assert_eq!(damage_grade(900, 1000), 0, "still within the top sixth");
        assert_eq!(damage_grade(800, 1000), 1, "the first crack");
        assert_eq!(damage_grade(500, 1000), 3, "half");
        assert_eq!(damage_grade(1, 1000), 5, "one HP is not yet breached");
        assert_eq!(damage_grade(0, 1000), 6, "breached");
        // Defensive: a template with no HP can't divide.
        assert_eq!(damage_grade(0, 0), 0);
    }
}
