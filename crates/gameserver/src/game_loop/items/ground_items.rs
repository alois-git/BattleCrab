//! Items lying on the ground. Players and monsters drop them, everyone in the region sees
//! them, and a click picks them up ([`pickup_ground_item`]).

use super::cursed_weapon;
use crate::game_loop::character::{inventory, sit_stand};
use crate::game_loop::death::is_herb;
use crate::game_loop::helpers::client_for_player;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::helpers::player;
use crate::game_loop::helpers::send_action_failed;
use crate::game_loop::helpers::send_sm_bare_to_client;
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::moderation::punishment;
use crate::game_loop::net::broadcast;
use crate::game_loop::party::{self, command_channel};
use crate::game_loop::skills::abnormal;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::space::position::region_cell_of;
use crate::game_loop::stats::weight;
use crate::game_loop::{items, quests};
use crate::model::components::commerce::GroundItem;
use crate::model::components::space::{Position, RegionCell};
use crate::model::inventory::{Inventory, ItemInstance};
use crate::network::client_packets as cp;
use crate::network::server_packets::{self, GroundItemView, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::world::{World, region_of};

/// The type of quest items in the item data.
const TYPE2_QUEST: i32 = 3;

/// How far from the player an item can be dropped.
const DROP_RADIUS: i64 = 150;

/// How far above or below the player an item can be dropped.
const DROP_MAX_Z_DIFF: i32 = 50;

/// For 15 seconds (150 ticks) only the killer and their party can pick up a drop. The loot
/// of raid bosses uses `RaidLootRightsInterval` instead, see [`reserve_for`].
pub(crate) const LOOT_PROTECTION_TICKS: u64 = 150;

#[derive(Debug, Clone, Copy)]
pub(crate) struct LootProtection {
    pub(crate) owner_oid: i32,
    pub(crate) ticks: u64,
    /// The rest of the owner's command channel may not take it either.
    pub(crate) only_for_owners_party: bool,
}

/// Reserves a freshly dropped stack for a player and those of their group.
pub(crate) fn reserve_for(world: &mut World, ground_oid: i32, owner_oid: i32, ticks: u64) {
    let protection = LootProtection {
        owner_oid,
        ticks,
        only_for_owners_party: false,
    };
    protect_loot(world, ground_oid, protection);
}

/// An owner of 0 means that nobody owns the loot.
pub(crate) fn protect_loot(world: &mut World, ground_oid: i32, protection: LootProtection) {
    if protection.owner_oid == 0 {
        return;
    }
    let until = world.tick + protection.ticks;
    if let Some(item) = world.objects.get_component_mut::<GroundItem>(&ground_oid) {
        item.owner_id = protection.owner_oid;
        item.owner_until_tick = until;
        item.only_for_owners_party = protection.only_for_owners_party;
    }
}

/// The item still belongs to somebody else's party or command channel.
pub(crate) fn is_reserved_for_others(world: &World, item: &GroundItem, picker_oid: i32) -> bool {
    if item.owner_id == 0 || world.tick >= item.owner_until_tick || item.owner_id == picker_oid {
        return false;
    }
    if item.only_for_owners_party {
        !command_channel::is_in_party_with(world, picker_oid, item.owner_id)
    } else {
        !command_channel::is_in_looter_party(world, picker_oid, item.owner_id)
    }
}

/// Who dropped the item. This decides whether it disappears after a while.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DropSource {
    /// Dropped by a player. It only disappears if `DestroyPlayerDroppedItem` is on.
    Player,
    /// An NPC death drop with auto-loot off: auto-destroyed whenever
    /// `AutoDestroyDroppedItemAfter > 0`.
    Npc,
    /// A cursed weapon has its own timer.
    CursedWeapon,
    /// The ticket of a mercenary. It lies there until the siege starts.
    PostedMercenary,
}

/// After how many seconds a dropped item disappears, or `None` if it stays. Herbs always
/// use `AutoDestroyHerbTime`, and all other items `AutoDestroyDroppedItemAfter`.
fn auto_destroy_delay(world: &World, item_id: i32, source: DropSource) -> Option<u64> {
    let g = &world.cfg.general;
    if g.protected_items.contains(&item_id) {
        return None;
    }
    // Only herbs have an immediate effect.
    let herb = world
        .data
        .item_data
        .get(item_id)
        .is_some_and(|t| t.ex_immediate_effect);
    let delay = if herb {
        g.herb_auto_destroy_time
    } else {
        g.autodestroy_item_after
    };
    if delay == 0 {
        return None;
    }
    match source {
        DropSource::CursedWeapon | DropSource::PostedMercenary => None,
        DropSource::Npc => Some(delay),
        DropSource::Player => {
            if !g.destroy_dropped_player_item {
                return None;
            }
            let equipable = world
                .data
                .item_data
                .get(item_id)
                .is_some_and(|t| t.is_equipable());
            if equipable && !g.destroy_equipable_player_item {
                return None;
            }
            Some(delay)
        }
    }
}

/// What the packet about an item on the ground shows.
pub(crate) fn ground_item_view(world: &World, oid: i32) -> Option<GroundItemView> {
    let g = world.objects.get_component::<GroundItem>(&oid)?;
    let pos = world.objects.get_component::<Position>(&oid)?;
    let stackable = world
        .data
        .item_data
        .get(g.item_id)
        .map(|t| t.is_stackable)
        .unwrap_or(false);
    Some(GroundItemView {
        object_id: g.object_id,
        display_id: g.item_id,
        x: pos.x,
        y: pos.y,
        z: pos.z,
        stackable,
        count: g.count,
        enchant: g.enchant,
    })
}

/// Drop an item into the world at `(x, y, z)` and broadcast the toss animation
/// (`DropItem` from `dropper_oid`). Returns the ground item's object id.
pub(crate) fn spawn_ground_item(
    world: &mut World,
    item_id: i32,
    count: i64,
    enchant: i32,
    x: i32,
    y: i32,
    z: i32,
    dropper_oid: i32,
    source: DropSource,
) -> i32 {
    let object_id = world.next_npc_object_id;
    world.next_npc_object_id += 1;
    let region = region_of(x, y);
    world
        .ground_item_regions
        .entry(region)
        .or_default()
        .push(object_id);
    world.objects.spawn(
        object_id,
        (
            GroundItem {
                object_id,
                item_id,
                count,
                enchant,
                owner_id: 0,
                owner_until_tick: 0,
                only_for_owners_party: false,
                // -1 marks an item that never disappears.
                drop_time_ms: if auto_destroy_delay(world, item_id, source).is_some() {
                    commons::util::now_millis()
                } else {
                    -1
                },
            },
            Position {
                x,
                y,
                z,
                heading: 0,
            },
            RegionCell(region),
        ),
    );
    if let Some(view) = ground_item_view(world, object_id) {
        broadcast::broadcast_near_region(
            world,
            region,
            &server_packets::drop_item(dropper_oid, &view),
        );
    }
    if let Some(delay_secs) = auto_destroy_delay(world, item_id, source) {
        world.scheduler.schedule(
            world.tick + delay_secs * 10,
            ScheduledTask::GroundItemDecay {
                item_object_id: object_id,
            },
        );
    }
    object_id
}

/// An item has been on the ground for too long and disappears. Does nothing if it was
/// picked up.
pub(crate) fn handle_ground_item_decay(world: &mut World, item_object_id: i32) {
    let Some(region) = region_cell_of(world, item_object_id) else {
        return;
    };
    if !world.objects.has_component::<GroundItem>(&item_object_id) {
        return;
    }
    despawn_ground_item(world, item_object_id, region);
}

/// Remove a ground item from the world (despawn + drop from the region index +
/// `DeleteObject` to nearby).
pub(crate) fn despawn_ground_item(world: &mut World, item_oid: i32, region: (i32, i32)) {
    world.objects.despawn(&item_oid);
    if let Some(ids) = world.ground_item_regions.get_mut(&region) {
        ids.retain(|&id| id != item_oid);
    }
    broadcast::broadcast_near_region(world, region, &server_packets::delete_object(item_oid));
}

/// The player picks up an item from the ground. It keeps its enchant level.
pub(crate) fn pickup_ground_item(
    world: &mut World,
    client_id: u32,
    player_oid: i32,
    item_oid: i32,
) {
    // A sitting player cannot pick up anything. A click is refused earlier, but automatic
    // looting also comes here.
    if sit_stand::is_resting(world, player_oid) {
        send_action_failed(world, client_id);
        return;
    }
    let Some(g) = world
        .objects
        .get_component::<GroundItem>(&item_oid)
        .cloned()
    else {
        return;
    };
    let Some(pos) = maybe_position(world, item_oid) else {
        return;
    };
    let region = region_cell_of(world, item_oid).unwrap_or_else(|| region_of(pos.x, pos.y));
    // A cursed weapon curses whoever picks it up.
    if cursed_weapon::is_dropped_cursed(world, g.item_id) {
        cursed_weapon::try_pickup(
            world, client_id, player_oid, item_oid, region, g.item_id, pos,
        );
        return;
    }
    if let Some(refusal) = pickup_refusal(world, player_oid, &g) {
        send_action_failed(world, client_id);
        send_sm_bare_to_client(world, client_id, refusal);
        return;
    }
    // For a while only the owner, their party or their command channel can take the item.
    if is_reserved_for_others(world, &g, player_oid) {
        use crate::network::server_packets::SmParam;
        let sm = if g.item_id == crate::data::item_data::ADENA_ID {
            server_packets::system_message_with(
                sm_ids::YOU_HAVE_FAILED_TO_PICK_UP_S1_ADENA,
                &[SmParam::Long(g.count)],
            )
        } else if g.count > 1 {
            server_packets::system_message_with(
                sm_ids::YOU_HAVE_FAILED_TO_PICK_UP_S2_S1_S,
                &[SmParam::ItemName(g.item_id), SmParam::Long(g.count)],
            )
        } else {
            server_packets::system_message_with(
                sm_ids::YOU_HAVE_FAILED_TO_PICK_UP_S1,
                &[SmParam::ItemName(g.item_id)],
            )
        };
        send_action_failed(world, client_id);
        send_to_client(world, client_id, sm);
        return;
    }
    broadcast::broadcast_near_region(
        world,
        region,
        &server_packets::get_item(player_oid, item_oid, pos.x, pos.y, pos.z),
    );
    despawn_ground_item(world, item_oid, region);
    crate::game_loop::siege::cancel_mercenary_posting(world, item_oid);
    if is_herb(world, g.item_id) {
        items::use_herb(world, player_oid, g.item_id);
        return;
    }
    let looter = match command_channel::party_id_of(world, player_oid) {
        Some(party_id) => party::looter_of_ground_item(world, party_id, player_oid, &g),
        None => Some(player_oid),
    };
    if let Some(looter) = looter
        && let Some(looter_client) = client_for_player(world, looter)
    {
        inventory::give_item_with_earned_message_enchanted(
            world,
            looter_client,
            looter,
            g.item_id,
            g.count,
            g.enchant,
        );
    }
    quests::notify_item_pickup(world, client_id, player_oid, g.item_id);
}

/// Why the player cannot carry the item now. If the party decides who gets it, a full bag
/// of the finder does not matter (aCis).
fn pickup_refusal(world: &World, player_oid: i32, item: &GroundItem) -> Option<i16> {
    let is_kept_by_finder = command_channel::party_id_of(world, player_oid)
        .and_then(|party_id| world.parties.get(&party_id))
        .is_none_or(|party| !party.distribution.is_random() && !party.distribution.is_by_turn());
    let slots = weight::slots_needed(world, player_oid, item.item_id, item.count);
    if is_kept_by_finder
        && !is_herb(world, item.item_id)
        && !weight::validate_capacity(world, player_oid, slots)
    {
        return Some(sm_ids::YOUR_INVENTORY_IS_FULL);
    }
    let item_weight = world
        .data
        .item_data
        .get(item.item_id)
        .map_or(0, |template| i64::from(template.weight));
    if !weight::validate_weight(world, player_oid, item_weight * item.count) {
        return Some(sm_ids::YOU_HAVE_EXCEEDED_THE_WEIGHT_LIMIT);
    }
    if crate::game_loop::commerce::trade::is_trading(world, player_oid) {
        return Some(sm_ids::YOU_CANNOT_PICK_UP_OR_USE_ITEMS_WHILE_TRADING);
    }
    None
}

/// `RequestDropItem`: drops an item at the place the client asks for. This must be within
/// 150 units of the player and 50 in height. If a wall or a closed door is in between, the
/// item falls in front of it.
pub(crate) fn handle_request_drop_item(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::items::RequestDropItem::read(body) else {
        return;
    };
    let Some(player_oid) = world.player_oid(client_id) else {
        return;
    };
    if crate::game_loop::commerce::trade::is_trading(world, player_oid) {
        crate::game_loop::helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::YOU_CANNOT_DISCARD_OR_DESTROY_AN_ITEM_WHILE_TRADING_AT_A_PRIVATE_STORE,
            &[],
        );
        return;
    }
    // `(player == null) || player.isDead()`.
    if is_dead(world, player_oid) {
        return;
    }
    // A negative count is a forged request.
    if pkt.count < 0 {
        punishment::illegal_action(
            world,
            player_oid,
            &format!(
                "[RequestDropItem] count < 0! player {player_oid} tried to drop item oid {}",
                pkt.object_id
            ),
        );
        return;
    }
    if pkt.count == 0 {
        return;
    }
    let Some(item) = world
        .objects
        .get_component::<Inventory>(&player_oid)
        .and_then(|inv| inv.by_object_id(pkt.object_id))
        .copied()
    else {
        return;
    };
    let Some(player_pos) = maybe_position(world, player_oid) else {
        return;
    };
    if let Err(refusal) = check_drop(world, player_oid, &item, &pkt, &player_pos) {
        match refusal {
            DropRefusal::Silent => {}
            DropRefusal::Message(message_id) => {
                send_sm_bare_to_client(world, client_id, message_id);
            }
            DropRefusal::Text(text) => items::send_item_message(world, client_id, &text),
        }
        return;
    }

    items::unequip_if_worn(world, client_id, player_oid, pkt.object_id);
    let Some(change) =
        inventory::remove_inventory_item_change(world, player_oid, pkt.object_id, pkt.count)
    else {
        return;
    };
    inventory::send_inventory_update(world, player_oid, vec![change]);
    // The item stops in front of a wall or a closed door.
    let (x, y, z) = world.geo.get_valid_location(
        player_pos.x,
        player_pos.y,
        player_pos.z,
        pkt.x,
        pkt.y,
        pkt.z,
    );
    spawn_ground_item(
        world,
        item.item_id,
        pkt.count,
        item.enchant_level,
        x,
        y,
        z,
        player_oid,
        DropSource::Player,
    );
}

/// Why an item cannot be dropped, and what the player is told.
enum DropRefusal {
    Silent,
    Message(i16),
    Text(String),
}

fn check_drop(
    world: &World,
    player_oid: i32,
    item: &ItemInstance,
    pkt: &cp::items::RequestDropItem,
    player_pos: &Position,
) -> Result<(), DropRefusal> {
    check_item_can_be_dropped(world, player_oid, item, pkt.count, player_pos)?;
    check_player_is_free_to_drop(world, player_oid)?;

    // Some quest items are only marked by their type. Here `GMTradeRestrictedItems` does
    // not matter for game masters.
    let has_quest_type = world
        .data
        .item_data
        .get(item.item_id)
        .is_some_and(|t| t.type2 == TYPE2_QUEST);
    if has_quest_type && !can_drop_all_items(world, player_oid) {
        return Err(DropRefusal::Message(
            sm_ids::THAT_ITEM_CANNOT_BE_DISCARDED_OR_EXCHANGED,
        ));
    }

    let dx = (pkt.x - player_pos.x) as i64;
    let dy = (pkt.y - player_pos.y) as i64;
    if dx * dx + dy * dy > DROP_RADIUS * DROP_RADIUS
        || (pkt.z - player_pos.z).abs() > DROP_MAX_Z_DIFF
    {
        return Err(DropRefusal::Message(
            sm_ids::THAT_IS_TOO_FAR_FROM_YOU_TO_DISCARD,
        ));
    }
    check_not_casting(world, player_oid)
}

fn check_item_can_be_dropped(
    world: &World,
    player_oid: i32,
    item: &ItemInstance,
    count: i64,
    player_pos: &Position,
) -> Result<(), DropRefusal> {
    let cannot_discard = DropRefusal::Message(if item.is_augmented() {
        sm_ids::THE_AUGMENTED_ITEM_CANNOT_BE_DISCARDED
    } else {
        sm_ids::THAT_ITEM_CANNOT_BE_DISCARDED
    });
    // Game masters may drop everything. For quest items and items that cannot be dropped,
    // `GMTradeRestrictedItems` must be on as well.
    let can_drop_all = can_drop_all_items(world, player_oid);
    let can_drop_bound_items = world.cfg.general.gm_trade_restricted_items && can_drop_all;
    if !world.cfg.general.allow_discard_item && !can_drop_all {
        return Err(cannot_discard);
    }

    let template = world.data.item_data.get(item.item_id);
    let is_dropable =
        template.is_some_and(|t| t.is_dropable()) && items::augment_trade_allowed(world, item);
    let (x, y, z) = (player_pos.x, player_pos.y, player_pos.z);
    if (!is_dropable && !can_drop_bound_items)
        || is_collar_of_loaded_pet(world, player_oid, item.item_id)
        || items::is_in_use(world, player_oid, item.object_id)
        || count > item.count
        || world.data.zone_data.no_item_drop_at(x, y, z)
    {
        return Err(cannot_discard);
    }

    let is_quest_item = template.is_some_and(|t| t.is_quest_item);
    let is_stackable = template.is_some_and(|t| t.is_stackable);
    if (is_quest_item && !can_drop_bound_items) || (!is_stackable && count > 1) {
        return Err(DropRefusal::Silent);
    }
    Ok(())
}

fn can_drop_all_items(world: &World, player_oid: i32) -> bool {
    player(world, player_oid)
        .is_some_and(|p| p.can_override_cond(crate::game_loop::admin::DROP_ALL_ITEMS_ORDINAL))
}

/// A collar cannot be dropped while its pet carries items, because nobody could reach them
/// any more.
fn is_collar_of_loaded_pet(world: &World, player_oid: i32, item_id: i32) -> bool {
    world.data.pet_data.is_pet_collar(item_id)
        && world
            .objects
            .get_component::<crate::model::inventory::PetInventory>(&player_oid)
            .is_some_and(|inv| !inv.0.items().is_empty())
}

/// Nobody can drop items in jail, with an open store, while fishing or while flying.
fn check_player_is_free_to_drop(world: &World, player_oid: i32) -> Result<(), DropRefusal> {
    let player = player(world, player_oid);
    // `Config.JAIL_DISABLE_TRANSACTION && player.isJailed()`.
    if world.cfg.general.jail_disable_transaction && player.is_some_and(|p| p.jailed) {
        return Err(DropRefusal::Text(
            "You cannot drop items in Jail.".to_string(),
        ));
    }
    if player.is_some_and(|p| p.is_flying()) {
        return Err(DropRefusal::Silent);
    }
    if is_too_busy_to_discard(world, player_oid) {
        return Err(discard_refusal_message(world, player_oid)
            .map_or(DropRefusal::Silent, DropRefusal::Message));
    }
    Ok(())
}

/// Whether the player has an open store, is fishing, is dead, or is stunned or in fear. They
/// can neither drop nor destroy anything then.
pub(super) fn is_too_busy_to_discard(world: &World, player_oid: i32) -> bool {
    discard_refusal_message(world, player_oid).is_some()
        || is_dead(world, player_oid)
        || abnormal::is_blocked_from_actions(world, player_oid)
        || abnormal::is_control_blocked(world, player_oid)
}

/// The message for a player with an open store or a fishing rod in the water. The other
/// refusals are silent.
pub(super) fn discard_refusal_message(world: &World, player_oid: i32) -> Option<i16> {
    // The item may be for sale in the store.
    if player(world, player_oid).is_some_and(|p| p.store_type != 0) {
        return Some(sm_ids::WHILE_OPERATING_A_PRIVATE_STORE_OR_WORKSHOP_YOU_CANNOT_DISCARD_DESTROY_OR_TRADE_AN_ITEM);
    }
    crate::game_loop::activities::fishing::is_fishing(world, player_oid)
        .then_some(sm_ids::YOU_CANNOT_DO_THAT_WHILE_FISHING_2)
}

/// Nothing can be dropped during a cast. This prevents cheating.
fn check_not_casting(world: &World, player_oid: i32) -> Result<(), DropRefusal> {
    use crate::model::components::{combat::Casting, skills::SkillBook};
    let Some(casting) = world.objects.get_component::<Casting>(&player_oid) else {
        return Ok(());
    };
    let skill_id = casting.0.skill_id;
    let knows_skill = world
        .objects
        .get_component::<SkillBook>(&player_oid)
        .is_some_and(|book| book.0.contains_key(&skill_id));
    if !knows_skill {
        return Ok(());
    }
    // Some skills have no name in the data.
    Err(DropRefusal::Text(
        match world.data.skill_data.name(skill_id) {
            Some(name) => format!("You cannot drop an item while casting {name}."),
            None => "You cannot drop an item while casting.".to_string(),
        },
    ))
}

/// Puts the saved items back on the ground at boot. The time an item was already lying
/// there counts, so one that lay for 500 of 600 seconds disappears after 100 more. Items
/// that no longer exist in the data are dropped.
pub(crate) fn restore_from_db(world: &mut World, rows: &[crate::db::GroundItemRow]) -> usize {
    let now = commons::util::now_millis();
    let mut restored = 0;
    for row in rows {
        if world.data.item_data.get(row.item_id).is_none() {
            continue;
        }
        let region = region_of(row.x, row.y);
        world
            .ground_item_regions
            .entry(region)
            .or_default()
            .push(row.object_id);
        world.objects.spawn(
            row.object_id,
            (
                GroundItem {
                    object_id: row.object_id,
                    item_id: row.item_id,
                    count: row.count,
                    enchant: row.enchant_level,
                    // After a restart everyone can pick up the item.
                    owner_id: 0,
                    owner_until_tick: 0,
                    only_for_owners_party: false,
                    drop_time_ms: row.drop_time_ms,
                },
                Position {
                    x: row.x,
                    y: row.y,
                    z: row.z,
                    heading: 0,
                },
                RegionCell(region),
            ),
        );
        // -1 marks an item that never disappears.
        if row.drop_time_ms >= 0
            && let Some(delay_secs) = auto_destroy_delay(world, row.item_id, DropSource::Npc)
        {
            let elapsed_ms = (now - row.drop_time_ms).max(0);
            let remaining_ms = (delay_secs as i64 * 1000 - elapsed_ms).max(0);
            world.scheduler.schedule(
                world.tick + crate::scheduler::ms_to_ticks(remaining_ms),
                ScheduledTask::GroundItemDecay {
                    item_object_id: row.object_id,
                },
            );
        }
        restored += 1;
    }
    restored
}

/// Saves all items on the ground, if `SaveDroppedItem` is on.
pub(crate) fn store_all(world: &mut World) {
    if !world.cfg.general.save_dropped_item {
        return;
    }
    let mut items: Vec<crate::db::GroundItemRow> = Vec::new();
    world
        .objects
        .for_each_mut::<(&GroundItem, &Position)>(|(g, pos)| {
            items.push(crate::db::GroundItemRow {
                object_id: g.object_id,
                item_id: g.item_id,
                count: g.count,
                enchant_level: g.enchant,
                x: pos.x,
                y: pos.y,
                z: pos.z,
                drop_time_ms: g.drop_time_ms,
                equipable: false,
            });
        });
    // Cursed weapons are saved in their own table.
    items.retain(|row| !super::cursed_weapon::is_cursed_item(world, row.item_id));
    // The postings have their own table and put their tickets down again.
    items.retain(|row| !crate::game_loop::siege::is_posted_ticket(world, row.object_id));
    for row in &mut items {
        row.equipable = world
            .data
            .item_data
            .get(row.item_id)
            .is_some_and(|t| t.is_equipable());
    }
    let _ = world
        .db
        .send(crate::db::DbCommand::StoreGroundItems { items });
}
