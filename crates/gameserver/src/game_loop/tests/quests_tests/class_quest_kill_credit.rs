//! Who gets the quest items of a monster in the first class quests (Q401 to Q418):
//! the first quest holder who hit it, and nobody when a second holder hits it too.

use super::ct0_q222_q263::{quest_rows, said};
use super::*;
use crate::game_loop::skills::{effects::apply_spoil, skill_by_id};
use crate::model::components::space::Position;
use crate::model::npc::Npc;

const FIRST: i32 = PLAYER;
const SECOND: i32 = 3002;
const STRANGER: i32 = 3003;

const WARRIOR: &str = "Q00401_PathOfTheWarrior";
const KNIGHT: &str = "Q00402_PathOfTheHumanKnight";
const ROGUE: &str = "Q00403_PathOfTheRogue";
const ORACLE: &str = "Q00409_PathOfTheElvenOracle";
const PALUS_KNIGHT: &str = "Q00410_PathOfThePalusKnight";
const MONK: &str = "Q00415_PathOfTheOrcMonk";
const SCAVENGER: &str = "Q00417_PathOfTheScavenger";

/// Drops for sure at Q402 with the 2nd Gludio Guard's mark, at Q410 at cond 4, and at
/// Q401 at cond 5.
const POISON_SPIDER: i32 = 20038;
const GLUDIO_GUARD_MARK_2: i32 = 1172;
const KNIGHTS_SPIDER_LEG: i32 = 1173;
const RUSTED_BRONZE_SWORD: i32 = 1142;
const WARRIORS_SPIDER_LEG: i32 = 1144;
const PREDATOR_CARAPACE: i32 = 1241;
const SPOIL: i32 = 254;

struct Hunt {
    world: World,
    first_rx: Rx,
    _others_rx: [Rx; 2],
}

/// Three players at the same place. [`STRANGER`] never has a quest.
fn hunt(items: &[i32]) -> Hunt {
    let (mut world, first_rx) = world_with_player(19);
    let others_rx = [
        ingame_player(&mut world, 2, SECOND, 0, 0, 0),
        ingame_player(&mut world, 3, STRANGER, 0, 0, 0),
    ];
    add_quest_items(&mut world, &quest_rows(items.iter().copied()));
    Hunt {
        world,
        first_rx,
        _others_rx: others_rx,
    }
}

fn knights(count: usize) -> Hunt {
    let mut hunt = hunt(&[GLUDIO_GUARD_MARK_2, KNIGHTS_SPIDER_LEG]);
    for knight in [FIRST, SECOND].into_iter().take(count) {
        seed_started(&mut hunt.world, knight, KNIGHT, 1);
        inventory::add_inventory_item(&mut hunt.world, knight, GLUDIO_GUARD_MARK_2, 1).unwrap();
    }
    hunt
}

impl Hunt {
    fn monster(&mut self, npc_id: i32) -> i32 {
        let oid = self.world.next_npc_object_id;
        self.world.next_npc_object_id += 1;
        add_test_npc(&mut self.world, oid, npc_id, "Monster", 40, 30, 0, 0);
        oid
    }

    fn npc_id(&self, monster: i32) -> i32 {
        npc::npc_id_of(&self.world, monster).unwrap()
    }

    fn hit(&mut self, player: i32, monster: i32) {
        let npc_id = self.npc_id(monster);
        quests::notify_attack(&mut self.world, player, monster, npc_id, None, false);
    }

    fn pet_hits(&mut self, owner: i32, monster: i32) {
        let npc_id = self.npc_id(monster);
        quests::notify_attack(&mut self.world, owner, monster, npc_id, None, true);
    }

    fn kill(&mut self, killer: i32, monster: i32) {
        npc::npc_do_die(&mut self.world, monster, killer);
    }

    fn move_to(&mut self, player: i32, x: i32) {
        self.world
            .objects
            .get_component_mut::<Position>(&player)
            .unwrap()
            .x = x;
    }

    fn hold(&mut self, player: i32, weapon: i32) {
        equip_weapon_row(&mut self.world, player, weapon);
    }

    fn count(&self, player: i32, item: i32) -> i64 {
        item_count(&self.world, player, item)
    }
}

#[test]
fn a_stranger_with_the_last_blow_does_not_take_the_drop() {
    let mut hunt = knights(1);
    let spider = hunt.monster(POISON_SPIDER);
    hunt.hit(STRANGER, spider);
    hunt.hit(FIRST, spider);
    hunt.kill(STRANGER, spider);
    assert_eq!(hunt.count(FIRST, KNIGHTS_SPIDER_LEG), 1);
}

#[test]
fn a_monster_nobody_with_the_quest_hit_gives_nothing() {
    let mut hunt = knights(1);
    let spider = hunt.monster(POISON_SPIDER);
    hunt.hit(STRANGER, spider);
    hunt.kill(STRANGER, spider);
    assert_eq!(hunt.count(FIRST, KNIGHTS_SPIDER_LEG), 0);
}

#[test]
fn a_second_quest_holder_spoils_the_monster_for_both() {
    let mut hunt = knights(2);
    let spider = hunt.monster(POISON_SPIDER);
    hunt.hit(FIRST, spider);
    hunt.hit(SECOND, spider);
    hunt.hit(FIRST, spider);
    hunt.kill(FIRST, spider);
    assert_eq!(hunt.count(FIRST, KNIGHTS_SPIDER_LEG), 0);
    assert_eq!(hunt.count(SECOND, KNIGHTS_SPIDER_LEG), 0);

    let untouched_spider = hunt.monster(POISON_SPIDER);
    hunt.hit(SECOND, untouched_spider);
    hunt.kill(SECOND, untouched_spider);
    assert_eq!(
        hunt.count(SECOND, KNIGHTS_SPIDER_LEG),
        1,
        "the next monster is a fresh start"
    );
}

/// The killer must be within 1500 of the monster, the paid player can be anywhere.
#[test]
fn only_the_distance_of_the_killer_counts() {
    let mut hunt = knights(1);
    let spider = hunt.monster(POISON_SPIDER);
    hunt.hit(FIRST, spider);
    hunt.move_to(STRANGER, 2000);
    hunt.kill(STRANGER, spider);
    assert_eq!(
        hunt.count(FIRST, KNIGHTS_SPIDER_LEG),
        0,
        "the killer is too far"
    );

    let spider = hunt.monster(POISON_SPIDER);
    hunt.hit(FIRST, spider);
    hunt.move_to(STRANGER, 0);
    hunt.move_to(FIRST, 2000);
    hunt.kill(STRANGER, spider);
    assert_eq!(hunt.count(FIRST, KNIGHTS_SPIDER_LEG), 1);
}

/// One real blow that kills must mark the monster before it dies.
#[test]
fn a_monster_killed_by_the_first_blow_pays() {
    let mut hunt = knights(1);
    let spider = hunt.monster(POISON_SPIDER);
    crate::game_loop::combat::npc_receive_damage(
        &mut hunt.world,
        spider,
        FIRST,
        1_000_000.0,
        false,
    );
    assert_eq!(hunt.count(FIRST, KNIGHTS_SPIDER_LEG), 1);
}

#[test]
fn quests_share_the_mark_but_the_warrior_has_his_own() {
    let mut hunt = hunt(&[
        GLUDIO_GUARD_MARK_2,
        KNIGHTS_SPIDER_LEG,
        PREDATOR_CARAPACE,
        RUSTED_BRONZE_SWORD,
        WARRIORS_SPIDER_LEG,
    ]);
    seed_started(&mut hunt.world, FIRST, KNIGHT, 1);
    inventory::add_inventory_item(&mut hunt.world, FIRST, GLUDIO_GUARD_MARK_2, 1).unwrap();
    seed_started(&mut hunt.world, SECOND, PALUS_KNIGHT, 4);
    let spider = hunt.monster(POISON_SPIDER);
    hunt.hit(FIRST, spider);
    hunt.hit(SECOND, spider);
    hunt.kill(FIRST, spider);
    assert_eq!(hunt.count(FIRST, KNIGHTS_SPIDER_LEG), 0);
    assert_eq!(hunt.count(SECOND, PREDATOR_CARAPACE), 0);

    seed_started(&mut hunt.world, STRANGER, WARRIOR, 5);
    hunt.hold(STRANGER, RUSTED_BRONZE_SWORD);
    let spider = hunt.monster(POISON_SPIDER);
    hunt.hit(FIRST, spider);
    hunt.hit(STRANGER, spider);
    hunt.kill(STRANGER, spider);
    assert_eq!(hunt.count(FIRST, KNIGHTS_SPIDER_LEG), 1);
    assert_eq!(hunt.count(STRANGER, WARRIORS_SPIDER_LEG), 1);
}

#[test]
fn hits_of_a_pet_count_for_its_owner() {
    let mut hunt = knights(2);
    let spider = hunt.monster(POISON_SPIDER);
    hunt.pet_hits(FIRST, spider);
    hunt.kill(FIRST, spider);
    assert_eq!(hunt.count(FIRST, KNIGHTS_SPIDER_LEG), 1);

    let spider = hunt.monster(POISON_SPIDER);
    hunt.pet_hits(FIRST, spider);
    hunt.pet_hits(SECOND, spider);
    hunt.kill(FIRST, spider);
    assert_eq!(hunt.count(FIRST, KNIGHTS_SPIDER_LEG), 1, "two holders");
}

#[test]
fn q00401_every_hit_needs_the_sword_and_pets_do_not_count() {
    let mut hunt = hunt(&[RUSTED_BRONZE_SWORD, WARRIORS_SPIDER_LEG]);
    seed_started(&mut hunt.world, FIRST, WARRIOR, 5);
    let spider = hunt.monster(POISON_SPIDER);
    hunt.hit(FIRST, spider);
    hunt.hold(FIRST, RUSTED_BRONZE_SWORD);
    hunt.hit(FIRST, spider);
    hunt.kill(FIRST, spider);
    assert_eq!(
        hunt.count(FIRST, WARRIORS_SPIDER_LEG),
        0,
        "one hit without the sword"
    );

    let spider = hunt.monster(POISON_SPIDER);
    hunt.pet_hits(FIRST, spider);
    hunt.kill(FIRST, spider);
    assert_eq!(
        hunt.count(FIRST, WARRIORS_SPIDER_LEG),
        0,
        "only the pet hit it"
    );

    let spider = hunt.monster(POISON_SPIDER);
    hunt.pet_hits(FIRST, spider);
    hunt.hit(FIRST, spider);
    hunt.kill(STRANGER, spider);
    assert_eq!(hunt.count(FIRST, WARRIORS_SPIDER_LEG), 1);
}

#[test]
fn q00403_every_hit_needs_netis_weapon() {
    const CATS_EYE_BANDIT: i32 = 27038;
    const NETI_DAGGER: i32 = 1182;
    let mut hunt = hunt(&[NETI_DAGGER, 1186, 1187, 1188, 1189]);
    seed_started(&mut hunt.world, FIRST, ROGUE, 5);
    let bandit = hunt.monster(CATS_EYE_BANDIT);
    hunt.hit(FIRST, bandit);
    hunt.hold(FIRST, NETI_DAGGER);
    hunt.hit(FIRST, bandit);
    hunt.world.force_rolls([0]);
    hunt.kill(FIRST, bandit);
    assert_eq!(hunt.count(FIRST, 1186), 0);
    hunt.world.clear_forced_rolls();

    let bandit = hunt.monster(CATS_EYE_BANDIT);
    drain(&mut hunt.first_rx);
    hunt.hit(FIRST, bandit);
    assert!(said(&drain(&mut hunt.first_rx), "You childish fool"));
    hunt.hit(FIRST, bandit);
    assert!(
        !said(&drain(&mut hunt.first_rx), "You childish fool"),
        "only at the first hit"
    );
    hunt.world.force_rolls([0]);
    hunt.kill(STRANGER, bandit);
    assert!(said(&drain(&mut hunt.first_rx), "this shameful incident"));
    assert_eq!(hunt.count(FIRST, 1186), 1);
}

#[test]
fn q00409_the_monsters_speak() {
    let mut hunt = hunt(&[1234, 1275]);
    seed_started(&mut hunt.world, FIRST, ORACLE, 2);
    let warrior = hunt.monster(27032);
    drain(&mut hunt.first_rx);
    hunt.hit(FIRST, warrior);
    assert!(said(
        &drain(&mut hunt.first_rx),
        "The sacred flame is ours!"
    ));
    hunt.kill(FIRST, warrior);
    assert!(said(
        &drain(&mut hunt.first_rx),
        "we shall never.. surrender"
    ));
    assert_eq!(quest_cond(&hunt.world, FIRST, ORACLE), Some(3));
}

/// The lizardmen a player left alive must not keep Perrin from calling his bodyguard.
#[test]
fn q00409_tamil_comes_while_lizardmen_are_left() {
    const ALLANA: i32 = 30424;
    const PERRIN: i32 = 30428;
    const TAMIL: i32 = 27035;
    let mut hunt = hunt(&[1234, 1236, 1275]);
    let w = &mut hunt.world;
    let rx = &mut hunt.first_rx;
    for (oid, npc_id) in [(NPC_OID, ALLANA), (NPC_OID + 1, PERRIN)] {
        add_test_npc(w, oid, npc_id, "Folk", 70, 50, 0, 0);
    }
    for id in [27032, 27033, 27034, TAMIL] {
        register_npc(w, id, "Monster", 20);
    }
    seed_started(w, FIRST, ORACLE, 1);
    talk(w, rx, NPC_OID, ORACLE);
    event(w, rx, ORACLE, "spawn_lizards");
    set_quest_cond(w, FIRST, ORACLE, 4);
    talk(w, rx, NPC_OID + 1, ORACLE);
    event(w, rx, ORACLE, "30428-06.htm");
    assert_eq!(npcs_of(w, TAMIL).len(), 1);
    assert_eq!(npcs_of(w, 27032).len(), 1, "a lizardman is still there");
}

#[test]
fn q00415_every_hit_needs_fists_but_only_the_last_blow_for_aren() {
    const SWORD: i32 = 1;
    const FIST: i32 = 4789;
    const KASHA_BEAR: i32 = 20479;
    const KASHA_BEAR_CLAW: i32 = 1600;
    const BAAR_DRE_VANUL: i32 = 21118;
    use crate::data::item_data::kinds::WeaponType;
    let mut hunt = hunt(&[KASHA_BEAR_CLAW, 8545, 8546]);
    let item_data = &mut hunt.world.data.item_data;
    item_data.set_weapon_type_for_test(SWORD, WeaponType::Sword);
    item_data.set_weapon_type_for_test(FIST, WeaponType::DualFist);
    seed_started(&mut hunt.world, FIRST, MONK, 2);
    hunt.hold(FIRST, SWORD);
    let bear = hunt.monster(KASHA_BEAR);
    hunt.hit(FIRST, bear);
    hunt.hold(FIRST, FIST);
    hunt.hit(FIRST, bear);
    hunt.kill(FIRST, bear);
    assert_eq!(
        hunt.count(FIRST, KASHA_BEAR_CLAW),
        0,
        "one hit with the sword"
    );
    assert_eq!(quest_cond(&hunt.world, FIRST, MONK), Some(2));

    set_quest_cond(&mut hunt.world, FIRST, MONK, 17);
    for (weapon, cond_after) in [(SWORD, 17), (FIST, 18)] {
        let monster = hunt.monster(BAAR_DRE_VANUL);
        hunt.hold(FIRST, SWORD);
        hunt.hit(FIRST, monster);
        hunt.hold(FIRST, weapon);
        hunt.kill(FIRST, monster);
        assert_eq!(quest_cond(&hunt.world, FIRST, MONK), Some(cond_after));
    }
}

#[test]
fn q00417_a_failed_spoil_counts_and_the_first_attacker_of_all_is_paid() {
    const HONEY_BEAR: i32 = 27058;
    const HONEY_JAR: i32 = 1655;
    let mut hunt = hunt(&[HONEY_JAR]);
    hunt.world.data.skill_data = dist::skills_owned();
    seed_started(&mut hunt.world, FIRST, SCAVENGER, 5);
    let spoil = |hunt: &mut Hunt, player: i32, monster: i32| {
        let skill = skill_by_id(&hunt.world, SPOIL, 1).unwrap().clone();
        hunt.world.force_rolls([99]);
        apply_spoil(&mut hunt.world, player, monster, &skill);
        hunt.world.clear_forced_rolls();
        let npc = hunt.world.objects.get_component::<Npc>(&monster).unwrap();
        assert_eq!(npc.spoiler_object_id, 0, "the Spoil must fail in this test");
    };

    let bear = hunt.monster(HONEY_BEAR);
    hunt.hit(FIRST, bear);
    hunt.kill(FIRST, bear);
    assert_eq!(hunt.count(FIRST, HONEY_JAR), 0, "no Spoil");

    let bear = hunt.monster(HONEY_BEAR);
    spoil(&mut hunt, FIRST, bear);
    hunt.kill(FIRST, bear);
    assert_eq!(
        hunt.count(FIRST, HONEY_JAR),
        1,
        "the Spoil is the first hit"
    );

    let bear = hunt.monster(HONEY_BEAR);
    hunt.hit(FIRST, bear);
    spoil(&mut hunt, STRANGER, bear);
    hunt.kill(STRANGER, bear);
    assert_eq!(hunt.count(FIRST, HONEY_JAR), 2, "anybody may spoil it");

    let bear = hunt.monster(HONEY_BEAR);
    hunt.hit(STRANGER, bear);
    spoil(&mut hunt, FIRST, bear);
    hunt.kill(FIRST, bear);
    assert_eq!(hunt.count(FIRST, HONEY_JAR), 2, "a stranger hit first");

    let bear = hunt.monster(HONEY_BEAR);
    hunt.pet_hits(FIRST, bear);
    spoil(&mut hunt, FIRST, bear);
    hunt.kill(FIRST, bear);
    assert_eq!(hunt.count(FIRST, HONEY_JAR), 2, "a pet hit first");
}
