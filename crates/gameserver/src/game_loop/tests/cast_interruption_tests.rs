//! Which hits interrupt which casts, as on the official C4 server.

use super::*;
use crate::game_loop::combat::apply_physical_damage;
use crate::game_loop::servitor::summon_servitor;
use crate::model::skill::effects::SkillEffect;

const CASTER: i32 = 7701;
const ATTACKER: i32 = 7702;
const MONSTER: i32 = NPC_OID + 70;
const PHYSICAL: i32 = 0;
const MAGIC: i32 = 1;
const STATIC: i32 = 2;
const MAX_HP: i32 = 1000;

fn slow_skill(magic_type: i32) -> Skill {
    Skill {
        id: 9250 + magic_type,
        level: 1,
        operate_type: OperateType::Active,
        target_type: TargetType::Self_,
        magic_type,
        hit_time: 9000,
        activate_rate: -1,
        affect_scope: AffectScope::Single,
        affect_object: AffectObject::All,
        effects: vec![SkillEffect::SilentMove],
        ..Default::default()
    }
}

/// Level 5 against level 5, MEN 40: hits up to 5 % of max HP are resisted.
fn duel_world() -> (World, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, ..) = cast_test_world();
    let caster_rx = ingame_caster(&mut world, 1, CASTER, 0, 0);
    let _attacker_rx = ingame_caster(&mut world, 2, ATTACKER, 40, 0);
    for player in [CASTER, ATTACKER] {
        for magic_type in [PHYSICAL, MAGIC, STATIC] {
            learn_skill(&mut world, player, &slow_skill(magic_type));
        }
        let base = world
            .objects
            .get_component_mut::<model::components::stats::BaseStats>(&player);
        base.unwrap().men = 40;
        set_max_hp(&mut world, player);
    }
    (world, caster_rx)
}

fn set_max_hp(world: &mut World, creature: i32) {
    let vitals = world
        .objects
        .get_component_mut::<Vitals>(&creature)
        .unwrap();
    (vitals.max_hp, vitals.cur_hp) = (MAX_HP, f64::from(MAX_HP));
}

fn start_player_cast(world: &mut World, magic_type: i32) {
    use_magic(world, 1, CASTER, 9250 + magic_type, false, false);
    assert!(is_casting(world, CASTER));
}

fn is_casting(world: &World, creature: i32) -> bool {
    world.objects.has_component::<Casting>(&creature)
}

/// Does a hit for `damage` interrupt the cast when the d100 shows `roll`?
fn interrupts(world: &mut World, target: i32, damage: f64, roll: i32) -> bool {
    world.clear_forced_rolls();
    world.force_rolls([roll; 10]);
    apply_physical_damage(world, ATTACKER, target, damage, false, false);
    world.clear_forced_rolls();
    !is_casting(world, target)
}

#[test]
fn a_hit_interrupts_twice_as_often_as_its_share_of_max_hp() {
    for (damage, chance_percent) in [(100.0, 20), (40.0, 5), (600.0, 98)] {
        for magic_type in [MAGIC, STATIC] {
            let (mut world, mut rx) = duel_world();
            start_player_cast(&mut world, magic_type);
            drain(&mut rx);
            assert!(
                !interrupts(&mut world, CASTER, damage, chance_percent),
                "{damage}"
            );
            set_max_hp(&mut world, CASTER);
            assert!(
                interrupts(&mut world, CASTER, damage, chance_percent - 1),
                "{damage}"
            );
            let interrupted = server_packets::sm_ids::YOUR_CASTING_HAS_BEEN_INTERRUPTED;
            assert!(has_sm(&drain(&mut rx), interrupted));
        }
    }
}

#[test]
fn a_physical_skill_is_never_interrupted() {
    let (mut world, _rx) = duel_world();
    start_player_cast(&mut world, PHYSICAL);
    assert!(!interrupts(&mut world, CASTER, 900.0, 0));
}

#[test]
fn a_launched_spell_is_safe() {
    let (mut world, _rx) = duel_world();
    start_player_cast(&mut world, MAGIC);
    let cast = world.objects.get_component_mut::<Casting>(&CASTER).unwrap();
    cast.0.launched = true;
    assert!(!interrupts(&mut world, CASTER, 900.0, 0));
}

/// Concentration takes a fixed amount off the damage that counts.
#[test]
fn concentration_lowers_the_chance() {
    let (mut world, _rx) = duel_world();
    set_add_modifier(&mut world, CASTER, Stat::AttackCancel, -50.0);
    start_player_cast(&mut world, MAGIC);
    assert!(!interrupts(&mut world, CASTER, 200.0, 30));
    set_max_hp(&mut world, CASTER);
    assert!(interrupts(&mut world, CASTER, 200.0, 29));
}

#[test]
fn damage_absorbed_by_cp_still_counts() {
    let (mut world, _rx) = duel_world();
    let vitals = world
        .objects
        .get_component_mut::<model::components::stats::PlayerVitals>(&CASTER)
        .unwrap();
    (vitals.max_cp, vitals.cur_cp) = (5000, 5000.0);
    start_player_cast(&mut world, MAGIC);
    assert!(interrupts(&mut world, CASTER, 100.0, 19));
    let vitals = world.objects.get_component::<Vitals>(&CASTER).unwrap();
    assert_eq!(vitals.cur_hp, f64::from(MAX_HP));
}

#[test]
fn a_poison_tick_a_fall_and_an_empty_hit_do_not_interrupt() {
    let (mut world, _rx) = duel_world();
    start_player_cast(&mut world, MAGIC);
    world.force_rolls([0; 10]);
    apply_physical_damage(&mut world, ATTACKER, CASTER, 300.0, true, true);
    assert!(is_casting(&world, CASTER), "poison");
    apply_physical_damage(&mut world, CASTER, CASTER, 300.0, false, false);
    assert!(is_casting(&world, CASTER), "a fall");
    apply_physical_damage(&mut world, ATTACKER, CASTER, 0.0, false, false);
    assert!(is_casting(&world, CASTER), "no damage");
}

#[test]
fn an_invulnerable_caster_is_not_interrupted() {
    let (mut world, _rx) = duel_world();
    let invulnerable = model::components::player::AdminFlags {
        invul: true,
        ..Default::default()
    };
    world.objects.add_components(&CASTER, invulnerable);
    start_player_cast(&mut world, MAGIC);
    assert!(!interrupts(&mut world, CASTER, 900.0, 0));
}

/// The attacker who hits a damage shield can lose their own spell.
#[test]
fn reflected_damage_interrupts_the_attacker() {
    let (mut world, _rx) = duel_world();
    set_add_modifier(&mut world, ATTACKER, Stat::ReflectDamagePercent, 50.0);
    start_player_cast(&mut world, MAGIC);
    world.force_rolls([0; 10]);
    combat::apply_attack_damage(&mut world, CASTER, ATTACKER, 400.0, false, None);
    assert!(!is_casting(&world, CASTER));
}

#[test]
fn the_config_switch_turns_interruption_off() {
    let (mut world, _rx) = duel_world();
    world.cfg.character.alt_game_cancel_cast = false;
    start_player_cast(&mut world, MAGIC);
    assert!(!interrupts(&mut world, CASTER, 900.0, 0));
}

#[test]
fn monsters_raid_bosses_and_servitors_are_interrupted_too() {
    for type_name in ["Monster", "RaidBoss", "Servitor"] {
        let (mut world, _rx) = duel_world();
        register_npc_vitals(&mut world, 40779, type_name, 5, 1000.0, 500.0);
        let npc = if type_name == "Servitor" {
            summon_servitor(&mut world, CASTER, 40779, 1, 1200, 0, 0).unwrap()
        } else {
            add_test_npc(&mut world, MONSTER, 40779, type_name, 5, 40, 0, 0);
            MONSTER
        };
        set_max_hp(&mut world, npc);
        let spell = slow_skill(MAGIC);
        crate::game_loop::npc::cast::start_cast(&mut world, npc, npc, &spell);
        assert!(is_casting(&world, npc), "{type_name}");
        assert!(!interrupts(&mut world, npc, 600.0, 98), "{type_name}");
        set_max_hp(&mut world, npc);
        assert!(interrupts(&mut world, npc, 600.0, 97), "{type_name}");
        advance_ticks(&mut world, 1);
        crate::game_loop::npc::cast::start_cast(&mut world, npc, npc, &spell);
        assert!(is_casting(&world, npc), "{type_name} can cast again");
    }
}

/// The interrupted monster goes back to fighting by itself.
#[test]
fn an_interrupted_monster_attacks_again() {
    let (mut world, _rx) = duel_world();
    register_npc_vitals(&mut world, 40779, "Monster", 5, 1000.0, 500.0);
    add_test_npc(&mut world, MONSTER, 40779, "Monster", 5, 60, 0, 0);
    set_max_hp(&mut world, MONSTER);
    let spell = slow_skill(MAGIC);
    crate::game_loop::npc::cast::start_cast(&mut world, MONSTER, MONSTER, &spell);
    assert!(interrupts(&mut world, MONSTER, 600.0, 0));
    let swings = |world: &World| {
        let state = world
            .objects
            .get_component::<model::components::combat::AttackState>(&MONSTER);
        state.map_or(0, |s| s.attack_end_tick)
    };
    let before = swings(&world);
    crate::game_loop::npc::ai::npc_ai_tick(&mut world);
    assert!(swings(&world) > before, "it swings at the attacker");
}
