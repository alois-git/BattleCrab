//! What a Pet Manager can do with pets:
//!
//! - `exchange <n>`: gives a collar for a Pet Exchange Ticket.
//! - `evolve <n>`: turns a living pet of a certain level into a better one. It keeps its
//!   name and experience but has at least the level the button asks for.
//! - `restore <n>`: turns the collar of an evolved pet back into the normal one. The level
//!   is read from the enchant level of the collar.
//!
//! The page for `restore` belongs to NPC 36478, which is not in the world, so players
//! cannot use it.

use crate::game_loop::character::inventory;
use crate::game_loop::helpers::send_npc_html;
use crate::game_loop::helpers::{send_sm_bare_to_player, send_sm_to_player, send_to_client};
use crate::game_loop::space::position::maybe_position;
use crate::model::Player;
use crate::model::inventory::Inventory;
use crate::network::server_packets::{self, sm_ids};
use crate::world::World;
use tracing::warn;

const SUMMON_ANIMATION_SKILL: i32 = 2046;

/// For `exchange`, as `(button, ticket, collar)`.
const EXCHANGE: [(i32, i32, i32); 3] = [(1, 7585, 6650), (2, 7583, 6648), (3, 7584, 6649)];

/// `PetManager`'s `evolve` table: `(button, take, give, min level)`.
const EVOLVE: [(i32, i32, i32, i32); 5] = [
    (1, 2375, 9882, 55),  // Wolf → Great Wolf
    (2, 9882, 10426, 70), // Great Wolf → Fenrir
    (3, 6648, 10311, 55), // Baby Buffalo → Improved
    (4, 6650, 10313, 55), // Baby Kookaburra → Improved
    (5, 6649, 10312, 55), // Baby Cougar → Improved
];

/// `PetManager`'s `restore` table, same shape.
const RESTORE: [(i32, i32, i32, i32); 5] = [
    (1, 10307, 9882, 55),  // Great Snow Wolf → Great Wolf
    (2, 10611, 10426, 70), // Snow Fenrir → Fenrir
    (3, 10308, 4422, 55),  // Red Wind Strider → Wind Strider
    (4, 10309, 4423, 55),  // Red Star Strider → Star Strider
    (5, 10310, 4424, 55),  // Red Twilight Strider → Twilight Strider
];

/// Shows the page that says no. There is no other message.
fn refuse(world: &mut World, client_id: u32, npc_object_id: i32, file: &str) {
    let html = crate::data::htm_cache::read_htm_for_client(
        world,
        client_id,
        format!("{}data/html/{file}", world.data.root),
    )
    .map(|c| c.replace("%objectId%", &npc_object_id.to_string()))
    .unwrap_or_default();
    send_npc_html(world, client_id, npc_object_id, &html);
}

/// Reads the number from a command such as `evolve 3`.
fn button_of(command: &str) -> Option<i32> {
    command
        .split_whitespace()
        .nth(1)
        .and_then(|t| t.parse::<i32>().ok())
}

/// Takes the ticket and gives the collar.
pub(crate) fn handle_exchange(
    world: &mut World,
    client_id: u32,
    player_oid: i32,
    npc_object_id: i32,
    command: &str,
) {
    let Some(button) = button_of(command) else {
        warn!("PetManager: bad exchange command [{command}].");
        return;
    };
    let Some(&(_, ticket, collar)) = EXCHANGE.iter().find(|(b, ..)| *b == button) else {
        return;
    };
    let has_ticket = world
        .objects
        .get_component::<Inventory>(&player_oid)
        .is_some_and(|inv| inv.count_of(ticket) >= 1);
    if !has_ticket {
        refuse(
            world,
            client_id,
            npc_object_id,
            "petmanager/exchange_no.htm",
        );
        return;
    }
    if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player_oid) {
        inv.remove_item(ticket, 1);
    }
    let _ = inventory::add_inventory_item(world, player_oid, collar, 1);
    inventory::send_inventory_item_list(world, player_oid);
}

pub(crate) fn handle_evolve(
    world: &mut World,
    client_id: u32,
    player_oid: i32,
    npc_object_id: i32,
    command: &str,
) {
    let Some(button) = button_of(command) else {
        warn!("PetManager: bad evolve command [{command}].");
        return;
    };
    let Some(&(_, take, give, min_level)) = EVOLVE.iter().find(|(b, ..)| *b == button) else {
        return;
    };
    if !do_evolve(world, player_oid, npc_object_id, take, give, min_level) {
        refuse(world, client_id, npc_object_id, "petmanager/evolve_no.htm");
    }
}

/// Turns an evolved collar in the bag back into the normal one and summons the pet.
pub(crate) fn handle_restore(
    world: &mut World,
    client_id: u32,
    player_oid: i32,
    npc_object_id: i32,
    command: &str,
) {
    let Some(button) = button_of(command) else {
        warn!("PetManager: bad restore command [{command}].");
        return;
    };
    let Some(&(_, take, give, min_level)) = RESTORE.iter().find(|(b, ..)| *b == button) else {
        return;
    };
    if !do_restore(world, player_oid, npc_object_id, take, give, min_level) {
        refuse(world, client_id, npc_object_id, "petmanager/restore_no.htm");
    }
}

/// Turns the pet into its evolved form. Returns false if that is not possible.
fn do_evolve(
    world: &mut World,
    player_oid: i32,
    npc_object_id: i32,
    take: i32,
    give: i32,
    min_level: i32,
) -> bool {
    // The pet must be out.
    let Some(pet_oid) = crate::game_loop::servitor::pet_of(world, player_oid) else {
        return false;
    };
    // The button does not work for a dead pet, so the request is forged.
    if world
        .objects
        .get_component::<crate::model::components::stats::Vitals>(&pet_oid)
        .is_some_and(|v| v.dead)
    {
        crate::game_loop::moderation::punishment::illegal_action(
            world,
            player_oid,
            &format!("Player {player_oid} tried to use death pet exploit!"),
        );
        return false;
    }

    let (old_npc_id, old_level, old_exp, collar_object_id) = {
        let Some(pet) = world
            .objects
            .get_component::<crate::model::components::summons::PetOf>(&pet_oid)
        else {
            return false;
        };
        let Some(npc) = world
            .objects
            .get_component::<crate::model::npc::Npc>(&pet_oid)
        else {
            return false;
        };
        (npc.npc_id, pet.level, pet.exp, pet.collar_object_id)
    };
    // The species must match the button's "from" collar, and the pet must be
    // high enough.
    let Some(from) = world.data.pet_data.by_item_id(take) else {
        return false;
    };
    if old_level < min_level || old_npc_id != from.npc_id {
        return false;
    }
    if world.data.pet_data.by_item_id(give).is_none() {
        return false;
    }
    // The new pet keeps the name.
    let old_name = crate::game_loop::servitor::given_name(world, pet_oid).map(str::to_owned);
    let old_pos = maybe_position(world, pet_oid);

    // The saved pet must be deleted too. Otherwise the new one would get its data.
    crate::game_loop::servitor::unsummon_servitor(world, player_oid);
    destroy_collar(world, player_oid, collar_object_id);

    let Some(new_collar) = inventory::add_inventory_item(world, player_oid, give, 1)
        .and_then(|ids| ids.first().copied())
    else {
        return false;
    };
    // The new species may need more experience for this level, so the pet gets at least
    // that much.
    let floor = world
        .data
        .pet_data
        .by_item_id(give)
        .map(|t| t.exp_for_level(min_level))
        .unwrap_or(0);
    summon_evolved(
        world,
        player_oid,
        npc_object_id,
        new_collar,
        old_exp.max(floor),
        old_name,
        old_pos,
    )
}

fn do_restore(
    world: &mut World,
    player_oid: i32,
    npc_object_id: i32,
    take: i32,
    give: i32,
    min_level: i32,
) -> bool {
    // No pet has to be out. The collar is enough.
    let Some((collar_object_id, enchant)) = world
        .objects
        .get_component::<Inventory>(&player_oid)
        .and_then(|inv| {
            inv.first_of_item(take)
                .map(|i| (i.object_id, i.enchant_level))
        })
    else {
        return false;
    };
    if world.data.pet_data.by_item_id(take).is_none()
        || world.data.pet_data.by_item_id(give).is_none()
    {
        return false;
    }
    // The enchant level of the collar is the level of the pet.
    let level = enchant.max(min_level);

    destroy_collar(world, player_oid, collar_object_id);
    send_sm_to_player(
        world,
        player_oid,
        sm_ids::S1_HAS_DISAPPEARED,
        &[server_packets::SmParam::ItemName(take)],
    );
    let Some(new_collar) = inventory::add_inventory_item(world, player_oid, give, 1)
        .and_then(|ids| ids.first().copied())
    else {
        return false;
    };
    let exp = world
        .data
        .pet_data
        .by_item_id(give)
        .map(|t| t.exp_for_level(level))
        .unwrap_or(0);
    summon_evolved(
        world,
        player_oid,
        npc_object_id,
        new_collar,
        exp,
        None,
        None,
    )
}

/// Destroys a collar and deletes its pet.
fn destroy_collar(world: &mut World, player_oid: i32, collar_object_id: i32) {
    if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player_oid) {
        inv.remove_by_object_id(collar_object_id, 1);
    }
    world
        .objects
        .get_component_mut::<crate::model::components::summons::PlayerPets>(&player_oid)
        .map(|p| p.0.remove(&collar_object_id));
    let _ = world
        .db
        .send(crate::db::DbCommand::DeletePetRow { collar_object_id });
    inventory::send_inventory_item_list(world, player_oid);
}

/// Summons the new pet with the given experience. Its data is written first, so that the
/// pet can be summoned like any other.
fn summon_evolved(
    world: &mut World,
    player_oid: i32,
    npc_object_id: i32,
    collar_object_id: i32,
    exp: i64,
    name: Option<String>,
    at: Option<crate::model::components::space::Position>,
) -> bool {
    let level = level_for_exp(world, player_oid, collar_object_id, exp);
    if let Some(pets) = world
        .objects
        .get_component_mut::<crate::model::components::summons::PlayerPets>(&player_oid)
    {
        pets.0.insert(
            collar_object_id,
            crate::db::PetRow {
                collar_object_id,
                name: name.unwrap_or_default(),
                level,
                // This means full. The values are lowered to the maximum when the pet is
                // summoned.
                cur_hp: f64::MAX,
                cur_mp: f64::MAX,
                exp,
                sp: 0,
                fed: i32::MAX,
                restore: true,
            },
        );
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.pending_pet_collar = Some(collar_object_id);
    }
    let Some(pet_oid) = crate::game_loop::servitor::summon_pet(world, player_oid) else {
        return false;
    };
    // The new pet appears where the old one was. Its region must be updated too.
    if let Some(pos) = at {
        if let Some(p) = world
            .objects
            .get_component_mut::<crate::model::components::space::Position>(&pet_oid)
        {
            *p = pos;
        }
        crate::game_loop::space::visibility::update_npc_region(world, pet_oid);
    }
    // The collar shows the level, and `restore` reads it from there.
    crate::game_loop::servitor::sync_collar_enchant(world, player_oid, pet_oid);

    if let Some(npc_pos) = maybe_position(world, npc_object_id) {
        let anim = server_packets::magic_skill_use_raw(
            (npc_object_id, npc_pos.x, npc_pos.y, npc_pos.z),
            (npc_object_id, npc_pos.x, npc_pos.y, npc_pos.z),
            SUMMON_ANIMATION_SKILL,
            1,
            1000,
        );
        if let Some(cid) = crate::game_loop::helpers::client_for_player(world, player_oid) {
            send_to_client(world, cid, anim);
        }
    }
    send_sm_bare_to_player(world, player_oid, sm_ids::SUMMONING_YOUR_PET);
    true
}

/// The level that belongs to the experience. Without it the pet would start at level 1 and
/// lose its experience.
fn level_for_exp(world: &World, player_oid: i32, collar_object_id: i32, exp: i64) -> i32 {
    let Some(item_id) = inventory::item_id_of(world, player_oid, collar_object_id) else {
        return 1;
    };
    let Some(t) = world.data.pet_data.by_item_id(item_id) else {
        return 1;
    };
    // The highest level whose experience is reached. Counting up with `level_row` would
    // never end, because it returns the last row for every level above the maximum.
    t.levels
        .iter()
        .filter(|(_, row)| row.exp <= exp)
        .map(|(&lvl, _)| lvl)
        .max()
        .unwrap_or_else(|| t.min_level())
        .max(t.min_level())
}
