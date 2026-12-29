//! Rare skill conditions, and the conditions of a cast that a summon's owner orders.

use super::*;
use crate::game_loop::npc::cast::cast_checked;
use crate::game_loop::skills::conditions::check_for_test;
use crate::model::siege::{Siege, SiegeClanType};
use crate::model::skill::condition::SkillCondition as C;
use crate::model::skill::{AffectType, Skill};

const CID: u32 = 1;
const CASTER: i32 = 2001;
const OTHER: i32 = 2002;
const MOB: i32 = NPC_OID + 30;

/// A caster, a second player 100 units off, and a monster 300 units off.
fn world() -> World {
    let (mut world, _db, _l) = cast_test_world();
    let _ = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let _ = ingame_caster(&mut world, 2, OTHER, 100, 0);
    add_test_npc(&mut world, MOB, 20001, "Monster", 5, 300, 0, 0);
    world
}

fn player_mut(world: &mut World, oid: i32) -> &mut Player {
    world.objects.get_component_mut::<Player>(&oid).unwrap()
}

fn passes(world: &World, target: i32, cond: C) -> bool {
    check_for_test(world, CASTER, target, &[cond])
}

/// The real skills that use these two rare conditions build them.
#[test]
fn dist_carriers_build_their_conditions() {
    let skills = dist::skills();
    let conds = |id: i32| skills.get(id, 1).expect("skill").conditions.clone();

    // `OpSiegeHammer` (`stats/skills/05100-05199.xml`).
    assert!(conds(5110).contains(&C::InsideSiegeZone), "Cannon Fodder");
    // `OpCheckClassList` (`stats/skills/01000-01099.xml`): Recharge refuses
    // the Oracle/Elder/Saint line as a target.
    assert!(
        conds(1013).iter().any(|c| matches!(
            c,
            C::CheckClassList {
                class_ids,
                affect: AffectType::Target,
                is_within: false
            } if class_ids == &vec![29, 30, 42, 43, 105, 112]
        )),
        "Recharge — not onto the elven/dark-elven healer classes: {:?}",
        conds(1013)
    );
}

#[test]
fn the_class_list_reads_the_caster_or_the_target() {
    let mut world = world();
    player_mut(&mut world, CASTER).class_id = 52;
    player_mut(&mut world, OTHER).class_id = 10;

    let list = |affect: AffectType, is_within: bool| C::CheckClassList {
        class_ids: vec![10, 11],
        affect,
        is_within,
    };
    assert!(!passes(&world, OTHER, list(AffectType::Caster, true)));
    assert!(passes(&world, OTHER, list(AffectType::Caster, false)));
    assert!(passes(&world, OTHER, list(AffectType::Target, true)));
    assert!(
        !passes(&world, MOB, list(AffectType::Target, false)),
        "not a player"
    );
}

/// The siege zone check for an NPC, which has no cached zone flags and is placed by position.
#[test]
fn the_siege_zone_check_follows_the_running_siege() {
    let mut world = world();
    insert_siege_zone(&mut world, 3, -1000, 1000, -1000, 1000);
    world.castles = vec![castle_row(3, "Giran")];
    let mut siege = Siege::new(3);
    siege.add_clan(700, SiegeClanType::Attacker);
    world.sieges.insert(3, siege);

    assert!(!check_for_test(&world, MOB, 0, &[C::InsideSiegeZone]));

    world.sieges.get_mut(&3).unwrap().in_progress = true;
    assert!(
        check_for_test(&world, MOB, 0, &[C::InsideSiegeZone]),
        "a siege machine standing in the live zone"
    );
}

/// Only a cast that the owner of a summon orders checks the skill's conditions. A cast by a
/// script or by a monster's AI does not.
#[test]
fn only_an_owner_ordered_cast_obeys_skill_conditions() {
    use crate::game_loop::npc::cast::cast_ordered_by_owner;

    let mut world = world();
    let needs_energy = Skill {
        id: 9300,
        level: 1,
        conditions: vec![C::EnergySaved { amount: 1 }],
        ..Default::default()
    };
    assert!(
        !cast_ordered_by_owner(&mut world, MOB, CASTER, &needs_energy, false),
        "the monster has no energy"
    );
    assert!(cast_checked(&mut world, MOB, CASTER, &needs_energy));
}
