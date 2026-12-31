//! Trades between two players. Both add items and confirm, and then the items change hands.
//! Until then they stay with their owners.

use crate::game_loop::character::inventory;
use crate::game_loop::combat::pvp::is_invisible_gm;
use crate::game_loop::helpers::is_gm;
use crate::game_loop::helpers::player_name_or_empty;
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::helpers::{player_of, send_to_player as send};
use crate::game_loop::social::chat::block_list;
use crate::model::components::commerce::{PendingTrade, StoreItem, Trade};
use crate::model::components::social::PendingRequest;
use crate::model::inventory::{Inventory, ItemInstance};
use crate::network::client_packets as cp;
use crate::network::server_packets as sp;
use crate::world::World;
use commons::network::PacketReader;

const TRADE_RANGE: f64 = 150.0;

fn within_trade_range(world: &World, a: i32, b: i32) -> bool {
    crate::geo::distance::within_3d(world, a, b, TRADE_RANGE)
}

/// Whether the player has a trade window open. A request still waiting for its
/// answer does not count.
pub(crate) fn is_trading(world: &World, player: i32) -> bool {
    world.objects.has_component::<Trade>(&player)
}

/// C4 `User::TradeCancel`: closes the player's open trade on both sides.
pub(crate) fn cancel_open_trade(world: &mut World, player: i32) {
    let partner = world
        .objects
        .get_component::<Trade>(&player)
        .map(|t| t.partner);
    if let Some(partner) = partner {
        cancel(world, player, partner);
    }
}

fn busy(world: &World, oid: i32) -> bool {
    is_trading(world, oid)
        || world
            .objects
            .get_component::<crate::model::Player>(&oid)
            .map(|p| p.store_type)
            .unwrap_or(0)
            != 0
}

/// Whether a trade request waits for this player's answer. After 15 seconds it does not
/// count any more.
pub(crate) fn has_pending_trade(world: &World, player: i32) -> bool {
    world
        .objects
        .get_component::<PendingTrade>(&player)
        .is_some_and(|p| p.expires_at_tick > world.tick)
}

/// `TradeRequest`: ask the targeted player to trade.
pub(crate) fn handle_request(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(from) = player_of(world, client_id) else {
        return;
    };
    let Some(target) = PacketReader::new(body).read_i32() else {
        return;
    };
    if let Some(refusal) = request_refusal(world, from, target) {
        send(world, from, refusal);
        send_to_client(world, client_id, sp::action_failed());
        return;
    }
    let expires_at_tick = world.tick + crate::game_loop::party::REQUEST_TIMEOUT_TICKS;
    world.objects.add_components(
        &target,
        PendingTrade {
            from,
            expires_at_tick,
        },
    );
    send(world, target, sp::send_trade_request(from));
    send(
        world,
        from,
        sp::system_message_with(
            sp::sm_ids::YOU_HAVE_REQUESTED_A_TRADE_WITH_S1,
            &[sp::SmParam::PlayerName(player_name_or_empty(world, target))],
        ),
    );
}

/// The message if the player cannot ask the target for a trade, or `None` if they can. The
/// checks and their order are those of aCis (`TradeRequest`), except for the distance and
/// `//tradeoff`, which aCis does not have.
fn request_refusal(world: &World, from: i32, target: i32) -> Option<Vec<u8>> {
    use crate::game_loop::helpers::player;
    use sp::sm_ids;
    let message = |message_id: i16| Some(sp::system_message_with(message_id, &[]));
    let naming_target = |message_id: i16| {
        let name = sp::SmParam::Text(player_name_or_empty(world, target));
        Some(sp::system_message_with(message_id, &[name]))
    };
    let text = |text: &str| {
        let text = sp::SmParam::Text(text.to_string());
        Some(sp::system_message_with(sm_ids::S1_2, &[text]))
    };
    let is_either = |is_so: &dyn Fn(i32) -> bool| is_so(from) || is_so(target);
    let is_busy = |oid: i32| {
        is_trading(world, oid)
            || has_pending_trade(world, oid)
            || world.objects.has_component::<PendingRequest>(&oid)
    };

    let is_hidden = is_invisible_gm(world, target) && !is_gm(world, from);
    if target == from || player(world, target).is_none() || is_hidden {
        return message(sm_ids::THAT_IS_THE_INCORRECT_TARGET);
    }
    if is_either(&|oid| crate::game_loop::olympiad::in_match(world, oid)) {
        return text("You cannot trade during Olympiad.");
    }
    let has_karma = |oid: i32| player(world, oid).is_some_and(|p| p.karma > 0);
    if !world.cfg.character.alt_karma_player_can_trade && is_either(&has_karma) {
        return text("You cannot trade in a chaotic state.");
    }
    if is_either(&|oid| player(world, oid).is_some_and(|p| p.store_type != 0)) {
        return message(sm_ids::WHILE_OPERATING_A_PRIVATE_STORE_OR_WORKSHOP_YOU_CANNOT_DISCARD_DESTROY_OR_TRADE_AN_ITEM);
    }
    if crate::game_loop::activities::fishing::is_fishing(world, from) {
        return message(sm_ids::YOU_CANNOT_DO_THAT_WHILE_FISHING_3);
    }
    if is_busy(from) {
        return message(sm_ids::YOU_ARE_ALREADY_TRADING_WITH_SOMEONE);
    }
    if is_busy(target) {
        return naming_target(sm_ids::S1_IS_BUSY_PLEASE_TRY_AGAIN_LATER);
    }
    if player(world, target).is_some_and(|p| p.trade_refusal) {
        return text("That person is in trade refusal mode.");
    }
    if block_list::is_blocking_everyone(world, target) {
        return naming_target(sm_ids::S1_IS_BLOCKING_EVERYTHING);
    }
    if block_list::is_in_block_list(world, target, from) {
        return naming_target(sm_ids::S1_HAS_PLACED_YOU_ON_HIS_HER_IGNORE_LIST);
    }
    if !within_trade_range(world, from, target) {
        return message(sm_ids::YOUR_TARGET_IS_OUT_OF_RANGE);
    }
    None
}

/// `AnswerTradeRequest`: accept (1) or decline the pending request.
pub(crate) fn handle_answer(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(me) = player_of(world, client_id) else {
        return;
    };
    let response = PacketReader::new(body).read_i32().unwrap_or(0);
    let in_time = has_pending_trade(world, me);
    let requester = world
        .objects
        .get_component::<PendingTrade>(&me)
        .map(|p| p.from);
    world.objects.remove_component::<PendingTrade>(&me);
    let Some(requester) = requester else { return };
    if response != 1 || !in_time {
        // A late "yes" counts as a refusal.
        send(
            world,
            requester,
            sp::system_message_with(
                sp::sm_ids::S1_HAS_DENIED_YOUR_REQUEST_TO_TRADE,
                &[sp::SmParam::Text(player_name_or_empty(world, me))],
            ),
        );
        return;
    }
    if busy(world, me)
        || busy(world, requester)
        || !world
            .objects
            .has_component::<crate::model::Player>(&requester)
    {
        return;
    }
    // Open the trade on both sides.
    world.objects.add_components(
        &me,
        Trade {
            partner: requester,
            items: Vec::new(),
            confirmed: false,
        },
    );
    world.objects.add_components(
        &requester,
        Trade {
            partner: me,
            items: Vec::new(),
            confirmed: false,
        },
    );
    open_window(world, me, requester);
    open_window(world, requester, me);
}

/// Opens the trade window with the items this player can trade.
fn open_window(world: &World, viewer: i32, partner: i32) {
    // With `GMTradeRestrictedItems`, game masters also see items that cannot be traded.
    let lists_bound_items = world.cfg.general.gm_trade_restricted_items
        && world
            .objects
            .get_component::<crate::model::Player>(&viewer)
            .is_some_and(|p| p.can_override_cond(crate::game_loop::admin::ITEM_CONDITIONS_ORDINAL));
    let items: Vec<(
        ItemInstance,
        &crate::data::item_data::template::ItemTemplate,
    )> = world
        .objects
        .get_component::<Inventory>(&viewer)
        .map(|inv| {
            inv.unequipped_with_templates(&world.data.item_data)
                .filter(|(it, t)| {
                    lists_bound_items
                        || (!t.is_quest_item
                            && t.is_tradable()
                            && crate::game_loop::items::augment_trade_allowed(world, it)
                            && !crate::game_loop::items::is_in_use(world, viewer, it.object_id))
                })
                .map(|(it, t)| (*it, t))
                .collect()
        })
        .unwrap_or_default();
    send(
        world,
        viewer,
        sp::system_message_with(
            sp::sm_ids::YOU_BEGIN_TRADING_WITH_S1,
            &[sp::SmParam::PlayerName(player_name_or_empty(
                world, partner,
            ))],
        ),
    );
    send(world, viewer, sp::trade_start(partner, &items));
}

/// `AddTradeItem`: offer an item into the trade (refused once either side has
/// confirmed).
pub(crate) fn handle_add_item(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::commerce::AddTradeItem::read(body) else {
        return;
    };
    let Some(me) = player_of(world, client_id) else {
        return;
    };
    let Some(partner) = world.objects.get_component::<Trade>(&me).map(|t| t.partner) else {
        return;
    };
    let has_confirmed = |oid: i32| {
        let trade = world.objects.get_component::<Trade>(&oid);
        trade.is_some_and(|trade| trade.confirmed)
    };
    if has_confirmed(me) {
        let message_id = sp::sm_ids::ONCE_THE_TRADE_IS_CONFIRMED_THE_ITEM_CANNOT_BE_MOVED_AGAIN;
        send(world, me, sp::system_message_with(message_id, &[]));
        return;
    }
    if has_confirmed(partner) {
        send(
            world,
            me,
            sp::system_message_with(
                sp::sm_ids::YOU_MAY_NO_LONGER_ADJUST_ITEMS_IN_THE_TRADE_BECAUSE_THE_TRADE_HAS_BEEN_CONFIRMED,
                &[],
            ),
        );
        return;
    }
    // Validate the instance: in inventory, not equipped/quest, count in range,
    // and not the full amount already offered.
    let Some(held_item) = world
        .objects
        .get_component::<Inventory>(&me)
        .and_then(|inv| {
            (inv.paperdoll_slot_of(pkt.object_id).is_none())
                .then(|| inv.by_object_id(pkt.object_id).copied())
                .flatten()
        })
        .filter(|it| !crate::game_loop::items::is_in_use(world, me, it.object_id))
    else {
        let message_id = sp::sm_ids::NOTHING_HAPPENED;
        send(world, me, sp::system_message_with(message_id, &[]));
        return;
    };
    let (item_id, held, enchant) = (held_item.item_id, held_item.count, held_item.enchant_level);
    // Game masters may trade items that are not tradable if `GMTradeRestrictedItems` is on,
    // but never quest items. The window can therefore show an item that is refused here.
    let may_offer_untradeable =
        world.cfg.general.gm_trade_restricted_items && crate::game_loop::helpers::is_gm(world, me);
    let augment_ok = crate::game_loop::items::augment_trade_allowed(world, &held_item);
    if world.data.item_data.get(item_id).is_some_and(|t| {
        t.is_quest_item || ((!t.is_tradable() || !augment_ok) && !may_offer_untradeable)
    }) {
        crate::game_loop::helpers::send_sm_and_action_failed(
            world,
            client_id,
            sp::sm_ids::THIS_ITEM_CANNOT_BE_TRADED_OR_SOLD,
            &[],
        );
        return;
    }
    let already = world
        .objects
        .get_component::<Trade>(&me)
        .map(|t| {
            t.items
                .iter()
                .filter(|s| s.object_id == pkt.object_id)
                .map(|s| s.count)
                .sum::<i64>()
        })
        .unwrap_or(0);
    // An offer of more than the player holds adds nothing (aCis).
    let add = pkt.count;
    if add <= 0 || add > held - already {
        return;
    }
    if let Some(t) = world.objects.get_component_mut::<Trade>(&me) {
        match t.items.iter_mut().find(|s| s.object_id == pkt.object_id) {
            Some(s) => s.count += add,
            None => t.items.push(StoreItem {
                object_id: pkt.object_id,
                item_id,
                count: add,
                price: 0,
                enchant,
            }),
        }
    }
    if let Some(t) = world.data.item_data.get(item_id) {
        let mut inst = held_item;
        inst.count = add;
        send(world, me, sp::trade_add(true, &inst, t));
        send(world, me, trade_update(world, me));
        send(world, partner, sp::trade_add(false, &inst, t));
    }
}

/// What the player still has of the items offered so far.
fn trade_update(world: &World, me: i32) -> Vec<u8> {
    let inv = world.objects.get_component::<Inventory>(&me);
    let lines: Vec<sp::TradeUpdateLine> = world
        .objects
        .get_component::<Trade>(&me)
        .map(|t| {
            t.items
                .iter()
                .filter_map(|s| {
                    let template = world.data.item_data.get(s.item_id)?;
                    let held_item = inv.and_then(|i| i.by_object_id(s.object_id));
                    let mut item = held_item.copied().unwrap_or_else(|| {
                        ItemInstance::detached(s.object_id, s.item_id, s.count, s.enchant)
                    });
                    item.count = s.count;
                    Some(sp::TradeUpdateLine {
                        item,
                        template,
                        held: held_item.map_or(0, |it| it.count),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    sp::trade_update(&lines)
}

/// `TradeDone`: confirms (1) or cancels (0) the trade. When both have confirmed, the items
/// are exchanged.
pub(crate) fn handle_done(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(me) = player_of(world, client_id) else {
        return;
    };
    let response = PacketReader::new(body).read_i32().unwrap_or(0);
    let Some(partner) = world.objects.get_component::<Trade>(&me).map(|t| t.partner) else {
        return;
    };
    if response != 1 {
        cancel(world, me, partner);
        return;
    }
    // Neither may spend a scroll on an offered item.
    for trader in [me, partner] {
        if let Some(client_id) = crate::game_loop::helpers::client_for_player(world, trader) {
            crate::game_loop::items::enchant::cancel_active_enchant(world, client_id, trader);
        }
    }
    if !within_trade_range(world, me, partner) {
        cancel(world, me, partner);
        return;
    }
    if let Some(t) = world.objects.get_component_mut::<Trade>(&me) {
        t.confirmed = true;
    }
    // Only the other player is told.
    send(
        world,
        partner,
        sp::system_message_with(
            sp::sm_ids::S1_HAS_CONFIRMED_THE_TRADE,
            &[sp::SmParam::PlayerName(player_name_or_empty(world, me))],
        ),
    );
    send(world, partner, sp::trade_other_done());
    let both = world
        .objects
        .get_component::<Trade>(&me)
        .is_some_and(|t| t.confirmed)
        && world
            .objects
            .get_component::<Trade>(&partner)
            .is_some_and(|t| t.confirmed);
    if !both {
        return;
    }
    for (owner, other) in [(me, partner), (partner, me)] {
        if !still_holds_offered_items(world, owner) {
            cancel(world, owner, other);
            return;
        }
    }
    execute(world, me, partner);
}

/// Whether every offered item is still there as it was offered: the full count, the same
/// enchant level, and not worn. The items stay with their owner until the exchange, so the
/// owner may have used them in the meantime.
fn still_holds_offered_items(world: &World, owner: i32) -> bool {
    let (Some(trade), Some(inventory)) = (
        world.objects.get_component::<Trade>(&owner),
        world.objects.get_component::<Inventory>(&owner),
    ) else {
        return false;
    };
    trade.items.iter().all(|offered| {
        inventory.paperdoll_slot_of(offered.object_id).is_none()
            && !crate::game_loop::items::is_in_use(world, owner, offered.object_id)
            && inventory
                .by_object_id(offered.object_id)
                .is_some_and(|held| {
                    held.item_id == offered.item_id
                        && held.count >= offered.count
                        && held.enchant_level == offered.enchant
                })
    })
}

/// Cancels the trade and tells both who did it.
fn cancel(world: &mut World, me: i32, partner: i32) {
    let name = player_name_or_empty(world, me);
    for oid in [partner, me] {
        world.objects.remove_component::<Trade>(&oid);
        send(world, oid, sp::trade_done(false));
        send(
            world,
            oid,
            sp::system_message_with(
                sp::sm_ids::S1_HAS_CANCELED_THE_TRADE,
                &[sp::SmParam::PlayerName(name.clone())],
            ),
        );
    }
}

/// Exchanges the items and closes the trade. Nothing moves if one of the two cannot take
/// what they would get.
fn execute(world: &mut World, a: i32, b: i32) {
    let refusal = exchange_refusal(world, a, b);
    if let Some(message) = refusal {
        for oid in [b, a] {
            send(world, oid, sp::system_message_with(message, &[]));
        }
    } else {
        transfer_side(world, a, b);
        transfer_side(world, b, a);
    }
    // The window closes in any case, but the message only comes if the items moved.
    for oid in [a, b] {
        world.objects.remove_component::<Trade>(&oid);
        send(world, oid, sp::trade_done(true));
        if refusal.is_none() {
            send(
                world,
                oid,
                sp::system_message_with(sp::sm_ids::YOUR_TRADE_IS_SUCCESSFUL, &[]),
            );
        }
        inventory::send_inventory_item_list(world, oid);
    }
}

/// Why the exchange is refused, if it is: weight first, then slots, then a stack that would
/// become too large.
fn exchange_refusal(world: &World, a: i32, b: i32) -> Option<i16> {
    use crate::game_loop::stats::weight;
    let offered = |oid: i32| {
        world
            .objects
            .get_component::<Trade>(&oid)
            .map(|t| t.items.clone())
            .unwrap_or_default()
    };
    let (from_a, from_b) = (offered(a), offered(b));
    let sides = [(&from_b, a), (&from_a, b)];
    let weight_of = |lines: &[StoreItem]| -> i64 {
        lines
            .iter()
            .filter_map(|l| {
                world
                    .data
                    .item_data
                    .get(l.item_id)
                    .map(|t| l.count * i64::from(t.weight))
            })
            .sum()
    };
    if sides
        .iter()
        .any(|(lines, receiver)| !weight::validate_weight(world, *receiver, weight_of(lines)))
    {
        return Some(sp::sm_ids::YOU_HAVE_EXCEEDED_THE_WEIGHT_LIMIT);
    }
    if sides.iter().any(|(lines, receiver)| {
        let slots = lines
            .iter()
            .map(|l| weight::slots_needed(world, *receiver, l.item_id, l.count))
            .sum();
        !weight::validate_capacity(world, *receiver, slots)
    }) {
        return Some(sp::sm_ids::YOUR_INVENTORY_IS_FULL);
    }
    if sides.iter().any(|(lines, receiver)| {
        lines
            .iter()
            .any(|l| inventory::overflows_stack(world, *receiver, l.item_id, l.count))
    }) {
        return Some(sp::sm_ids::YOU_HAVE_EXCEEDED_THE_QUANTITY_THAT_CAN_BE_INPUTTED);
    }
    None
}

/// Move `from`'s offered items to `to`.
fn transfer_side(world: &mut World, from: i32, to: i32) {
    let offered = world
        .objects
        .get_component::<Trade>(&from)
        .map(|t| t.items.clone())
        .unwrap_or_default();
    for line in offered {
        inventory::transfer_item(world, from, to, line.object_id, line.count);
    }
}
