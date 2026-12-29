//! Skill effects, conditions, target areas and stats of the class skills, and the Death
//! Penalty.

use super::*;

use crate::game_loop::combat::death::death_penalty;
use crate::game_loop::skills::effects::ct0;
use crate::model::components::stats::StatModifiers;
use crate::model::skill::condition::SkillCondition;
use crate::model::skill::effects::SkillEffect;
use crate::model::skill::target::AffectScope;
use crate::model::stats::{BaseStat, Element, Stat};
use crate::network::server_packets::sm_ids;

const CID: u32 = 1;
const PLAYER: i32 = 7101;

fn mul_stat(world: &mut World, oid: i32, stat: Stat, value: f64) {
    let mut mods = world
        .objects
        .get_component::<StatModifiers>(&oid)
        .cloned()
        .unwrap_or_default();
    mods.mul.insert(stat, value);
    world.objects.add_components(&oid, mods);
}

#[test]
fn real_dist_ct0_handlers_parse() {
    let skills = crate::data::dist::skills();
    let get = |id: i32, level: i32| {
        skills
            .get(id, level)
            .unwrap_or_else(|| panic!("skill {id} loads"))
    };
    let has_effect = |id: i32, f: &dyn Fn(&SkillEffect) -> bool| get(id, 1).effects.iter().any(f);
    let has_cond =
        |id: i32, f: &dyn Fn(&SkillCondition) -> bool| get(id, 1).conditions.iter().any(f);
    let stat_of = |id: i32, stat: Stat| {
        get(id, 1)
            .stat_modifier_effects()
            .into_iter()
            .find(|m| m.stat == stat)
            .map(|m| m.amount)
    };

    // PARTY_PLEDGE_ALLY: the clan-and-alliance buffs (1004 among them).
    assert_eq!(get(1004, 1).affect_scope, AffectScope::PartyPledgeAlly);
    // startEffects.
    assert!(
        get(1419, 1)
            .start_effects
            .iter()
            .any(|e| matches!(e, SkillEffect::SummonNpc { .. }))
    );
    assert!(
        get(1129, 1)
            .start_effects
            .iter()
            .any(|e| matches!(e, SkillEffect::ConsumeBody))
    );
    // Conditions.
    assert!(has_cond(42, &|c| matches!(c, SkillCondition::Sweeper)));
    assert!(has_cond(1288, &|c| matches!(
        c,
        SkillCondition::ElementSeed { .. }
    )));
    assert!(has_cond(1013, &|c| matches!(
        c,
        SkillCondition::TargetNotAffectedBySkill { .. }
    )));
    assert!(has_cond(1050, &|c| matches!(
        c,
        SkillCondition::InZoneList { .. }
    )));
    // Effects.
    assert!(has_effect(1285, &|e| matches!(
        e,
        SkillEffect::ElementSeed { .. }
    )));
    assert!(has_effect(320, &|e| matches!(
        e,
        SkillEffect::CpDamPercent { .. }
    )));
    assert!(has_effect(1163, &|e| matches!(
        e,
        SkillEffect::Distrust {
            chance: 20,
            seconds: 20
        }
    )));
    assert!(has_effect(405, &|e| matches!(
        e,
        SkillEffect::RunAway { .. }
    )));
    // Silent Move (221) costs MP while it is active.
    assert!(has_effect(221, &|e| matches!(
        e,
        SkillEffect::ManaDamOverTime { .. }
    )));
    // StatModify stats.
    assert_eq!(stat_of(316, Stat::ShieldDefenceAngle), Some(360.0));
    assert_eq!(stat_of(143, Stat::MaxCubic), Some(2.0));
    assert!(stat_of(1325, Stat::ReduceDeathPenaltyByRaid).is_some());
    // As on the official C4 server, Skill Mastery works by STR for fighters and by INT for
    // mages.
    assert_eq!(
        stat_of(330, Stat::SkillMastery),
        Some(f64::from(BaseStat::Str as i32))
    );
    assert_eq!(
        stat_of(331, Stat::SkillMastery),
        Some(f64::from(BaseStat::Int as i32))
    );
    assert!(stat_of(334, Stat::SkillMasteryRate).is_some());
}

// ---------------------------------------------------------------------------
// Element seeds
// ---------------------------------------------------------------------------

/// Seeds stack per element for 5 s; `OpElementSeed` counts one element or,
/// without one, all of them.
#[test]
fn element_seeds_count_expire_and_gate_the_symphonies() {
    let (mut world, _db, _l) = cast_test_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let need = |element, amount| SkillCondition::ElementSeed { element, amount };

    assert!(!conditions::check_for_test(
        &world,
        PLAYER,
        PLAYER,
        &[need(None, 1)]
    ));
    ct0::add_element_seed(&mut world, PLAYER, Element::Fire);
    ct0::add_element_seed(&mut world, PLAYER, Element::Fire);
    ct0::add_element_seed(&mut world, PLAYER, Element::Wind);
    assert_eq!(
        ct0::element_seed_count(&world, PLAYER, Some(Element::Fire)),
        2
    );
    assert_eq!(ct0::element_seed_count(&world, PLAYER, None), 3);
    assert!(conditions::check_for_test(
        &world,
        PLAYER,
        PLAYER,
        &[need(Some(Element::Fire), 2)]
    ));
    assert!(!conditions::check_for_test(
        &world,
        PLAYER,
        PLAYER,
        &[need(Some(Element::Water), 1)]
    ));

    world.tick += crate::scheduler::ms_to_ticks(5000) + 1;
    assert_eq!(
        ct0::element_seed_count(&world, PLAYER, None),
        0,
        "the window lapsed"
    );
    ct0::add_element_seed(&mut world, PLAYER, Element::Water);
    assert_eq!(
        ct0::element_seed_count(&world, PLAYER, None),
        1,
        "a late seed restarts the count"
    );
}

// ---------------------------------------------------------------------------
// Conditions
// ---------------------------------------------------------------------------

/// `TargetNotAffectedBySkill`: a buff of the skill on the target refuses; a
/// level bound only refuses at that level or above.
#[test]
fn target_not_affected_by_skill_reads_the_targets_buffs() {
    let (mut world, _db, _l) = cast_test_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let cond = |skill_level| SkillCondition::TargetNotAffectedBySkill {
        skill_id: 1012,
        skill_level,
    };
    assert!(conditions::check_for_test(
        &world,
        PLAYER,
        PLAYER,
        &[cond(-1)]
    ));

    let mut buff = test_buff();
    buff.skill_id = 1012;
    buff.skill_level = 2;
    crate::game_loop::stats::context::with_stat_ctx(&mut world, PLAYER, |ctx| ctx.apply(buff));
    assert!(!conditions::check_for_test(
        &world,
        PLAYER,
        PLAYER,
        &[cond(-1)]
    ));
    assert!(!conditions::check_for_test(
        &world,
        PLAYER,
        PLAYER,
        &[cond(2)]
    ));
    assert!(conditions::check_for_test(
        &world,
        PLAYER,
        PLAYER,
        &[cond(3)]
    ));
}

/// A condition can demand that the caster is inside or outside the listed zones.
#[test]
fn in_zone_list_compares_the_casters_zone_with_is_within() {
    let (mut world, _db, _l) = cast_test_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let zone_ids = vec![987_654];
    let within = SkillCondition::InZoneList {
        zone_ids: zone_ids.clone(),
        is_within: true,
    };
    let outside = SkillCondition::InZoneList {
        zone_ids,
        is_within: false,
    };
    // An unknown zone: the caster is in none of them.
    assert!(!conditions::check_for_test(
        &world,
        PLAYER,
        PLAYER,
        &[within]
    ));
    assert!(conditions::check_for_test(
        &world,
        PLAYER,
        PLAYER,
        &[outside]
    ));
}

// ---------------------------------------------------------------------------
// Effects
// ---------------------------------------------------------------------------

/// `CpDamPercent` takes a share of the victim's *current* CP.
#[test]
fn cp_dam_percent_takes_a_share_of_current_cp() {
    let (mut world, _db, _l) = cast_test_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    world
        .objects
        .get_component_mut::<crate::model::components::stats::PlayerVitals>(&PLAYER)
        .unwrap()
        .cur_cp = 80.0;
    ct0::cp_dam_percent(&mut world, PLAYER, 25.0);
    assert_eq!(pcp(&world, PLAYER).cur_cp, 60.0);
}

/// `MpByLevel` restores the caster's MP up to its max, with the message.
#[test]
fn mp_by_level_restores_the_casters_mp() {
    let (mut world, _db, _l) = cast_test_world();
    let mut rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    {
        let v = world.objects.get_component_mut::<Vitals>(&PLAYER).unwrap();
        v.max_mp = 100;
        v.cur_mp = 90.0;
    }
    drain(&mut rx);
    ct0::mp_by_level(&mut world, PLAYER, 30.0);
    assert_eq!(pvit(&world, PLAYER).cur_mp, 100.0, "clamped to max");
    assert!(has_sm(&drain(&mut rx), sm_ids::S1_MP_HAS_BEEN_RESTORED));
}

// ---------------------------------------------------------------------------
// Death Penalty
// ---------------------------------------------------------------------------

/// A monster kill with a certain roll raises the level by one and tells the
/// player; `Recovery` (Scroll: Recovery 2286) lowers it again.
#[test]
fn a_monster_kill_raises_the_death_penalty_and_recovery_lowers_it() {
    let (mut world, _db, _l) = cast_test_world();
    let mut rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let mob = NPC_OID + 1;
    add_test_npc(&mut world, mob, 20001, "Monster", 5, 50, 0, 0);
    world.cfg.character.death_penalty_chance = 100;
    drain(&mut rx);

    death_penalty::calculate(&mut world, PLAYER, mob);
    assert_eq!(death_penalty::level(&world, PLAYER), 1);
    assert!(has_sm(
        &drain(&mut rx),
        sm_ids::YOUR_DEATH_PENALTY_IS_NOW_LEVEL_S1
    ));

    let skill = Skill {
        id: 2286,
        effects: vec![SkillEffect::Recovery],
        ..Default::default()
    };
    effects::apply_skill_effects(&mut world, PLAYER, PLAYER, &skill);
    assert_eq!(death_penalty::level(&world, PLAYER), 0);
    assert!(has_sm(
        &drain(&mut rx),
        sm_ids::YOUR_DEATH_PENALTY_HAS_BEEN_LIFTED
    ));
}

/// Fortune of Noblesse's `reduceDeathPenaltyByMob PER -100` zeroes the chance
/// for that killer kind; a playable killer never penalises a karma-free
/// player.
#[test]
fn reduce_stats_and_pvp_rules_spare_the_player() {
    let (mut world, _db, _l) = cast_test_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let _rx2 = ingame_caster(&mut world, 2, PLAYER + 1, 50, 0);
    let mob = NPC_OID + 1;
    add_test_npc(&mut world, mob, 20001, "Monster", 5, 50, 0, 0);
    world.cfg.character.death_penalty_chance = 100;

    mul_stat(&mut world, PLAYER, Stat::ReduceDeathPenaltyByMob, 0.0);
    death_penalty::calculate(&mut world, PLAYER, mob);
    assert_eq!(death_penalty::level(&world, PLAYER), 0, "reduce stat at 0");

    death_penalty::calculate(&mut world, PLAYER, PLAYER + 1);
    assert_eq!(
        death_penalty::level(&world, PLAYER),
        0,
        "PvP death, no karma"
    );
}

/// The level survives in the character's variables and is capped at 15.
#[test]
fn the_death_penalty_caps_at_fifteen_and_restores() {
    let (mut world, _db, _l) = cast_test_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    for _ in 0..20 {
        death_penalty::increase(&mut world, PLAYER);
    }
    assert_eq!(death_penalty::level(&world, PLAYER), 15);
    death_penalty::restore(&mut world, PLAYER);
    assert_eq!(death_penalty::level(&world, PLAYER), 15);
}

// ---------------------------------------------------------------------------
// Distrust
// ---------------------------------------------------------------------------

/// The data of Curse Discord (1163) at its first level.
fn curse_discord() -> Skill {
    Skill {
        id: 1163,
        magic_level: 40,
        effects: vec![SkillEffect::Distrust {
            chance: 20,
            seconds: 20,
        }],
        ..Default::default()
    }
}

/// The victim turns on another monster in range for 20 seconds, then it has its
/// own hate list back.
#[test]
fn curse_discord_turns_a_monster_on_its_neighbour_for_a_while() {
    let (mut world, _db, _l) = cast_test_world();
    let mut rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let (victim, other) = (NPC_OID + 1, NPC_OID + 2);
    add_test_npc(&mut world, victim, 20001, "Monster", 5, 100, 0, 0);
    add_test_npc(&mut world, other, 20001, "Monster", 5, 200, 0, 0);
    let forced_target = |world: &World| {
        world
            .objects
            .get_component::<ct0::DistrustTarget>(&victim)
            .map(|d| d.target_oid)
    };
    drain(&mut rx);

    // Its own roll: 40 + 20 - 5 + 30 - INT is a high chance, but not 100 %.
    world.force_rolls([99; 5]);
    effects::apply_skill_effects(&mut world, PLAYER, victim, &curse_discord());
    assert_eq!(forced_target(&world), None);
    world.clear_forced_rolls();

    world.force_rolls([0; 5]);
    effects::apply_skill_effects(&mut world, PLAYER, victim, &curse_discord());
    world.clear_forced_rolls();
    assert_eq!(forced_target(&world), Some(other));
    assert!(
        hate_on(&world, victim, other) > 0.0,
        "forced onto the neighbour"
    );
    assert!(has_sm(
        &drain(&mut rx),
        sm_ids::YOU_HAVE_SUCCEEDED_IN_CONFUSING_THE_ENEMY
    ));

    world.tick += 199;
    ct0::end_distrust_when_over(&mut world, victim);
    assert_eq!(forced_target(&world), Some(other), "not yet");
    world.tick += 1;
    ct0::end_distrust_when_over(&mut world, victim);
    assert_eq!(forced_target(&world), None);
    assert_eq!(hate_on(&world, victim, other), 0.0);
}

/// A player is not a victim of Curse Discord.
#[test]
fn curse_discord_refuses_a_non_monster() {
    let (mut world, _db, _l) = cast_test_world();
    let mut rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let _rx2 = ingame_caster(&mut world, 2, PLAYER + 1, 50, 0);
    drain(&mut rx);
    effects::apply_skill_effects(&mut world, PLAYER, PLAYER + 1, &curse_discord());
    assert!(has_sm(&drain(&mut rx), sm_ids::INVALID_TARGET));
}

// ---------------------------------------------------------------------------
// Marker debuffs, Clan Gate and fixed damage
// ---------------------------------------------------------------------------

const OTHER_PLAYER: i32 = 7102;

fn world_with_two_players() -> (
    World,
    UnboundedReceiver<bytes::Bytes>,
    UnboundedReceiver<bytes::Bytes>,
) {
    let (mut world, _db, _link) = cast_test_world();
    world.data.skill_data = crate::data::dist::skills_owned();
    let mut rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let mut other_rx = ingame_caster(&mut world, CID + 1, OTHER_PLAYER, 20, 0);
    drain(&mut rx);
    drain(&mut other_rx);
    (world, rx, other_rx)
}

fn land_real_skill(world: &mut World, skill_id: i32, caster: i32, target: i32) {
    let skill = world.data.skill_data.get(skill_id, 1).unwrap().clone();
    crate::game_loop::skills::effects::apply_skill_effects(world, caster, target, &skill);
}

#[test]
fn gaze_of_watcher_lands_as_a_debuff() {
    const GAZE_OF_WATCHER: i32 = 4547;
    let (mut world, ..) = world_with_two_players();
    world.force_rolls([0; 5]);
    land_real_skill(&mut world, GAZE_OF_WATCHER, PLAYER, OTHER_PLAYER);
    let buffs = world.objects.get_component::<Buffs>(&OTHER_PLAYER).unwrap();
    assert!(buffs.0.iter().any(|b| b.skill_id == GAZE_OF_WATCHER));
}

#[test]
fn curse_of_lake_ghost_and_day_of_doom_carry_the_debuff_effect() {
    let skills = crate::data::dist::skills();
    for skill_id in [4382, 5145] {
        let skill = skills.get(skill_id, 1).unwrap();
        assert!(
            skill
                .effects
                .iter()
                .any(|e| matches!(e, SkillEffect::Debuff)),
            "{skill_id}"
        );
    }
}

#[test]
fn clan_gate_tells_the_other_clan_members_and_not_the_caster() {
    const CLAN_GATE: i32 = 3632;
    const CLAN: i32 = 77;
    let (mut world, mut rx, mut other_rx) = world_with_two_players();
    let mut clan = test_clan(CLAN, PLAYER);
    clan.members = vec![clan_member_p(PLAYER), clan_member_p(OTHER_PLAYER)];
    world.clans.insert(CLAN, clan);
    for player in [PLAYER, OTHER_PLAYER] {
        world
            .objects
            .get_component_mut::<Player>(&player)
            .unwrap()
            .clan_id = CLAN;
    }

    land_real_skill(&mut world, CLAN_GATE, PLAYER, PLAYER);
    let portal_message = sm_ids::COURT_MAGICIAN_THE_PORTAL_HAS_BEEN_CREATED;
    assert!(has_sm(&drain(&mut other_rx), portal_message));
    assert!(!has_sm(&drain(&mut rx), portal_message));
}

#[test]
fn forgiveness_and_pardon_take_a_fixed_amount_of_hp() {
    const TARGET: i32 = NPC_OID + 700;
    const MAX_HP: i32 = 10_000;
    let hp = |world: &World| {
        world
            .objects
            .get_component::<Vitals>(&TARGET)
            .unwrap()
            .cur_hp
    };
    for (skill_id, damage) in [(3260, 100.0), (3262, 200.0)] {
        let (mut world, mut rx, _other_rx) = world_with_two_players();
        add_test_npc(&mut world, TARGET, 13031, "Monster", 70, 60, 0, 0);
        let vitals = world.objects.get_component_mut::<Vitals>(&TARGET).unwrap();
        vitals.max_hp = MAX_HP;
        vitals.cur_hp = f64::from(MAX_HP);

        land_real_skill(&mut world, skill_id, PLAYER, TARGET);
        assert_eq!(hp(&world), f64::from(MAX_HP) - damage);
        assert!(has_sm(&drain(&mut rx), sm_ids::YOU_HIT_FOR_S1_DAMAGE));

        world
            .objects
            .get_component_mut::<Vitals>(&PLAYER)
            .unwrap()
            .dead = true;
        land_real_skill(&mut world, skill_id, PLAYER, TARGET);
        assert_eq!(hp(&world), f64::from(MAX_HP) - damage, "a dead caster");
    }
}
