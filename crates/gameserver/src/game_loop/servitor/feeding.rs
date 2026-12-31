//! Pet feeding: hunger state, the feed tick, and the give/get/use
//! pet-inventory packets.

use super::PetInfoKind;
use super::equip_pet_item;
use super::notify_owner;
use super::pet_of;
use super::send_pet_info;
use crate::game_loop::character::inventory;
use crate::game_loop::combat::target::INTERACTION_DISTANCE;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::helpers::send_to_player;
use crate::game_loop::npc::npc_id_of;
use crate::game_loop::skills::item_skills;
use crate::game_loop::space::position::region_cell_of;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::network::server_packets;
use crate::network::server_packets::sm_ids;
use crate::world::World;
/// How often a pet uses up food.
const FEED_TICK_SECS: u64 = 10;

/// Starts the feeding timer of a pet that was just summoned.
pub(crate) fn start_feed(world: &mut World, pet_oid: i32) {
    world.scheduler.schedule(
        world.tick + FEED_TICK_SECS * TICKS_PER_SECOND,
        crate::scheduler::ScheduledTask::PetFeedTick { pet_oid },
    );
}

/// A hungry pet eats by itself. The limit is a percentage of the full bar.
pub(crate) fn is_hungry(world: &World, pet_oid: i32) -> bool {
    let Some(pet) = world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&pet_oid)
    else {
        return false;
    };
    let limit = npc_template_id(world, pet_oid)
        .and_then(|id| world.data.pet_data.get(id))
        .map(|t| t.hungry_limit)
        .unwrap_or(0);
    (pet.fed as f64) < (limit as f64 / 100.0) * pet.max_fed as f64
}

/// A pet with an empty food bar does not obey.
pub(crate) fn is_uncontrollable(world: &World, pet_oid: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&pet_oid)
        .is_some_and(|p| p.fed <= 0)
}

pub(super) fn npc_template_id(world: &World, oid: i32) -> Option<i32> {
    npc_id_of(world, oid)
}

/// Fills the food bar, up to its maximum.
pub(crate) fn apply_feed(world: &mut World, pet_oid: i32, normal: i32) {
    let rate = world.cfg.rates.pet_food_rate;
    if let Some(pet) = world
        .objects
        .get_component_mut::<crate::model::components::summons::PetOf>(&pet_oid)
    {
        pet.fed = (pet.fed + normal * rate).min(pet.max_fed);
    }
    super::recalculate_pet_stats(world, pet_oid);
}

/// The pet uses up food, then eats from its own bag if it is hungry.
pub(crate) fn handle_feed_tick(world: &mut World, pet_oid: i32) {
    use crate::network::server_packets::{SmParam, sm_ids};

    // A dead pet does not eat, so its timer ends.
    let Some(pet) = world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&pet_oid)
        .copied()
    else {
        return;
    };
    if is_dead(world, pet_oid) {
        return;
    }
    let Some(owner) = super::owner_of(world, pet_oid) else {
        return;
    };

    // A fighting pet needs more food.
    let (normal_cost, battle_cost) = npc_template_id(world, pet_oid)
        .and_then(|id| world.data.pet_data.get(id))
        .and_then(|t| t.levels.get(&pet.level))
        .map(|l| (l.consume_meal_in_normal, l.consume_meal_in_battle))
        .unwrap_or((0, 0));
    let attacking = world
        .objects
        .get_component::<crate::model::components::combat::AttackState>(&pet_oid)
        .is_some_and(|a| world.tick < a.attack_end_tick);
    let cost = if attacking { battle_cost } else { normal_cost };
    if let Some(p) = world
        .objects
        .get_component_mut::<crate::model::components::summons::PetOf>(&pet_oid)
    {
        p.fed = if p.fed > cost { p.fed - cost } else { 0 };
    }
    // A hungry pet slows down.
    super::recalculate_pet_stats(world, pet_oid);

    // A starving pet leaves forever with a chance of 30 %. Otherwise it does not obey, and
    // it cannot eat by itself.
    if is_uncontrollable(world, pet_oid) {
        if world.roll(100) < 30 {
            notify_owner(
                world,
                owner,
                sm_ids::STARVING_GRUMPY_AND_FED_UP_YOUR_PET_HAS_LEFT,
                &[],
            );
            super::death::lose_pet_for_good(world, pet_oid);
            if let Some(region) = region_cell_of(world, pet_oid) {
                crate::game_loop::npc::despawn_npc(world, pet_oid, region);
            }
            return;
        }
        notify_owner(
            world,
            owner,
            sm_ids::YOUR_PET_SERVITOR_IS_UNRESPONSIVE_AND_WILL_NOT_OBEY_ANY_ORDERS,
            &[],
        );
    } else {
        // Auto-eat: the food lives in the *pet's* inventory, not the owner's.
        let eaten_foods: &[i32] = npc_template_id(world, pet_oid)
            .and_then(|id| world.data.pet_data.get(id))
            .map_or(&[], |t| &t.food_item_ids);
        if eaten_foods.is_empty() {
            // No food defined for the species: only the warning.
            if is_hungry(world, pet_oid) {
                notify_owner(
                    world,
                    owner,
                    sm_ids::YOUR_PET_IS_VERY_HUNGRY_PLEASE_BE_CAREFUL,
                    &[],
                );
            }
        } else {
            let carried_food = world
                .objects
                .get_component::<crate::model::inventory::PetInventory>(&owner)
                .and_then(|pi| {
                    eaten_foods
                        .iter()
                        .copied()
                        .find(|&id| pi.0.count_of(id) > 0)
                });
            if let Some(food_id) = carried_food.filter(|_| is_hungry(world, pet_oid)) {
                notify_owner(
                    world,
                    owner,
                    sm_ids::YOUR_PET_WAS_HUNGRY_SO_IT_ATE_S1,
                    &[SmParam::ItemName(food_id)],
                );
                let changes = world
                    .objects
                    .get_component_mut::<crate::model::inventory::PetInventory>(&owner)
                    .map(|pi| pi.0.remove_item(food_id, 1))
                    .unwrap_or_default();
                for (skill_id, skill_level) in item_skills(world, food_id) {
                    apply_food_skill(world, pet_oid, skill_id, skill_level);
                }
                on_pet_bag_changed(world, owner, &changes);
            }
            if is_uncontrollable(world, pet_oid) {
                notify_owner(
                    world,
                    owner,
                    sm_ids::YOUR_PET_SERVITOR_IS_UNRESPONSIVE_AND_WILL_NOT_OBEY_ANY_ORDERS,
                    &[],
                );
            }
        }
    }

    send_pet_info(world, owner, pet_oid, PetInfoKind::Default);
    world.scheduler.schedule(
        world.tick + FEED_TICK_SECS * TICKS_PER_SECOND,
        crate::scheduler::ScheduledTask::PetFeedTick { pet_oid },
    );
}

/// Shows the owner what the pet carries.
pub(crate) fn send_pet_item_list(world: &World, owner_oid: i32) {
    let Some(pi) = world
        .objects
        .get_component::<crate::model::inventory::PetInventory>(&owner_oid)
    else {
        return;
    };
    send_to_player(
        world,
        owner_oid,
        server_packets::pet_item_list(&pi.0, &world.data),
    );
}

/// Tells the owner what changed in the pet's bag. The new weight can make the pet slower or
/// faster.
pub(crate) fn on_pet_bag_changed(
    world: &mut World,
    owner_oid: i32,
    changes: &[crate::model::inventory::ItemChange],
) {
    send_pet_inventory_update(world, owner_oid, changes);
    let Some(pet_oid) = pet_of(world, owner_oid) else {
        return;
    };
    let run_speed = |world: &World| {
        world
            .objects
            .get_component::<crate::model::components::stats::Speeds>(&pet_oid)
            .map(|speeds| speeds.run_spd)
    };
    let speed_before = run_speed(world);
    super::recalculate_pet_stats(world, pet_oid);
    if run_speed(world) != speed_before {
        super::broadcast_summon_info(world, pet_oid, false);
    }
    super::send_pet_info(world, owner_oid, pet_oid, PetInfoKind::Default);
}

fn send_pet_inventory_update(
    world: &World,
    owner_oid: i32,
    changes: &[crate::model::inventory::ItemChange],
) {
    let Some(pi) = world
        .objects
        .get_component::<crate::model::inventory::PetInventory>(&owner_oid)
    else {
        return;
    };
    send_to_player(
        world,
        owner_oid,
        server_packets::pet_inventory_update(changes, &pi.0, &world.data),
    );
}

/// The change for the client after adding an item: a new item, or a stack that grew.
pub(crate) fn added_item_change(
    inventory: &crate::model::inventory::Inventory,
    object_id: i32,
    count: i64,
) -> Vec<crate::model::inventory::ItemChange> {
    use crate::model::inventory::ItemChange;
    inventory
        .by_object_id(object_id)
        .cloned()
        .map(|item| {
            if item.count > count {
                ItemChange::Modified(item)
            } else {
                ItemChange::Added(item)
            }
        })
        .into_iter()
        .collect()
}

/// Applies the skill of the food to the pet. Only the effect that fills the food bar is
/// supported.
fn apply_food_skill(world: &mut World, pet_oid: i32, skill_id: i32, skill_level: i32) {
    let Some(skill) = world.data.skill_data.get(skill_id, skill_level) else {
        return;
    };
    for effect in skill.effects.clone() {
        if let crate::model::skill::effects::SkillEffect::Feed { normal, .. } = effect {
            apply_feed(world, pet_oid, normal);
        }
    }
}

/// `RequestGiveItemToPet` (0x95): puts an item into the pet's bag.
pub(crate) fn handle_give_item_to_pet(world: &mut World, client_id: u32, body: &[u8]) {
    let Some((object_id, amount)) = read_oid_and_count(body) else {
        return;
    };
    let Some(owner) = player_for_client(world, client_id) else {
        return;
    };
    if amount <= 0 || pet_of(world, owner).is_none() {
        return;
    }
    // A running enchant is cancelled.
    crate::game_loop::items::enchant::cancel_active_enchant(world, client_id, owner);
    if !world.cfg.character.alt_karma_player_can_trade
        && world
            .objects
            .get_component::<crate::model::Player>(&owner)
            .is_some_and(|p| p.karma > 0)
    {
        return;
    }
    if world
        .objects
        .get_component::<crate::model::Player>(&owner)
        .is_some_and(|p| p.store_type != 0)
    {
        send_sm(
            world,
            owner,
            sm_ids::YOU_CANNOT_PICK_UP_OR_USE_ITEMS_WHILE_TRADING,
        );
        return;
    }
    if refuse_during_trade(world, owner) {
        return;
    }
    let Some(item) = world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&owner)
        .and_then(|inv| inv.by_object_id(object_id).copied())
    else {
        return;
    };
    if amount > item.count {
        crate::game_loop::moderation::punishment::illegal_action(
            world,
            owner,
            &format!(
                "RequestGiveItemToPet: player {owner} tried to give item with oid {object_id} to pet but has invalid count {amount} item count: {}",
                item.count
            ),
        );
        return;
    }
    if item.is_augmented() {
        return;
    }
    let Some(template) = world.data.item_data.get(item.item_id) else {
        return;
    };
    // Worn items and quest items stay with the owner. So does a pet collar, which nobody
    // could reach inside the pet it summons.
    let worn = world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&owner)
        .is_some_and(|inv| inv.paperdoll_slot_of(object_id).is_some());
    if worn || template.is_quest_item || world.data.pet_data.is_pet_collar(item.item_id) {
        return;
    }
    if !pet_can_carry(template) {
        send_sm(world, owner, sm_ids::YOUR_PET_CANNOT_CARRY_THIS_ITEM);
        return;
    }
    let Some(pet_oid) = pet_of(world, owner) else {
        return;
    };
    if is_dead(world, pet_oid) {
        send_sm(
            world,
            owner,
            sm_ids::YOUR_PET_IS_MOTIONLESS_AND_ANY_ATTEMPT_YOU_MAKE_TO_GIVE_IT_SOMETHING_GOES_UNRECOGNIZED,
        );
        return;
    }
    if !crate::geo::distance::within_3d(world, owner, pet_oid, INTERACTION_DISTANCE) {
        send_sm(world, owner, sm_ids::YOUR_TARGET_IS_OUT_OF_RANGE);
        return;
    }
    if !super::pet::pet_inventory_has_room(world, owner, item.item_id) {
        send_sm(
            world,
            owner,
            sm_ids::YOUR_PET_CANNOT_CARRY_ANY_MORE_ITEMS_REMOVE_SOME_THEN_TRY_AGAIN,
        );
        return;
    }
    if !can_pet_carry_weight_of(world, owner, pet_oid, item.item_id, amount) {
        send_sm(
            world,
            owner,
            sm_ids::UNABLE_TO_PLACE_ITEM_YOUR_PET_IS_TOO_ENCUMBERED,
        );
        return;
    }
    let Some((given, received)) = move_with_pet(world, owner, object_id, amount, true) else {
        return;
    };
    inventory::send_inventory_update(world, owner, vec![given]);
    on_pet_bag_changed(world, owner, &[received]);
}

/// Whether the items are light enough for the pet, together with what it already carries.
pub(super) fn can_pet_carry_weight_of(
    world: &World,
    owner: i32,
    pet_oid: i32,
    item_id: i32,
    count: i64,
) -> bool {
    use crate::game_loop::stats::weight;
    let load = world
        .objects
        .get_component::<crate::model::inventory::PetInventory>(&owner)
        .map_or(0, |bag| weight::total_load(&bag.0, &world.data));
    let unit_weight = world.data.item_data.get(item_id).map_or(0, |t| t.weight);
    load + count.saturating_mul(i64::from(unit_weight))
        <= i64::from(weight::max_load(world, pet_oid))
}

/// Returns true if the player is trading, and tells them.
fn refuse_during_trade(world: &World, player_oid: i32) -> bool {
    let is_trading = crate::game_loop::commerce::trade::is_trading(world, player_oid);
    if is_trading {
        send_sm(
            world,
            player_oid,
            sm_ids::YOU_ARE_ALREADY_TRADING_WITH_SOMEONE,
        );
    }
    is_trading
}

/// Whether a pet can carry the item. Hero items, arrows, shots and items that cannot be
/// dropped, destroyed or traded stay with the owner.
fn pet_can_carry(template: &crate::data::item_data::template::ItemTemplate) -> bool {
    use crate::data::item_data::kinds::{ActionType, EtcItemType, ItemHandler};
    let is_shot = matches!(
        template.handler,
        ItemHandler::SoulShots
            | ItemHandler::SpiritShot
            | ItemHandler::BlessedSpiritShot
            | ItemHandler::BeastSoulShot
            | ItemHandler::BeastSpiritShot
            | ItemHandler::FishShots
    ) || matches!(
        template.default_action,
        ActionType::SummonSoulshot | ActionType::SummonSpiritshot
    );
    !crate::game_loop::items::is_hero_item(template.item_id)
        && template.is_dropable()
        && template.is_destroyable()
        && template.is_tradable()
        && template.etc_item_type != EtcItemType::Arrow
        && !is_shot
}

/// Moves items between the owner and the pet. They keep their enchant level, augmentation
/// and mana. Returns the changes on the giving and the receiving side, or `None` if nothing
/// moved.
pub(super) fn move_with_pet(
    world: &mut World,
    owner: i32,
    object_id: i32,
    count: i64,
    to_pet: bool,
) -> Option<(
    crate::model::inventory::ItemChange,
    crate::model::inventory::ItemChange,
)> {
    use crate::model::inventory::{Inventory, PetInventory};
    let new_object_id = world.alloc_object_id()?;
    let World { objects, data, .. } = world;
    let (mut inv, mut pet_inv) =
        objects.get_many_mut::<(&mut Inventory, &mut PetInventory)>(&owner)?;
    let (source, destination) = if to_pet {
        (&mut *inv, &mut pet_inv.0)
    } else {
        (&mut pet_inv.0, &mut *inv)
    };
    let (given, moved) = source.split_off(object_id, count, new_object_id)?;
    let received = destination.receive(&data.item_data, moved);
    Some((given, received))
}

fn send_sm(world: &World, owner: i32, message: i16) {
    send_to_player(
        world,
        owner,
        server_packets::system_message_with(message, &[]),
    );
}

/// `RequestGetItemFromPet` (0x2C): takes an item out of the pet's bag.
pub(crate) fn handle_get_item_from_pet(world: &mut World, client_id: u32, body: &[u8]) {
    let Some((object_id, amount)) = read_oid_and_count(body) else {
        return;
    };
    let Some(owner) = player_for_client(world, client_id) else {
        return;
    };
    let Some(pet_oid) = pet_of(world, owner).filter(|_| amount > 0) else {
        return;
    };
    // A running enchant is cancelled.
    crate::game_loop::items::enchant::cancel_active_enchant(world, client_id, owner);
    if refuse_during_trade(world, owner) || is_dead(world, owner) || is_dead(world, pet_oid) {
        return;
    }
    let Some((item_id, held, worn)) = world
        .objects
        .get_component::<crate::model::inventory::PetInventory>(&owner)
        .and_then(|pi| {
            pi.0.by_object_id(object_id).map(|i| {
                (
                    i.item_id,
                    i.count,
                    pi.0.paperdoll_slot_of(object_id).is_some(),
                )
            })
        })
    else {
        return;
    };
    // The client never asks for more than there is, so the request is forged.
    if amount > held {
        crate::game_loop::moderation::punishment::illegal_action(
            world,
            owner,
            &format!(
                "RequestGetItemFromPet: player {owner} tried to get item with oid {object_id} from pet but has invalid count {amount} item count: {held}"
            ),
        );
        return;
    }
    let slots = crate::game_loop::stats::weight::slots_needed(world, owner, item_id, 1);
    if !crate::game_loop::stats::weight::validate_capacity(world, owner, slots) {
        send_sm(world, owner, sm_ids::YOUR_INVENTORY_IS_FULL);
        return;
    }
    let added_weight = world
        .data
        .item_data
        .get(item_id)
        .map_or(0, |t| amount.saturating_mul(i64::from(t.weight)));
    if !crate::game_loop::stats::weight::validate_weight(world, owner, added_weight) {
        send_sm(world, owner, sm_ids::YOU_HAVE_EXCEEDED_THE_WEIGHT_LIMIT);
        return;
    }
    if item_id == crate::data::item_data::ADENA_ID
        && inventory::overflows_stack(world, owner, item_id, amount)
    {
        send_sm(
            world,
            owner,
            sm_ids::YOU_HAVE_EXCEEDED_YOUR_OUT_OF_POCKET_ADENA_LIMIT,
        );
        return;
    }
    let Some((given, received)) = move_with_pet(world, owner, object_id, amount, false) else {
        return;
    };
    on_pet_bag_changed(world, owner, &[given]);
    inventory::send_inventory_update(world, owner, vec![received]);
    // Gear taken off the pet's paperdoll changes its stats.
    if worn {
        super::stats::recalculate_pet_stats(world, pet_oid);
        send_pet_info(world, owner, pet_oid, PetInfoKind::Default);
    }
}

/// `RequestPetUseItem` (0x94): the owner clicks an item in the pet's bag. The pet wears it,
/// eats it or drinks it.
pub(crate) fn handle_pet_use_item(world: &mut World, client_id: u32, body: &[u8]) {
    use crate::network::server_packets::sm_ids;
    if body.len() < 4 {
        return;
    }
    let object_id = i32::from_le_bytes([body[0], body[1], body[2], body[3]]);
    let Some(owner) = player_for_client(world, client_id) else {
        return;
    };
    let Some(pet_oid) = pet_of(world, owner) else {
        return;
    };
    let Some(item_id) = world
        .objects
        .get_component::<crate::model::inventory::PetInventory>(&owner)
        .and_then(|pi| pi.0.by_object_id(object_id).map(|i| i.item_id))
    else {
        return;
    };

    if is_dead(world, owner) || is_dead(world, pet_oid) {
        let item = [server_packets::SmParam::ItemName(item_id)];
        let message_id = sm_ids::S1_CANNOT_BE_USED_DUE_TO_UNSUITABLE_TERMS;
        notify_owner(world, owner, message_id, &item);
        return;
    }

    // Pets can only use items made for them.
    if !world.data.item_data.get(item_id).is_some_and(|t| t.for_npc) {
        notify_owner(world, owner, sm_ids::THIS_PET_CANNOT_USE_THIS_ITEM, &[]);
        return;
    }

    // The conditions are checked for the pet, not for its owner.
    let worn = world
        .objects
        .get_component::<crate::model::inventory::PetInventory>(&owner)
        .is_some_and(|pi| pi.0.paperdoll_slot_of(object_id).is_some());
    let template = world.data.item_data.get(item_id).cloned();
    if let Some(template) = template.as_ref()
        && !worn
        && !crate::game_loop::items::check_condition(world, pet_oid, template, true)
    {
        return;
    }

    // Something to wear, such as armor for a wolf.
    if template.as_ref().is_some_and(|t| t.is_equipable()) {
        // An item without conditions is not meant for a certain pet, so it is refused.
        if !template
            .as_ref()
            .is_some_and(crate::game_loop::items::is_condition_attached)
        {
            notify_owner(world, owner, sm_ids::THIS_PET_CANNOT_USE_THIS_ITEM, &[]);
            return;
        }
        equip_pet_item(world, owner, pet_oid, object_id);
        return;
    }

    if template
        .is_some_and(|t| t.etc_item_type == crate::data::item_data::kinds::EtcItemType::Potion)
    {
        drink_potion(world, client_id, owner, pet_oid, object_id);
        return;
    }

    let eats = npc_template_id(world, pet_oid)
        .and_then(|id| world.data.pet_data.get(id))
        .is_some_and(|t| t.food_item_ids.contains(&item_id));
    if !eats {
        notify_owner(world, owner, sm_ids::THIS_PET_CANNOT_USE_THIS_ITEM, &[]);
        return;
    }

    if let Some(pi) = world
        .objects
        .get_component_mut::<crate::model::inventory::PetInventory>(&owner)
    {
        pi.0.remove_item(item_id, 1);
    }
    for (skill_id, skill_level) in item_skills(world, item_id) {
        apply_food_skill(world, pet_oid, skill_id, skill_level);
    }
    if is_hungry(world, pet_oid) {
        notify_owner(
            world,
            owner,
            sm_ids::YOUR_PET_ATE_A_LITTLE_BUT_IS_STILL_HUNGRY,
            &[],
        );
    }
    send_pet_item_list(world, owner);
    send_pet_info(world, owner, pet_oid, PetInfoKind::Default);
}

/// The potion works on the pet. Its reuse time counts for the pet alone.
fn drink_potion(
    world: &mut World,
    client_id: u32,
    owner: i32,
    pet_oid: i32,
    potion_object_id: i32,
) {
    use crate::game_loop::skills;
    let Some(potion_id) = world
        .objects
        .get_component::<crate::model::inventory::PetInventory>(&owner)
        .and_then(|bag| bag.0.by_object_id(potion_object_id))
        .map(|potion| potion.item_id)
    else {
        return;
    };
    let potion_skills: Vec<_> = item_skills(world, potion_id)
        .into_iter()
        .filter_map(|(skill_id, level)| skills::skill_by_id(world, skill_id, level))
        .collect();
    for skill in &potion_skills {
        if !skills::cast::check_skill_reuse(world, client_id, pet_oid, skill) {
            return;
        }
    }
    if let Some(bag) = world
        .objects
        .get_component_mut::<crate::model::inventory::PetInventory>(&owner)
    {
        bag.0.remove_item(potion_id, 1);
    }
    for skill in &potion_skills {
        skills::effects::apply_skill_effects(world, pet_oid, pet_oid, skill);
        skills::cast::set_item_skill_reuse(world, pet_oid, skill);
    }
    let potion = [server_packets::SmParam::ItemName(potion_id)];
    notify_owner(world, owner, sm_ids::YOUR_PET_USES_S1, &potion);
    send_pet_item_list(world, owner);
    send_pet_info(world, owner, pet_oid, PetInfoKind::Default);
}

/// Reads the object id and the count, which both packets have.
fn read_oid_and_count(body: &[u8]) -> Option<(i32, i64)> {
    let mut r = commons::network::PacketReader::new(body);
    let oid = r.read_i32()?;
    let count = r.read_i32()?;
    Some((oid, i64::from(count)))
}

fn player_for_client(world: &World, client_id: u32) -> Option<i32> {
    match world.clients.get(&client_id) {
        Some(crate::session::ClientSession::InGame(s)) => Some(s.player_object_id()),
        _ => None,
    }
}
