//! Values of the whole server that must survive a restart, stored by name. Every change is
//! written to the database at once.

use crate::db::DbCommand;
use crate::world::World;

pub(crate) fn get_i64(world: &World, name: &str, default: i64) -> i64 {
    world
        .global_vars
        .get(name)
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(default)
}

/// Stored as the text `true` or `false`.
pub(crate) fn get_bool(world: &World, name: &str, default: bool) -> bool {
    world
        .global_vars
        .get(name)
        .map(|v| v.eq_ignore_ascii_case("true"))
        .unwrap_or(default)
}

pub(crate) fn get<'a>(world: &'a World, name: &str) -> Option<&'a str> {
    world.global_vars.get(name).map(String::as_str)
}

/// `remove(name)`.
pub(crate) fn remove(world: &mut World, name: &str) {
    if world.global_vars.remove(name).is_some() {
        let _ = world.db.send(DbCommand::DeleteGlobalVariable {
            var: name.to_string(),
        });
    }
}

/// Sets a value and saves it.
pub(crate) fn set(world: &mut World, name: &str, value: impl ToString) {
    let value = value.to_string();
    world.global_vars.insert(name.to_string(), value.clone());
    let _ = world.db.send(DbCommand::SaveGlobalVariable {
        var: name.to_string(),
        value,
    });
}
