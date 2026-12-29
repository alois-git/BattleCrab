//! Player-to-player trade (Java `TradeList`): request → answer → each side adds
//! items and presses OK → when both confirm, the items swap. One active trade
//! per player; items stay in the owner's inventory until the swap.

use crate::game_loop::character::inventory;
use crate::game_loop::helpers::player_name_or_empty;
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::helpers::{player_of, send_to_player as send};
use crate::model::components::commerce::{PendingTrade, StoreItem, Trade};
use crate::model::inventory::{Inventory, ItemInstance};
use crate::network::client_packets as cp;
use crate::network::server_packets as sp;
use crate::world::World;
use commons::network::PacketReader;

/// CT_0 `TradeRequest` / `TradeDone`: `calculateDistance3D(partner) > 150`.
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

/// Whether a trade request is waiting for this player's answer. One left
/// unanswered for 15 seconds (Java `REQUEST_TIMEOUT`) no longer counts.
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
    if target == from
        || !world.objects.has_component::<crate::model::Player>(&target)
        || busy(world, target)
        || busy(world, from)
    {
        send_to_client(world, client_id, sp::action_failed());
        return;
    }
    if [from, target]
        .into_iter()
        .any(|oid| crate::game_loop::olympiad::in_match(world, oid))
    {
        crate::game_loop::helpers::send_message_to_player(
            world,
            from,
            "You cannot trade during Olympiad.",
        );
        return;
    }
    // `//tradeoff`: the partner refuses all trades (Java `getTradeRefusal`).
    if world
        .objects
        .get_component::<crate::model::Player>(&target)
        .is_some_and(|p| p.trade_refusal)
    {
        send(
            world,
            from,
            sp::system_message_with(
                sp::sm_ids::S1_2,
                &[sp::SmParam::Text(
                    "That person is in trade refusal mode.".to_string(),
                )],
            ),
        );
        return;
    }
    // Java `TradeRequest`: `BlockList.isBlocked(partner, player)`, right after
    // the trade-refusal check and before the 150-unit range test.
    if crate::game_loop::social::chat::block_list::is_blocked(world, target, from) {
        let partner_name = player_name_or_empty(world, target);
        send(
            world,
            from,
            sp::system_message_with(
                sp::sm_ids::S1_HAS_PLACED_YOU_ON_HIS_HER_IGNORE_LIST,
                &[sp::SmParam::Text(partner_name)],
            ),
        );
        return;
    }
    if !within_trade_range(world, from, target) {
        send(
            world,
            from,
            sp::system_message_with(sp::sm_ids::YOUR_TARGET_IS_OUT_OF_RANGE, &[]),
        );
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
        // CT_0: the requester learns of the refusal, a late "yes" included.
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

/// CT_0 `Player.onTradeStart`: `YOU_BEGIN_TRADING_WITH_S1` then the
/// `TradeStart` window (the viewer's tradeable items + the partner).
fn open_window(world: &World, viewer: i32, partner: i32) {
    // `TradeStart` reads `getAvailableItems(true, canOverrideCond(ITEM_CONDITIONS)
    // && GM_TRADE_RESTRICTED_ITEMS, false)`. Named for the override it reads,
    // because `handle_add_item` below has its own differently-shaped exemption
    // on the same config key and one shared name would hide that.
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
                // Java `TradeList.addItem` refuses untradable items, so the
                // window never lists them either — unless the viewer is exempt,
                // in which case Java lists them and `addItem` still decides.
                .filter(|(it, t)| {
                    lists_bound_items
                        || (!t.is_quest_item
                            && t.is_tradable()
                            && crate::game_loop::items::augment_trade_allowed(world, it))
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
    // CT_0 `AddTradeItem`: once either side has confirmed, the lists are frozen.
    if [me, partner].iter().any(|oid| {
        world
            .objects
            .get_component::<Trade>(oid)
            .is_some_and(|t| t.confirmed)
    }) {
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
    else {
        return;
    };
    let (item_id, held, enchant) = (held_item.item_id, held_item.count, held_item.enchant_level);
    // Java `TradeList.addItem`: `!(item.isTradeable() || (isGM() &&
    // GM_TRADE_RESTRICTED_ITEMS)) || item.isQuestItem()`.
    //
    // Two things this site does **not** share with the `TradeStart` list that
    // fills the window: it reads plain `isGM()` rather than an override, and
    // the exemption covers only the tradeable half — `isQuestItem()` sits
    // outside the parenthesis, so a quest item is refused even to an exempt
    // GM. Hence a separate name: the window may list an item this refuses.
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
    let add = pkt.count.min(held - already);
    if add <= 0 {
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
    // CT_0 `AddTradeItem`: `TradeOwnAdd` + `TradeUpdate` to the adder,
    // `TradeOtherAdd` to the partner.
    if let Some(t) = world.data.item_data.get(item_id) {
        let mut inst = held_item;
        inst.count = add;
        send(world, me, sp::trade_add(true, &inst, t));
        send(world, me, trade_update(world, me));
        send(world, partner, sp::trade_add(false, &inst, t));
    }
}

/// CT_0 `TradeUpdate(trade, player)`: every line `me` has offered so far,
/// against what their inventory still holds.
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

/// `TradeDone`: confirm (1) or cancel (0). Both confirms → the swap.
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
    // CT_0: neither side may confirm while an enchant scroll is picked.
    if crate::game_loop::items::enchant::has_active_enchant(world, me)
        || crate::game_loop::items::enchant::has_active_enchant(world, partner)
    {
        return;
    }
    if !within_trade_range(world, me, partner) {
        cancel(world, me, partner);
        return;
    }
    if let Some(t) = world.objects.get_component_mut::<Trade>(&me) {
        t.confirmed = true;
    }
    // CT_0 `TradeList.confirm` → `partner.onTradeConfirm(owner)`: the partner
    // is told; the confirmer gets nothing back.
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

/// Whether every item the player offered is still in the inventory as it was
/// offered: the full count, the same enchant level, and not worn.
///
/// C4 moves an offered item out of the inventory at once (`CTrade::AddItems`),
/// so there it cannot change. Here it stays with its owner until the swap, who
/// may have spent it since: adena paid to an NPC, for example.
fn still_holds_offered_items(world: &World, owner: i32) -> bool {
    let (Some(trade), Some(inventory)) = (
        world.objects.get_component::<Trade>(&owner),
        world.objects.get_component::<Inventory>(&owner),
    ) else {
        return false;
    };
    trade.items.iter().all(|offered| {
        inventory.paperdoll_slot_of(offered.object_id).is_none()
            && inventory
                .by_object_id(offered.object_id)
                .is_some_and(|held| {
                    held.item_id == offered.item_id
                        && held.count >= offered.count
                        && held.enchant_level == offered.enchant
                })
    })
}

/// CT_0 `Player.cancelActiveTrade` → `onTradeCancel(canceller)` on both
/// sides: `TradeDone(0)` and `S1_HAS_CANCELED_THE_TRADE` naming the canceller.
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

/// CT_0 `TradeList.doExchange`: swap both sides' offered items, unless either
/// side could not take what it receives (weight, slots, a stack past its cap),
/// then close the trade.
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
    // CT_0 `onTradeFinish(success)`: `TradeDone(1)` either way, and
    // `YOUR_TRADE_IS_SUCCESSFUL` only when the items moved.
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

/// The message `doExchange` refuses the swap with, checked in its order: the
/// weight on both sides, then the slots, then a stack overflowing.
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
