//! The weekly Lucky Lottery: the round and its draw, the sale of tickets, the prizes, and
//! the dialog of the Lottery Ticket Seller.

use crate::data::item_data::ADENA_ID;
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::helpers::{send_action_failed, send_npc_html};
use crate::game_loop::time::MILLIS_PER_MINUTE;
use commons::util::rnd;
use tracing::info;

use crate::db::DbCommand;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers::announce_to_all_online;
use crate::game_loop::helpers::send_sm_bare_to_client as send_sm;
use crate::game_loop::npc::npc_id_of;
use crate::model::components::player::LotoPicks;
use crate::model::inventory::{Inventory, ItemChange};
use crate::model::lottery::LotteryRow;
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// Sunday, in the `Mon=0..Sun=6` weekday space `siege::next_siege_millis` uses.
const DRAW_WEEKDAY: u32 = 6;
/// The draw takes place at 19:00.
const DRAW_HOUR: u32 = 19;
const TICKET_ITEM: i32 = 4442;

/// Restores the current round at boot, if `AllowLottery` is on.
pub(crate) fn on_loaded(
    world: &mut World,
    row: Option<LotteryRow>,
    draws: Vec<(i32, crate::model::lottery::DrawnRound)>,
) {
    if !world.cfg.general.allow_lottery {
        return;
    }
    world.lottery.drawn = draws.into_iter().collect();
    let now = commons::util::now_millis();
    world.lottery.number = 1;
    world.lottery.prize = world.cfg.general.alt_lottery_prize;
    world.lottery.enddate = now;

    if let Some(row) = row {
        world.lottery.number = row.idnr;
        if row.finished {
            // The last round already drew: carry the pot into a fresh round.
            world.lottery.number += 1;
            world.lottery.prize = row.newprize;
        } else {
            // A round was live at shutdown: resume it.
            world.lottery.prize = row.prize;
            world.lottery.enddate = row.enddate;
            if row.enddate <= now + 2 * MILLIS_PER_MINUTE {
                finish_begin(world);
                return;
            }
            world.lottery.started = true;
            schedule_at(world, row.enddate, ScheduledTask::LotteryFinish);
            if row.enddate > now + 12 * MILLIS_PER_MINUTE {
                world.lottery.selling = true;
                schedule_at(
                    world,
                    row.enddate - 10 * MILLIS_PER_MINUTE,
                    ScheduledTask::LotteryStopSelling,
                );
            }
            return;
        }
    }
    open_round(world);
}

/// Starts a new round: tickets are sold until the draw on the next Sunday at 19:00.
pub(crate) fn open_round(world: &mut World) {
    if !world.cfg.general.allow_lottery {
        return;
    }
    let now = commons::util::now_millis();
    world.lottery.selling = true;
    world.lottery.started = true;
    announce_to_all_online(
        world,
        &format!(
            "Lottery tickets are now available for Lucky Lottery #{}.",
            world.lottery.number
        ),
    );

    let enddate = crate::game_loop::siege::next_siege_millis(now, DRAW_WEEKDAY, DRAW_HOUR);
    world.lottery.enddate = enddate;
    schedule_at(
        world,
        enddate - 10 * MILLIS_PER_MINUTE,
        ScheduledTask::LotteryStopSelling,
    );
    schedule_at(world, enddate, ScheduledTask::LotteryFinish);

    info!(
        "Lottery: opened round #{} (draws at {} epoch-ms, pot {}).",
        world.lottery.number, enddate, world.lottery.prize
    );
    let _ = world.db.send(DbCommand::StoreLottery {
        idnr: world.lottery.number,
        enddate,
        prize: world.lottery.prize,
    });
}

pub(crate) fn stop_selling(world: &mut World) {
    if !world.lottery.started {
        return;
    }
    world.lottery.selling = false;
    announce_to_all_online(
        world,
        "Lottery ticket sales have been temporarily suspended.",
    );
}

/// The first half of the draw: rolls the five winning numbers and asks the database for the
/// tickets sold this round. [`finish_complete`] does the rest when they arrive.
pub(crate) fn finish_begin(world: &mut World) {
    if !world.cfg.general.allow_lottery {
        return;
    }
    world.lottery.selling = false;

    // Five different numbers from 1 to 20.
    let mut nums = [0i32; 5];
    for i in 0..5 {
        loop {
            let n = rnd::get_range(1, 20);
            if !nums[..i].contains(&n) {
                nums[i] = n;
                break;
            }
        }
    }
    let (enchant, type2) = encode(&nums);
    world.lottery.draw_enchant = enchant;
    world.lottery.draw_type2 = type2;

    let _ = world.db.send(DbCommand::LoadLotteryTickets {
        round: world.lottery.number,
    });
}

/// The second half of the draw: counts the winning tickets, splits the pot, saves the round
/// and starts the next one.
///
/// The tickets come from the database (`db_rows`) and from the inventories of the online
/// players. A ticket found in both counts once.
pub(crate) fn finish_complete(world: &mut World, round: i32, db_rows: Vec<(i32, i32, i32)>) {
    // Ignore a stale reply (only the round we're mid-drawing counts).
    if !world.cfg.general.allow_lottery || round != world.lottery.number {
        return;
    }
    let (d_enchant, d_type2) = (world.lottery.draw_enchant, world.lottery.draw_type2);
    let prize = world.lottery.prize;

    // Every sold ticket of this round as `(object_id, enchant, type2)`: the
    // online inventories first, then the offline DB rows minus any already seen
    // online (an online ticket may already have been flushed to the DB).
    let mut seen: std::collections::HashSet<i32> = std::collections::HashSet::new();
    let mut tickets: Vec<(i32, i32)> = Vec::new();
    let online: Vec<i32> = world.in_game_player_oids().collect();
    for player in online {
        if let Some(inv) = world.objects.get_component::<Inventory>(&player) {
            for it in inv.items() {
                if it.item_id == TICKET_ITEM
                    && it.custom_type1 == round
                    && seen.insert(it.object_id)
                {
                    tickets.push((it.enchant_level, it.custom_type2));
                }
            }
        }
    }
    for (oid, enchant, type2) in db_rows {
        if seen.insert(oid) {
            tickets.push((enchant, type2));
        }
    }

    let (mut count1, mut count2, mut count3, mut count4) = (0i64, 0i64, 0i64, 0i64);
    for (t_enchant, t_type2) in &tickets {
        match match_count(*t_enchant, *t_type2, d_enchant, d_type2) {
            5 => count1 += 1,
            4 => count2 += 1,
            3 => count3 += 1,
            1 | 2 => count4 += 1,
            _ => {}
        }
    }

    let g = &world.cfg.general;
    let prize4 = count4 * g.alt_lottery_2and1_number_prize;
    let prize1 = if count1 > 0 {
        (((prize - prize4) as f64 * g.alt_lottery_5_number_rate) as i64) / count1
    } else {
        0
    };
    let prize2 = if count2 > 0 {
        (((prize - prize4) as f64 * g.alt_lottery_4_number_rate) as i64) / count2
    } else {
        0
    };
    let prize3 = if count3 > 0 {
        (((prize - prize4) as f64 * g.alt_lottery_3_number_rate) as i64) / count3
    } else {
        0
    };
    let newprize = prize - (prize1 + prize2 + prize3 + prize4);

    if count1 > 0 {
        announce_to_all_online(
            world,
            &format!(
                "The prize amount for the winner of Lottery #{round} is {prize} adena. We have {count1} first-prize winner(s)."
            ),
        );
    } else {
        announce_to_all_online(
            world,
            &format!(
                "The prize amount for Lucky Lottery #{round} is {prize} adena. There was no first-prize winner; the jackpot is added to the next drawing."
            ),
        );
    }

    let _ = world.db.send(DbCommand::FinishLottery {
        idnr: round,
        prize,
        newprize,
        number1: d_enchant,
        number2: d_type2,
        prize1,
        prize2,
        prize3,
    });
    info!(
        "Lottery: round #{round} drawn ({} tickets; 1st={count1} 2nd={count2} 3rd={count3} 4th={count4}); pot {newprize} carries.",
        tickets.len()
    );

    // Cache the result so tickets of this round can be claimed synchronously.
    world.lottery.drawn.insert(
        round,
        crate::model::lottery::DrawnRound {
            number1: d_enchant,
            number2: d_type2,
            prize1,
            prize2,
            prize3,
        },
    );

    world.lottery.started = false;
    world.lottery.number = round + 1;
    world.lottery.prize = newprize;
    // The next round starts one minute after the draw.
    crate::game_loop::time::schedule_in_ms(world, MILLIS_PER_MINUTE, ScheduledTask::LotteryStart);
}

/// The `(tier, prize)` a ticket of round `id` wins, or `(0, 0)` if it lost or the round has
/// not been drawn. Tier 1 is five matching numbers, tier 2 is four and tier 3 is three.
/// Tier 4 is one or two, and pays a fixed prize.
fn check_ticket(world: &World, id: i32, enchant: i32, type2: i32) -> (i32, i64) {
    let Some(d) = world.lottery.drawn.get(&id) else {
        return (0, 0);
    };
    match match_count(enchant, type2, d.number1, d.number2) {
        5 => (1, d.prize1),
        4 => (2, d.prize2),
        3 => (3, d.prize3),
        1 | 2 => (4, world.cfg.general.alt_lottery_2and1_number_prize),
        _ => (0, 0),
    }
}

fn increase_prize(world: &mut World, count: i64) {
    world.lottery.prize += count;
    let _ = world.db.send(DbCommand::IncreaseLotteryPrize {
        idnr: world.lottery.number,
        prize: world.lottery.prize,
    });
}

/// Packs the five numbers of a ticket into the two values stored on the item. Numbers 1 to
/// 16 are bits of `enchant`, 17 to 20 are bits of `type2`.
pub(crate) fn encode(nums: &[i32; 5]) -> (i32, i32) {
    let (mut enchant, mut type2) = (0i32, 0i32);
    for &n in nums {
        if n == 0 {
            continue;
        }
        if n < 17 {
            enchant |= 1 << (n - 1);
        } else {
            type2 |= 1 << (n - 17);
        }
    }
    (enchant, type2)
}

/// The reverse of [`encode`]. Unused places are 0.
pub(crate) fn decode(enchant: i32, type2: i32) -> [i32; 5] {
    let mut res = [0i32; 5];
    let mut id = 0;
    for bit in 0..16 {
        if id < 5 && (enchant & (1 << bit)) != 0 {
            res[id] = bit + 1; // numbers 1..=16
            id += 1;
        }
    }
    for bit in 0..4 {
        if id < 5 && (type2 & (1 << bit)) != 0 {
            res[id] = bit + 17; // numbers 17..=20
            id += 1;
        }
    }
    res
}

/// How many numbers of the ticket match the draw.
fn match_count(t_enchant: i32, t_type2: i32, d_enchant: i32, d_type2: i32) -> i32 {
    ((t_enchant & d_enchant).count_ones() + (t_type2 & d_type2).count_ones()) as i32
}

fn schedule_at(world: &mut World, at_millis: i64, task: ScheduledTask) {
    let now = commons::util::now_millis();
    crate::game_loop::time::schedule_in_ms(world, at_millis - now, task);
}

/// `bypass -h Loto <value>` from a Lottery Ticket Seller (NPCs 30990–30994).
pub(crate) fn loto_bypass(
    world: &mut World,
    client_id: u32,
    player: i32,
    npc_oid: i32,
    command: &str,
) {
    let value = command
        .strip_prefix("Loto")
        .and_then(|s| s.trim().parse::<i32>().ok())
        .unwrap_or(0);
    if value == 0 {
        set_picks(world, player, [0; 5]);
    }
    show_loto_window(world, client_id, player, npc_oid, value);
}

/// Shows a window of the lottery dialog. `value` selects it:
///
/// - 0: the window to pick numbers
/// - 1 to 20: toggle a number
/// - 21: the second buy window
/// - 22: buy the ticket
/// - 23: the jackpot
/// - 24: the winning numbers and the player's tickets
/// - 25: the instructions
/// - above 25: claim the prize of the ticket with this object id
fn show_loto_window(world: &mut World, client_id: u32, player: i32, npc_oid: i32, value: i32) {
    let Some(npc_id) = npc_id_of(world, npc_oid) else {
        return;
    };

    let html: String = match value {
        0 => page(world, player, npc_id, 1),
        1..=21 => {
            if !sale_open(world, client_id) {
                return;
            }
            let mut content = page(world, player, npc_id, 5);
            let mut p = picks(world, player);
            // Toggle: unset if already picked, else fill the first empty slot.
            let mut count = 0;
            let mut found = false;
            for slot in &mut p {
                if *slot == value {
                    *slot = 0;
                    found = true;
                } else if *slot > 0 {
                    count += 1;
                }
            }
            if count < 5
                && !found
                && value <= 20
                && let Some(slot) = p.iter_mut().find(|s| **s == 0)
            {
                *slot = value;
            }
            set_picks(world, player, p);
            // Highlight the pushed buttons.
            count = 0;
            for &n in &p {
                if n > 0 {
                    count += 1;
                    let b = format!("{n:02}");
                    content = content.replace(
                        &format!("fore=\"L2UI.lottoNum{b}\" back=\"L2UI.lottoNum{b}a_check\""),
                        &format!("fore=\"L2UI.lottoNum{b}a_check\" back=\"L2UI.lottoNum{b}\""),
                    );
                }
            }
            if count == 5 {
                content = content.replace(
                    "0\">Return",
                    "22\">Your lucky numbers have been selected above.",
                );
            }
            content
        }
        22 => match buy_ticket(world, client_id, player) {
            Some(()) => page(world, player, npc_id, 6),
            None => return,
        },
        23 => page(world, player, npc_id, 3),
        24 => {
            let mut content = page(world, player, npc_id, 4);
            content = content.replace("%result%", &claim_list(world, player, npc_oid));
            content
        }
        25 => page(world, player, npc_id, 2),
        v if v > 25 => {
            claim_ticket(world, client_id, player, v);
            return;
        }
        _ => return,
    };

    send_html(world, client_id, npc_oid, html);
}

/// Whether tickets are on sale. Tells the player if they are not.
fn sale_open(world: &World, client_id: u32) -> bool {
    if !world.lottery.started {
        send_sm(
            world,
            client_id,
            sm_ids::LOTTERY_TICKETS_ARE_NOT_CURRENTLY_BEING_SOLD,
        );
        return false;
    }
    if !world.lottery.selling {
        send_sm(
            world,
            client_id,
            sm_ids::TICKETS_FOR_THE_CURRENT_LOTTERY_ARE_NO_LONGER_AVAILABLE,
        );
        return false;
    }
    true
}

/// Takes the price, adds it to the pot and gives the ticket. Returns `None` if the player
/// cannot buy.
fn buy_ticket(world: &mut World, client_id: u32, player: i32) -> Option<()> {
    if !sale_open(world, client_id) {
        return None;
    }
    let p = picks(world, player);
    if p.contains(&0) {
        return None;
    }
    let (enchant, type2) = encode(&p);
    let round = world.lottery.number;
    let price = world.cfg.general.alt_lottery_ticket_price;

    let adena = world
        .objects
        .get_component::<Inventory>(&player)
        .map_or(0, |i| i.adena());
    if adena < price {
        send_sm(world, client_id, sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA);
        return None;
    }

    let mut changes: Vec<ItemChange> = world
        .objects
        .get_component_mut::<Inventory>(&player)?
        .remove_item(ADENA_ID, price);
    inventory::tell_items_are_gone(world, player, ADENA_ID, price);
    increase_prize(world, price);

    let ticket_oid = *inventory::add_inventory_item(world, player, TICKET_ITEM, 1)?
        .first()
        .unwrap();
    if let Some(inv) = world.objects.get_component_mut::<Inventory>(&player) {
        inv.set_lotto_fields(ticket_oid, round, enchant, type2);
        if let Some(it) = inv.by_object_id(ticket_oid) {
            changes.push(ItemChange::Modified(*it));
        }
    }

    send_to_client(
        world,
        client_id,
        server_packets::system_message_with(
            sm_ids::YOU_HAVE_EARNED_S1,
            &[SmParam::ItemName(TICKET_ITEM)],
        ),
    );
    inventory::send_inventory_update(world, player, changes);
    Some(())
}

/// The player's tickets of past rounds. Each one is a link that claims its prize.
fn claim_list(world: &World, player: i32, npc_oid: i32) -> String {
    let round = world.lottery.number;
    let tickets: Vec<(i32, i32, i32, i32)> = world
        .objects
        .get_component::<Inventory>(&player)
        .map(|inv| {
            inv.items()
                .iter()
                .filter(|i| i.item_id == TICKET_ITEM && i.custom_type1 < round)
                .map(|i| (i.object_id, i.custom_type1, i.enchant_level, i.custom_type2))
                .collect()
        })
        .unwrap_or_default();

    let mut msg = String::new();
    for (oid, tround, enchant, type2) in tickets {
        msg.push_str(&format!(
            "<a action=\"bypass -h npc_{npc_oid}_Loto {oid}\">{tround} Event Number "
        ));
        for n in decode(enchant, type2) {
            msg.push_str(&format!("{n} "));
        }
        let (tier, prize) = check_ticket(world, tround, enchant, type2);
        if tier > 0 {
            msg.push_str(match tier {
                1 => "- 1st Prize",
                2 => "- 2nd Prize",
                3 => "- 3th Prize",
                _ => "- 4th Prize",
            });
            msg.push_str(&format!(" {prize}a."));
        }
        msg.push_str("</a><br>");
    }
    if msg.is_empty() {
        msg.push_str("There has been no winning lottery ticket.<br>");
    }
    msg
}

/// Pays the prize of a ticket from a past round.
fn claim_ticket(world: &mut World, client_id: u32, player: i32, item_oid: i32) {
    let round = world.lottery.number;
    let ticket = world
        .objects
        .get_component::<Inventory>(&player)
        .and_then(|inv| {
            inv.items()
                .iter()
                .find(|i| {
                    i.object_id == item_oid && i.item_id == TICKET_ITEM && i.custom_type1 < round
                })
                .cloned()
        });
    let Some(ticket) = ticket else {
        return;
    };
    let (_, prize) = check_ticket(
        world,
        ticket.custom_type1,
        ticket.enchant_level,
        ticket.custom_type2,
    );

    send_to_client(
        world,
        client_id,
        server_packets::system_message_with(
            sm_ids::S1_HAS_DISAPPEARED,
            &[SmParam::ItemName(TICKET_ITEM)],
        ),
    );

    let mut changes: Vec<ItemChange> =
        inventory::remove_inventory_item_change(world, player, item_oid, 1)
            .into_iter()
            .collect();
    if prize > 0
        && let Some(oids) = inventory::add_inventory_item(world, player, ADENA_ID, prize)
        && let Some(inv) = world.objects.get_component::<Inventory>(&player)
        && let Some(it) = inv.by_object_id(oids[0])
    {
        changes.push(ItemChange::Modified(*it));
    }
    inventory::send_inventory_update(world, player, changes);
}

fn picks(world: &World, player: i32) -> [i32; 5] {
    world
        .objects
        .get_component::<LotoPicks>(&player)
        .map_or([0; 5], |p| p.0)
}

fn set_picks(world: &mut World, player: i32, values: [i32; 5]) {
    if let Some(p) = world.objects.get_component_mut::<LotoPicks>(&player) {
        p.0 = values;
    } else {
        world.objects.add_components(&player, LotoPicks(values));
    }
}

/// Reads a page of the lottery dialog and fills in the values that all pages share.
fn page(world: &World, viewer_oid: i32, npc_id: i32, page: i32) -> String {
    let g = &world.cfg.general;
    let g_enddate = world.lottery.enddate;
    crate::data::htm_cache::read_htm_for(
        world,
        viewer_oid,
        format!("{}data/html/default/{npc_id}-{page}.htm", world.data.root),
    )
    .unwrap_or_default()
    .replace("%race%", &world.lottery.number.to_string())
    .replace("%adena%", &world.lottery.prize.to_string())
    .replace("%ticket_price%", &g.alt_lottery_ticket_price.to_string())
    .replace(
        "%prize5%",
        &format!("{:.0}", g.alt_lottery_5_number_rate * 100.0),
    )
    .replace(
        "%prize4%",
        &format!("{:.0}", g.alt_lottery_4_number_rate * 100.0),
    )
    .replace(
        "%prize3%",
        &format!("{:.0}", g.alt_lottery_3_number_rate * 100.0),
    )
    .replace("%prize2%", &g.alt_lottery_2and1_number_prize.to_string())
    .replace(
        "%enddate%",
        &commons::util::format_date(crate::game_loop::time::wall_clock(g_enddate)),
    )
}

fn send_html(world: &World, client_id: u32, npc_oid: i32, content: String) {
    let content = content.replace("%objectId%", &npc_oid.to_string());
    send_npc_html(world, client_id, npc_oid, &content);
    send_action_failed(world, client_id);
}
