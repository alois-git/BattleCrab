//! Pets: summoning them with a collar, saving them, their equipment and picking up items.

use super::PetInfoKind;
use super::SIN_EATER_DISPLAY_ID;
use super::broadcast_summon_info;
use super::is_uncontrollable;
use super::recalculate_pet_stats;
use super::send_pet_info;
use super::send_pet_item_list;
use super::set_summon_link;
use super::start_feed;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers;
use crate::game_loop::space::position;
use crate::game_loop::space::position::maybe_position;

use crate::model::components::stats::Vitals;
use crate::model::components::summons::ServitorOf;
use crate::network::server_packets;
use crate::world::World;
/// The collar of the pet that is out now. `None` without a pet, and also with a servitor.
pub(crate) fn active_pet_collar(world: &World, owner_oid: i32) -> Option<i32> {
    let pet = pet_of(world, owner_oid)?;
    world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&pet)
        .map(|p| p.collar_object_id)
}

/// The player's pet, if it is out.
pub(crate) fn pet_of(world: &World, owner_oid: i32) -> Option<i32> {
    let oid = world
        .objects
        .get_component::<crate::model::components::summons::SummonRef>(&owner_oid)?
        .pet?;
    world
        .objects
        .get_component::<crate::model::npc::Npc>(&oid)
        .map(|_| oid)
}
/// Copies the state of the pet to the owner's data, which is saved with the character. Must
/// be called before each save and before the pet leaves. Does nothing without a pet.
pub(crate) fn sync_pet_row(world: &mut World, owner_oid: i32) {
    let Some(pet_oid) = pet_of(world, owner_oid) else {
        return;
    };
    let Some(pet) = world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&pet_oid)
        .copied()
    else {
        return;
    };
    let (cur_hp, cur_mp) = world
        .objects
        .get_component::<Vitals>(&pet_oid)
        .map(|v| (v.cur_hp, v.cur_mp))
        .unwrap_or((0.0, 0.0));
    let name = super::given_name(world, pet_oid)
        .unwrap_or_default()
        .to_owned();
    let row = crate::db::PetRow {
        collar_object_id: pet.collar_object_id,
        name,
        level: pet.level,
        cur_hp,
        cur_mp,
        exp: pet.exp,
        sp: pet.sp,
        fed: pet.fed,
        // The pet is alive in the world at this moment, so if the owner is on
        // their way out it should come back next login. `on_owner_leave_world`
        // calls this *before* the unsummon precisely so this reads true.
        restore: world.cfg.character.restore_pet_on_reconnect,
    };
    if let Some(pets) = world
        .objects
        .get_component_mut::<crate::model::components::summons::PlayerPets>(&owner_oid)
    {
        pets.0.insert(row.collar_object_id, row);
    }
}

/// Summons the pet of the collar the player has just used.
///
/// The collar is in `Player.pending_pet_collar` and is taken from there, so it cannot
/// summon a second pet later. The item id of the collar decides the species, and its object
/// id identifies this one pet.
pub(crate) fn summon_pet(world: &mut World, owner_oid: i32) -> Option<i32> {
    use crate::model::components::summons::PetOf;
    use crate::network::server_packets::sm_ids;

    world
        .objects
        .get_component::<crate::model::Player>(&owner_oid)?;
    if pet_of(world, owner_oid).is_some()
        || world
            .objects
            .get_component::<crate::model::Player>(&owner_oid)
            .is_some_and(crate::model::Player::is_mounted)
    {
        helpers::send_sm_bare_to_player(world, owner_oid, sm_ids::YOU_ALREADY_HAVE_A_PET);
        return None;
    }
    let collar_object_id = world
        .objects
        .get_component_mut::<crate::model::Player>(&owner_oid)
        .and_then(|p| p.pending_pet_collar.take())?;

    // The collar must still be in the bag.
    let collar_item_id = inventory::item_id_of(world, owner_oid, collar_object_id)?;

    let npc_id = world.data.pet_data.by_item_id(collar_item_id)?.npc_id;

    // A collar that was never used gives a new pet.
    let saved = world
        .objects
        .get_component::<crate::model::components::summons::PlayerPets>(&owner_oid)
        .and_then(|p| p.0.get(&collar_object_id).cloned());

    let owner_level = world
        .objects
        .get_component::<crate::model::Player>(&owner_oid)
        .map(|p| p.level)
        .unwrap_or(1);
    let (template_level, display_id) = world
        .data
        .npc_data
        .get(npc_id)
        .map(|t| (t.level, t.display_id))
        .unwrap_or((1, npc_id));

    let level = match &saved {
        Some(row) => row.level,
        // `new Pet(template, owner, control)`: the Sin Eater (display id 12564)
        // is summoned at its *owner's* level; every other species starts at its
        // template level.
        None if display_id == SIN_EATER_DISPLAY_ID => owner_level,
        None => template_level,
    };
    let (level, max_fed, exp_floor) = {
        let t = world.data.pet_data.by_item_id(collar_item_id)?;
        let level = level.max(t.min_level());
        (level, t.max_meal(level), t.exp_for_level(level))
    };

    let pos = maybe_position(world, owner_oid)?;
    let pet_oid = crate::game_loop::npc::spawn_unseen_npc_at(
        world,
        npc_id,
        pos.x + 50,
        pos.y + 100,
        pos.z,
        pos.heading,
    )?;

    world.objects.add_components(
        &pet_oid,
        ServitorOf {
            owner_object_id: owner_oid,
            // A pet has no time limit. It needs food instead.
            reference_skill: 0,
            expires_at_tick: u64::MAX,
            life_time_secs: 0,
            following: true,
            defending: false,
            consume_item_id: 0,
            consume_item_count: 0,
            next_consume_tick: u64::MAX,
        },
    );
    world.objects.add_components(
        &pet_oid,
        PetOf {
            collar_object_id,
            fed: saved
                .as_ref()
                .map(|r| r.fed.min(max_fed))
                .unwrap_or(max_fed),
            max_fed,
            level,
            // If the experience needed for this level was raised in the data, the pet keeps
            // its level.
            exp: saved
                .as_ref()
                .map(|r| r.exp.max(exp_floor))
                .unwrap_or(exp_floor),
            sp: saved.as_ref().map(|r| r.sp).unwrap_or(0),
            exp_before_death: 0,
        },
    );

    crate::game_loop::npc::ai::set_running(world, pet_oid);
    if let Some(name) = saved.as_ref().map(|r| &r.name).filter(|n| !n.is_empty()) {
        super::pet_name::set_pet_name(world, owner_oid, pet_oid, name.clone());
    }

    // Stats first: they set max HP/MP, which the vitals below are measured
    // against. A pet's stats come from its per-level pet row, not the NPC
    // template, so this must run before either branch.
    recalculate_pet_stats(world, pet_oid);

    // A new pet starts with full HP and MP.
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&pet_oid) {
        match &saved {
            Some(row) => {
                v.cur_hp = row.cur_hp.min(v.max_hp as f64);
                v.cur_mp = row.cur_mp.min(v.max_mp as f64);
            }
            None => {
                v.cur_hp = v.max_hp as f64;
                v.cur_mp = v.max_mp as f64;
            }
        }
    }
    // A pet that was dead when it was saved comes back as a corpse.
    if saved.as_ref().is_some_and(|r| r.cur_hp < 1.0)
        && let Some(v) = world.objects.get_component_mut::<Vitals>(&pet_oid)
    {
        v.dead = true;
        v.cur_hp = 0.0;
    }
    set_summon_link(world, owner_oid, None, Some(pet_oid), true);
    // The items belong to the owner's bag for pets, so they may be from another pet.
    // Whatever this one cannot wear is taken off. The pet must already have its owner here,
    // because the conditions need it.
    unequip_items_this_pet_cannot_wear(world, owner_oid, pet_oid);
    start_feed(world, pet_oid);
    send_pet_info(world, owner_oid, pet_oid, PetInfoKind::Summoned);
    broadcast_summon_info(world, pet_oid, true);
    send_pet_item_list(world, owner_oid);
    // The Sin Eater talks.
    crate::scripts::sin_eater::on_spawn(world, pet_oid);
    // The baby pets heal their owner every five seconds.
    crate::scripts::baby_pets::on_summon_spawn(world, pet_oid);
    Some(pet_oid)
}

/// Puts an item on the pet, or takes it off if it is worn.
pub(crate) fn equip_pet_item(world: &mut World, owner_oid: i32, pet_oid: i32, object_id: i32) {
    let World { data, objects, .. } = world;
    let Some(pi) = objects.get_component_mut::<crate::model::inventory::PetInventory>(&owner_oid)
    else {
        return;
    };
    let worn = pi.0.paperdoll_slot_of(object_id).is_some();
    if worn {
        pi.0.unequip_item(object_id);
    } else {
        pi.0.equip_item(&data.item_data, object_id);
    }
    // Gear changes the pet's defences, so its stats and the client's view of
    // them both have to be rebuilt.
    recalculate_pet_stats(world, pet_oid);
    send_pet_item_list(world, owner_oid);
    send_pet_info(world, owner_oid, pet_oid, PetInfoKind::Default);
    broadcast_summon_info(world, pet_oid, false);
}

/// How close a pet must be to pick something up.
const PET_PICKUP_RANGE: f64 = 36.0;

/// `RequestPetGetItem` (0x98): orders the pet to fetch an item from the ground. A pet
/// cannot take the ticket of a mercenary from castle ground.
pub(crate) fn handle_request_pet_get_item(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(owner_oid) = world.player_oid(client_id) else {
        return;
    };
    let mut r = commons::network::PacketReader::new(body);
    let Some(item_oid) = r.read_i32() else {
        return;
    };
    // A servitor cannot pick up anything.
    let Some(pet_oid) = pet_of(world, owner_oid) else {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        return;
    };
    let Some(ground) = world
        .objects
        .get_component::<crate::model::components::commerce::GroundItem>(&item_oid)
        .cloned()
    else {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        return;
    };
    let on_castle_ticket = maybe_position(world, item_oid)
        .and_then(|p| world.data.zone_data.siege_castle_at(p.x, p.y, p.z))
        .is_some_and(|castle_id| {
            world
                .data
                .mercenary_tickets
                .of_castle(castle_id, ground.item_id)
                .is_some()
        });
    if on_castle_ticket {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        return;
    }
    if helpers::is_dead(world, pet_oid)
        || crate::game_loop::abnormal::is_control_blocked(world, pet_oid)
    {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        return;
    }
    // A starving pet does not obey.
    if is_uncontrollable(world, pet_oid) {
        crate::game_loop::helpers::send_sm_bare_to_client(
            world,
            client_id,
            server_packets::sm_ids::YOUR_PET_SERVITOR_IS_UNRESPONSIVE_AND_WILL_NOT_OBEY_ANY_ORDERS,
        );
        return;
    }

    world.objects.add_components(
        &pet_oid,
        crate::model::components::summons::SummonPickup {
            item_object_id: item_oid,
        },
    );
    // Check at once, because the pet may already stand on the item.
    pet_pickup_think(world, pet_oid);
}

/// The pet walks to the item and picks it up. Returns true while it is on its way, and then
/// it does not follow its owner.
pub(crate) fn pet_pickup_think(world: &mut World, pet_oid: i32) -> bool {
    let Some(order) = world
        .objects
        .get_component::<crate::model::components::summons::SummonPickup>(&pet_oid)
        .copied()
    else {
        return false;
    };
    let item_oid = order.item_object_id;
    // Someone else has taken the item, or it has disappeared.
    let gone = !world
        .objects
        .has_component::<crate::model::components::commerce::GroundItem>(&item_oid);
    if gone || helpers::is_dead(world, pet_oid) {
        end_pickup(world, pet_oid);
        return false;
    }
    let (Some(item_pos), Some(pet_pos)) = (
        maybe_position(world, item_oid),
        maybe_position(world, pet_oid),
    ) else {
        end_pickup(world, pet_oid);
        return false;
    };
    let dx = f64::from(item_pos.x - pet_pos.x);
    let dy = f64::from(item_pos.y - pet_pos.y);
    if (dx * dx + dy * dy).sqrt() > PET_PICKUP_RANGE {
        crate::game_loop::ai::move_npc_to(world, pet_oid, item_pos.x, item_pos.y, item_pos.z);
        return true;
    }
    end_pickup(world, pet_oid);
    pet_pickup_item(world, pet_oid, item_oid);
    false
}

fn end_pickup(world: &mut World, pet_oid: i32) {
    world
        .objects
        .remove_component::<crate::model::components::summons::SummonPickup>(&pet_oid);
}

/// The pet picks up an item and puts it into its own bag. Who may take the item is checked
/// for the owner.
fn pet_pickup_item(world: &mut World, pet_oid: i32, item_oid: i32) {
    use crate::model::components::commerce::GroundItem;
    let Some(owner_oid) = super::owner_of(world, pet_oid) else {
        return;
    };
    let Some(client_id) = crate::game_loop::helpers::client_for_player(world, owner_oid) else {
        return;
    };
    let Some(g) = world
        .objects
        .get_component::<GroundItem>(&item_oid)
        .cloned()
    else {
        return;
    };
    if crate::game_loop::items::ground_items::is_reserved_for_others(world, &g, owner_oid) {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        crate::game_loop::helpers::send_sm_to_client(
            world,
            client_id,
            server_packets::sm_ids::YOU_HAVE_FAILED_TO_PICK_UP_S1,
            &[server_packets::SmParam::ItemName(g.item_id)],
        );
        return;
    }
    // The pet's own bag needs room, not that of the owner.
    if !pet_inventory_has_room(world, owner_oid, g.item_id) {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        crate::game_loop::helpers::send_sm_bare_to_client(
            world,
            client_id,
            server_packets::sm_ids::YOUR_PET_CANNOT_CARRY_ANY_MORE_ITEMS_REMOVE_SOME_THEN_TRY_AGAIN,
        );
        return;
    }
    if !super::feeding::can_pet_carry_weight_of(world, owner_oid, pet_oid, g.item_id, g.count) {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        crate::game_loop::helpers::send_sm_bare_to_client(
            world,
            client_id,
            server_packets::sm_ids::UNABLE_TO_PLACE_ITEM_YOUR_PET_IS_TOO_ENCUMBERED,
        );
        return;
    }
    let Some(region) = position::region_cell_of(world, item_oid) else {
        return;
    };
    crate::game_loop::items::ground_items::despawn_ground_item(world, item_oid, region);
    crate::game_loop::siege::cancel_mercenary_posting(world, item_oid);
    if let Some(party_id) = crate::game_loop::party::command_channel::party_id_of(world, owner_oid)
    {
        let looter = crate::game_loop::party::looter_of_ground_item(world, party_id, owner_oid, &g);
        if looter != Some(owner_oid) {
            if let Some(looter) = looter
                && let Some(looter_client) =
                    crate::game_loop::helpers::client_for_player(world, looter)
            {
                crate::game_loop::character::inventory::give_item_with_earned_message_enchanted(
                    world,
                    looter_client,
                    looter,
                    g.item_id,
                    g.count,
                    g.enchant,
                );
            }
            return;
        }
    }
    let World { data, objects, .. } = world;
    let Some(oid) = objects
        .get_component::<crate::model::inventory::PetInventory>(&owner_oid)
        .map(|_| item_oid)
    else {
        return;
    };
    let changes = objects
        .get_component_mut::<crate::model::inventory::PetInventory>(&owner_oid)
        .map(|pi| {
            let oid = pi.0.add_item(&data.item_data, oid, g.item_id, g.count);
            super::feeding::added_item_change(&pi.0, oid, g.count)
        })
        .unwrap_or_default();
    super::feeding::on_pet_bag_changed(world, owner_oid, &changes);
}

/// Whether the pet can carry the item. A stack it already has needs no new slot.
pub(crate) fn pet_inventory_has_room(world: &World, owner_oid: i32, item_id: i32) -> bool {
    let Some(pi) = world
        .objects
        .get_component::<crate::model::inventory::PetInventory>(&owner_oid)
    else {
        return false;
    };
    let stackable = world
        .data
        .item_data
        .get(item_id)
        .is_some_and(|t| t.is_stackable);
    if stackable && pi.0.count_of(item_id) > 0 {
        return true;
    }
    pi.0.items().len() < world.cfg.npc.inventory_maximum_pet
}

/// Takes off everything this pet cannot wear. Nothing is sent, because the caller sends the
/// whole list next.
fn unequip_items_this_pet_cannot_wear(world: &mut World, owner_oid: i32, pet_oid: i32) {
    let worn: Vec<(i32, i32)> = world
        .objects
        .get_component::<crate::model::inventory::PetInventory>(&owner_oid)
        .map(|pi| {
            pi.0.equipped_items()
                .iter()
                .map(|i| (i.object_id, i.item_id))
                .collect()
        })
        .unwrap_or_default();
    let failing: Vec<i32> = worn
        .into_iter()
        .filter(|&(_, item_id)| {
            world.data.item_data.get(item_id).is_some_and(|t| {
                !crate::game_loop::items::check_condition(world, pet_oid, t, false)
            })
        })
        .map(|(object_id, _)| object_id)
        .collect();
    if failing.is_empty() {
        return;
    }
    if let Some(pi) = world
        .objects
        .get_component_mut::<crate::model::inventory::PetInventory>(&owner_oid)
    {
        for object_id in failing {
            pi.0.unequip_item(object_id);
        }
    }
    recalculate_pet_stats(world, pet_oid);
}
