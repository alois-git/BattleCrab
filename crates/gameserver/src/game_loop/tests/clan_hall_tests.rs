//! Clan halls (G24) — the residence definitions load, and persisted ownership
//! overlays onto them at boot.

use super::*;

use crate::data::clan_hall_data::load_clan_halls;
use crate::data::clan_hall_deco_data::ClanHallDecoData;
use crate::data::item_data::ADENA_ID;
use crate::data::zone_data::ZoneData;
use crate::game_loop::abnormal::has_buff;
use crate::game_loop::clans::hall_auction::{
    self, BidRefusal, bid_of, cancel_bid, highest_bidder, place_bid,
};
use crate::game_loop::clans::hall_function::{self, function_level, set_function};
use crate::game_loop::clans::hall_ownership::{
    banish_others, give_hall, hall_by_npc_id, open_close_hall_doors,
};
use crate::game_loop::clans::hall_rent::{self, MILLIS_PER_WEEK};
use crate::game_loop::stats::regen::clan_hall_regen_mult;
use crate::game_loop::time::{MILLIS_PER_DAY, MILLIS_PER_HOUR};
use crate::model::clan::Clan;
use crate::model::clan_hall::{ClanHallType, HallFunction};
use crate::model::components::stats::Vitals;
use crate::model::inventory::Inventory;

const DIST: &str = crate::data::DIST_GAME;

/// **All 44 CT_0 clan halls load, with their auction terms, agents and doors.**
/// 38 auctionable rows from CT_0 `clanhall.sql` plus the 6 contestable halls of
/// `siegable_clanhall.sql`. Onyx Hall (id 27) is the fixture — a Gludin
/// auctionable hall (`Grade` 2).
#[test]
fn all_ct0_clan_halls_load() {
    let halls = load_clan_halls(DIST);
    assert_eq!(halls.len(), 44, "every clan hall defined");
    let siegable = halls
        .values()
        .filter(|h| h.hall_type == ClanHallType::Siegeable)
        .count();
    assert_eq!(siegable, 6);

    let onyx = halls.get(&27).expect("Onyx Hall (id 27)");
    assert_eq!(onyx.name, "Onyx Hall");
    assert_eq!(onyx.grade, 2);
    assert_eq!(onyx.town, "Gludin");
    assert_eq!(onyx.hall_type, ClanHallType::Auctionable);
    // `ITEM_INIT_DATA` opens Onyx at 20,000,000; `clanhall.sql` lease 500,000.
    assert_eq!(onyx.min_bid, 20_000_000);
    assert_eq!(onyx.lease, 500_000);
    // DoorData.xml `clanhallId="27"`.
    assert_eq!(onyx.doors, vec![17220005, 17220006, 17220007, 17220008]);
    // zones/clan_hall.xml: the untyped and the `banish` spawn.
    assert_eq!(onyx.owner_restart, (-84171, 153385, -3154));
    assert_eq!(onyx.banish, (-83860, 153744, -3176));
    assert_eq!(onyx.owner_id, 0);
    assert!(
        onyx.npcs.is_empty(),
        "agents need the spawns: attach_agents"
    );
}

/// **The hall agents are found where CT_0 finds them** — the spawned
/// `ClanHallManager`/`ClanHallDoorman` within 500 of the hall zone
/// (`ClanHallTable.getNearbyClanHall`).
#[test]
fn hall_agents_attach_by_location() {
    let mut halls = load_clan_halls(DIST);
    crate::data::clan_hall_data::attach_agents(
        &mut halls,
        DIST,
        crate::data::dist::npcs(),
        crate::data::dist::spawns(),
    );
    assert_eq!(
        halls[&27].npcs,
        vec![35394, 35395],
        "Onyx Hall's two agents"
    );
    assert_eq!(halls[&22].npcs, vec![35384, 35385]);
    assert_eq!(halls[&21].npcs, vec![35383], "Fortress of Resistance");
    let with_agents = halls.values().filter(|h| !h.npcs.is_empty()).count();
    // Every auctionable hall plus 21, 34, 35, 62 and 64 (Beast Farm, 63, has
    // no agent spawned in CT_0's spawn files).
    assert_eq!(with_agents, 43);
}

/// **Persisted ownership overlays onto the static defs at boot.** The
/// `ClanHallsLoaded` event carries `clanhall` rows; draining it sets the owner
/// and lease on the matching hall.
#[test]
fn ownership_overlays_at_boot() {
    let (mut world, _db, _l) = combat_test_world();
    world.data.clan_halls = load_clan_halls(DIST);
    assert!(world.clan_halls.is_empty(), "nothing until the rows arrive");

    handle_db_event(
        &mut world,
        DbEvent::ClanHallsLoaded {
            rows: vec![db::ClanHallRow {
                id: 27,
                owner_id: 500,
                paid_until: 1_700_000_000_000,
                rent_is_paid: true,
            }],
        },
    );

    assert_eq!(world.clan_halls.len(), 44, "the defs are in the world");
    let onyx = world.clan_halls.get(&27).unwrap();
    assert_eq!(onyx.owner_id, 500, "clan 500 owns Onyx Hall");
    assert_eq!(onyx.paid_until, 1_700_000_000_000);
    // A hall with no row stays free.
    assert_eq!(world.clan_halls.get(&22).unwrap().owner_id, 0);
}

/// The reverse lookup — "which hall does this clan own" — finds the overlaid
/// owner (the read the admin `//claninfo` panel uses).
#[test]
fn a_clan_can_be_found_by_the_hall_it_owns() {
    let (mut world, _db, _l) = combat_test_world();
    world.data.clan_halls = load_clan_halls(DIST);
    handle_db_event(
        &mut world,
        DbEvent::ClanHallsLoaded {
            rows: vec![db::ClanHallRow {
                id: 27,
                owner_id: 777,
                paid_until: 0,
                rent_is_paid: true,
            }],
        },
    );

    let owned = world
        .clan_halls
        .values()
        .find(|h| h.owner_id == 777)
        .map(|h| h.name.as_str());
    assert_eq!(owned, Some("Onyx Hall"));
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

const ONYX: i32 = 27;
const ONYX_MINIMUM_BID: i64 = 20_000_000;
const ONYX_RENT: i64 = 500_000;
const OTHER_HALL: i32 = 22;
const CLAN: i32 = 10;
const RIVAL: i32 = 20;
const THIRD_CLAN: i32 = 30;

const CLIENT: u32 = 1;
const PLAYER: i32 = 3001;
const NPC: i32 = NPC_OID + 700;
const AUCTIONEER: i32 = 30767;

fn mk_clan(id: i32, level: i32) -> Clan {
    Clan {
        id,
        name: format!("Clan{id}"),
        leader_id: id * 10,
        level,
        reputation_score: 0,
        castle_id: 0,
        members: Vec::new(),
        skills: Default::default(),
        warehouse: Default::default(),
        char_penalty_expiry_time: 0,
        dissolving_expiry_time: 0,
        rank_privs: Default::default(),
        new_leader_id: 0,
        sub_pledges: Default::default(),
        ally_id: 0,
        ally_name: String::new(),
        ally_penalty_expiry_time: 0,
        ally_penalty_type: 0,
        crest_id: 0,
        crest_large_id: 0,
        ally_crest_id: 0,
        blood_alliance_count: 0,
    }
}

fn hall_world() -> World {
    let (mut world, _db, _l) = combat_test_world();
    world.id_pool = 0x3000_0000..0x3000_1000;
    world.data.root = DIST.to_string();
    world.data.clan_hall_deco = ClanHallDecoData::load_from(DIST);
    world.data.zone_data = ZoneData::load_from(DIST);
    world.data.clan_halls = load_clan_halls(DIST);
    world.clan_halls = world.data.clan_halls.clone();
    world
}

/// Every free hall is up for auction, as after a first server start. The three
/// clans have 100 million adena each.
fn auction_world() -> World {
    let mut world = hall_world();
    for clan_id in [CLAN, RIVAL, THIRD_CLAN] {
        world.clans.insert(clan_id, mk_clan(clan_id, 5));
        fund_clan(&mut world, clan_id, 100_000_000);
    }
    hall_auction::restore_auctions(&mut world, &[]);
    world
}

fn fund_clan(world: &mut World, clan_id: i32, adena: i64) {
    let oid = world.alloc_object_id().unwrap();
    let catalog = &world.data.item_data;
    world
        .clans
        .get_mut(&clan_id)
        .unwrap()
        .warehouse
        .0
        .add_item(catalog, oid, ADENA_ID, adena);
}

fn clan_adena(world: &World, clan_id: i32) -> i64 {
    world.clans[&clan_id].warehouse.0.count_of(ADENA_ID)
}

/// A roster entry for the broadcast tests.
fn member(char_id: i32) -> model::clan::ClanMember {
    model::clan::ClanMember {
        level: 20,
        ..clan_member_p(char_id)
    }
}

fn fund_inventory(world: &mut World, oid: i32, adena: i64) {
    let item_oid = world.alloc_object_id().unwrap();
    let catalog = &world.data.item_data;
    world
        .objects
        .get_component_mut::<Inventory>(&oid)
        .unwrap()
        .add_item(catalog, item_oid, ADENA_ID, adena);
}

fn inv_adena(world: &World, oid: i32) -> i64 {
    world
        .objects
        .get_component::<Inventory>(&oid)
        .unwrap()
        .count_of(ADENA_ID)
}

fn own_hall(world: &mut World, hall_id: i32, clan_id: i32, paid_until: i64) {
    let hall = world.clan_halls.get_mut(&hall_id).unwrap();
    hall.owner_id = clan_id;
    hall.paid_until = paid_until;
    world.clan_hall_auctions.remove(&hall_id);
}

/// A member of the clan at the given place, without any right.
fn clan_player(
    world: &mut World,
    clan_id: i32,
    at: (i32, i32, i32),
) -> UnboundedReceiver<bytes::Bytes> {
    let rx = ingame_player(world, CLIENT, PLAYER, at.0, at.1, at.2);
    let player = world.objects.get_component_mut::<Player>(&PLAYER).unwrap();
    player.clan_id = clan_id;
    let clan = world.clans.get_mut(&clan_id).unwrap();
    clan.members.push(member(PLAYER));
    rx
}

fn make_leader(world: &mut World, clan_id: i32) {
    world.clans.get_mut(&clan_id).unwrap().leader_id = PLAYER;
    let player = world.objects.get_component_mut::<Player>(&PLAYER).unwrap();
    player.clan_leader = true;
    player.clan_privs = model::clan::ALL_CLAN_PRIVILEGES;
}

/// What the player in front of an NPC does and sees.
struct Visit {
    world: World,
    rx: UnboundedReceiver<bytes::Bytes>,
    page: String,
    messages: Vec<i16>,
    packets: Vec<Vec<u8>>,
}

impl Visit {
    fn new(world: World, rx: UnboundedReceiver<bytes::Bytes>) -> Self {
        let mut visit = Self {
            world,
            rx,
            page: String::new(),
            messages: Vec::new(),
            packets: Vec::new(),
        };
        visit.talk();
        visit
    }

    fn talk(&mut self) {
        drain(&mut self.rx);
        crate::game_loop::combat::target::show_chat_window(&mut self.world, CLIENT, NPC, 0);
        self.look();
    }

    fn look(&mut self) {
        self.packets = drain(&mut self.rx);
        self.messages = ids_after_opcode(&self.packets, server_packets::opcodes::SYSTEM_MESSAGE);
        let page = self.packets.iter().rev().find_map(|p| decode_npc_html(p));
        if let Some(page) = page {
            self.page = page;
        }
    }

    /// Clicks a link of the open page. The server refuses one that is not there.
    fn click(&mut self, command: &str) {
        let command = format!("npc_{NPC}_{command}");
        handle_request_bypass_to_server(&mut self.world, CLIENT, &bypass_body(&command));
        self.look();
    }

    fn sees(&self, text: &str) {
        assert!(
            self.page.contains(text),
            "{text:?} is not on the page: {}",
            self.page
        );
    }
}

fn visit_auctioneer(mut world: World) -> Visit {
    // Beside the auctioneer of Gludin.
    let at = (-81376, 151715, -3132);
    add_test_npc(
        &mut world,
        NPC,
        AUCTIONEER,
        "Auctioneer",
        70,
        at.0,
        at.1,
        at.2,
    );
    let rx = clan_player(&mut world, CLAN, at);
    make_leader(&mut world, CLAN);
    Visit::new(world, rx)
}

// ---------------------------------------------------------------------------
// Auctions
// ---------------------------------------------------------------------------

#[test]
fn every_free_hall_is_auctioned_for_a_week() {
    let world = auction_world();
    assert_eq!(
        world.clan_hall_auctions.len(),
        38,
        "not the conquerable halls"
    );
    let left_ms = world.clan_hall_auctions[&ONYX].end_ms - commons::util::now_millis();
    assert!((MILLIS_PER_WEEK - left_ms).abs() < 5_000);
}

#[test]
fn a_bid_is_paid_and_saved() {
    let (mut world, mut db, _l) = combat_test_world();
    world.clan_halls = load_clan_halls(DIST);
    world.clans.insert(CLAN, mk_clan(CLAN, 2));
    fund_clan(&mut world, CLAN, 40_000_000);
    hall_auction::restore_auctions(&mut world, &[]);
    while db.try_recv().is_ok() {}

    assert_eq!(place_bid(&mut world, ONYX, CLAN, 25_000_000), Ok(()));

    assert_eq!(highest_bidder(&world, ONYX), Some((CLAN, 25_000_000)));
    assert_eq!(clan_adena(&world, CLAN), 15_000_000);
    let saved = std::iter::from_fn(|| db.try_recv().ok()).any(|command| {
        matches!(
            command,
            db::DbCommand::SaveClanHallBid {
                hall_id: ONYX,
                clan_id: CLAN,
                bid: 25_000_000,
                ..
            }
        )
    });
    assert!(saved);
}

#[test]
fn a_bid_has_to_beat_the_minimum_and_the_clans_own_bid() {
    let mut world = auction_world();
    let too_low = Err(BidRefusal::BidTooLow);
    assert_eq!(place_bid(&mut world, ONYX, CLAN, ONYX_MINIMUM_BID), too_low);
    assert_eq!(place_bid(&mut world, ONYX, CLAN, 30_000_000), Ok(()));
    assert_eq!(place_bid(&mut world, ONYX, CLAN, 30_000_000), too_low);
    assert_eq!(place_bid(&mut world, ONYX, CLAN, 40_000_000), Ok(()));
    assert_eq!(
        clan_adena(&world, CLAN),
        60_000_000,
        "only the difference is paid"
    );
}

/// Raising a bid and cancelling it over and over used to create adena.
#[test]
fn no_way_of_bidding_creates_adena() {
    let mut world = auction_world();
    let total = |world: &World| {
        let held: i64 = [CLAN, RIVAL]
            .iter()
            .map(|&clan| clan_adena(world, clan))
            .sum();
        let bids = world.clan_hall_bids.values().flat_map(|bids| bids.values());
        held + bids.map(|bid| bid.amount).sum::<i64>()
    };
    let mut before = total(&world);
    for round in 1..=4 {
        let amount = ONYX_MINIMUM_BID + round * 1_000_000;
        let _ = place_bid(&mut world, ONYX, CLAN, amount);
        let _ = place_bid(&mut world, ONYX, RIVAL, amount + 500_000);
        let _ = place_bid(&mut world, OTHER_HALL, CLAN, amount);
        cancel_bid(&mut world, ONYX, CLAN);
        cancel_bid(&mut world, ONYX, CLAN);
        assert!(total(&world) <= before, "round {round}");
        before = total(&world);
    }
    hall_auction::end_auction(&mut world, ONYX);
    assert!(total(&world) <= before);
}

#[test]
fn who_may_not_bid() {
    let mut world = auction_world();
    world.clans.get_mut(&CLAN).unwrap().level = 1;
    assert_eq!(
        place_bid(&mut world, ONYX, CLAN, 30_000_000),
        Err(BidRefusal::ClanLevelTooLow)
    );

    own_hall(&mut world, OTHER_HALL, RIVAL, i64::MAX);
    assert_eq!(
        place_bid(&mut world, ONYX, RIVAL, 30_000_000),
        Err(BidRefusal::OwnsAHall)
    );

    assert_eq!(place_bid(&mut world, ONYX, THIRD_CLAN, 30_000_000), Ok(()));
    assert_eq!(
        place_bid(&mut world, 28, THIRD_CLAN, 30_000_000),
        Err(BidRefusal::BidsOnAnotherHall)
    );
    assert_eq!(
        place_bid(&mut world, ONYX, THIRD_CLAN, 140_000_000),
        Err(BidRefusal::NotEnoughAdena)
    );
}

#[test]
fn an_outbid_clan_waits_for_the_end_and_gets_90_percent() {
    let mut world = auction_world();
    place_bid(&mut world, ONYX, CLAN, 30_000_000).unwrap();
    place_bid(&mut world, ONYX, RIVAL, 40_000_000).unwrap();
    assert_eq!(clan_adena(&world, CLAN), 70_000_000, "still held");

    hall_auction::end_auction(&mut world, ONYX);

    assert_eq!(world.clan_halls[&ONYX].owner_id, RIVAL);
    assert_eq!(clan_adena(&world, CLAN), 97_000_000);
    assert_eq!(clan_adena(&world, RIVAL), 60_000_000);
    assert!(!world.clan_hall_auctions.contains_key(&ONYX));
    assert!(!world.clan_hall_bids.contains_key(&ONYX));
}

#[test]
fn the_oldest_of_equal_bids_wins() {
    let mut world = auction_world();
    place_bid(&mut world, ONYX, RIVAL, 30_000_000).unwrap();
    place_bid(&mut world, ONYX, CLAN, 30_000_000).unwrap();
    world
        .clan_hall_bids
        .get_mut(&ONYX)
        .unwrap()
        .get_mut(&RIVAL)
        .unwrap()
        .bid_time -= 1;
    assert_eq!(highest_bidder(&world, ONYX), Some((RIVAL, 30_000_000)));
}

#[test]
fn cancelling_a_bid_costs_10_percent() {
    let mut world = auction_world();
    place_bid(&mut world, ONYX, CLAN, 30_000_000).unwrap();
    assert!(cancel_bid(&mut world, ONYX, CLAN));
    assert_eq!(clan_adena(&world, CLAN), 97_000_000);
    assert!(!cancel_bid(&mut world, ONYX, CLAN));
    assert_eq!(clan_adena(&world, CLAN), 97_000_000);
}

/// The old server started a new week for all halls each time it started.
#[test]
fn an_auction_keeps_its_end_and_bids_over_a_restart() {
    let mut world = hall_world();
    let end_ms = commons::util::now_millis() + MILLIS_PER_HOUR;
    let auction = models::entity::clanhall_auctions::Model {
        hall_id: ONYX,
        end_ms,
        seller_clan_id: 0,
        seller_min_bid: 0,
    };
    let bid = db::ClanHallBidRow {
        hall_id: ONYX,
        clan_id: CLAN,
        bid: 30_000_000,
        bid_time: 5,
    };
    handle_db_event(
        &mut world,
        DbEvent::ClanHallAuctionsLoaded {
            auctions: vec![auction],
            bids: vec![bid],
        },
    );
    assert_eq!(world.clan_hall_auctions[&ONYX].end_ms, end_ms);
    world.clans.insert(CLAN, mk_clan(CLAN, 5));

    advance_ticks(&mut world, 35_900);
    assert_eq!(
        world.clan_halls[&ONYX].owner_id, 0,
        "a few seconds too early"
    );
    advance_ticks(&mut world, 200);
    assert_eq!(world.clan_halls[&ONYX].owner_id, CLAN);
}

/// At that moment the clans are not loaded yet, so the auction must wait.
#[test]
fn an_auction_that_ended_while_the_server_was_off_closes_after_the_start() {
    let mut world = hall_world();
    let auction = models::entity::clanhall_auctions::Model {
        hall_id: ONYX,
        end_ms: commons::util::now_millis() - MILLIS_PER_HOUR,
        seller_clan_id: 0,
        seller_min_bid: 0,
    };
    let bid = model::clan_hall::ClanHallBid {
        amount: 30_000_000,
        bid_time: 5,
    };
    world
        .clan_hall_bids
        .entry(ONYX)
        .or_default()
        .insert(CLAN, bid);
    hall_auction::restore_auctions(&mut world, &[auction]);
    advance_ticks(&mut world, 10);
    world.clans.insert(CLAN, mk_clan(CLAN, 5));
    advance_ticks(&mut world, 600);
    assert_eq!(world.clan_halls[&ONYX].owner_id, CLAN);
}

#[test]
fn a_clan_that_gets_another_hall_takes_its_bid_back() {
    let mut world = auction_world();
    place_bid(&mut world, ONYX, CLAN, 30_000_000).unwrap();
    give_hall(&mut world, OTHER_HALL, CLAN);
    assert!(bid_of(&world, ONYX, CLAN).is_none());
    assert_eq!(clan_adena(&world, CLAN), 97_000_000);
}

// ---------------------------------------------------------------------------
// The auctioneer
// ---------------------------------------------------------------------------

#[test]
fn a_leader_bids_raises_and_cancels_at_the_auctioneer() {
    let mut world = auction_world();
    let five_and_a_half_hours_ms = 11 * MILLIS_PER_HOUR / 2 + 30_000;
    world.clan_hall_auctions.get_mut(&ONYX).unwrap().end_ms =
        commons::util::now_millis() + five_and_a_half_hours_ms;
    let mut visit = visit_auctioneer(world);
    visit.sees("All items for sale");
    visit.click("list");
    visit.sees("Onyx Hall [0]");
    visit.sees("20000000");
    visit.click("list 2");
    visit.click("list 1");
    visit.click("bidding 27");
    visit.sees("5 hours 30 minutes");
    visit.click("bid1 27");
    visit.sees("100000000");
    visit.click("bid 27 30000000");
    assert_eq!(
        visit.messages,
        [server_packets::sm_ids::YOU_HAVE_BID_IN_A_CLAN_HALL_AUCTION]
    );
    visit.sees("30000000");
    assert_eq!(clan_adena(&visit.world, CLAN), 70_000_000);

    visit.click("rebid");
    visit.click("bid1 27");
    visit.click("bid 27 40000000");
    assert_eq!(clan_adena(&visit.world, CLAN), 60_000_000);
    visit.click("bidlist");
    visit.sees("Clan10");

    visit.talk();
    visit.click("selectedItems");
    visit.click("cancelBid");
    visit.sees("36000000");
    visit.click("doCancelBid");
    assert_eq!(clan_adena(&visit.world, CLAN), 96_000_000);
    assert!(visit.world.clan_hall_bids[&ONYX].is_empty());
}

#[test]
fn a_member_without_the_right_can_look_but_not_bid() {
    let mut visit = visit_auctioneer(auction_world());
    let player = visit
        .world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap();
    player.clan_leader = false;
    player.clan_privs = 0;
    visit.world.clans.get_mut(&CLAN).unwrap().leader_id = 1;
    visit.click("list");
    visit.click("bidding 27");
    visit.click("bid1 27");
    assert_eq!(
        visit.messages,
        [server_packets::sm_ids::YOU_CANNOT_PARTICIPATE_IN_AN_AUCTION]
    );
    visit.click("bidding 27");
    visit.sees("Onyx Hall");
}

#[test]
fn the_auctioneer_shows_the_map_of_its_town() {
    let mut visit = visit_auctioneer(auction_world());
    visit.click("location");
    visit.sees("MAP_AGIT_GLUDIN");
}

#[test]
fn the_auctioneer_shows_dates_on_the_servers_clock() {
    crate::game_loop::time::set_test_zone_offset(2 * MILLIS_PER_HOUR);
    let mut world = auction_world();
    // 2030-12-31 23:30 UTC.
    let last_night_of_2030 = 1_924_990_200_000;
    world.clan_hall_auctions.get_mut(&ONYX).unwrap().end_ms = last_night_of_2030;
    let mut visit = visit_auctioneer(world);
    visit.click("list");
    visit.sees("2031-01-01");
    visit.click("bidding 27");
    visit.sees("01-01-2031 01:30");
    crate::game_loop::time::set_test_zone_offset(0);
}

#[test]
fn an_owner_sells_its_hall() {
    let mut world = auction_world();
    own_hall(&mut world, ONYX, CLAN, i64::MAX);
    let mut visit = visit_auctioneer(world);
    visit.click("selectedItems");
    visit.click("sale");
    visit.sees("500000");
    visit.click("sale2");
    visit.click("auction 3 45000000 A fine hall");
    visit.sees("45000000");
    assert_eq!(
        clan_adena(&visit.world, CLAN),
        100_000_000,
        "nothing is paid before the confirmation"
    );
    visit.click("confirmAuction");
    assert_eq!(clan_adena(&visit.world, CLAN), 100_000_000 - ONYX_RENT);

    let mut world = visit.world;
    let left_ms = world.clan_hall_auctions[&ONYX].end_ms - commons::util::now_millis();
    assert!((3 * MILLIS_PER_DAY - left_ms).abs() < 5_000);
    assert_eq!(
        place_bid(&mut world, ONYX, RIVAL, 45_000_000),
        Err(BidRefusal::BidTooLow)
    );
    assert_eq!(place_bid(&mut world, ONYX, RIVAL, 50_000_000), Ok(()));

    hall_auction::end_auction(&mut world, ONYX);
    assert_eq!(world.clan_halls[&ONYX].owner_id, RIVAL);
    assert_eq!(
        clan_adena(&world, CLAN),
        145_000_000,
        "90 % and the deposit"
    );
    assert_eq!(clan_adena(&world, RIVAL), 50_000_000);
}

#[test]
fn a_cancelled_sale_costs_the_deposit_and_refunds_the_bidders() {
    let mut world = auction_world();
    own_hall(&mut world, ONYX, CLAN, i64::MAX);
    let mut visit = visit_auctioneer(world);
    visit.click("selectedItems");
    visit.click("sale");
    visit.click("sale2");
    visit.click("auction 7 0 ");
    visit.click("confirmAuction");
    place_bid(&mut visit.world, ONYX, RIVAL, 50_000_000).unwrap();
    visit.talk();
    visit.click("selectedItems");
    visit.click("bidlist 27");
    visit.sees("Clan20");
    visit.click("selectedItems");
    visit.click("cancelAuction");
    visit.click("doCancelAuction");
    let world = visit.world;
    assert_eq!(world.clan_halls[&ONYX].owner_id, CLAN);
    assert!(!world.clan_hall_auctions.contains_key(&ONYX));
    assert_eq!(clan_adena(&world, CLAN), 100_000_000 - ONYX_RENT);
    assert_eq!(clan_adena(&world, RIVAL), 95_000_000);
}

#[test]
fn a_hall_nobody_wants_stays_with_its_seller() {
    let mut world = auction_world();
    own_hall(&mut world, ONYX, CLAN, i64::MAX);
    let offer = model::clan_hall::ClanHallSaleOffer {
        days: 1,
        min_bid: 0,
    };
    world.clan_hall_sale_offers.insert(CLAN, offer);
    hall_auction::confirm_sale(&mut world, CLAN).unwrap();
    hall_auction::end_auction(&mut world, ONYX);
    assert_eq!(world.clan_halls[&ONYX].owner_id, CLAN);
    assert!(!world.clan_hall_auctions.contains_key(&ONYX));
}

// ---------------------------------------------------------------------------
// The rent
// ---------------------------------------------------------------------------

#[test]
fn a_new_owner_has_a_week_until_the_first_rent() {
    let mut world = auction_world();
    give_hall(&mut world, ONYX, CLAN);
    let left_ms = world.clan_halls[&ONYX].paid_until - commons::util::now_millis();
    assert!((MILLIS_PER_WEEK - left_ms).abs() < 5_000);
    world.tick = world.clan_halls[&ONYX].rent_tick - 1;
    apply_due_tasks(&mut world);
    assert_eq!(
        clan_adena(&world, CLAN),
        100_000_000,
        "not a moment too early"
    );
    advance_ticks(&mut world, 1);
    assert_eq!(clan_adena(&world, CLAN), 100_000_000 - ONYX_RENT);
    assert_eq!(world.clan_halls[&ONYX].owner_id, CLAN);
}

#[test]
fn an_owner_without_the_rent_has_one_day_and_then_loses_the_hall() {
    use server_packets::sm_ids;
    let mut world = auction_world();
    let mut rx = clan_player(&mut world, CLAN, (0, 0, 0));
    world.clans.get_mut(&CLAN).unwrap().warehouse = Default::default();
    own_hall(&mut world, ONYX, CLAN, commons::util::now_millis());
    drain(&mut rx);

    hall_rent::collect_rent(&mut world, ONYX);
    let heard = |rx: &mut _| ids_after_opcode(&drain(rx), server_packets::opcodes::SYSTEM_MESSAGE);
    assert!(heard(&mut rx).contains(&sm_ids::PAYMENT_FOR_YOUR_CLAN_HALL_HAS_NOT_BEEN_MADE_PLEASE_MAKE_PAYMENT_TO_YOUR_CLAN_WAREHOUSE_BY_S1_TOMORROW));
    assert_eq!(world.clan_halls[&ONYX].owner_id, CLAN);
    let left_ms = world.clan_halls[&ONYX].paid_until - commons::util::now_millis();
    assert!((MILLIS_PER_DAY - left_ms).abs() < 5_000);

    hall_rent::collect_rent(&mut world, ONYX);
    assert!(heard(&mut rx).contains(&sm_ids::THE_CLAN_HALL_FEE_IS_ONE_WEEK_OVERDUE_THEREFORE_THE_CLAN_HALL_OWNERSHIP_HAS_BEEN_REVOKED));
    assert_eq!(world.clan_halls[&ONYX].owner_id, 0);
    assert!(
        world.clan_hall_auctions.contains_key(&ONYX),
        "up for auction again"
    );
}

#[test]
fn an_owner_who_pays_on_the_day_of_grace_keeps_the_hall() {
    let mut world = auction_world();
    own_hall(&mut world, ONYX, CLAN, commons::util::now_millis());
    world.clan_halls.get_mut(&ONYX).unwrap().rent_is_paid = false;
    hall_rent::collect_rent(&mut world, ONYX);
    let hall = &world.clan_halls[&ONYX];
    assert!(hall.owner_id == CLAN && hall.rent_is_paid);
}

// ---------------------------------------------------------------------------
// The manager, the doorman and the functions
// ---------------------------------------------------------------------------

/// The manager of Onyx Hall in Gludio (hall 22) and the middle of that hall.
const MANAGER: i32 = 35384;
const DOORMAN: i32 = 35385;
const INSIDE_ONYX_OF_GLUDIO: (i32, i32, i32) = (-14943, 125584, -3000);

fn visit_hall_npc(npc_id: i32, npc_type: &str) -> Visit {
    let mut world = auction_world();
    world.data.teleporters = crate::data::teleporter_data::TeleporterData::load_from(DIST);
    own_hall(&mut world, OTHER_HALL, CLAN, i64::MAX);
    world.clan_halls.get_mut(&OTHER_HALL).unwrap().npcs = vec![MANAGER, DOORMAN];
    add_test_npc(&mut world, NPC, npc_id, npc_type, 70, 0, 0, 0);
    let rx = clan_player(&mut world, CLAN, (0, 0, 0));
    make_leader(&mut world, CLAN);
    fund_inventory(&mut world, PLAYER, 1_000_000);
    Visit::new(world, rx)
}

#[test]
fn an_owner_orders_changes_and_removes_a_function() {
    let mut visit = visit_hall_npc(MANAGER, "ClanHallManager");
    visit.click("manage");
    visit.click("manage recovery");
    visit.click("manage recovery edit_hp 4");
    visit.sees("80%");
    visit.sees("1000</font> Adena / 1 day(s)");
    visit.click("manage recovery hp 4");
    let hp = HallFunction::HpRecovery;
    assert_eq!(function_level(&visit.world, OTHER_HALL, hp), 4);
    assert_eq!(inv_adena(&visit.world, PLAYER), 999_000);
    let decorations = visit.packets.iter();
    assert_eq!(
        decorations
            .filter(|p| p[0] == server_packets::opcodes::AGIT_DECO_INFO)
            .count(),
        1
    );

    visit.click("manage");
    visit.click("manage recovery");
    visit.sees("Next fee at");
    visit.click("manage recovery hp_cancel");
    visit.click("manage recovery hp 0");
    assert_eq!(function_level(&visit.world, OTHER_HALL, hp), 0);
}

#[test]
fn a_function_level_of_another_hall_is_refused() {
    let mut visit = visit_hall_npc(MANAGER, "ClanHallManager");
    for command in [
        "manage recovery edit_hp 30",
        "manage recovery hp 30",
        "manage recovery hp 99",
    ] {
        bypass_from_open_page(&mut visit.world, CLIENT, &format!("npc_{NPC}_{command}"));
    }
    assert_eq!(inv_adena(&visit.world, PLAYER), 1_000_000);
    assert!(
        visit
            .world
            .clan_hall_functions
            .get(&OTHER_HALL)
            .is_none_or(|f| f.is_empty())
    );
}

#[test]
fn a_poor_player_cannot_order_a_function() {
    let mut visit = visit_hall_npc(MANAGER, "ClanHallManager");
    let inventory = visit
        .world
        .objects
        .get_component_mut::<Inventory>(&PLAYER)
        .unwrap();
    inventory.remove_item(ADENA_ID, 999_900);
    visit.click("manage");
    visit.click("manage recovery");
    visit.click("manage recovery edit_hp 4");
    visit.click("manage recovery hp 4");
    assert_eq!(
        function_level(&visit.world, OTHER_HALL, HallFunction::HpRecovery),
        0
    );
    assert_eq!(inv_adena(&visit.world, PLAYER), 100);
}

#[test]
fn later_fees_come_from_the_clan_warehouse() {
    let mut world = auction_world();
    own_hall(&mut world, ONYX, CLAN, i64::MAX);
    let hp = HallFunction::HpRecovery;
    set_function(&mut world, ONYX, hp, 4, commons::util::now_millis());
    hall_function::collect_fee(&mut world, ONYX, hp);
    assert_eq!(clan_adena(&world, CLAN), 99_999_000);
    assert_eq!(function_level(&world, ONYX, hp), 4);

    world.clans.get_mut(&CLAN).unwrap().warehouse = Default::default();
    hall_function::collect_fee(&mut world, ONYX, hp);
    assert_eq!(function_level(&world, ONYX, hp), 0);
}

#[test]
fn the_teleport_works_only_at_the_paid_stage() {
    let mut visit = visit_hall_npc(MANAGER, "ClanHallManager");
    visit.click("functions");
    visit.click("functions tele");
    visit.sees("has not been activated");
    set_function(
        &mut visit.world,
        OTHER_HALL,
        HallFunction::Teleport,
        1,
        i64::MAX / 2,
    );
    visit.talk();
    visit.click("functions");
    visit.click("functions tele");
    bypass_from_open_page(
        &mut visit.world,
        CLIENT,
        &format!("npc_{NPC}_teleport tel2 0"),
    );
    let position = |world: &World| *world.objects.get_component::<Position>(&PLAYER).unwrap();
    assert_eq!((position(&visit.world).x, position(&visit.world).y), (0, 0));
    visit.click("teleport tel1 0");
    assert_ne!((position(&visit.world).x, position(&visit.world).y), (0, 0));
}

#[test]
fn item_creation_opens_the_buy_list_of_its_stage_and_sells() {
    let mut visit = visit_hall_npc(MANAGER, "ClanHallManager");
    visit.world.data.buy_lists = buy_lists();
    set_function(
        &mut visit.world,
        OTHER_HALL,
        HallFunction::ItemCreation,
        2,
        i64::MAX / 2,
    );
    visit.click("functions");
    visit.click("functions item_creation 35384");
    let opened = visit
        .packets
        .iter()
        .any(|p| p[0] == server_packets::opcodes::BUY_LIST);
    assert!(opened);
    assert!(crate::game_loop::commerce::shop::is_merchant(
        &visit.world,
        NPC
    ));
}

fn buy_lists() -> crate::data::BuyListData {
    let highest_grade = crate::data::item_data::kinds::CrystalType::S;
    crate::data::BuyListData::load_from(DIST, dist::items(), highest_grade, true, true)
}

/// The lists have ids like 235384: the manager 35384 at stage 2.
#[test]
fn every_manager_has_a_buy_list_for_each_stage() {
    let lists = buy_lists();
    let mut halls = load_clan_halls(DIST);
    crate::data::clan_hall_data::attach_agents(&mut halls, DIST, dist::npcs(), dist::spawns());
    let managers = halls.values().flat_map(|hall| &hall.npcs).filter(|&&npc| {
        dist::npcs()
            .get(npc)
            .is_some_and(|t| t.type_name == "ClanHallManager")
    });
    let mut missing = Vec::new();
    for &manager in managers {
        for stage in 1..=3 {
            let list = lists.get(manager + stage * 100_000);
            if !list.is_some_and(|list| list.is_npc_allowed(manager)) {
                missing.push((manager, stage));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn support_magic_costs_the_managers_mana() {
    let mut visit = visit_hall_npc(MANAGER, "ClanHallManager");
    let mut wind_walk = visit.world.data.skill_data.get(1068, 1).unwrap().clone();
    wind_walk.id = 4342;
    wind_walk.level = 2;
    wind_walk.mp_consume = 100;
    wind_walk.mp_initial_consume = 0;
    visit.world.data.skill_data.insert_for_test(wind_walk);
    set_function(
        &mut visit.world,
        OTHER_HALL,
        HallFunction::SupportMagic,
        2,
        i64::MAX / 2,
    );
    let set_mana = |world: &mut World, mana: f64| {
        world
            .objects
            .get_component_mut::<Vitals>(&NPC)
            .unwrap()
            .cur_mp = mana;
    };
    set_mana(&mut visit.world, 90.0);
    visit.click("functions");
    visit.click("functions support");
    visit.click("support 4342 2");
    visit.sees("do not have sufficient MP");
    assert!(!has_buff(&visit.world, PLAYER, 4342));

    set_mana(&mut visit.world, 150.0);
    visit.click("support_back");
    visit.click("support 4342 2");
    visit.sees("You have cast support magic");
    visit.sees(">50<");
    assert!(has_buff(&visit.world, PLAYER, 4342));
}

#[test]
fn a_stronger_support_magic_than_the_paid_one_is_refused() {
    let mut visit = visit_hall_npc(MANAGER, "ClanHallManager");
    set_function(
        &mut visit.world,
        OTHER_HALL,
        HallFunction::SupportMagic,
        1,
        i64::MAX / 2,
    );
    let mut wind_walk = visit.world.data.skill_data.get(1068, 1).unwrap().clone();
    wind_walk.id = 4342;
    wind_walk.level = 2;
    visit.world.data.skill_data.insert_for_test(wind_walk);
    bypass_from_open_page(
        &mut visit.world,
        CLIENT,
        &format!("npc_{NPC}_support 4342 2"),
    );
    assert!(!has_buff(&visit.world, PLAYER, 4342));
}

#[test]
fn strangers_and_members_without_rights_are_turned_away() {
    let mut visit = visit_hall_npc(MANAGER, "ClanHallManager");
    let player = visit
        .world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap();
    player.clan_privs = 0;
    visit.world.clans.get_mut(&CLAN).unwrap().leader_id = 1;
    visit.click("manage");
    let refused = visit.page.clone();
    visit.talk();
    visit.click("door");
    assert_eq!(visit.page, refused, "not_authorized.htm");

    visit
        .world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .clan_id = RIVAL;
    visit.talk();
    assert!(!visit.page.contains("_manage"));
}

#[test]
fn the_doorman_opens_and_closes_the_hall() {
    use crate::data::door_data::DoorOpenMethod;
    let mut visit = visit_hall_npc(DOORMAN, "ClanHallDoorman");
    let door_id = 24190001;
    model::door::spawn_door_for_test(&mut visit.world, test_door(door_id, DoorOpenMethod::None));
    visit.world.clan_halls.get_mut(&OTHER_HALL).unwrap().doors = vec![door_id];
    visit.sees("Clan10");
    visit.click("open_doors");
    assert!(visit.world.geo.doors.is_open(door_id));
    visit.talk();
    visit.click("close_doors");
    assert!(!visit.world.geo.doors.is_open(door_id));

    visit
        .world
        .clan_halls
        .get_mut(&OTHER_HALL)
        .unwrap()
        .owner_id = 0;
    visit.talk();
    assert!(!visit.page.contains("_open_doors"));
}

#[test]
fn a_new_owner_starts_without_the_functions_of_the_old_one() {
    let mut world = auction_world();
    own_hall(&mut world, ONYX, CLAN, i64::MAX);
    set_function(&mut world, ONYX, HallFunction::Teleport, 1, i64::MAX / 2);
    give_hall(&mut world, ONYX, RIVAL);
    assert_eq!(function_level(&world, ONYX, HallFunction::Teleport), 0);
}

/// An agent NPC resolves to its hall (Java `Npc.getClanHall`). CT_0 places
/// the agents by location (`ClanHallTable.getNearbyClanHall`, ported as
/// `attach_agents`): Onyx Hall's door manager 35395 stands at its zone.
#[test]
fn a_managers_hall_is_found_by_its_npc() {
    let (mut world, _db, _l) = combat_test_world();
    let mut halls = load_clan_halls(DIST);
    crate::data::clan_hall_data::attach_agents(&mut halls, DIST, dist::npcs(), dist::spawns());
    world.clan_halls = halls;
    assert_eq!(hall_by_npc_id(&world, 35395), Some(ONYX));
    assert_eq!(hall_by_npc_id(&world, 999_999), None, "not an agent");
}

/// **Opening the hall's doors opens them; closing closes them.**
#[test]
fn opening_a_halls_doors_toggles_them() {
    use crate::data::door_data::DoorOpenMethod;
    let (mut world, _db, _l) = combat_test_world();
    world.clan_halls = load_clan_halls(DIST);
    let door_id = 24190001;
    model::door::spawn_door_for_test(&mut world, test_door(door_id, DoorOpenMethod::None));
    // Pretend Onyx Hall's door is this test door.
    world.clan_halls.get_mut(&ONYX).unwrap().doors = vec![door_id];

    open_close_hall_doors(&mut world, ONYX, true);
    assert!(world.geo.doors.is_open(door_id), "the door opened");

    open_close_hall_doors(&mut world, ONYX, false);
    assert!(!world.geo.doors.is_open(door_id), "the door closed");
}

/// **Clan-hall zones load and resolve a position to their `clanHallId`** — the
/// groundwork banish and the regen benefits need. The Gludio Onyx Hall zone
/// (clanHallId 23) is a rectangle around (-14943, 125584).
#[test]
fn a_point_inside_a_hall_resolves_to_its_id() {
    let zones = ZoneData::load_from(DIST);
    assert_eq!(
        zones.clan_hall_at(-14943, 125584, -3000),
        Some(23),
        "inside Gludio Onyx Hall"
    );
    assert_eq!(
        zones.clan_hall_at(0, 0, 0),
        None,
        "the open world is not a clan hall"
    );
}

/// **Banish ejects outsiders standing in the hall but leaves the owning clan's
/// members** (Java `banishOthers`, scoped by the ClanHallZone).
#[test]
fn banish_ejects_outsiders_but_not_members() {
    let (mut world, _db, _l) = combat_test_world();
    world.data.zone_data = ZoneData::load_from(DIST);
    world.clan_halls = load_clan_halls(DIST);
    world.clan_halls.get_mut(&23).unwrap().owner_id = 100;
    let inside = (-14943, 125584, -3000);
    let (outsider, member) = (8400, 8401);
    let _r1 = ingame_player(&mut world, 11, outsider, inside.0, inside.1, inside.2);
    let _r2 = ingame_player(&mut world, 12, member, inside.0, inside.1, inside.2);
    world
        .objects
        .get_component_mut::<Player>(&outsider)
        .unwrap()
        .clan_id = 999;
    world
        .objects
        .get_component_mut::<Player>(&member)
        .unwrap()
        .clan_id = 100;

    banish_others(&mut world, 23);

    let op = world.objects.get_component::<Position>(&outsider).unwrap();
    assert_eq!((op.x, op.y), (-14684, 125655), "the outsider was banished");
    let mp = world.objects.get_component::<Position>(&member).unwrap();
    assert_eq!((mp.x, mp.y), (inside.0, inside.1), "the member stayed put");
}

/// The clan-hall rights were one bit too high. The client sends this mask for a
/// rank that may only open the doors of the hall.
#[test]
fn the_hall_rights_are_the_bits_of_the_client() {
    use model::clan::*;
    assert_eq!(CH_OPEN_DOOR, 0x400);
    assert_eq!(CH_OTHER_RIGHTS, 0x800);
    assert_eq!(CH_AUCTION, 0x1000);
    assert_eq!(CH_DISMISS, 0x2000);
    assert_eq!(CH_SET_FUNCTIONS, 0x4000);
}

#[test]
fn recovery_is_faster_in_the_own_hall_only() {
    let mut world = auction_world();
    own_hall(&mut world, 23, CLAN, i64::MAX);
    set_function(&mut world, 23, HallFunction::HpRecovery, 2, i64::MAX / 2);
    let _rx = clan_player(&mut world, CLAN, INSIDE_ONYX_OF_GLUDIO);
    assert_eq!(clan_hall_regen_mult(&world, PLAYER), (1.4, 1.0));
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .clan_id = RIVAL;
    assert_eq!(clan_hall_regen_mult(&world, PLAYER), (1.0, 1.0));
}

/// Lost 400 experience points, respawns at the hall: experience and place.
fn respawn_at_hall(function_level: i32) -> (i64, (i32, i32)) {
    let mut world = auction_world();
    own_hall(&mut world, ONYX, CLAN, i64::MAX);
    if function_level > 0 {
        set_function(
            &mut world,
            ONYX,
            HallFunction::ExpRecovery,
            function_level,
            i64::MAX / 2,
        );
    }
    let _rx = clan_player(&mut world, CLAN, (100, 100, 0));
    let player = world.objects.get_component_mut::<Player>(&PLAYER).unwrap();
    player.exp = 1000;
    player.lost_exp_on_death = 400;
    world
        .objects
        .get_component_mut::<Vitals>(&PLAYER)
        .unwrap()
        .dead = true;
    handle_request_restart_point(&mut world, CLIENT, &1i32.to_le_bytes());
    let position = world.objects.get_component::<Position>(&PLAYER).unwrap();
    let place = (position.x, position.y);
    (
        world.objects.get_component::<Player>(&PLAYER).unwrap().exp,
        place,
    )
}

#[test]
fn a_member_who_respawns_at_the_hall_gets_experience_back() {
    let (x, y, _) = load_clan_halls(DIST)[&ONYX].owner_restart;
    assert_eq!(respawn_at_hall(3), (1060, (x, y)), "15 % of 400");
    assert_eq!(respawn_at_hall(0), (1000, (x, y)));
}
