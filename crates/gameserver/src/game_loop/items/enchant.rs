//! Enchant scroll flow: CT_0 `EnchantScrolls` item handler +
//! `RequestEnchantItem`, built on [`EnchantData`](crate::data::enchant_data::EnchantData).
//!
//! Sequence: double-click a scroll → [`open`] records the scroll
//! ([`EnchantRequest`], CT_0 `setActiveEnchantItemId`) and sends
//! `ChooseInventoryItem` → the client picks the target and sends
//! `RequestEnchantItem` ([`handle_enchant`]), which destroys the scroll, rolls,
//! and applies the outcome: `+1` on success; on failure the level is kept
//! (safe scroll), reset to 0 (blessed) or the item is destroyed and partly
//! crystallized.
//!
//! Interlude has no support items, no random success step and no enchant
//! window packets; the client sends only the target.
//!
//! The +6 armour-set skills follow from the equip refresh
//! (`game_loop::armor_sets`). CT_0's `enchant4_skill` is not modelled: no CT_0
//! item sets it.

use commons::network::PacketReader;

use crate::data::item_data::kinds::EtcItemType;
use crate::data::item_data::template::ItemTemplate;
use crate::game_loop::character::inventory;
use crate::model::components::commerce::EnchantRequest;
use crate::model::inventory::Inventory;
use crate::network::server_packets::{self as sp, SmParam, enchant_result, sm_ids};
use crate::world::World;

use crate::game_loop::helpers::{player_of, send_sm_bare_to_client, send_sm_to_client, send_to_client as send};
use crate::game_loop::items::{finish_equip_change, unequip_if_worn};
use crate::game_loop::moderation::punishment;

/// CT_0 `CommonSkill.FIREWORK`: the effect shown on an announced enchant.
const FIREWORK_SKILL: (i32, i32) = (2024, 1);

/// Facts about an inventory item the enchant flow needs (item id + current
/// enchant), or `None` if the object id isn't in the player's inventory.
fn item_facts(world: &World, player: i32, object_id: i32) -> Option<(i32, i32)> {
    world
        .objects
        .get_component::<Inventory>(&player)
        .and_then(|inv| inv.by_object_id(object_id))
        .map(|it| (it.item_id, it.enchant_level))
}

/// `getActiveEnchantItemId() != ID_NONE`: the player has picked a scroll that
/// is still in the bag. CT_0 clears the id when the scroll leaves the
/// inventory (`PlayerInventory.removeItem`); here a request whose scroll is
/// gone simply does not count.
pub(crate) fn has_active_enchant(world: &World, player: i32) -> bool {
    world
        .objects
        .get_component::<EnchantRequest>(&player)
        .is_some_and(|q| item_facts(world, player, q.scroll_oid).is_some())
}

/// The cancel CT_0 runs where an active enchant blocks a transfer
/// (`RequestGiveItemToPet`, `RequestGetItemFromPet`, the warehouse and freight
/// packets): `YOU_HAVE_CANCELLED_THE_ENCHANTING_PROCESS` + `EnchantResult(0)`,
/// and the request is dropped. Returns whether it fired.
pub(crate) fn cancel_active_enchant(world: &mut World, client_id: u32, player: i32) -> bool {
    if !has_active_enchant(world, player) {
        return false;
    }
    world.objects.remove_component::<EnchantRequest>(&player);
    send_sm_bare_to_client(world, client_id, sm_ids::YOU_HAVE_CANCELLED_THE_ENCHANTING_PROCESS);
    send(world, client_id, enchant_result(0));
    true
}

/// `EnchantScrolls.onItemUse`: pick the scroll and send `ChooseInventoryItem`.
/// A second scroll simply replaces the first (CT_0's `isEnchanting()` guard is
/// never true: nothing sets it). Called from `items::use_etc_item`.
pub(crate) fn open(world: &mut World, client_id: u32, player: i32, scroll_object_id: i32) {
    let Some((scroll_item_id, _)) = item_facts(world, player, scroll_object_id) else {
        return;
    };
    if world
        .objects
        .get_component::<crate::model::Player>(&player)
        .is_some_and(|p| p.is_mounted())
    {
        send_sm_bare_to_client(world, client_id, sm_ids::INAPPROPRIATE_ENCHANT_CONDITIONS);
        return;
    }
    if world
        .objects
        .has_component::<crate::model::components::combat::Casting>(&player)
    {
        return;
    }
    world.objects.add_components(
        &player,
        EnchantRequest {
            scroll_oid: scroll_object_id,
        },
    );
    send(world, client_id, sp::choose_inventory_item(scroll_item_id));
    send_sm_bare_to_client(world, client_id, sm_ids::SELECT_ITEM_TO_ENCHANT);
}

/// `Player.isProcessingTransaction() || isInStoreMode()`: a pending request,
/// an open trade or a private store.
fn is_trading(world: &World, player: i32) -> bool {
    use crate::model::components::commerce::{PendingTrade, Trade};
    use crate::model::components::social::PendingRequest;
    world.objects.has_component::<PendingRequest>(&player)
        || world.objects.has_component::<PendingTrade>(&player)
        || world.objects.has_component::<Trade>(&player)
        || world
            .objects
            .get_component::<crate::model::Player>(&player)
            .is_some_and(|p| p.store_type != 0)
}

/// `RequestEnchantItem`: consume the scroll, roll, and apply the result.
pub(crate) fn handle_enchant(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(player) = player_of(world, client_id) else {
        return;
    };
    // CT_0 reads only the target (`_supportId` is commented out upstream).
    let Some(item_oid) = PacketReader::new(body).read_i32() else {
        return;
    };
    if item_oid == 0 {
        return;
    }
    // Every refusal below drops the request, sends `EnchantResult(0)` and one
    // system message.
    let refuse = |world: &mut World, message: i16| {
        world.objects.remove_component::<EnchantRequest>(&player);
        send(world, client_id, enchant_result(0));
        send_sm_bare_to_client(world, client_id, message);
    };
    if is_trading(world, player) {
        refuse(
            world,
            sm_ids::YOU_CANNOT_ENCHANT_WHILE_OPERATING_A_PRIVATE_STORE_OR_PRIVATE_WORKSHOP,
        );
        return;
    }

    let scroll_oid = world
        .objects
        .get_component::<EnchantRequest>(&player)
        .map(|q| q.scroll_oid);
    let (Some((scroll_item_id, _)), Some((item_id, current))) = (
        scroll_oid.and_then(|oid| item_facts(world, player, oid)),
        item_facts(world, player, item_oid),
    ) else {
        refuse(world, sm_ids::YOU_HAVE_CANCELLED_THE_ENCHANTING_PROCESS);
        return;
    };
    let scroll_oid = scroll_oid.unwrap_or_default();
    // CT_0 returns here without touching the request.
    let Some(scroll) = world.data.enchant.scroll(scroll_item_id).cloned() else {
        return;
    };
    let (Some(scroll_tpl), Some(target_tpl)) = (
        world.data.item_data.get(scroll_item_id).cloned(),
        world.data.item_data.get(item_id).cloned(),
    ) else {
        return;
    };
    let etc = scroll_tpl.etc_item_type;
    let blacklisted = world
        .cfg
        .character
        .enchant_black_list
        .binary_search(&item_id)
        .is_ok();

    // "First validation check, also over enchant check."
    if !world
        .data
        .enchant
        .is_valid(&scroll, etc.is_enchant_weapon(), &target_tpl, current, blacklisted)
        || (world.cfg.character.disable_over_enchanting && current == scroll.max_enchant)
    {
        refuse(world, sm_ids::INAPPROPRIATE_ENCHANT_CONDITIONS);
        return;
    }

    // The scroll is destroyed before the roll; if it cannot be, the client
    // pressed Enchant without it: punish.
    if inventory::remove_inventory_item_change(world, player, scroll_oid, 1).is_none() {
        refuse(world, sm_ids::INCORRECT_ITEM_COUNT_2);
        punishment::illegal_action(
            world,
            player,
            &format!("Player {player} tried to enchant with a scroll he doesn't have"),
        );
        return;
    }

    // `calculateSuccess`: `getChance` (the group chance, no bonus) is both the
    // error sentinel and, on a success, the guard on the level step.
    let chance = world.data.enchant.chance(&scroll, &target_tpl, current);
    if chance == -1.0 {
        refuse(world, sm_ids::INAPPROPRIATE_ENCHANT_CONDITIONS);
        inventory::send_inventory_item_list(world, player);
        return;
    }
    let final_chance = (chance + scroll.bonus_rate).min(100.0);
    let success = world.roll_f64() * 100.0 < final_chance;

    // Java `RequestEnchantItem` `LOG_ITEM_ENCHANTS`, recorded once at the
    // decision rather than in each of Java's outcome branches.
    if world.cfg.general.log_item_enchants {
        let char_name = world
            .objects
            .get_component::<crate::model::Player>(&player)
            .map(|p| p.name.clone());
        commons::audit::record(
            commons::audit::Category::Enchant,
            serde_json::json!({
                "kind": "item",
                "result": if success { "success" } else { "fail" },
                "char_name": char_name,
                "oid": player,
                "item_oid": item_oid,
                "enchant_from": current,
                "chance": final_chance,
                "scroll_id": scroll.id,
            }),
        );
    }

    if success {
        apply_success(world, client_id, player, item_oid, &target_tpl, current, chance);
    } else {
        apply_failure(world, client_id, player, item_oid, current, etc, &target_tpl);
    }

    // CT_0 ends every enchant with `setActiveEnchantItemId(ID_NONE)`: the next
    // scroll must be used again (CT_0 scrolls don't stack, this one is gone).
    world.objects.remove_component::<EnchantRequest>(&player);
    inventory::send_inventory_item_list(world, player);
    crate::game_loop::character::player_info::broadcast_user_info(world, player);
}

/// The SUCCESS arm: the success message, `+1` (only when the group chance
/// itself is above 0), the announce at +7 / +15 weapons and +6 armour, and the
/// equip refresh for a worn item.
fn apply_success(
    world: &mut World,
    client_id: u32,
    player: i32,
    item_oid: i32,
    target_tpl: &ItemTemplate,
    current: i32,
    chance: f64,
) {
    let item_id = target_tpl.item_id;
    if current == 0 {
        send_sm_to_client(
            world,
            client_id,
            sm_ids::YOUR_S1_HAS_BEEN_SUCCESSFULLY_ENCHANTED,
            &[SmParam::ItemName(item_id)],
        );
    } else {
        send_sm_to_client(
            world,
            client_id,
            sm_ids::YOUR_S1_S2_HAS_BEEN_SUCCESSFULLY_ENCHANTED,
            &[SmParam::Int(current), SmParam::ItemName(item_id)],
        );
    }
    let new_level = if chance > 0.0 { current + 1 } else { current };
    if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player) {
        inv.set_item_enchant(item_oid, new_level);
    }
    send(world, client_id, enchant_result(new_level));

    announce(world, player, target_tpl, new_level);

    // A worn item's enchant glow and stat bonus must refresh (and a completed
    // +6 set gains its skill).
    if world
        .objects
        .get_component::<Inventory>(&player)
        .is_some_and(|inv| inv.paperdoll_slot_of(item_oid).is_some())
    {
        finish_equip_change(world, client_id, player, &[item_oid]);
    }
}

/// CT_0's hard-coded announce: an armour piece reaching +6, or a weapon
/// reaching +7 or +15, is told to the players around (not to the enchanter:
/// `Player.broadcastMessage` walks the visible players) and shown with the
/// firework to everyone, the enchanter included.
fn announce(world: &World, player: i32, target_tpl: &ItemTemplate, level: i32) {
    let is_armor = target_tpl.kind == crate::data::item_data::kinds::ItemKind::Armor;
    let (min_announce, max_announce) = if is_armor { (6, 0) } else { (7, 15) };
    if level != min_announce && level != max_announce {
        return;
    }
    let (Some(p), Some(pos)) = (
        world.objects.get_component::<crate::model::Player>(&player),
        world
            .objects
            .get_component::<crate::model::components::space::Position>(&player),
    ) else {
        return;
    };
    let text = format!(
        "{} has successfully enchanted a +{level} {}.",
        p.name, target_tpl.name
    );
    crate::game_loop::net::broadcast::broadcast_to_others(
        world,
        player,
        &sp::system_message_with(sm_ids::S1_2, &[SmParam::Text(text)]),
    );
    if let Some(skill) = world.data.skill_data.get(FIREWORK_SKILL.0, FIREWORK_SKILL.1) {
        let packet = sp::magic_skill_use(
            p,
            pos,
            (player, pos.x, pos.y, pos.z),
            skill.id,
            skill.level,
            skill.hit_time,
            skill.reuse_delay,
        );
        crate::game_loop::net::broadcast::broadcast_including_self(world, player, &packet);
    }
}

/// The FAILURE arm: a safe scroll keeps the level; otherwise a worn item is
/// taken off, then a blessed scroll resets it to 0 and a plain one destroys it
/// and pays out part of its crystals.
fn apply_failure(
    world: &mut World,
    client_id: u32,
    player: i32,
    item_oid: i32,
    current: i32,
    etc: EtcItemType,
    target_tpl: &ItemTemplate,
) {
    let item_id = target_tpl.item_id;
    if etc.is_safe() {
        send(world, client_id, enchant_result(0));
        crate::game_loop::helpers::send_message(
            world,
            client_id,
            "Enchant failed. The enchant level for the corresponding item will be exactly retained.",
        );
        return;
    }

    if world
        .objects
        .get_component::<Inventory>(&player)
        .is_some_and(|inv| inv.paperdoll_slot_of(item_oid).is_some())
    {
        if current > 0 {
            send_sm_to_client(
                world,
                client_id,
                sm_ids::THE_EQUIPMENT_S1_S2_HAS_BEEN_REMOVED,
                &[SmParam::Int(current), SmParam::ItemName(item_id)],
            );
        } else {
            send_sm_to_client(
                world,
                client_id,
                sm_ids::S1_HAS_BEEN_DISARMED,
                &[SmParam::ItemName(item_id)],
            );
        }
        unequip_if_worn(world, client_id, player, item_oid);
    }

    if etc.is_blessed() {
        send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::FAILED_IN_BLESSED_ENCHANT_THE_ENCHANT_VALUE_OF_THE_ITEM_BECAME_0,
        );
        if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player) {
            inv.set_item_enchant(item_oid, 0);
        }
        send(world, client_id, enchant_result(0));
        return;
    }

    if current > 0 {
        send_sm_to_client(
            world,
            client_id,
            sm_ids::THE_ENCHANTMENT_HAS_FAILED_YOUR_S1_S2_HAS_BEEN_CRYSTALLIZED,
            &[SmParam::Int(current), SmParam::ItemName(item_id)],
        );
    } else {
        send_sm_to_client(
            world,
            client_id,
            sm_ids::THE_ENCHANTMENT_HAS_FAILED_YOUR_S1_HAS_BEEN_CRYSTALLIZED,
            &[SmParam::ItemName(item_id)],
        );
    }
    let destroyed = world
        .objects
        .get_component_mut::<Inventory>(&player)
        .and_then(|inv| inv.remove_by_object_id(item_oid, 1))
        .is_some();
    if !destroyed {
        punishment::illegal_action(
            world,
            player,
            &format!("Unable to delete item on enchant failure from player {player}, possible cheater !"),
        );
        send(world, client_id, enchant_result(0));
        return;
    }
    if let Some(crystal_id) = target_tpl.crystal_type.crystal_item_id()
        && target_tpl.is_crystallizable()
    {
        let count = (target_tpl.crystal_count_at(current) - (target_tpl.crystal_count + 1) / 2).max(1);
        if let Some(new_oid) = world.alloc_object_id()
            && let Some(inv) = world.objects.get_component_mut::<Inventory>(&player)
        {
            inv.add_item(&world.data.item_data, new_oid, crystal_id, i64::from(count));
        }
        send_sm_to_client(
            world,
            client_id,
            sm_ids::YOU_HAVE_EARNED_S2_S1_S,
            &[SmParam::ItemName(crystal_id), SmParam::Int(count)],
        );
    }
    send(world, client_id, enchant_result(0));
}

// ---------------------------------------------------------------------------
// Over-enchant protection (`Character.ini`'s `OverEnchantProtection` /
// `OverEnchantPunishment`)
// ---------------------------------------------------------------------------

/// `EnterWorld`'s over-enchant sweep: destroy every equipable item enchanted
/// past its category's ceiling, then punish the owner once if anything went.
///
/// Java runs the same sweep from `UseItem` as well; the port hooks only the
/// login path, because the only way an item's enchant level changes in between
/// is this module — which cannot exceed the ceiling it just checked. An item
/// that arrives over the line got there out-of-band (a restored row, a GM
/// `//enchant`), and login is where that shows up.
///
/// GMs are exempt (`&& !player.isGM()`), which is what makes `//enchant`
/// testable at all.
pub(crate) fn over_enchant_sweep(world: &mut World, player: i32) {
    if !world.cfg.character.over_enchant_protection {
        return;
    }
    if world
        .objects
        .get_component::<crate::model::Player>(&player)
        .is_some_and(|p| p.is_gm(&world.data))
    {
        return;
    }
    // Collect first: the destroy path takes `&mut world`. Keyed on the
    // **object id**, because the rule is about one over-enchanted instance —
    // destroying by item id would also take a plain duplicate of the same id,
    // which is why Java passes the `Item` rather than its template id.
    let offenders: Vec<(i32, i32, i32, i32, i64)> = {
        let Some(inv) = world.objects.get_component::<Inventory>(&player) else {
            return;
        };
        inv.items()
            .iter()
            .filter_map(|it| {
                let t = world.data.item_data.get(it.item_id)?;
                if !t.is_equipable() {
                    return None;
                }
                let ceiling = world.data.enchant.max_enchant_for_type2(t.type2)?;
                (it.enchant_level > ceiling).then_some((
                    it.object_id,
                    it.item_id,
                    it.enchant_level,
                    ceiling,
                    it.count,
                ))
            })
            .collect()
    };
    if offenders.is_empty() {
        return;
    }
    for (object_id, item_id, enchant, ceiling, count) in &offenders {
        tracing::info!(
            "Over-enchanted (+{enchant}) item {item_id} (ceiling {ceiling}) removed from player {player}"
        );
        crate::game_loop::items::destroy_item_by_object_id(world, player, *object_id, *count);
    }
    let punishment = world.cfg.character.over_enchant_punishment;
    if punishment != crate::model::punishment::IllegalActionPunishment::None {
        crate::game_loop::moderation::punishment::handle_illegal_player_action(
            world,
            player,
            "has over-enchanted items.",
            punishment,
        );
    }
}
