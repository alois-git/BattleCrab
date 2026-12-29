//! Enchanting an item with a scroll.
//!
//! The player uses a scroll ([`open`]), the client asks for the target and sends
//! `RequestEnchantItem` ([`handle_enchant`]). The scroll is used up in any case. A success
//! gives +1. After a failure a safe scroll keeps the level, a blessed scroll sets it to 0,
//! and with any other the item breaks into crystals.

use commons::network::PacketReader;

use crate::data::item_data::kinds::EtcItemType;
use crate::data::item_data::template::ItemTemplate;
use crate::game_loop::character::inventory;
use crate::model::components::commerce::EnchantRequest;
use crate::model::inventory::Inventory;
use crate::network::server_packets::{self as sp, SmParam, enchant_result, sm_ids};
use crate::world::World;

use crate::game_loop::helpers::{
    player_of, send_sm_bare_to_client, send_sm_to_client, send_to_client as send,
};
use crate::game_loop::items::{finish_equip_change, unequip_if_worn};
use crate::game_loop::moderation::punishment;

/// The firework shown for a high enchant.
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

/// Whether the player has chosen a scroll that is still in the bag.
pub(crate) fn has_active_enchant(world: &World, player: i32) -> bool {
    world
        .objects
        .get_component::<EnchantRequest>(&player)
        .is_some_and(|q| item_facts(world, player, q.scroll_oid).is_some())
}

/// Cancels the enchanting because the player tries to move items. Returns whether there was
/// something to cancel. The caller must then ignore the request.
pub(crate) fn cancel_active_enchant(world: &mut World, client_id: u32, player: i32) -> bool {
    if !has_active_enchant(world, player) {
        return false;
    }
    world.objects.remove_component::<EnchantRequest>(&player);
    send_sm_bare_to_client(
        world,
        client_id,
        sm_ids::YOU_HAVE_CANCELLED_THE_ENCHANTING_PROCESS,
    );
    send(world, client_id, enchant_result(0));
    true
}

/// The player uses a scroll: remembers it and lets the client ask for the target. A second
/// scroll replaces the first.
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

/// Whether the player trades, has an open request or a private store.
fn is_trading(world: &World, player: i32) -> bool {
    use crate::model::components::commerce::Trade;
    use crate::model::components::social::PendingRequest;
    world.objects.has_component::<PendingRequest>(&player)
        || crate::game_loop::commerce::trade::has_pending_trade(world, player)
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
    let Some(item_oid) = PacketReader::new(body).read_i32() else {
        return;
    };
    if item_oid == 0 {
        return;
    }
    // Refuses the request with a message. The player must use the scroll again.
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
    if !world.data.enchant.is_valid(
        &scroll,
        etc.is_enchant_weapon(),
        &target_tpl,
        current,
        blacklisted,
    ) || (world.cfg.character.disable_over_enchanting && current == scroll.max_enchant)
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

    // The chance is -1 if the item cannot be enchanted with this scroll.
    let chance = world.data.enchant.chance(&scroll, &target_tpl, current);
    if chance == -1.0 {
        refuse(world, sm_ids::INAPPROPRIATE_ENCHANT_CONDITIONS);
        inventory::send_inventory_item_list(world, player);
        return;
    }
    let final_chance = (chance + scroll.bonus_rate).min(100.0);
    let success = world.roll_f64() * 100.0 < final_chance;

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
        apply_success(
            world,
            client_id,
            player,
            item_oid,
            &target_tpl,
            current,
            chance,
        );
    } else {
        apply_failure(
            world,
            client_id,
            player,
            item_oid,
            current,
            etc,
            &target_tpl,
        );
    }

    // For the next try the player must use a scroll again.
    world.objects.remove_component::<EnchantRequest>(&player);
    inventory::send_inventory_item_list(world, player);
    crate::game_loop::character::player_info::broadcast_user_info(world, player);
}

/// The enchant worked: the item gets +1 if the chance was above 0, and high levels are
/// announced.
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

/// Tells the players nearby when an armor reaches +6 or a weapon +7 or +15, and shows a
/// firework.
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
    if let Some(skill) = world
        .data
        .skill_data
        .get(FIREWORK_SKILL.0, FIREWORK_SKILL.1)
    {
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

/// The enchant failed. A safe scroll keeps the level, a blessed one sets it to 0, and with
/// any other the item breaks into crystals.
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
            &format!(
                "Unable to delete item on enchant failure from player {player}, possible cheater !"
            ),
        );
        send(world, client_id, enchant_result(0));
        return;
    }
    if let Some(crystal_id) = target_tpl.crystal_type.crystal_item_id()
        && target_tpl.is_crystallizable()
    {
        let count =
            (target_tpl.crystal_count_at(current) - (target_tpl.crystal_count + 1) / 2).max(1);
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

/// If `OverEnchantProtection` is on, destroys every item that is enchanted above its limit
/// and punishes the player once. Runs at login, because enchanting itself cannot pass the
/// limit. Game masters are left alone.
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
    // The object id is needed here. With the item id a normal item of the same kind would
    // be destroyed too.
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
