//! The class certification chain, Q00210-Q00235, split by the stage of the
//! chain each quest belongs to.

use super::*;

/// A quest world at `level` with `items` registered and `npcs` (Folk) placed
/// in a row next to the player (object ids `NPC_OID`, `NPC_OID + 1`, …).
fn setup(level: i32, items: &[(i32, &str, bool)], npcs: &[i32]) -> (World, Rx, Vec<i32>) {
    let (mut world, rx) = world_with_player(level);
    add_quest_items(&mut world, items);
    let oids = npcs
        .iter()
        .enumerate()
        .map(|(i, &id)| {
            let oid = NPC_OID + i as i32;
            add_test_npc(&mut world, oid, id, "Folk", 70, 50 + 10 * i as i32, 0, 0);
            oid
        })
        .collect();
    (world, rx, oids)
}

/// `(id, "Item", true)` rows for quest items `ids`.
fn quest_rows(ids: &[i32]) -> Vec<(i32, &'static str, bool)> {
    ids.iter().map(|&id| (id, "Item", true)).collect()
}

fn give(world: &mut World, item: i32, count: i64) {
    inventory::add_inventory_item(world, PLAYER, item, count).unwrap();
}

fn set_level(world: &mut World, level: i32) {
    world.objects.get_component_mut::<Player>(&PLAYER).unwrap().level = level;
}

/// Make the player a first-occupation `class_id` (`PlayerClass.level() == 1`):
/// the test world has no `CategoryData`, so register the class in
/// `SECOND_CLASS_GROUP` as the datapack does.
fn set_first_occupation(world: &mut World, class_id: i32) {
    world.data.categories.insert_for_test("SECOND_CLASS_GROUP", &[class_id]);
    set_class(world, class_id);
}

fn set_race(world: &mut World, race: i32) {
    world.objects.get_component_mut::<Player>(&PLAYER).unwrap().race = race;
}

/// Kill a fresh `npc_id` for the player with the forced `rolls`. The mob
/// takes the next free NPC object id, so it never lands on an NPC a quest
/// spawned.
fn kill_with(world: &mut World, npc_id: i32, rolls: &[i32]) {
    let oid = world.next_npc_object_id;
    world.next_npc_object_id += 1;
    add_test_npc(world, oid, npc_id, "Monster", 40, 30, 0, 0);
    world.force_rolls(rolls.iter().copied());
    npc::npc_do_die(world, oid, PLAYER);
}

/// `talk` must serve `file` of quest `q`.
macro_rules! talk_page {
    ($w:expr, $rx:expr, $oid:expr, $q:expr, $file:expr) => {
        assert_eq!(
            talk(&mut $w, &mut $rx, $oid, $q),
            Some(page($q, $file, $oid)),
            "talk → {}",
            $file
        )
    };
}

/// The button `ev` must serve `file` of quest `q` (NPC `oid` last talked).
macro_rules! event_page {
    ($w:expr, $rx:expr, $oid:expr, $q:expr, $ev:expr, $file:expr) => {
        assert_eq!(
            event(&mut $w, &mut $rx, $q, $ev),
            Some(page($q, $file, $oid)),
            "event {} → {}",
            $ev,
            $file
        )
    };
}

mod first_class;
mod testimonies;
mod tests_of_arms;
mod tests_of_craft;
mod tests_of_magic;
mod tests_of_summoning;
mod third_class_gear;
