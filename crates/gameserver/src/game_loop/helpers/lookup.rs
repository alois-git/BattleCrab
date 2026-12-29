//! Object/session/name/template lookups.

use crate::game_loop::npc;
use crate::model;
use crate::model::Player;
use crate::model::npc::Npc;
use crate::session::ClientSession;
use crate::world::World;
/// The client that plays this character, or `None` if the character is offline.
pub(crate) fn client_for_player(world: &World, player_object_id: i32) -> Option<u32> {
    world.clients.client_of_player(player_object_id)
}

pub(crate) fn maybe_object_name(world: &World, oid: i32) -> Option<String> {
    if let Some(p) = world.objects.get_component::<Player>(&oid) {
        return Some(p.name.clone());
    }
    if let Some(npc) = world.objects.get_component::<Npc>(&oid)
        && let Some(t) = world.data.npc_data.get(npc.npc_id)
    {
        return Some(t.name.clone());
    }
    None
}

/// The name of a player or NPC, or the object id if it has none.
pub(crate) fn object_name(world: &World, oid: i32) -> String {
    maybe_object_name(world, oid).unwrap_or(oid.to_string())
}

/// The character that this client plays, or `None` if it is not in the world yet or any
/// more.
pub(crate) fn player_of(world: &World, client_id: u32) -> Option<i32> {
    match world.clients.get(&client_id) {
        Some(ClientSession::InGame(s)) => Some(s.player_object_id()),
        _ => None,
    }
}
/// 0 for a starting class, then 1, 2 or 3 after the first, second or third class change.
pub(crate) fn class_level(world: &World, class_id: i32) -> i32 {
    let c = &world.data.categories;
    if c.contains("FOURTH_CLASS_GROUP", class_id) {
        3
    } else if c.contains("THIRD_CLASS_GROUP", class_id) {
        2
    } else if c.contains("SECOND_CLASS_GROUP", class_id) {
        1
    } else {
        0
    }
}

/// Argument `n` of a chat command as a `T`. `None` if it is missing or cannot be parsed.
pub(crate) fn nth_arg<T: std::str::FromStr>(args: &[&str], n: usize) -> Option<T> {
    args.get(n).and_then(|s| s.parse().ok())
}

/// Whether the character is a game master. Only known while the character is online, so an
/// offline game master counts as an ordinary player.
pub(crate) fn is_gm(world: &World, object_id: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.is_gm(&world.data))
}

/// Changes the [`AdminFlags`](model::components::player::AdminFlags) of an object, and adds
/// them if it has none yet. Does nothing if the object left the world.
pub(crate) fn update_admin_flags(
    world: &mut World,
    object_id: i32,
    edit: impl FnOnce(&mut model::components::player::AdminFlags),
) {
    let mut flags = world
        .objects
        .get_component::<model::components::player::AdminFlags>(&object_id)
        .copied()
        .unwrap_or_default();
    edit(&mut flags);
    world.objects.add_components(&object_id, flags);
}

/// The cooldowns of a creature, to change them. `None` only if it left the world.
///
/// NPCs have no [`Reuses`](model::components::skills::Reuses) until they first cast,
/// because most never do. This adds them, so use it for every write: otherwise the cooldown
/// of an NPC would be lost.
pub(crate) fn reuses_mut(
    world: &mut World,
    object_id: i32,
) -> Option<&mut model::components::skills::Reuses> {
    if world
        .objects
        .get_component::<model::components::skills::Reuses>(&object_id)
        .is_none()
    {
        world
            .objects
            .add_components(&object_id, model::components::skills::Reuses::default());
    }
    world
        .objects
        .get_component_mut::<model::components::skills::Reuses>(&object_id)
}

/// Reads a stored variable of a character. `None` if it was never set or the character is
/// not in the world.
pub(crate) fn player_var<'a>(world: &'a World, object_id: i32, key: &str) -> Option<&'a str> {
    world
        .objects
        .get_component::<model::components::player::PlayerVariables>(&object_id)
        .and_then(|v| v.0.get(key))
        .map(String::as_str)
}

/// Reads a variable as a number. Returns `default` if it is missing or not a number.
pub(crate) fn player_var_int(world: &World, object_id: i32, key: &str, default: i32) -> i32 {
    world
        .objects
        .get_component::<model::components::player::PlayerVariables>(&object_id)
        .map_or(default, |v| v.get_int(key, default))
}

/// Sets a variable of a character. It is saved with the character. Returns false if the
/// character is not in the world, and then nothing is stored.
pub(crate) fn set_player_var(
    world: &mut World,
    object_id: i32,
    key: &str,
    value: impl Into<String>,
) -> bool {
    match world
        .objects
        .get_component_mut::<model::components::player::PlayerVariables>(&object_id)
    {
        Some(v) => {
            v.0.insert(key.to_string(), value.into());
            true
        }
        None => false,
    }
}

pub(crate) fn set_player_var_int(world: &mut World, object_id: i32, key: &str, value: i32) -> bool {
    set_player_var(world, object_id, key, value.to_string())
}

pub(crate) fn unset_player_var(world: &mut World, object_id: i32, key: &str) {
    if let Some(v) = world
        .objects
        .get_component_mut::<model::components::player::PlayerVariables>(&object_id)
    {
        v.0.remove(key);
    }
}

/// Whether this is a player, a pet or a servitor. Pets and servitors are also NPCs, so "is
/// not an NPC" is not the same.
pub(crate) fn is_playable(world: &World, object_id: i32) -> bool {
    world.objects.has_component::<Player>(&object_id)
        || world
            .objects
            .has_component::<model::components::summons::PetOf>(&object_id)
        || world
            .objects
            .has_component::<model::components::summons::ServitorOf>(&object_id)
}

pub(crate) fn player_name(world: &World, object_id: i32) -> Option<String> {
    world
        .objects
        .get_component::<Player>(&object_id)
        .map(|p| p.name.clone())
}

/// The player's name, or an empty text if the player is not in the world.
pub(crate) fn player_name_or_empty(world: &World, object_id: i32) -> String {
    player_name(world, object_id).unwrap_or_default()
}

/// Writes a number with commas, for example 1,000,000.
pub(crate) fn format_amount(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 1);
    if value < 0 {
        out.push('-');
    }
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
pub fn player(world: &World, object_id: i32) -> Option<&Player> {
    world.objects.get_component::<Player>(&object_id)
}

/// The race of a player, or `None` for anything else.
pub(crate) fn player_race(world: &World, object_id: i32) -> Option<crate::enums::Race> {
    player(world, object_id).and_then(|p| crate::enums::Race::from_ordinal(p.race))
}

/// The player's race, or Human if the player is not in the world.
pub(crate) fn player_race_or_human(world: &World, object_id: i32) -> crate::enums::Race {
    player_race(world, object_id).unwrap_or(crate::enums::Race::Human)
}

pub(crate) fn level_of(world: &World, object_id: i32) -> Option<i32> {
    if let Some(p) = player(world, object_id) {
        return Some(p.level);
    }
    npc::lvl_of_npc(world, object_id)
}

/// The id of the instance an object is in. 0 is the normal world.
pub(crate) fn instance_of(world: &World, object_id: i32) -> i32 {
    world
        .objects
        .get_component::<model::components::space::InstanceId>(&object_id)
        .map_or(0, |i| i.0)
}

#[cfg(test)]
mod tests {
    use crate::game_loop::helpers::format_amount;

    #[test]
    fn formats_thousands() {
        assert_eq!(format_amount(0), "0");
        assert_eq!(format_amount(999), "999");
        assert_eq!(format_amount(1_000), "1,000");
        assert_eq!(format_amount(200_000), "200,000");
        assert_eq!(format_amount(1_234_567), "1,234,567");
        assert_eq!(format_amount(-4_200), "-4,200");
    }
}
