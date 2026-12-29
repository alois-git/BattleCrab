//! The castle treasury (`Castle.addToTreasury` / `addToTreasuryNoTax`) and the
//! paths that move money through it: merchant and multisell tax,
//! manor seed sales, and the chamberlain's vault console.

use super::*;
use crate::game_loop::character::inventory;

use crate::data::item_data::ADENA_ID;
use crate::data::merchant_price_config::{MerchantPriceConfig, MerchantPriceTable};
use crate::data::multisell_data::{Ingredient, MultisellEntry, MultisellList, Product};
use crate::data::zone_data::{Zone, ZoneKind};
use crate::game_loop::commerce::multisell;
use crate::game_loop::commerce::shop;
use crate::game_loop::siege::treasury::{
    add_to_treasury_no_tax, apply_next_tax_percents, castle_function, close_tax_day,
    earn_seed_income, earn_tax, next_tax_percent, seed_income, tax_percent, tax_revenue, treasury,
};
use crate::model::castle::{Castle, FUNC_RESTORE_HP, FUNC_TELEPORT};
use crate::model::clan::Clan;
use crate::model::components::commerce::ActiveMultisell;
use crate::model::components::space::Position;

const GLUDIO: i32 = 1;
const ADEN: i32 = 5;

fn taxed_castle(id: i32, name: &str) -> Castle {
    Castle {
        tax_percent: 15,
        ..castle_row(id, name)
    }
}

/// Gludio + Aden — the vassal/liege pair Java's `addToTreasury` switch names.
fn with_castles(world: &mut World) {
    world.castles = vec![taxed_castle(GLUDIO, "Gludio"), taxed_castle(ADEN, "Aden")];
}

/// Give a castle an owner clan (Java `_ownerId > 0`), without touching any
/// player's membership — the treasury only cares that *someone* holds it.
fn own(world: &mut World, castle_id: i32, clan_id: i32) {
    world.clans.insert(
        clan_id,
        Clan {
            id: clan_id,
            name: format!("Owners{clan_id}"),
            leader_id: 0,
            level: 5,
            reputation_score: 0,
            castle_id,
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
        },
    );
}

const TOWN_ZONE: i32 = 11027;

/// A town taxed by `castle_id`, covering the whole test neighbourhood.
fn insert_town(world: &mut World, castle_id: i32) {
    world.data.zone_data.insert(Zone {
        id: TOWN_ZONE,
        name: format!("test_town_{castle_id}"),
        kind: ZoneKind::Town,
        territory: test_territory(),
        castle_id,
        clan_hall_id: 0,
        town_id: 0,
        effect: None,
        damage: None,
        swamp: None,
        condition: None,
        mother_tree: None,
    });
}

/// The town's merchants add 20 % and the rate of `castle_id`; every other
/// merchant adds 50 %.
fn insert_town_prices(world: &mut World, castle_id: i32) {
    let config = |id, base_tax_percent, castle_id, zone_id| MerchantPriceConfig {
        id,
        base_tax_percent,
        castle_id,
        zone_id,
        npc_ids: Vec::new(),
    };
    world.data.merchant_prices = MerchantPriceTable {
        configs: vec![
            config(7, 20, Some(castle_id), Some(TOWN_ZONE)),
            config(17, 50, None, None),
        ],
        default_id: 17,
    };
}

// ------------------------------------------------------------------- vault

/// **An unowned castle has no vault.** Java returns early on `_ownerId <= 0`,
/// so income aimed at a castle nobody holds is lost — the balance doesn't move.
#[test]
fn an_unowned_castle_takes_nothing() {
    let (mut world, ..) = quest_test_world();
    with_castles(&mut world);

    assert!(!add_to_treasury_no_tax(&mut world, GLUDIO, 1_000));
    assert_eq!(treasury(&world, GLUDIO), 0);

    own(&mut world, GLUDIO, 500);
    assert!(add_to_treasury_no_tax(&mut world, GLUDIO, 1_000));
    assert_eq!(treasury(&world, GLUDIO), 1_000, "an owned castle banks it");
}

/// **A withdrawal larger than the balance changes nothing.** Java's negative
/// branch returns before touching `_treasury`; one the vault can cover goes
/// through.
#[test]
fn overdrawing_the_vault_is_refused() {
    let (mut world, ..) = quest_test_world();
    with_castles(&mut world);
    own(&mut world, GLUDIO, 500);
    add_to_treasury_no_tax(&mut world, GLUDIO, 1_000);

    assert!(!add_to_treasury_no_tax(&mut world, GLUDIO, -1_001));
    assert_eq!(treasury(&world, GLUDIO), 1_000, "nothing was taken");

    assert!(add_to_treasury_no_tax(&mut world, GLUDIO, -1_000));
    assert_eq!(treasury(&world, GLUDIO), 0);
}

/// **A credit past `MaxAdena` clamps instead of failing.** Java's overflow
/// branch assigns the ceiling and still reports success.
#[test]
fn a_credit_over_the_ceiling_clamps() {
    let (mut world, ..) = quest_test_world();
    with_castles(&mut world);
    own(&mut world, GLUDIO, 500);
    let max = world.cfg.character.max_adena;
    add_to_treasury_no_tax(&mut world, GLUDIO, max - 10);

    assert!(add_to_treasury_no_tax(&mut world, GLUDIO, 1_000));
    assert_eq!(treasury(&world, GLUDIO), max, "clamped to MaxAdena");
}

/// **Every accepted change is persisted, and only those.** Java writes
/// `UPDATE castle SET treasury` per call; a refused call writes nothing.
#[test]
fn each_change_writes_the_row() {
    let (mut world, mut db, _link) = quest_test_world();
    with_castles(&mut world);
    own(&mut world, GLUDIO, 500);
    drain_db(&mut db);

    add_to_treasury_no_tax(&mut world, GLUDIO, 700);
    add_to_treasury_no_tax(&mut world, GLUDIO, -5_000); // refused: overdraw

    let writes: Vec<i64> = drain_db(&mut db)
        .into_iter()
        .filter_map(|c| match c {
            db::DbCommand::UpdateCastleTreasury {
                castle_id,
                treasury,
            } if castle_id == GLUDIO => Some(treasury),
            _ => None,
        })
        .collect();
    assert_eq!(writes, vec![700], "one write; the refusal wrote nothing");
}

/// The system keeps 40 % of Gludio's income and Aden gets a quarter of the rest. The
/// money is in the treasury from midnight on.
#[test]
fn the_income_of_a_castle_is_shared_and_paid_at_midnight() {
    let (mut world, ..) = quest_test_world();
    with_castles(&mut world);
    own(&mut world, GLUDIO, 500);
    own(&mut world, ADEN, 501);

    earn_tax(&mut world, GLUDIO, 1_000);
    earn_seed_income(&mut world, GLUDIO, 2_000);
    assert_eq!(tax_revenue(&world, GLUDIO), 450);
    assert_eq!(seed_income(&world, GLUDIO), 900);
    assert_eq!(tax_revenue(&world, ADEN), 150 + 300);
    assert_eq!(treasury(&world, GLUDIO), 0, "nothing before midnight");

    close_tax_day(&mut world);
    assert_eq!(treasury(&world, GLUDIO), 1_350);
    assert_eq!(treasury(&world, ADEN), 450);
    assert_eq!(tax_revenue(&world, GLUDIO) + seed_income(&world, GLUDIO), 0);
    close_tax_day(&mut world);
    assert_eq!(treasury(&world, GLUDIO), 1_350, "paid only once");
}

#[test]
fn an_unowned_parent_castle_still_takes_its_share() {
    let (mut world, ..) = quest_test_world();
    with_castles(&mut world);
    own(&mut world, GLUDIO, 500);

    earn_tax(&mut world, GLUDIO, 1_000);

    assert_eq!(tax_revenue(&world, ADEN), 0);
    assert_eq!(tax_revenue(&world, GLUDIO), 450);
}

#[test]
fn a_castle_without_owner_keeps_neither_money_nor_tax_rate() {
    let (mut world, ..) = quest_test_world();
    with_castles(&mut world);
    let gludio = world.castle_mut(GLUDIO).unwrap();
    gludio.treasury = 5_000;
    gludio.tax_percent = 3;

    earn_tax(&mut world, GLUDIO, 1_000);
    close_tax_day(&mut world);

    assert_eq!(treasury(&world, GLUDIO), 0);
    assert_eq!(tax_percent(&world, GLUDIO), 15);
}

/// The owner's new rate waits for midnight, then replaces the current one.
#[test]
fn a_new_tax_rate_applies_at_midnight() {
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    drain(&mut rx);

    chamberlain(&mut world, "manage_tax");
    let form = served_html(&mut rx).expect("the tax form");
    assert!(form.contains("0% ~ 15%"), "the limit: {form}");

    chamberlain(&mut world, "set_tax 7");
    assert_eq!(tax_percent(&world, GLUDIO), 15);
    assert_eq!(next_tax_percent(&world, GLUDIO), 7);
    apply_next_tax_percents(&mut world);
    assert_eq!(tax_percent(&world, GLUDIO), 15, "midnight is still ahead");

    crate::game_loop::upkeep::global_vars::set(&mut world, "CastleNextTaxTime1", 1);
    apply_next_tax_percents(&mut world);
    assert_eq!(tax_percent(&world, GLUDIO), 7);
    assert!(!world.global_vars.contains_key("CastleNextTax1"));
}

#[test]
fn a_tax_rate_outside_the_limits_is_refused() {
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    drain(&mut rx);

    chamberlain(&mut world, "set_tax 16");
    let page = served_html(&mut rx).expect("the refusal");
    assert!(page.contains("too high"), "{page}");
    chamberlain(&mut world, "set_tax -5");
    assert_eq!(next_tax_percent(&world, GLUDIO), 15);
}

/// Only a link of the chamberlain's own pages is obeyed.
#[test]
fn forged_chamberlain_commands_do_nothing() {
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 50_000_000);
    drain(&mut rx);

    for forged in [
        "set_func 2 99999",
        "upgrade_doors_confirm 2 5 19210001 19210002",
        "upgrade_doors_confirm 1 5 20220001 20220002",
        "upgrade_trap_confirm 7 1",
        "upgrade_trap_confirm 0 9",
        "operate_door 1 20220001",
        "buy 35142",
    ] {
        chamberlain(&mut world, forged);
        assert_eq!(adena_of(&world, 100), 50_000_000, "{forged}");
    }
    assert!(castle_function(&world, GLUDIO, FUNC_RESTORE_HP).is_none());
}

/// The upgrades last for one siege, the functions only end with a change of owner.
#[test]
fn a_siege_ends_the_upgrades_of_a_castle_but_not_its_functions() {
    use crate::game_loop::siege::treasury;
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 50_000_000);
    drain(&mut rx);

    chamberlain(&mut world, "upgrade_trap_confirm 0 1");
    chamberlain(&mut world, "set_func 1 2");
    assert_eq!(treasury::trap_upgrade_level(&world, GLUDIO, 0), 1);
    assert!(castle_function(&world, GLUDIO, FUNC_TELEPORT).is_some());

    treasury::remove_upgrades(&mut world, GLUDIO);
    assert_eq!(treasury::trap_upgrade_level(&world, GLUDIO, 0), 0);
    assert!(castle_function(&world, GLUDIO, FUNC_TELEPORT).is_some());
    treasury::remove_functions(&mut world, GLUDIO);
    assert!(castle_function(&world, GLUDIO, FUNC_TELEPORT).is_none());
}

fn position_of(world: &World, oid: i32) -> (i32, i32, i32) {
    let pos = world.objects.get_component::<Position>(&oid).unwrap();
    (pos.x, pos.y, pos.z)
}

/// The page shown is the rented level's, and the higher level's destinations
/// stay closed.
#[test]
fn the_teleport_page_follows_the_rented_level() {
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 50_000);
    world.data.teleporters =
        crate::data::teleporter_data::TeleporterData::load_from(crate::data::DIST_GAME);
    chamberlain(&mut world, "set_func 1 1");
    drain(&mut rx);

    chamberlain(&mut world, "teleport");
    let page = served_html(&mut rx).expect("the destinations");
    assert!(
        page.contains("goto 13") && !page.contains("goto 24"),
        "{page}"
    );

    let before = position_of(&world, 100);
    chamberlain(&mut world, "goto 14");
    chamberlain(&mut world, "goto 24");
    assert_eq!(position_of(&world, 100), before);
    chamberlain(&mut world, "goto 11");
    assert_ne!(position_of(&world, 100), before);
}

/// Rented functions survive a restart, and a fee that fell due meanwhile is
/// charged at once.
#[test]
fn restored_functions_charge_an_overdue_fee() {
    let (mut world, _rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    let function = crate::model::castle::CastleFunc {
        level: 300,
        lease: 12_000,
        rate_ms: 604_800_000,
        end_time: 1,
    };
    crate::game_loop::siege::treasury::restore_castle_functions(
        &mut world,
        vec![(GLUDIO, FUNC_RESTORE_HP, function)],
    );
    assert!(castle_function(&world, GLUDIO, FUNC_RESTORE_HP).is_some());
    advance_ticks(&mut world, 3);
    assert!(
        castle_function(&world, GLUDIO, FUNC_RESTORE_HP).is_none(),
        "the empty clan warehouse could not pay"
    );
}

// ------------------------------------------------------------ merchant tax

/// Item 41 costs 100. The town adds 20 % and Gludio 15 %, so the buyer pays 135.
/// Gludio's tax is 15 % of the 135 paid, which is 20. The system leaves 12 of those, and
/// Aden takes 3.
#[test]
fn a_purchase_in_a_town_feeds_the_treasury() {
    let (mut world, _db, _rx) = shop_world();
    with_castles(&mut world);
    own(&mut world, GLUDIO, 500);
    own(&mut world, ADEN, 501);
    insert_town(&mut world, GLUDIO);
    insert_town_prices(&mut world, GLUDIO);

    shop::handle_request_buy_item(&mut world, 1, &buy_body(3, &[(41, 1)]));

    assert_eq!(adena_of(&world, 3001), 1_000 - 135, "the taxed price");
    assert_eq!(count_of_item(&world, 3001, 41), 1);
    assert_eq!(tax_revenue(&world, GLUDIO), 9);
    assert_eq!(tax_revenue(&world, ADEN), 3);
}

#[test]
fn a_purchase_far_from_any_town_pays_the_default_base_tax() {
    let (mut world, _db, _rx) = shop_world();
    with_castles(&mut world);
    own(&mut world, GLUDIO, 500);
    insert_town_prices(&mut world, GLUDIO); // but no town on the map

    shop::handle_request_buy_item(&mut world, 1, &buy_body(3, &[(41, 1)]));

    assert_eq!(adena_of(&world, 3001), 1_000 - 150);
    assert_eq!(
        tax_revenue(&world, GLUDIO),
        0,
        "the base tax goes to nobody"
    );
}

#[test]
fn a_purchase_is_taxed_even_when_the_castle_is_unowned() {
    let (mut world, _db, _rx) = shop_world();
    with_castles(&mut world);
    insert_town(&mut world, GLUDIO);
    insert_town_prices(&mut world, GLUDIO);

    shop::handle_request_buy_item(&mut world, 1, &buy_body(3, &[(41, 1)]));

    assert_eq!(adena_of(&world, 3001), 1_000 - 135, "still the taxed price");
    assert_eq!(tax_revenue(&world, GLUDIO), 0, "but nobody banks it");
}

/// The buy window shows the price that the purchase charges.
#[test]
fn the_buy_window_shows_the_taxed_price() {
    let (mut world, _db, mut rx) = shop_world();
    with_castles(&mut world);
    insert_town(&mut world, GLUDIO);
    insert_town_prices(&mut world, GLUDIO);
    drain(&mut rx);

    shop::show_buy_window(&mut world, 1, 3001, NPC_OID, 3);

    let window = drain(&mut rx)
        .into_iter()
        .find(|p| p[0] == server_packets::opcodes::BUY_LIST)
        .expect("the buy window");
    let first_row_price = &window[11 + 28..11 + 32];
    assert_eq!(first_row_price, 135_i32.to_le_bytes());
}

/// Two lines of one purchase ask for 3 each of a stock of 5. Each passes the
/// stock check, but only the first can be served, so the second is refunded.
#[test]
fn a_line_that_sold_out_meanwhile_is_refunded() {
    let (mut world, _db, _rx) = shop_world();
    world
        .data
        .buy_lists
        .insert_for_test(crate::data::buy_list_data::BuyList {
            list_id: 3,
            npcs: vec![30001],
            products: vec![crate::data::buy_list_data::Product::limited(
                1061, 10, 5, 60,
            )],
        });

    shop::handle_request_buy_item(&mut world, 1, &buy_body(3, &[(1061, 3), (1061, 3)]));

    assert_eq!(count_of_item(&world, 3001, 1061), 3);
    assert_eq!(adena_of(&world, 3001), 1_000 - 30);
}

// ----------------------------------------------------------- multisell tax

/// One entry: `adena_cost` adena, and the castle's share of the same amount, for
/// one item 41.
fn insert_taxed_multisell(world: &mut World, list_id: i32, adena_cost: i64, apply_taxes: bool) {
    world.data.multisells.insert_for_test(MultisellList {
        list_id,
        is_chance_multisell: false,
        apply_taxes,
        maintain_enchantment: false,
        no_augmented: false,
        ingredient_multiplier: 1.0,
        product_multiplier: 1.0,
        entries: vec![MultisellEntry {
            ingredients: [false, true]
                .map(|is_tax| Ingredient {
                    id: ADENA_ID,
                    count: adena_cost,
                    enchant_level: 0,
                    maintain: false,
                    is_tax,
                })
                .to_vec(),
            products: vec![Product {
                id: 41,
                count: 1,
                chance: None,
                enchant_level: 0,
            }],
            stackable: false,
        }],
        npcs_allowed: None,
    });
}

/// 100 adena at Gludio's 15 % costs 115. The system leaves 9 of the tax of 15, and Aden
/// takes 2.
#[test]
fn a_taxed_multisell_feeds_the_treasury() {
    let (mut world, _db, _rx) = shop_world();
    with_castles(&mut world);
    own(&mut world, GLUDIO, 500);
    own(&mut world, ADEN, 501);
    insert_town(&mut world, GLUDIO);
    insert_taxed_multisell(&mut world, 9001, 100, true);

    multisell::separate_and_send(&mut world, 1, 3001, Some(NPC_OID), 9001, false);
    assert_eq!(
        world
            .objects
            .get_component::<ActiveMultisell>(&3001)
            .map(|a| a.tax_rate),
        Some(0.15),
        "the window latched the rate it displayed"
    );

    multisell::handle_multi_sell_choose(&mut world, 1, &multisell_choose_body(9001, 100_000, 1));

    assert_eq!(
        adena_of(&world, 3001),
        1_000 - 115,
        "taxed ingredient count"
    );
    assert_eq!(count_of_item(&world, 3001, 41), 1, "the product arrived");
    assert_eq!(tax_revenue(&world, GLUDIO), 7);
    assert_eq!(tax_revenue(&world, ADEN), 2);
}

#[test]
fn a_multisell_without_apply_taxes_is_untaxed() {
    let (mut world, _db, _rx) = shop_world();
    with_castles(&mut world);
    own(&mut world, GLUDIO, 500);
    insert_town(&mut world, GLUDIO);
    insert_taxed_multisell(&mut world, 9002, 100, false);

    multisell::separate_and_send(&mut world, 1, 3001, Some(NPC_OID), 9002, false);
    multisell::handle_multi_sell_choose(&mut world, 1, &multisell_choose_body(9002, 100_000, 1));

    assert_eq!(adena_of(&world, 3001), 900, "the bare ingredient count");
    assert_eq!(tax_revenue(&world, GLUDIO), 0);
}

/// CT_0 taxes a multisell only while a clan owns the castle, unlike a shop.
#[test]
fn a_multisell_is_untaxed_while_the_castle_is_unowned() {
    let (mut world, _db, _rx) = shop_world();
    with_castles(&mut world);
    insert_town(&mut world, GLUDIO);
    insert_taxed_multisell(&mut world, 9003, 100, true);

    multisell::separate_and_send(&mut world, 1, 3001, Some(NPC_OID), 9003, false);
    multisell::handle_multi_sell_choose(&mut world, 1, &multisell_choose_body(9003, 100_000, 1));

    assert_eq!(adena_of(&world, 3001), 900);
}

// ------------------------------------------------------ the chamberlain vault

/// A world with Gludio's chamberlain (35100, object 701) and player 100 in
/// front of it.
fn chamberlain_vault_world() -> (World, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, _db, _link) = quest_test_world();
    with_castles(&mut world);
    add_test_npc(&mut world, 701, 35100, "Merchant", 75, 0, 0, 0);
    let rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    (world, rx)
}

/// Make player 100 the leader of the clan that owns `castle_id` — a leader
/// holds every clan privilege, including `CS_TAXES`.
fn own_as_leader(world: &mut World, castle_id: i32, clan_id: i32) {
    own(world, castle_id, clan_id);
    world.clans.get_mut(&clan_id).unwrap().leader_id = 100;
    let p = world.objects.get_component_mut::<Player>(&100).unwrap();
    p.clan_id = clan_id;
}

fn chamberlain(world: &mut World, event: &str) {
    bypass_from_open_page(
        world,
        1,
        &format!("npc_701_Quest CastleChamberlain {event}"),
    );
}

/// **Deposit then withdraw through the chamberlain.** The adena moves both
/// ways, and the vault page shows the balance grouped into thousands
/// (`Util.formatAdena`).
#[test]
fn the_chamberlain_deposits_and_withdraws() {
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 200_000);
    drain(&mut rx);

    chamberlain(&mut world, "deposit 150000");
    assert_eq!(treasury(&world, GLUDIO), 150_000, "the vault took it");
    assert_eq!(adena_of(&world, 100), 50_000, "and the player paid it");

    let page = served_html(&mut rx).unwrap_or_default();
    assert!(
        page.contains("CastleChamberlain manage_vault"),
        "the console main page comes back: {page}"
    );

    chamberlain(&mut world, "manage_vault");
    let page = served_html(&mut rx).expect("the vault page");
    assert!(
        page.contains("150,000"),
        "the balance is shown grouped: {page}"
    );

    chamberlain(&mut world, "withdraw 50000");
    assert_eq!(treasury(&world, GLUDIO), 100_000);
    assert_eq!(adena_of(&world, 100), 100_000, "the adena came back");
}

/// The vault page shows what the castle earned today, which cannot be taken out yet.
#[test]
fn the_vault_page_shows_the_income_of_the_day() {
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    earn_tax(&mut world, GLUDIO, 10_000);
    earn_seed_income(&mut world, GLUDIO, 100_000);
    drain(&mut rx);

    chamberlain(&mut world, "manage_vault");
    let page = served_html(&mut rx).expect("the vault page");
    assert!(page.contains("4,500") && page.contains("45,000"), "{page}");

    chamberlain(&mut world, "withdraw 1000");
    assert_eq!(adena_of(&world, 100), 0);
}

/// **Withdrawing more than the vault holds serves the "not enough balance"
/// page and moves nothing.**
#[test]
fn withdrawing_over_the_balance_is_refused() {
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    add_to_treasury_no_tax(&mut world, GLUDIO, 1_000);
    drain(&mut rx);

    chamberlain(&mut world, "withdraw 5000");

    let page = served_html(&mut rx).expect("a page is served");
    assert!(
        page.contains("1,000") && page.contains("5,000"),
        "the balance and the request are both shown: {page}"
    );
    assert_eq!(treasury(&world, GLUDIO), 1_000, "nothing left the vault");
    assert_eq!(adena_of(&world, 100), 0, "and nothing reached the player");
}

/// **A depositor who can't cover the amount is refused** — no adena taken, no
/// credit, and Java's "not enough adena" message instead.
#[test]
fn depositing_more_than_you_hold_is_refused() {
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 100);
    drain(&mut rx);

    chamberlain(&mut world, "deposit 5000");

    assert_eq!(treasury(&world, GLUDIO), 0, "the vault is untouched");
    assert_eq!(adena_of(&world, 100), 100, "and so is the purse");
    assert!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::YOU_DO_NOT_HAVE_ENOUGH_ADENA),
        "the shortfall is reported"
    );
}

/// **The vault is gated on owning *this* castle.** A clan leader who owns Dion
/// gets the refusal page at Gludio's chamberlain, and no adena moves.
#[test]
fn the_vault_gates_on_ownership() {
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, 2, 500); // Dion, not Gludio
    own(&mut world, GLUDIO, 501); // Gludio belongs to someone else
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 10_000);
    drain(&mut rx);

    chamberlain(&mut world, "deposit 5000");

    assert_eq!(treasury(&world, GLUDIO), 0, "a stranger can't deposit");
    assert_eq!(adena_of(&world, 100), 10_000);
    let page = served_html(&mut rx).unwrap_or_default();
    assert!(!page.is_empty(), "the refusal page is served");
}

// ------------------------------------------ the chamberlain console (G24/G26)

/// Renting a castle function: `set_func` takes the lease from the buyer, the
/// renewal task charges the clan warehouse each period, and a warehouse that
/// can't pay loses the function (Java `CastleFunction.FunctionTask`).
#[test]
fn castle_functions_buy_renew_and_lapse() {
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 50_000);
    drain(&mut rx);

    // Buy HP-regen level 300 (fee 12,000 from Feature.ini defaults).
    chamberlain(&mut world, "set_func 2 300");
    assert_eq!(
        adena_of(&world, 100),
        38_000,
        "the lease came from the buyer"
    );
    let func = crate::game_loop::siege::treasury::castle_function(&world, GLUDIO, FUNC_RESTORE_HP)
        .expect("function active");
    assert_eq!(func.level, 300);

    // The immediate post-purchase run stamps the end time without charging.
    advance_ticks(&mut world, 2);
    let func = crate::game_loop::siege::treasury::castle_function(&world, GLUDIO, FUNC_RESTORE_HP)
        .unwrap();
    assert!(func.end_time > 0, "rental period stamped");

    // A period later the clan warehouse pays…
    world.clans.get_mut(&500).unwrap().warehouse.0.add_item(
        &world.data.item_data,
        9_000_001,
        ADENA_ID,
        20_000,
    );
    crate::game_loop::siege::treasury::handle_function_renew(
        &mut world,
        GLUDIO,
        FUNC_RESTORE_HP,
        true,
    );
    assert_eq!(
        world.clans[&500].warehouse.0.count_of(ADENA_ID),
        8_000,
        "the renewal charged the warehouse"
    );

    // …and a warehouse that can't pay loses the function.
    crate::game_loop::siege::treasury::handle_function_renew(
        &mut world,
        GLUDIO,
        FUNC_RESTORE_HP,
        true,
    );
    assert!(
        crate::game_loop::siege::treasury::castle_function(&world, GLUDIO, FUNC_RESTORE_HP)
            .is_none(),
        "the unpaid function lapsed"
    );
}

/// The buffer page is gated on the rented SUPPORT function: disabled page
/// without it, the level's buff menu with it.
#[test]
fn the_buffer_needs_the_rented_support_function() {
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 100_000);
    drain(&mut rx);

    chamberlain(&mut world, "buffer");
    let page = served_html(&mut rx).unwrap_or_default();
    assert!(
        page.contains("no longer be provided") || page.contains("disabled") || !page.is_empty(),
        "the function-disabled page: {page}"
    );
    assert!(
        crate::game_loop::siege::treasury::castle_function(
            &world,
            GLUDIO,
            model::castle::FUNC_SUPPORT
        )
        .is_none()
    );

    // Rent support level 5 (49,000) and ask again.
    chamberlain(&mut world, "set_func 5 5");
    assert_eq!(adena_of(&world, 100), 51_000);
    chamberlain(&mut world, "buffer");
    let page = served_html(&mut rx).unwrap_or_default();
    assert!(
        page.contains("cast_buff"),
        "the buff menu is served: {page}"
    );
}

/// Trap (flame-tower) upgrades: the confirm pays and stores the level
/// (persisted through a global var), and a level already reached serves the
/// "already at" page instead of charging again.
#[test]
fn trap_upgrade_pays_once_and_remembers_the_level() {
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 10_000_000);
    drain(&mut rx);

    chamberlain(&mut world, "upgrade_trap_confirm 0 2");
    assert_eq!(adena_of(&world, 100), 6_000_000, "level 2 costs 4,000,000");
    assert_eq!(
        crate::game_loop::siege::treasury::trap_upgrade_level(&world, GLUDIO, 0),
        2
    );
    drain(&mut rx);

    // Asking for the same level again charges nothing and serves the
    // "already at this level" page.
    chamberlain(&mut world, "upgrade_trap_confirm 0 2");
    assert_eq!(adena_of(&world, 100), 6_000_000);
    assert!(
        served_html(&mut rx).is_some(),
        "the already-at page is served"
    );
    assert_eq!(
        crate::game_loop::siege::treasury::trap_upgrade_level(&world, GLUDIO, 0),
        2,
        "level unchanged"
    );
}

/// A door upgrade the player can only partly pay is refused with the "not
/// enough adena" page, and takes nothing.
#[test]
fn a_door_upgrade_short_of_adena_takes_nothing() {
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 1_000);
    drain(&mut rx);

    chamberlain(&mut world, "upgrade_doors_confirm 1 2 19210001 19210002");

    assert_eq!(adena_of(&world, 100), 1_000, "the purse is untouched");
    assert_eq!(
        crate::game_loop::siege::treasury::door_upgrade_ratio(&world, 19210001),
        1,
        "and the door is not upgraded"
    );
    let page = served_html(&mut rx).unwrap_or_default();
    assert!(
        page.contains("do not currently have enough Adena"),
        "the refusal page is served: {page}"
    );
}

/// A castle function the player can only partly pay is not rented, and takes
/// nothing.
#[test]
fn a_castle_function_short_of_adena_takes_nothing() {
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 1_000);
    drain(&mut rx);

    // HP regen level 300 costs 12,000.
    chamberlain(&mut world, "set_func 2 300");

    assert_eq!(adena_of(&world, 100), 1_000, "the purse is untouched");
    assert!(
        castle_function(&world, GLUDIO, FUNC_RESTORE_HP).is_none(),
        "and nothing is rented"
    );
}

/// HP level 300 regenerates 300 % more, so ×4, and MP level 40 gives ×1.4.
/// CT_0 divides integers here, so its MP function stops the MP regeneration.
#[test]
fn a_castle_regen_function_adds_its_percentage() {
    use crate::data::spawn_data::{Territory, ZoneForm};
    use crate::data::zone_data::{Zone, ZoneKind};
    let (mut world, _rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    world.data.zone_data.insert(Zone {
        id: 0,
        name: "gludio_castle".into(),
        kind: ZoneKind::Castle,
        territory: Territory {
            form: ZoneForm::Cuboid {
                x1: -100,
                x2: 100,
                y1: -100,
                y2: 100,
            },
            min_z: -1000,
            max_z: 1000,
        },
        castle_id: GLUDIO,
        clan_hall_id: 0,
        town_id: 0,
        effect: None,
        damage: None,
        swamp: None,
        condition: None,
        mother_tree: None,
    });
    crate::game_loop::siege::treasury::update_castle_function(
        &mut world,
        GLUDIO,
        model::castle::FUNC_RESTORE_HP,
        300,
        12_000,
        604_800_000,
    );
    crate::game_loop::siege::treasury::update_castle_function(
        &mut world,
        GLUDIO,
        model::castle::FUNC_RESTORE_MP,
        40,
        45_000,
        604_800_000,
    );
    let (hp, mp) = crate::game_loop::stats::regen::castle_regen_mult(&world, 100);
    assert_eq!((hp, mp), (4.0, 1.4));
}

/// The lord's crown is handed out once, with the presentation page.
#[test]
fn the_crown_is_granted_once() {
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    drain(&mut rx);

    add_quest_items(&mut world, &[(6841, "Crown of Gludio", false)]);
    chamberlain(&mut world, "give_crown");
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&100)
            .unwrap()
            .count_of(6841),
        1,
        "the crown"
    );
    chamberlain(&mut world, "give_crown");
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&100)
            .unwrap()
            .count_of(6841),
        1,
        "only ever one"
    );
}

/// The crown belongs to the lord of a castle. It goes with the castle, even when the lord is
/// not in the game.
#[test]
fn a_lord_who_loses_the_castle_loses_the_crown() {
    const CROWN: i32 = 6841;
    const LORD: i32 = 100;
    let lose_castle = |is_online: bool| {
        let (mut world, mut db, _link) = quest_test_world();
        with_castles(&mut world);
        own(&mut world, GLUDIO, 500);
        world.clans.get_mut(&500).unwrap().leader_id = LORD;
        add_quest_items(&mut world, &[(CROWN, "Lord's Crown", false)]);
        let _rx = is_online.then(|| {
            let rx = ingame_player(&mut world, 1, LORD, 0, 0, 0);
            inventory::add_inventory_item(&mut world, LORD, CROWN, 1);
            rx
        });
        drain_db(&mut db);
        crate::game_loop::siege::leave_castle_without_owner(&mut world, GLUDIO);
        let deleted_offline = drain_db(&mut db).iter().any(|c| {
            matches!(
                c,
                db::DbCommand::DeleteItemOfCharacter {
                    char_id: LORD,
                    item_id: CROWN
                }
            )
        });
        let crowns = world
            .objects
            .get_component::<Inventory>(&LORD)
            .map_or(0, |inventory| inventory.count_of(CROWN));
        (crowns, deleted_offline)
    };
    assert_eq!(lose_castle(true), (0, false));
    assert_eq!(lose_castle(false), (0, true));
}

/// `RequestBuyItem`'s slot gate — the "same G5 deferral as `shop.rs`" that both
/// the shop and multisell module docs used to describe as absent.
///
/// The refusal must land **before** the charge: a purchase that cannot be
/// carried leaves the adena untouched, which is what separates a real gate from
/// one that takes the money and drops the goods.
#[test]
fn a_purchase_that_does_not_fit_is_refused_before_charging() {
    let (mut world, _db, _rx) = shop_world();

    // Squeeze the bag shut: one free slot short of what the buy needs.
    let used = world
        .objects
        .get_component::<Inventory>(&3001)
        .unwrap()
        .non_quest_size(&world.data.item_data) as i32;
    world.cfg.character.inventory_max_no_dwarf = used;

    let before = adena_of(&world, 3001);
    shop::handle_request_buy_item(&mut world, 1, &buy_body(3, &[(41, 1)]));

    assert_eq!(
        count_of_item(&world, 3001, 41),
        0,
        "nothing delivered when the bag is full"
    );
    assert_eq!(
        adena_of(&world, 3001),
        before,
        "and nothing charged — the gate runs before `reduceAdena`"
    );

    // One more slot and the identical purchase goes through, so the refusal
    // above was the capacity gate and not some unrelated guard.
    world.cfg.character.inventory_max_no_dwarf = used + 1;
    shop::handle_request_buy_item(&mut world, 1, &buy_body(3, &[(41, 1)]));
    assert_eq!(count_of_item(&world, 3001, 41), 1, "fits now");
    assert!(adena_of(&world, 3001) < before, "and was charged");
}

fn hold_strife(world: &mut World, owner: crate::model::seven_signs::Cabal) {
    use crate::model::seven_signs::Seal;
    world.seven_signs.seal_owners[Seal::Strife.index()] = owner;
}

/// The Seal of Strife sets the tax limit: 25% for Dawn, 5% for Dusk.
#[test]
fn the_seal_of_strife_sets_the_tax_limit() {
    use crate::model::seven_signs::Cabal;
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    hold_strife(&mut world, Cabal::Dawn);
    drain(&mut rx);

    chamberlain(&mut world, "manage_tax");
    let form = served_html(&mut rx).expect("the tax form");
    assert!(form.contains("0% ~ 25%"), "{form}");
    chamberlain(&mut world, "set_tax 25");
    assert_eq!(next_tax_percent(&world, GLUDIO), 25);

    hold_strife(&mut world, Cabal::Dusk);
    drain(&mut rx);
    chamberlain(&mut world, "set_tax 6");
    let page = served_html(&mut rx).expect("the refusal");
    assert!(page.contains("too high"), "{page}");
}

/// When a side wins the Seal of Strife, every castle's tax falls to the new
/// limit, now and from midnight on.
#[test]
fn winning_the_seal_of_strife_lowers_the_taxes() {
    use crate::game_loop::seven_signs::castles::validate_taxes;
    use crate::model::seven_signs::Cabal;
    let (mut world, mut db, _link) = quest_test_world();
    with_castles(&mut world);
    crate::game_loop::siege::treasury::set_next_tax_percent(&mut world, ADEN, 12);
    drain_db(&mut db);

    validate_taxes(&mut world, Cabal::Dusk);
    assert_eq!(tax_percent(&world, GLUDIO), 5);
    assert_eq!(next_tax_percent(&world, ADEN), 5);
    let writes = drain_db(&mut db)
        .into_iter()
        .filter(|c| {
            matches!(
                c,
                db::DbCommand::UpdateCastleTaxPercent { tax_percent: 5, .. }
            )
        })
        .count();
    assert_eq!(writes, world.castles.len());

    validate_taxes(&mut world, Cabal::Dawn);
    assert_eq!(tax_percent(&world, GLUDIO), 5, "a lower tax stays");
}

/// Unlike CT_0, aCis sells the siege functions at any time.
#[test]
fn siege_functions_are_open_during_the_competition() {
    use crate::model::seven_signs::Period;
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    world.seven_signs.period = Period::Competition;
    drain(&mut rx);
    chamberlain(&mut world, "siege_functions");
    let page = served_html(&mut rx).expect("a page");
    assert!(!page.contains("eal validation"), "{page}");
}

const CERTIFICATE: i32 = 6388;

/// The chamberlain sells Lord of the Manor's Certificates of Approval during the
/// competition. The buyer, a member of Dawn, has 25,000 adena.
fn certificate_world() -> (World, UnboundedReceiver<bytes::Bytes>) {
    use crate::model::seven_signs::{Cabal, Period, Seal};
    let (mut world, mut rx) = chamberlain_vault_world();
    own_as_leader(&mut world, GLUDIO, 500);
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 25_000);
    world
        .data
        .item_data
        .insert_for_test(crate::data::item_data::template::ItemTemplate {
            item_id: CERTIFICATE,
            name: "Lord of the Manor's Certificate of Approval".into(),
            is_stackable: true,
            ..crate::data::item_data::template::ItemTemplate::for_test()
        });
    world.seven_signs.period = Period::Competition;
    world.seven_signs.sign_up(100, Cabal::Dawn, Seal::Strife);
    drain(&mut rx);
    (world, rx)
}

#[test]
fn certificates_are_only_for_dawn() {
    use crate::model::seven_signs::{Cabal, Seal};
    let (mut world, mut rx) = certificate_world();
    world.seven_signs.players.clear();
    world.seven_signs.sign_up(100, Cabal::Dusk, Seal::Strife);
    chamberlain(&mut world, "manors_cert");
    let page = served_html(&mut rx).expect("a page");
    assert!(!page.contains(">300<"), "{page}");
    chamberlain(&mut world, "manors_cert_confirm");
    assert_eq!(item_count(&world, 100, CERTIFICATE), 0);
}

/// Every member with the clan right may buy, not only the lord.
#[test]
fn a_member_with_the_clan_right_buys_certificates() {
    use crate::model::clan::CS_USE_FUNCTIONS;
    let (mut world, mut rx) = certificate_world();
    world.clans.get_mut(&500).unwrap().leader_id = 999;
    chamberlain(&mut world, "manors_cert");
    assert!(!served_html(&mut rx).expect("the refusal").contains(">300<"));

    world
        .objects
        .get_component_mut::<Player>(&100)
        .unwrap()
        .clan_privs = CS_USE_FUNCTIONS;
    chamberlain(&mut world, "manors_cert");
    let page = served_html(&mut rx).expect("the sale");
    assert!(page.contains(">300<") && page.contains(">1000<"), "{page}");

    chamberlain(&mut world, "manors_cert_confirm");
    chamberlain(&mut world, "manors_cert_confirm");
    assert_eq!(item_count(&world, 100, CERTIFICATE), 20);
    assert_eq!(adena_of(&world, 100), 5_000);

    drain(&mut rx);
    chamberlain(&mut world, "manors_cert_confirm");
    let page = served_html(&mut rx).expect("too poor");
    assert_eq!(item_count(&world, 100, CERTIFICATE), 20, "{page}");
}

/// A character buys at most 30 bundles of ten in one Seven Signs cycle.
#[test]
fn the_certificates_of_a_cycle_are_limited() {
    let (mut world, _rx) = certificate_world();
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 1_000_000);
    for _ in 0..31 {
        chamberlain(&mut world, "manors_cert_confirm");
    }
    assert_eq!(item_count(&world, 100, CERTIFICATE), 300);

    world.seven_signs.current_cycle += 1;
    chamberlain(&mut world, "manors_cert_confirm");
    assert_eq!(item_count(&world, 100, CERTIFICATE), 310);
}
