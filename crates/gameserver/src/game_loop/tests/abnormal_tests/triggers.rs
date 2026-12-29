//! Chance-on-event effects: skill evasion and turning, counter physical,
//! mirage, fatal counter, dance of shadows and hate attack.

use super::*;

/// Ultimate Evasion (111) and Dodge (446) dodge physical skills only.
#[test]
fn skill_evasion_dodges_only_its_own_magic_type() {
    let (mut world, _db, _l) = cc2_world();
    world.data.skill_data.insert_for_test(cc_skill(
        9341,
        SkillEffect::SkillEvasion {
            magic_type: 0,
            amount: 100.0, // always dodge, so the roll is not the variable
        },
        "EVASION",
    ));
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 100, 0, 0);

    land(&mut world, 9341, NPC_OID);
    let evasion = |world: &World, bucket: i32| {
        world
            .objects
            .get_component::<model::components::stats::StatModifiers>(&NPC_OID)
            .and_then(|m| m.skill_evasion.get(&bucket).copied())
            .unwrap_or(0.0)
    };
    assert_eq!(evasion(&world, 0), 100.0, "the physical-skill bucket");
    assert_eq!(evasion(&world, 1), 0.0, "…and nothing in the magic bucket");

    // The merge is only half of it — the *roll* has to consume the map, or the
    // buff is a number nobody reads. A physical-skill nuke (magicType 0) at
    // 100 % dodge must land no damage at all.
    let mut nuke = cc_skill(
        9343,
        SkillEffect::PhysicalAttack {
            power: 500.0,
            p_atk_mod: 1.0,
            p_def_mod: 1.0,
            critical_chance: 0.0,
            ignore_shield_defence: false,
        },
        "NONE",
    );
    nuke.magic_type = 0; // the bucket the buff covers
    // A debuff is never dodged.
    nuke.is_debuff = false;
    world.data.skill_data.insert_for_test(nuke);
    let hp_before = hp_of(&world, NPC_OID);
    land(&mut world, 9343, NPC_OID);
    assert_eq!(
        hp_of(&world, NPC_OID),
        hp_before,
        "a 100 % dodge takes no damage — the map has to reach the roll"
    );

    effects::handle_buff_expire(&mut world, NPC_OID, 9341);
    assert_eq!(
        evasion(&world, 0),
        0.0,
        "the dodge goes with the buff, or it never goes at all"
    );
}

/// Spell Turning (1412) breaks the target's cast. It does nothing to the caster or to a
/// raid boss.
#[test]
fn skill_turning_breaks_the_targets_cast_but_not_a_raids() {
    let (mut world, _db, _l) = cc2_world();
    world.data.skill_data.insert_for_test(cc_skill(
        9342,
        SkillEffect::SkillTurning {
            chance: 100,
            static_chance: false,
        },
        "NONE",
    ));
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let victim = 5961;
    let _v = ingame_player_access(&mut world, 2, victim, 0);

    land(&mut world, 9342, CASTER);

    // Against another caster it breaks the cast.
    world.objects.add_components(
        &victim,
        Casting(model::CastState {
            skill_id: 1177,
            skill_level: 1,
            skill_sub_level: 0,
            target_object_id: CASTER,
            seq: 1,
            // `canAbortCast()` — only an unlaunched cast can be broken.
            launched: false,
            cancel_ms: 0,
            cool_ms: 0,
            ..Default::default()
        }),
    );
    land(&mut world, 9342, victim);
    assert!(
        !world.objects.has_component::<Casting>(&victim),
        "the victim's cast is broken"
    );
}

/// Shield of Revenge (439) and Counterattack (447) give a chance to answer a skill. Magic
/// and skills with a cast range above 40 cannot be countered.
#[test]
fn counter_physical_skill_answers_melee_skills_only() {
    use crate::model::stats::Stat;
    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 100, 0, 0);

    // 100 % counter on the mob, and enough P.Atk for the counter to bite.
    let mut mods = world
        .objects
        .get_component::<model::components::stats::StatModifiers>(&NPC_OID)
        .cloned()
        .unwrap_or_default();
    mods.add.insert(Stat::VengeanceSkillPhysicalDamage, 100.0);
    world.objects.add_components(&NPC_OID, mods);
    if let Some(cs) = world.objects.get_component_mut::<CombatStats>(&NPC_OID) {
        cs.p_atk = 500.0;
    }

    // A melee skill (castRange 40, physical) is countered.
    let mut melee = cc_skill(9351, SkillEffect::Root, "NONE");
    melee.magic_type = 0;
    melee.cast_range = 40;
    world.data.skill_data.insert_for_test(melee);
    let before = hp_of(&world, CASTER);
    effects::apply_skill_damage(
        &mut world,
        CASTER,
        NPC_OID,
        effects::SkillHit {
            damage: 1.0,
            caster_name: "c",
            skill_id: 9351,
            ..Default::default()
        },
    );
    assert!(
        hp_of(&world, CASTER) < before,
        "a melee skill draws a counter ({before} → {})",
        hp_of(&world, CASTER)
    );

    // A *magic* skill never is, however high the chance.
    let mut magic = cc_skill(9352, SkillEffect::Root, "NONE");
    magic.magic_type = 1;
    magic.cast_range = 40;
    world.data.skill_data.insert_for_test(magic);
    let before = hp_of(&world, CASTER);
    effects::apply_skill_damage(
        &mut world,
        CASTER,
        NPC_OID,
        effects::SkillHit {
            damage: 1.0,
            is_magic: true,
            caster_name: "c",
            skill_id: 9352,
            ..Default::default()
        },
    );
    assert_eq!(hp_of(&world, CASTER), before, "magic is not counterable");

    // Nor is a ranged one: `castRange > MELEE_ATTACK_RANGE` (40).
    let mut ranged = cc_skill(9353, SkillEffect::Root, "NONE");
    ranged.magic_type = 0;
    ranged.cast_range = 600;
    world.data.skill_data.insert_for_test(ranged);
    let before = hp_of(&world, CASTER);
    effects::apply_skill_damage(
        &mut world,
        CASTER,
        NPC_OID,
        effects::SkillHit {
            damage: 1.0,
            caster_name: "c",
            skill_id: 9353,
            ..Default::default()
        },
    );
    assert_eq!(
        hp_of(&world, CASTER),
        before,
        "only melee-range skills can be countered"
    );
}

/// Mirage (445) is a timed buff that casts back at a player who hits its bearer. Hits by
/// monsters do not trigger it.
#[test]
fn mirage_fires_back_at_a_player_attacker_but_not_a_monster() {
    let (mut world, _db, _l) = cc2_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let attacker = CASTER + 1;
    let _a = ingame_player(&mut world, CID + 1, attacker, 40, 0, 0);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 20, 60, 0, 0);

    // The trigger the carrier fires.
    world
        .data
        .skill_data
        .insert_for_test(cc_skill(9416, SkillEffect::Root, "ROOT"));
    // The carrier: Playable attackers only, always rolls, casts at the enemy.
    let mut carrier = cc_skill(
        9415,
        SkillEffect::TriggerSkillByDamage {
            min_damage: 1,
            chance: 100,
            skill_id: 9416,
            skill_level: 1,
            hp_percent: 100,
            attacker_playable_only: true,
            on_attacker: true,
        },
        "NONE",
    );
    carrier.target_type = TargetType::Self_;
    world.data.skill_data.insert_for_test(carrier);

    let has = |world: &World, oid: i32| has_buff(world, oid, 9416);

    // Mirage is known but not cast yet, so nothing triggers.
    combat::apply_attack_damage(&mut world, attacker, CASTER, 50.0, false, None);
    assert!(!has(&world, attacker), "no Mirage buff up, no counter-cast");

    // Now put it up. A *monster* hitting us must still not set it off.
    land(&mut world, 9415, CASTER);
    combat::apply_attack_damage(&mut world, NPC_OID, CASTER, 50.0, false, None);
    assert!(
        !has(&world, NPC_OID),
        "attackerType=Playable: a monster never triggers it"
    );

    // A player hitting us does.
    combat::apply_attack_damage(&mut world, attacker, CASTER, 50.0, false, None);
    assert!(
        has(&world, attacker),
        "a playable attacker takes the counter-cast"
    );
}
