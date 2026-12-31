//! Skill rules that follow the official C4 server or aCis, tested with the real skills:
//! charges, HP bonuses, area targets, costs and times.

use super::*;
use crate::model::ShotType;
use crate::model::components::stats::StatModifiers;
use crate::model::movement::Position as Side;
use crate::model::skill::effects::SkillEffect;
use crate::model::stats::{BaseStat, Stat};
use crate::network::server_packets::sm_ids;

const CASTER: i32 = 6101;
const CASTER_CLIENT: u32 = 1;
const VICTIM: i32 = 6102;
const VICTIM_CLIENT: u32 = 2;

const LONG_SWORD: i32 = 2;
const DAGGER: i32 = 10;
const SHORT_BOW: i32 = 13;
const WOODEN_ARROW: i32 = 17;
const DUAL_SWORDS: i32 = 2525;
const SPIKED_GLOVES: i32 = 253;

/// Rolls so high that no critical, block or resist succeeds. The first roll of
/// every hit is the magic critical one.
const NOTHING_SUCCEEDS: [i32; 40] = [999_999; 40];

struct Duel {
    world: World,
    caster_rx: UnboundedReceiver<bytes::Bytes>,
    _victim_rx: UnboundedReceiver<bytes::Bytes>,
}

/// A caster with full HP and MP who has learned `skill`, 30 units west of the victim. The
/// victim is flagged and looks away.
fn duel(weapon: i32, skill: (i32, i32)) -> Duel {
    let (mut world, ..) = test_world();
    world.data = dist::game_data_owned();
    world.id_pool = 900_000_000..900_001_000;
    let mut caster_rx = ingame_player_access(&mut world, CASTER_CLIENT, CASTER, 0);
    let victim_rx = ingame_player_access(&mut world, VICTIM_CLIENT, VICTIM, 0);
    grant_and_equip(&mut world, CASTER, CASTER_CLIENT, weapon);
    zero_random_damage(&mut world, CASTER);
    learn(&mut world, skill);
    let caster_pos = *world.objects.get_component::<Position>(&CASTER).unwrap();
    let victim_pos = world
        .objects
        .get_component_mut::<Position>(&VICTIM)
        .unwrap();
    *victim_pos = Position {
        x: caster_pos.x + 30,
        heading: 0,
        ..caster_pos
    };
    for oid in [CASTER, VICTIM] {
        set_hp(&mut world, oid, 50_000.0, 100_000);
        let vitals = world.objects.get_component_mut::<Vitals>(&oid).unwrap();
        (vitals.max_mp, vitals.cur_mp) = (10_000, 10_000.0);
    }
    pvp_flag(&mut world, VICTIM);
    handle_action(&mut world, CASTER_CLIENT, &action_body(VICTIM, 0));
    drain(&mut caster_rx);
    Duel {
        world,
        caster_rx,
        _victim_rx: victim_rx,
    }
}

fn learn(world: &mut World, (id, level): (i32, i32)) {
    let book = world
        .objects
        .get_component_mut::<SkillBook>(&CASTER)
        .unwrap();
    book.0.insert(id, level);
}

fn set_hp(world: &mut World, oid: i32, cur_hp: f64, max_hp: i32) {
    let vitals = world.objects.get_component_mut::<Vitals>(&oid).unwrap();
    (vitals.max_hp, vitals.cur_hp) = (max_hp, cur_hp);
}

fn set_cp(world: &mut World, oid: i32, cp: f64) {
    let vitals = world
        .objects
        .get_component_mut::<PlayerVitals>(&oid)
        .unwrap();
    (vitals.max_cp, vitals.cur_cp) = (cp as i32, cp);
}

fn set_charges(world: &mut World, charges: i32) {
    world
        .objects
        .get_component_mut::<Player>(&CASTER)
        .unwrap()
        .charges = charges;
}

fn charges(world: &World) -> i32 {
    world
        .objects
        .get_component::<Player>(&CASTER)
        .unwrap()
        .charges
}

fn request(world: &mut World, skill_id: i32) {
    handle_request_magic_skill_use(world, CASTER_CLIENT, &magic_skill_use_body(skill_id, true));
}

/// Casts and waits for the end, with these rolls for the hit.
fn cast(world: &mut World, skill_id: i32, rolls: &[i32]) {
    request(world, skill_id);
    assert!(
        world.objects.has_component::<Casting>(&CASTER),
        "skill {skill_id} is refused"
    );
    world.clear_forced_rolls();
    world.force_rolls(rolls.iter().copied());
    while world.objects.has_component::<Casting>(&CASTER) {
        advance_ticks(world, 1);
    }
    world.clear_forced_rolls();
}

// --- K2: charges -----------------------------------------------------------

/// The fixed cost of the Interlude data is taken by every kind of skill, and
/// with fewer charges the cast is refused at once.
#[test]
fn a_skill_takes_its_charges_or_is_refused() {
    for (skill_id, weapon, cost) in [
        (441, SPIKED_GLOVES, 3),
        (442, DUAL_SWORDS, 5),
        (443, SPIKED_GLOVES, 4),
        (451, DUAL_SWORDS, 2),
        (461, SPIKED_GLOVES, 2),
        (5, DUAL_SWORDS, 3),
    ] {
        let mut duel = duel(weapon, (skill_id, 1));
        set_charges(&mut duel.world, cost - 1);
        request(&mut duel.world, skill_id);
        assert!(
            !duel.world.objects.has_component::<Casting>(&CASTER),
            "skill {skill_id}"
        );
        assert_eq!(charges(&duel.world), cost - 1);
        assert!(has_sm(&drain(&mut duel.caster_rx), sm_ids::NOT_ENOUGH_LUCK));

        set_charges(&mut duel.world, cost + 1);
        cast(&mut duel.world, skill_id, &NOTHING_SUCCEEDS);
        assert_eq!(charges(&duel.world), 1, "skill {skill_id}");
    }
}

/// Sonic Storm, Sonic Buster, Force Burst and Force Storm need charges but keep
/// them, as in aCis. Every target gets the same boost.
#[test]
fn an_energy_skill_without_a_cost_keeps_the_charges() {
    const MOMENTUM_STONE: i32 = 5589;
    for (skill_id, weapon, needed_charges) in [
        (7, LONG_SWORD, 2),
        (9, LONG_SWORD, 2),
        (17, SPIKED_GLOVES, 1),
        (35, SPIKED_GLOVES, 1),
    ] {
        let mut duel = duel(weapon, (skill_id, 1));
        let world = &mut duel.world;
        inventory::add_inventory_item(world, CASTER, MOMENTUM_STONE, 10).unwrap();
        let near_victim = *world.objects.get_component::<Position>(&VICTIM).unwrap();
        let mobs = [NPC_OID + 70, NPC_OID + 71];
        for (mob, x) in mobs.into_iter().zip([10, 20]) {
            let Position { y, z, .. } = near_victim;
            add_test_npc(world, mob, 20001, "Monster", 5, near_victim.x + x, y, z);
            set_hp(world, mob, 50_000.0, 100_000);
        }
        handle_action(world, CASTER_CLIENT, &action_body(mobs[0], 0));

        let damage_with = |world: &mut World, held: i32| {
            set_charges(world, held);
            world
                .objects
                .get_component_mut::<Reuses>(&CASTER)
                .unwrap()
                .0
                .clear();
            let before = mobs.map(|mob| hp_of(world, mob));
            cast(world, skill_id, &NOTHING_SUCCEEDS);
            assert_eq!(charges(world), held, "skill {skill_id}");
            [0, 1].map(|i| before[i] - hp_of(world, mobs[i]))
        };
        let boosted_7 = damage_with(world, 7);
        assert!(boosted_7[0] > 0.0, "skill {skill_id}");
        assert_eq!(
            boosted_7[0], boosted_7[1],
            "skill {skill_id}: both get the full boost"
        );
        // 1 + 0.3·(7 − 1) against 1 + 0.3·(2 − 1).
        let boosted_2 = damage_with(world, 2);
        assert!(
            (boosted_7[0] / boosted_2[0] - 2.8 / 1.3).abs() < 0.01,
            "skill {skill_id}"
        );

        set_charges(world, needed_charges - 1);
        request(world, skill_id);
        assert!(
            !world.objects.has_component::<Casting>(&CASTER),
            "skill {skill_id}"
        );
    }
}

// --- K4: Fatal Counter -----------------------------------------------------

/// Its whole damage grows with the HP the archer has lost, and the HP of the
/// target does not matter: nothing at 90 % HP, ×0.8 at 50 %, ×1.6 at 10 %.
#[test]
fn fatal_counter_grows_with_the_missing_hp_of_the_caster() {
    const FATAL_COUNTER: i32 = 314;
    let damage_at = |caster_hp: f64, victim_hp: f64| {
        let mut duel = duel(SHORT_BOW, (FATAL_COUNTER, 1));
        let world = &mut duel.world;
        inventory::add_inventory_item(world, CASTER, WOODEN_ARROW, 10).unwrap();
        set_cp(world, VICTIM, 0.0);
        set_hp(world, CASTER, caster_hp, 1_000);
        set_hp(world, VICTIM, victim_hp, 100_000);
        cast(world, FATAL_COUNTER, &NOTHING_SUCCEEDS);
        let damage = victim_hp - hp_of(world, VICTIM);
        let p_atk = pcs(world, CASTER).p_atk;
        let unscaled = 70.0 * (p_atk + 2908.0) / pcs(world, VICTIM).p_def;
        damage / unscaled
    };
    let is_near = |a: f64, b: f64| (a - b).abs() < 0.01;
    assert_eq!(damage_at(950.0, 90_000.0), 0.0);
    assert!(is_near(damage_at(500.0, 90_000.0), 0.8));
    assert!(is_near(damage_at(500.0, 30_000.0), 0.8));
    assert!(is_near(damage_at(100.0, 90_000.0), 1.6));
}

// --- Damage of physical skills (aCis) --------------------------------------

/// The damage of one hit from this side, with the pAtk and pDef behind it.
fn hit_from(
    side: Side,
    skill_id: i32,
    weapon: i32,
    has_soulshot: bool,
    rolls: &[i32],
) -> (f64, f64, f64) {
    let mut duel = duel(weapon, (skill_id, 1));
    let world = &mut duel.world;
    inventory::add_inventory_item(world, CASTER, WOODEN_ARROW, 10).unwrap();
    set_cp(world, VICTIM, 0.0);
    set_charges(world, 6);
    let victim = world
        .objects
        .get_component_mut::<Position>(&VICTIM)
        .unwrap();
    victim.heading = match side {
        Side::Back => 0,
        Side::Side => 16_384,
        Side::Front => 32_768,
    };
    if has_soulshot {
        let player = world.objects.get_component_mut::<Player>(&CASTER).unwrap();
        player.charge_shot(ShotType::Soulshots);
    }
    let (p_atk, p_def) = (pcs(world, CASTER).p_atk, pcs(world, VICTIM).p_def);
    cast(world, skill_id, rolls);
    (50_000.0 - hp_of(world, VICTIM), p_atk, p_def)
}

fn power_of(skill_id: i32) -> f64 {
    power_at(skill_id, 1)
}

fn power_at(skill_id: i32, level: i32) -> f64 {
    let skill = dist::skills().get(skill_id, level).unwrap();
    let power = skill.effects.iter().find_map(|effect| match effect {
        SkillEffect::PhysicalAttack { power, .. }
        | SkillEffect::PhysicalAttackHpLink { power, .. }
        | SkillEffect::EnergyAttack { power, .. }
        | SkillEffect::Blow { power, .. } => Some(*power),
        _ => None,
    });
    power.unwrap()
}

fn assert_damage(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= 1.0,
        "{what}: {actual}, expected {expected}"
    );
}

/// `(pAtk + power) · soulshot · 70 / pDef`: the side does not matter and the
/// soulshot multiplies the power too, for a skill without
/// `<soulshotPowerBoost>` as well (Hamstring Shot, 354).
#[test]
fn a_physical_skill_hits_the_same_from_every_side() {
    const POWER_STRIKE: i32 = 3;
    const HAMSTRING_SHOT: i32 = 354;
    for (skill_id, weapon) in [(POWER_STRIKE, LONG_SWORD), (HAMSTRING_SHOT, SHORT_BOW)] {
        for side in [Side::Front, Side::Side, Side::Back] {
            for (has_soulshot, soulshot_mul) in [(false, 1.0), (true, 2.0)] {
                let (damage, p_atk, p_def) =
                    hit_from(side, skill_id, weapon, has_soulshot, &NOTHING_SUCCEEDS);
                let expected = 70.0 * (p_atk + power_of(skill_id)) * soulshot_mul / p_def;
                assert_damage(damage, expected, &format!("{skill_id} {side:?}"));
            }
        }
    }
}

/// A charge skill uses the same formula, times 1 + 0.3 for each charge after the
/// first (6 make 2.5). Dual swords get 2.04 from a soulshot. A critical doubles.
#[test]
fn a_charge_skill_uses_the_same_formula() {
    const DOUBLE_SONIC_SLASH: i32 = 5;
    let mut critical = NOTHING_SUCCEEDS;
    critical[1] = 0;
    for (has_soulshot, rolls, multiplier) in [
        (false, NOTHING_SUCCEEDS, 1.0),
        (true, NOTHING_SUCCEEDS, 2.04),
        (true, critical, 2.04 * 2.0),
    ] {
        let (damage, p_atk, p_def) = hit_from(
            Side::Back,
            DOUBLE_SONIC_SLASH,
            DUAL_SWORDS,
            has_soulshot,
            &rolls,
        );
        let base = 70.0 * (p_atk + power_of(DOUBLE_SONIC_SLASH)) / p_def;
        assert_damage(damage, base * 2.5 * multiplier, "Double Sonic Slash");
    }
}

/// The soulshot of Fatal Counter multiplies the pAtk but not the power.
#[test]
fn a_soulshot_does_not_multiply_the_power_of_fatal_counter() {
    const FATAL_COUNTER: i32 = 314;
    let (damage, p_atk, p_def) = hit_from(
        Side::Back,
        FATAL_COUNTER,
        SHORT_BOW,
        true,
        &NOTHING_SUCCEEDS,
    );
    // The caster is at half HP: ×0.8.
    let expected = 70.0 * (p_atk * 2.0 + power_of(FATAL_COUNTER)) * 0.8 / p_def;
    assert_damage(damage, expected, "Fatal Counter");
}

// --- Backstab and CP -------------------------------------------------------

/// Backstab carries `<dmgDirectlyToHp>`: a victim with full CP loses only HP.
/// Mortal Blow takes the CP first.
#[test]
fn backstab_ignores_the_cp() {
    let losses = |skill_id: i32| {
        let mut duel = duel(DAGGER, (skill_id, 1));
        let world = &mut duel.world;
        set_cp(world, VICTIM, 40_000.0);
        // The second roll lands the blow.
        let rolls: Vec<i32> = [999_999, 0].into_iter().chain(NOTHING_SUCCEEDS).collect();
        cast(world, skill_id, &rolls);
        (
            40_000.0 - pcp(world, VICTIM).cur_cp,
            50_000.0 - hp_of(world, VICTIM),
        )
    };
    let (cp_loss, hp_loss) = losses(BACKSTAB);
    assert!(hp_loss > 100.0, "{hp_loss}");
    assert_eq!(cp_loss, 0.0);
    let (cp_loss, hp_loss) = losses(MORTAL_BLOW);
    assert!(cp_loss > 10.0, "{cp_loss}");
    assert_eq!(hp_loss, 0.0);
}

/// 20 % for charge skills, 25 % for Hurricane Assault, times the STR bonus.
#[test]
fn a_charge_skill_has_its_own_critical_chance() {
    for (skill_id, weapon, percent) in [(5, DUAL_SWORDS, 20.0), (284, SPIKED_GLOVES, 25.0)] {
        let damage_at = |crit_roll: i32| {
            let mut rolls = NOTHING_SUCCEEDS;
            rolls[1] = crit_roll;
            hit_from(Side::Back, skill_id, weapon, false, &rolls).0
        };
        let str_bonus = effects::caster_str_bonus(&duel(weapon, (skill_id, 1)).world, CASTER);
        let threshold = (percent * str_bonus * 10_000.0) as i32;
        let (critical, normal) = (damage_at(threshold - 100), damage_at(threshold + 100));
        assert!(critical > normal * 1.9, "{skill_id}: {critical} {normal}");
    }
}

/// C4 and aCis agree on these powers.
#[test]
fn the_powers_of_sting_and_of_monster_skills_are_the_official_ones() {
    const STING: i32 = 223;
    let (damage, p_atk, p_def) = hit_from(Side::Back, STING, DAGGER, false, &NOTHING_SUCCEEDS);
    assert_damage(damage, 70.0 * (p_atk + 82.0) / p_def, "Sting");
    for (skill_id, level, expected) in [
        (STING, 49, 1218.0),
        (4232, 1, 46.0),
        (4232, 12, 2617.0),
        (4709, 1, 4181.0),
        (4709, 6, 7305.0),
        (4106, 1, 11_000.0),
        (4107, 1, 11_000.0),
        (4112, 1, 22_000.0),
        (4113, 1, 22_000.0),
        (4220, 1, 7224.0),
        (4221, 1, 3000.0),
        (5014, 1, 15_835.0),
        (5014, 3, 16_176.0),
    ] {
        let power = power_at(skill_id, level);
        assert_eq!(power, expected, "{skill_id} level {level}");
    }
}

/// The C4 Cancel formula reads these levels.
#[test]
fn buffs_have_their_magic_level() {
    for (skill_id, level, magic_level) in [
        (1077, 1, 25),
        (1078, 6, 68),
        (1085, 3, 48),
        (1086, 2, 52),
        (1087, 3, 52),
        (1139, 1, 44),
        (1146, 3, 56),
        (1182, 1, 25),
        (1189, 1, 35),
        (1191, 1, 30),
    ] {
        let skill = dist::skills().get(skill_id, level).unwrap();
        assert_eq!(skill.magic_level, magic_level, "{skill_id} level {level}");
    }
}

/// Thunder Storm and Fatal Strike lose damage to a raised shield.
#[test]
fn a_shield_blocks_thunder_storm_and_fatal_strike() {
    const SHORT_SPEAR: i32 = 15;
    const SMALL_SHIELD: i32 = 102;
    let damage_with_shield = |skill_id: i32, block_roll: usize, has_shield: bool| {
        let mut duel = duel(SHORT_SPEAR, (skill_id, 1));
        let world = &mut duel.world;
        set_cp(world, VICTIM, 0.0);
        let victim = world
            .objects
            .get_component_mut::<Position>(&VICTIM)
            .unwrap();
        victim.heading = 32_768;
        if has_shield {
            grant_and_equip(world, VICTIM, VICTIM_CLIENT, SMALL_SHIELD);
            set_hp(world, VICTIM, 50_000.0, 100_000);
        }
        // The shield blocks, but not perfectly.
        let mut rolls = NOTHING_SUCCEEDS;
        rolls[block_roll] = 0;
        rolls[block_roll + 1] = 9_999;
        cast(
            world,
            skill_id,
            if has_shield {
                &rolls
            } else {
                &NOTHING_SUCCEEDS
            },
        );
        50_000.0 - hp_of(world, VICTIM)
    };
    // Thunder Storm also rolls the number of its targets.
    for (skill_id, block_roll) in [(48, 2), (190, 1)] {
        let (blocked, open) = (
            damage_with_shield(skill_id, block_roll, true),
            damage_with_shield(skill_id, block_roll, false),
        );
        assert!(
            0.0 < blocked && blocked < open * 0.95,
            "{skill_id}: {blocked} {open}"
        );
    }
}

/// Each running song adds half the cost: the sixth one of 60 MP costs 210.
#[test]
fn a_sixth_song_costs_210_mp() {
    const SONG_OF_EARTH: i32 = 264;
    let mut duel = duel(LONG_SWORD, (SONG_OF_EARTH, 1));
    let world = &mut duel.world;
    set_level(world, CASTER, 80);
    for song in [265, 266, 267, 268, 269] {
        let skill = skill_by_id(world, song, 1).unwrap();
        effects::apply_skill_effects(world, CASTER, CASTER, &skill);
    }
    let vitals = world.objects.get_component_mut::<Vitals>(&CASTER).unwrap();
    vitals.cur_mp = f64::from(vitals.max_mp);
    let mut last_mp = vitals.cur_mp;
    request(world, SONG_OF_EARTH);
    // MP regenerates meanwhile, so the cost is the largest drop.
    let mut cost: f64 = 0.0;
    while world.objects.has_component::<Casting>(&CASTER) {
        advance_ticks(world, 1);
        let mp = world
            .objects
            .get_component::<Vitals>(&CASTER)
            .unwrap()
            .cur_mp;
        cost = cost.max(last_mp - mp);
        last_mp = mp;
    }
    assert!((205.0..=210.0).contains(&cost), "{cost}");
}

// --- Chance and damage of blows (aCis) -------------------------------------

const MORTAL_BLOW: i32 = 16;
const DEADLY_BLOW: i32 = 263;
const BACKSTAB: i32 = 30;

struct BlowSetup {
    side: Side,
    has_soulshot: bool,
    /// Multiplies the chance, like Focus Death.
    blow_rate: f64,
    height_above_target: i32,
}

const PLAIN_BLOW: BlowSetup = BlowSetup {
    side: Side::Front,
    has_soulshot: false,
    blow_rate: 1.0,
    height_above_target: 0,
};

/// The caster with a dagger, ready for a blow at a victim without CP.
fn blow_duel(skill_id: i32, setup: &BlowSetup) -> Duel {
    let mut duel = duel(DAGGER, (skill_id, 1));
    let world = &mut duel.world;
    set_cp(world, VICTIM, 0.0);
    let victim = world
        .objects
        .get_component_mut::<Position>(&VICTIM)
        .unwrap();
    victim.z -= setup.height_above_target;
    victim.heading = match setup.side {
        Side::Back => 0,
        Side::Side => 16_384,
        Side::Front => 32_768,
    };
    let stats = world
        .objects
        .get_component_mut::<StatModifiers>(&CASTER)
        .unwrap();
    stats.mul.insert(Stat::BlowRate, setup.blow_rate);
    if setup.has_soulshot {
        let player = world.objects.get_component_mut::<Player>(&CASTER).unwrap();
        player.charge_shot(ShotType::Soulshots);
    }
    duel
}

/// Casts the blow with this roll out of 10 000 for its chance.
fn blow_damage_at_roll(skill_id: i32, setup: &BlowSetup, roll: i32) -> f64 {
    let mut duel = blow_duel(skill_id, setup);
    let rolls: Vec<i32> = [999_999, roll]
        .into_iter()
        .chain(NOTHING_SUCCEEDS)
        .collect();
    cast(&mut duel.world, skill_id, &rolls);
    50_000.0 - hp_of(&duel.world, VICTIM)
}

/// The blow lands just below this chance and misses just above it.
fn assert_blow_chance(skill_id: i32, setup: &BlowSetup, percent: f64) {
    let roll = (percent * 100.0) as i32;
    let what = format!("{skill_id} {:?} at {percent} %", setup.side);
    assert!(
        blow_damage_at_roll(skill_id, setup, roll - 2) > 0.0,
        "{what}"
    );
    assert_eq!(
        blow_damage_at_roll(skill_id, setup, roll + 2),
        0.0,
        "{what}"
    );
}

/// Critical rate of the dagger (12) × bonus of the skill × DEX × side × height.
#[test]
fn a_blow_lands_by_weapon_dex_side_and_height() {
    let dex_bonus = {
        let duel = blow_duel(MORTAL_BLOW, &PLAIN_BLOW);
        effects::base_stat_bonus(&duel.world, CASTER, BaseStat::Dex)
    };
    // `blowChance` 20 is a bonus of 200 %, which triples the rate.
    let on_level_ground = 12.0 * 3.0 * dex_bonus * 1.1;
    for skill_id in [MORTAL_BLOW, DEADLY_BLOW] {
        for (side, side_mul) in [(Side::Front, 1.0), (Side::Side, 1.1), (Side::Back, 1.3)] {
            let setup = BlowSetup { side, ..PLAIN_BLOW };
            assert_blow_chance(skill_id, &setup, on_level_ground * side_mul);
        }
    }
    let from_above = BlowSetup {
        height_above_target: 25,
        ..PLAIN_BLOW
    };
    assert_blow_chance(MORTAL_BLOW, &from_above, on_level_ground * 1.3 / 1.1);
    let buffed = BlowSetup {
        blow_rate: 5.0,
        ..PLAIN_BLOW
    };
    assert_blow_chance(MORTAL_BLOW, &buffed, 80.0);
}

/// Backstab has no cap from behind, and 3 % from the front whatever the buffs.
#[test]
fn backstab_rarely_lands_from_the_front() {
    let behind = BlowSetup {
        side: Side::Back,
        blow_rate: 5.0,
        ..PLAIN_BLOW
    };
    assert!(blow_damage_at_roll(BACKSTAB, &behind, 9_999) > 0.0);
    let front = BlowSetup {
        side: Side::Front,
        ..behind
    };
    assert_blow_chance(BACKSTAB, &front, 3.0);
}

/// The soulshot doubles the pAtk only, but adds half the power to a Backstab.
/// The side adds 5 % or 20 % of the damage without that extra half.
#[test]
fn the_damage_of_a_blow_depends_on_soulshot_and_side() {
    for skill_id in [MORTAL_BLOW, BACKSTAB] {
        for (side, side_share) in [(Side::Side, 0.05), (Side::Back, 0.2)] {
            for has_soulshot in [false, true] {
                let setup = BlowSetup {
                    side,
                    has_soulshot,
                    ..PLAIN_BLOW
                };
                let world = blow_duel(skill_id, &setup).world;
                let (p_atk, p_def) = (pcs(&world, CASTER).p_atk, pcs(&world, VICTIM).p_def);
                let power = power_of(skill_id);
                let base = p_atk * if has_soulshot { 2.0 } else { 1.0 } + power;
                let extra = if has_soulshot && skill_id == BACKSTAB {
                    power / 2.0
                } else {
                    0.0
                };
                let expected = 70.0 * (base * (1.0 + side_share) + extra) / p_def;
                let damage = blow_damage_at_roll(skill_id, &setup, 0);
                assert_damage(damage, expected, &format!("{skill_id} {side:?}"));
            }
        }
    }
}

// --- Drains ----------------------------------------------------------------

/// The effect of a drain skill names the share that heals; the damage comes
/// from the power of the skill. Vampiric Touch level 1 heals 40 %.
#[test]
fn a_drain_skill_deals_its_power_and_heals_its_share() {
    const VAMPIRIC_TOUCH: i32 = 1147;
    let mut duel = duel(LONG_SWORD, (VAMPIRIC_TOUCH, 1));
    let world = &mut duel.world;
    set_cp(world, VICTIM, 0.0);
    let skill = world.data.skill_data.get(VAMPIRIC_TOUCH, 1).unwrap();
    let SkillEffect::HpDrain { power, percentage } = skill.effects[0] else {
        panic!("{:?}", skill.effects);
    };
    assert_eq!(percentage, 40.0);
    assert!(power > 10.0, "{power}");
    cast(world, VAMPIRIC_TOUCH, &NOTHING_SUCCEEDS);
    let damage = 50_000.0 - hp_of(world, VICTIM);
    let healed = hp_of(world, CASTER) - 50_000.0;
    let skill = skill_by_id(world, VAMPIRIC_TOUCH, 1).unwrap();
    let dark_bonus = effects::attribute_mod(world, CASTER, VICTIM, &skill);
    let (m_atk, m_def) = (pcs(world, CASTER).m_atk, pcs(world, VICTIM).m_def);
    let expected = 91.0 * m_atk.sqrt() * power * dark_bonus / m_def;
    assert!(
        (damage - expected).abs() <= 1.0,
        "{damage}, expected {expected}"
    );
    assert!(
        (healed - damage * 0.4).abs() <= 1.0,
        "healed {healed} of {damage}"
    );
}

/// Death Link grows with the HP the caster has lost, like Fatal Counter: ×0.8
/// at half HP, nothing left of it at 90 %.
#[test]
fn death_link_needs_a_wounded_caster() {
    const DEATH_LINK: i32 = 1159;
    let damage_at = |caster_hp: f64| {
        let mut duel = duel(LONG_SWORD, (DEATH_LINK, 1));
        let world = &mut duel.world;
        set_cp(world, VICTIM, 0.0);
        set_hp(world, CASTER, caster_hp, 1_000);
        cast(world, DEATH_LINK, &NOTHING_SUCCEEDS);
        50_000.0 - hp_of(world, VICTIM)
    };
    assert_eq!(damage_at(950.0), 0.0);
    let (at_half, at_tenth) = (damage_at(500.0), damage_at(100.0));
    assert!(
        (at_tenth / at_half - 2.0).abs() < 0.05,
        "{at_half} {at_tenth}"
    );
}

// --- Who an area skill hits ------------------------------------------------

/// Range 500, 200 around the target, limit 5 to 16.
const FLAME_STRIKE: i32 = 1181;

fn add_mobs(world: &mut World, count: i32, x: i32) -> Vec<i32> {
    let start = *world.objects.get_component::<Position>(&CASTER).unwrap();
    let first = world.next_npc_object_id.max(NPC_OID + 80);
    let mobs: Vec<i32> = (first..first + count).collect();
    for &mob in &mobs {
        add_test_npc(
            world,
            mob,
            20001,
            "Monster",
            20,
            start.x + x,
            start.y,
            start.z,
        );
        set_hp(world, mob, 1e6, 1_000_000);
    }
    mobs
}

/// An area skill hits the creatures that were there at the launch, even if they
/// walk away before the effect, and nobody who comes in after it.
#[test]
fn the_targets_of_an_area_skill_are_chosen_at_the_launch() {
    let mut duel = duel(LONG_SWORD, (FLAME_STRIKE, 1));
    let world = &mut duel.world;
    let start = *world.objects.get_component::<Position>(&CASTER).unwrap();
    let [main, leaver, comer] = [100, 130, 3_000].map(|x| add_mobs(world, 1, x)[0]);
    handle_action(world, CASTER_CLIENT, &action_body(main, 0));
    request(world, FLAME_STRIKE);
    while !world
        .objects
        .get_component::<Casting>(&CASTER)
        .unwrap()
        .0
        .launched
    {
        advance_ticks(world, 1);
    }
    world
        .objects
        .get_component_mut::<Position>(&leaver)
        .unwrap()
        .x += 700;
    world
        .objects
        .get_component_mut::<Position>(&comer)
        .unwrap()
        .x = start.x + 120;
    advance_ticks(world, 30);
    let is_hit = |mob: i32| hp_of(world, mob) < 1e6;
    assert_eq!([main, leaver, comer].map(is_hit), [true, true, false]);
}

/// The limit counts monsters only, and the main target comes on top. With a
/// limit of 5 the skill hits the main target, 4 more monsters and every player.
#[test]
fn the_limit_of_an_area_skill_counts_only_monsters() {
    let mut duel = duel(LONG_SWORD, (FLAME_STRIKE, 1));
    let world = &mut duel.world;
    let mobs = add_mobs(world, 9, 100);
    let start = *world.objects.get_component::<Position>(&CASTER).unwrap();
    let players: Vec<i32> = (6_200..6_208).collect();
    let _receivers: Vec<_> = players
        .iter()
        .map(|&oid| {
            let receiver = ingame_player_access(world, oid as u32, oid, 0);
            let pos = world.objects.get_component_mut::<Position>(&oid).unwrap();
            *pos = Position {
                x: start.x + 110,
                ..start
            };
            set_hp(world, oid, 1e6, 1_000_000);
            set_cp(world, oid, 0.0);
            pvp_flag(world, oid);
            receiver
        })
        .collect();
    handle_action(world, CASTER_CLIENT, &action_body(mobs[0], 0));
    // The first roll of the launch is the limit: 5 + 0.
    let rolls: Vec<i32> = [0].into_iter().chain([999_999; 80]).collect();
    cast(world, FLAME_STRIKE, &rolls);
    let count_hit = |oids: &[i32]| oids.iter().filter(|&&oid| hp_of(world, oid) < 1e6).count();
    assert!(hp_of(world, mobs[0]) < 1e6);
    assert_eq!(count_hit(&mobs), 5);
    assert_eq!(count_hit(&players), 8);
}

/// A wall protects from an area skill, as in aCis.
#[test]
fn an_area_skill_does_not_reach_behind_a_wall() {
    let mut duel = duel(LONG_SWORD, (FLAME_STRIKE, 1));
    let world = &mut duel.world;
    install_wall_region(world);
    // The wall is at x 160 to 176.
    for oid in [CASTER, VICTIM] {
        let pos = world.objects.get_component_mut::<Position>(&oid).unwrap();
        (pos.x, pos.y, pos.z) = (20, 100, 0);
    }
    let main = add_mobs(world, 1, 100)[0];
    let behind_the_wall = add_mobs(world, 1, 200)[0];
    let can_see = crate::game_loop::space::sight::can_see;
    assert!(can_see(world, CASTER, main));
    assert!(!can_see(world, CASTER, behind_the_wall) && !can_see(world, main, behind_the_wall));
    handle_action(world, CASTER_CLIENT, &action_body(main, 0));
    cast(world, FLAME_STRIKE, &NOTHING_SUCCEEDS);
    assert!(hp_of(world, main) < 1e6);
    assert_eq!(hp_of(world, behind_the_wall), 1e6);
}

// --- Costs, times and chances ----------------------------------------------

/// Physical skills take their nominal time at attack speed 333 and the effect
/// lands no sooner than 500 ms after the launch.
#[test]
fn a_physical_skill_is_timed_by_attack_speed_333() {
    const POWER_STRIKE: i32 = 3;
    let mut duel = duel(LONG_SWORD, (POWER_STRIKE, 1));
    let world = &mut duel.world;
    set_cp(world, VICTIM, 0.0);
    let hit_time = skill_by_id(world, POWER_STRIKE, 1).unwrap().hit_time;
    world
        .objects
        .get_component_mut::<CombatStats>(&CASTER)
        .unwrap()
        .p_atk_spd = 666;
    request(world, POWER_STRIKE);
    let mut ticks = 0;
    while hp_of(world, VICTIM) == 50_000.0 {
        ticks += 1;
        assert!(ticks < 100);
        advance_ticks(world, 1);
    }
    let expected = (hit_time / 2).max(500) / 100;
    assert!(
        (ticks - expected).abs() <= 1,
        "{ticks} ticks, expected {expected}"
    );
}

/// Spoil: sure up to the level of the skill, then 5 % less a level.
#[test]
fn spoil_gets_harder_by_5_percent_a_level() {
    const SPOIL: i32 = 254;
    let is_spoiled = |level_gap: i32, roll: i32| {
        let mut duel = duel(LONG_SWORD, (SPOIL, 1));
        let world = &mut duel.world;
        let skill_level = skill_by_id(world, SPOIL, 1).unwrap().magic_level;
        let npc_id = 99_100 + level_gap;
        register_npc(world, npc_id, "Monster", skill_level + level_gap);
        let start = *world.objects.get_component::<Position>(&CASTER).unwrap();
        let mob = NPC_OID + 90;
        add_test_npc(
            world,
            mob,
            npc_id,
            "Monster",
            1,
            start.x + 30,
            start.y,
            start.z,
        );
        handle_action(world, CASTER_CLIENT, &action_body(mob, 0));
        cast(world, SPOIL, &[999_999, roll]);
        let npc = world
            .objects
            .get_component::<model::npc::Npc>(&mob)
            .unwrap();
        npc.spoiler_object_id == CASTER
    };
    assert!(is_spoiled(0, 99));
    assert!(is_spoiled(6, 69));
    assert!(!is_spoiled(6, 70));
    assert!(is_spoiled(30, 4));
    assert!(!is_spoiled(30, 5));
}

/// A flagged or red player gets a heal only with Ctrl held.
#[test]
fn helping_a_flagged_player_needs_ctrl() {
    const BATTLE_HEAL: i32 = 1015;
    let mut duel = duel(LONG_SWORD, (BATTLE_HEAL, 1));
    let world = &mut duel.world;
    let casts_with = |world: &mut World, ctrl: bool| {
        handle_request_magic_skill_use(
            world,
            CASTER_CLIENT,
            &magic_skill_use_body(BATTLE_HEAL, ctrl),
        );
        let casts = world.objects.has_component::<Casting>(&CASTER);
        crate::game_loop::skills::cast::abort_cast(world, CASTER);
        world
            .objects
            .get_component_mut::<Reuses>(&CASTER)
            .unwrap()
            .0
            .clear();
        casts
    };
    world
        .objects
        .remove_component::<model::components::combat::PvpState>(&VICTIM);
    assert!(casts_with(world, false));
    pvp_flag(world, VICTIM);
    assert!(!casts_with(world, false));
    assert!(casts_with(world, true));
}

/// A skill paid with HP needs that much HP, and leaves the caster at 1 at worst.
#[test]
fn an_hp_cost_can_be_paid_with_the_last_hp() {
    // Life to Soul and its kind cost HP; take any player skill that does.
    let skills = dist::skills();
    let hp_skill = (1..1_500)
        .filter_map(|id| skills.get(id, 1))
        .find(|s| s.hp_consume > 0 && s.is_plain_active() && s.conditions.is_empty())
        .expect("a skill that costs HP");
    let (skill_id, cost) = (hp_skill.id, f64::from(hp_skill.hp_consume));
    let mut duel = duel(LONG_SWORD, (skill_id, 1));
    let world = &mut duel.world;
    set_hp(world, CASTER, cost - 1.0, 1_000);
    request(world, skill_id);
    assert!(
        !world.objects.has_component::<Casting>(&CASTER),
        "skill {skill_id}"
    );
    set_hp(world, CASTER, cost, 1_000);
    request(world, skill_id);
    assert!(
        world.objects.has_component::<Casting>(&CASTER),
        "skill {skill_id}"
    );
}

/// aCis and C4 agree on these, against CT_0.
#[test]
fn skills_change_only_the_stats_of_acis_and_c4() {
    let skills = dist::skills_owned();
    let changed_stats = |id, level| -> Vec<Stat> {
        let effects = &skills.get(id, level).unwrap().effects;
        effects
            .iter()
            .filter_map(|effect| match effect {
                SkillEffect::StatModifier(modifier) => Some(modifier.stat),
                _ => None,
            })
            .collect()
    };
    const HP_INCREASE: i32 = 4408;
    const MP_INCREASE: i32 = 4409;
    const BLEED: i32 = 96;
    const MAGICIANS_MOVEMENT: i32 = 118;
    for level in 1..=20 {
        assert_eq!(changed_stats(HP_INCREASE, level), [Stat::MaxHp]);
        assert_eq!(changed_stats(MP_INCREASE, level), [Stat::MaxMp]);
    }
    assert_eq!(changed_stats(BLEED, 1), []);
    assert_eq!(
        changed_stats(MAGICIANS_MOVEMENT, 1),
        [Stat::PhysicalAttackSpeed]
    );
    for weapon_mastery in [249, 250] {
        let stats = changed_stats(weapon_mastery, 42);
        assert!(!stats.contains(&Stat::MagicAttackSpeed));
        assert!(!stats.contains(&Stat::AccuracyCombat));
    }
}
