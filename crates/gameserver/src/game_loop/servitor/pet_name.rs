//! The name a player gives to a pet (`RequestChangePetName`). A pet can be
//! named once, and the name is unique among the pets of the same kind.

use super::PetInfoKind;
use crate::db::DbCommand;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers;
use crate::model::components::summons::{PetName, PetOf};
use crate::model::inventory::{Inventory, ItemChange};
use crate::network::server_packets::sm_ids;
use crate::world::World;
use tracing::warn;

const MAX_PET_NAME_LENGTH: usize = 8;

/// `RequestChangePetName` (0x89). The name is checked here, then the database
/// says whether another pet has it, and [`on_pet_name_checked`] applies it.
pub(crate) fn handle_request_change_pet_name(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(name) = commons::network::PacketReader::new(body).read_string() else {
        return;
    };
    let Some(owner_oid) = world.player_oid(client_id) else {
        return;
    };
    let Some(pet_oid) = super::pet_of(world, owner_oid) else {
        if super::servitor_of(world, owner_oid).is_some() {
            helpers::send_message(world, client_id, "You do not have a pet.");
        }
        return;
    };
    if let Some(refusal) = refusal_of(world, pet_oid, &name) {
        helpers::send_sm_bare_to_client(world, client_id, refusal);
        return;
    }
    let Some(collar_object_id) = super::active_pet_collar(world, owner_oid) else {
        return;
    };
    let Some(collar_item_id) = inventory::item_id_of(world, owner_oid, collar_object_id) else {
        return;
    };
    let _ = world.db.send(DbCommand::CheckPetName {
        client_id,
        collar_object_id,
        collar_item_id,
        name,
    });
}

fn refusal_of(world: &World, pet_oid: i32, name: &str) -> Option<i16> {
    if world.objects.has_component::<PetName>(&pet_oid) {
        Some(sm_ids::YOU_CANNOT_SET_THE_NAME_OF_THE_PET)
    } else if name.is_empty() || name.encode_utf16().count() > MAX_PET_NAME_LENGTH {
        Some(sm_ids::YOUR_PET_S_NAME_CAN_BE_UP_TO_8_CHARACTERS_IN_LENGTH)
    } else if name.contains(' ') {
        Some(sm_ids::THERE_IS_A_SPACE_IN_THE_NAME)
    } else if !name.chars().all(char::is_alphanumeric) || !matches_pet_name_template(world, name) {
        Some(sm_ids::AN_INVALID_CHARACTER_IS_INCLUDED_IN_THE_PET_S_NAME)
    } else {
        None
    }
}

fn matches_pet_name_template(world: &World, name: &str) -> bool {
    let template = &world.cfg.server.pet_name_template;
    match regex::Regex::new(&format!("^(?:{template})$")) {
        Ok(pattern) => pattern.is_match(name),
        Err(e) => {
            warn!("PetNameTemplate [{template}] is not a valid pattern: {e}");
            true
        }
    }
}

/// The database's answer. The player may have put the pet away in the
/// meantime, so the pet is looked up again.
pub(crate) fn on_pet_name_checked(
    world: &mut World,
    client_id: u32,
    collar_object_id: i32,
    name: String,
    is_taken: bool,
) {
    let Some(owner_oid) = world.player_oid(client_id) else {
        return;
    };
    if super::active_pet_collar(world, owner_oid) != Some(collar_object_id) {
        return;
    }
    let Some(pet_oid) = super::pet_of(world, owner_oid) else {
        return;
    };
    if world.objects.has_component::<PetName>(&pet_oid) {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_CANNOT_SET_THE_NAME_OF_THE_PET,
        );
        return;
    }
    if is_taken {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::THIS_IS_ALREADY_IN_USE_BY_ANOTHER_PET,
        );
        return;
    }
    set_pet_name(world, owner_oid, pet_oid, name);
    crate::game_loop::net::store_player_now(world, owner_oid);
    super::send_pet_info(world, owner_oid, pet_oid, PetInfoKind::Default);
    super::broadcast_summon_info(world, pet_oid, false);
}

/// Java `Pet.setName`. The collar is marked too, so that the client can tell
/// the collar of a named pet from the others.
pub(super) fn set_pet_name(world: &mut World, owner_oid: i32, pet_oid: i32, name: String) {
    let Some(collar_object_id) = world
        .objects
        .get_component::<PetOf>(&pet_oid)
        .map(|pet| pet.collar_object_id)
    else {
        return;
    };
    world.objects.add_components(&pet_oid, PetName(name));
    let marked_collar = world
        .objects
        .get_component_mut::<Inventory>(&owner_oid)
        .and_then(|inventory| inventory.mark_collar_of_named_pet(collar_object_id));
    if let Some(collar) = marked_collar {
        inventory::send_inventory_update(world, owner_oid, vec![ItemChange::Modified(collar)]);
    }
}

/// The name its owner gave to the pet, or `None` for an unnamed pet.
pub(crate) fn given_name(world: &World, pet_oid: i32) -> Option<&str> {
    world
        .objects
        .get_component::<PetName>(&pet_oid)
        .map(|name| name.0.as_str())
}
