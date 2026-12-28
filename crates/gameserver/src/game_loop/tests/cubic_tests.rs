//! Cubics: summoning them with the real skills, when they act and on whom, their
//! damage, and how long they stay.

use super::*;

use crate::game_loop::skills::cubic::{
    ActiveCubic, Cubics, on_owner_attack, on_owner_leave_world, remove_cubic, summon_cubic,
};
use crate::model::skill::effects::{CubicChances, SkillEffect};

const OWNER: i32 = 9911;
const CID: u32 = 1;
const FOE: i32 = NPC_OID + 20;

const STORM_CUBIC: i32 = 1;
const VAMPIRIC_CUBIC: i32 = 2;
const LIFE_CUBIC: i32 = 3;
const VIPER_CUBIC: i32 = 4;
const POLTERGEIST_CUBIC: i32 = 5;

const NEVER: CubicChances = CubicChances {
    attack: 0,
    heal: [0; 3],
};
const ALWAYS: CubicChances = CubicChances {
    attack: 100,
    heal: [100; 3],
};

const TICKS_PER_SECOND: u64 = 10;

fn cubic_world() -> (World, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, ..) = test_world();
    world.data = dist::game_data_owned();
    world.id_pool = 900_000_000..900_001_000;
    let mut rx = ingame_player_access(&mut world, CID, OWNER, 0);
    set_hp(&mut world, OWNER, 1_000.0, 1_000);
    let vitals = world.objects.get_component_mut::<Vitals>(&OWNER).unwrap();
    (vitals.max_mp, vitals.cur_mp) = (10_000, 10_000.0);
    drain(&mut rx);
    (world, rx)
}

fn add_foe(world: &mut World) {
    let pos = *world.objects.get_component::<Position>(&OWNER).unwrap();
    add_test_npc(world, FOE, 20001, "Monster", 20, pos.x + 30, pos.y, pos.z);
    set_hp(world, FOE, 1e6, 1_000_000);
}

fn set_hp(world: &mut World, oid: i32, cur_hp: f64, max_hp: i32) {
    let vitals = world.objects.get_component_mut::<Vitals>(&oid).unwrap();
    (vitals.max_hp, vitals.cur_hp) = (max_hp, cur_hp);
}

fn cubics(world: &World) -> Vec<ActiveCubic> {
    world
        .objects
        .get_component::<Cubics>(&OWNER)
        .map_or_else(Vec::new, |c| c.0.clone())
}

fn cubic_ids(world: &World) -> Vec<i32> {
    cubics(world).iter().map(|c| c.id).collect()
}

fn uses(world: &World) -> i32 {
    cubics(world)[0].uses
}

fn cast_summon_skill(world: &mut World, skill_id: i32, level: i32) {
    let skill = skill_by_id(world, skill_id, level).unwrap();
    if skill.item_consume_id > 0 {
        inventory::add_inventory_item(world, OWNER, skill.item_consume_id, 100).unwrap();
    }
    let book = world
        .objects
        .get_component_mut::<SkillBook>(&OWNER)
        .unwrap();
    book.0.insert(skill_id, level);
    handle_request_magic_skill_use(world, CID, &magic_skill_use_body(skill_id, false));
    assert!(
        world.objects.has_component::<Casting>(&OWNER),
        "skill {skill_id} is refused"
    );
    advance_ticks(world, 100);
}

// --- Summoning -------------------------------------------------------------

/// The skill summons a cubic of its own level, with its own chance to act.
#[test]
fn a_cubic_skill_summons_a_cubic_of_its_level() {
    for (skill_id, level, cubic_id, attack_percent) in [
        (10, 1, STORM_CUBIC, 12),
        (10, 5, STORM_CUBIC, 12),
        (22, 3, VAMPIRIC_CUBIC, 8),
        (33, 8, POLTERGEIST_CUBIC, 30),
        (278, 2, VIPER_CUBIC, 20),
        (449, 4, 9, 50),
    ] {
        let (mut world, _rx) = cubic_world();
        cast_summon_skill(&mut world, skill_id, level);
        let [cubic] = cubics(&world)[..] else {
            panic!("skill {skill_id} level {level} summons nothing");
        };
        assert_eq!((cubic.id, cubic.level), (cubic_id, level));
        assert_eq!(cubic.chances.attack, attack_percent, "skill {skill_id}");
    }
}

/// Every level of every cubic skill has its cubic in the datapack.
#[test]
fn every_cubic_skill_level_has_a_template() {
    let data = dist::game_data_owned();
    let mut checked = 0;
    for id in 1..10_000 {
        for level in 1..=20 {
            let Some(skill) = data.skill_data.get(id, level) else {
                break;
            };
            for effect in &skill.effects {
                if let SkillEffect::SummonCubic {
                    cubic_id,
                    cubic_level,
                    ..
                } = effect
                {
                    let template = data.cubic_data.get(*cubic_id, *cubic_level);
                    let template = template.unwrap_or_else(|| panic!("skill {id} level {level}"));
                    for cubic_skill in &template.skills {
                        let (id, level) = (cubic_skill.skill_id, cubic_skill.skill_level);
                        assert!(
                            data.skill_data.get(id, level).is_some(),
                            "{id} level {level}"
                        );
                    }
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 80, "{checked}");
}

/// The Life Cubic for Beginners heals 68 HP and stays an hour, as on official C4.
#[test]
fn the_beginner_cubic_is_weaker_and_stays_longer() {
    let (mut world, _rx) = cubic_world();
    let skill = skill_by_id(&world, 4338, 1).unwrap();
    effects::apply_skill_effects(&mut world, OWNER, OWNER, &skill);
    let cubic = cubics(&world)[0];
    assert_eq!((cubic.id, cubic.level), (LIFE_CUBIC, 20));
    assert_eq!(cubic.chances.heal, [13, 33, 53]);
    assert_eq!(cubic.expires_at_tick - world.tick, 3_600 * TICKS_PER_SECOND);
    set_hp(&mut world, OWNER, 100.0, 1_000);
    world.force_rolls([52]);
    advance_ticks(&mut world, 10 * TICKS_PER_SECOND);
    assert_eq!(hp_of(&world, OWNER), 168.0);
}

/// Cubic Mastery (143) lets a second cubic sit beside the first instead of
/// taking its place; at the cap the oldest goes.
#[test]
fn cubic_mastery_raises_the_cubic_allowance() {
    let (mut world, _rx) = cubic_world();
    summon_cubic(&mut world, OWNER, STORM_CUBIC, 1, NEVER);
    summon_cubic(&mut world, OWNER, VAMPIRIC_CUBIC, 1, NEVER);
    assert_eq!(
        cubic_ids(&world),
        [VAMPIRIC_CUBIC],
        "one cubic without the mastery"
    );

    let mut mods = world
        .objects
        .get_component::<model::components::stats::StatModifiers>(&OWNER)
        .cloned()
        .unwrap_or_default();
    mods.add.insert(model::stats::Stat::MaxCubic, 2.0);
    world.objects.add_components(&OWNER, mods);
    summon_cubic(&mut world, OWNER, STORM_CUBIC, 1, NEVER);
    assert_eq!(cubic_ids(&world), [VAMPIRIC_CUBIC, STORM_CUBIC]);
    summon_cubic(&mut world, OWNER, LIFE_CUBIC, 1, NEVER);
    assert_eq!(
        cubic_ids(&world),
        [STORM_CUBIC, LIFE_CUBIC],
        "the oldest makes room"
    );
}

#[test]
fn a_cubic_is_not_a_world_object() {
    let (mut world, _rx) = cubic_world();
    let count = |world: &mut World| npc_oids_where(world, |_| true).len();
    let before = count(&mut world);
    summon_cubic(&mut world, OWNER, STORM_CUBIC, 1, NEVER);
    assert_eq!(count(&mut world), before);
}

/// The same cubic again takes the place of the old one, unless it is weaker.
#[test]
fn a_recast_replaces_the_cubic_but_never_with_a_weaker_one() {
    let (mut world, _rx) = cubic_world();
    summon_cubic(&mut world, OWNER, STORM_CUBIC, 1, NEVER);
    summon_cubic(&mut world, OWNER, STORM_CUBIC, 3, NEVER);
    summon_cubic(&mut world, OWNER, STORM_CUBIC, 2, NEVER);
    let levels: Vec<i32> = cubics(&world).iter().map(|c| c.level).collect();
    assert_eq!(levels, [3]);
}

// --- When an attack cubic acts ---------------------------------------------

/// A real attack brings the cubic in, at the chance of its skill. Standing next
/// to a selected target does not.
#[test]
fn an_attack_cubic_acts_when_its_owner_attacks() {
    let (mut world, _rx) = cubic_world();
    add_foe(&mut world);
    summon_cubic(&mut world, OWNER, STORM_CUBIC, 1, ALWAYS);
    handle_action(&mut world, CID, &action_body(FOE, 0));
    advance_world(&mut world, 600);
    assert_eq!(uses(&world), 0, "a selected target is not enough");

    // The monster may have walked away meanwhile.
    handle_attack_request(&mut world, CID, &attack_request_body(FOE));
    for _ in 0..200 {
        if uses(&world) > 0 {
            break;
        }
        advance_world(&mut world, 1);
    }
    assert_eq!(uses(&world), 1);
}

/// A harmful skill counts as an attack, a helpful one and one that strikes all
/// around the owner do not.
#[test]
fn an_attack_cubic_acts_on_a_harmful_skill() {
    const WIND_STRIKE: i32 = 1177;
    const BATTLE_HEAL: i32 = 1015;
    const BLAZING_CIRCLE: i32 = 1171;
    for (skill_id, expected_uses) in [(WIND_STRIKE, 1), (BATTLE_HEAL, 0), (BLAZING_CIRCLE, 0)] {
        let (mut world, _rx) = cubic_world();
        add_foe(&mut world);
        summon_cubic(&mut world, OWNER, STORM_CUBIC, 1, ALWAYS);
        let book = world
            .objects
            .get_component_mut::<SkillBook>(&OWNER)
            .unwrap();
        book.0.insert(skill_id, 1);
        let target = if skill_id == BATTLE_HEAL { OWNER } else { FOE };
        handle_action(&mut world, CID, &action_body(target, 0));
        handle_request_magic_skill_use(&mut world, CID, &magic_skill_use_body(skill_id, false));
        assert!(
            world.objects.has_component::<Casting>(&OWNER),
            "skill {skill_id}"
        );
        advance_ticks(&mut world, 80);
        assert_eq!(uses(&world), expected_uses, "skill {skill_id}");
    }
}

/// The chance is rolled at each attack, and a use starts the delay. After
/// `maxCount` uses the cubic stays, with a delay 5 times longer.
#[test]
fn a_cubic_waits_its_delay_and_tires_after_its_count() {
    let (mut world, _rx) = cubic_world();
    add_foe(&mut world);
    let skill_chance = CubicChances {
        attack: 12,
        heal: [0; 3],
    };
    summon_cubic(&mut world, OWNER, STORM_CUBIC, 1, skill_chance);
    let attack = |world: &mut World, roll: i32| {
        world.force_rolls([roll]);
        on_owner_attack(world, OWNER, FOE);
        world.clear_forced_rolls();
        uses(world)
    };
    assert_eq!(attack(&mut world, 12), 0, "12 of 100 fails");
    assert_eq!(attack(&mut world, 11), 1);
    world.tick += 99;
    assert_eq!(attack(&mut world, 0), 1, "the 10 s are not over");
    world.tick += 1;
    assert_eq!(attack(&mut world, 0), 2);

    let set_uses = |world: &mut World, uses: i32| {
        world.objects.get_component_mut::<Cubics>(&OWNER).unwrap().0[0].uses = uses;
    };
    set_uses(&mut world, 29);
    world.tick += 100;
    assert_eq!(attack(&mut world, 0), 30);
    world.tick += 499;
    assert_eq!(attack(&mut world, 0), 30);
    world.tick += 1;
    assert_eq!(attack(&mut world, 0), 31, "still there");
}

/// Damage cubics spare a target below 33 % HP that has 1000 HP or less; those
/// that poison or weaken want more than 80 % or 4000.
#[test]
fn a_cubic_spares_a_weak_target() {
    let acts = |cubic_id: i32, cur_hp: f64, max_hp: i32| {
        let (mut world, _rx) = cubic_world();
        add_foe(&mut world);
        set_hp(&mut world, FOE, cur_hp, max_hp);
        summon_cubic(&mut world, OWNER, cubic_id, 1, ALWAYS);
        on_owner_attack(&mut world, OWNER, FOE);
        uses(&world) == 1
    };
    assert!(acts(STORM_CUBIC, 340.0, 1_000));
    assert!(!acts(STORM_CUBIC, 330.0, 1_000));
    assert!(acts(STORM_CUBIC, 1_001.0, 100_000));
    for cubic_id in [VIPER_CUBIC, POLTERGEIST_CUBIC] {
        assert!(acts(cubic_id, 810.0, 1_000));
        assert!(!acts(cubic_id, 800.0, 1_000));
        assert!(acts(cubic_id, 4_001.0, 100_000));
    }
    // The HP of the owner does not matter.
    let (mut world, _rx) = cubic_world();
    add_foe(&mut world);
    set_hp(&mut world, OWNER, 10.0, 1_000);
    summon_cubic(&mut world, OWNER, VIPER_CUBIC, 1, ALWAYS);
    on_owner_attack(&mut world, OWNER, FOE);
    assert_eq!(uses(&world), 1);
}

/// Poltergeist Cubic picks one of its three debuffs at random.
#[test]
fn a_cubic_with_several_skills_picks_one_at_random() {
    for (picked, debuff) in [(0, 4053), (1, 4054), (2, 4055)] {
        let (mut world, _rx) = cubic_world();
        add_foe(&mut world);
        summon_cubic(&mut world, OWNER, POLTERGEIST_CUBIC, 1, ALWAYS);
        // The chance, the skill, then a debuff that always lands.
        world.force_rolls([0, picked].into_iter().chain([0; 8]));
        on_owner_attack(&mut world, OWNER, FOE);
        assert_eq!(all_buff_ids(&world, FOE), [debuff]);
    }
}

// --- What it does ----------------------------------------------------------

/// The debuff chance of a cubic uses the power of its template as magic attack.
#[test]
fn a_cubic_debuffs_with_its_own_magic_attack() {
    let (mut world, _rx) = cubic_world();
    summon_cubic(&mut world, OWNER, STORM_CUBIC, 8, ALWAYS);
    let cubic_oid = cubics(&world)[0].caster_oid;
    assert_eq!(effects::caster_m_atk(&world, cubic_oid), 1975.0);
}

/// Damage is 91 · power / mDef: no part of the owner's magic attack, no random
/// spread, no critical and no level resist. The owner gets the hate.
#[test]
fn the_damage_of_a_cubic_depends_only_on_its_power() {
    let (mut world, _rx) = cubic_world();
    add_foe(&mut world);
    let m_def = 500.0;
    let foe_stats = world
        .objects
        .get_component_mut::<CombatStats>(&FOE)
        .unwrap();
    foe_stats.m_def = m_def;
    for (level, power, owner_m_atk) in [(1, 436.0, 1.0), (1, 436.0, 5_000.0), (8, 2399.0, 1.0)] {
        summon_cubic(&mut world, OWNER, STORM_CUBIC, level, ALWAYS);
        let stats = world
            .objects
            .get_component_mut::<CombatStats>(&OWNER)
            .unwrap();
        (stats.m_atk, stats.m_crit_hit) = (owner_m_atk, 1_000.0);
        let before = hp_of(&world, FOE);
        world.force_rolls([0; 6]);
        on_owner_attack(&mut world, OWNER, FOE);
        world.clear_forced_rolls();
        assert_eq!(before - hp_of(&world, FOE), (91.0 * power / m_def).trunc());
    }
    let hated: Vec<i32> = world
        .objects
        .get_component::<model::npc::AggroList>(&FOE)
        .unwrap()
        .0
        .keys()
        .copied()
        .collect();
    assert_eq!(hated, [OWNER]);
}

/// Vampiric Cubic heals its owner by 40 % of the damage.
#[test]
fn a_vampiric_cubic_heals_its_owner() {
    let (mut world, _rx) = cubic_world();
    add_foe(&mut world);
    set_hp(&mut world, OWNER, 10.0, 1_000_000);
    summon_cubic(&mut world, OWNER, VAMPIRIC_CUBIC, 1, ALWAYS);
    on_owner_attack(&mut world, OWNER, FOE);
    let damage = 1e6 - hp_of(&world, FOE);
    assert!(damage > 10.0, "{damage}");
    let healed = hp_of(&world, OWNER) - 10.0;
    assert!((healed - damage * 0.4).abs() < 1.0, "{healed} of {damage}");
}

/// The poison of a cubic is the work of its owner, even when a new cubic has
/// taken the place of the old one.
#[test]
fn the_owner_gets_the_credit_for_the_poison() {
    let (mut world, _rx) = cubic_world();
    add_foe(&mut world);
    summon_cubic(&mut world, OWNER, VIPER_CUBIC, 1, ALWAYS);
    world.force_rolls([0; 8]);
    on_owner_attack(&mut world, OWNER, FOE);
    world.clear_forced_rolls();
    assert_eq!(all_buff_ids(&world, FOE), [4052]);
    summon_cubic(&mut world, OWNER, VIPER_CUBIC, 2, NEVER);
    advance_ticks(&mut world, 40);
    assert!(hp_of(&world, FOE) < 1e6);
    let aggro = world
        .objects
        .get_component::<model::npc::AggroList>(&FOE)
        .unwrap();
    assert_eq!(aggro.0.keys().copied().collect::<Vec<i32>>(), [OWNER]);
}

// --- Life Cubic ------------------------------------------------------------

/// It looks every 10 s and leaves an owner above 90 % HP alone. The chance
/// depends on how much is missing.
#[test]
fn a_life_cubic_heals_by_chances_that_grow_with_the_wounds() {
    let chances = CubicChances {
        attack: 0,
        heal: [13, 33, 53],
    };
    let healed = |hp_percent: f64, roll: i32| {
        let (mut world, _rx) = cubic_world();
        summon_cubic(&mut world, OWNER, LIFE_CUBIC, 1, chances);
        set_hp(&mut world, OWNER, hp_percent * 100.0, 10_000);
        advance_ticks(&mut world, 10 * TICKS_PER_SECOND - 1);
        assert_eq!(uses(&world), 0);
        world.force_rolls([roll]);
        advance_ticks(&mut world, 1);
        hp_of(&world, OWNER) - hp_percent * 100.0
    };
    assert_eq!(healed(91.0, 0), 0.0);
    for (hp_percent, chance) in [(90.0, 13), (60.0, 33), (30.0, 53)] {
        assert_eq!(healed(hp_percent, chance), 0.0, "{hp_percent} %");
        assert_eq!(healed(hp_percent, chance - 1), 201.0, "{hp_percent} %");
    }
}

/// In a party the two most wounded members decide the chance together, and the
/// lower one is healed.
#[test]
fn a_life_cubic_heals_the_most_wounded_of_the_party() {
    let (mut world, _rx) = cubic_world();
    let _mate_rx = ingame_player_access(&mut world, 2, 9912, 0);
    make_party(
        &mut world,
        &[OWNER, 9912],
        model::party::LootRule::FindersKeepers,
    );
    let chances = CubicChances {
        attack: 0,
        heal: [100, 0, 0],
    };
    summon_cubic(&mut world, OWNER, LIFE_CUBIC, 1, chances);
    set_hp(&mut world, OWNER, 10_000.0, 10_000);
    // 50 % and 100 % make 75 %.
    set_hp(&mut world, 9912, 5_000.0, 10_000);
    advance_ticks(&mut world, 10 * TICKS_PER_SECOND);
    assert_eq!(hp_of(&world, 9912), 5_201.0);
    assert_eq!(hp_of(&world, OWNER), 10_000.0);
}

// --- Its end ---------------------------------------------------------------

#[test]
fn a_cubic_disappears_after_its_duration() {
    for cubic_id in [STORM_CUBIC, LIFE_CUBIC] {
        let (mut world, _rx) = cubic_world();
        summon_cubic(&mut world, OWNER, cubic_id, 1, NEVER);
        advance_ticks(&mut world, 900 * TICKS_PER_SECOND - 1);
        assert_eq!(cubic_ids(&world), [cubic_id]);
        advance_ticks(&mut world, 1);
        assert!(cubics(&world).is_empty());
    }
}

/// The timer of a replaced cubic does not end the new one.
#[test]
fn a_recast_starts_a_new_duration() {
    let (mut world, _rx) = cubic_world();
    summon_cubic(&mut world, OWNER, STORM_CUBIC, 1, NEVER);
    advance_ticks(&mut world, 500 * TICKS_PER_SECOND);
    summon_cubic(&mut world, OWNER, STORM_CUBIC, 1, NEVER);
    advance_ticks(&mut world, 899 * TICKS_PER_SECOND);
    assert_eq!(cubic_ids(&world), [STORM_CUBIC]);
}

/// Death, logout and removal all end the cubic and free its caster entity.
#[test]
fn a_cubic_and_its_entity_end_with_the_owner() {
    type End = fn(&mut World);
    let ends: [(&str, End); 3] = [
        ("death", |world| {
            combat::death::player_do_die(world, OWNER, OWNER)
        }),
        ("logout", |world| on_owner_leave_world(world, OWNER)),
        ("removal", |world| remove_cubic(world, OWNER, STORM_CUBIC)),
    ];
    for (name, end) in ends {
        let (mut world, _rx) = cubic_world();
        summon_cubic(&mut world, OWNER, STORM_CUBIC, 1, NEVER);
        let entity = cubics(&world)[0].caster_oid;
        assert!(world.objects.has_component::<CombatStats>(&entity));
        end(&mut world);
        assert!(cubics(&world).is_empty(), "{name}");
        assert!(
            !world.objects.has_component::<CombatStats>(&entity),
            "{name}"
        );
    }
}

/// The cubic borrows the **level** of its owner for resist checks.
#[test]
fn the_cubic_borrows_its_owners_level() {
    let (mut world, _rx) = cubic_world();
    summon_cubic(&mut world, OWNER, STORM_CUBIC, 1, NEVER);
    let entity = cubics(&world)[0].caster_oid;
    let owner_level = world.objects.get_component::<Player>(&OWNER).unwrap().level;
    assert_eq!(
        effects::creature_level_for_test(&world, entity),
        owner_level
    );
}

/// A cubic must reach other players' clients: `CharInfo` carries the id list,
/// and it was hard-coded to zero before this slice — the same shape as the
/// abnormal-visual bug G19 found.
#[test]
fn char_info_carries_the_cubic_ids() {
    let (mut world, _rx) = cubic_world();
    summon_cubic(&mut world, OWNER, STORM_CUBIC, 1, NEVER);

    let v = model::PlayerView::of(&world.objects, OWNER).unwrap();
    let state = crate::game_loop::character::player_info::char_info_state(&world, OWNER);
    assert_eq!(
        state.cubics,
        vec![STORM_CUBIC],
        "the live state lists the cubic"
    );
    let with = crate::network::server_packets::char_info(&v, &state);
    let without = crate::network::server_packets::char_info(
        &v,
        &crate::network::server_packets::CharInfoState {
            cubics: Vec::new(),
            ..crate::game_loop::character::player_info::char_info_state(&world, OWNER)
        },
    );
    assert_eq!(
        with.len(),
        without.len() + 2,
        "one cubic adds exactly one short to the packet"
    );
}
