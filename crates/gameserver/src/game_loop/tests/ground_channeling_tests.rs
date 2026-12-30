//! Skills cast on the ground, and channeled skills that repeat their effects and MP cost on
//! every tick.

use super::*;

use crate::model::components::combat::Casting;
use crate::model::components::space::GroundSkillTarget;
use crate::model::components::stats::Vitals;
use crate::model::skill::Skill;
use crate::model::skill::effects::SkillEffect;
use crate::model::skill::target::{AffectObject, AffectScope, OperateType, TargetType};

const CASTER: i32 = 2001;
const CID: u32 = 1;

/// A Volcano in miniature: 100 ms to first tick, 200 ms per tick, a short
/// channel — real geometry, test-sized clock.
fn volcano_like(id: i32) -> Skill {
    Skill {
        id,
        name: format!("Test Volcano {id}"),
        operate_type: OperateType::Channeling,
        target_type: TargetType::Ground,
        affect_scope: AffectScope::PointBlank,
        affect_object: AffectObject::NotFriend,
        affect_range: 200,
        cast_range: 900,
        effect_range: 1000,
        effect_point: -676,
        magic_type: 1,
        hit_time: 1500,
        mp_per_channeling: 10,
        // The real Volcano names itself too.
        channeling_skill_id: id,
        channeling_tick_ms: 200,
        channeling_start_ms: 100,
        // Tiny power: the default test template has almost no m.def, so a
        // realistic power one-shots even a 100k-HP fixture.
        channeling_effects: vec![SkillEffect::MagicalAttack { power: 1.0 }],
        ..Default::default()
    }
}

/// The ex-0x41 body: `x, y, z, skillId, ctrl(int), shift(byte)`.
fn ground_body(x: i32, y: i32, z: i32, skill_id: i32, shift: bool) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_i32(x);
    w.write_i32(y);
    w.write_i32(z);
    w.write_i32(skill_id);
    w.write_i32(0);
    w.write_u8(u8::from(shift));
    w.into_bytes()
}

fn hp_of(world: &World, oid: i32) -> f64 {
    world.objects.get_component::<Vitals>(&oid).unwrap().cur_hp
}

fn mp_of(world: &World, oid: i32) -> f64 {
    world.objects.get_component::<Vitals>(&oid).unwrap().cur_mp
}

// ---------------------------------------------------------------------------
// Dist parse
// ---------------------------------------------------------------------------

/// Volcano (1419) is a channeled skill on the ground. It does its damage in ticks, costs MP
/// for each and uses up one Magic Symbol (8876).
#[test]
fn volcano_parses_as_a_channeling_ground_cast() {
    let sd = dist::skills_owned();
    let volcano = sd.get(1419, 1).expect("Volcano lvl 1");
    assert_eq!(volcano.operate_type, OperateType::Channeling);
    assert_eq!(volcano.target_type, TargetType::Ground);
    assert_eq!(volcano.affect_scope, AffectScope::PointBlank);
    assert_eq!(volcano.channeling_tick_ms, 2000);
    assert_eq!(volcano.channeling_start_ms, 3000);
    assert_eq!(volcano.mp_per_channeling, 80);
    assert_eq!(volcano.item_consume_id, 8876);
    assert_eq!(volcano.item_consume_count, 1);
    assert!(
        volcano
            .channeling_effects
            .iter()
            .any(|e| matches!(e, SkillEffect::MagicalAttack { power } if *power == 500.0)),
        "the tick payload is MagicalAttack 500: {:?}",
        volcano.channeling_effects
    );
    assert!(volcano.effects.is_empty(), "nothing lands at cast finish");
    // Without `mpPerChanneling` each tick costs the `mpConsume` of the skill.
    let sonic_buster = sd.get(9, 1).expect("Sonic Buster lvl 1");
    assert_eq!(sonic_buster.mp_per_channeling, sonic_buster.mp_consume);
}

// ---------------------------------------------------------------------------
// The happy path
// ---------------------------------------------------------------------------

/// The full flow: ex 0x41 → cast starts → ticks burn the mob standing at the
/// ground point, drain the caster's MP per tick, and never touch the caster
/// or a mob outside the circle.
#[test]
fn ground_channel_burns_the_point_not_the_caster() {
    let (mut world, _db, _l) = cast_test_world();
    let mut out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let skill = volcano_like(9200);
    learn_skill(&mut world, CASTER, &skill);
    let (in_fire, outside) = (NPC_OID, NPC_OID + 1);
    add_test_npc(&mut world, in_fire, 20001, "Monster", 5, 500, 0, 0);
    add_test_npc(&mut world, outside, 20001, "Monster", 5, 900, 0, 0);
    // The fixture caster has 50 MP; give the channel room to breathe. The mob
    // gets a deep HP pool so it survives (a dead mob despawns mid-test).
    world
        .objects
        .get_component_mut::<Vitals>(&CASTER)
        .unwrap()
        .cur_mp = 10_000.0;
    {
        let v = world.objects.get_component_mut::<Vitals>(&in_fire).unwrap();
        v.max_hp = 100_000;
        v.cur_hp = 100_000.0;
    }
    drain(&mut out);

    let mp_before = mp_of(&world, CASTER);
    let hp_before = hp_of(&world, in_fire);
    let outside_before = hp_of(&world, outside);
    let caster_hp_before = hp_of(&world, CASTER);
    handle_request_magic_skill_use_ground(&mut world, CID, &ground_body(500, 0, 0, 9200, false));
    assert!(
        world.objects.has_component::<Casting>(&CASTER),
        "the ground cast starts"
    );
    assert_eq!(
        world
            .objects
            .get_component::<GroundSkillTarget>(&CASTER)
            .map(|g| (g.x, g.y)),
        Some((500, 0)),
        "the world position is stored"
    );

    // 10 ticks = 1 s: first channel tick at 100 ms, then every 200 ms.
    advance_ticks(&mut world, 10);
    assert!(
        hp_of(&world, in_fire) < hp_before,
        "the mob at the ground point burns"
    );
    assert_eq!(
        hp_of(&world, outside),
        outside_before,
        "400 units outside the circle: untouched"
    );
    assert!(
        mp_of(&world, CASTER) < mp_before,
        "each tick drains mpPerChanneling"
    );
    // (No caster-HP assertion here: the burned mob legitimately fights back,
    // so "the volcano doesn't self-hit" is pinned at the sweep level below.)
    let _ = caster_hp_before;
}

/// The caster is never hit, even if the skill affects everybody.
#[test]
fn the_ground_sweep_excludes_the_caster() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 500, 0);
    let mob = NPC_OID;
    add_test_npc(&mut world, mob, 20001, "Monster", 5, 520, 0, 0);
    // The caster stands INSIDE their own blast circle.
    world
        .objects
        .add_components(&CASTER, GroundSkillTarget { x: 500, y: 0, z: 0 });
    let mut skill = volcano_like(9210);
    skill.affect_object = AffectObject::All;

    let hit = affect::targets_affected(&mut world, CASTER, CASTER, &skill);
    assert!(hit.contains(&mob), "the mob in the circle is swept");
    assert!(
        !hit.contains(&CASTER),
        "the caster never is, even under ALL"
    );
}

/// The ticks die with the cast: once the channel has run its course, further
/// world ticks deal no more damage.
#[test]
fn ticks_stop_when_the_cast_ends() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let skill = volcano_like(9201);
    learn_skill(&mut world, CASTER, &skill);
    let mob = NPC_OID;
    add_test_npc(&mut world, mob, 20001, "Monster", 5, 500, 0, 0);
    world
        .objects
        .get_component_mut::<Vitals>(&CASTER)
        .unwrap()
        .cur_mp = 10_000.0;
    {
        let v = world.objects.get_component_mut::<Vitals>(&mob).unwrap();
        v.max_hp = 100_000;
        v.cur_hp = 100_000.0;
    }

    handle_request_magic_skill_use_ground(&mut world, CID, &ground_body(500, 0, 0, 9201, false));
    // Run far past the full cast (hit ≈ 1 s + cancel 2866 ms ≈ 39 ticks).
    advance_ticks(&mut world, 60);
    assert!(
        !world.objects.has_component::<Casting>(&CASTER),
        "the cast is long over"
    );
    let hp_after_cast = hp_of(&world, mob);
    assert!(hp_after_cast < 100_000.0, "sanity: the channel did damage");

    advance_ticks(&mut world, 20);
    assert_eq!(
        hp_of(&world, mob),
        hp_after_cast,
        "no tick survives the cast that owned it"
    );
}

/// A mob that walks into the fire mid-channel starts burning: the tick
/// re-sweeps the scope every time instead of freezing the target list.
#[test]
fn a_mob_walking_in_mid_channel_burns() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let skill = volcano_like(9202);
    learn_skill(&mut world, CASTER, &skill);
    let latecomer = NPC_OID;
    // Starts outside the 200 circle around (500, 0)…
    add_test_npc(&mut world, latecomer, 20001, "Monster", 5, 850, 0, 0);
    {
        let v = world
            .objects
            .get_component_mut::<Vitals>(&latecomer)
            .unwrap();
        v.max_hp = 100_000;
        v.cur_hp = 100_000.0;
    }
    world
        .objects
        .get_component_mut::<Vitals>(&CASTER)
        .unwrap()
        .cur_mp = 10_000.0;

    handle_request_magic_skill_use_ground(&mut world, CID, &ground_body(500, 0, 0, 9202, false));
    advance_ticks(&mut world, 5);
    assert_eq!(
        hp_of(&world, latecomer),
        100_000.0,
        "outside the circle: safe so far"
    );

    // …then steps onto the point while the channel is still running.
    world
        .objects
        .get_component_mut::<Position>(&latecomer)
        .unwrap()
        .x = 500;
    advance_ticks(&mut world, 10);
    assert!(
        hp_of(&world, latecomer) < 100_000.0,
        "the re-sweep catches the latecomer"
    );
}

/// MP starvation mid-channel aborts the cast — SM 140's branch — instead of
/// ticking for free.
#[test]
fn mp_starvation_aborts_the_channel() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let mut skill = volcano_like(9203);
    skill.mp_per_channeling = 20;
    learn_skill(&mut world, CASTER, &skill);
    let mob = NPC_OID;
    add_test_npc(&mut world, mob, 20001, "Monster", 5, 500, 0, 0);
    // Enough MP for two ticks, nowhere near the full channel.
    world
        .objects
        .get_component_mut::<Vitals>(&CASTER)
        .unwrap()
        .cur_mp = 45.0;

    handle_request_magic_skill_use_ground(&mut world, CID, &ground_body(500, 0, 0, 9203, false));
    assert!(world.objects.has_component::<Casting>(&CASTER));
    advance_ticks(&mut world, 15);
    assert!(
        !world.objects.has_component::<Casting>(&CASTER),
        "the third tick found the tank empty and aborted the cast"
    );
}

// ---------------------------------------------------------------------------
// Ground validation
// ---------------------------------------------------------------------------

/// The client sends the position in a separate packet (0xD0:0x41) before the cast.
#[test]
fn ground_cast_without_a_position_is_refused() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let skill = volcano_like(9204);
    learn_skill(&mut world, CASTER, &skill);

    use_magic(&mut world, CID, CASTER, 9204, false, false);
    assert!(
        !world.objects.has_component::<Casting>(&CASTER),
        "no stored world position → ActionFailed, no cast"
    );
}

/// With shift the player does not walk to a point that is out of range, so the cast is
/// refused.
#[test]
fn shift_refuses_a_far_ground_point() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let skill = volcano_like(9205);
    learn_skill(&mut world, CASTER, &skill);

    handle_request_magic_skill_use_ground(&mut world, CID, &ground_body(1500, 0, 0, 9205, true));
    assert!(
        !world.objects.has_component::<Casting>(&CASTER),
        "1500 > castRange 900 with dontMove → refused"
    );

    handle_request_magic_skill_use_ground(&mut world, CID, &ground_body(1500, 0, 0, 9205, false));
    assert!(
        world.objects.has_component::<Casting>(&CASTER),
        "without shift the Ground handler applies no range gate (Java's client \
         constrains the cursor; the server casts as told)"
    );
}

// ---------------------------------------------------------------------------
// Static cast time
// ---------------------------------------------------------------------------

/// The casting speed shortens a normal cast, but not a channeled one.
#[test]
fn channeling_cast_time_is_static() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);

    let channel = Skill {
        channeling_skill_id: 9206,
        ..volcano_like(9206)
    };
    let active = Skill {
        operate_type: OperateType::Active,
        ..volcano_like(9207)
    };

    let mut combat = *world.objects.get_component::<CombatStats>(&CASTER).unwrap();
    combat.m_atk_spd = 333;
    let total = |combat: &CombatStats, skill: &Skill| {
        let (hit, cancel, _) = formulas::timing::calc_cast_times(combat, skill, false);
        hit + cancel
    };
    let channel_slow = total(&combat, &channel);
    let active_slow = total(&combat, &active);
    assert_eq!(channel_slow, 1500, "the channel keeps its raw hit time");

    combat.m_atk_spd = 666;
    assert_eq!(
        total(&combat, &channel),
        channel_slow,
        "the channel never shortens"
    );
    assert!(
        total(&combat, &active) < active_slow,
        "sanity: the same shape as Active does"
    );
}

// ---------------------------------------------------------------------------
// Reagent gate + consume
// ---------------------------------------------------------------------------

/// The Magic Symbol is used up when the cast starts and not when it ends.
#[test]
fn reagent_is_required_and_consumed_at_cast_start() {
    let (mut world, _db, _l) = cast_test_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let mut skill = volcano_like(9208);
    skill.item_consume_id = 8876;
    skill.item_consume_count = 1;
    learn_skill(&mut world, CASTER, &skill);

    handle_request_magic_skill_use_ground(&mut world, CID, &ground_body(500, 0, 0, 9208, false));
    assert!(
        !world.objects.has_component::<Casting>(&CASTER),
        "no Magic Symbol → the reagent gate refuses"
    );

    {
        let World { objects, data, .. } = &mut world;
        let inv = objects.get_component_mut::<Inventory>(&CASTER).unwrap();
        inv.add_item(&data.item_data, 990_001, 8876, 2);
    }
    handle_request_magic_skill_use_ground(&mut world, CID, &ground_body(500, 0, 0, 9208, false));
    assert!(
        world.objects.has_component::<Casting>(&CASTER),
        "with a symbol it casts"
    );
    let left = world
        .objects
        .get_component::<Inventory>(&CASTER)
        .unwrap()
        .count_of(8876);
    assert_eq!(left, 1, "one symbol paid at cast start");
}

// ---------------------------------------------------------------------------
// `channelingSkillId` — the stacking channeled buff (Battle/Spell Stance)
// ---------------------------------------------------------------------------

/// The channeled skill: three levels, a stat pump per level, so the *level*
/// that lands is observable.
const CHANNELED: i32 = 9310;
/// A stance that is channeled and has no `<channelingEffects>` of its own.
const STANCE: i32 = 9311;
const ALLY: i32 = 2002;
const ALLY2: i32 = 2003;

fn channeled_skill(level: i32) -> Skill {
    Skill {
        id: CHANNELED,
        level,
        name: format!("Battle Force {level}"),
        operate_type: OperateType::Active,
        target_type: TargetType::Self_,
        is_continuous: true,
        abnormal_time: 15,
        abnormal_level: level,
        abnormal_type: "PHYSICAL_STANCE".into(),
        magic_type: 2,
        effects: vec![SkillEffect::StatModifier(
            model::skill::effects::StatModifierEffect {
                stat: Stat::PhysicalAttack,
                mode: model::stats::StatModifierType::Diff,
                amount: (5 * level) as f64,
                armor_condition: 0,
                weapon_condition: 0,
                qualifier: None,
                two_handed: false,
                hp_percent: 0,
            },
        )],
        ..Default::default()
    }
}

fn stance_skill() -> Skill {
    Skill {
        id: STANCE,
        level: 1,
        name: "Battle Stance".into(),
        operate_type: OperateType::Channeling,
        target_type: TargetType::Target,
        affect_scope: AffectScope::Single,
        affect_object: AffectObject::All,
        cast_range: 400,
        effect_range: 600,
        magic_type: 2,
        hit_time: 15000,
        mp_per_channeling: 1,
        channeling_tick_ms: 200,
        channeling_start_ms: 100,
        channeling_skill_id: CHANNELED,
        // Deliberately empty: a `channelingSkillId` skill applies a *named
        // skill*, never channeling effects.
        channeling_effects: Vec::new(),
        ..Default::default()
    }
}

fn stance_world() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, l) = cast_test_world();
    for lvl in 1..=3 {
        world.data.skill_data.insert_for_test(channeled_skill(lvl));
    }
    (world, db, l)
}

fn start_stance(world: &mut World, client: u32, caster: i32, target: i32) {
    world
        .objects
        .add_components(&caster, TargetRef(Some(target)));
    world
        .objects
        .get_component_mut::<Vitals>(&caster)
        .unwrap()
        .cur_mp = 10_000.0;
    handle_request_magic_skill_use(world, client, &magic_skill_use_body(STANCE, false));
}

/// The level of the channeled skill is the number of players who channel it.
#[test]
fn a_single_channeler_applies_the_channeled_skill_at_level_one() {
    let (mut world, _db, _l) = stance_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let _ally = ingame_caster(&mut world, 2, ALLY, 50, 0);
    let stance = stance_skill();
    learn_skill(&mut world, CASTER, &stance);

    start_stance(&mut world, CID, CASTER, ALLY);
    advance_ticks(&mut world, 10);

    assert_eq!(
        buff_level(&world, ALLY, CHANNELED),
        Some(1),
        "one channeler → level 1"
    );
}

/// The level is the number of channelers, up to the highest level of the skill.
#[test]
fn two_channelers_stack_the_channeled_skill_to_level_two() {
    let (mut world, _db, _l) = stance_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let _out2 = ingame_caster(&mut world, 3, ALLY2, 10, 0);
    let _ally = ingame_caster(&mut world, 2, ALLY, 50, 0);
    let stance = stance_skill();
    learn_skill(&mut world, CASTER, &stance);
    learn_skill(&mut world, ALLY2, &stance);

    start_stance(&mut world, CID, CASTER, ALLY);
    start_stance(&mut world, 3, ALLY2, ALLY);
    advance_ticks(&mut world, 10);

    assert_eq!(
        buff_level(&world, ALLY, CHANNELED),
        Some(2),
        "two channelers → level 2"
    );
}

/// The level is capped at the channeled skill's max level, so a fourth
/// channeler cannot push Battle Force past 3.
#[test]
fn the_channeled_level_is_capped_at_the_skills_max() {
    let (mut world, _db, _l) = stance_world();
    let _ally = ingame_caster(&mut world, 9, ALLY, 50, 0);
    // Four channelers on one ally.
    let casters = [(CID, CASTER), (3, ALLY2), (4, 2004), (5, 2005)];
    let stance = stance_skill();
    for (cid, oid) in casters {
        let _o = ingame_caster(&mut world, cid, oid, 10, 0);
        learn_skill(&mut world, oid, &stance);
        start_stance(&mut world, cid, oid, ALLY);
    }
    advance_ticks(&mut world, 10);

    assert_eq!(
        buff_level(&world, ALLY, CHANNELED),
        Some(3),
        "four channelers, but the skill only has three levels"
    );
}

/// A channeler who stops no longer counts for the level.
#[test]
fn stopping_a_channel_drops_that_channeler_from_the_stack() {
    let (mut world, _db, _l) = stance_world();
    let _out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let _out2 = ingame_caster(&mut world, 3, ALLY2, 10, 0);
    let _ally = ingame_caster(&mut world, 2, ALLY, 50, 0);
    let stance = stance_skill();
    learn_skill(&mut world, CASTER, &stance);
    learn_skill(&mut world, ALLY2, &stance);
    start_stance(&mut world, CID, CASTER, ALLY);
    start_stance(&mut world, 3, ALLY2, ALLY);
    advance_ticks(&mut world, 10);
    assert_eq!(buff_level(&world, ALLY, CHANNELED), Some(2), "baseline");

    stop_casting(&mut world, ALLY2);

    assert_eq!(
        world
            .channelized
            .get(&ALLY)
            .and_then(|m| m.get(&CHANNELED))
            .map_or(0, |s| s.len()),
        1,
        "only the still-channeling caster remains registered"
    );
}

/// Without an interval a channeled skill never ticks, so it costs nothing and does nothing.
#[test]
fn every_channeled_skill_has_a_tick_interval() {
    let skills = dist::skills_owned();
    for id in [426, 427, 1419, 1420, 1421, 1423, 3626, 3627, 3628] {
        let skill = skills.get(id, 1).unwrap_or_else(|| panic!("skill {id}"));
        assert_eq!(skill.operate_type, OperateType::Channeling, "skill {id}");
        assert_eq!(skill.channeling_tick_ms, 2000, "skill {id}");
    }
}

/// The strongest skills need Battle Force or Spell Force and use it up.
#[test]
fn skills_that_need_a_force_use_it_up() {
    let skills = dist::skills_owned();
    for id in (454..=460).chain(1419..=1428) {
        let skill = skills.get(id, 1).unwrap_or_else(|| panic!("skill {id}"));
        let force = if id < 1000 {
            "PHYSICAL_STANCE"
        } else {
            "MAGICAL_STANCE"
        };
        assert!(
            skill.start_effects.iter().chain(&skill.self_effects).any(
                |effect| matches!(effect, SkillEffect::DispelBySlot { dispel }
                    if dispel.iter().any(|(kind, _)| kind == force))
            ),
            "skill {id}"
        );
    }
}

/// The target of a ground skill is its caster, and the caster is told of the refusal.
#[test]
fn a_refused_ground_skill_tells_the_caster() {
    use crate::model::skill::condition::SkillCondition;
    let (mut world, _db, _l) = cast_test_world();
    let mut out = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let mut skill = volcano_like(9209);
    skill.conditions = vec![SkillCondition::AffectedBySkill {
        skill_id: CHANNELED,
        skill_level: 3,
    }];
    learn_skill(&mut world, CASTER, &skill);
    drain(&mut out);

    handle_request_magic_skill_use_ground(&mut world, CID, &ground_body(500, 0, 0, 9209, false));

    assert!(!world.objects.has_component::<Casting>(&CASTER));
    assert!(has_system_message(
        &drain(&mut out),
        server_packets::sm_ids::S1_CANNOT_BE_USED_DUE_TO_UNSUITABLE_TERMS
    ));
}

/// Battle Force (426) and Spell Force (427) are the learnable skills with a
/// `channelingSkillId`.
#[test]
fn the_real_stances_parse_their_channeling_skill_id() {
    let skills = dist::skills_owned();
    for (stance, channeled) in [(426, 5104), (427, 5105)] {
        let s = skills
            .get(stance, 1)
            .unwrap_or_else(|| panic!("skill {stance}"));
        assert_eq!(
            s.channeling_skill_id, channeled,
            "skill {stance} channels {channeled}"
        );
        assert!(
            s.channeling_effects.is_empty(),
            "and carries no channeling effects — it applies a named skill"
        );
        assert_eq!(
            skills.max_level(channeled),
            3,
            "the channeled skill has three levels to stack into"
        );
    }
}
