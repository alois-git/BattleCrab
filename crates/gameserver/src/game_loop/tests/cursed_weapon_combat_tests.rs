//! What a cursed weapon changes between two players: its hits empty the CP,
//! and nobody can buff or heal its holder.

use super::*;
use crate::data::cubic_data::{CubicSkill, CubicTargetType, CubicTemplate};
use crate::game_loop::servitor::summon_servitor;
use crate::game_loop::skills::cubic::{handle_cubic_action, summon_cubic};
use crate::model::skill::effects::SkillEffect;

const HOLDER: i32 = 7301;
const OTHER: i32 = 7302;
const HOLDER_CLIENT: u32 = 1;
const OTHER_CLIENT: u32 = 2;
const BLESSING: i32 = 9220;
const FULL_CP: f64 = 500.0;

fn two_players() -> World {
    let (mut world, ..) = combat_test_world();
    let _holder_rx = ingame_caster(&mut world, HOLDER_CLIENT, HOLDER, 0, 0);
    let _other_rx = ingame_caster(&mut world, OTHER_CLIENT, OTHER, 40, 0);
    let blessing = Skill {
        id: BLESSING,
        level: 1,
        operate_type: OperateType::Active,
        target_type: TargetType::Target,
        magic_type: 1,
        effect_point: 100,
        cast_range: 900,
        effect_range: 1000,
        hit_time: 100,
        abnormal_time: 600,
        abnormal_level: 1,
        abnormal_type: "TEST_BLESSING".into(),
        activate_rate: -1,
        affect_scope: AffectScope::Single,
        affect_object: AffectObject::All,
        effects: vec![SkillEffect::SilentMove],
        ..Default::default()
    };
    for player in [HOLDER, OTHER] {
        learn_skill(&mut world, player, &blessing);
        let vitals = world.objects.get_component_mut::<Vitals>(&player).unwrap();
        (vitals.max_hp, vitals.cur_hp) = (1000, 1000.0);
        let vitals = world
            .objects
            .get_component_mut::<model::components::stats::PlayerVitals>(&player)
            .unwrap();
        (vitals.max_cp, vitals.cur_cp) = (FULL_CP as i32, FULL_CP);
    }
    world
}

fn hold_cursed_weapon(world: &mut World, player: i32) {
    let player = world.objects.get_component_mut::<Player>(&player).unwrap();
    player.cursed_weapon_equipped_id = 8190;
}

fn cp_and_hp(world: &World, player: i32) -> (f64, f64) {
    let player_vitals = world
        .objects
        .get_component::<model::components::stats::PlayerVitals>(&player)
        .unwrap();
    let vitals = world.objects.get_component::<Vitals>(&player).unwrap();
    (player_vitals.cur_cp, vitals.cur_hp)
}

fn land_hit(world: &mut World, attacker: i32, target: i32, damage: i32, is_miss: bool) {
    let state = world
        .objects
        .get_component::<model::components::combat::AttackState>(&attacker);
    let swing_seq = state.map_or(0, |s| s.swing_seq);
    combat::handle_attack_hit(world, attacker, target, damage, is_miss, false, swing_seq);
}

fn bless(world: &mut World, client_id: u32, caster: i32, target: i32) -> bool {
    world
        .objects
        .get_component_mut::<TargetRef>(&caster)
        .unwrap()
        .0 = Some(target);
    use_magic(world, client_id, caster, BLESSING, false, false);
    assert!(world.objects.has_component::<Casting>(&caster), "it casts");
    advance_ticks(world, 60);
    all_buff_ids(world, target).contains(&BLESSING)
}

#[test]
fn a_cursed_weapon_hit_empties_cp_before_the_damage() {
    let mut world = two_players();
    land_hit(&mut world, HOLDER, OTHER, 100, false);
    assert_eq!(cp_and_hp(&world, OTHER), (400.0, 1000.0), "a normal hit");

    hold_cursed_weapon(&mut world, HOLDER);
    land_hit(&mut world, HOLDER, OTHER, 100, true);
    assert_eq!(cp_and_hp(&world, OTHER), (400.0, 1000.0), "a miss");
    land_hit(&mut world, HOLDER, OTHER, 100, false);
    assert_eq!(cp_and_hp(&world, OTHER), (0.0, 900.0));
}

/// The holder is as fragile against a hero, but not against anyone else.
#[test]
fn a_heros_hit_empties_the_cp_of_a_cursed_weapon_holder() {
    let mut world = two_players();
    hold_cursed_weapon(&mut world, HOLDER);
    land_hit(&mut world, OTHER, HOLDER, 100, false);
    assert_eq!(cp_and_hp(&world, HOLDER), (400.0, 1000.0));

    let hero = world.objects.get_component_mut::<Player>(&OTHER).unwrap();
    hero.is_hero = true;
    land_hit(&mut world, OTHER, HOLDER, 100, false);
    assert_eq!(cp_and_hp(&world, HOLDER), (0.0, 900.0));
}

#[test]
fn a_cursed_weapon_skill_leaves_the_cp() {
    let mut world = two_players();
    hold_cursed_weapon(&mut world, HOLDER);
    combat::apply_attack_damage(&mut world, HOLDER, OTHER, 100.0, false, Some(false));
    assert_eq!(cp_and_hp(&world, OTHER), (400.0, 1000.0));
}

#[test]
fn buffs_do_not_pass_between_a_cursed_weapon_holder_and_others() {
    assert!(bless(&mut two_players(), OTHER_CLIENT, OTHER, HOLDER));

    let mut world = two_players();
    hold_cursed_weapon(&mut world, HOLDER);
    assert!(!bless(&mut world, OTHER_CLIENT, OTHER, HOLDER), "to the holder");
    assert!(!bless(&mut world, HOLDER_CLIENT, HOLDER, OTHER), "from the holder");
}

/// The holder still buffs themselves and their own servitor. Somebody else's
/// servitor counts as its owner.
#[test]
fn a_cursed_weapon_holder_still_buffs_their_own_side() {
    let mut world = two_players();
    register_npc_vitals(&mut world, 14799, "Servitor", 20, 400.0, 200.0);
    let own = summon_servitor(&mut world, HOLDER, 14799, 1, 1200, 0, 0).unwrap();
    let foreign = summon_servitor(&mut world, OTHER, 14799, 1, 1200, 0, 0).unwrap();
    hold_cursed_weapon(&mut world, HOLDER);
    assert!(bless(&mut world, HOLDER_CLIENT, HOLDER, HOLDER));
    assert!(!bless(&mut world, HOLDER_CLIENT, HOLDER, foreign));
    assert!(!bless(&mut world, OTHER_CLIENT, OTHER, own));
    assert!(bless(&mut world, HOLDER_CLIENT, HOLDER, own));
}

/// A healing cubic follows the same rule.
#[test]
fn a_cubic_does_not_heal_a_cursed_weapon_holder() {
    let healed_by_cubic = |is_cursed: bool| {
        let mut world = two_players();
        let mut heal = world.data.skill_data.get(BLESSING, 1).unwrap().clone();
        heal.id = 4051;
        heal.effects = vec![SkillEffect::HealPercent { power: 10.0 }];
        world.data.skill_data.insert_for_test(heal);
        world.data.cubic_data.insert_for_test(CubicTemplate {
            id: 3,
            level: 1,
            slot: 1,
            duration: 900,
            delay: 10,
            max_count: 30,
            power: 100.0,
            target_type: CubicTargetType::Target,
            skills: vec![CubicSkill {
                skill_id: 4051,
                skill_level: 1,
                success_rate: 100,
                trigger_rate: 100,
                can_use_on_static_objects: true,
                target_type: None,
            }],
            hp_condition: None,
            range: Some(1000),
            health_percent: None,
        });
        pvp_flag(&mut world, HOLDER);
        summon_cubic(&mut world, OTHER, 3, 1);
        let target = world.objects.get_component_mut::<TargetRef>(&OTHER);
        target.unwrap().0 = Some(HOLDER);
        if is_cursed {
            hold_cursed_weapon(&mut world, HOLDER);
        }
        let vitals = world.objects.get_component_mut::<Vitals>(&HOLDER).unwrap();
        vitals.cur_hp = 500.0;
        world.force_rolls([0; 8]);
        handle_cubic_action(&mut world, OTHER, 3);
        cp_and_hp(&world, HOLDER).1 > 500.0
    };
    assert!(healed_by_cubic(false));
    assert!(!healed_by_cubic(true));
}
