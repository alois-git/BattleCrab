//! NPC targets follow the same abnormal-type stacking as players
//! (`EffectList.addActive`).

use super::*;
use crate::game_loop::skills::skill_by_id;
use crate::model::skill::Skill;
use crate::model::skill::effects::SkillEffect;
use crate::model::skill::target::{OperateType, TargetType};

const CASTER: i32 = 2001;
const CID: u32 = 1;
const MOB: i32 = NPC_OID;
const MOB_HP: f64 = 1_000_000.0;
const TICKS: i32 = 5;

const POISON: i32 = 9700;
const OTHER_POISON: i32 = 9701;

fn periodic_skill(id: i32, level: i32, abnormal_type: &str, effect: SkillEffect) -> Skill {
    let toggle = matches!(effect, SkillEffect::ManaDamOverTime { .. });
    Skill {
        id,
        level,
        name: format!("P{id}"),
        operate_type: if toggle {
            OperateType::Toggle
        } else {
            OperateType::Active
        },
        target_type: if toggle {
            TargetType::None_
        } else {
            TargetType::Target
        },
        magic_type: 1,
        abnormal_time: 600,
        abnormal_level: level,
        abnormal_type: abnormal_type.to_string(),
        activate_rate: -1,
        is_debuff: matches!(effect, SkillEffect::DamOverTime { .. }),
        effects: vec![effect],
        ..Default::default()
    }
}

/// Poison power grows with the level, so a tick tells which level it ran at.
fn poison(id: i32, level: i32, abnormal_type: &str) -> Skill {
    periodic_skill(
        id,
        level,
        abnormal_type,
        SkillEffect::DamOverTime {
            power: poison_power(level),
            ticks: TICKS,
            can_kill: true,
        },
    )
}

fn poison_power(level: i32) -> f64 {
    10.0 * level as f64
}

fn cast(world: &mut World, caster: i32, target: i32, skill_id: i32, level: i32) {
    let skill = skill_by_id(world, skill_id, level).expect("registered");
    effects::apply_skill_effects(world, caster, target, &skill);
}

fn mob_world() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, l) = cast_test_world();
    for level in [1, 10] {
        world
            .data
            .skill_data
            .insert_for_test(poison(POISON, level, "POISON_TEST"));
    }
    world
        .data
        .skill_data
        .insert_for_test(poison(OTHER_POISON, 5, "POISON_TEST"));
    let _ = ingame_caster(&mut world, CID, CASTER, 0, 0);
    register_npc_hp(&mut world, 90050, "Monster", 40, MOB_HP);
    add_test_npc(&mut world, MOB, 90050, "Monster", 40, 100, 0, 0);
    let vitals = world.objects.get_component_mut::<Vitals>(&MOB).unwrap();
    vitals.max_hp = MOB_HP as i32;
    vitals.cur_hp = MOB_HP;
    (world, db, l)
}

fn buff_levels(world: &World, oid: i32) -> Vec<(i32, i32)> {
    world
        .objects
        .get_component::<Buffs>(&oid)
        .map(|b| {
            b.0.iter()
                .filter(|x| !x.passive)
                .map(|x| (x.skill_id, x.skill_level))
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn two_same_type_debuffs_on_a_mob_keep_only_the_higher_level() {
    let (mut world, _db, _l) = mob_world();
    cast(&mut world, CASTER, MOB, POISON, 1);
    cast(&mut world, CASTER, MOB, OTHER_POISON, 5);
    assert_eq!(
        buff_levels(&world, MOB),
        vec![(OTHER_POISON, 5)],
        "level 5 replaces level 1"
    );

    cast(&mut world, CASTER, MOB, POISON, 1);
    assert_eq!(
        buff_levels(&world, MOB),
        vec![(OTHER_POISON, 5)],
        "level 1 is refused"
    );
}

#[test]
fn a_lower_level_recast_on_a_mob_does_not_overwrite_the_higher_one() {
    let (mut world, _db, _l) = mob_world();
    cast(&mut world, CASTER, MOB, POISON, 10);
    let expiry_before = world.objects.get_component::<Buffs>(&MOB).unwrap().0[0].expires_at_tick;
    advance_ticks(&mut world, 5);
    cast(&mut world, CASTER, MOB, POISON, 1);

    let buffs = &world.objects.get_component::<Buffs>(&MOB).unwrap().0;
    assert_eq!(buffs.len(), 1);
    assert_eq!(buffs[0].skill_level, 10);
    assert_eq!(
        buffs[0].expires_at_tick, expiry_before,
        "the refused recast did not refresh it"
    );
}
