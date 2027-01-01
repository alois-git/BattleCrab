//! Buff shops, if `SellBuffEnable` is on. A player sits down and offers buffs for a price.
//! The buyer pays the price, the seller pays the MP, and the buyer gets the buff.
//!
//! To other players it looks like a package sale. Its pages are shown in the community
//! board window.

use crate::game_loop::character::inventory;
use crate::game_loop::combat::duel;
use crate::game_loop::helpers::{is_dead, nth_arg, player_name_or_empty, send_message};
use crate::game_loop::net::broadcast;
use crate::game_loop::skills::skill_by_id;
use crate::model::Player;
use crate::network::server_packets as sp;
use crate::world::World;

/// How close a buyer must be.
const INTERACTION_DISTANCE: f64 = 150.0;
/// `SellBuffsManager`'s page size (`ceiling = index + 10`).
const PAGE_SIZE: usize = 10;
/// The store type a buff shop shows to other players.
const STORE_TYPE_PACKAGE_SELL: u8 = 8;
/// The html these pages live in.
const HTML_FOLDER: &str = "data/html/mods/SellBuffs/";

/// The menu of the seller, also shown by `.sellbuff`. It depends on whether the shop is
/// open.
pub(crate) fn send_sell_menu(world: &World, client_id: u32, player_oid: i32) {
    let selling = is_selling(world, player_oid);
    let page = if selling {
        "BuffMenu_already.html"
    } else {
        "BuffMenu.html"
    };
    let html = read_page(world, player_oid, page);
    crate::game_loop::community_board::send_cb_html(world, client_id, &html);
}

/// Handles the `sellbuff*` commands. `rest` is everything after the command. Returns
/// whether the command belongs here.
pub(crate) fn handle_bypass(
    world: &mut World,
    client_id: u32,
    player_oid: i32,
    command: &str,
    rest: &str,
) -> bool {
    if !world.cfg.sell_buffs.enabled {
        return false;
    }
    let args: Vec<&str> = rest.split_whitespace().collect();
    match command {
        "sellbuffstart" => start(world, client_id, player_oid, &args),
        "sellbuffstop" => stop(world, client_id, player_oid),
        "sellbuffadd" => {
            if !is_selling(world, player_oid) {
                let index = args.first().and_then(|a| a.parse().ok()).unwrap_or(0);
                send_buff_choice_menu(world, client_id, player_oid, index);
            }
        }
        "sellbuffedit" => {
            if !is_selling(world, player_oid) {
                send_buff_edit_menu(world, client_id, player_oid);
            }
        }
        "sellbuffaddskill" => add_skill(world, client_id, player_oid, &args),
        "sellbuffchangeprice" => change_price(world, client_id, player_oid, &args),
        "sellbuffremove" => remove_skill(world, client_id, player_oid, &args),
        "sellbuffbuymenu" => buy_menu(world, client_id, player_oid, &args),
        "sellbuffbuyskill" => buy_skill(world, client_id, player_oid, &args),
        _ => return false,
    }
    true
}

/// Opens the shop and shows its menu.
fn start(world: &mut World, client_id: u32, player_oid: i32, args: &[&str]) {
    if is_selling(world, player_oid) || args.is_empty() {
        return;
    }
    if sell_list(world, player_oid).is_empty() {
        send_message(
            world,
            client_id,
            "Your list of buffs is empty, please add some buffs first!",
        );
        return;
    }
    // 40 characters include the 11 of the prefix, so 29 are left for the player.
    let title = format!("BUFF SELL: {}", args.join(" "));
    if title.chars().count() > 40 {
        send_message(
            world,
            client_id,
            "Your title cannot exceed 29 characters in length. Please try again.",
        );
        return;
    }
    if !can_start(world, client_id, player_oid) {
        return;
    }
    crate::game_loop::character::sit_stand::sit_down(world, player_oid);
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.selling_buffs = true;
        p.store_type = STORE_TYPE_PACKAGE_SELL;
    }
    crate::game_loop::character::player_info::broadcast_user_info(world, player_oid);
    let packet = sp::msg_sell(player_oid, &title);
    broadcast::broadcast_including_self(world, player_oid, &packet);
    send_sell_menu(world, client_id, player_oid);
}

/// Closes the shop. The offered buffs stay on the list for the next time.
fn stop(world: &mut World, client_id: u32, player_oid: i32) {
    if !is_selling(world, player_oid) {
        return;
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.selling_buffs = false;
        p.store_type = 0;
    }
    crate::game_loop::character::sit_stand::stand_up(world, player_oid);
    crate::game_loop::character::player_info::broadcast_user_info(world, player_oid);
    send_sell_menu(world, client_id, player_oid);
}

/// Whether the player may open a buff shop. Tells the player if not.
fn can_start(world: &World, client_id: u32, player_oid: i32) -> bool {
    let refuse = |text: &str| {
        send_message(world, client_id, text);
        false
    };
    let Some(p) = world.objects.get_component::<Player>(&player_oid) else {
        return false;
    };
    let dead = is_dead(world, player_oid);
    if dead {
        return refuse("You can't sell buffs in fake death!");
    }
    if crate::game_loop::olympiad::in_match(world, player_oid)
        || world.olympiad.is_registered(player_oid)
    {
        return refuse("You can't sell buffs with Olympiad status!");
    }
    if p.registered_on_event {
        return refuse("You can't sell buffs while registered in an event!");
    }
    if p.cursed_weapon_equipped_id != 0 || p.karma > 0 {
        return refuse("You can't sell buffs in Chaotic state!");
    }
    if duel::is_in_duel(world, player_oid) {
        return refuse("You can't sell buffs in Duel state!");
    }
    if crate::game_loop::activities::fishing::is_fishing(world, player_oid) {
        return refuse("You can't sell buffs while fishing.");
    }
    if p.is_mounted() {
        return refuse("You can't sell buffs in Mount state!");
    }
    let no_store =
        crate::game_loop::commerce::private_store::is_store_forbidden_here(world, player_oid);
    let in_peace = crate::game_loop::space::zones::has_zone_flag(
        world,
        player_oid,
        crate::data::zone_data::ZoneKind::Peace,
    );
    let jailed = world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.jailed);
    if no_store || !in_peace || jailed {
        return refuse("You can't sell buffs here!");
    }
    true
}

/// The page with the buffs that the seller could still add.
fn send_buff_choice_menu(world: &World, client_id: u32, player_oid: i32, index: usize) {
    let candidates = addable_skills(world, player_oid);
    let mut rows = String::new();
    for (skill_id, level) in candidates.iter().skip(index).take(PAGE_SIZE) {
        let name = skill_name(world, *skill_id, *level);
        rows.push_str(&format!(
            "<tr><td><a action=\"bypass sellbuffaddskill {skill_id} $price\">{name}</a></td>\
             <td><edit var=\"price\" width=100></td></tr>"
        ));
    }
    rows.push_str(&pager("sellbuffadd", index, candidates.len()));
    let html = read_page(world, player_oid, "BuffChoice.html").replace("%list%", &rows);
    crate::game_loop::community_board::send_cb_html(world, client_id, &html);
}

/// The page with the offered buffs, where the seller can change the price or remove one.
fn send_buff_edit_menu(world: &World, client_id: u32, player_oid: i32) {
    let list = sell_list(world, player_oid);
    let mut rows = String::new();
    for (skill_id, price) in &list {
        let level = known_level(world, player_oid, *skill_id).unwrap_or(1);
        let name = skill_name(world, *skill_id, level);
        rows.push_str(&format!(
            "<tr><td>{name}</td><td>{price}</td>\
             <td><a action=\"bypass sellbuffchangeprice {skill_id} $price\">Change</a></td>\
             <td><a action=\"bypass sellbuffremove {skill_id}\">Remove</a></td></tr>"
        ));
    }
    let html = read_page(world, player_oid, "BuffChoice.html").replace("%list%", &rows);
    crate::game_loop::community_board::send_cb_html(world, client_id, &html);
}

/// `sellbuffaddskill <skillId> <price>`: offers another buff.
fn add_skill(world: &mut World, client_id: u32, player_oid: i32, args: &[&str]) {
    if is_selling(world, player_oid) {
        return;
    }
    let (Some(skill_id), Some(price)) = (nth_arg::<i32>(args, 0), nth_arg::<i64>(args, 1)) else {
        return;
    };
    if known_level(world, player_oid, skill_id).is_none() {
        return;
    }
    if refuses_price(world, client_id, price) {
        return;
    }
    let cfg = world.cfg.sell_buffs.clone();
    if sell_list(world, player_oid).len() >= cfg.max_buffs {
        send_message(
            world,
            client_id,
            &format!(
                "You already reached max count of buffs! Max buffs is: {}",
                cfg.max_buffs
            ),
        );
        return;
    }
    if sell_list(world, player_oid)
        .iter()
        .any(|(id, _)| *id == skill_id)
    {
        return;
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.sell_buff_list.push((skill_id, price));
    }
    let level = known_level(world, player_oid, skill_id).unwrap_or(1);
    let name = skill_name(world, skill_id, level);
    send_message(world, client_id, &format!("{name} has been added!"));
    send_buff_choice_menu(world, client_id, player_oid, 0);
}

/// Whether the price is outside the limits of the config. The seller is told about it.
fn refuses_price(world: &World, client_id: u32, price: i64) -> bool {
    let cfg = &world.cfg.sell_buffs;
    let refusal = if price < cfg.min_price {
        format!("Too small price! Minimum price is {}", cfg.min_price)
    } else if price > cfg.max_price {
        format!("Too big price! Maximum price is {}", cfg.max_price)
    } else {
        return false;
    };
    send_message(world, client_id, &refusal);
    true
}

/// `sellbuffchangeprice <skillId> <price>`.
fn change_price(world: &mut World, client_id: u32, player_oid: i32, args: &[&str]) {
    if is_selling(world, player_oid) {
        return;
    }
    let (Some(skill_id), Some(price)) = (nth_arg::<i32>(args, 0), nth_arg::<i64>(args, 1)) else {
        return;
    };
    let Some(level) = known_level(world, player_oid, skill_id) else {
        return;
    };
    if refuses_price(world, client_id, price) {
        return;
    }
    let found = world
        .objects
        .get_component_mut::<Player>(&player_oid)
        .and_then(|p| {
            p.sell_buff_list
                .iter_mut()
                .find(|(id, _)| *id == skill_id)
                .map(|entry| {
                    entry.1 = price;
                })
        })
        .is_some();
    if found {
        let name = skill_name(world, skill_id, level);
        send_message(
            world,
            client_id,
            &format!("Price of {name} has been changed to {price}!"),
        );
        send_buff_edit_menu(world, client_id, player_oid);
    }
}

/// `sellbuffremove <skillId>`.
fn remove_skill(world: &mut World, client_id: u32, player_oid: i32, args: &[&str]) {
    if is_selling(world, player_oid) {
        return;
    }
    let Some(skill_id) = nth_arg::<i32>(args, 0) else {
        return;
    };
    let Some(level) = known_level(world, player_oid, skill_id) else {
        return;
    };
    let removed = world
        .objects
        .get_component_mut::<Player>(&player_oid)
        .map(|p| {
            let before = p.sell_buff_list.len();
            p.sell_buff_list.retain(|(id, _)| *id != skill_id);
            before != p.sell_buff_list.len()
        })
        .unwrap_or(false);
    if removed {
        let name = skill_name(world, skill_id, level);
        send_message(world, client_id, &format!("Skill {name} has been removed!"));
        send_buff_edit_menu(world, client_id, player_oid);
    }
}

/// `sellbuffbuymenu <sellerObjId> [index]`: shows the shop to a customer who is near
/// enough.
pub(crate) fn buy_menu(world: &mut World, client_id: u32, player_oid: i32, args: &[&str]) {
    let Some(seller) = nth_arg::<i32>(args, 0) else {
        return;
    };
    let index = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(0);
    send_buff_menu(world, client_id, player_oid, seller, index);
}

pub(crate) fn send_buff_menu(
    world: &World,
    client_id: u32,
    buyer_oid: i32,
    seller_oid: i32,
    index: usize,
) {
    if !is_selling(world, seller_oid)
        || !crate::geo::distance::within_3d(world, buyer_oid, seller_oid, INTERACTION_DISTANCE)
    {
        return;
    }
    let list = sell_list(world, seller_oid);
    if list.is_empty() {
        return;
    }
    let mut rows = String::new();
    for (skill_id, price) in list.iter().skip(index).take(PAGE_SIZE) {
        let level = known_level(world, seller_oid, *skill_id).unwrap_or(1);
        let name = skill_name(world, *skill_id, level);
        rows.push_str(&format!(
            "<tr><td><a action=\"bypass sellbuffbuyskill {seller_oid} {skill_id} {index}\">\
             {name}</a></td><td>{price}</td></tr>"
        ));
    }
    rows.push_str(&pager(
        &format!("sellbuffbuymenu {seller_oid}"),
        index,
        list.len(),
    ));
    let html = read_page(world, buyer_oid, "BuffBuyMenu.html").replace("%list%", &rows);
    crate::game_loop::community_board::send_cb_html(world, client_id, &html);
}

/// `sellbuffbuyskill <sellerObjId> <skillId> [index]`: the buyer pays the price, the seller
/// pays the MP, and the buyer gets the buff.
fn buy_skill(world: &mut World, client_id: u32, buyer_oid: i32, args: &[&str]) {
    let (Some(seller_oid), Some(skill_id)) = (nth_arg::<i32>(args, 0), nth_arg::<i32>(args, 1))
    else {
        return;
    };
    let index = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(0);
    let Some(level) = known_level(world, seller_oid, skill_id) else {
        return;
    };
    if !is_selling(world, seller_oid)
        || !crate::geo::distance::within_3d(world, buyer_oid, seller_oid, INTERACTION_DISTANCE)
    {
        return;
    }
    let Some(price) = sell_list(world, seller_oid)
        .iter()
        .find(|(id, _)| *id == skill_id)
        .map(|(_, price)| *price)
    else {
        send_buff_menu(world, client_id, buyer_oid, seller_oid, index);
        return;
    };
    let Some(skill) = skill_by_id(world, skill_id, level) else {
        return;
    };
    let mp_cost = (skill.mp_consume * world.cfg.sell_buffs.mp_multiplier) as f64;
    let seller_mp = world
        .objects
        .get_component::<crate::model::components::stats::Vitals>(&seller_oid)
        .map_or(0.0, |v| v.cur_mp);
    if seller_mp < mp_cost {
        let seller_name = player_name_or_empty(world, seller_oid);
        send_message(
            world,
            client_id,
            &format!("{seller_name} has no enough mana for {}!", skill.name),
        );
        send_buff_menu(world, client_id, buyer_oid, seller_oid, index);
        return;
    }
    let payment_id = world.cfg.sell_buffs.payment_id;
    let paid = world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&buyer_oid)
        .map_or(0, |inv| inv.count_of(payment_id));
    if paid < price {
        let item_name = world
            .data
            .item_data
            .get(payment_id)
            .map(|t| t.name.clone())
            .unwrap_or_default();
        let text = if item_name.is_empty() {
            "Not enough items!".to_string()
        } else {
            format!("Not enough {item_name}!")
        };
        send_message(world, client_id, &text);
        send_buff_menu(world, client_id, buyer_oid, seller_oid, index);
        return;
    }
    inventory::take_items(world, client_id, buyer_oid, payment_id, price);
    inventory::add_inventory_item(world, seller_oid, payment_id, price);
    crate::game_loop::helpers::spend_mp(world, seller_oid, mp_cost);
    // The seller counts as the caster of the buff.
    if !crate::game_loop::items::cursed_weapon::blocks_support_skill(
        world, seller_oid, buyer_oid, &skill,
    ) {
        crate::game_loop::skills::effects::apply_skill_effects(
            world, seller_oid, buyer_oid, &skill,
        );
    }
    send_buff_menu(world, client_id, buyer_oid, seller_oid, index);
}

pub(crate) fn is_selling(world: &World, player_oid: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.selling_buffs)
}

fn sell_list(world: &World, player_oid: i32) -> Vec<(i32, i64)> {
    world
        .objects
        .get_component::<Player>(&player_oid)
        .map(|p| p.sell_buff_list.clone())
        .unwrap_or_default()
}

/// The skills the player could still offer: known, allowed by `SellBuffData.xml` and not on
/// the list.
fn addable_skills(world: &World, player_oid: i32) -> Vec<(i32, i32)> {
    let listed = sell_list(world, player_oid);
    let Some(book) = world
        .objects
        .get_component::<crate::model::components::skills::SkillBook>(&player_oid)
    else {
        return Vec::new();
    };
    let mut out: Vec<(i32, i32)> = book
        .0
        .iter()
        .filter(|(id, _)| world.data.sell_buff_data.allows(**id))
        .filter(|(id, _)| !listed.iter().any(|(listed_id, _)| listed_id == *id))
        .map(|(id, level)| (*id, *level))
        .collect();
    // A `HashMap` iteration order would shuffle the page between views.
    out.sort_unstable();
    out
}

fn known_level(world: &World, player_oid: i32, skill_id: i32) -> Option<i32> {
    world
        .objects
        .get_component::<crate::model::components::skills::SkillBook>(&player_oid)
        .and_then(|b| b.0.get(&skill_id).copied())
}

fn skill_name(world: &World, skill_id: i32, level: i32) -> String {
    world
        .data
        .skill_data
        .get(skill_id, level)
        .map(|s| s.name.clone())
        .unwrap_or_else(|| format!("Skill {skill_id}"))
}

/// The links to the previous and the next page.
fn pager(bypass: &str, index: usize, total: usize) -> String {
    let mut out = String::new();
    if index >= PAGE_SIZE {
        out.push_str(&format!(
            "<tr><td><a action=\"bypass {bypass} {}\">Previous</a></td></tr>",
            index - PAGE_SIZE
        ));
    }
    if total > index + PAGE_SIZE {
        out.push_str(&format!(
            "<tr><td><a action=\"bypass {bypass} {}\">Next</a></td></tr>",
            index + PAGE_SIZE
        ));
    }
    out
}

fn read_page(world: &World, viewer_oid: i32, file: &str) -> String {
    crate::data::htm_cache::read_htm_for(
        world,
        viewer_oid,
        format!("{}{HTML_FOLDER}{file}", world.data.root),
    )
    .unwrap_or_else(|| "<html><body>%list%</body></html>".to_string())
}

/// A click on the seller opens the buff shop. Returns false if the player does not sell
/// buffs.
pub(crate) fn on_action(world: &World, client_id: u32, buyer_oid: i32, seller_oid: i32) -> bool {
    if !world.cfg.sell_buffs.enabled || !is_selling(world, seller_oid) {
        return false;
    }
    send_buff_menu(world, client_id, buyer_oid, seller_oid, 0);
    true
}

/// Ends the buff shop of a player who leaves. Otherwise the player could not open an
/// ordinary store later.
pub(crate) fn clear(world: &mut World, player_oid: i32) {
    if let Some(p) = world.objects.get_component_mut::<Player>(&player_oid) {
        p.selling_buffs = false;
        p.sell_buff_list.clear();
    }
}
