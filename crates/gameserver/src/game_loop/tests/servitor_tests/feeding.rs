//! Feeding: the food tick, eating from its own bag, transferring food in and
//! out, hand feeding, the starving gates, and //fullfood.

use super::*;

/// The food can be above the limit if the data has changed since the pet was saved.
#[test]
fn restored_fed_is_clamped_to_max_meal() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    park_collar(&mut world, collar);
    put_saved(&mut world, saved_row(collar, 1, 0, 9_999, 42.0));

    let pet_oid = summon_pet(&mut world, OWNER).unwrap();
    let pet = *world.objects.get_component::<PetOf>(&pet_oid).unwrap();
    assert_eq!(pet.fed, 248, "clamped to level 1's max_meal");
}

/// A summoned pet burns food on every tick — the drain that makes feeding
/// necessary at all.
#[test]
fn the_feed_tick_burns_food() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    register_food(&mut world, 100);
    park_collar(&mut world, collar);
    let pet_oid = summon_pet(&mut world, OWNER).unwrap();
    assert_eq!(fed(&world, pet_oid), 248, "starts full");

    crate::game_loop::servitor::handle_feed_tick(&mut world, pet_oid);
    assert_eq!(fed(&world, pet_oid), 238, "one normal-rate helping burned");
}

#[test]
fn the_feed_tick_floors_at_zero() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    register_food(&mut world, 100);
    park_collar(&mut world, collar);
    let pet_oid = summon_pet(&mut world, OWNER).unwrap();
    world
        .objects
        .get_component_mut::<PetOf>(&pet_oid)
        .unwrap()
        .fed = 4;

    // A starving pet runs away with a chance of 30 %. This roll keeps it.
    world.force_roll(99);
    crate::game_loop::servitor::handle_feed_tick(&mut world, pet_oid);
    assert_eq!(
        fed(&world, pet_oid),
        0,
        "cost exceeded the bar — floored, not negative"
    );
    assert!(
        crate::game_loop::servitor::is_uncontrollable(&world, pet_oid),
        "an empty bar means starving"
    );
}

/// A starving pet that leaves is lost for good, with its collar. Its owner gets
/// what it carried, with its enchantment.
#[test]
fn a_starving_pet_leaves_for_good() {
    const ENCHANTED_ITEM: i32 = 0x6100_0077;
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    register_food(&mut world, 100);
    park_collar(&mut world, collar);
    let pet_oid = summon_pet(&mut world, OWNER).unwrap();
    world
        .objects
        .get_component_mut::<PetOf>(&pet_oid)
        .unwrap()
        .fed = 0;
    let World { objects, data, .. } = &mut world;
    let bag = objects.get_component_mut::<PetInventory>(&OWNER).unwrap();
    bag.0
        .insert_instance(&data.item_data, ENCHANTED_ITEM, WOLF_FOOD, 1, 7, -1);

    world.force_roll(29);
    crate::game_loop::servitor::handle_feed_tick(&mut world, pet_oid);

    assert!(crate::game_loop::servitor::pet_of(&world, OWNER).is_none());
    assert!(
        world.objects.get_component::<PetOf>(&pet_oid).is_none(),
        "it left the world"
    );
    let bag = world.objects.get_component::<Inventory>(&OWNER).unwrap();
    assert!(bag.by_object_id(collar).is_none(), "the collar is gone");
    assert!(
        bag.items()
            .iter()
            .any(|i| i.item_id == WOLF_FOOD && i.enchant_level == 7)
    );
}

/// A hungry pet with food in *its own* inventory eats without being told.
/// `hungry_limit` is 55%, so the bar must be under 136 for this to fire.
#[test]
fn a_hungry_pet_eats_from_its_own_inventory() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    register_food(&mut world, 100);
    park_collar(&mut world, collar);
    let pet_oid = summon_pet(&mut world, OWNER).unwrap();
    put_food_in_pet(&mut world, 2);
    world
        .objects
        .get_component_mut::<PetOf>(&pet_oid)
        .unwrap()
        .fed = 100;

    crate::game_loop::servitor::handle_feed_tick(&mut world, pet_oid);
    // 100 - 10 burned = 90, hungry (< 136), so it eats one 100-point helping.
    assert_eq!(fed(&world, pet_oid), 190, "burned 10, then ate 100");
    assert_eq!(
        world
            .objects
            .get_component::<PetInventory>(&OWNER)
            .unwrap()
            .0
            .count_of(WOLF_FOOD),
        1,
        "exactly one helping consumed"
    );
}

/// A pet that is not hungry leaves its food alone — otherwise a full bar would
/// eat through the whole stack.
#[test]
fn a_full_pet_does_not_eat() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    register_food(&mut world, 100);
    park_collar(&mut world, collar);
    let pet_oid = summon_pet(&mut world, OWNER).unwrap();
    put_food_in_pet(&mut world, 2);

    crate::game_loop::servitor::handle_feed_tick(&mut world, pet_oid);
    assert_eq!(
        world
            .objects
            .get_component::<PetInventory>(&OWNER)
            .unwrap()
            .0
            .count_of(WOLF_FOOD),
        2,
        "full pet leaves the stack alone"
    );
}

#[test]
fn feeding_is_capped_at_max_meal() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    register_food(&mut world, 100);
    park_collar(&mut world, collar);
    let pet_oid = summon_pet(&mut world, OWNER).unwrap();
    world
        .objects
        .get_component_mut::<PetOf>(&pet_oid)
        .unwrap()
        .fed = 200;

    crate::game_loop::servitor::apply_feed(&mut world, pet_oid, 100);
    assert_eq!(
        fed(&world, pet_oid),
        248,
        "200 + 100 clamped to max_meal, not banked"
    );
}

#[test]
fn food_transfers_to_the_pet_and_back() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    register_food(&mut world, 100);
    park_collar(&mut world, collar);
    let _ = summon_pet(&mut world, OWNER).unwrap();

    let food_oid = {
        let World { data, objects, .. } = &mut world;
        objects
            .get_component_mut::<Inventory>(&OWNER)
            .unwrap()
            .add_item(&data.item_data, 7_300_001, WOLF_FOOD, 5)
    };

    let mut body = Vec::new();
    body.extend_from_slice(&food_oid.to_le_bytes());
    body.extend_from_slice(&3i64.to_le_bytes());
    let pet_oid = pet_of(&world, OWNER).unwrap();
    let move_pet_by = |world: &mut World, distance: i32| {
        let position = world.objects.get_component_mut::<Position>(&pet_oid);
        position.unwrap().x += distance;
    };
    move_pet_by(&mut world, 1000);
    crate::game_loop::servitor::handle_give_item_to_pet(&mut world, CID, &body);
    let pet_food = |world: &World| {
        let bag = world.objects.get_component::<PetInventory>(&OWNER);
        bag.map_or(0, |bag| bag.0.count_of(WOLF_FOOD))
    };
    assert_eq!(pet_food(&world), 0, "the pet is too far away");
    move_pet_by(&mut world, -1000);
    crate::game_loop::servitor::handle_give_item_to_pet(&mut world, CID, &body);

    assert_eq!(
        world
            .objects
            .get_component::<PetInventory>(&OWNER)
            .unwrap()
            .0
            .count_of(WOLF_FOOD),
        3
    );
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&OWNER)
            .unwrap()
            .count_of(WOLF_FOOD),
        2,
        "the owner keeps the remainder"
    );

    // And back again.
    let pet_food_oid = world
        .objects
        .get_component::<PetInventory>(&OWNER)
        .unwrap()
        .0
        .items()[0]
        .object_id;
    let mut body = Vec::new();
    body.extend_from_slice(&pet_food_oid.to_le_bytes());
    body.extend_from_slice(&3i64.to_le_bytes());
    crate::game_loop::servitor::handle_get_item_from_pet(&mut world, CID, &body);
    assert_eq!(
        world
            .objects
            .get_component::<PetInventory>(&OWNER)
            .unwrap()
            .0
            .count_of(WOLF_FOOD),
        0
    );
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&OWNER)
            .unwrap()
            .count_of(WOLF_FOOD),
        5,
        "all five back with the owner"
    );
}

/// Manual feeding through the pet window, and the refusal for anything the
/// species does not eat.
#[test]
fn the_owner_can_feed_the_pet_by_hand() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    register_food(&mut world, 100);
    park_collar(&mut world, collar);
    let pet_oid = summon_pet(&mut world, OWNER).unwrap();
    put_food_in_pet(&mut world, 1);
    world
        .objects
        .get_component_mut::<PetOf>(&pet_oid)
        .unwrap()
        .fed = 50;

    let food_oid = world
        .objects
        .get_component::<PetInventory>(&OWNER)
        .unwrap()
        .0
        .items()[0]
        .object_id;
    let body = food_oid.to_le_bytes().to_vec();
    crate::game_loop::servitor::handle_pet_use_item(&mut world, CID, &body);

    assert_eq!(fed(&world, pet_oid), 150, "hand-fed one helping");
    assert_eq!(
        world
            .objects
            .get_component::<PetInventory>(&OWNER)
            .unwrap()
            .0
            .count_of(WOLF_FOOD),
        0
    );
}

#[test]
fn a_pet_refuses_food_it_does_not_eat() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    register_food(&mut world, 100);
    park_collar(&mut world, collar);
    let pet_oid = summon_pet(&mut world, OWNER).unwrap();
    world
        .objects
        .get_component_mut::<PetOf>(&pet_oid)
        .unwrap()
        .fed = 50;

    // A different item entirely, sitting in the pet's bag.
    insert_adena_template(&mut world);
    let oid = {
        let World { data, objects, .. } = &mut world;
        objects
            .get_component_mut::<PetInventory>(&OWNER)
            .unwrap()
            .0
            .add_item(&data.item_data, 7_400_001, 57, 1)
    };

    let body = oid.to_le_bytes().to_vec();
    crate::game_loop::servitor::handle_pet_use_item(&mut world, CID, &body);

    assert_eq!(fed(&world, pet_oid), 50, "bar untouched");
    assert_eq!(
        world
            .objects
            .get_component::<PetInventory>(&OWNER)
            .unwrap()
            .0
            .count_of(57),
        1,
        "and the item is not consumed"
    );
}

/// Reads the real Wolf Food. If its `Feed` value were not read, pet food would restore
/// nothing.
#[test]
fn the_real_wolf_food_skill_parses_its_feed_value() {
    let skills = dist::skills();
    let skill = skills
        .get(2048, 1)
        .expect("Wolf Food skill 2048 exists in the datapack");
    let feed = skill
        .effects
        .iter()
        .find_map(|e| match e {
            SkillEffect::Feed { normal, .. } => Some(*normal),
            _ => None,
        })
        .expect("Wolf Food carries a Feed effect");
    assert_eq!(feed, 100, "the <normal> value from 2048");
}

/// A summoned servitor has no food. Its `PetInfo` shows the remaining lifetime in that
/// place.
#[test]
fn fullfood_fills_a_pet_and_refuses_a_servitor() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    park_collar(&mut world, collar);
    let pet = summon_pet(&mut world, OWNER).expect("summoned");

    // Drain the bar, then target the pet and fill it.
    {
        let p = world.objects.get_component_mut::<PetOf>(&pet).unwrap();
        p.fed = 1;
    }
    // The access level 100 has a meaning only with the real admin data.
    world.data.admin = crate::data::AdminData::load_from(DIST);
    world
        .objects
        .get_component_mut::<Player>(&OWNER)
        .unwrap()
        // `admin_fullfood` needs access level 100.
        .access_level = 100;
    world.objects.add_components(&OWNER, TargetRef(Some(pet)));
    crate::game_loop::admin::use_admin_command(&mut world, CID, "admin_fullfood", false);

    let p = world.objects.get_component::<PetOf>(&pet).unwrap();
    assert_eq!(p.fed, p.max_fed, "the bar is filled to max");

    // A servitor is not a pet: the command must not touch it.
    let servitor = summon_servitor(&mut world, OWNER, PANTHER, 283, 1200, 0, 0).unwrap();
    world
        .objects
        .add_components(&OWNER, TargetRef(Some(servitor)));
    crate::game_loop::admin::use_admin_command(&mut world, CID, "admin_fullfood", false);
    assert!(
        !world.objects.has_component::<PetOf>(&servitor),
        "a servitor never grows a food bar from //fullfood"
    );
}

/// Riding uses up the pet's food. After dismounting, the pet is saved with what is left.
#[test]
fn dismount_stores_the_drained_feed_on_the_collar_row() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    park_collar(&mut world, collar);
    world
        .data
        .categories
        .insert_for_test("WOLF_GROUP", &[WOLF_NPC]);
    let pet = summon_pet(&mut world, OWNER).expect("summoned");
    // A wolf below 55 % food cannot be mounted.
    world.objects.get_component_mut::<PetOf>(&pet).unwrap().fed = 200;

    crate::game_loop::client::user_commands::mount(&mut world, CID, OWNER);
    {
        let p = world.objects.get_component::<Player>(&OWNER).unwrap();
        assert!(p.is_mounted(), "the wolf was ridden");
        assert_eq!(
            p.mount_collar_object_id, collar,
            "the collar link rides along"
        );
        assert_eq!(p.mount_feed, 200, "the pet's food carried onto the gauge");
    }

    // The ride drains the gauge…
    world
        .objects
        .get_component_mut::<Player>(&OWNER)
        .unwrap()
        .mount_feed = 37;
    crate::game_loop::admin::mounts::dismount(&mut world, OWNER);

    let p = world.objects.get_component::<Player>(&OWNER).unwrap();
    assert!(!p.is_mounted());
    assert_eq!(p.mount_collar_object_id, 0, "the link cleared");
    assert_eq!(
        world.objects.get_component::<PlayerPets>(&OWNER).unwrap().0[&collar].fed,
        37,
        "the drained gauge went back onto the pets row"
    );
}

/// C4 and aCis: a rider has no weapon and takes his base attack from the level
/// row of his mount.
#[test]
fn a_rider_fights_with_the_attack_of_the_mount() {
    // 5 levels above the rider halves it, 10 or more leaves a quarter.
    for (mount_level, level_factor) in [(60, 1.0), (64, 1.0), (65, 0.5), (72, 0.25)] {
        let (mut world, _db, _l) = servitor_world();
        let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
        world
            .objects
            .get_component_mut::<Player>(&OWNER)
            .unwrap()
            .level = 60;
        let collar = give_collar(&mut world);
        let mut wolf = world.data.pet_data.get(WOLF_NPC).unwrap().clone();
        wolf.levels.insert(
            mount_level,
            crate::data::pet_data::PetLevel {
                max_meal: 1000,
                consume_meal_in_normal: 100,
                ride_run_spd: 130.0,
                ride_p_atk: 200.0,
                ride_m_atk: 100.0,
                ride_p_atk_spd: 350.0,
                ..Default::default()
            },
        );
        world.data.pet_data.insert_for_test(wolf);
        world
            .data
            .categories
            .insert_for_test("WOLF_GROUP", &[WOLF_NPC]);
        put_saved(&mut world, saved_row(collar, mount_level, 0, 600, 100.0));
        park_collar(&mut world, collar);
        summon_pet(&mut world, OWNER).expect("summoned");

        crate::game_loop::helpers::recalculate_player_stats_and_vitals(&mut world, OWNER);
        let p_atk_on_foot = pcs(&world, OWNER).p_atk;
        crate::game_loop::client::user_commands::mount(&mut world, CID, OWNER);
        let rider = world.objects.get_component::<Player>(&OWNER).unwrap();
        assert!(rider.is_mounted());
        assert_eq!(rider.mount_level, mount_level);
        // A level 60 character multiplies P. Atk. by 1.49 and M. Atk. by 1.49².
        let fed_stats = pcs(&world, OWNER);
        assert!((fed_stats.p_atk - 200.0 * level_factor * 1.49).abs() < 0.01);
        assert!((fed_stats.m_atk - 100.0 * level_factor * 1.49 * 1.49).abs() < 0.01);
        assert_eq!(fed_stats.p_atk_spd, 350);

        // 600 to 500 of 1000 crosses the limit of 55 %.
        crate::game_loop::admin::mounts::handle_mount_feed_tick(&mut world, OWNER);
        let hungry_stats = pcs(&world, OWNER);
        assert_eq!(hungry_stats.p_atk_spd, 175);
        assert!((hungry_stats.m_atk_spd * 2 - fed_stats.m_atk_spd).abs() <= 1);
        crate::game_loop::admin::mounts::set_current_feed(&mut world, OWNER, 900);
        assert_eq!(pcs(&world, OWNER).p_atk_spd, 350, "it ate");

        crate::game_loop::admin::mounts::dismount(&mut world, OWNER);
        assert_eq!(pcs(&world, OWNER).p_atk, p_atk_on_foot);
    }
}

// ---------------------------------------------------------------------------
// The pet/servitor window orders (`handlers/playeractions/*`)
// ---------------------------------------------------------------------------

/// A pet without food ignores every order, and the player is told.
#[test]
fn a_starving_pet_ignores_its_owner() {
    let (mut world, _db, _l) = servitor_world();
    let mut rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    park_collar(&mut world, collar);
    let pet = summon_pet(&mut world, OWNER).expect("summoned");
    add_test_npc(&mut world, FOE, PANTHER, "Monster", 20, 200, 0, 0);
    world.objects.add_components(&OWNER, TargetRef(Some(FOE)));
    world.objects.get_component_mut::<PetOf>(&pet).unwrap().fed = 0;
    drain(&mut rx);

    press(&mut world, 16); // PetAttack

    assert_eq!(hate_for(&world, pet, FOE), 0.0, "the order is refused");
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == server_packets::opcodes::SYSTEM_MESSAGE),
        "and the owner is told why"
    );
}

/// `PetInventoryUpdate` contains only the changed items: 1 for added, 3 for removed.
#[test]
fn a_transfer_sends_a_pet_inventory_update() {
    let (mut world, _db, _l) = servitor_world();
    let mut rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    register_food(&mut world, 100);
    park_collar(&mut world, collar);
    let _ = summon_pet(&mut world, OWNER).unwrap();
    let food_oid = {
        let World { data, objects, .. } = &mut world;
        objects
            .get_component_mut::<Inventory>(&OWNER)
            .unwrap()
            .add_item(&data.item_data, 7_300_001, WOLF_FOOD, 5)
    };
    drain(&mut rx);

    let change_of = |pkts: &[Vec<u8>]| -> i16 {
        assert!(
            !pkts
                .iter()
                .any(|p| p.first() == Some(&server_packets::opcodes::PET_ITEM_LIST)),
            "no full list"
        );
        let p = pkts
            .iter()
            .find(|p| p.first() == Some(&server_packets::opcodes::PET_INVENTORY_UPDATE))
            .expect("PetInventoryUpdate");
        assert_eq!(i16::from_le_bytes([p[1], p[2]]), 1, "one item");
        i16::from_le_bytes([p[3], p[4]])
    };

    let mut body = Vec::new();
    body.extend_from_slice(&food_oid.to_le_bytes());
    body.extend_from_slice(&5i64.to_le_bytes());
    crate::game_loop::servitor::handle_give_item_to_pet(&mut world, CID, &body);
    assert_eq!(change_of(&drain(&mut rx)), 1, "added");

    let pet_food_oid = world
        .objects
        .get_component::<PetInventory>(&OWNER)
        .unwrap()
        .0
        .items()[0]
        .object_id;
    let mut body = Vec::new();
    body.extend_from_slice(&pet_food_oid.to_le_bytes());
    body.extend_from_slice(&5i64.to_le_bytes());
    crate::game_loop::servitor::handle_get_item_from_pet(&mut world, CID, &body);
    assert_eq!(change_of(&drain(&mut rx)), 3, "removed");
}

/// Talking to your own pet sends `PetStatusShow` with type 2.
#[test]
fn talking_to_the_own_pet_opens_its_window() {
    let (mut world, _db, _l) = servitor_world();
    let mut rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    park_collar(&mut world, collar);
    let pet = summon_pet(&mut world, OWNER).unwrap();
    drain(&mut rx);

    crate::game_loop::combat::target::interact_with_npc(&mut world, CID, OWNER, pet);
    let pkts = drain(&mut rx);
    let p = pkts
        .iter()
        .find(|p| p.first() == Some(&server_packets::opcodes::PET_STATUS_SHOW))
        .expect("PetStatusShow");
    assert_eq!(i32::from_le_bytes([p[1], p[2], p[3], p[4]]), 2);
}

/// The sword keeps its enchant and its remaining mana.
#[test]
fn an_item_given_to_the_pet_and_back_keeps_its_instance() {
    const SWORD: i32 = 9_801;
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    park_collar(&mut world, collar);
    let _ = summon_pet(&mut world, OWNER).unwrap();
    let mut t = crate::data::item_data::template::ItemTemplate::default();
    t.item_id = SWORD;
    t.name = "Sword".into();
    world.data.item_data.insert_for_test(t);
    let sword = {
        let World { data, objects, .. } = &mut world;
        let inv = objects.get_component_mut::<Inventory>(&OWNER).unwrap();
        let oid = inv.add_item(&data.item_data, 7_300_002, SWORD, 1);
        inv.set_enchant_level(oid, 7);
        inv.set_mana_left(oid, 30);
        oid
    };
    let transfer_body = |object_id: i32| {
        let mut body = Vec::new();
        body.extend_from_slice(&object_id.to_le_bytes());
        body.extend_from_slice(&1i64.to_le_bytes());
        body
    };

    crate::game_loop::servitor::handle_give_item_to_pet(&mut world, CID, &transfer_body(sword));
    let in_pet = world
        .objects
        .get_component::<PetInventory>(&OWNER)
        .unwrap()
        .0
        .first_of_item(SWORD)
        .copied()
        .expect("the sword is in the pet's bag");
    assert_eq!((in_pet.enchant_level, in_pet.mana_left), (7, 30));

    crate::game_loop::servitor::handle_get_item_from_pet(
        &mut world,
        CID,
        &transfer_body(in_pet.object_id),
    );
    let back = world
        .objects
        .get_component::<Inventory>(&OWNER)
        .unwrap()
        .first_of_item(SWORD)
        .copied()
        .expect("the sword is back with the owner");
    assert_eq!((back.enchant_level, back.mana_left), (7, 30));
}

#[test]
fn a_dead_pet_cannot_be_given_items() {
    let (mut world, _db, _l) = servitor_world();
    let mut rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    register_food(&mut world, 100);
    park_collar(&mut world, collar);
    let pet = summon_pet(&mut world, OWNER).unwrap();
    let food_oid = {
        let World { data, objects, .. } = &mut world;
        objects
            .get_component_mut::<Inventory>(&OWNER)
            .unwrap()
            .add_item(&data.item_data, 7_300_001, WOLF_FOOD, 5)
    };
    world
        .objects
        .get_component_mut::<crate::model::components::stats::Vitals>(&pet)
        .unwrap()
        .dead = true;
    drain(&mut rx);

    let mut body = Vec::new();
    body.extend_from_slice(&food_oid.to_le_bytes());
    body.extend_from_slice(&3i64.to_le_bytes());
    crate::game_loop::servitor::handle_give_item_to_pet(&mut world, CID, &body);

    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&OWNER)
            .unwrap()
            .count_of(WOLF_FOOD),
        5,
        "the food stays with the owner"
    );
    assert!(has_system_message(
        &drain(&mut rx),
        server_packets::sm_ids::YOUR_PET_IS_MOTIONLESS_AND_ANY_ATTEMPT_YOU_MAKE_TO_GIVE_IT_SOMETHING_GOES_UNRECOGNIZED
    ));
}

fn summoned_wolf_and_heavy_food(world: &mut World, food_weight: i32, count: i64) -> (i32, i32) {
    let collar = give_collar(world);
    register_food(world, 100);
    let mut food = world.data.item_data.get(WOLF_FOOD).cloned().unwrap();
    food.weight = food_weight;
    world.data.item_data.insert_for_test(food);
    park_collar(world, collar);
    let pet = summon_pet(world, OWNER).unwrap();
    let World { data, objects, .. } = world;
    let food_oid = objects
        .get_component_mut::<Inventory>(&OWNER)
        .unwrap()
        .add_item(&data.item_data, 7_300_001, WOLF_FOOD, count);
    (pet, food_oid)
}

fn give_to_pet(world: &mut World, object_id: i32, count: i32) {
    let body = [object_id.to_le_bytes(), count.to_le_bytes()].concat();
    crate::game_loop::servitor::handle_give_item_to_pet(world, CID, &body);
}

#[test]
fn a_pet_carries_items_up_to_its_weight_limit() {
    let (mut world, _db, _l) = servitor_world();
    let mut rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let (pet, food) = summoned_wolf_and_heavy_food(&mut world, 1000, 1000);
    let limit = crate::game_loop::stats::weight::max_load(&world, pet);
    assert!(limit > 1000);

    give_to_pet(&mut world, food, limit / 1000 + 1);
    let food_in = |world: &World| {
        let bag = world.objects.get_component::<PetInventory>(&OWNER);
        bag.unwrap().0.count_of(WOLF_FOOD)
    };
    assert_eq!(food_in(&world), 0);
    assert!(has_system_message(
        &drain(&mut rx),
        server_packets::sm_ids::UNABLE_TO_PLACE_ITEM_YOUR_PET_IS_TOO_ENCUMBERED
    ));

    give_to_pet(&mut world, food, limit / 1000);
    assert_eq!(food_in(&world), i64::from(limit / 1000));
}

#[test]
fn a_heavily_loaded_pet_walks_at_half_speed() {
    let (mut world, _db, _l) = servitor_world();
    let _rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let (pet, food) = summoned_wolf_and_heavy_food(&mut world, 1000, 1000);
    let run_speed = |world: &World| {
        let speeds = world
            .objects
            .get_component::<crate::model::components::stats::Speeds>(&pet);
        speeds.unwrap().run_spd
    };
    let unloaded_speed = run_speed(&world);
    let limit = crate::game_loop::stats::weight::max_load(&world, pet);
    give_to_pet(&mut world, food, limit * 7 / 10 / 1000);
    assert_eq!(run_speed(&world), unloaded_speed / 2.0);
}

#[test]
fn a_living_pet_drinks_potions() {
    use crate::network::server_packets::sm_ids;
    const HEALING_POTION: i32 = 1061;
    const POTION_OBJECT_ID: i32 = 7_200_002;
    let (mut world, _db, _l) = servitor_world();
    world.data.item_data = dist::items_owned();
    world.data.skill_data = dist::skills_owned();
    let mut rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    park_collar(&mut world, collar);
    let pet_oid = summon_pet(&mut world, OWNER).unwrap();
    let World { data, objects, .. } = &mut world;
    let bag = &mut objects.get_component_mut::<PetInventory>(&OWNER).unwrap().0;
    bag.add_item(&data.item_data, POTION_OBJECT_ID, HEALING_POTION, 5);
    let potions_left = |world: &World| {
        let bag = world.objects.get_component::<PetInventory>(&OWNER).unwrap();
        bag.0.count_of(HEALING_POTION)
    };
    let set_vitals = |world: &mut World, hp: f64, dead: bool| {
        let vitals = world.objects.get_component_mut::<Vitals>(&pet_oid).unwrap();
        (vitals.cur_hp, vitals.dead) = (hp, dead);
    };
    let drink = |world: &mut World| {
        let body = POTION_OBJECT_ID.to_le_bytes();
        crate::game_loop::servitor::handle_pet_use_item(world, CID, &body);
    };

    set_vitals(&mut world, 0.0, true);
    drain(&mut rx);
    drink(&mut world);
    assert_eq!(potions_left(&world), 5);
    let messages = drain(&mut rx);
    assert!(has_system_message(
        &messages,
        sm_ids::S1_CANNOT_BE_USED_DUE_TO_UNSUITABLE_TERMS
    ));

    set_vitals(&mut world, 100.0, false);
    drink(&mut world);
    drink(&mut world);
    assert_eq!(potions_left(&world), 4, "the second one must wait");
    assert!(has_system_message(
        &drain(&mut rx),
        sm_ids::YOUR_PET_USES_S1
    ));
    advance_ticks(&mut world, 100);
    let hp = world
        .objects
        .get_component::<Vitals>(&pet_oid)
        .unwrap()
        .cur_hp;
    assert!(hp > 150.0, "the potion heals the pet: {hp}");
}
