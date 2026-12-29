//! Regeneration of players: how standing, walking, running and sitting change it, and how
//! buffs add to it (`StatByMoveType`).

use super::*;

use crate::model::components::space::Movement;
use crate::model::components::stats::{PlayerVitals, Speeds, StatModifiers};
use crate::model::movement::MoveData;
use crate::model::skill::effects::{SkillEffect, StatModifierEffect};
use crate::model::stats::{MoveType, Stat, StatModifierType};

use crate::game_loop::stats::regen::{move_type_of, movement_regen_multiplier, run_regen_tick};

const PLAYER: i32 = 4101;
const CID: u32 = 1;
const DIST: &str = crate::data::DIST_GAME;

/// [`cast_test_world`] with the real class templates. The test templates regenerate 0 HP,
/// so no multiplier would show.
fn regen_world() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, l) = cast_test_world();
    world.data.player_templates = dist::player_templates_owned();
    world.data.stat_bonus = crate::data::stat_bonus::StatBonus::load_from(DIST);
    (world, db, l)
}

fn hp(world: &World, oid: i32) -> f64 {
    world.objects.get_component::<Vitals>(&oid).unwrap().cur_hp
}
fn mp(world: &World, oid: i32) -> f64 {
    world.objects.get_component::<Vitals>(&oid).unwrap().cur_mp
}

/// Wound the player so every regen branch has headroom to work in.
fn wound(world: &mut World, oid: i32) {
    let v = world.objects.get_component_mut::<Vitals>(&oid).unwrap();
    v.cur_hp = 1.0;
    v.cur_mp = 1.0;
    world
        .objects
        .get_component_mut::<PlayerVitals>(&oid)
        .unwrap()
        .cur_cp = 0.0;
}

/// A character with a `Movement` component is moving. `Speeds.running` tells running from
/// walking.
fn set_moving(world: &mut World, oid: i32, moving: bool, running: bool) {
    if moving {
        world.objects.add_components(
            &oid,
            Movement(MoveData::new(
                (0, 0, 0),
                (10_000, 0, 0),
                10_000.0,
                world.tick,
            )),
        );
    } else {
        world.objects.remove_component::<Movement>(&oid);
    }
    world
        .objects
        .get_component_mut::<Speeds>(&oid)
        .unwrap()
        .running = running;
}

/// One regen tick's HP gain, from a fixed wounded start.
fn hp_gain_per_tick(world: &mut World) -> f64 {
    wound(world, PLAYER);
    let before = hp(world, PLAYER);
    run_regen_tick(world);
    hp(world, PLAYER) - before
}

fn mp_gain_per_tick(world: &mut World) -> f64 {
    wound(world, PLAYER);
    let before = mp(world, PLAYER);
    run_regen_tick(world);
    mp(world, PLAYER) - before
}

// ---------------------------------------------------------------------------
// The movement multiplier
// ---------------------------------------------------------------------------

/// Walking has no multiplier, so a walking character regenerates less than one who stands
/// still.
#[test]
fn movement_regen_multipliers_match_java() {
    assert_eq!(movement_regen_multiplier(MoveType::Sitting), 1.5);
    assert_eq!(movement_regen_multiplier(MoveType::Standing), 1.1);
    assert_eq!(movement_regen_multiplier(MoveType::Running), 0.7);
    assert_eq!(
        movement_regen_multiplier(MoveType::Walking),
        1.0,
        "walking gets no multiplier at all"
    );
    assert!(
        movement_regen_multiplier(MoveType::Walking)
            < movement_regen_multiplier(MoveType::Standing),
        "walking regenerates slower than standing still"
    );
}

#[test]
fn move_type_follows_movement_and_run_flag() {
    let (mut world, _db, _l) = cast_test_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);

    set_moving(&mut world, PLAYER, false, true);
    assert_eq!(
        move_type_of(&world, PLAYER),
        MoveType::Standing,
        "not moving → Standing, run flag irrelevant"
    );

    set_moving(&mut world, PLAYER, true, true);
    assert_eq!(move_type_of(&world, PLAYER), MoveType::Running);

    set_moving(&mut world, PLAYER, true, false);
    assert_eq!(move_type_of(&world, PLAYER), MoveType::Walking);
}

/// Running regenerates less than standing, which has a multiplier of 1.1.
#[test]
fn regen_rate_tracks_the_move_type() {
    let (mut world, _db, _l) = regen_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);

    set_moving(&mut world, PLAYER, false, false);
    let standing = hp_gain_per_tick(&mut world);
    set_moving(&mut world, PLAYER, true, false);
    let walking = hp_gain_per_tick(&mut world);
    set_moving(&mut world, PLAYER, true, true);
    let running = hp_gain_per_tick(&mut world);

    assert!(
        standing > walking,
        "standing ({standing}) beats walking ({walking})"
    );
    assert!(
        walking > running,
        "walking ({walking}) beats running ({running})"
    );
    // The ratios are the raw multipliers: 1.1 / 1.0 / 0.7.
    assert!(
        (standing / walking - 1.1).abs() < 1e-6,
        "standing/walking == 1.1, got {}",
        standing / walking
    );
    assert!(
        (running / walking - 0.7).abs() < 1e-6,
        "running/walking == 0.7, got {}",
        running / walking
    );
}

// ---------------------------------------------------------------------------
// The regen stat pipeline (`HpRegen`/`MpRegen`/`CpRegen`)
// ---------------------------------------------------------------------------

/// A flat bonus is multiplied by the 1.1 for standing too.
#[test]
fn hp_regen_stat_modifiers_now_reach_the_regen_tick() {
    let (mut world, _db, _l) = regen_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    set_moving(&mut world, PLAYER, false, false);

    let bare = hp_gain_per_tick(&mut world);

    // Regeneration (1044) gives such a flat bonus.
    set_add_modifier(&mut world, PLAYER, Stat::RegenerateHpRate, 10.0);
    let buffed = hp_gain_per_tick(&mut world);
    assert!(
        (buffed - bare - 10.0 * 1.1).abs() < 1e-6,
        "a flat +10 adds 10 × the standing 1.1: {bare} -> {buffed}"
    );

    // And a `Per` modifier multiplies the base, not the already-added flat.
    world
        .objects
        .get_component_mut::<StatModifiers>(&PLAYER)
        .unwrap()
        .add
        .clear();
    set_mul_modifier(&mut world, PLAYER, Stat::RegenerateHpRate, 2.0);
    let doubled = hp_gain_per_tick(&mut world);
    assert!(
        (doubled - bare * 2.0).abs() < 1e-6,
        "×2 doubles the base: {bare} -> {doubled}"
    );
}

/// The same for MP — `MpRegen` is the bigger of the two families (12 learnable
/// skills: Focus Mind 191, Mana Recovery 214, Armor Mastery 142, …).
#[test]
fn mp_regen_stat_modifiers_now_reach_the_regen_tick() {
    let (mut world, _db, _l) = regen_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    set_moving(&mut world, PLAYER, false, false);

    let bare = mp_gain_per_tick(&mut world);
    set_add_modifier(&mut world, PLAYER, Stat::RegenerateMpRate, 7.0);
    let buffed = mp_gain_per_tick(&mut world);
    assert!(
        (buffed - bare - 7.0 * 1.1).abs() < 1e-6,
        "a flat +7 MP regen lands, × the standing 1.1: {bare} -> {buffed}"
    );
}

// ---------------------------------------------------------------------------
// `StatByMoveType` routing and effect
// ---------------------------------------------------------------------------

/// In `add`, the bonus would count for every way of moving, not only for the one it names.
#[test]
fn move_type_effects_route_to_their_own_map() {
    let (mut world, _db, _l) = cast_test_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);

    let mut mods = StatModifiers::default();
    model::stat_finalize::apply_modifier(
        &mut mods,
        &StatModifierEffect {
            stat: Stat::RegenerateHpRate,
            mode: StatModifierType::Diff,
            amount: 1.9,
            armor_condition: 0,
            weapon_condition: 0,
            qualifier: Some(model::stats::StatQualifier::MoveType(MoveType::Running)),
            two_handed: false,
            hp_percent: 0,
        },
    );
    assert!(
        mods.add.is_empty(),
        "not folded into the unconditional add map"
    );
    assert_eq!(
        mods.move_type_value(Stat::RegenerateHpRate, MoveType::Running),
        1.9
    );
    assert_eq!(
        mods.move_type_value(Stat::RegenerateHpRate, MoveType::Standing),
        0.0,
        "and only in its own state"
    );
}

/// End to end: a `RUNNING`-qualified HP-regen bonus shows up while running and
/// vanishes when standing — the reverse of the movement multiplier's slope, so
/// this can't be satisfied by the multiplier alone.
#[test]
fn stat_by_move_type_applies_only_in_its_own_state() {
    let (mut world, _db, _l) = regen_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);

    set_moving(&mut world, PLAYER, true, true);
    let running_bare = hp_gain_per_tick(&mut world);
    set_moving(&mut world, PLAYER, false, false);
    let standing_bare = hp_gain_per_tick(&mut world);

    world
        .objects
        .get_component_mut::<StatModifiers>(&PLAYER)
        .unwrap()
        .by_move_type
        .insert((Stat::RegenerateHpRate, MoveType::Running), 50.0);

    set_moving(&mut world, PLAYER, true, true);
    let running_buffed = hp_gain_per_tick(&mut world);
    set_moving(&mut world, PLAYER, false, false);
    let standing_buffed = hp_gain_per_tick(&mut world);

    // Scaled by the running ×0.7 like the rest of the regen value.
    assert!(
        (running_buffed - running_bare - 50.0 * 0.7).abs() < 1e-6,
        "the RUNNING bonus applies while running"
    );
    assert!(
        (standing_buffed - standing_bare).abs() < 1e-6,
        "and not at all while standing"
    );
}

#[test]
fn real_dist_stat_by_move_type_skills_parse() {
    let skills = dist::skills();

    let qualified = |id: i32, level: i32| -> Vec<(Stat, MoveType, f64)> {
        skills
            .get(id, level)
            .unwrap_or_else(|| panic!("skill {id} loads"))
            .effects
            .iter()
            .filter_map(|e| match e {
                SkillEffect::StatModifier(m) => match m.qualifier {
                    Some(model::stats::StatQualifier::MoveType(mt)) => Some((m.stat, mt, m.amount)),
                    _ => None,
                },
                _ => None,
            })
            .collect()
    };

    // Vital Force (148) level 1 regenerates 1.9 HP and 0.9 MP more while sitting.
    assert_eq!(
        qualified(148, 1),
        vec![
            (Stat::RegenerateHpRate, MoveType::Sitting, 1.9),
            (Stat::RegenerateMpRate, MoveType::Sitting, 0.9),
        ]
    );
    // Clear Mind 1297 lvl 1: MP regen, split across two *different* states.
    assert_eq!(
        qualified(1297, 1),
        vec![
            (Stat::RegenerateMpRate, MoveType::Walking, 3.2),
            (Stat::RegenerateMpRate, MoveType::Standing, 2.6),
        ]
    );
    // Acrobatic Move 225: the one non-regen use — evasion while RUNNING.
    assert_eq!(
        qualified(225, 1),
        vec![(Stat::EvasionRate, MoveType::Running, 4.0)]
    );
    // Esprit (171) regenerates 2.5 HP and 0.8 MP more while running.
    assert_eq!(
        qualified(171, 1),
        vec![
            (Stat::RegenerateHpRate, MoveType::Running, 2.5),
            (Stat::RegenerateMpRate, MoveType::Running, 0.8),
        ]
    );
    assert_eq!(
        skills.get(171, 1).unwrap().effects.len(),
        2,
        "Esprit carries only its two move-type entries"
    );
}

/// Learning Vital Force as a passive folds its move-type entries through the
/// ordinary `Player::from_char` passive path — no separate plumbing — and they
/// land in `by_move_type` rather than `add`.
#[test]
fn vital_force_passive_folds_into_by_move_type() {
    let (link_tx, _link_rx) = tokio::sync::mpsc::unbounded_channel();
    let (db_tx, _db_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut data = GameData::for_test();
    data.player_templates = dist::player_templates_owned();
    data.stat_bonus = crate::data::stat_bonus::StatBonus::load_from(DIST);
    data.item_data = dist::items_owned();
    data.skill_data = dist::skills_owned();
    let world = World::new(link_tx, 7, 3, 0, data, db_tx);

    let bare = Player::from_char(&world.data, &dummy_char(4201, "Bare"));
    assert_eq!(
        bare.stat_modifiers
            .move_type_value(Stat::RegenerateHpRate, MoveType::Sitting),
        0.0
    );

    let mut chr = dummy_char(4202, "Vital");
    chr.skills = vec![(148, 1, 0)]; // Vital Force
    let bundle = Player::from_char(&world.data, &chr);
    assert_eq!(
        bundle
            .stat_modifiers
            .move_type_value(Stat::RegenerateHpRate, MoveType::Sitting),
        1.9,
        "the passive's SITTING entry folded in"
    );
    assert!(
        !bundle
            .stat_modifiers
            .add
            .contains_key(&Stat::RegenerateHpRate),
        "and did not leak into the unconditional add map"
    );
}

/// The three multipliers are 1.0 in our config files, so the test sets other values.
#[test]
fn the_config_regen_multipliers_scale_player_regen() {
    let (mut world, _db, _l) = regen_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    set_moving(&mut world, PLAYER, false, false);

    let base_hp = hp_gain_per_tick(&mut world);
    let base_mp = mp_gain_per_tick(&mut world);
    assert!(base_hp > 0.0 && base_mp > 0.0, "sanity: regen happens");

    world.cfg.npc.hp_regen_multiplier = 3.0;
    world.cfg.npc.mp_regen_multiplier = 0.5;

    let scaled_hp = hp_gain_per_tick(&mut world);
    let scaled_mp = mp_gain_per_tick(&mut world);
    assert!(
        (scaled_hp - base_hp * 3.0).abs() < 1e-6,
        "HP regen scales by HpRegenMultiplier ({base_hp} → {scaled_hp})"
    );
    assert!(
        (scaled_mp - base_mp * 0.5).abs() < 1e-6,
        "MP regen scales by MpRegenMultiplier ({base_mp} → {scaled_mp})"
    );
}
