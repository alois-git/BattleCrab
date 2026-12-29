//! Pet feeding: hunger state, the feed tick, and the give/get/use
//! pet-inventory packets.

use super::PetInfoKind;
use super::equip_pet_item;
use super::notify_owner;
use super::pet_of;
use super::send_pet_info;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::helpers::send_to_player;
use crate::game_loop::npc::npc_id_of;
use crate::game_loop::skills::item_skills;
use crate::game_loop::space::position::region_cell_of;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::network::server_packets;
use crate::network::server_packets::sm_ids;
use crate::world::World;
/// Java `Pet.FeedTask`'s fixed period: `scheduleAtFixedRate(..., 10000, 10000)`.
const FEED_TICK_SECS: u64 = 10;

/// Arm the feed chain for a freshly summoned pet (Java `startFeed`).
pub(crate) fn start_feed(world: &mut World, pet_oid: i32) {
    world.scheduler.schedule(
        world.tick + FEED_TICK_SECS * TICKS_PER_SECOND,
        crate::scheduler::ScheduledTask::PetFeedTick { pet_oid },
    );
}

/// Java `Pet.isHungry()` — below `hungryLimit`% of the level's `maxMeal`.
/// A hungry pet is what triggers auto-eating; it is *not* the same as
/// [`is_uncontrollable`].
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

/// Java `Pet.isUncontrollable()` — a starving (empty-bar) pet stops obeying.
pub(crate) fn is_uncontrollable(world: &World, pet_oid: i32) -> bool {
    world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&pet_oid)
        .is_some_and(|p| p.fed <= 0)
}

pub(super) fn npc_template_id(world: &World, oid: i32) -> Option<i32> {
    npc_id_of(world, oid)
}

/// `effecthandlers/Feed.instant` for a pet: `setCurrentFed(fed + normal * rate)`.
///
/// `setCurrentFed` clamps at `getMaxFed()`, so over-feeding is capped rather
/// than banked — that clamp is why a "feeding restores N" test must measure
/// from a bar with room in it.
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

/// Java `Pet.FeedTask.run()` — burn one interval's food, then let the pet eat
/// from its own inventory if it's hungry.
pub(crate) fn handle_feed_tick(world: &mut World, pet_oid: i32) {
    use crate::network::server_packets::{SmParam, sm_ids};

    // "dead or gone → the chain ends", the same contract the life tick uses.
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

    // `_curFed > getFeedConsume() ? fed - consume : 0` — note Java burns the
    // *battle* rate while attacking.
    let (normal_cost, battle_cost) = npc_template_id(world, pet_oid)
        .and_then(|id| world.data.pet_data.get(id))
        .and_then(|t| t.levels.get(&pet.level))
        .map(|l| (l.consume_meal_in_normal, l.consume_meal_in_battle))
        .unwrap_or((0, 0));
    // Java's `isAttackingNow()` — the battle rate applies mid-swing.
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

    // CT_0 `Pet.FeedTask`: a starving pet first — 30% it leaves for good, otherwise
    // it refuses orders this tick and nothing is eaten.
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
        let food_id = npc_template_id(world, pet_oid)
            .and_then(|id| world.data.pet_data.get(id))
            .map(|t| t.food_item_id)
            .unwrap_or(0);
        if food_id == 0 {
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
            let has_food = world
                .objects
                .get_component::<crate::model::inventory::PetInventory>(&owner)
                .is_some_and(|pi| pi.0.count_of(food_id) > 0);
            if has_food && is_hungry(world, pet_oid) {
                notify_owner(
                    world,
                    owner,
                    sm_ids::YOUR_PET_WAS_HUNGRY_SO_IT_ATE_S1,
                    &[SmParam::ItemName(food_id)],
                );
                // `handler.useItem(pet, food, false)` → destroy one
                // (`Pet.destroyItem`'s `PetInventoryUpdate`), apply the skill.
                let changes = world
                    .objects
                    .get_component_mut::<crate::model::inventory::PetInventory>(&owner)
                    .map(|pi| pi.0.remove_item(food_id, 1))
                    .unwrap_or_default();
                for (skill_id, skill_level) in item_skills(world, food_id) {
                    apply_food_skill(world, pet_oid, skill_id, skill_level);
                }
                send_pet_inventory_update(world, owner, &changes);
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

/// `PetItemList` for the owner — the pet's inventory is only ever shown to the
/// player who owns it.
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

/// CT_0 `PetInventoryUpdate` for the owner: the pet's inventory `changes`.
pub(crate) fn send_pet_inventory_update(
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

/// The change an `Inventory::add_item` of `count` made to the bag: a new
/// instance (`Added`) or a stack that grew (`Modified`), CT_0
/// `transferItem`'s `newItem.getCount() > count` test.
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

/// Run one food skill's effects on the pet. Only `Feed` is meaningful today;
/// going through the skill (rather than hard-coding a bar bump) is what lets a
/// food item that also heals work when those effects land.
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

/// `RequestGiveItemToPet` (0x95) — move an item from the owner's inventory into
/// the pet's. This is how food reaches the pet at all: Java's `PetFood` handler
/// refuses an unmounted *player*, so the owner cannot eat it on the pet's
/// behalf.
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
    // CT_0: a picked enchant scroll is cancelled instead.
    if crate::game_loop::items::enchant::cancel_active_enchant(world, client_id, owner) {
        return;
    }
    // CT_0 `RequestGiveItemToPet`'s refusals, in its order.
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
        crate::game_loop::helpers::send_message(
            world,
            client_id,
            "You cannot give items while trading.",
        );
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
    // Beyond CT_0: worn gear and quest items stay with the owner, and so does
    // a collar, which would be out of reach inside the pet it summons.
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
    if !super::pet::pet_inventory_has_room(world, owner, item.item_id) {
        send_sm(
            world,
            owner,
            sm_ids::YOUR_PET_CANNOT_CARRY_ANY_MORE_ITEMS_REMOVE_SOME_THEN_TRY_AGAIN,
        );
        return;
    }
    let pet_load = world
        .objects
        .get_component::<crate::model::inventory::PetInventory>(&owner)
        .map_or(0, |pi| {
            crate::game_loop::stats::weight::total_load(&pi.0, &world.data)
        });
    let added_weight = amount.saturating_mul(i64::from(template.weight));
    if pet_load + added_weight
        > i64::from(crate::game_loop::stats::weight::max_load(world, pet_oid))
    {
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
    // CT_0 `Player.transferItem` to a `PetInventory`.
    send_pet_inventory_update(world, owner, &[received]);
}

/// CT_0 `RequestGiveItemToPet`'s item filter: hero items, items that can't be
/// dropped, destroyed or traded, arrows and every kind of shot stay with the
/// owner.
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

/// Move `count` of the instance `object_id` between the owner's bag and the
/// pet's (`to_pet` names the direction), keeping its enchant, augmentation and
/// mana (CT_0 `transferItem` moves the item object). Returns the giving and
/// the receiving side's changes, or `None` with nothing moved.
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

/// `RequestGetItemFromPet` (0x2C) — the reverse transfer.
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
    // CT_0: a picked enchant scroll is cancelled instead.
    if crate::game_loop::items::enchant::cancel_active_enchant(world, client_id, owner) {
        return;
    }
    if is_dead(world, pet_oid) {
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
    // Java: asking for more than the stack holds punishes.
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
    // CT_0 `Pet.transferItem`: the pet's side first.
    send_pet_inventory_update(world, owner, &[given]);
    inventory::send_inventory_update(world, owner, vec![received]);
    // Gear taken off the pet's paperdoll changes its stats.
    if worn {
        super::stats::recalculate_pet_stats(world, pet_oid);
        send_pet_info(world, owner, pet_oid, PetInfoKind::Default);
    }
}

/// `RequestPetUseItem` (0x94) — the owner clicks an item in the pet's window.
/// Only the `PetFood` handler is ported; anything else is ignored rather than
/// silently consumed.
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

    // `if (!item.getTemplate().isForNpc())` — Java's first gate on this
    // packet, and the reason the pet window cannot be used to feed a pet
    // anything at all: 508 items on this dist declare `for_npc`, and nothing
    // else may be handed over.
    if !world.data.item_data.get(item_id).is_some_and(|t| t.for_npc) {
        notify_owner(world, owner, sm_ids::THIS_PET_CANNOT_USE_THIS_ITEM, &[]);
        return;
    }

    // `if (!item.isEquipped() && !item.getTemplate().checkCondition(pet, pet,
    // true))` — evaluated against the **pet**, which is what makes
    // `categoryType="STRIDER"` on a saddle mean the wearer and not the owner.
    // A failing block answers with `THIS_PET_CANNOT_USE_THIS_ITEM` rather than
    // its own message (`checkCondition`'s `isSummon` arm).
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

    // Java `RequestPetUseItem`: an **equippable** item is worn rather than
    // consumed (`useEquippableItem`), which is how a battle pet gets its
    // armour. 96 pet-armour items ship on this dist.
    if template.as_ref().is_some_and(|t| t.is_equipable()) {
        // `useItem`'s own gate: pet gear is *defined* by carrying conditions,
        // so an equippable item with none is refused outright — the port had
        // been equipping any equippable item the pet window offered.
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

    // `if (playable.isPet() && !canEatFoodId(item.getId()))` → refuse.
    let eats = npc_template_id(world, pet_oid)
        .and_then(|id| world.data.pet_data.get(id))
        .is_some_and(|t| t.food_item_id == item_id);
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

/// `(objectId: i32, count: i64)` — the layout both transfer packets share.
/// CT_0 `RequestGiveItemToPet` / `RequestGetItemFromPet`: object id + an
/// **int** amount (the latter's trailing unknown int is ignored).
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
