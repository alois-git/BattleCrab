//! The offline character name <-> object id table — Java `CharInfoTable`.
//!
//! Loaded once at boot from `characters` and kept current as characters are
//! created and deleted, so systems that address a player who need not be online
//! (the block list) can resolve names without a database round trip.

use crate::model::Player;
use crate::world::World;

/// `DbEvent::CharNamesLoaded`: the name table and every ignore list, pushed
/// unprompted at boot.
pub(crate) fn on_loaded(
    world: &mut World,
    char_ids_by_name: Vec<(String, i32)>,
    block_lists: Vec<(i32, std::collections::HashSet<i32>)>,
) {
    tracing::info!(
        "CharInfoTable: loaded {} character names.",
        char_ids_by_name.len()
    );
    world.char_ids_by_name = char_ids_by_name
        .into_iter()
        .map(|(name, id)| (name.to_lowercase(), id))
        .collect();
    tracing::info!("BlockList: loaded {} ignore list(s).", block_lists.len());
    world.block_lists = block_lists.into_iter().collect();
}

/// Keep the table current as characters come and go.
pub(crate) fn on_character_created(world: &mut World, name: &str, object_id: i32) {
    world
        .char_ids_by_name
        .insert(name.to_lowercase(), object_id);
}

pub(crate) fn on_character_deleted(world: &mut World, name: &str) {
    world.char_ids_by_name.remove(&name.to_lowercase());
}

/// Java `CharInfoTable.getIdByName` — works for offline characters.
pub(crate) fn char_id_by_name(world: &World, name: &str) -> Option<i32> {
    world.char_ids_by_name.get(&name.to_lowercase()).copied()
}

/// The reverse lookup for display. Online players win (their name is
/// authoritative); otherwise scan the boot-loaded table.
pub(crate) fn char_name_by_id(world: &World, object_id: i32) -> String {
    if let Some(p) = world.objects.get_component::<Player>(&object_id) {
        return p.name.clone();
    }
    world
        .char_ids_by_name
        .iter()
        .find(|(_, id)| **id == object_id)
        .map_or_else(String::new, |(name, _)| name.clone())
}
