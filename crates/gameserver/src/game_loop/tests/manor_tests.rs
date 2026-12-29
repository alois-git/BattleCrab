//! Castle manor (G26) — the chamberlain's manor menu entry and the
//! `manor_menu_select` display bypass. Seven Signs is removed from this dist;
//! the manor is config-disabled (`AllowManor=False`) but fully wired so an
//! operator can enable it.

use super::*;
use crate::game_loop::character::inventory;

use crate::data::item_data::ADENA_ID;
use crate::data::manor_data::Seed;
use crate::model::Player;
use crate::model::components::player::LastFolkNpc;
use crate::model::manor::{CropProcure, ManorMode, SeedProduction};

/// Register + place a Manor Manager (a Merchant with a `manor_id` param) and
/// make it the player's last folk NPC (so the trader gate passes).
fn add_manor_manager(world: &mut World, oid: i32, npc_id: i32, manor_id: i32) {
    let mut t = crate::data::npc_data::default_template(npc_id);
    t.type_name = "Merchant".into();
    t.level = 75;
    t.base_hp_max = 100.0;
    t.base_mp_max = 50.0;
    t.ai_params.insert("manor_id".into(), manor_id.to_string());
    world.data.npc_data.insert_for_test(t);
    add_test_npc(world, oid, npc_id, "Merchant", 75, 0, 0, 0);
    world.objects.add_components(&100, LastFolkNpc(oid));
}

/// Put Gludio (castle 1) on the world so the manor sale has a vault to pay.
fn add_gludio(world: &mut World) {
    world.castles = vec![castle_row(1, "Gludio")];
}

/// Register + place a sowable monster (a `canBeSown` Monster) at the origin.
/// Uses `NPC_OID` so `is_npc_oid` (which range-checks the object id) accepts it.
fn add_sowable_mob(world: &mut World, npc_id: i32, level: i32) {
    let mut t = crate::data::npc_data::default_template(npc_id);
    t.type_name = "Monster".into();
    t.level = level;
    t.base_hp_max = 100.0;
    t.base_mp_max = 30.0;
    t.can_be_sown = true;
    world.data.npc_data.insert_for_test(t);
    add_test_npc(world, NPC_OID, npc_id, "Monster", level, 0, 0, 0);
}

/// `player` is casting the sowing skill of a seed on `NPC_OID`.
fn cast_seed(world: &mut World, player: i32, seed_id: i32) {
    if world.data.item_data.get(seed_id).is_none() {
        add_stackable_item(world, seed_id, 5);
    }
    let seed_oid = inventory::add_inventory_item(world, player, seed_id, 1).unwrap()[0];
    let cast = model::CastState {
        target_object_id: NPC_OID,
        item_object_id: Some(seed_oid),
        ..Default::default()
    };
    world.objects.add_components(&player, Casting(cast));
}

fn seeds_of(world: &World, player: i32, seed_id: i32) -> i64 {
    world
        .objects
        .get_component::<Inventory>(&player)
        .unwrap()
        .count_of(seed_id)
}

/// Both sow the same monster. The faster one owns the crop, and the seed of the
/// other is not wasted.
#[test]
fn the_faster_of_two_sowers_owns_the_crop() {
    use crate::game_loop::skills::effects::apply_sow;
    use crate::model::npc::Npc;
    const SLOWER: i32 = 101;

    let (mut world, _rx) = chamberlain_world();
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10));
    world.data.manor.insert_for_test(seed(1, 5017, 5068, 13));
    add_sowable_mob(&mut world, 45001, 10);
    let mut slower_rx = ingame_player(&mut world, 2, SLOWER, 0, 0, 0);
    cast_seed(&mut world, SOWER, 5016);
    cast_seed(&mut world, SLOWER, 5017);
    drain(&mut slower_rx);

    world.force_roll(0);
    apply_sow(&mut world, SOWER, NPC_OID);
    apply_sow(&mut world, SLOWER, NPC_OID);

    let npc = world.objects.get_component::<Npc>(&NPC_OID).unwrap();
    assert_eq!(npc.seeder_object_id, SOWER);
    assert_eq!(npc.harvest_item, Some((5073, 1)));
    assert_eq!(seeds_of(&world, SOWER, 5016), 0);
    assert_eq!(seeds_of(&world, SLOWER, 5017), 1);
    assert_eq!(
        system_messages(&mut slower_rx),
        [server_packets::sm_ids::THE_SEED_HAS_BEEN_SOWN]
    );
}

#[test]
fn sowing_never_has_less_than_one_percent_chance() {
    use crate::game_loop::skills::effects::calc_sow_success;
    assert!(calc_sow_success(10, true, 80, 80, 0));
    assert!(!calc_sow_success(10, true, 80, 80, 1));
}

/// **Sow a seed on a monster, then harvest the crop from its corpse.** A
/// successful `Sow` marks the mob seeded and stashes the crop; a successful
/// `Harvesting` on the dead mob hands it over (and clears it).
#[test]
fn sow_then_harvest_yields_the_crop() {
    use crate::game_loop::skills::effects::{apply_harvesting, apply_sow};
    use crate::model::components::stats::Vitals;
    use crate::model::npc::Npc;

    let (mut world, mut rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10)); // seed 5016 → crop 5073, lvl 10
    add_stackable_item(&mut world, 5073, 50);
    add_sowable_mob(&mut world, 45001, 10);

    cast_seed(&mut world, 100, 5016);
    // Sow: a forced roll of 0 is under any positive chance → success.
    world.force_roll(0);
    drain(&mut rx);
    apply_sow(&mut world, 100, NPC_OID);
    {
        // Java's success leg: the item-get sound, then the result message —
        // sent solo here because this sower has no party.
        let pkts = drain(&mut rx);
        assert!(
            ids_after_opcode(&pkts, server_packets::opcodes::SYSTEM_MESSAGE)
                .contains(&server_packets::sm_ids::THE_SEED_WAS_SUCCESSFULLY_SOWN),
            "the sower is told the seed took"
        );
        assert!(
            pkts.iter()
                .any(|p| p[0] == server_packets::opcodes::PLAY_SOUND),
            "ITEMSOUND_QUEST_ITEMGET accompanies a successful sow"
        );
    }
    {
        let npc = world.objects.get_component::<Npc>(&NPC_OID).unwrap();
        assert!(npc.seeded, "the mob is now seeded");
        assert_eq!(
            npc.harvest_item,
            Some((5073, 1)),
            "one crop stashed (RateDropManor = 1)"
        );
    }

    // The mob dies; the seeder harvests its corpse.
    world
        .objects
        .get_component_mut::<Vitals>(&NPC_OID)
        .unwrap()
        .dead = true;
    world.force_roll(0);
    apply_harvesting(&mut world, 100, NPC_OID);
    assert_eq!(
        inv_count(&world, 5073),
        1,
        "the harvester received the crop"
    );
    assert!(
        world
            .objects
            .get_component::<Npc>(&NPC_OID)
            .unwrap()
            .harvest_item
            .is_none(),
        "the crop can't be harvested twice"
    );
}

/// **Only the seeder may harvest.** A different player's `Harvesting` cast on a
/// sown corpse yields nothing and leaves the crop stashed.
#[test]
fn harvest_refused_when_not_the_seeder() {
    use crate::game_loop::skills::effects::apply_harvesting;
    use crate::model::components::stats::Vitals;
    use crate::model::npc::Npc;

    let (mut world, _rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10));
    add_stackable_item(&mut world, 5073, 50);
    add_sowable_mob(&mut world, 45001, 10);
    // Already sown+seeded by player 100, and dead.
    {
        let npc = world.objects.get_component_mut::<Npc>(&NPC_OID).unwrap();
        npc.seeder_object_id = 100;
        npc.seeded = true;
        npc.harvest_item = Some((5073, 1));
    }
    world
        .objects
        .get_component_mut::<Vitals>(&NPC_OID)
        .unwrap()
        .dead = true;

    // A different, real player (999, not the seeder) tries to harvest.
    let mut rx2 = ingame_player(&mut world, 2, 999, 0, 0, 0);
    world.force_roll(0);
    drain(&mut rx2);
    apply_harvesting(&mut world, 999, NPC_OID);
    assert_eq!(inv_count(&world, 5073), 0, "a non-seeder harvests nothing");
    assert!(
        ids_after_opcode(&drain(&mut rx2), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::YOU_ARE_NOT_AUTHORIZED_TO_HARVEST),
        "Java tells the interloper why nothing happened"
    );
    assert!(
        world
            .objects
            .get_component::<Npc>(&NPC_OID)
            .unwrap()
            .harvest_item
            .is_some(),
        "the crop is left for the seeder"
    );
}

const SOWER: i32 = 100;
const PARTY_MEMBER: i32 = 999;

/// `SOWER` and `PARTY_MEMBER` are in one party. The sower's monster is dead and
/// holds `crop_count` crops.
fn party_at_a_sown_corpse(
    crop_count: i64,
) -> (
    World,
    UnboundedReceiver<bytes::Bytes>,
    UnboundedReceiver<bytes::Bytes>,
) {
    use crate::model::npc::Npc;

    let (mut world, mut sower_rx) = chamberlain_world();
    let mut member_rx = ingame_player(&mut world, 2, PARTY_MEMBER, 0, 0, 0);
    make_party(
        &mut world,
        &[SOWER, PARTY_MEMBER],
        model::party::LootRule::FindersKeepers,
    );
    add_stackable_item(&mut world, 5073, 50);
    let level = world.objects.get_component::<Player>(&SOWER).unwrap().level;
    add_sowable_mob(&mut world, 45001, level);
    let npc = world.objects.get_component_mut::<Npc>(&NPC_OID).unwrap();
    npc.seeder_object_id = SOWER;
    npc.seeded = true;
    npc.harvest_item = Some((5073, crop_count));
    world
        .objects
        .get_component_mut::<crate::model::components::stats::Vitals>(&NPC_OID)
        .unwrap()
        .dead = true;
    drain(&mut sower_rx);
    drain(&mut member_rx);
    (world, sower_rx, member_rx)
}

fn system_messages(rx: &mut UnboundedReceiver<bytes::Bytes>) -> Vec<i16> {
    ids_after_opcode(&drain(rx), server_packets::opcodes::SYSTEM_MESSAGE)
}

#[test]
fn a_party_member_of_the_sower_may_harvest_and_the_party_is_told() {
    use crate::game_loop::skills::effects::apply_harvesting;
    use server_packets::{SmParam, sm_ids};

    for crop_count in [1, 3] {
        let (mut world, mut sower_rx, mut member_rx) = party_at_a_sown_corpse(crop_count);
        apply_harvesting(&mut world, PARTY_MEMBER, NPC_OID);
        assert_eq!(item_count(&world, PARTY_MEMBER, 5073), crop_count);

        let harvester_name = SmParam::Text(format!("P{PARTY_MEMBER}"));
        let expected = if crop_count == 1 {
            server_packets::system_message_with(
                sm_ids::S1_HARVESTED_S2_S,
                &[harvester_name, SmParam::ItemName(5073)],
            )
        } else {
            server_packets::system_message_with(
                sm_ids::S1_HARVESTED_S3_S2_S,
                &[
                    harvester_name,
                    SmParam::ItemName(5073),
                    SmParam::Long(crop_count),
                ],
            )
        };
        assert!(drain(&mut sower_rx).iter().any(|p| p[..] == expected[..]));
        let own_messages = system_messages(&mut member_rx);
        assert!(!own_messages.contains(&sm_ids::S1_HARVESTED_S2_S));
        assert!(!own_messages.contains(&sm_ids::S1_HARVESTED_S3_S2_S));
    }
}

#[test]
fn a_failed_harvest_destroys_the_crop() {
    use crate::game_loop::skills::effects::apply_harvesting;
    use server_packets::sm_ids::THE_HARVEST_HAS_FAILED;

    let (mut world, mut sower_rx, _member_rx) = party_at_a_sown_corpse(1);
    // Fifteen levels apart: 50 % of the harvests succeed.
    world
        .objects
        .get_component_mut::<Player>(&SOWER)
        .unwrap()
        .level += 15;
    world.force_roll(98);
    apply_harvesting(&mut world, SOWER, NPC_OID);
    assert_eq!(system_messages(&mut sower_rx), [THE_HARVEST_HAS_FAILED]);

    world.force_roll(0);
    apply_harvesting(&mut world, SOWER, NPC_OID);
    assert_eq!(inv_count(&world, 5073), 0, "nothing left to harvest");
}

#[test]
fn harvesting_after_a_failed_sow_says_that_the_seed_was_not_sown() {
    use crate::game_loop::skills::effects::apply_harvesting;

    let (mut world, mut sower_rx, _member_rx) = party_at_a_sown_corpse(1);
    world
        .objects
        .get_component_mut::<crate::model::npc::Npc>(&NPC_OID)
        .unwrap()
        .seeded = false;
    apply_harvesting(&mut world, SOWER, NPC_OID);
    assert_eq!(
        system_messages(&mut sower_rx),
        [server_packets::sm_ids::THE_HARVEST_FAILED_BECAUSE_THE_SEED_WAS_NOT_SOWN]
    );
}

/// The test world's `item_data` is `empty()`; register a stackable Etc item
/// (cloned from the always-present Adena template) so crops/rewards stack and
/// carry a reference price.
fn add_stackable_item(world: &mut World, item_id: i32, price: i64) {
    let mut t = world
        .data
        .item_data
        .get(ADENA_ID)
        .cloned()
        .expect("adena template present");
    t.item_id = item_id;
    t.name = format!("TestItem{item_id}");
    t.price = price;
    t.is_stackable = true;
    world.data.item_data.insert_for_test(t);
}

/// A player buys seeds at a Manor Manager: adena leaves, the seeds arrive, and
/// the manor's current-period stock drops by the amount bought.
#[test]
fn buy_seed_trades_adena_for_seeds_and_decrements_stock() {
    let (mut world, _rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    // The sale needs a castle with an owner for the vault to exist.
    add_gludio(&mut world);
    own_castle(&mut world, 1);
    // Gludio Manor Manager (35103), manor_id 1. Seed 5016 is a real item.
    add_manor_manager(&mut world, 702, 35103, 1);
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10));
    world.manor.set_seed_production(
        1,
        false,
        vec![SeedProduction {
            seed_id: 5016,
            amount: 500,
            price: 10,
            start_amount: 500,
        }],
    );
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 1_000);

    // Buy 5 of seed 5016 (price 10 → 50 adena).
    let mut w = PacketWriter::new();
    w.write_i32(1); // manor id
    w.write_i32(1); // count
    w.write_i32(5016);
    w.write_i32(5);
    crate::game_loop::manor::handle_request_buy_seed(&mut world, 1, &w.into_bytes());

    assert_eq!(inv_count(&world, 5016), 5, "the buyer received 5 seeds");
    assert_eq!(inv_count(&world, ADENA_ID), 950, "50 adena was taken");
    assert_eq!(
        world.manor.seed_product(1, 5016, false).unwrap().amount,
        495,
        "the manor's stock dropped by 5"
    );
    assert_eq!(
        crate::game_loop::siege::treasury::seed_income(&world, 1),
        23,
        "the system takes 40 % of the 50 adena and Aden a quarter of the rest"
    );
}

/// **Seed money paid at a castle nobody owns leaves the economy.** Java's
/// `addToTreasuryNoTax` returns early on `_ownerId <= 0`, so the buyer is still
/// charged and the stock still drops — the adena just goes nowhere.
#[test]
fn buy_seed_at_an_unowned_castle_banks_nothing() {
    let (mut world, _rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    add_gludio(&mut world); // …but no owning clan
    add_manor_manager(&mut world, 702, 35103, 1);
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10));
    world.manor.set_seed_production(
        1,
        false,
        vec![SeedProduction {
            seed_id: 5016,
            amount: 500,
            price: 10,
            start_amount: 500,
        }],
    );
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 1_000);

    let mut w = PacketWriter::new();
    w.write_i32(1);
    w.write_i32(1);
    w.write_i32(5016);
    w.write_i32(5);
    crate::game_loop::manor::handle_request_buy_seed(&mut world, 1, &w.into_bytes());

    assert_eq!(inv_count(&world, ADENA_ID), 950, "the buyer still paid");
    assert_eq!(crate::game_loop::siege::treasury::treasury(&world, 1), 0);
}

/// The purchase is refused (no adena taken, no stock change) when the buyer
/// can't afford it.
#[test]
fn buy_seed_refused_without_adena() {
    let (mut world, _rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    add_manor_manager(&mut world, 702, 35103, 1);
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10));
    world.manor.set_seed_production(
        1,
        false,
        vec![SeedProduction {
            seed_id: 5016,
            amount: 500,
            price: 10,
            start_amount: 500,
        }],
    );
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 10); // far short of 50

    let mut w = PacketWriter::new();
    w.write_i32(1);
    w.write_i32(1);
    w.write_i32(5016);
    w.write_i32(5);
    crate::game_loop::manor::handle_request_buy_seed(&mut world, 1, &w.into_bytes());

    assert_eq!(inv_count(&world, 5016), 0, "no seeds delivered");
    assert_eq!(inv_count(&world, ADENA_ID), 10, "no adena taken");
    assert_eq!(
        world.manor.seed_product(1, 5016, false).unwrap().amount,
        500,
        "stock unchanged"
    );
}

/// Buying more than the manor stocks is refused outright (Java's
/// `sp.getAmount() < count` guard).
#[test]
fn buy_seed_refused_when_overdrawing_stock() {
    let (mut world, _rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    add_manor_manager(&mut world, 702, 35103, 1);
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10));
    world.manor.set_seed_production(
        1,
        false,
        vec![SeedProduction {
            seed_id: 5016,
            amount: 3,
            price: 10,
            start_amount: 500,
        }],
    );
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 1_000);

    let mut w = PacketWriter::new();
    w.write_i32(1);
    w.write_i32(1);
    w.write_i32(5016);
    w.write_i32(10); // only 3 in stock
    crate::game_loop::manor::handle_request_buy_seed(&mut world, 1, &w.into_bytes());

    assert_eq!(inv_count(&world, 5016), 0, "no seeds delivered on overdraw");
    assert_eq!(inv_count(&world, ADENA_ID), 1_000, "no adena taken");
    assert_eq!(
        world.manor.seed_product(1, 5016, false).unwrap().amount,
        3,
        "stock unchanged"
    );
}

/// A player sells crops at the crop's own Manor Manager: the reward item
/// arrives, the crops leave the inventory, the procurement stock drops, and
/// **no** cross-manor fee is charged.
#[test]
fn sell_crop_same_manor_pays_reward_without_fee() {
    let (mut world, _rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    add_manor_manager(&mut world, 702, 35103, 1); // manager's castle = manor 1
    // Catalogue: crop 5073 yields reward item 1864 (reward type 1).
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10));
    add_stackable_item(&mut world, 5073, 50); // the crop
    add_stackable_item(&mut world, 1864, 20); // the reward
    world.manor.set_crop_procure(
        1,
        false,
        vec![CropProcure {
            crop_id: 5073,
            amount: 100,
            price: 1_000_000,
            start_amount: 100,
            reward_type: 1,
        }],
    );
    let crop_oid = inventory::add_inventory_item(&mut world, 100, 5073, 20).unwrap()[0];
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 10_000);

    // Sell 10 crops registered at manor 1.
    let mut w = PacketWriter::new();
    w.write_i32(1); // count
    w.write_i32(crop_oid);
    w.write_i32(5073);
    w.write_i32(1); // item's manor
    w.write_i32(10);
    crate::game_loop::manor::handle_request_procure_crop_list(&mut world, 1, &w.into_bytes());

    assert_eq!(inv_count(&world, 5073), 10, "10 crops were sold");
    assert!(inv_count(&world, 1864) > 0, "the reward item was paid out");
    assert_eq!(
        inv_count(&world, ADENA_ID),
        10_000,
        "no fee at the crop's own manor"
    );
    assert_eq!(
        world.manor.crop_procure_for(1, 5073, false).unwrap().amount,
        90,
        "procurement stock dropped by 10"
    );
}

/// Selling a crop at a *different* castle's Manor Manager charges the Java 5 %
/// adena fee.
#[test]
fn sell_crop_cross_manor_charges_five_percent_fee() {
    let (mut world, _rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    add_manor_manager(&mut world, 702, 35103, 1); // manager's castle = manor 1
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10));
    add_stackable_item(&mut world, 5073, 50);
    add_stackable_item(&mut world, 1864, 20);
    // The crop's procurement is registered at manor 2, not the manager's 1.
    world.manor.set_crop_procure(
        2,
        false,
        vec![CropProcure {
            crop_id: 5073,
            amount: 100,
            price: 1_000_000,
            start_amount: 100,
            reward_type: 1,
        }],
    );
    let crop_oid = inventory::add_inventory_item(&mut world, 100, 5073, 20).unwrap()[0];
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 1_000_000);

    // Sell 10 crops registered at manor 2 → price 10,000,000 → fee 500,000.
    let mut w = PacketWriter::new();
    w.write_i32(1);
    w.write_i32(crop_oid);
    w.write_i32(5073);
    w.write_i32(2); // item's manor (≠ the manager's)
    w.write_i32(10);
    crate::game_loop::manor::handle_request_procure_crop_list(&mut world, 1, &w.into_bytes());

    assert_eq!(inv_count(&world, 5073), 10, "10 crops were sold");
    assert!(inv_count(&world, 1864) > 0, "the reward item was paid out");
    assert_eq!(
        inv_count(&world, ADENA_ID),
        500_000,
        "the 5% cross-manor fee (500,000) was taken"
    );
    assert_eq!(
        world.manor.crop_procure_for(2, 5073, false).unwrap().amount,
        90,
        "manor 2's procurement dropped by 10"
    );
}

/// A crop line sent twice passes the up-front check twice (20 held, 20 asked
/// for each time), but only the first can be paid out: the second finds the
/// crops gone and neither drains the procurement nor pays a second reward.
#[test]
fn sell_crop_repeated_line_is_paid_once() {
    let (mut world, _rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    add_manor_manager(&mut world, 702, 35103, 1);
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10));
    add_stackable_item(&mut world, 5073, 50);
    add_stackable_item(&mut world, 1864, 20);
    world.manor.set_crop_procure(
        1,
        false,
        vec![CropProcure {
            crop_id: 5073,
            amount: 100,
            price: 1_000_000,
            start_amount: 100,
            reward_type: 1,
        }],
    );
    let crop_oid = inventory::add_inventory_item(&mut world, 100, 5073, 20).unwrap()[0];
    let mut w = PacketWriter::new();
    w.write_i32(2);
    for _ in 0..2 {
        w.write_i32(crop_oid);
        w.write_i32(5073);
        w.write_i32(1);
        w.write_i32(20);
    }
    crate::game_loop::manor::handle_request_procure_crop_list(&mut world, 1, &w.into_bytes());

    assert_eq!(inv_count(&world, 5073), 0, "the 20 crops were sold");
    assert_eq!(
        world.manor.crop_procure_for(1, 5073, false).unwrap().amount,
        80,
        "the procurement dropped by 20, not 40"
    );
    // 20 crops at 1,000,000 each, paid in reward items worth 20 apiece.
    assert_eq!(
        inv_count(&world, 1864),
        1_000_000,
        "one reward, for 20 crops"
    );
}

/// A manager of Gludio, which buys crop 5073 for a reward worth 20 adena, and a
/// player with 20 crops.
fn crop_market(crop_price: i64) -> (World, UnboundedReceiver<bytes::Bytes>, i32) {
    let (mut world, mut rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    add_manor_manager(&mut world, 702, 35103, 1);
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10));
    add_stackable_item(&mut world, 5073, 50);
    add_stackable_item(&mut world, 1864, 20);
    let procure = CropProcure {
        crop_id: 5073,
        amount: 100,
        price: crop_price,
        start_amount: 100,
        reward_type: 1,
    };
    world.manor.set_crop_procure(1, false, vec![procure]);
    let crop_oid = inventory::add_inventory_item(&mut world, 100, 5073, 20).unwrap()[0];
    drain(&mut rx);
    (world, rx, crop_oid)
}

fn sell_crops(world: &mut World, crop_oid: i32, count: i32) {
    let mut w = PacketWriter::new();
    for value in [1, crop_oid, 5073, 1, count] {
        w.write_i32(value);
    }
    crate::game_loop::manor::handle_request_procure_crop_list(world, 1, &w.into_bytes());
}

/// One crop for 5 adena is a quarter of a reward.
#[test]
fn a_part_of_a_reward_is_the_chance_for_a_whole_one() {
    for (roll, rewards) in [(4, 1), (5, 0)] {
        let (mut world, mut rx, crop_oid) = crop_market(5);
        world.force_roll(roll);
        sell_crops(&mut world, crop_oid, 1);
        assert_eq!(inv_count(&world, 1864), rewards);
        assert_eq!(inv_count(&world, 5073), 19, "sold either way");
        assert!(system_messages(&mut rx).contains(&server_packets::sm_ids::TRADED_S2_OF_CROP_S1));
    }
}

#[test]
fn crops_are_not_sold_without_room_for_the_reward() {
    use server_packets::sm_ids;
    let (mut world, mut rx, crop_oid) = crop_market(20);
    world.cfg.character.inventory_max_no_dwarf = 1;
    sell_crops(&mut world, crop_oid, 10);
    assert_eq!(system_messages(&mut rx), [sm_ids::YOUR_INVENTORY_IS_FULL]);
    assert_eq!(inv_count(&world, 5073), 20);

    let (mut world, mut rx, crop_oid) = crop_market(20);
    let mut reward = world.data.item_data.get(1864).cloned().unwrap();
    reward.weight = 100_000_000;
    world.data.item_data.insert_for_test(reward);
    sell_crops(&mut world, crop_oid, 10);
    assert_eq!(
        system_messages(&mut rx),
        [sm_ids::YOU_HAVE_EXCEEDED_THE_WEIGHT_LIMIT]
    );
    assert_eq!(inv_count(&world, 5073), 20);
}

#[test]
fn the_manager_does_not_trade_during_the_maintenance() {
    let (mut world, mut rx, crop_oid) = crop_market(20);
    world.manor.set_mode(ManorMode::Maintenance);
    sell_crops(&mut world, crop_oid, 10);
    assert_eq!(
        system_messages(&mut rx),
        [server_packets::sm_ids::THE_MANOR_SYSTEM_IS_CURRENTLY_UNDER_MAINTENANCE]
    );
    assert_eq!(inv_count(&world, 5073), 20);
}

/// A sell for crops the player doesn't hold is rejected outright (no stock
/// change), matching Java's item-validation `ActionFailed` + return.
#[test]
fn sell_crop_rejected_when_item_missing() {
    let (mut world, _rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    add_manor_manager(&mut world, 702, 35103, 1);
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10));
    world.manor.set_crop_procure(
        1,
        false,
        vec![CropProcure {
            crop_id: 5073,
            amount: 100,
            price: 1_000_000,
            start_amount: 100,
            reward_type: 1,
        }],
    );
    // The player holds no crops; object id 999999 is bogus.
    let mut w = PacketWriter::new();
    w.write_i32(1);
    w.write_i32(999_999);
    w.write_i32(5073);
    w.write_i32(1);
    w.write_i32(10);
    crate::game_loop::manor::handle_request_procure_crop_list(&mut world, 1, &w.into_bytes());

    assert_eq!(inv_count(&world, 1864), 0, "no reward paid on a bogus sell");
    assert_eq!(
        world.manor.crop_procure_for(1, 5073, false).unwrap().amount,
        100,
        "procurement stock unchanged"
    );
}

/// Gludio's Chamberlain of Light (35100) at the origin, plus an in-game player
/// standing on it. Returns the world and the player's packet receiver.
fn chamberlain_world() -> (World, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, _db, _link) = quest_test_world();
    add_test_npc(&mut world, 701, 35100, "Merchant", 75, 0, 0, 0);
    let rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    (world, rx)
}

/// **The chamberlain's manor button gates on castle ownership specifically.**
/// A clan *leader* (who holds every privilege) who owns a *different* castle is
/// still refused at Gludio's chamberlain — it's the ownership check, not the
/// privilege check, doing the gating. The Gludio owner gets the console.
#[test]
fn manor_button_gates_on_ownership() {
    let (mut world, mut rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;

    // Leader of a clan that owns Dion (castle 2), not Gludio (castle 1) → the
    // privilege check passes (leader) but ownership does not → refusal page.
    own_castle(&mut world, 2);
    bypass_from_open_page(&mut world, 1, "npc_701_Quest CastleChamberlain manor");
    let html = served_html(&mut rx).expect("a page is served to a non-owner");
    assert!(
        html.contains("not authorized"),
        "the wrong castle's owner sees chamberlain-21 (not authorized), got: {html}"
    );

    // Now that same clan owns Gludio (castle 1 — the chamberlain 35100's
    // castle) → the console.
    world.clans.get_mut(&500).unwrap().castle_id = 1;
    bypass_from_open_page(&mut world, 1, "npc_701_Quest CastleChamberlain manor");
    let html = served_html(&mut rx).expect("a page is served to the owner");
    assert!(
        html.contains("manor_menu_select"),
        "the owner sees manor.html (its buttons send manor_menu_select), got: {html}"
    );
}

/// **The manor button also gates on the `CS_MANOR_ADMIN` privilege.** A clan
/// member who owns the castle but lacks the manor-admin privilege is refused.
#[test]
fn manor_button_gates_on_privilege() {
    let (mut world, mut rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    own_castle(&mut world, 1);
    // Demote player 100 from leader to a privilege-less member: ownership holds
    // but `CS_MANOR_ADMIN` does not.
    world.clans.get_mut(&500).unwrap().leader_id = 999;
    let p = world.objects.get_component_mut::<Player>(&100).unwrap();
    p.clan_privs = 0;

    bypass_from_open_page(&mut world, 1, "npc_701_Quest CastleChamberlain manor");
    let html = served_html(&mut rx).expect("a page is served");
    assert!(
        html.contains("not authorized"),
        "an owner without CS_MANOR_ADMIN is refused, got: {html}"
    );
}

/// **When the manor is disabled the button only chats "deactivated".** No
/// console page is served (Java's `player.sendMessage` branch).
#[test]
fn manor_button_deactivated_when_disabled() {
    let (mut world, mut rx) = chamberlain_world();
    world.cfg.general.allow_manor = false; // the dist default
    own_castle(&mut world, 1);

    bypass_from_open_page(&mut world, 1, "npc_701_Quest CastleChamberlain manor");
    // No manor/console html is served — the manor branch returns nothing.
    assert!(
        served_html(&mut rx).is_none(),
        "a disabled manor serves no console page"
    );
}

/// **The manor "Seeds/Crops status" button sends the reference table.** Request
/// 5 (`manor_menu_select?ask=5`) → `ExShowManorDefaultInfo` with one line per
/// distinct crop id (Java `CastleManorManager.getCrops`).
#[test]
fn manor_menu_select_request5_sends_default_info() {
    let (mut world, mut rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    // CT_0 `CastleChamberlain.onNpcManorBypass` answers only the owner.
    own_castle(&mut world, 1);
    // Two distinct crops (5073, 5074) plus a duplicate of 5073 in another
    // castle — the reference table dedupes by crop id.
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10));
    world.data.manor.insert_for_test(seed(1, 5017, 5074, 11));
    world.data.manor.insert_for_test(seed(2, 5018, 5073, 10)); // dup crop 5073
    // The manor menu resolves its NPC through the last folk NPC (the
    // chamberlain the player just clicked).
    world.objects.add_components(&100, LastFolkNpc(701));

    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body("manor_menu_select?ask=5&state=-1&time=0"),
    );
    let pkt = default_info_packet(&mut rx).expect("ExShowManorDefaultInfo was sent");
    // [0xFE][ex u16][hideButtons][count i32 LE]…
    let count = i32::from_le_bytes(pkt[4..8].try_into().unwrap());
    assert_eq!(count, 2, "two distinct crops in the reference table");
}

/// **A disabled manor sends no reference table.** The `manor_menu_select`
/// bypass no-ops when `AllowManor=False`.
#[test]
fn manor_menu_select_gated_when_disabled() {
    let (mut world, mut rx) = chamberlain_world();
    world.cfg.general.allow_manor = false;
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10));
    world.objects.add_components(&100, LastFolkNpc(701));

    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body("manor_menu_select?ask=5&state=-1&time=0"),
    );
    assert!(
        default_info_packet(&mut rx).is_none(),
        "no manor packet when the manor is disabled"
    );
}

/// **Requests 3/4 send the castle's live seed-production / crop-procure state.**
/// The "Seed Purchase" view (request 3) → `ExShowSeedInfo`; "Crop Sales"
/// (request 4) → `ExShowCropInfo`, each carrying the runtime `ManorState` list.
#[test]
fn manor_menu_select_requests_3_and_4_send_live_state() {
    let (mut world, mut rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    // CT_0 `CastleChamberlain.onNpcManorBypass` answers only the owner.
    own_castle(&mut world, 1);
    // Catalogue (for level/reward resolution) + live state for Gludio.
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10));
    world.manor.set_seed_production(
        1,
        false,
        vec![SeedProduction {
            seed_id: 5016,
            amount: 700,
            price: 3,
            start_amount: 1000,
        }],
    );
    world.manor.set_crop_procure(
        1,
        false,
        vec![CropProcure {
            crop_id: 5073,
            amount: 40,
            price: 9,
            start_amount: 50,
            reward_type: 1,
        }],
    );
    world.objects.add_components(&100, LastFolkNpc(701));

    // Request 3 → ExShowSeedInfo, one seed line.
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body("manor_menu_select?ask=3&state=-1&time=0"),
    );
    let pkt = ex_packet(&mut rx, server_packets::opcodes::EX_SHOW_SEED_INFO)
        .expect("ExShowSeedInfo sent");
    // [0xFE][ex u16][hide][manorId i32][unknown i32][count i32]…
    assert_eq!(i32::from_le_bytes(pkt[12..16].try_into().unwrap()), 1);
    assert_eq!(
        i32::from_le_bytes(pkt[16..20].try_into().unwrap()),
        5016,
        "the seed id"
    );

    // Request 4 → ExShowCropInfo, one crop line.
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body("manor_menu_select?ask=4&state=-1&time=0"),
    );
    let pkt = ex_packet(&mut rx, server_packets::opcodes::EX_SHOW_CROP_INFO)
        .expect("ExShowCropInfo sent");
    assert_eq!(i32::from_le_bytes(pkt[12..16].try_into().unwrap()), 1);
    assert_eq!(
        i32::from_le_bytes(pkt[16..20].try_into().unwrap()),
        5073,
        "the crop id"
    );
}

/// **The manor state loads at boot, grouped by castle/period and filtered to
/// known ids** (Java `CastleManorManager.loadDb`'s "don't load unknown"). An
/// unknown seed row and unknown crop row are dropped.
#[test]
fn manor_state_loads_at_boot() {
    let (mut world, _db, _l) = quest_test_world();
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10));

    handle_db_event(
        &mut world,
        DbEvent::ManorLoaded {
            production: vec![
                // Known seed, current period.
                db::ManorProductionRow {
                    castle_id: 1,
                    seed_id: 5016,
                    amount: 500,
                    start_amount: 500,
                    price: 3,
                    next_period: false,
                },
                // Unknown seed → dropped.
                db::ManorProductionRow {
                    castle_id: 1,
                    seed_id: 999_999,
                    amount: 1,
                    start_amount: 1,
                    price: 1,
                    next_period: false,
                },
            ],
            procure: vec![
                // Known crop, next period.
                db::ManorProcureRow {
                    castle_id: 1,
                    crop_id: 5073,
                    amount: 20,
                    start_amount: 20,
                    price: 9,
                    reward_type: 1,
                    next_period: true,
                },
                // Unknown crop → dropped.
                db::ManorProcureRow {
                    castle_id: 1,
                    crop_id: 999_998,
                    amount: 1,
                    start_amount: 1,
                    price: 1,
                    reward_type: 0,
                    next_period: true,
                },
            ],
        },
    );

    // The known seed is in the current period; the unknown one was dropped.
    let prod = world.manor.seed_production(1, false);
    assert_eq!(prod.len(), 1, "one known seed loaded, unknown dropped");
    assert_eq!(prod[0].seed_id, 5016);
    assert_eq!(prod[0].amount, 500);
    // The crop was a next-period row → current period is empty.
    assert!(world.manor.crop_procure(1, false).is_empty());
    let proc = world.manor.crop_procure(1, true);
    assert_eq!(proc.len(), 1, "one known crop loaded, unknown dropped");
    assert_eq!(proc[0].crop_id, 5073);
    assert_eq!(proc[0].reward_type, 1);
}

/// **The daily mode cycle advances and rolls an owned castle's production.**
/// APPROVED → MAINTENANCE promotes the next-period setup to current; the cycle
/// then continues MAINTENANCE → MODIFIABLE → APPROVED.
#[test]
fn mode_cycle_rolls_owned_castle_production() {
    let (mut world, _rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    world
        .data
        .manor
        .insert_for_test(seed_full(1, 90001, 91001, 10, 8100, 8100));
    own_castle(&mut world, 1); // clan 500 owns Gludio
    // Owner set up next-period seed production; current is empty.
    world.manor.set_next_seed_production(
        1,
        vec![SeedProduction {
            seed_id: 90001,
            amount: 500,
            price: 3,
            start_amount: 500,
        }],
    );
    // Mode starts Approved (the settled daytime period).
    world.manor.set_mode(ManorMode::Approved);
    assert!(
        world.manor.seed_production(1, false).is_empty(),
        "current empty before roll"
    );

    // APPROVED → MAINTENANCE: the next-period setup rolls into current.
    crate::game_loop::manor::advance_manor_mode(&mut world);
    assert_eq!(world.manor.mode(), ManorMode::Maintenance);
    let cur = world.manor.seed_production(1, false);
    assert_eq!(cur.len(), 1, "the owner's setup is now the current period");
    assert_eq!(cur[0].seed_id, 90001);

    // The cycle continues.
    crate::game_loop::manor::advance_manor_mode(&mut world);
    assert_eq!(world.manor.mode(), ManorMode::Modifiable);
    crate::game_loop::manor::advance_manor_mode(&mut world);
    assert_eq!(world.manor.mode(), ManorMode::Approved);
}

/// **An unowned castle's manor does not roll.** Java skips castles with no owner
/// in `changeMode`, so a next-period setup on an ownerless castle stays put.
#[test]
fn mode_cycle_skips_unowned_castle() {
    let (mut world, _rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    world
        .data
        .manor
        .insert_for_test(seed_full(1, 90001, 91001, 10, 8100, 8100));
    // No clan owns castle 1.
    world.manor.set_next_seed_production(
        1,
        vec![SeedProduction {
            seed_id: 90001,
            amount: 500,
            price: 3,
            start_amount: 500,
        }],
    );
    world.manor.set_mode(ManorMode::Approved);

    crate::game_loop::manor::advance_manor_mode(&mut world);
    assert!(
        world.manor.seed_production(1, false).is_empty(),
        "an unowned castle's manor is not rolled"
    );
}

fn seed(castle_id: i32, seed_id: i32, crop_id: i32, level: i32) -> Seed {
    seed_full(castle_id, seed_id, crop_id, level, 0, 0)
}

fn seed_full(
    castle_id: i32,
    seed_id: i32,
    crop_id: i32,
    level: i32,
    limit_seeds: i32,
    limit_crops: i32,
) -> Seed {
    Seed {
        castle_id,
        seed_id,
        crop_id,
        mature_id: 0,
        level,
        reward1: 1864,
        reward2: 1878,
        alternative: false,
        limit_seeds,
        limit_crops,
    }
}

/// **The owner setup views (requests 7/8) are gated to the modifiable period.**
/// During the settled (`Approved`) period nothing is shown; once the manor is
/// `Modifiable` the seed/crop setup windows are sent.
#[test]
fn manor_setup_views_gated_by_period() {
    let (mut world, mut rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    // CT_0 `CastleChamberlain.onNpcManorBypass` answers only the owner.
    own_castle(&mut world, 1);
    // Seed id 90001 is not a real item ⇒ reference price defaults to 1.
    world
        .data
        .manor
        .insert_for_test(seed_full(1, 90001, 91001, 10, 8100, 8100));
    world.objects.add_components(&100, LastFolkNpc(701));

    // Approved (the default) → no setup window for request 7 or 8.
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body("manor_menu_select?ask=7&state=-1&time=0"),
    );
    assert!(
        ex_packet(&mut rx, server_packets::opcodes::EX_SHOW_SEED_SETTING).is_none(),
        "no seed setting during approved period"
    );

    // Modifiable → the seed setup and crop setup are sent.
    world.manor.set_mode(ManorMode::Modifiable);
    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body("manor_menu_select?ask=7&state=-1&time=0"),
    );
    let pkt = ex_packet(&mut rx, server_packets::opcodes::EX_SHOW_SEED_SETTING)
        .expect("ExShowSeedSetting sent when modifiable");
    // [0xFE][ex u16][manorId i32][size i32]…
    assert_eq!(
        i32::from_le_bytes(pkt[7..11].try_into().unwrap()),
        1,
        "one seed line"
    );

    handle_request_bypass_to_server(
        &mut world,
        1,
        &bypass_body("manor_menu_select?ask=8&state=-1&time=0"),
    );
    assert!(
        ex_packet(&mut rx, server_packets::opcodes::EX_SHOW_CROP_SETTING).is_some(),
        "ExShowCropSetting sent when modifiable"
    );
}

/// **RequestSetSeed writes the owner's next-period seed setup, filtering bad
/// lines.** A valid seed within its limit/price band is stored; an unknown
/// seed and an over-limit sale are dropped.
#[test]
fn request_set_seed_writes_next_period() {
    let (mut world, _rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    world.manor.set_mode(ManorMode::Modifiable);
    world
        .data
        .manor
        .insert_for_test(seed_full(1, 90001, 91001, 10, 8100, 8100));
    world
        .data
        .manor
        .insert_for_test(seed_full(2, 90002, 91002, 10, 8100, 8100));
    own_castle(&mut world, 1);
    world.objects.add_components(&100, LastFolkNpc(701));

    let mut w = PacketWriter::new();
    w.write_i32(1); // manor id
    w.write_i32(4); // count
    w.write_i32(90002); // a seed of another castle → dropped
    w.write_i32(10);
    w.write_i32(3);
    w.write_i32(90001);
    w.write_i32(500); // sales within the 8100 limit
    w.write_i32(3); // price within [0, 10]
    w.write_i32(90001);
    w.write_i32(999_999); // over the limit → dropped
    w.write_i32(3);
    w.write_i32(88888); // unknown seed → dropped
    w.write_i32(10);
    w.write_i32(3);
    crate::game_loop::manor::handle_request_set_seed(&mut world, 1, &w.into_bytes());

    let next = world.manor.seed_production(1, true);
    assert_eq!(next.len(), 1, "only the valid in-limit seed is stored");
    assert_eq!(next[0].seed_id, 90001);
    assert_eq!(next[0].start_amount, 500);
    assert_eq!(next[0].amount, 500);
    assert_eq!(next[0].price, 3);

    // The lord sets every seed to 0.
    let mut w = PacketWriter::new();
    for value in [1, 1, 90001, 0, 0] {
        w.write_i32(value);
    }
    crate::game_loop::manor::handle_request_set_seed(&mut world, 1, &w.into_bytes());
    assert!(world.manor.seed_production(1, true).is_empty());
}

/// **RequestSetSeed is refused outside the modifiable period.** In the settled
/// period the write is dropped (Java's `!isModifiablePeriod` → ActionFailed).
#[test]
fn request_set_seed_refused_when_not_modifiable() {
    let (mut world, _rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    // Mode stays Approved (the default).
    world
        .data
        .manor
        .insert_for_test(seed_full(1, 90001, 91001, 10, 8100, 8100));
    own_castle(&mut world, 1);
    world.objects.add_components(&100, LastFolkNpc(701));

    let mut w = PacketWriter::new();
    w.write_i32(1);
    w.write_i32(1);
    w.write_i32(90001);
    w.write_i32(500);
    w.write_i32(3);
    crate::game_loop::manor::handle_request_set_seed(&mut world, 1, &w.into_bytes());

    assert!(
        world.manor.seed_production(1, true).is_empty(),
        "no write outside the modifiable period"
    );
}

/// Find the `ExShowManorDefaultInfo` packet (EX 0xFE) among the
/// drained output.
fn default_info_packet(rx: &mut UnboundedReceiver<bytes::Bytes>) -> Option<Vec<u8>> {
    ex_packet(rx, server_packets::opcodes::EX_SHOW_MANOR_DEFAULT_INFO)
}

/// Find an EX packet (0xFE) with the given single-byte sub-op among the drained
/// output.
fn ex_packet(rx: &mut UnboundedReceiver<bytes::Bytes>, subop: i16) -> Option<Vec<u8>> {
    drain(rx)
        .into_iter()
        .find(|p| p.len() >= 8 && is_ex(p, subop))
}

/// The player clicks on the seed. Each target that cannot be sown has its message.
#[test]
fn a_seed_is_sown_only_on_the_right_target() {
    use crate::model::npc::Npc;
    use server_packets::sm_ids;

    let (mut world, mut rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    world.data.skill_data = dist::skills_owned();
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10));
    add_sowable_mob(&mut world, 45001, 10);
    add_stackable_item(&mut world, 5016, 10);
    let mut t = world.data.item_data.get(5016).cloned().unwrap();
    t.handler = crate::data::item_data::kinds::ItemHandler::Seed;
    t.item_skills = vec![(2097, 1)];
    world.data.item_data.insert_for_test(t);
    let seed_oid = inventory::add_inventory_item(&mut world, 100, 5016, 1).unwrap()[0];
    let mut click_seed = |world: &mut World| {
        drain(&mut rx);
        items::handle_use_item(world, 1, &use_item_body(seed_oid));
        system_messages(&mut rx)
    };

    world.objects.add_components(&100, TargetRef(None));
    let unavailable = [sm_ids::THE_TARGET_IS_UNAVAILABLE_FOR_SEEDING];
    assert_eq!(click_seed(&mut world), unavailable, "no target");
    world.objects.add_components(&100, TargetRef(Some(NPC_OID)));
    assert_eq!(
        click_seed(&mut world),
        unavailable,
        "outside every castle's land"
    );
    insert_tax_zone_for(&mut world, 2);
    assert_eq!(
        click_seed(&mut world),
        [sm_ids::THIS_SEED_MAY_NOT_BE_SOWN_HERE]
    );
    world.data.zone_data = crate::data::zone_data::ZoneData::empty();
    insert_tax_zone_for(&mut world, 1);
    let set_seeded = |world: &mut World, seeded: bool| {
        let npc = world.objects.get_component_mut::<Npc>(&NPC_OID).unwrap();
        npc.seeded = seeded;
    };
    set_seeded(&mut world, true);
    assert_eq!(click_seed(&mut world), [sm_ids::THE_SEED_HAS_BEEN_SOWN]);
    set_seeded(&mut world, false);
    assert!(!world.objects.has_component::<Casting>(&100));

    click_seed(&mut world);
    assert!(world.objects.has_component::<Casting>(&100));
    advance_world(&mut world, 30);
    assert_eq!(seeds_of(&world, 100, 5016), 0, "the seed is used up");
}

/// A `TaxZone` around the origin paying `castle_id`.
fn insert_tax_zone_for(world: &mut World, castle_id: i32) {
    world.data.zone_data.insert(crate::data::zone_data::Zone {
        id: 0,
        name: format!("test_tax_{castle_id}"),
        kind: crate::data::zone_data::ZoneKind::Tax,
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

// --- The rollover settlement (Java `CastleManorManager.changeMode`) ----------

const MATURE_ID: i32 = 91101;

/// A seed line whose crop matures into [`MATURE_ID`].
fn seed_with_mature(castle_id: i32, seed_id: i32, crop_id: i32) -> Seed {
    Seed {
        mature_id: MATURE_ID,
        ..seed_full(castle_id, seed_id, crop_id, 10, 8100, 8100)
    }
}

/// A world holding Gludio (owned by player 100's clan), the mature-crop item
/// template, and a closing period whose crops were partly sold.
fn settlement_world(sold: i64, left: i64, price: i64) -> (World, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    add_gludio(&mut world);
    own_castle(&mut world, 1);
    world
        .data
        .manor
        .insert_for_test(seed_with_mature(1, 90001, 91001));
    add_stackable_item(&mut world, MATURE_ID, 1);
    world.manor.set_crop_procure(
        1,
        false,
        vec![CropProcure {
            crop_id: 91001,
            amount: left,
            price,
            start_amount: sold + left,
            reward_type: 1,
        }],
    );
    world.manor.set_mode(ManorMode::Approved);
    (world, rx)
}

fn clan_wh_count(world: &World, clan_id: i32, item_id: i32) -> i64 {
    world
        .clans
        .get(&clan_id)
        .map_or(0, |c| c.warehouse.0.count_of(item_id))
}

/// **The closing period pays the owner and refunds the vault.** Crops players
/// sold are paid into the clan warehouse as *mature* crops at 90 %, and the
/// adena still reserved for crops nobody sold goes back to the treasury.
#[test]
fn rollover_pays_crops_to_the_warehouse_and_refunds_the_treasury() {
    // 60 of 100 crops sold at 7 adena, 40 still reserved.
    let (mut world, _rx) = settlement_world(60, 40, 7);

    crate::game_loop::manor::advance_manor_mode(&mut world);

    assert_eq!(
        clan_wh_count(&world, 500, MATURE_ID),
        54,
        "60 sold × 0.9 matured crops reached the clan warehouse"
    );
    assert_eq!(
        crate::game_loop::siege::treasury::treasury(&world, 1),
        40 * 7,
        "the unspent reservation went back to the vault"
    );
}

/// **A payout that rounds to nothing is Java's 90 % consolation item.** One crop
/// sold gives `(1 × 0.9) = 0`, which becomes 1 when `Rnd.get(99) < 90` — and
/// stays 0 on the other roll.
#[test]
fn a_rounded_down_payout_is_one_item_ninety_percent_of_the_time() {
    let (mut world, _rx) = settlement_world(1, 0, 7);
    world.force_roll(0); // < 90 → consolation item
    crate::game_loop::manor::advance_manor_mode(&mut world);
    assert_eq!(clan_wh_count(&world, 500, MATURE_ID), 1, "consolation item");

    let (mut world, _rx) = settlement_world(1, 0, 7);
    world.force_roll(95); // ≥ 90 → nothing at all
    crate::game_loop::manor::advance_manor_mode(&mut world);
    assert_eq!(clan_wh_count(&world, 500, MATURE_ID), 0, "no payout");
}

/// **A line that was never set up is skipped whole** (Java's
/// `startAmount > 0` guard) — no payout, no refund.
#[test]
fn an_unset_crop_line_settles_nothing() {
    let (mut world, _rx) = settlement_world(0, 0, 7);
    crate::game_loop::manor::advance_manor_mode(&mut world);
    assert_eq!(clan_wh_count(&world, 500, MATURE_ID), 0);
    assert_eq!(crate::game_loop::siege::treasury::treasury(&world, 1), 0);
}

/// **The next period is wiped when the treasury can't cover the one just
/// promoted.** With a full vault the setup survives the rollover.
#[test]
fn the_next_period_is_gated_on_the_treasury() {
    // A next-period crop setup worth 100 × 7 = 700 adena.
    let setup = |world: &mut World| {
        world.manor.set_crop_procure(
            1,
            true,
            vec![CropProcure {
                crop_id: 91001,
                amount: 100,
                price: 7,
                start_amount: 100,
                reward_type: 1,
            }],
        );
    };

    // Empty vault (the closing period refunds nothing): next is cleared.
    let (mut world, _rx) = settlement_world(0, 0, 7);
    setup(&mut world);
    crate::game_loop::manor::advance_manor_mode(&mut world);
    assert!(
        world.manor.crop_procure(1, true).is_empty(),
        "a castle that can't afford the promoted period loses its next setup"
    );

    // Same setup, but the vault covers the promoted period's 700 adena.
    let (mut world, _rx) = settlement_world(0, 0, 7);
    setup(&mut world);
    crate::game_loop::siege::treasury::add_to_treasury_no_tax(&mut world, 1, 700);
    crate::game_loop::manor::advance_manor_mode(&mut world);
    assert_eq!(
        world.manor.crop_procure(1, true).len(),
        1,
        "an affordable period keeps its next setup"
    );
}

/// **The rollover is written through.** Java `storeMe()`s after the APPROVED
/// transition; the port sends one `StoreManor` per rolled castle carrying both
/// periods.
#[test]
fn the_rollover_persists_the_manor() {
    let (mut world, _db, _link) = quest_test_world();
    world.cfg.general.allow_manor = true;
    add_test_npc(&mut world, 701, 35100, "Merchant", 75, 0, 0, 0);
    let _rx = ingame_player(&mut world, 1, 100, 0, 0, 0);
    add_gludio(&mut world);
    own_castle(&mut world, 1);
    world
        .data
        .manor
        .insert_for_test(seed_with_mature(1, 90001, 91001));
    world.manor.set_next_seed_production(
        1,
        vec![SeedProduction {
            seed_id: 90001,
            amount: 500,
            price: 3,
            start_amount: 500,
        }],
    );
    crate::game_loop::siege::treasury::add_to_treasury_no_tax(&mut world, 1, 10_000_000);
    world.manor.set_mode(ManorMode::Approved);
    let mut db = _db;
    drain_db(&mut db);

    crate::game_loop::manor::advance_manor_mode(&mut world);

    let stored = drain_db(&mut db).into_iter().find_map(|c| match c {
        db::DbCommand::StoreManor {
            castle_id: 1,
            production,
            ..
        } => Some(production),
        _ => None,
    });
    let production = stored.expect("the rolled castle was stored");
    assert_eq!(production.len(), 2, "both periods are written");
    assert!(
        production.iter().any(|r| !r.next_period) && production.iter().any(|r| r.next_period),
        "one current row and one next row"
    );
}

/// **Maintenance tells the owner's online leader the manor was updated**
/// (SM 884).
#[test]
fn maintenance_notifies_the_online_clan_leader() {
    let (mut world, mut rx) = settlement_world(0, 0, 7);
    world.manor.set_mode(ManorMode::Maintenance);
    drain(&mut rx);

    crate::game_loop::manor::advance_manor_mode(&mut world);

    assert!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::THE_MANOR_INFORMATION_HAS_BEEN_UPDATED),
        "the leader is told the manor information has been updated"
    );
}

/// **Approving the new period charges its cost to the treasury.**
#[test]
fn approving_charges_the_manor_cost() {
    let (mut world, _rx) = settlement_world(0, 0, 7);
    world.manor.set_crop_procure(
        1,
        true,
        vec![CropProcure {
            crop_id: 91001,
            amount: 100,
            price: 7,
            start_amount: 100,
            reward_type: 1,
        }],
    );
    crate::game_loop::siege::treasury::add_to_treasury_no_tax(&mut world, 1, 1_000);
    world.manor.set_mode(ManorMode::Modifiable);

    crate::game_loop::manor::advance_manor_mode(&mut world);

    assert_eq!(world.manor.mode(), ManorMode::Approved);
    assert_eq!(
        crate::game_loop::siege::treasury::treasury(&world, 1),
        300,
        "1000 − the period's 700 adena cost"
    );
    assert_eq!(
        world.manor.crop_procure(1, true).len(),
        1,
        "the setup stands"
    );
}

/// Without the money or without room for the crops, the plan does not run. It must
/// not run unpaid either: the money for unsold crops is paid back later, so that
/// would make adena.
#[test]
fn a_castle_that_cannot_pay_or_store_loses_its_plan() {
    for (treasury, warehouse_slots) in [(0, 100), (10_000, 0), (0, 0)] {
        let (mut world, mut rx) = settlement_world(0, 0, 7);
        plan_100_crops_at_7_adena(&mut world);
        crate::game_loop::siege::treasury::add_to_treasury_no_tax(&mut world, 1, treasury);
        world.cfg.character.warehouse_slots_clan = warehouse_slots;
        world.manor.set_mode(ManorMode::Modifiable);
        drain(&mut rx);

        crate::game_loop::manor::advance_manor_mode(&mut world);

        assert!(world.manor.crop_procure(1, true).is_empty());
        assert_eq!(system_messages(&mut rx), [server_packets::sm_ids::THE_AMOUNT_IS_NOT_SUFFICIENT_AND_SO_THE_MANOR_IS_NOT_IN_OPERATION]);
        for _ in 0..4 {
            crate::game_loop::manor::advance_manor_mode(&mut world);
        }
        assert_eq!(
            crate::game_loop::siege::treasury::treasury(&world, 1),
            treasury,
            "nothing was paid, so nothing comes back"
        );
    }
}

fn plan_100_crops_at_7_adena(world: &mut World) {
    let plan = CropProcure {
        crop_id: 91001,
        amount: 100,
        price: 7,
        start_amount: 100,
        reward_type: 1,
    };
    world.manor.set_crop_procure(1, true, vec![plan]);
}

/// Moves the clock of the server so that it is this hour now.
fn set_hour_of_day(hour: i64) {
    use crate::game_loop::time::{MILLIS_PER_DAY, MILLIS_PER_HOUR};
    let now = commons::util::now_millis();
    crate::game_loop::time::set_test_zone_offset(
        hour * MILLIS_PER_HOUR - now.rem_euclid(MILLIS_PER_DAY),
    );
}

/// A server that starts at `hour`, after it was stopped in `saved_mode`.
fn restart_manor(world: &mut World, saved_mode: ManorMode, hour: i64) {
    world
        .global_vars
        .insert("ManorMode".into(), saved_mode.name().into());
    world.cfg.general.alt_manor_approve_time = 6;
    world.cfg.general.alt_manor_refresh_time = 20;
    world.cfg.general.alt_manor_maintenance_min = 6;
    set_hour_of_day(hour);
    crate::game_loop::manor::schedule_manor_at_boot(world);
}

fn planned_castle_with_1000_adena() -> World {
    let (mut world, _rx) = settlement_world(0, 0, 7);
    plan_100_crops_at_7_adena(&mut world);
    crate::game_loop::siege::treasury::add_to_treasury_no_tax(&mut world, 1, 1_000);
    world
}

fn treasury_of_gludio(world: &World) -> i64 {
    crate::game_loop::siege::treasury::treasury(world, 1)
}

/// 21:00 to 21:05 was once taken for the daytime.
#[test]
fn a_restart_in_the_same_mode_changes_nothing() {
    for (mode, hour) in [(ManorMode::Modifiable, 21), (ManorMode::Approved, 10)] {
        let mut world = planned_castle_with_1000_adena();
        restart_manor(&mut world, mode, hour);
        assert_eq!(world.manor.mode(), mode);
        assert_eq!(treasury_of_gludio(&world), 1_000);
        assert!(
            world
                .manor
                .crop_procure(1, false)
                .iter()
                .all(|c| c.start_amount == 0)
        );
    }
}

/// The server was down at 06:00, so the plan is paid when it starts again.
#[test]
fn a_missed_payment_is_made_at_the_start() {
    let mut world = planned_castle_with_1000_adena();
    restart_manor(&mut world, ManorMode::Modifiable, 10);
    assert_eq!(world.manor.mode(), ManorMode::Approved);
    assert_eq!(treasury_of_gludio(&world), 300);
    assert_eq!(world.global_vars["ManorMode"], "Approved");
}

/// The server was down at 20:00, so the period changes when it starts again.
#[test]
fn a_missed_period_change_is_made_at_the_start() {
    let mut world = planned_castle_with_1000_adena();
    restart_manor(&mut world, ManorMode::Approved, 23);
    assert_eq!(world.manor.mode(), ManorMode::Modifiable);
    assert_eq!(world.manor.crop_procure(1, false)[0].start_amount, 100);
    assert_eq!(treasury_of_gludio(&world), 1_000, "paid before the stop");
}

/// **`//manor` shows the period state and each castle's bill.** Java's
/// `AdminManor` is a read-only page; the parts worth pinning are that the two
/// costs come from the *current* and *next* period lists (they differ), the
/// castles are listed in id order, and the mode name is the bare enum constant.
#[test]
fn the_manor_admin_page_reports_the_period_and_the_costs() {
    let (mut world, ..) = admin_world();
    let mut gm_rx = ingame_player_access(&mut world, 1, 5001, 100);
    // The page is a real dist html, so the datapack root has to be set.
    world.data.root = crate::data::DIST_GAME.to_string();
    world.cfg.general.allow_manor = true;
    // Two castles, deliberately inserted out of id order.
    world.castles = vec![castle_row(5, "Aden"), castle_row(1, "Gludio")];
    // Seed id 90001 is not a real item ⇒ its reference price defaults to 1, so
    // the cost is just the start amount — 30 now, 70 next period. The two must
    // not be read off the same list.
    world.data.manor.insert_for_test(seed(1, 90001, 91001, 10));
    world.manor.set_seed_production(
        1,
        false,
        vec![SeedProduction {
            seed_id: 90001,
            amount: 30,
            start_amount: 30,
            price: 1,
        }],
    );
    world.manor.set_seed_production(
        1,
        true,
        vec![SeedProduction {
            seed_id: 90001,
            amount: 70,
            start_amount: 70,
            price: 1,
        }],
    );
    world.manor.set_mode(ManorMode::Approved);
    drain(&mut gm_rx);

    on_packet(
        &mut world,
        1,
        [vec![cop::SEND_BYPASS_BUILD_CMD], build_cmd_body("manor")].concat(),
    );

    let page = raw_html(&mut gm_rx).expect("the manor page");
    assert!(
        page.contains("APPROVED"),
        "the bare enum name, as Java sends"
    );
    assert!(page.contains("30 Adena"), "the current period's cost");
    assert!(
        page.contains("70 Adena"),
        "and the next period's, separately"
    );
    assert!(page.contains("Gludio") && page.contains("Aden"));
    assert!(
        page.find("Gludio").unwrap() < page.find("Aden").unwrap(),
        "castles are listed in id order, not in map order"
    );
    // The next-change stamp is `dd/MM HH:mm:ss` — no year (Java's format).
    assert!(
        page.contains(&commons::util::format_day_month_time(
            crate::game_loop::manor::next_mode_change_at(&world, commons::util::now_millis())
        )),
        "the page carries the scheduled next mode change"
    );
}

/// **An overweight buyer is refused before the adena check.** Java validates
/// weight, then slots, then adena, and the order is visible: a player who is
/// both overloaded and broke is told about the weight.
#[test]
fn buy_seed_refused_when_it_would_exceed_the_weight_limit() {
    let (mut world, mut rx) = chamberlain_world();
    world.cfg.general.allow_manor = true;
    add_manor_manager(&mut world, 702, 35103, 1);
    world.data.manor.insert_for_test(seed(1, 5016, 5073, 10));
    world.manor.set_seed_production(
        1,
        false,
        vec![SeedProduction {
            seed_id: 5016,
            amount: 500,
            price: 1,
            start_amount: 500,
        }],
    );
    // Give the seed a real weight and the buyer plenty of adena, so weight is
    // the only thing that can refuse the purchase.
    {
        let mut t = world.data.item_data.get(ADENA_ID).unwrap().clone();
        t.item_id = 5016;
        t.name = "Seed".into();
        t.weight = 10_000;
        t.is_stackable = true;
        world.data.item_data.insert_for_test(t);
    }
    inventory::add_inventory_item(&mut world, 100, ADENA_ID, 1_000_000);
    drain(&mut rx);

    let mut w = PacketWriter::new();
    w.write_i32(1);
    w.write_i32(1);
    w.write_i32(5016);
    w.write_i32(500);
    crate::game_loop::manor::handle_request_buy_seed(&mut world, 1, &w.into_bytes());

    assert_eq!(inv_count(&world, 5016), 0, "no seeds delivered");
    assert_eq!(
        world.manor.seed_product(1, 5016, false).unwrap().amount,
        500,
        "stock unchanged"
    );
    assert!(
        ids_after_opcode(&drain(&mut rx), server_packets::opcodes::SYSTEM_MESSAGE)
            .contains(&server_packets::sm_ids::YOU_HAVE_EXCEEDED_THE_WEIGHT_LIMIT),
        "the buyer is told it is the weight, not the money"
    );
}
