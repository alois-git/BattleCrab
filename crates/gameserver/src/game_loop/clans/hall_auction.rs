//! Clan hall auctions.
//!
//! Every bid is paid when it is made and held until the auction ends. Then the
//! highest bidder gets the hall and the others get 90 % back. The same 10 % is
//! lost when a clan cancels its bid.
//!
//! An auction runs until its own saved date. A free hall is always up for auction,
//! a week at a time. An owner can sell its hall: that costs a deposit of one
//! week's rent, which comes back with 90 % of the price when the hall is sold.

use models::entity::clanhall_auctions;

use super::hall_ownership::{give_hall, owns_a_hall, schedule_hall_timer};
use super::hall_rent::MILLIS_PER_WEEK;
use crate::data::item_data::ADENA_ID;
use crate::db::DbCommand;
use crate::game_loop::clans::{broadcast_to_clan, clan_name_or_empty};
use crate::game_loop::commerce::warehouse::persist_clan_warehouse;
use crate::game_loop::time::MILLIS_PER_DAY;
use crate::model::clan_hall::{ClanHallAuction, ClanHallBid, ClanHallSaleOffer, ClanHallSeller};
use crate::network::server_packets::{SmParam, sm_ids, system_message_with};
use crate::scheduler::ScheduledTask;
use crate::world::World;

const MIN_CLAN_LEVEL_TO_BID: i32 = 2;
const HIGHEST_ADENA_STACK: i64 = i32::MAX as i64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BidRefusal {
    NoSuchAuction,
    ClanLevelTooLow,
    OwnsAHall,
    BidsOnAnotherHall,
    BidTooLow,
    NotEnoughAdena,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaleRefusal {
    NothingToSell,
    NotEnoughAdena,
}

/// What is left of an amount after the auctioneer's 10 %.
pub(crate) fn after_auction_tax(amount: i64) -> i64 {
    amount * 9 / 10
}

/// The halls up for auction, by id.
pub(crate) fn halls_up_for_auction(world: &World) -> Vec<i32> {
    let mut halls: Vec<i32> = world.clan_hall_auctions.keys().copied().collect();
    halls.sort_unstable();
    halls
}

/// A bid has to be higher than this.
pub(crate) fn minimum_bid(world: &World, hall_id: i32) -> i64 {
    let standard = world.clan_halls.get(&hall_id).map_or(0, |h| h.min_bid);
    let auction = world.clan_hall_auctions.get(&hall_id);
    let asked = auction.and_then(|a| a.seller).map_or(0, |s| s.min_bid);
    standard.max(asked)
}

pub(crate) fn bid_of(world: &World, hall_id: i32, clan_id: i32) -> Option<ClanHallBid> {
    world.clan_hall_bids.get(&hall_id)?.get(&clan_id).copied()
}

pub(crate) fn bid_count(world: &World, hall_id: i32) -> usize {
    world
        .clan_hall_bids
        .get(&hall_id)
        .map_or(0, |bids| bids.len())
}

/// The hall this clan has a bid on.
pub(crate) fn hall_bid_on(world: &World, clan_id: i32) -> Option<i32> {
    let mut halls = world.clan_hall_bids.iter();
    halls
        .find(|(_, bids)| bids.contains_key(&clan_id))
        .map(|(&hall_id, _)| hall_id)
}

/// The highest bid, and of equal ones the oldest.
pub(crate) fn highest_bidder(world: &World, hall_id: i32) -> Option<(i32, i64)> {
    let bids = world.clan_hall_bids.get(&hall_id)?.iter();
    bids.filter(|(clan_id, _)| world.clans.contains_key(clan_id))
        .max_by_key(|(clan_id, bid)| (bid.amount, -bid.bid_time, -**clan_id))
        .map(|(&clan_id, bid)| (clan_id, bid.amount))
}

/// Whether the clan may bid on this hall at all, whatever the amount.
pub(crate) fn check_bidder(world: &World, hall_id: i32, clan_id: i32) -> Result<(), BidRefusal> {
    let clan_level = world.clans.get(&clan_id).map_or(0, |c| c.level);
    if clan_level < MIN_CLAN_LEVEL_TO_BID {
        Err(BidRefusal::ClanLevelTooLow)
    } else if owns_a_hall(world, clan_id) {
        Err(BidRefusal::OwnsAHall)
    } else if hall_bid_on(world, clan_id).is_some_and(|other| other != hall_id) {
        Err(BidRefusal::BidsOnAnotherHall)
    } else if !world.clan_hall_auctions.contains_key(&hall_id) {
        Err(BidRefusal::NoSuchAuction)
    } else {
        Ok(())
    }
}

/// Places a bid or raises the clan's earlier one. Raising costs the difference.
pub(crate) fn place_bid(
    world: &mut World,
    hall_id: i32,
    clan_id: i32,
    amount: i64,
) -> Result<(), BidRefusal> {
    check_bidder(world, hall_id, clan_id)?;
    let already_paid = bid_of(world, hall_id, clan_id).map_or(0, |bid| bid.amount);
    if amount <= minimum_bid(world, hall_id).max(already_paid) {
        return Err(BidRefusal::BidTooLow);
    }
    if !take_clan_adena(world, clan_id, amount - already_paid) {
        return Err(BidRefusal::NotEnoughAdena);
    }
    let bid_time = commons::util::now_millis();
    let bid = ClanHallBid { amount, bid_time };
    world
        .clan_hall_bids
        .entry(hall_id)
        .or_default()
        .insert(clan_id, bid);
    let _ = world.db.send(DbCommand::SaveClanHallBid {
        hall_id,
        clan_id,
        bid: amount,
        bid_time,
    });
    Ok(())
}

/// Returns whether there was a bid.
pub(crate) fn cancel_bid(world: &mut World, hall_id: i32, clan_id: i32) -> bool {
    let Some(bid) = remove_bid(world, hall_id, clan_id) else {
        return false;
    };
    give_clan_adena(world, clan_id, after_auction_tax(bid.amount));
    true
}

pub(super) fn remove_bid(world: &mut World, hall_id: i32, clan_id: i32) -> Option<ClanHallBid> {
    let bid = world.clan_hall_bids.get_mut(&hall_id)?.remove(&clan_id)?;
    let _ = world
        .db
        .send(DbCommand::RemoveClanHallBid { hall_id, clan_id });
    Some(bid)
}

/// A clan that gets a hall in another way, for example in a siege, may not go on
/// bidding for a second one.
pub(crate) fn withdraw_bid_of_new_owner(world: &mut World, hall_id: i32, clan_id: i32) {
    if let Some(other_hall) = hall_bid_on(world, clan_id).filter(|&other| other != hall_id) {
        cancel_bid(world, other_hall, clan_id);
    }
}

/// Pays all the bidders back except the new owner, and tells them who got the hall.
pub(super) fn settle_bids(world: &mut World, hall_id: i32, new_owner: Option<i32>) {
    let bids = world.clan_hall_bids.remove(&hall_id).unwrap_or_default();
    if bids.is_empty() {
        return;
    }
    let _ = world.db.send(DbCommand::ClearClanHallBids { hall_id });
    for (clan_id, bid) in bids {
        if Some(clan_id) != new_owner {
            give_clan_adena(world, clan_id, after_auction_tax(bid.amount));
        }
        if let Some(new_owner) = new_owner {
            let awarded = system_message_with(
                sm_ids::THE_CLAN_HALL_WHICH_WAS_PUT_UP_FOR_AUCTION_HAS_BEEN_AWARDED_TO_S1_CLAN,
                &[SmParam::Text(clan_name_or_empty(world, new_owner))],
            );
            broadcast_to_clan(world, clan_id, &awarded);
        }
    }
}

pub(super) fn start_new_week(world: &mut World, hall_id: i32) {
    let end_ms = commons::util::now_millis() + MILLIS_PER_WEEK;
    start_auction(world, hall_id, end_ms, None);
}

fn start_auction(world: &mut World, hall_id: i32, end_ms: i64, seller: Option<ClanHallSeller>) {
    let auction = clanhall_auctions::Model {
        hall_id,
        end_ms,
        seller_clan_id: seller.map_or(0, |s| s.clan_id),
        seller_min_bid: seller.map_or(0, |s| s.min_bid),
    };
    let _ = world.db.send(DbCommand::SaveClanHallAuction { auction });
    schedule_auction_end(world, hall_id, end_ms, seller);
}

fn schedule_auction_end(
    world: &mut World,
    hall_id: i32,
    end_ms: i64,
    seller: Option<ClanHallSeller>,
) {
    let close_tick =
        schedule_hall_timer(world, end_ms, ScheduledTask::ClanHallAuctionEnd { hall_id });
    let auction = ClanHallAuction {
        end_ms,
        seller,
        close_tick,
    };
    world.clan_hall_auctions.insert(hall_id, auction);
}

pub(super) fn remove_auction(world: &mut World, hall_id: i32) {
    if world.clan_hall_auctions.remove(&hall_id).is_some() {
        let _ = world.db.send(DbCommand::RemoveClanHallAuction { hall_id });
    }
}

/// Continues the saved auctions, and starts one for each free hall without.
/// An auction that ended while the server was off is closed right after the start.
pub(crate) fn restore_auctions(world: &mut World, saved: &[clanhall_auctions::Model]) {
    let auctionable = world.clan_halls.values().filter(|h| h.is_auctionable());
    let halls: Vec<(i32, i32)> = auctionable.map(|h| (h.id, h.owner_id)).collect();
    for (hall_id, owner_id) in halls {
        let row = saved.iter().find(|row| row.hall_id == hall_id);
        let seller_clan_id = row.map_or(0, |row| row.seller_clan_id);
        match row {
            Some(row) if seller_clan_id == owner_id => {
                let seller = (owner_id != 0).then_some(ClanHallSeller {
                    clan_id: owner_id,
                    min_bid: row.seller_min_bid,
                });
                schedule_auction_end(world, hall_id, row.end_ms, seller);
            }
            _ if owner_id == 0 => start_new_week(world, hall_id),
            _ => {}
        }
    }
}

pub(crate) fn handle_auction_timer(world: &mut World, hall_id: i32) {
    let auction = world.clan_hall_auctions.get(&hall_id);
    if auction.is_some_and(|a| world.tick >= a.close_tick) {
        end_auction(world, hall_id);
    }
}

pub(crate) fn end_auction(world: &mut World, hall_id: i32) {
    let Some(auction) = world.clan_hall_auctions.get(&hall_id).copied() else {
        return;
    };
    match (highest_bidder(world, hall_id), auction.seller) {
        (Some((winner, price)), seller) => {
            if let Some(seller) = seller {
                let deposit = world.clan_halls.get(&hall_id).map_or(0, |h| h.lease);
                give_clan_adena(world, seller.clan_id, after_auction_tax(price) + deposit);
            }
            give_hall(world, hall_id, winner);
        }
        (None, Some(seller)) => {
            remove_auction(world, hall_id);
            let not_sold = system_message_with(
                sm_ids::THE_CLAN_HALL_WHICH_HAD_BEEN_PUT_UP_FOR_AUCTION_WAS_NOT_SOLD_AND_THEREFORE_HAS_BEEN_RE_LISTED,
                &[],
            );
            broadcast_to_clan(world, seller.clan_id, &not_sold);
        }
        (None, None) => start_new_week(world, hall_id),
    }
}

/// The hall a clan could put up for sale now.
pub(crate) fn sellable_hall(world: &World, clan_id: i32) -> Option<i32> {
    super::hall_ownership::hall_of_clan(world, clan_id)
        .filter(|h| h.is_auctionable() && !world.clan_hall_auctions.contains_key(&h.id))
        .map(|h| h.id)
}

/// Puts the clan's hall up for auction with the offer it filled in before.
pub(crate) fn confirm_sale(world: &mut World, clan_id: i32) -> Result<(), SaleRefusal> {
    let hall_id = sellable_hall(world, clan_id).ok_or(SaleRefusal::NothingToSell)?;
    let offer: ClanHallSaleOffer = *world
        .clan_hall_sale_offers
        .get(&clan_id)
        .ok_or(SaleRefusal::NothingToSell)?;
    let deposit = world.clan_halls.get(&hall_id).map_or(0, |h| h.lease);
    if !take_clan_adena(world, clan_id, deposit) {
        return Err(SaleRefusal::NotEnoughAdena);
    }
    world.clan_hall_sale_offers.remove(&clan_id);
    let end_ms = commons::util::now_millis() + offer.days * MILLIS_PER_DAY;
    let seller = ClanHallSeller {
        clan_id,
        min_bid: offer.min_bid,
    };
    start_auction(world, hall_id, end_ms, Some(seller));
    Ok(())
}

/// Takes the clan's hall off the market. The deposit is lost, the bidders get
/// their 90 % back. Returns whether the hall was for sale.
pub(crate) fn cancel_sale(world: &mut World, clan_id: i32) -> bool {
    let mut auctions = world.clan_hall_auctions.iter();
    let own_sale = auctions.find(|(_, a)| a.seller.is_some_and(|s| s.clan_id == clan_id));
    let Some(hall_id) = own_sale.map(|(&hall_id, _)| hall_id) else {
        return false;
    };
    settle_bids(world, hall_id, Some(clan_id));
    remove_auction(world, hall_id);
    true
}

/// Takes the adena out of the clan warehouse, or nothing if there is not enough.
pub(super) fn take_clan_adena(world: &mut World, clan_id: i32, amount: i64) -> bool {
    let Some(clan) = world.clans.get_mut(&clan_id) else {
        return false;
    };
    if clan.warehouse.0.count_of(ADENA_ID) < amount {
        return false;
    }
    if amount > 0 {
        clan.warehouse.0.remove_item(ADENA_ID, amount);
        persist_clan_warehouse(world, clan_id);
    }
    true
}

/// What does not fit in one stack of adena is lost.
fn give_clan_adena(world: &mut World, clan_id: i32, amount: i64) {
    let held = world
        .clans
        .get(&clan_id)
        .map_or(HIGHEST_ADENA_STACK, |c| c.warehouse.0.count_of(ADENA_ID));
    let amount = amount.min(HIGHEST_ADENA_STACK - held);
    if amount <= 0 {
        return;
    }
    let Some(object_id) = world.alloc_object_id() else {
        return;
    };
    if let Some(clan) = world.clans.get_mut(&clan_id) {
        clan.warehouse
            .0
            .add_item(&world.data.item_data, object_id, ADENA_ID, amount);
        persist_clan_warehouse(world, clan_id);
    }
}
