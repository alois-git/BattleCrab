//! Shield blocking inside **skill** damage (G20): CT_0 `calcShldUse(…, skill)`
//! opens every skill damage path, and a skill's `ignoreShieldDefence` skips
//! it.

use super::*;

use crate::data::item_data::SLOT_L_HAND;
use crate::data::item_data::kinds::{ActionType, CrystalType, EtcItemType, ItemHandler, ItemKind};
use crate::data::item_data::template::{ItemStats, ItemTemplate};
use crate::model::components::stats::Vitals;
use crate::model::skill::effects::SkillEffect;

const CASTER: i32 = 3001;
const CID: u32 = 1;
const SHIELD_ID: i32 = 7700;

pub(super) fn gear(item_id: i32, kind: ItemKind, body_part: i32) -> ItemTemplate {
    ItemTemplate {
        trade_flags: Default::default(),
        pre_conditions: Vec::new(),
        is_oly_restricted: false,
        is_event_restricted: false,
        for_npc: false,
        change_weapon_id: 0,
        time: -1,
        duration: -1,
        immediate_effect: false,
        ex_immediate_effect: false,
        default_action: ActionType::Other,
        item_id,
        name: format!("gear{item_id}"),
        kind,
        body_part,
        weight: 0,
        is_stackable: false,
        is_infinite: false,
        type1: 0,
        type2: 0,
        is_quest_item: false,
        is_sellable: true,
        is_freightable: false,
        price: 0,
        handler: ItemHandler::None,
        crystal_type: CrystalType::None,
        crystal_count: 0,
        attack_radius: 40,
        attack_angle: 0,
        mp_consume: 0,
        reduced_mp_consume: 0,
        reduced_mp_consume_chance: 0,
        reuse_delay: 0,
        capsuled_items: Vec::new(),
        extractable_count_min: 0,
        extractable_count_max: 0,
        item_skills: Vec::new(),
        etc_item_type: EtcItemType::Other,
        enchant_enabled: false,
        is_magic_weapon: false,
    }
}

/// A world with a caster and a **player** victim.
///
/// It has to be a player: `calcShldUse` reads the bearer's `BaseStats` (for the
/// CON bonus) *and* their `Inventory`, and an NPC carries neither — attaching a
/// bare `Inventory` to a mob is not enough, `shield_stats` early-returns on the
/// missing `BaseStats` and reports no shield at all.
fn shield_world() -> (World, i32) {
    let (mut world, _db, _l) = combat_test_world();
    let _a_rx = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let victim = 3002;
    let _v_rx = ingame_caster(&mut world, 2, victim, 0, 0);
    world
        .data
        .item_data
        .insert_for_test(gear(SHIELD_ID, ItemKind::Armor, SLOT_L_HAND));
    // Hoplon's real numbers: sDef 128, and a block rate we set per test.
    world.data.item_data.set_item_stats_for_test(
        SHIELD_ID,
        ItemStats {
            shield_def: Some(128),
            shield_rate: Some(20),
            ..Default::default()
        },
    );
    // Zero the caster's random-damage spread: with `random_dmg == 0` the
    // damage path consumes no roll for it, which keeps every forced sequence
    // below aligned and every hit exactly reproducible.
    world
        .objects
        .get_component_mut::<CombatStats>(&CASTER)
        .unwrap()
        .random_dmg = 0;
    (world, victim)
}

/// Reset the victim's pool and read back what a cast took off it.
///
/// **Every cast opens with an unconditional `roll(1000)`** for the magic-crit
/// check (`apply_skill_effects` rolls it before looking at `magic_type`), so
/// each `rolls` list here starts with a throwaway for it.
fn hit_for(world: &mut World, victim: i32, skill: &Skill, rolls: &[i32]) -> f64 {
    // `Npc::for_test` seeds a 1 000 000 pool that the damage path's stat
    // recalculation clamps to the template max; start from that real max so a
    // before/after difference is the hit and nothing else.
    let full = world
        .objects
        .get_component::<Vitals>(&victim)
        .unwrap()
        .max_hp as f64;
    world
        .objects
        .get_component_mut::<Vitals>(&victim)
        .unwrap()
        .cur_hp = full;
    world.force_rolls(rolls.iter().copied());
    effects::apply_skill_effects(world, CASTER, victim, skill);
    full - world
        .objects
        .get_component::<Vitals>(&victim)
        .unwrap()
        .cur_hp
}

/// Put the shield in the victim's left hand.
fn equip_shield(world: &mut World, oid: i32) {
    let World { objects, data, .. } = world;
    let inv = objects
        .get_component_mut::<Inventory>(&oid)
        .expect("a player target");
    let oid = inv.add_item(&data.item_data, 0x5100_0001, SHIELD_ID, 1);
    let changed = inv.equip_item(&data.item_data, oid);
    assert!(!changed.is_empty(), "the shield equipped (oid {oid})");
    assert!(
        inv.paperdoll_item(model::inventory::PaperdollSlot::LHand)
            .is_some(),
        "…into the left hand"
    );
}

fn physical_skill(world: &World, id: i32, power: f64, ignore_shield: bool) -> Skill {
    let mut s = world.data.skill_data.get(1160, 1).expect("fixture").clone();
    s.id = id;
    s.name = format!("PhysSkill{id}");
    s.magic_type = 0;
    s.activate_rate = -1;
    s.effects = vec![SkillEffect::PhysicalAttack {
        power,
        p_atk_mod: 1.0,
        // A heavy `pDefMod` keeps every hit well inside the victim's pool, so
        // a death-clamp can never stand in for a block. It also exercises
        // Java's ordering: `pDefMod` scales the *base* pDef, and the shield's
        // own sDef is added afterwards, unscaled.
        p_def_mod: 40.0,
        critical_chance: 0.0,
        ignore_shield_defence: ignore_shield,
    }];
    s
}

// ---------------------------------------------------------------------------
// Shield blocking a skill
// ---------------------------------------------------------------------------

/// The dist really does declare the flag, and only on the skills that should
/// have it.
#[test]
fn ignore_shield_defence_is_read_from_the_dist() {
    let sd = dist::skills();
    // Armor Crush (362) ignores shields; Power Strike (3) does not.
    let crush = sd.get(362, 1).expect("Armor Crush");
    assert!(
        crush.effects.iter().any(|e| matches!(
            e,
            SkillEffect::PhysicalAttack {
                ignore_shield_defence: true,
                ..
            }
        )),
        "{:?}",
        crush.effects
    );
    let strike = sd.get(3, 1).expect("Power Strike");
    assert!(
        strike.effects.iter().any(|e| matches!(
            e,
            SkillEffect::PhysicalAttack {
                ignore_shield_defence: false,
                ..
            }
        )),
        "{:?}",
        strike.effects
    );
}

/// As on official C4 a shield never blocks a damage spell. CT_0 adds the
/// defence of the shield, or lets 1 damage through.
#[test]
fn a_shield_does_not_block_a_spell() {
    use crate::model::skill::effects::SkillEffect;

    let (mut world, victim) = shield_world();
    // Face the caster (heading 32768 = -x): a shield covers only the front.
    if let Some(p) = world.objects.get_component_mut::<Position>(&victim) {
        p.x = 50;
        p.heading = 32768;
    }
    let mut nuke = physical_skill(&world, 9410, 4.0, false);
    nuke.magic_type = 1;
    nuke.effects = vec![SkillEffect::MagicalAttack { power: 1.0 }];
    // The CP would soak the hit, and `hit_for` measures the HP.
    world
        .objects
        .get_component_mut::<PlayerVitals>(&victim)
        .unwrap()
        .cur_cp = 0.0;

    // No critical and no resist; a block roll would read the first 9_999.
    let not_resisted = [999, 9_999, 9_999];
    let without_shield = hit_for(&mut world, victim, &nuke, &not_resisted);
    equip_shield(&mut world, victim);
    let with_shield = hit_for(&mut world, victim, &nuke, &not_resisted);
    assert!(without_shield > 0.0);
    assert_eq!(with_shield, without_shield);
}
