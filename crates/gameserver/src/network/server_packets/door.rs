//! Door and static-object packets.

use commons::network::PacketWriter;

use super::opcodes;

/// Port of CT_0 `serverpackets/DoorStatusUpdate`: object id, `isClosed`, the
/// 0..6 damage grade, `isEnemy`, door id, max HP, current HP.
///
/// `enemy` is Java `Door.isEnemy()` — the door shows HP and its castle's siege
/// is under way — which the caller resolves (it needs the world).
pub fn door_status_update(
    door: &crate::model::door::Door,
    open: bool,
    enemy: bool,
) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::DOOR_STATUS_UPDATE);
    w.write_i32(door.object_id);
    w.write_i32(i32::from(!open)); // isClosed
    // `getDamage()` — the 0..6 crack grade the client draws on the gate mesh.
    w.write_i32(damage_grade(door.current_hp, door.max_hp));
    w.write_i32(i32::from(enemy));
    w.write_i32(door.door_id);
    w.write_i32(door.max_hp);
    w.write_i32(door.current_hp);
    w.into_bytes()
}

/// Port of CT_0 `serverpackets/DoorInfo` — how a door spawns on the client.
/// CT_0 writes the "can target", "show HP" and "damage" slots as the constants
/// 1/0/0 regardless of the template.
pub fn door_info(
    door: &crate::model::door::Door,
    open: bool,
    enemy: bool,
) -> Vec<u8> {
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

/// Port of CT_0 `serverpackets/StaticObjectInfo` — a static object (throne,
/// signboard, map) is just its static id and object id on Interlude.
pub fn static_object_info(static_id: i32, object_id: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::STATIC_OBJECT);
    w.write_i32(static_id);
    w.write_i32(object_id);
    w.into_bytes()
}

/// Port of CT_0 `serverpackets/ShowTownMap`: opens the town map window, with a
/// mark at `map_x`, `map_y`.
pub fn show_town_map(texture: &str, map_x: i32, map_y: i32) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(opcodes::SHOW_TOWN_MAP);
    w.write_string(texture);
    w.write_i32(map_x);
    w.write_i32(map_y);
    w.into_bytes()
}

/// Java `Door.getDamage()`: `6 - ceil(cur / max * 6)`, clamped to `0..=6` — the
/// visible damage grade, not a percentage. A full-HP gate is 0, a breached one 6.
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

    /// Java `Door.getDamage()` — `6 - ceil(cur/max * 6)`. The `ceil` means the
    /// grade is a *sixth*, not a percentage: the first crack only appears once
    /// the gate is below 5/6 HP, and a gate on its last hit point still shows 5.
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
