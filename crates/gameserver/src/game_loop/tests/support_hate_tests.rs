//! Which support skills draw a fighting monster's hate.

use super::*;
use crate::game_loop::npc::minions;
use crate::game_loop::servitor::summon_servitor;
use crate::model::npc::{NpcAi, NpcIntention};
use crate::model::skill::effects::SkillEffect;

const PLAYER: i32 = 7401;
const FIGHTER: i32 = NPC_OID + 60;
const HEALER: i32 = NPC_OID + 61;

fn healing_skill() -> Skill {
    Skill {
        id: 9230,
        level: 1,
        operate_type: OperateType::Active,
        target_type: TargetType::Target,
        magic_type: 1,
        effect_point: 200,
        cast_range: 900,
        effect_range: 1000,
        hit_time: 100,
        activate_rate: -1,
        affect_scope: AffectScope::Single,
        affect_object: AffectObject::All,
        effects: vec![SkillEffect::Heal { power: 10.0 }],
        ..Default::default()
    }
}

/// Two monsters fight the player.
fn fight() -> World {
    let (mut world, ..) = combat_test_world();
    let _rx = ingame_caster(&mut world, 1, PLAYER, 0, 0);
    world.data.skill_data.insert_for_test(healing_skill());
    for monster in [FIGHTER, HEALER] {
        add_test_npc(&mut world, monster, 40778, "Monster", 5, 60, 0, 0);
        add_hate(&mut world, monster, PLAYER, 10.0, 10.0);
        let ai = world.objects.get_component_mut::<NpcAi>(&monster).unwrap();
        ai.intention = NpcIntention::Attack;
    }
    world
}

fn heal(world: &mut World, healer: i32, target: i32) {
    crate::game_loop::npc::cast::start_cast(world, healer, target, &healing_skill());
    assert!(world.objects.has_component::<Casting>(&healer));
    advance_ticks(world, 10);
}

#[test]
fn a_monster_healing_itself_or_another_draws_no_hate() {
    for target in [HEALER, FIGHTER] {
        let mut world = fight();
        heal(&mut world, HEALER, target);
        assert_eq!(hate_on(&world, HEALER, HEALER), 0.0);
        assert_eq!(hate_on(&world, FIGHTER, HEALER), 0.0);
    }
}

#[test]
fn a_servitors_support_still_draws_hate() {
    let mut world = fight();
    register_npc_vitals(&mut world, 14799, "Servitor", 20, 400.0, 200.0);
    let servitor = summon_servitor(&mut world, PLAYER, 14799, 1, 1200, 0, 0).unwrap();
    heal(&mut world, servitor, PLAYER);
    assert!(hate_on(&world, FIGHTER, servitor) > 0.0);
}

#[test]
fn a_monster_never_hates_itself() {
    let mut world = fight();
    minions::add_hate(&mut world, FIGHTER, FIGHTER, 100.0);
    assert_eq!(hate_on(&world, FIGHTER, FIGHTER), 0.0);
    minions::add_hate(&mut world, FIGHTER, HEALER, 100.0);
    assert!(hate_on(&world, FIGHTER, HEALER) > 0.0);
}
