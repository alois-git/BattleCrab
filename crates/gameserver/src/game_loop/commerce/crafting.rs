//! Crafting (G15.7) — port of `instancemanager/RecipeManager` +
//! `handlers/itemhandlers/Recipes` + the `RequestRecipe*` packet family.
//!
//! `AltGameCreation = False` on this dist, so the whole staged multi-pass craft
//! (the `_activeMakers` scheduler, `MagicSkillUse` animation loop, `SetupGauge`,
//! crafting XP/SP, and the HP/MP rest-wait branch) is dead — `maker.run()` runs
//! `finishCrafting()` inline. This module is therefore the *synchronous*
//! `RecipeItemMaker`: check materials + MP/HP + adena, consume them, roll
//! success, reward or send the failure message. `StoreRecipeShopList = False`,
//! so manufacture stores are transient (no persistence).
//!
//! Deferred (identity in the ported set): `Stat.CRAFT_RATE` (success bonus),
//! `Stat.CRAFTING_CRITICAL` (double-output crit) — no item/skill grants either,
//! so they stay `+0`. `Stat.RECIPE_DWARVEN/COMMON` (Expand Dwarven/Common
//! Craft, G19 `EnlargeSlot`) *is* wired — see `learn_recipe`'s limit lookup.

use crate::data::item_data::ADENA_ID;
use crate::data::recipe_data::RecipeList;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers::{
    is_dead, player_name_or_empty, player_of, send_sm_bare_to_client, send_to_client,
    send_to_player,
};
use crate::game_loop::net::broadcast;
use crate::model::components;

use crate::model::inventory::Inventory;
use crate::model::stats::Stat;
use crate::network::client_packets as cp;
use crate::network::server_packets::{
    self as sp, CraftStatus, SmParam, sm_ids, status_update_type,
};
use crate::world::World;

/// `CommonSkill.CREATE_DWARVEN` (172) / `CREATE_COMMON` (1320) — the craft
/// ability skills; the player's level in them is their `getDwarvenCraft` /
/// `getCommonCraft`.
const SKILL_CREATE_DWARVEN: i32 = 172;
const SKILL_CREATE_COMMON: i32 = 1320;
/// `PrivateStoreType.MANUFACTURE` (the CharInfo/UserInfo store byte).
const STORE_TYPE_MANUFACTURE: u8 = 5;
const MAX_WORKSHOP_RECIPES: usize = 20;
/// Key of Titan, Journeyman Ring, Amber Bead and Titan's Powerstone.
const QUEST_RECIPES: [i32; 4] = [314, 315, 316, 322];

// --- small accessors -------------------------------------------------------

/// The player's level in the relevant create-item skill (0 if not known) — Java
/// `getDwarvenCraft` / `getCommonCraft`.
fn craft_skill_level(world: &World, oid: i32, is_dwarven: bool) -> i32 {
    let skill_id = if is_dwarven {
        SKILL_CREATE_DWARVEN
    } else {
        SKILL_CREATE_COMMON
    };
    world
        .objects
        .get_component::<components::skills::SkillBook>(&oid)
        .and_then(|b| b.0.get(&skill_id).copied())
        .unwrap_or(0)
}

fn store_type(world: &World, oid: i32) -> u8 {
    world
        .objects
        .get_component::<crate::model::Player>(&oid)
        .map(|p| p.store_type)
        .unwrap_or(0)
}

fn set_store_type(world: &mut World, oid: i32, ty: u8) {
    if let Some(p) = world
        .objects
        .get_component_mut::<crate::model::Player>(&oid)
    {
        p.store_type = ty;
    }
}

fn vitals(world: &World, oid: i32) -> Option<(f64, i32, f64)> {
    world
        .objects
        .get_component::<components::stats::Vitals>(&oid)
        .map(|v| (v.cur_mp, v.max_mp, v.cur_hp))
}

// --- recipe book -----------------------------------------------------------

/// CT_0 `RequestRecipeBookOpen` + `RecipeManager.requestBookOpen` — send the
/// recipe window for one craft type. Refused while casting (system message)
/// or while a transaction request is waiting on this player's answer (literal
/// message). (The "engaged in manufacturing" guard is moot: crafts finish
/// inline, so no maker is ever active when this arrives.)
pub(crate) fn request_book_open(world: &mut World, client_id: u32, is_dwarven: bool) {
    let Some(oid) = player_of(world, client_id) else {
        return;
    };
    if world
        .objects
        .has_component::<crate::model::components::combat::Casting>(&oid)
    {
        send_to_client(
            world,
            client_id,
            sp::system_message_with(
                sm_ids::A_RECIPE_BOOK_MAY_NOT_BE_USED_WHILE_USING_A_SKILL,
                &[],
            ),
        );
        return;
    }
    // Java `getActiveRequester() != null`: someone's request is on this
    // player's screen.
    if world
        .objects
        .get_component::<crate::model::components::social::PendingRequest>(&oid)
        .is_some_and(|r| r.answerer)
    {
        crate::game_loop::helpers::send_message(
            world,
            client_id,
            "You may not alter your recipe book while trading.",
        );
        return;
    }
    send_recipe_book(world, client_id, oid, is_dwarven);
}

fn send_recipe_book(world: &mut World, client_id: u32, oid: i32, is_dwarven: bool) {
    let (cur_mp, _) = mp_gauge(world, oid);
    let recipes = book_ids(world, oid, is_dwarven);
    send_to_client(
        world,
        client_id,
        sp::recipe_book_item_list(is_dwarven, cur_mp, &recipes),
    );
}

/// `RequestRecipeBookDestroy`: deletes a recipe from the book, together with its
/// shortcuts. Refused while the player's workshop is open.
pub(crate) fn handle_book_destroy(world: &mut World, client_id: u32, recipe_id: i32) {
    let Some(oid) = player_of(world, client_id) else {
        return;
    };
    if is_manufacture_owner(world, oid) {
        send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_MAY_NOT_ALTER_YOUR_RECIPE_BOOK_WHILE_ENGAGED_IN_MANUFACTURING,
        );
        return;
    }
    let Some(recipe) = world.data.recipes.get(recipe_id) else {
        return;
    };
    let (is_dwarven, recipe_item_id) = (recipe.is_dwarven, recipe.recipe_item_id);
    let Some(book) = world
        .objects
        .get_component_mut::<components::commerce::RecipeBook>(&oid)
        .filter(|b| b.contains(recipe_id))
    else {
        return;
    };
    book.dwarven.retain(|&id| id != recipe_id);
    book.common.retain(|&id| id != recipe_id);
    if let Some(store) = world
        .objects
        .get_component_mut::<components::commerce::ManufactureStore>(&oid)
    {
        store.items.retain(|&(id, _)| id != recipe_id);
    }
    crate::game_loop::client::shortcuts::delete_recipe_shortcuts(world, client_id, oid, recipe_id);
    send_to_client(
        world,
        client_id,
        sp::system_message_with(
            sm_ids::S1_HAS_BEEN_DELETED,
            &[SmParam::ItemName(recipe_item_id)],
        ),
    );
    send_recipe_book(world, client_id, oid, is_dwarven);
}

fn book_ids(world: &World, oid: i32, is_dwarven: bool) -> Vec<i32> {
    world
        .objects
        .get_component::<components::commerce::RecipeBook>(&oid)
        .map(|b| {
            if is_dwarven {
                b.dwarven.clone()
            } else {
                b.common.clone()
            }
        })
        .unwrap_or_default()
}

// --- recipe learning (item handler `Recipes`) ------------------------------

/// Port of `handlers/itemhandlers/Recipes.useItem`: register the recipe the
/// used item teaches (craft-ability / level / limit / duplicate gates), consume
/// the item on success.
pub(crate) fn learn_recipe(world: &mut World, client_id: u32, object_id: i32, item_object_id: i32) {
    let send = |world: &World, msg: i16, params: &[SmParam]| {
        send_to_client(world, client_id, sp::system_message_with(msg, params));
    };

    if !world.cfg.character.crafting_enabled {
        return;
    }

    let item_id = {
        let Some(inv) = world.objects.get_component::<Inventory>(&object_id) else {
            return;
        };
        let Some(item) = inv.by_object_id(item_object_id) else {
            return;
        };
        item.item_id
    };
    let Some(recipe) = world.data.recipes.by_recipe_item_id(item_id).cloned() else {
        return;
    };

    // Already registered?
    if world
        .objects
        .get_component::<components::commerce::RecipeBook>(&object_id)
        .is_some_and(|b| b.contains(recipe.id))
    {
        send(world, sm_ids::THAT_RECIPE_IS_ALREADY_REGISTERED, &[]);
        return;
    }

    let craft_level = craft_skill_level(world, object_id, recipe.is_dwarven);
    let (limit, book_len) = {
        let book = world
            .objects
            .get_component::<components::commerce::RecipeBook>(&object_id);
        let (stat, base, len) = if recipe.is_dwarven {
            (
                Stat::RecipeDwarven,
                world.cfg.character.dwarf_recipe_limit,
                book.map(|b| b.dwarven.len()).unwrap_or(0),
            )
        } else {
            (
                Stat::RecipeCommon,
                world.cfg.character.common_recipe_limit,
                book.map(|b| b.common.len()).unwrap_or(0),
            )
        };
        // Expand Dwarven/Common Craft (1368/1369, `EnlargeSlot`): the base
        // config limit plus whatever the learned passive raises it to.
        let limit = match world
            .objects
            .get_component::<components::stats::StatModifiers>(&object_id)
        {
            Some(mods) => crate::model::stat_finalize::finalize(mods, stat, base as f64) as i32,
            None => base,
        };
        (limit, len)
    };

    // `hasDwarvenCraft` / `hasCommonCraft`: the create-item skill (level ≥ 1).
    if craft_level < 1 {
        send(
            world,
            sm_ids::THE_RECIPE_CANNOT_BE_REGISTERED_YOU_DO_NOT_HAVE_THE_ABILITY_TO_CREATE_ITEMS,
            &[],
        );
        return;
    }
    if is_manufacture_owner(world, object_id) {
        send(
            world,
            sm_ids::YOU_MAY_NOT_ALTER_YOUR_RECIPE_BOOK_WHILE_ENGAGED_IN_MANUFACTURING,
            &[],
        );
        return;
    }
    if recipe.level > craft_level {
        send(
            world,
            sm_ids::YOUR_CREATE_ITEM_LEVEL_IS_TOO_LOW_TO_REGISTER_THIS_RECIPE,
            &[],
        );
        return;
    }
    if book_len as i32 >= limit {
        send(
            world,
            sm_ids::UP_TO_S1_RECIPES_CAN_BE_REGISTERED,
            &[SmParam::Int(limit)],
        );
        return;
    }

    // Register (memory-first; persists on the next flush).
    if let Some(book) = world
        .objects
        .get_component_mut::<components::commerce::RecipeBook>(&object_id)
    {
        if recipe.is_dwarven {
            book.dwarven.push(recipe.id);
        } else {
            book.common.push(recipe.id);
        }
    } else {
        let mut book = components::commerce::RecipeBook::default();
        if recipe.is_dwarven {
            book.dwarven.push(recipe.id);
        } else {
            book.common.push(recipe.id);
        }
        world.objects.add_components(&object_id, book);
    }

    // Consume the recipe item + notify.
    if let Some(destroyed) =
        inventory::remove_inventory_item_change(world, object_id, item_object_id, 1)
    {
        inventory::send_inventory_update(world, object_id, vec![destroyed]);
    }
    send(
        world,
        sm_ids::S1_HAS_BEEN_ADDED,
        &[SmParam::ItemName(item_id)],
    );
}

// --- self-craft ------------------------------------------------------------

/// `RequestRecipeItemMakeInfo` — (re)open the self-craft "make" window.
pub(crate) fn handle_make_info(world: &mut World, client_id: u32, id: i32) {
    let Some(oid) = player_of(world, client_id) else {
        return;
    };
    let Some(is_dwarven) = world.data.recipes.get(id).map(|r| r.is_dwarven) else {
        return;
    };
    let (cur_mp, max_mp) = mp_gauge(world, oid);
    send_to_client(
        world,
        client_id,
        sp::recipe_item_make_info(id, is_dwarven, cur_mp, max_mp, CraftStatus::NothingTried),
    );
}

/// `RequestRecipeItemMakeSelf` — craft one of the player's own recipes.
pub(crate) fn handle_make_self(world: &mut World, client_id: u32, id: i32) {
    let Some(oid) = player_of(world, client_id) else {
        return;
    };
    if crate::game_loop::commerce::trade::is_trading(world, oid) {
        crate::game_loop::helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::AN_ITEM_MAY_NOT_BE_CREATED_WHILE_ENGAGED_IN_TRADING,
            &[],
        );
        return;
    }
    // Java: refuse while running a store or mid-craft. Crafts finish inline, so
    // only the store guard is observable here.
    if store_type(world, oid) != 0 {
        crate::game_loop::helpers::send_message(
            world,
            client_id,
            "You cannot create items while trading.",
        );
        return;
    }
    if is_fighting(world, oid) {
        send_sm_bare_to_client(world, client_id, NOT_DURING_A_FIGHT);
        return;
    }
    do_craft(
        world,
        CraftOrder {
            crafter: oid,
            customer: oid,
            customer_client: client_id,
            recipe_id: id,
            price: 0,
        },
    );
}

const NOT_DURING_A_FIGHT: i16 =
    sm_ids::WHILE_YOU_ARE_ENGAGED_IN_COMBAT_YOU_CANNOT_OPERATE_A_PRIVATE_STORE_OR_PRIVATE_WORKSHOP;

/// In a duel, or in combat unless `CraftingInCombat` allows that.
fn is_fighting(world: &World, player: i32) -> bool {
    crate::game_loop::combat::duel::is_in_duel(world, player)
        || (!world.cfg.character.crafting_in_combat
            && crate::game_loop::combat::has_attack_stance(world, player))
}

// --- manufacture store -----------------------------------------------------

/// Whether the player may open a workshop now. Tells them why not.
pub(crate) fn may_open_workshop(world: &World, client_id: u32, oid: i32) -> bool {
    use crate::game_loop::combat;
    let is_flagged = world
        .objects
        .get_component::<components::combat::PvpState>(&oid)
        .is_some_and(|s| s.flag != 0);
    let refusal = if crate::game_loop::activities::fishing::is_fishing(world, oid) {
        Some(sm_ids::YOU_CANNOT_DO_THAT_WHILE_FISHING_3)
    } else if is_flagged
        || combat::has_attack_stance(world, oid)
        || combat::duel::is_in_duel(world, oid)
    {
        Some(NOT_DURING_A_FIGHT)
    } else if is_casting(world, oid) {
        Some(sm_ids::A_PRIVATE_STORE_MAY_NOT_BE_OPENED_WHILE_USING_A_SKILL)
    } else if crate::game_loop::commerce::private_store::in_no_store_zone(world, oid) {
        Some(sm_ids::YOU_CANNOT_OPEN_A_PRIVATE_WORKSHOP_HERE)
    } else {
        None
    };
    if let Some(message) = refusal {
        send_sm_bare_to_client(world, client_id, message);
        return false;
    }
    crate::game_loop::commerce::private_store::can_open_private_store(world, client_id, oid)
}

fn is_casting(world: &World, oid: i32) -> bool {
    world
        .objects
        .has_component::<components::combat::Casting>(&oid)
}

/// Opens the setup window. It shows the recipes and prices of the player's last
/// workshop. The dwarven window lists the common recipes for a player without the
/// Create Item skill.
pub(crate) fn send_manage_list(world: &mut World, client_id: u32, oid: i32, is_dwarven: bool) {
    workshop_mut(world, oid).is_dwarven = is_dwarven;
    let dwarven_book = is_dwarven && craft_skill_level(world, oid, true) >= 1;
    let recipes = book_ids(world, oid, dwarven_book);
    let store = store_items_of_kind(world, oid, is_dwarven);
    let mp = mp_gauge(world, oid);
    send_to_client(
        world,
        client_id,
        sp::recipe_shop_manage_list(is_dwarven, mp, &recipes, &store),
    );
}

/// The player's workshop list, open or not. A new one is empty.
fn workshop_mut(world: &mut World, oid: i32) -> &mut components::commerce::ManufactureStore {
    if !world
        .objects
        .has_component::<components::commerce::ManufactureStore>(&oid)
    {
        world
            .objects
            .add_components(&oid, components::commerce::ManufactureStore::default());
    }
    world
        .objects
        .get_component_mut(&oid)
        .expect("added just above")
}

/// `RequestRecipeShopMessageSet` — set the store title (Java `setStoreName`,
/// stored on the player across store types; here on the `ManufactureStore`).
pub(crate) fn handle_message_set(world: &mut World, client_id: u32, name: String) {
    let Some(oid) = player_of(world, client_id) else {
        return;
    };
    const MAX_MSG_LENGTH: usize = 29;
    if name.chars().count() > MAX_MSG_LENGTH {
        return;
    }
    workshop_mut(world, oid).title = name;
}

/// `RequestRecipeShopListSet` — activate the manufacture store with the given
/// recipe/price lines (each validated against the seller's book).
pub(crate) fn handle_list_set(
    world: &mut World,
    client_id: u32,
    lines: Vec<cp::commerce::ManufactureLine>,
) {
    let Some(oid) = player_of(world, client_id) else {
        return;
    };
    if crate::game_loop::commerce::trade::is_trading(world, oid) {
        crate::game_loop::helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::AN_ITEM_MAY_NOT_BE_CREATED_WHILE_ENGAGED_IN_TRADING,
            &[],
        );
        return;
    }
    if let Some(refusal) = refused_list(world, oid, &lines) {
        if let Some((message, params)) = refusal {
            send_to_client(world, client_id, sp::system_message_with(message, &params));
        }
        back_to_setup(world, client_id, oid);
        return;
    }
    if !may_open_workshop(world, client_id, oid) {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        back_to_setup(world, client_id, oid);
        return;
    }

    let store = workshop_mut(world, oid);
    store.items = lines.iter().map(|l| (l.recipe_id, l.cost)).collect();
    let title = store.title.clone();
    set_store_type(world, oid, STORE_TYPE_MANUFACTURE);
    // Java `sitDown()`s the manufacturer — a shop owner sits behind their
    // wares, and `standUp` refuses while the store is open, so they stay put
    // until they close it.
    crate::game_loop::character::sit_stand::sit_down(world, oid);
    crate::game_loop::character::player_info::broadcast_user_info(world, oid);
    broadcast::broadcast_including_self(world, oid, &sp::recipe_shop_msg(oid, &title));
}

type Message = (i16, Vec<SmParam>);

/// Why the list cannot be offered: `None` if it can, `Some(None)` if there is no
/// message for the reason.
fn refused_list(
    world: &World,
    oid: i32,
    lines: &[cp::commerce::ManufactureLine],
) -> Option<Option<Message>> {
    if lines.is_empty() {
        return Some(Some((sm_ids::NO_RECIPES_HAVE_BEEN_REGISTERED, Vec::new())));
    }
    if lines.len() > MAX_WORKSHOP_RECIPES {
        let limit = SmParam::Int(MAX_WORKSHOP_RECIPES as i32);
        return Some(Some((
            sm_ids::UP_TO_S1_RECIPES_CAN_BE_REGISTERED,
            vec![limit],
        )));
    }
    if lines
        .iter()
        .any(|l| l.cost < 1 || QUEST_RECIPES.contains(&l.recipe_id))
    {
        return Some(Some((sm_ids::THE_RECIPE_IS_INCORRECT, Vec::new())));
    }
    let book = world
        .objects
        .get_component::<components::commerce::RecipeBook>(&oid);
    let knows_all = book.is_some_and(|b| lines.iter().all(|l| b.contains(l.recipe_id)));
    (!knows_all).then_some(None)
}

/// Shows the setup window again. A workshop that was open is closed.
fn back_to_setup(world: &mut World, client_id: u32, oid: i32) {
    if is_manufacture_owner(world, oid) {
        close_workshop(world, oid);
    }
    let is_dwarven = workshop_mut(world, oid).is_dwarven;
    send_manage_list(world, client_id, oid, is_dwarven);
}

/// CT_0 `RequestRecipeShopManageQuit` — close the manufacture store: store
/// type NONE, `broadcastUserInfo`, then stand up.
pub(crate) fn handle_manage_quit(world: &mut World, client_id: u32) {
    let Some(oid) = player_of(world, client_id) else {
        return;
    };
    close_workshop(world, oid);
}

fn close_workshop(world: &mut World, oid: i32) {
    set_store_type(world, oid, 0);
    crate::game_loop::character::player_info::broadcast_user_info(world, oid);
    crate::game_loop::character::sit_stand::stand_up(world, oid);
    crate::game_loop::commerce::offline_trade::on_store_type_cleared(world, oid);
}

/// A customer clicked a manufacture-store owner (`Action`): show their list.
pub(crate) fn open_sell_list(world: &mut World, client_id: u32, buyer: i32, manufacturer: i32) {
    if store_type(world, manufacturer) != STORE_TYPE_MANUFACTURE {
        return;
    }
    let (cur_mp, max_mp) = mp_gauge(world, manufacturer);
    let store = current_store_items(world, manufacturer);
    send_to_client(
        world,
        client_id,
        sp::recipe_shop_sell_list(
            manufacturer,
            cur_mp,
            max_mp,
            inventory::adena(world, buyer),
            &store,
        ),
    );
}

/// `(curMp as int, maxMp)` — the crafter's MP gauge, as every recipe packet in
/// this file carries it.
///
/// Java reads `getCurrentMp()` / `getMaxMp()` off the *manufacturer*, who is
/// not always the packet's recipient: a customer browsing a private workshop
/// sees the shop owner's MP, because that is what limits what can be crafted.
///
/// `(0, 0)` when the object has left the world — the packet still goes out, and
/// an empty gauge is what Java's null-safe path draws.
fn mp_gauge(world: &World, oid: i32) -> (i32, i32) {
    world
        .objects
        .get_component::<components::stats::Vitals>(&oid)
        .map(|v| (v.cur_mp as i32, v.max_mp))
        .unwrap_or((0, 0))
}

/// `RequestRecipeShopMakeInfo`: a customer opens one recipe of a workshop.
pub(crate) fn handle_shop_make_info(
    world: &mut World,
    client_id: u32,
    shop_oid: i32,
    recipe_id: i32,
) {
    if tells_that_the_workshop_is_closed(world, client_id, shop_oid) {
        return;
    }
    let Some(price) = price_of(world, shop_oid, recipe_id) else {
        return;
    };
    let mp = mp_gauge(world, shop_oid);
    send_to_client(
        world,
        client_id,
        sp::recipe_shop_item_info(shop_oid, recipe_id, mp, CraftStatus::NothingTried, price),
    );
}

fn tells_that_the_workshop_is_closed(world: &World, client_id: u32, shop_oid: i32) -> bool {
    let is_closed = !is_manufacture_owner(world, shop_oid);
    if is_closed {
        send_sm_bare_to_client(world, client_id, sm_ids::PRIVATE_STORE_ALREADY_CLOSED);
    }
    is_closed
}

/// The price of a recipe in the player's workshop.
fn price_of(world: &World, manufacturer: i32, recipe_id: i32) -> Option<i64> {
    world
        .objects
        .get_component::<components::commerce::ManufactureStore>(&manufacturer)?
        .items
        .iter()
        .find(|&&(id, _)| id == recipe_id)
        .map(|&(_, price)| price)
}

/// `RequestRecipeShopMakeItem` — a customer buys a craft from a manufacturer.
pub(crate) fn handle_shop_make_item(
    world: &mut World,
    client_id: u32,
    order: cp::commerce::WorkshopOrder,
) {
    let cp::commerce::WorkshopOrder {
        manufacturer,
        recipe_id,
        price_seen,
    } = order;
    let Some(buyer) = player_of(world, client_id) else {
        return;
    };
    if crate::game_loop::commerce::trade::is_trading(world, buyer) {
        crate::game_loop::helpers::send_sm_and_action_failed(
            world,
            client_id,
            sm_ids::AN_ITEM_MAY_NOT_BE_CREATED_WHILE_ENGAGED_IN_TRADING,
            &[],
        );
        return;
    }
    // `player.isInStoreMode()` — the customer can't be running a store.
    if store_type(world, buyer) != 0 {
        crate::game_loop::helpers::send_message(
            world,
            client_id,
            "You cannot create items while trading.",
        );
        return;
    }
    if buyer == manufacturer || tells_that_the_workshop_is_closed(world, client_id, manufacturer) {
        return;
    }
    if is_fighting(world, buyer) || is_fighting(world, manufacturer) {
        send_sm_bare_to_client(world, client_id, NOT_DURING_A_FIGHT);
        return;
    }
    // `Util.checkIfInRange(150, player, manufacturer, true)`.
    if !crate::geo::distance::within_3d_collision(world, buyer, manufacturer, 150.0) {
        return;
    }
    let Some(price) = price_of(world, manufacturer, recipe_id).filter(|&p| p == price_seen) else {
        send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::THE_OWNER_OF_THE_PRIVATE_MANUFACTURING_STORE_HAS_CHANGED_THE_PRICE_FOR_CREATING_THIS_ITEM_PLEASE_CHECK_THE_NEW_PRICE_BEFORE_TRYING_AGAIN,
        );
        return;
    };
    do_craft(
        world,
        CraftOrder {
            crafter: manufacturer,
            customer: buyer,
            customer_client: client_id,
            recipe_id,
            price,
        },
    );
}

// --- the synchronous RecipeItemMaker --------------------------------------

/// Who makes what for whom. The crafter gives the recipe and the MP, the customer the
/// materials and the adena. They are the same player when nobody else is involved.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CraftOrder {
    crafter: i32,
    customer: i32,
    customer_client: u32,
    recipe_id: i32,
    price: i64,
}

impl CraftOrder {
    fn is_paid(&self) -> bool {
        self.crafter != self.customer && self.price > 0
    }
}

/// Checks everything, then uses up the materials and rolls for success.
fn do_craft(world: &mut World, order: CraftOrder) {
    let Some(recipe) = world.data.recipes.get(order.recipe_id).cloned() else {
        return;
    };
    let CraftOrder {
        crafter, customer, ..
    } = order;
    // The crafter must actually hold this recipe; a request for a recipe not
    // in the book punishes the requester (Java `RecipeManager`).
    if !world
        .objects
        .get_component::<components::commerce::RecipeBook>(&crafter)
        .is_some_and(|b| b.contains(recipe.id))
    {
        crate::game_loop::moderation::punishment::illegal_action(
            world,
            customer,
            &format!("Player {customer} sent a false recipe id."),
        );
        return;
    }
    if let Some(refusal) = refused_craft(world, &order, &recipe) {
        if let Some((message, params)) = refusal {
            send_to_client(
                world,
                order.customer_client,
                sp::system_message_with(message, &params),
            );
        }
        crate::game_loop::helpers::send_action_failed(world, order.customer_client);
        show_craft_status(world, &order, recipe.is_dwarven, CraftStatus::NothingTried);
        return;
    }

    // --- all checks passed ---

    // `Config.ALT_GAME_CREATION`: the staged multi-pass craft takes over —
    // materials are "equipped" in per-pass grabs with the create-skill
    // animation and gauge, stat use is paid per pass, and the settle runs
    // when the last grab lands (Java `RecipeItemMaker.run`).
    if world.cfg.character.alt_game_creation {
        staged_start(world, order, &recipe);
        return;
    }

    // Reduce the crafter's MP/HP + StatusUpdate.
    if recipe.mp_use > 0 || recipe.hp_use > 0 {
        if let Some(v) = world
            .objects
            .get_component_mut::<components::stats::Vitals>(&crafter)
        {
            v.cur_mp = (v.cur_mp - recipe.mp_use as f64).max(0.0);
            v.cur_hp = (v.cur_hp - recipe.hp_use as f64).max(1.0);
        }
        send_crafter_mp(world, crafter);
    }

    settle_and_reward(world, order, &recipe);
}

/// Why the craft cannot start: `None` if it can, `Some(None)` if there is no message
/// for the reason. Nothing is used up yet.
fn refused_craft(
    world: &World,
    order: &CraftOrder,
    recipe: &RecipeList,
) -> Option<Option<Message>> {
    use crate::game_loop::client::actions::is_alike_dead;
    let &CraftOrder {
        crafter,
        customer,
        price,
        ..
    } = order;
    let because = |message: i16| Some(Some((message, Vec::new())));
    if is_alike_dead(world, crafter) || is_alike_dead(world, customer) {
        return Some(None);
    }
    if is_casting(world, crafter) || is_casting(world, customer) {
        return because(sm_ids::A_RECIPE_BOOK_MAY_NOT_BE_USED_WHILE_USING_A_SKILL);
    }
    if recipe.ingredients.is_empty()
        || recipe.level > craft_skill_level(world, crafter, recipe.is_dwarven)
    {
        return Some(None);
    }
    if let Some(message) = no_place_for_product(world, customer, recipe) {
        return because(message);
    }
    if order.is_paid() {
        if inventory::adena(world, customer) < price {
            return because(sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA);
        }
        if inventory::adena(world, crafter) + price > world.cfg.character.max_adena {
            return because(sm_ids::YOU_FAILED_AT_MIXING_THE_ITEM);
        }
    }
    if let Some((item_id, missing)) = missing_material(world, customer, recipe) {
        return Some(Some((
            sm_ids::YOU_ARE_MISSING_S2_S1_REQUIRED_TO_CREATE_THAT,
            vec![SmParam::ItemName(item_id), SmParam::Long(missing)],
        )));
    }
    // The last HP cannot be used up, the last MP can.
    let (cur_mp, _, cur_hp) = vitals(world, crafter)?;
    if recipe.mp_use > 0 && cur_mp < f64::from(recipe.mp_use) {
        return because(sm_ids::NOT_ENOUGH_MP);
    }
    if recipe.hp_use > 0 && cur_hp <= f64::from(recipe.hp_use) {
        return because(sm_ids::NOT_ENOUGH_HP);
    }
    None
}

/// The message when the product is too heavy for the customer or needs more slots
/// than are free.
fn no_place_for_product(world: &World, customer: i32, recipe: &RecipeList) -> Option<i16> {
    use crate::game_loop::stats::weight;
    let product = world.data.item_data.get(recipe.item_id)?;
    let count = i64::from(recipe.count);
    if !weight::validate_weight(world, customer, i64::from(product.weight) * count) {
        return Some(sm_ids::YOU_HAVE_EXCEEDED_THE_WEIGHT_LIMIT);
    }
    let slots = weight::slots_needed(world, customer, recipe.item_id, count);
    let has_room = product.is_quest_item || weight::validate_capacity(world, customer, slots);
    (!has_room).then_some(sm_ids::YOUR_INVENTORY_IS_FULL)
}

/// The first material that the customer has too little of, and how many are missing.
fn missing_material(world: &World, customer: i32, recipe: &RecipeList) -> Option<(i32, i64)> {
    let inventory = world.objects.get_component::<Inventory>(&customer);
    recipe.ingredients.iter().find_map(|&(item_id, needed)| {
        let held = inventory.map_or(0, |i| i.count_of(item_id));
        (held < needed).then_some((item_id, needed - held))
    })
}

/// One player's staged craft in flight (Java `RecipeItemMaker` under
/// `_activeMakers`). Component on the **crafter**; its presence IS Java's
/// `isCrafting()` — which is what the logout gate observes.
#[derive(bevy_ecs::component::Component, Debug, Clone)]
pub struct ActiveCraft {
    order: CraftOrder,
    /// The material units still to "equip", as `(item_id, remaining)` — Java's
    /// `TempItem` list.
    pub remaining: Vec<(i32, i64)>,
    /// `_creationPasses` — per-pass stat use divides by this.
    pub passes: i32,
    /// `_itemGrab` — units consumed per pass (skill level × GIM).
    pub item_grab: i64,
    /// The last pass delay in ms (`_delay`), reused by the finish gauge.
    pub delay_ms: i32,
}

/// Java `RecipeItemMaker`'s ALT branch of the constructor + `_activeMakers`
/// registration: compute the grab size and pass count, park the session on
/// the crafter, and schedule the first pass (Java `ThreadPool.schedule(maker,
/// 100)`).
fn staged_start(world: &mut World, order: CraftOrder, recipe: &RecipeList) {
    let crafter = order.crafter;
    // Java refuses a second craft while one runs (`_activeMakers.containsKey`
    // → "You are busy creating").
    if world.objects.has_component::<ActiveCraft>(&crafter) {
        send_to_client(
            world,
            order.customer_client,
            sp::system_message_with(
                sm_ids::YOU_MAY_NOT_ALTER_YOUR_RECIPE_BOOK_WHILE_ENGAGED_IN_MANUFACTURING,
                &[],
            ),
        );
        return;
    }
    let skill_level = craft_skill_level(world, crafter, recipe.is_dwarven);
    // `calculateAltStatChange`: grab = skill level × GIM; passes = ceil.
    let item_grab = i64::from(skill_level.max(1)) * i64::from(recipe.alt_gim.max(1));
    let total: i64 = recipe.ingredients.iter().map(|&(_, n)| n).sum();
    let passes = ((total + item_grab - 1) / item_grab).max(1) as i32;
    world.objects.add_components(
        &crafter,
        ActiveCraft {
            order,
            remaining: recipe.ingredients.clone(),
            passes,
            item_grab,
            delay_ms: 0,
        },
    );
    show_craft_status(world, &order, recipe.is_dwarven, CraftStatus::Succeeded);
    world.scheduler.schedule(
        world.tick + 1,
        crate::scheduler::ScheduledTask::CraftPass {
            crafter_oid: crafter,
        },
    );
}

/// One staged pass (Java `RecipeItemMaker.run`'s ALT arm): pay the per-pass
/// stat use (waiting on the gauge when HP/MP are short), grab up to
/// `item_grab` material units with the "equipped" message, and either animate
/// into the next pass or glide the gauge into the finish.
pub(crate) fn handle_craft_pass(world: &mut World, crafter: i32) {
    let Some(session) = world
        .objects
        .get_component::<ActiveCraft>(&crafter)
        .cloned()
    else {
        return; // aborted (Java's "Item creation aborted" fires on the abort itself)
    };
    let Some(recipe) = world.data.recipes.get(session.order.recipe_id).cloned() else {
        world.objects.remove_component::<ActiveCraft>(&crafter);
        return;
    };
    // `calculateStatUse(isWait = true, isReduce = true)` — per-pass share.
    let (mp_share, hp_share) = (
        f64::from(recipe.mp_use) / f64::from(session.passes),
        f64::from(recipe.hp_use) / f64::from(session.passes),
    );
    let Some((cur_mp, _, cur_hp)) = vitals(world, crafter) else {
        world.objects.remove_component::<ActiveCraft>(&crafter);
        return;
    };
    if (recipe.mp_use > 0 && cur_mp < mp_share) || (recipe.hp_use > 0 && cur_hp <= hp_share) {
        // Short on HP/MP: rest — gauge + retry after the same delay, nothing
        // consumed (Java's isWait branch).
        send_to_player(
            world,
            crafter,
            sp::setup_gauge(crafter, 0, session.delay_ms),
        );
        world.scheduler.schedule(
            world.tick + 1 + crate::scheduler::ms_to_ticks(session.delay_ms),
            crate::scheduler::ScheduledTask::CraftPass {
                crafter_oid: crafter,
            },
        );
        return;
    }
    if let Some(v) = world
        .objects
        .get_component_mut::<components::stats::Vitals>(&crafter)
    {
        v.cur_mp = (v.cur_mp - mp_share).max(0.0);
        v.cur_hp = (v.cur_hp - hp_share).max(1.0);
    }
    send_crafter_mp(world, crafter);

    // `grabSomeItems`: consume up to item_grab units off the temp list.
    let mut grab = session.item_grab;
    let mut remaining = session.remaining.clone();
    while grab > 0 && !remaining.is_empty() {
        let (item_id, qty) = remaining[0];
        let take = qty.min(grab);
        if qty - take <= 0 {
            remaining.remove(0);
        } else {
            remaining[0] = (item_id, qty - take);
        }
        grab -= take;
        if session.order.customer == crafter {
            send_to_player(
                world,
                crafter,
                sp::system_message_with(
                    sm_ids::EQUIPPED_S1_S2,
                    &[SmParam::Long(take), SmParam::ItemName(item_id)],
                ),
            );
        }
    }

    // Delay = speed × the create skill's reuse (Java `getReuseTime(_skill)`).
    let skill_id = if recipe.is_dwarven {
        SKILL_CREATE_DWARVEN
    } else {
        SKILL_CREATE_COMMON
    };
    let skill_level = craft_skill_level(world, crafter, recipe.is_dwarven);
    let reuse_ms = world
        .data
        .skill_data
        .get(skill_id, skill_level.max(1))
        .map(|sk| sk.reuse_delay)
        .unwrap_or(0);
    let delay_ms = (world.cfg.character.alt_game_creation_speed * f64::from(reuse_ms)) as i32;

    let done = remaining.is_empty();
    if let Some(sess) = world.objects.get_component_mut::<ActiveCraft>(&crafter) {
        sess.remaining = remaining;
        sess.delay_ms = delay_ms;
    }
    if !done {
        // The crafting animation + gauge, then the next pass.
        let pos = world
            .objects
            .get_component::<crate::model::components::space::Position>(&crafter)
            .map(|p| (crafter, p.x, p.y, p.z))
            .unwrap_or((crafter, 0, 0, 0));
        let msu = sp::magic_skill_use_raw(pos, pos, skill_id, skill_level, delay_ms);
        broadcast::broadcast_including_self(world, crafter, &msu);
        send_to_player(world, crafter, sp::setup_gauge(crafter, 0, delay_ms));
        world.scheduler.schedule(
            world.tick + 1 + crate::scheduler::ms_to_ticks(delay_ms),
            crate::scheduler::ScheduledTask::CraftPass {
                crafter_oid: crafter,
            },
        );
    } else {
        // Last grab: gauge out, then settle (Java sleeps `_delay` and calls
        // `finishCrafting`).
        send_to_player(world, crafter, sp::setup_gauge(crafter, 0, delay_ms));
        world.scheduler.schedule(
            world.tick + 1 + crate::scheduler::ms_to_ticks(delay_ms),
            crate::scheduler::ScheduledTask::CraftFinish {
                crafter_oid: crafter,
            },
        );
    }
}

/// The staged finish: drop the session and run the shared settle. Stat use
/// was already paid per pass, so this is fee → materials → roll → reward —
/// and on success the ALT XP/SP award (Java `rewardPlayer`'s alt tail).
pub(crate) fn handle_craft_finish(world: &mut World, crafter: i32) {
    let Some(session) = world
        .objects
        .get_component::<ActiveCraft>(&crafter)
        .cloned()
    else {
        return;
    };
    world.objects.remove_component::<ActiveCraft>(&crafter);
    let Some(recipe) = world.data.recipes.get(session.order.recipe_id).cloned() else {
        return;
    };
    // Re-verify the materials are still there (Java's `listItems(true)` after
    // the passes — "handle possible cheaters here").
    let order = session.order;
    let is_adena_gone = order.is_paid() && inventory::adena(world, order.customer) < order.price;
    if is_adena_gone || missing_material(world, order.customer, &recipe).is_some() {
        return;
    }
    settle_and_reward(world, order, &recipe);
}

/// Java `Player.isCrafting()` — a staged craft is in flight. The logout gate
/// reads this; the inline mode never exposes it (the craft finishes within
/// its own packet).
pub(crate) fn is_crafting(world: &World, player_oid: i32) -> bool {
    world.objects.has_component::<ActiveCraft>(&player_oid)
}

/// The shared settle (Java `finishCrafting` minus the stat use, which each
/// mode pays its own way): fee, materials, the success roll, reward or
/// failure messages, make-info + inventory refresh.
fn settle_and_reward(world: &mut World, order: CraftOrder, recipe: &RecipeList) {
    let CraftOrder {
        crafter,
        customer,
        customer_client,
        price,
        ..
    } = order;
    let sm_customer = |world: &World, msg: i16, params: &[SmParam]| {
        send_to_client(world, customer_client, sp::system_message_with(msg, params));
    };
    // Pay the manufacture fee (customer → crafter).
    if order.is_paid() {
        if let Some(inv) = world.objects.get_component_mut::<Inventory>(&customer) {
            inv.remove_item(ADENA_ID, price);
        }
        inventory::add_inventory_item(world, crafter, ADENA_ID, price);
    }

    // Consume materials from the customer + disappear messages.
    for &(item_id, need) in &recipe.ingredients {
        if let Some(inv) = world.objects.get_component_mut::<Inventory>(&customer) {
            inv.remove_item(item_id, need);
        }
        if need > 1 {
            sm_customer(
                world,
                sm_ids::S2_S1_HAS_DISAPPEARED,
                &[SmParam::ItemName(item_id), SmParam::Long(need)],
            );
        } else {
            sm_customer(
                world,
                sm_ids::S1_HAS_DISAPPEARED,
                &[SmParam::ItemName(item_id)],
            );
        }
    }

    // Roll success (`Rnd.get(100) < successRate`, `CRAFT_RATE` = 0 here).
    let success = world.roll(100) < recipe.success_rate;
    if success {
        reward(world, crafter, customer, customer_client, recipe, price);
    } else if crafter != customer {
        // Cross-player failure messages.
        send_to_player(
            world,
            crafter,
            sp::system_message_with(
                sm_ids::THE_ATTEMPT_TO_CREATE_S2_FOR_S1_AT_THE_PRICE_OF_S3_ADENA_HAS_FAILED,
                &[
                    SmParam::PlayerName(player_name_or_empty(world, customer)),
                    SmParam::ItemName(recipe.item_id),
                    SmParam::Long(price),
                ],
            ),
        );
        sm_customer(
            world,
            sm_ids::S1_HAS_FAILED_TO_CREATE_S2_AT_THE_PRICE_OF_S3_ADENA,
            &[
                SmParam::PlayerName(player_name_or_empty(world, crafter)),
                SmParam::ItemName(recipe.item_id),
                SmParam::Long(price),
            ],
        );
    } else {
        sm_customer(world, sm_ids::YOU_FAILED_AT_MIXING_THE_ITEM, &[]);
    }

    // The result shows how many of the product the client knows of, so the items go
    // first.
    inventory::send_inventory_item_list(world, customer);
    if order.is_paid() {
        inventory::send_inventory_item_list(world, crafter);
    }
    let status = if success {
        CraftStatus::Succeeded
    } else {
        CraftStatus::Failed
    };
    show_craft_status(world, &order, recipe.is_dwarven, status);
}

/// `rewardPlayer` (`!ALT_GAME_CREATION` slice — no XP/SP): produce the item,
/// rolling the masterwork rare when the recipe has one.
fn reward(
    world: &mut World,
    crafter: i32,
    customer: i32,
    customer_client: u32,
    recipe: &RecipeList,
    price: i64,
) {
    let mut item_id = recipe.item_id;
    let mut count = recipe.count;
    // Masterwork: `(rareProdId != -1) && (rareProdId == itemId || CRAFT_MASTERWORK)`
    // then `Rnd.get(100) <= rarity`.
    if let Some(rare) = recipe.rare
        && (rare.item_id == item_id || world.cfg.character.craft_masterwork)
        && world.roll(100) <= rare.rarity
    {
        item_id = rare.item_id;
        count = rare.count;
    }

    inventory::add_inventory_item(world, customer, item_id, count as i64);
    // `rewardPlayer`'s ALT_GAME_CREATION tail: the crafter earns XP/SP scaled
    // by the recipe level, the rare production, and the creation-speed knobs.
    if world.cfg.character.alt_game_creation {
        let cfgc = &world.cfg.character;
        let mut exp = recipe.alt_exp.unwrap_or_else(|| {
            let reference = world
                .data
                .item_data
                .get(item_id)
                .map(|t| t.price)
                .unwrap_or(0);
            reference * i64::from(count) / i64::from(recipe.level.max(1))
        });
        let mut sp = recipe.alt_sp.unwrap_or(exp / 10);
        if recipe.rare.is_some_and(|r| r.item_id == item_id) {
            exp = (exp as f64 * cfgc.alt_game_creation_rare_xpsp_rate) as i64;
            sp = (sp as f64 * cfgc.alt_game_creation_rare_xpsp_rate) as i64;
        }
        let (mut exp, mut sp) = (exp.max(0), sp.max(0));
        // Crafting under-level recipes decays the reward 4× per level over.
        let skill_level = craft_skill_level(world, crafter, recipe.is_dwarven);
        for _ in recipe.level..skill_level {
            exp /= 4;
            sp /= 4;
        }
        let exp = exp as f64 * cfgc.alt_game_creation_xp_rate * cfgc.alt_game_creation_speed;
        let sp = sp as f64 * cfgc.alt_game_creation_sp_rate * cfgc.alt_game_creation_speed;
        if exp > 0.0 || sp > 0.0 {
            crate::game_loop::death::add_exp_and_sp(world, crafter, exp, sp, false);
        }
    }
    // `Stat.CRAFTING_CRITICAL` (double output) is not modelled. Not a
    // deferral: nothing in `dist/game/data/stats` grants the stat, so the roll
    // would always be against zero.

    // Cross-player profit/receipt messages (manufacture only).
    if crafter != customer {
        let crafter_name = player_name_or_empty(world, crafter);
        let customer_name = player_name_or_empty(world, customer);
        if count == 1 {
            send_to_player(
                world,
                crafter,
                sp::system_message_with(
                    sm_ids::S2_HAS_BEEN_CREATED_FOR_S1_AFTER_THE_PAYMENT_OF_S3_ADENA_IS_RECEIVED,
                    &[
                        SmParam::PlayerName(customer_name.clone()),
                        SmParam::ItemName(item_id),
                        SmParam::Long(price),
                    ],
                ),
            );
            send_to_client(
                world,
                customer_client,
                sp::system_message_with(
                    sm_ids::S1_CREATED_S2_AFTER_RECEIVING_S3_ADENA,
                    &[
                        SmParam::PlayerName(crafter_name),
                        SmParam::ItemName(item_id),
                        SmParam::Long(price),
                    ],
                ),
            );
        } else {
            send_to_player(
                world,
                crafter,
                sp::system_message_with(
                    sm_ids::S2_S3_HAVE_BEEN_CREATED_FOR_S1_AT_THE_PRICE_OF_S4_ADENA,
                    &[
                        SmParam::PlayerName(customer_name.clone()),
                        SmParam::Int(count),
                        SmParam::ItemName(item_id),
                        SmParam::Long(price),
                    ],
                ),
            );
            send_to_client(
                world,
                customer_client,
                sp::system_message_with(
                    sm_ids::S1_CREATED_S2_S3_AT_THE_PRICE_OF_S4_ADENA,
                    &[
                        SmParam::PlayerName(crafter_name),
                        SmParam::Int(count),
                        SmParam::ItemName(item_id),
                        SmParam::Long(price),
                    ],
                ),
            );
        }
    }

    // "You have earned …" to the customer.
    if count > 1 {
        send_to_client(
            world,
            customer_client,
            sp::system_message_with(
                sm_ids::YOU_HAVE_EARNED_S2_S1_S,
                &[SmParam::ItemName(item_id), SmParam::Long(count as i64)],
            ),
        );
    } else {
        send_to_client(
            world,
            customer_client,
            sp::system_message_with(sm_ids::YOU_HAVE_EARNED_S1, &[SmParam::ItemName(item_id)]),
        );
    }
}

// --- helpers ---------------------------------------------------------------

/// Updates the customer's craft window.
fn show_craft_status(world: &World, order: &CraftOrder, is_dwarven: bool, status: CraftStatus) {
    let (cur_mp, max_mp) = mp_gauge(world, order.crafter);
    let packet = if order.crafter == order.customer {
        sp::recipe_item_make_info(order.recipe_id, is_dwarven, cur_mp, max_mp, status)
    } else {
        sp::recipe_shop_item_info(
            order.crafter,
            order.recipe_id,
            (cur_mp, max_mp),
            status,
            order.price,
        )
    };
    send_to_client(world, order.customer_client, packet);
}

/// The crafter's `StatusUpdate(CUR_MP/CUR_HP)` after a craft consumed vitals.
fn send_crafter_mp(world: &World, crafter: i32) {
    let Some(v) = world
        .objects
        .get_component::<components::stats::Vitals>(&crafter)
    else {
        return;
    };
    send_to_player(
        world,
        crafter,
        sp::status_update(
            crafter,
            &[
                (status_update_type::CUR_MP, v.cur_mp as i32),
                (status_update_type::CUR_HP, v.cur_hp as i32),
            ],
        ),
    );
}

/// The `(recipe_id, price)` lines of the player's workshop list that are of one kind
/// and still in the recipe book.
fn store_items_of_kind(world: &World, oid: i32, is_dwarven: bool) -> Vec<(i32, i64)> {
    let book = world
        .objects
        .get_component::<components::commerce::RecipeBook>(&oid);
    let mut items = current_store_items(world, oid);
    items.retain(|&(id, _)| {
        let recipe = world.data.recipes.get(id);
        recipe.is_some_and(|r| r.is_dwarven == is_dwarven) && book.is_some_and(|b| b.contains(id))
    });
    items
}

/// The seller's full active manufacture list (buyer view — no book-side filter).
fn current_store_items(world: &World, oid: i32) -> Vec<(i32, i64)> {
    world
        .objects
        .get_component::<components::commerce::ManufactureStore>(&oid)
        .map(|s| s.items.clone())
        .unwrap_or_default()
}

/// Whether the object is running a manufacture store (for `Action` routing).
pub(crate) fn is_manufacture_owner(world: &World, oid: i32) -> bool {
    store_type(world, oid) == STORE_TYPE_MANUFACTURE
}

/// `RequestRecipeShopManagePrev` (0xC0) — the "back" button in a manufacture
/// store's browse window, which re-opens the seller's list.
///
/// Java reads the *target*, not a packet field, and requires it to be a
/// player; a dead or untargeted requester gets `ActionFailed`. Note it does
/// **not** re-check that the target is actually running a store — Java hands
/// `RecipeShopSellList` a player whose manufacture list may be empty, and
/// [`open_sell_list`]'s own `store_type` guard is what makes that a no-op
/// here rather than an empty window.
pub(crate) fn handle_request_recipe_shop_manage_prev(world: &mut World, client_id: u32) {
    let Some(player) = world.player_oid(client_id) else {
        return;
    };
    let target = crate::game_loop::combat::target::current(world, player);
    // `isAlikeDead() || getTarget() == null || !getTarget().isPlayer()`.
    let target = target.filter(|t| world.objects.has_component::<crate::model::Player>(t));
    let Some(manufacturer) = target.filter(|_| !is_dead(world, player)) else {
        crate::game_loop::helpers::send_action_failed(world, client_id);
        return;
    };
    open_sell_list(world, client_id, player, manufacturer);
}
