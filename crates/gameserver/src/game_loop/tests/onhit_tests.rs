//! `VampiricAttack` and `DamageShield` — the two on-hit reactions in Java's
//! `Creature.doAttack` (G20).
//!
//! Both were icon-only markers: Vampiric Rage healed nothing and Reflect Damage
//! bounced nothing. Java `pump`s them as ordinary additive stats, so the port
//! routes them through `stat_modifier_effects` and reads them back where the
//! damage lands.

use super::*;
use crate::game_loop;

use crate::model::components::stats::{StatModifiers, Vitals};
use crate::model::stats::Stat;

const ATTACKER: i32 = 4001;
const CID: u32 = 1;

fn hp(world: &World, oid: i32) -> f64 {
    world.objects.get_component::<Vitals>(&oid).unwrap().cur_hp
}

fn set_hp(world: &mut World, oid: i32, value: f64) {
    world
        .objects
        .get_component_mut::<Vitals>(&oid)
        .unwrap()
        .cur_hp = value;
}

fn add_stat(world: &mut World, oid: i32, stat: Stat, amount: f64) {
    let mods = world
        .objects
        .get_component_mut::<StatModifiers>(&oid)
        .expect("a statted actor");
    *mods.add.entry(stat).or_insert(0.0) += amount;
}

/// A caster plus a mob to hit.
fn onhit_world() -> (World, i32) {
    let (mut world, _db, _l) = combat_test_world();
    let mut a_rx = ingame_caster(&mut world, CID, ATTACKER, 0, 0);
    let npc_oid = 0x4000_0222;
    let (npc, extra) = model::npc::Npc::for_test(npc_oid, 40001, 40, 0, 0, 1_000_000, 30);
    world
        .npc_regions
        .entry(extra.1.0)
        .or_default()
        .push(npc_oid);
    world.objects.spawn(npc_oid, (npc, extra));
    let cs = game_loop::npc::npc_combat_stats(
        world.data.npc_data.get(40001).unwrap(),
        &world.data.stat_bonus,
    );
    world.objects.add_components(&npc_oid, cs);
    // A bare fixture mob carries no `StatModifiers`; a real one gets it the
    // moment a buff lands on it, and `reflect_damage` reads the reflect stat
    // from there.
    world
        .objects
        .add_components(&npc_oid, StatModifiers::default());
    drain(&mut a_rx);
    // `Npc::for_test`'s 1 000 000 pool is clamped by the damage path's recalc;
    // start from the template's real max.
    let max = world
        .objects
        .get_component::<Vitals>(&npc_oid)
        .unwrap()
        .max_hp as f64;
    set_hp(&mut world, npc_oid, max);
    (world, npc_oid)
}

// ---------------------------------------------------------------------------
// VampiricAttack
// ---------------------------------------------------------------------------

/// The stat of Vampiric Rage holds the whole percent.
#[test]
fn vampiric_rage_absorbs_six_percent() {
    assert_eq!(stat_value_of(1268, 1, Stat::AbsorbDamagePercent), Some(6.0));
}

/// A melee swing under Vampiric Rage heals the attacker for `percent · damage`.
#[test]
fn a_melee_hit_absorbs_hp_for_the_attacker() {
    let (mut world, mob) = onhit_world();
    add_stat(&mut world, ATTACKER, Stat::AbsorbDamagePercent, 50.0);
    set_hp(&mut world, ATTACKER, 10.0);

    combat::apply_attack_damage(&mut world, ATTACKER, mob, 40.0, false, None);
    assert_eq!(hp(&world, ATTACKER), 30.0, "50% of 40 damage came back");
}

/// **A bow drains nothing** — CT_0's `if (!isBow)` wraps the absorb block.
#[test]
fn a_ranged_weapon_absorbs_nothing() {
    let (mut world, mob) = onhit_world();
    world.data.item_data = dist::items_owned();
    add_stat(&mut world, ATTACKER, Stat::AbsorbDamagePercent, 50.0);
    set_hp(&mut world, ATTACKER, 10.0);
    {
        let World { objects, data, .. } = &mut world;
        let inv = objects.get_component_mut::<Inventory>(&ATTACKER).unwrap();
        let oid = inv.add_item(&data.item_data, 0x5200_0001, 13, 1); // Short Bow
        inv.equip_item(&data.item_data, oid);
    }

    combat::apply_attack_damage(&mut world, ATTACKER, mob, 40.0, false, None);
    assert_eq!(hp(&world, ATTACKER), 10.0, "a bow feeds no vampire");
}

/// The absorb never overheals: CT_0 clamps it by the healer's missing HP.
#[test]
fn the_absorb_never_overheals() {
    let (mut world, mob) = onhit_world();
    add_stat(&mut world, ATTACKER, Stat::AbsorbDamagePercent, 100.0);

    // Nearly full: only 3 HP missing, so only 3 come back from a 100 drain.
    let max = world
        .objects
        .get_component::<Vitals>(&ATTACKER)
        .unwrap()
        .max_hp as f64;
    set_hp(&mut world, ATTACKER, max - 3.0);
    combat::apply_attack_damage(&mut world, ATTACKER, mob, 100.0, false, None);
    assert_eq!(hp(&world, ATTACKER), max, "no overheal");
}

// ---------------------------------------------------------------------------
// DamageShield
// ---------------------------------------------------------------------------

/// Song of Vengeance (305) and friends grant `REFLECT_DAMAGE_PERCENT`, which
/// the target reads when it takes a hit. On CT_0 every carrier is a generic
/// `StatModify reflectDam` `DIFF` (`stats/skills/00000-00099.xml`,
/// `00300-00399.xml`) rather than Classic's `DamageShield` handler.
#[test]
fn damage_shield_grants_the_reflect_stat() {
    let sd = dist::skills();
    for (id, name, pct) in [
        (305, "Song of Vengeance", 20.0),
        (340, "Riposte Stance", 30.0),
        (86, "Reflect Damage", 10.0),
    ] {
        let s = sd.get(id, 1).unwrap_or_else(|| panic!("{name}"));
        assert!(
            s.stat_modifier_effects()
                .iter()
                .any(|m| m.stat == Stat::ReflectDamagePercent && m.amount == pct),
            "{name} reaches the stat pipeline: {:?}",
            s.effects
        );
    }
}

/// The target bounces its percentage back at the attacker.
#[test]
fn a_shielded_target_reflects_damage_at_its_attacker() {
    let (mut world, mob) = onhit_world();
    add_stat(&mut world, mob, Stat::ReflectDamagePercent, 25.0);
    let before = hp(&world, ATTACKER);

    combat::apply_attack_damage(&mut world, ATTACKER, mob, 40.0, false, None);
    assert_eq!(
        before - hp(&world, ATTACKER),
        10.0,
        "25% of the 40 damage came back"
    );
}

/// **Reflected damage does not reflect again** — the bounce goes through the
/// raw HP-reduction path, so two shielded fighters can't ping-pong forever.
#[test]
fn a_reflected_hit_does_not_bounce_back() {
    let (mut world, mob) = onhit_world();
    add_stat(&mut world, mob, Stat::ReflectDamagePercent, 50.0);
    add_stat(&mut world, ATTACKER, Stat::ReflectDamagePercent, 50.0);
    let attacker_before = hp(&world, ATTACKER);
    let mob_before = hp(&world, mob);

    combat::apply_attack_damage(&mut world, ATTACKER, mob, 40.0, false, None);
    assert_eq!(attacker_before - hp(&world, ATTACKER), 20.0, "one bounce");
    assert_eq!(
        mob_before - hp(&world, mob),
        40.0,
        "and the mob took only the original hit, not a re-reflection"
    );
}

/// Reflect and absorb are CT_0 `onHitTimer` reactions: a DoT tick or a
/// skill hit triggers neither.
#[test]
fn a_dot_or_a_skill_hit_reflects_nothing() {
    let (mut world, mob) = onhit_world();
    add_stat(&mut world, mob, Stat::ReflectDamagePercent, 50.0);
    add_stat(&mut world, ATTACKER, Stat::AbsorbDamagePercent, 50.0);
    set_hp(&mut world, ATTACKER, 10.0);

    combat::apply_attack_damage(&mut world, ATTACKER, mob, 20.0, true, None);
    assert_eq!(
        hp(&world, ATTACKER),
        10.0,
        "a DoT tick never reflects or feeds"
    );
    combat::apply_attack_damage(&mut world, ATTACKER, mob, 20.0, false, Some(false));
    assert_eq!(hp(&world, ATTACKER), 10.0, "nor does a skill hit");
}

/// The official C4 server has no upper limit for the reflected damage.
#[test]
fn the_reflected_amount_may_exceed_the_reflectors_max_hp() {
    let (mut world, mob) = onhit_world();
    add_stat(&mut world, mob, Stat::ReflectDamagePercent, 100.0);
    let mob_max = world.objects.get_component::<Vitals>(&mob).unwrap().max_hp as f64;
    assert_eq!(
        combat::reflected_damage(&world, mob, mob_max * 3.0),
        mob_max * 3.0
    );
    assert_eq!(combat::reflected_damage(&world, mob, 41.9), 41.0);
}
