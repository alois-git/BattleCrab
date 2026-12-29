//! The C4 rules for landing, removing and counting effects, on the real skills.

use super::*;
use crate::game_loop::skills::effects::{
    apply_skill_effects, ct0, expire_buffs_where, restore_persisted_buffs,
};
use crate::model::ShotType;
use crate::model::skill::effect_flag;

const CASTER: i32 = 3001;
const TARGET: i32 = 3002;
const MIGHT: (i32, i32) = (1068, 3);
const SHIELD: (i32, i32) = (1040, 3);
const HASTE: (i32, i32) = (1086, 2);
const DANCE_OF_THE_WARRIOR: (i32, i32) = (271, 1);
const POISON: (i32, i32) = (129, 5);
const SLEEP: (i32, i32) = (1069, 42);
const GREATER_HEAL: (i32, i32) = (1217, 33);
const CANCELLATION: (i32, i32) = (1056, 12);
const WARRIOR_BANE: (i32, i32) = (1350, 1);
const MASS_WARRIOR_BANE: (i32, i32) = (1344, 1);
const GREATER_HEALING_POTION: (i32, i32) = (2037, 1);
const ATTEMPTS: usize = 400;

/// Two level 76 players on the real game data.
fn real_world() -> World {
    let (mut world, ..) = combat_test_world();
    world.data = dist::game_data_owned();
    for (client_id, oid, x) in [(1, CASTER, 0), (2, TARGET, 50)] {
        let _rx = ingame_caster(&mut world, client_id, oid, x, 0);
        set_level(&mut world, oid, 76);
    }
    world
}

fn use_on(world: &mut World, target: i32, (id, level): (i32, i32)) {
    let skill = skill_by_id(world, id, level).unwrap_or_else(|| panic!("skill {id} {level}"));
    apply_skill_effects(world, CASTER, target, &skill);
}

fn holds(world: &World, oid: i32, (id, _): (i32, i32)) -> bool {
    live_buffs(world, oid).contains(&id)
}

/// The share of attempts, in percent, after which `gone` is no longer held.
fn removal_percent(world: &mut World, dispel: (i32, i32), held: (i32, i32)) -> f64 {
    let mut removed = 0;
    for _ in 0..ATTEMPTS {
        use_on(world, TARGET, held);
        assert!(holds(world, TARGET, held));
        use_on(world, TARGET, dispel);
        removed += usize::from(!holds(world, TARGET, held));
    }
    removed as f64 * 100.0 / ATTEMPTS as f64
}

fn assert_near(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 9.0,
        "{what}: {actual} %, expected {expected} %"
    );
}

#[test]
fn a_debuff_enchanted_to_plus_30_chance_can_be_resisted() {
    let mut world = real_world();
    let enchanted_sleep = (100..=300)
        .filter_map(|sub_level| {
            world
                .data
                .skill_data
                .get_enchanted(SLEEP.0, SLEEP.1, sub_level)
                .cloned()
        })
        .find(|skill| skill.activate_rate > 99)
        .expect("Sleep has a +30 Chance enchant");

    // `apply_skill_effects` rolls several times; every roll here is a 99.
    world.force_rolls([99; 20]);
    apply_skill_effects(&mut world, CASTER, TARGET, &enchanted_sleep);

    assert!(!holds(&world, TARGET, SLEEP), "95 % at most");
}

#[test]
fn a_spiritshot_helps_a_debuff_to_land() {
    // Two measured chances are compared, so each needs many attempts.
    const MANY_ATTEMPTS: usize = 10 * ATTEMPTS;
    let landed_percent = |shot: Option<ShotType>| {
        let mut world = real_world();
        if let Some(shot) = shot {
            world
                .objects
                .get_component_mut::<Player>(&CASTER)
                .unwrap()
                .charge_shot(shot);
        }
        let landed = (0..MANY_ATTEMPTS)
            .filter(|_| {
                // Keeps the chance far from its 95 % limit. The stats are
                // computed again at every landing.
                let target_stats = world.objects.get_component_mut::<CombatStats>(&TARGET);
                target_stats.unwrap().m_def = 400.0;
                let caster_stats = world.objects.get_component_mut::<CombatStats>(&CASTER);
                caster_stats.unwrap().m_atk = 200.0;
                use_on(&mut world, TARGET, SLEEP);
                let landed = holds(&world, TARGET, SLEEP);
                effects::handle_buff_expire(&mut world, TARGET, SLEEP.0);
                landed
            })
            .count();
        landed as f64 * 100.0 / MANY_ATTEMPTS as f64
    };

    let without = landed_percent(None);
    assert!(
        without > 10.0 && without < 47.0,
        "{without} % without a shot"
    );
    assert_near(
        landed_percent(Some(ShotType::Spiritshots)),
        without * 2f64.sqrt(),
        "spiritshot",
    );
    assert_near(
        landed_percent(Some(ShotType::BlessedSpiritshots)),
        without * 2.0,
        "blessed",
    );
}

#[test]
fn a_magic_critical_adds_nothing_to_a_poison() {
    let mut world = real_world();
    let hp_before = hp_of(&world, TARGET);

    // Zero wins every roll: the poison lands and the magic critical too.
    world.force_rolls([0; 20]);
    use_on(&mut world, TARGET, POISON);

    assert!(holds(&world, TARGET, POISON));
    assert_eq!(hp_of(&world, TARGET), hp_before);
}

#[test]
fn a_heal_does_nothing_on_a_dead_or_invulnerable_player() {
    let mut world = real_world();
    let set_hp = |world: &mut World, dead: bool| {
        let vitals = world.objects.get_component_mut::<Vitals>(&TARGET).unwrap();
        vitals.cur_hp = if dead { 0.0 } else { 1.0 };
        vitals.dead = dead;
    };

    set_hp(&mut world, false);
    use_on(&mut world, TARGET, GREATER_HEAL);
    assert!(hp_of(&world, TARGET) > 1.0, "a plain target is healed");

    set_hp(&mut world, true);
    use_on(&mut world, TARGET, GREATER_HEAL);
    assert_eq!(hp_of(&world, TARGET), 0.0, "a corpse is not");

    set_hp(&mut world, false);
    give_flag_buff(&mut world, TARGET, 1418, effect_flag::HP_BLOCK);
    use_on(&mut world, TARGET, GREATER_HEAL);
    assert_eq!(
        hp_of(&world, TARGET),
        1.0,
        "nor is a player under Celestial Shield"
    );
}

#[test]
fn cancellation_follows_the_level_gap_and_the_duration() {
    let mut world = real_world();
    let chance_against = |world: &World, held: (i32, i32)| {
        let cancel = skill_by_id(world, CANCELLATION.0, CANCELLATION.1).unwrap();
        let buff = skill_by_id(world, held.0, held.1).unwrap();
        let rate = 25;
        f64::from((cancel.magic_level - buff.magic_level) * 2 + rate + buff.abnormal_time / 120)
            .clamp(25.0, 75.0)
    };
    for held in [MIGHT, HASTE, DANCE_OF_THE_WARRIOR] {
        let expected = chance_against(&world, held);
        let actual = removal_percent(&mut world, CANCELLATION, held);
        assert_near(actual, expected, &format!("Cancellation on {held:?}"));
    }
}

/// Warrior Bane removes 80 % and its mass version 40 %, whatever the buff.
#[test]
fn a_bane_has_a_flat_chance() {
    for (bane, expected) in [(WARRIOR_BANE, 80.0), (MASS_WARRIOR_BANE, 40.0)] {
        let mut world = real_world();
        let actual = removal_percent(&mut world, bane, HASTE);
        assert_near(actual, expected, "Bane on Haste");
    }
}

#[test]
fn debuffs_come_back_after_a_reconnection() {
    let mut world = real_world();
    world.force_rolls([0; 20]);
    use_on(&mut world, TARGET, SLEEP);
    world.clear_forced_rolls();
    assert!(holds(&world, TARGET, SLEEP));
    let saved = build_save_data(&world, TARGET)
        .expect("save data")
        .skill_buffs;
    assert_eq!(saved.len(), 1);

    const RETURNED: i32 = 3003;
    let _rx = ingame_caster(&mut world, 3, RETURNED, 0, 0);
    // Every landing roll would fail.
    world.force_rolls([99; 20]);
    restore_persisted_buffs(&mut world, RETURNED, &saved);

    assert!(holds(&world, RETURNED, SLEEP));
}

/// Fewer places than the usual twenty, to keep the tests short.
fn world_with_few_places(places: i32) -> World {
    let mut world = real_world();
    world.data.combat_caps.max_buff_count = places;
    world
}

#[test]
fn each_level_of_divine_inspiration_gives_one_more_place() {
    use crate::model::player_buffs::max_held_buffs;
    let world = real_world();
    let places_at = |level: i32| {
        let mut chr = dummy_char(9703, "Inspired");
        chr.skills = vec![(1405, level, 0)];
        let bundle = Player::from_char(&world.data, &chr);
        max_held_buffs(&world.data, Some(&bundle.stat_modifiers))
    };
    assert_eq!([1, 2, 3, 4].map(places_at), [21, 22, 23, 24]);
}

/// Lands a real debuff whatever its chance.
fn curse(world: &mut World, target: i32, debuff: (i32, i32)) {
    world.force_rolls([0; 20]);
    use_on(world, target, debuff);
    world.clear_forced_rolls();
    assert!(holds(world, target, debuff));
}

#[test]
fn buffs_and_dances_share_the_places_and_debuffs_take_none() {
    let mut world = world_with_few_places(2);
    use_on(&mut world, TARGET, MIGHT);
    curse(&mut world, TARGET, POISON);
    use_on(&mut world, TARGET, DANCE_OF_THE_WARRIOR);
    assert_eq!(
        live_buffs(&world, TARGET),
        [MIGHT.0, POISON.0, DANCE_OF_THE_WARRIOR.0]
    );

    use_on(&mut world, TARGET, SHIELD);
    assert_eq!(
        live_buffs(&world, TARGET),
        [POISON.0, DANCE_OF_THE_WARRIOR.0, SHIELD.0]
    );

    curse(&mut world, TARGET, SLEEP);
    assert_eq!(
        live_buffs(&world, TARGET),
        [POISON.0, DANCE_OF_THE_WARRIOR.0, SHIELD.0, SLEEP.0],
        "a debuff pushes nothing out"
    );

    use_on(&mut world, TARGET, HASTE);
    assert_eq!(
        live_buffs(&world, TARGET),
        [POISON.0, SHIELD.0, SLEEP.0, HASTE.0]
    );
}

#[test]
fn a_healing_potion_takes_no_place() {
    let mut world = world_with_few_places(1);
    use_on(&mut world, TARGET, MIGHT);
    use_on(&mut world, TARGET, GREATER_HEALING_POTION);
    assert_eq!(
        live_buffs(&world, TARGET),
        [MIGHT.0, GREATER_HEALING_POTION.0]
    );
}

#[test]
fn monsters_have_the_same_places() {
    let mut world = world_with_few_places(2);
    let monster = NPC_OID;
    add_test_npc(&mut world, monster, 40001, "Monster", 76, 100, 0, 0);
    for buff in [MIGHT, SHIELD, HASTE] {
        use_on(&mut world, monster, buff);
    }
    assert_eq!(live_buffs(&world, monster), [SHIELD.0, HASTE.0]);
}

const AGGRESSION: (i32, i32) = (28, 1);
const AURA_OF_HATE: (i32, i32) = (18, 1);

/// The 60 % of the skill data are not used, on players either (aCis).
#[test]
fn a_taunt_always_works_on_monsters_and_players() {
    for taunt in [AGGRESSION, AURA_OF_HATE] {
        let mut world = real_world();
        let monster = NPC_OID;
        add_test_npc(&mut world, monster, 20001, "Monster", 76, 100, 0, 0);

        world.force_rolls([99; 20]);
        use_on(&mut world, monster, taunt);
        use_on(&mut world, TARGET, taunt);

        assert!(hate_on(&world, monster, CASTER) > 0.0, "{taunt:?}");
        let forced_target = world
            .objects
            .get_component::<TargetRef>(&TARGET)
            .and_then(|t| t.0);
        assert_eq!(forced_target, Some(CASTER), "{taunt:?}");
    }
}

#[test]
fn a_monsters_cancel_magic_takes_buffs_by_the_level_gap() {
    const NPC_CANCEL_MAGIC: i32 = 4094;
    let mut world = real_world();
    let might_level = skill_by_id(&world, MIGHT.0, MIGHT.1).unwrap().magic_level;
    for (level, magic_level) in [(4, 40), (6, 60), (1, 10)] {
        let expected = f64::from((2 * (magic_level - might_level) + 75).clamp(20, 100));
        let actual = removal_percent(&mut world, (NPC_CANCEL_MAGIC, level), MIGHT);
        assert_near(actual, expected, &format!("magic level {magic_level}"));
    }
}

/// Every class gets the bonus of a spiritshot, whatever the skill costs.
#[test]
fn a_spiritshot_heals_more_by_the_level_of_the_skill() {
    let healed = |shot: Option<ShotType>| {
        let mut world = real_world();
        if let Some(shot) = shot {
            world
                .objects
                .get_component_mut::<Player>(&CASTER)
                .unwrap()
                .charge_shot(shot);
        }
        world
            .objects
            .get_component_mut::<CombatStats>(&CASTER)
            .unwrap()
            .m_atk = 2500.0;
        let vitals = world.objects.get_component_mut::<Vitals>(&TARGET).unwrap();
        (vitals.max_hp, vitals.cur_hp) = (10_000, 1.0);
        use_on(&mut world, TARGET, GREATER_HEAL);
        hp_of(&world, TARGET) - 1.0
    };
    let level = f64::from(
        skill_by_id(&real_world(), GREATER_HEAL.0, GREATER_HEAL.1)
            .unwrap()
            .magic_level,
    );
    let bonus = 0.0116 * level * level + 0.6371 * level + 6.4512;
    let plain = healed(None);
    assert!(
        (healed(Some(ShotType::Spiritshots)) - plain - bonus - 5000f64.sqrt() + 50.0).abs() < 1.0
    );
    let blessed = healed(Some(ShotType::BlessedSpiritshots));
    assert!((blessed - plain - bonus * 2.4 - 50.0).abs() < 1.0);
}

#[test]
fn bonuses_raise_a_recharge_by_seventy_percent_at_most() {
    const RECHARGE: (i32, i32) = (1013, 32);
    let recharged = |bonus: f64| {
        let mut world = real_world();
        set_add_modifier(&mut world, TARGET, Stat::ManaCharge, bonus);
        let vitals = world.objects.get_component_mut::<Vitals>(&TARGET).unwrap();
        (vitals.max_mp, vitals.cur_mp) = (10_000, 0.0);
        use_on(&mut world, TARGET, RECHARGE);
        world
            .objects
            .get_component::<Vitals>(&TARGET)
            .unwrap()
            .cur_mp
    };
    let plain = recharged(0.0);
    assert!(plain > 0.0);
    assert!((recharged(10_000.0) - plain * 1.7).abs() < 0.01);
}

/// CT_0 counts an unmodified target as 1 % weaker against debuffs.
#[test]
fn a_target_without_resistance_changes_nothing() {
    let mut world = real_world();
    let men = effects::base_stat(&world, TARGET, model::stats::BaseStat::Men);
    let debuff = Skill {
        id: 9900,
        level: 1,
        is_debuff: true,
        effect_point: -1,
        magic_level: 80,
        activate_rate: 20 + men,
        basic_property: model::skill::BasicProperty::Men,
        ..Default::default()
    };
    world.force_roll(50);
    assert!(
        !effects::effect_success(&mut world, CASTER, TARGET, &debuff),
        "exactly 50 %"
    );
}

#[test]
fn a_spiritshot_of_a_servitor_helps_its_debuffs() {
    const PHANTOM_SERVITOR: i32 = 14799;
    let percent_landed = |blessed_spiritshot: bool| {
        let mut world = real_world();
        let servitor = crate::game_loop::servitor::summon_servitor(
            &mut world,
            CASTER,
            PHANTOM_SERVITOR,
            1,
            1200,
            0,
            0,
        )
        .unwrap();
        world.objects.add_components(
            &servitor,
            model::components::combat::ChargedShots {
                blessed_spiritshot,
                ..Default::default()
            },
        );
        world
            .objects
            .get_component_mut::<CombatStats>(&servitor)
            .unwrap()
            .m_atk = 13.0;
        world
            .objects
            .get_component_mut::<CombatStats>(&TARGET)
            .unwrap()
            .m_def = 100.0;
        let sleep = skill_by_id(&world, SLEEP.0, SLEEP.1).unwrap();
        let mut landed = 0;
        for _ in 0..ATTEMPTS {
            apply_skill_effects(&mut world, servitor, TARGET, &sleep);
            landed += usize::from(holds(&world, TARGET, SLEEP));
            expire_buffs_where(&mut world, TARGET, |_, buff| buff.skill_id == SLEEP.0);
        }
        landed as f64 * 100.0 / ATTEMPTS as f64
    };
    let (plain, charged) = (percent_landed(false), percent_landed(true));
    assert!(
        plain > 5.0 && charged > plain * 1.5,
        "{plain} % and {charged} %"
    );
}

// --- Monsters that run away --------------------------------------------------

const MONSTER: i32 = NPC_OID + 50;
const LEVEL_40_MONSTER: i32 = 20135;
const LEVEL_1_MONSTER: i32 = 20001;
const FEAR: (i32, i32) = (1092, 19);
const MASS_FEAR: (i32, i32) = (1381, 1);

fn is_running_away(world: &World) -> bool {
    world.objects.has_component::<ct0::RunningAway>(&MONSTER)
}

#[test]
fn a_fear_makes_a_monster_run_even_when_the_debuff_is_resisted() {
    let mut world = real_world();
    add_test_npc(
        &mut world,
        MONSTER,
        LEVEL_40_MONSTER,
        "Monster",
        40,
        100,
        0,
        0,
    );
    // The rolls: magic critical, running away, the debuff.
    world.force_rolls([999, 0, 99]);
    use_on(&mut world, MONSTER, FEAR);
    world.clear_forced_rolls();
    assert!(!holds(&world, MONSTER, FEAR), "the debuff was resisted");
    assert!(is_running_away(&world));

    let distance = |world: &World| world.objects.get_component::<Position>(&MONSTER).unwrap().x;
    let start = distance(&world);
    fear_tests::advance_moving(&mut world, 190);
    assert!(is_running_away(&world));
    assert!(
        distance(&world) > start + 500,
        "more than one stretch: {}",
        distance(&world)
    );
    fear_tests::advance_moving(&mut world, 30);
    assert!(!is_running_away(&world), "over after 20 seconds");
}

#[test]
fn a_monster_of_a_lower_level_runs_away_more_easily() {
    // Mass Fear 1 has magic level 58: 58 + 30 - level + 30 - INT.
    let runs_on_a_roll_of = |roll: i32, npc_id: i32, level: i32| {
        let mut world = real_world();
        let mut rx = ingame_caster(&mut world, 3, 3003, 0, 0);
        add_test_npc(&mut world, MONSTER, npc_id, "Monster", level, 100, 0, 0);
        let skill = skill_by_id(&world, MASS_FEAR.0, MASS_FEAR.1).unwrap();
        drain(&mut rx);
        world.force_rolls([999, roll]);
        apply_skill_effects(&mut world, 3003, MONSTER, &skill);
        world.clear_forced_rolls();
        let is_failure_told = has_sm(
            &drain(&mut rx),
            server_packets::sm_ids::YOUR_FEAR_SPELL_FAILED,
        );
        assert_ne!(is_running_away(&world), is_failure_told);
        is_running_away(&world)
    };
    assert!(runs_on_a_roll_of(80, LEVEL_1_MONSTER, 1));
    assert!(runs_on_a_roll_of(50, LEVEL_40_MONSTER, 40));
    assert!(!runs_on_a_roll_of(80, LEVEL_40_MONSTER, 40));
}

#[test]
fn an_enchanted_run_away_counts_once() {
    let world = real_world();
    let enchanted: Vec<_> = (101..=170)
        .filter_map(|sub| world.data.skill_data.get_enchanted(405, 10, sub))
        .collect();
    assert!(!enchanted.is_empty());
    let mut best_chance = 0;
    for skill in enchanted {
        let chances: Vec<i32> = skill
            .effects
            .iter()
            .filter_map(|e| match e {
                model::skill::effects::SkillEffect::RunAway { chance, .. } => Some(*chance),
                _ => None,
            })
            .collect();
        assert_eq!(chances.len(), 1, "sub level {}", skill.sub_level);
        best_chance = best_chance.max(chances[0]);
    }
    assert!(best_chance > 30);
}

// --- Durations and chances of the skills of monsters -------------------------

/// The values on which the C4-format skill data and aCis agree.
#[test]
fn monster_skills_have_the_durations_and_chances_of_the_official_data() {
    let world = real_world();
    let seconds = |id: i32, level: i32| skill_by_id(&world, id, level).unwrap().abnormal_time;
    for id in [4173, 4174, 4175, 4176, 4211, 4212, 4213, 4214] {
        assert_eq!((seconds(id, 1), seconds(id, 12)), (60, 60), "skill {id}");
    }
    for id in [
        4183, 4184, 4199, 4200, 4577, 4580, 4586, 4587, 4592, 4593, 4594,
    ] {
        let by_level = [1, 2, 3, 4, 12].map(|level| seconds(id, level));
        assert_eq!(by_level, [5, 10, 10, 15, 15], "skill {id}");
    }
    assert_eq!(
        [1, 2, 3, 4, 5].map(|level| seconds(4038, level)),
        [5, 10, 10, 15, 15]
    );
    assert_eq!([1, 2, 3].map(|level| seconds(4119, level)), [5, 10, 15]);
    for id in [4028, 4029, 4030, 4031, 4074] {
        assert_eq!(seconds(id, 1), 1200, "skill {id}");
    }
    for id in [4575, 4585, 4588, 4595] {
        assert_eq!(seconds(id, 1), 120, "skill {id}");
    }
    for (id, chance) in [(4117, 50), (4118, 25), (4189, 30), (4205, 30)] {
        assert_eq!(
            skill_by_id(&world, id, 1).unwrap().activate_rate,
            chance,
            "skill {id}"
        );
    }
    for id in [65, 1092, 1169] {
        let strength =
            [1, 3, 4, 7, 10].map(|level| skill_by_id(&world, id, level).unwrap().abnormal_level);
        assert_eq!(strength, [1, 1, 2, 3, 4], "skill {id}");
    }
}
