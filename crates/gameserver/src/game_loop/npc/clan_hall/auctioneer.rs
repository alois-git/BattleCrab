//! The auctioneer: shows the halls up for auction, takes bids and puts a clan's
//! own hall up for sale.

use super::{Talk, date, date_and_time};
use crate::data::item_data::ADENA_ID;
use crate::game_loop::clans::hall_auction::{self, BidRefusal, SaleRefusal};
use crate::game_loop::clans::hall_ownership::hall_of_clan;
use crate::game_loop::clans::{clan_of_or_zero, has_clan_privilege};
use crate::game_loop::helpers::send_sm_bare_to_client;
use crate::game_loop::time::{MILLIS_PER_DAY, MILLIS_PER_HOUR, MILLIS_PER_MINUTE};
use crate::model::clan::{CH_AUCTION, Clan};
use crate::model::clan_hall::{ClanHall, ClanHallAuction, ClanHallSaleOffer};
use crate::model::components::space::Position;
use crate::network::server_packets::sm_ids;
use crate::world::World;

const HALLS_PER_PAGE: usize = 15;
const SALE_LENGTHS_IN_DAYS: [i64; 3] = [1, 3, 7];

type Values = Vec<(&'static str, String)>;

pub(super) fn show_first_page(world: &World, talk: Talk) {
    talk.show_page(world, "auction/auction.htm", &[]);
}

pub(super) fn run_command(world: &mut World, talk: Talk, command: &str) -> bool {
    let mut words = command.split_whitespace();
    let verb = words.next().unwrap_or("");
    let first = words.next().and_then(|word| word.parse::<i32>().ok());
    let second = words.next().and_then(|word| word.parse::<i32>().ok());
    match verb {
        "list" => show_list(world, talk, first.unwrap_or(1)),
        "bidding" => show_auction(world, talk, first),
        "location" => show_map(world, talk),
        "start" => show_first_page(world, talk),
        "bid" | "bid1" | "bidlist" | "selectedItems" | "cancelBid" | "doCancelBid" | "rebid"
        | "sale" | "sale2" | "auction" | "confirmAuction" | "cancelAuction" | "doCancelAuction" => {
            run_member_command(world, talk, verb, first, second);
        }
        _ => return false,
    }
    true
}

/// The commands for clan members with the right to take part in auctions.
fn run_member_command(
    world: &mut World,
    talk: Talk,
    verb: &str,
    first: Option<i32>,
    second: Option<i32>,
) {
    let clan_id = clan_of_or_zero(world, talk.player);
    if clan_id == 0 || !has_clan_privilege(world, talk.player, CH_AUCTION) {
        show_list(world, talk, 1);
        return tell(world, talk, sm_ids::YOU_CANNOT_PARTICIPATE_IN_AN_AUCTION);
    }
    match verb {
        "bid1" => show_bid_form(world, talk, clan_id, first),
        "bid" => place_bid(world, talk, clan_id, first, second),
        "bidlist" => show_bidders(world, talk, clan_id, first),
        "selectedItems" => show_selected_items(world, talk, clan_id),
        "rebid" => show_rebid(world, talk, clan_id),
        "cancelBid" => show_bid_cancel(world, talk, clan_id),
        "doCancelBid" => cancel_bid(world, talk, clan_id),
        "sale" => show_sale_terms(world, talk, clan_id),
        "sale2" => show_sale_form(world, talk, clan_id),
        "auction" => fill_in_sale(world, talk, clan_id, first, second),
        "confirmAuction" => confirm_sale(world, talk, clan_id),
        "cancelAuction" => show_sale_cancel(world, talk, clan_id),
        "doCancelAuction" => cancel_sale(world, talk, clan_id),
        _ => {}
    }
}

fn tell(world: &World, talk: Talk, message_id: i16) {
    send_sm_bare_to_client(world, talk.client_id, message_id);
}

fn link(talk: Talk, command: &str) -> String {
    format!("bypass -h npc_{}_{command}", talk.npc)
}

fn back_to(talk: Talk, command: &str) -> (&'static str, String) {
    ("%AGIT_LINK_BACK%", link(talk, command))
}

fn leader_name(clan: &Clan) -> String {
    let leader = clan.members.iter().find(|m| m.char_id == clan.leader_id);
    leader.map(|m| m.name.clone()).unwrap_or_default()
}

fn warehouse_adena(world: &World, clan_id: i32) -> i64 {
    let clan = world.clans.get(&clan_id);
    clan.map_or(0, |c| c.warehouse.0.count_of(ADENA_ID))
}

fn hall_values(hall: &ClanHall) -> Values {
    vec![
        ("%AGIT_NAME%", hall.name.clone()),
        ("%AGIT_SIZE%", hall.size.to_string()),
        ("%AGIT_LEASE%", hall.lease.to_string()),
        ("%AGIT_LOCATION%", hall.town.clone()),
        ("%AGIT_AUCTION_DESC%", hall.description.clone()),
    ]
}

fn owner_values(owner: Option<&Clan>) -> Values {
    let clan_name = owner.map(|c| c.name.clone()).unwrap_or_default();
    vec![
        ("%OWNER_PLEDGE_NAME%", clan_name.clone()),
        ("%AGIT_OWNER_PLEDGE_NAME%", clan_name),
        (
            "%OWNER_PLEDGE_MASTER%",
            owner.map(leader_name).unwrap_or_default(),
        ),
    ]
}

fn auction_values(world: &World, hall_id: i32, auction: &ClanHallAuction) -> Values {
    let left_ms = (auction.end_ms - commons::util::now_millis()).max(0);
    let hours = left_ms / MILLIS_PER_HOUR;
    let minutes = left_ms % MILLIS_PER_HOUR / MILLIS_PER_MINUTE;
    let bid_count = hall_auction::bid_count(world, hall_id).to_string();
    let minimum_bid = hall_auction::minimum_bid(world, hall_id).to_string();
    let seller = auction.seller.and_then(|s| world.clans.get(&s.clan_id));
    let mut values = owner_values(seller);
    values.extend([
        ("%AGIT_AUCTION_END%", date_and_time(auction.end_ms)),
        (
            "%AGIT_AUCTION_REMAIN%",
            format!("{hours} hours {minutes} minutes"),
        ),
        ("%AGIT_AUCTION_MINBID%", minimum_bid),
        ("%AGIT_AUCTION_COUNT%", bid_count.clone()),
        ("%AGIT_AUCTION_BIDCOUNT%", bid_count),
    ]);
    values
}

fn hall_and_auction(world: &World, hall_id: Option<i32>) -> Option<(&ClanHall, &ClanHallAuction)> {
    let hall = world.clan_halls.get(&hall_id?)?;
    Some((hall, world.clan_hall_auctions.get(&hall.id)?))
}

fn show_list(world: &World, talk: Talk, page: i32) {
    let halls = hall_auction::halls_up_for_auction(world);
    if halls.is_empty() {
        return tell(world, talk, sm_ids::THERE_ARE_NO_CLAN_HALLS_UP_FOR_AUCTION);
    }
    let page_count = halls.len().div_ceil(HALLS_PER_PAGE);
    let page_index = (page.max(1) as usize).min(page_count) - 1;
    let rows: String = halls
        .iter()
        .skip(page_index * HALLS_PER_PAGE)
        .take(HALLS_PER_PAGE)
        .filter_map(|&hall_id| hall_and_auction(world, Some(hall_id)))
        .map(|(hall, auction)| list_row(world, talk, hall, auction))
        .collect();
    let page_links: String = (1..=page_count)
        .map(|n| {
            let action = link(talk, &format!("list {n}"));
            format!("<td align=center><a action=\"{action}\"> Page {n} </a></td>")
        })
        .collect();
    let list =
        format!("<table width=280>{rows}</table><table width=280><tr>{page_links}</tr></table>");
    let values = [("%itemsField%", list), back_to(talk, "start")];
    talk.show_page(world, "auction/AgitAuctionList.htm", &values);
}

fn list_row(world: &World, talk: Talk, hall: &ClanHall, auction: &ClanHallAuction) -> String {
    let action = link(talk, &format!("bidding {}", hall.id));
    let bid_count = hall_auction::bid_count(world, hall.id);
    let minimum_bid = hall_auction::minimum_bid(world, hall.id);
    format!(
        "<tr><td><font color=\"aaaaff\">{}</font></td>\
         <td><font color=\"ffffaa\"><a action=\"{action}\">{} [{bid_count}]</a></font></td>\
         <td>{}</td><td><font color=\"aaffff\">{minimum_bid}</font></td></tr>",
        hall.town,
        hall.name,
        date(auction.end_ms),
    )
}

fn show_auction(world: &World, talk: Talk, hall_id: Option<i32>) {
    let Some((hall, auction)) = hall_and_auction(world, hall_id) else {
        return;
    };
    let bidders = format!("bidlist {}", hall.id);
    let bid_form = format!("bid1 {}", hall.id);
    let mut values = hall_values(hall);
    values.extend(auction_values(world, hall.id, auction));
    values.extend([
        back_to(talk, "list"),
        ("%AGIT_LINK_BIDLIST%", link(talk, &bidders)),
        ("%AGIT_LINK_RE%", link(talk, &bid_form)),
    ]);
    talk.show_page(world, "auction/AgitAuctionInfo.htm", &values);
}

/// The map of the clan halls in the auctioneer's town.
fn show_map(world: &World, talk: Talk) {
    let Some(&here) = world.objects.get_component::<Position>(&talk.npc) else {
        return;
    };
    let squared_distance = |hall: &&ClanHall| {
        let (dx, dy) = (hall.owner_restart.0 - here.x, hall.owner_restart.1 - here.y);
        i64::from(dx).pow(2) + i64::from(dy).pow(2)
    };
    let auctionable = world.clan_halls.values().filter(|h| h.is_auctionable());
    let Some(nearest) = auctionable.min_by_key(squared_distance) else {
        return;
    };
    // The client's picture of Goddard is spelled with one "d".
    let map = match nearest.town.as_str() {
        "Goddard" => "GODARD".to_string(),
        town => town.to_uppercase(),
    };
    let values = [
        ("%location%", nearest.town.clone()),
        ("%LOCATION%", map),
        back_to(talk, "start"),
    ];
    talk.show_page(world, "auction/location.htm", &values);
}

/// Tells the player why the clan may not bid. Returns whether it may.
fn may_bid(world: &World, talk: Talk, clan_id: i32, hall_id: i32) -> bool {
    let result = hall_auction::check_bidder(world, hall_id, clan_id);
    if let Err(refusal) = result {
        show_list(world, talk, 1);
        tell_refusal(world, talk, refusal);
    }
    result.is_ok()
}

fn tell_refusal(world: &World, talk: Talk, refusal: BidRefusal) {
    let message = match refusal {
        BidRefusal::ClanLevelTooLow => {
            sm_ids::ONLY_A_CLAN_LEADER_WHOSE_CLAN_IS_OF_LEVEL_2_OR_HIGHER_IS_ALLOWED_TO_PARTICIPATE_IN_A_CLAN_HALL_AUCTION
        }
        BidRefusal::OwnsAHall | BidRefusal::NoSuchAuction => {
            sm_ids::YOU_CANNOT_PARTICIPATE_IN_AN_AUCTION
        }
        BidRefusal::BidsOnAnotherHall => {
            sm_ids::SINCE_YOU_HAVE_ALREADY_SUBMITTED_A_BID_YOU_ARE_NOT_ALLOWED_TO_PARTICIPATE_IN_ANOTHER_AUCTION_AT_THIS_TIME
        }
        BidRefusal::BidTooLow => {
            sm_ids::YOUR_BID_PRICE_MUST_BE_HIGHER_THAN_THE_MINIMUM_PRICE_THAT_CAN_BE_BID
        }
        BidRefusal::NotEnoughAdena => {
            sm_ids::THERE_IS_NOT_ENOUGH_ADENA_IN_THE_CLAN_HALL_WAREHOUSE
        }
    };
    tell(world, talk, message);
}

fn show_bid_form(world: &World, talk: Talk, clan_id: i32, hall_id: Option<i32>) {
    let Some(hall_id) = hall_id.filter(|&id| may_bid(world, talk, clan_id, id)) else {
        return;
    };
    let minimum_bid = hall_auction::minimum_bid(world, hall_id);
    let values = [
        (
            "%PLEDGE_ADENA%",
            warehouse_adena(world, clan_id).to_string(),
        ),
        ("%AGIT_AUCTION_MINBID%", minimum_bid.to_string()),
        (
            "npc_%objectId%_bid ",
            format!("npc_%objectId%_bid {hall_id} "),
        ),
        back_to(talk, &format!("bidding {hall_id}")),
    ];
    talk.show_page(world, "auction/AgitBid1.htm", &values);
}

fn place_bid(
    world: &mut World,
    talk: Talk,
    clan_id: i32,
    hall_id: Option<i32>,
    amount: Option<i32>,
) {
    let Some(hall_id) = hall_id else {
        return;
    };
    let amount = i64::from(amount.unwrap_or(0));
    match hall_auction::place_bid(world, hall_id, clan_id, amount) {
        Ok(()) => {
            show_selected_items(world, talk, clan_id);
            tell(world, talk, sm_ids::YOU_HAVE_BID_IN_A_CLAN_HALL_AUCTION);
        }
        Err(refusal) => tell_refusal(world, talk, refusal),
    }
}

fn show_bidders(world: &World, talk: Talk, clan_id: i32, hall_id: Option<i32>) {
    let hall_id = hall_id.or_else(|| hall_auction::hall_bid_on(world, clan_id));
    let Some((hall, auction)) = hall_and_auction(world, hall_id) else {
        return;
    };
    let bids = world.clan_hall_bids.get(&hall.id);
    let mut bids: Vec<_> = bids.into_iter().flatten().collect();
    bids.sort_by_key(|(clan_id, bid)| (bid.bid_time, **clan_id));
    let rows: String = bids
        .into_iter()
        .filter_map(|(clan_id, bid)| Some((world.clans.get(clan_id)?, bid)))
        .map(|(clan, bid)| {
            format!(
                "<tr><td width=90 align=center>{}</td><td width=90 align=center>{}</td>\
                 <td width=90 align=center>{}</td></tr>",
                clan.name,
                leader_name(clan),
                date(bid.bid_time),
            )
        })
        .collect();
    let is_seller = auction.seller.is_some_and(|s| s.clan_id == clan_id);
    let back = if is_seller {
        "selectedItems".to_string()
    } else {
        format!("bidding {}", hall.id)
    };
    let values = [("%AGIT_LIST%", rows), back_to(talk, &back)];
    talk.show_page(world, "auction/AgitBidderList.htm", &values);
}

/// The clan's own hall, or the bid it made.
fn show_selected_items(world: &World, talk: Talk, clan_id: i32) {
    let own_hall = hall_of_clan(world, clan_id).filter(|h| h.is_auctionable());
    let bid_on = hall_and_auction(world, hall_auction::hall_bid_on(world, clan_id));
    if let Some(hall) = own_hall {
        show_own_hall(world, talk, hall);
    } else if let Some((hall, auction)) = bid_on {
        let bid = hall_auction::bid_of(world, hall.id, clan_id).map_or(0, |b| b.amount);
        let mut values = hall_values(hall);
        values.extend(auction_values(world, hall.id, auction));
        values.push(("%AGIT_AUCTION_MYBID%", bid.to_string()));
        values.push(back_to(talk, "start"));
        talk.show_page(world, "auction/AgitBidInfo.htm", &values);
    } else {
        show_list(world, talk, 1);
        tell(
            world,
            talk,
            sm_ids::THERE_ARE_NO_OFFERINGS_I_OWN_OR_I_MADE_A_BID_FOR,
        );
    }
}

fn show_own_hall(world: &World, talk: Talk, hall: &ClanHall) {
    let mut values = hall_values(hall);
    values.push(back_to(talk, "start"));
    let page = if let Some(auction) = world.clan_hall_auctions.get(&hall.id) {
        values.extend(auction_values(world, hall.id, auction));
        values.push(("%id%", hall.id.to_string()));
        "auction/AgitSaleInfo.htm"
    } else {
        values.extend(owner_values(world.clans.get(&hall.owner_id)));
        "auction/AgitInfo.htm"
    };
    talk.show_page(world, page, &values);
}

fn show_rebid(world: &World, talk: Talk, clan_id: i32) {
    let hall_id = hall_auction::hall_bid_on(world, clan_id);
    let Some((hall, auction)) = hall_and_auction(world, hall_id) else {
        return;
    };
    let bid = hall_auction::bid_of(world, hall.id, clan_id).map_or(0, |b| b.amount);
    let minimum_bid = hall_auction::minimum_bid(world, hall.id);
    let values = [
        ("%AGIT_AUCTION_BID%", bid.to_string()),
        ("%AGIT_AUCTION_MINBID%", minimum_bid.to_string()),
        ("%AGIT_AUCTION_END%", date_and_time(auction.end_ms)),
        (
            "npc_%objectId%_bid1",
            format!("npc_%objectId%_bid1 {}", hall.id),
        ),
        back_to(talk, "selectedItems"),
    ];
    talk.show_page(world, "auction/AgitBid2.htm", &values);
}

fn show_bid_cancel(world: &World, talk: Talk, clan_id: i32) {
    let hall_id = hall_auction::hall_bid_on(world, clan_id);
    let Some(bid) = hall_id.and_then(|id| hall_auction::bid_of(world, id, clan_id)) else {
        return;
    };
    let refund = hall_auction::after_auction_tax(bid.amount);
    let values = [
        ("%AGIT_BID%", bid.amount.to_string()),
        ("%AGIT_BID_REMAIN%", refund.to_string()),
        back_to(talk, "selectedItems"),
    ];
    talk.show_page(world, "auction/AgitBidCancel.htm", &values);
}

fn cancel_bid(world: &mut World, talk: Talk, clan_id: i32) {
    if let Some(hall_id) = hall_auction::hall_bid_on(world, clan_id)
        && hall_auction::cancel_bid(world, hall_id, clan_id)
    {
        show_first_page(world, talk);
        tell(world, talk, sm_ids::YOU_HAVE_CANCELED_YOUR_BID);
    }
}

fn sellable_hall(world: &World, clan_id: i32) -> Option<&ClanHall> {
    let hall_id = hall_auction::sellable_hall(world, clan_id)?;
    world.clan_halls.get(&hall_id)
}

fn show_sale_terms(world: &World, talk: Talk, clan_id: i32) {
    let Some(hall) = sellable_hall(world, clan_id) else {
        return;
    };
    let values = [
        ("%AGIT_DEPOSIT%", hall.lease.to_string()),
        (
            "%AGIT_PLEDGE_ADENA%",
            warehouse_adena(world, clan_id).to_string(),
        ),
        back_to(talk, "selectedItems"),
    ];
    talk.show_page(world, "auction/AgitSale1.htm", &values);
}

/// Goes back and says so if the clan cannot pay the deposit for the sale.
fn can_pay_deposit(world: &World, talk: Talk, clan_id: i32, hall: &ClanHall) -> bool {
    let can_pay = warehouse_adena(world, clan_id) >= hall.lease;
    if !can_pay {
        show_selected_items(world, talk, clan_id);
        tell_refusal(world, talk, BidRefusal::NotEnoughAdena);
    }
    can_pay
}

fn show_sale_form(world: &World, talk: Talk, clan_id: i32) {
    let Some(hall) = sellable_hall(world, clan_id) else {
        return;
    };
    if can_pay_deposit(world, talk, clan_id, hall) {
        let values = [
            ("%AGIT_LAST_PRICE%", hall.min_bid.to_string()),
            back_to(talk, "sale"),
        ];
        talk.show_page(world, "auction/AgitSale2.htm", &values);
    }
}

fn fill_in_sale(
    world: &mut World,
    talk: Talk,
    clan_id: i32,
    days: Option<i32>,
    min_bid: Option<i32>,
) {
    let days = i64::from(days.unwrap_or(0));
    let min_bid = i64::from(min_bid.unwrap_or(0));
    let is_valid = SALE_LENGTHS_IN_DAYS.contains(&days) && min_bid >= 0;
    let Some(hall) = sellable_hall(world, clan_id).filter(|_| is_valid) else {
        return;
    };
    if !can_pay_deposit(world, talk, clan_id, hall) {
        return;
    }
    let end_ms = commons::util::now_millis() + days * MILLIS_PER_DAY;
    let values = [
        ("%x%", days.to_string()),
        ("%AGIT_AUCTION_END%", date_and_time(end_ms)),
        ("%AGIT_AUCTION_MIN%", min_bid.max(hall.min_bid).to_string()),
        ("%AGIT_AUCTION_MINBID%", hall.min_bid.to_string()),
        ("%AGIT_AUCTION_DESC%", hall.description.clone()),
        back_to(talk, "sale2"),
    ];
    talk.show_page(world, "auction/AgitSale3.htm", &values);
    let offer = ClanHallSaleOffer { days, min_bid };
    world.clan_hall_sale_offers.insert(clan_id, offer);
}

fn confirm_sale(world: &mut World, talk: Talk, clan_id: i32) {
    let result = hall_auction::confirm_sale(world, clan_id);
    show_selected_items(world, talk, clan_id);
    match result {
        Ok(()) => tell(
            world,
            talk,
            sm_ids::YOU_HAVE_REGISTERED_FOR_A_CLAN_HALL_AUCTION,
        ),
        Err(SaleRefusal::NotEnoughAdena) => tell_refusal(world, talk, BidRefusal::NotEnoughAdena),
        Err(SaleRefusal::NothingToSell) => {}
    }
}

fn show_sale_cancel(world: &World, talk: Talk, clan_id: i32) {
    if let Some(hall) = hall_of_clan(world, clan_id) {
        let values = [
            ("%AGIT_DEPOSIT%", hall.lease.to_string()),
            back_to(talk, "selectedItems"),
        ];
        talk.show_page(world, "auction/AgitSaleCancel.htm", &values);
    }
}

fn cancel_sale(world: &mut World, talk: Talk, clan_id: i32) {
    if hall_auction::cancel_sale(world, clan_id) {
        tell(world, talk, sm_ids::YOU_HAVE_CANCELED_YOUR_BID);
    }
    show_first_page(world, talk);
}
