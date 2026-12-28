//! The raid curse — G23's named gate clause.

use super::*;
use crate::game_loop::abnormal::has_buff;

const PLAYER: i32 = 9950;
const CID: u32 = 1;
const BOSS: i32 = NPC_OID + 40;
const BOSS_NPC: i32 = 29001;
const MOB_NPC: i32 = 29002;

/// 4515 `RAID_CURSE2` — petrification, for laying hands on the boss.
const RAID_CURSE2: i32 = 4515;
/// 4215 `RAID_CURSE` — silence, for helping from a distance.
const RAID_CURSE: i32 = 4215;

fn curse_world() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, l) = combat_test_world();
    for (id, kind) in [(BOSS_NPC, "RaidBoss"), (MOB_NPC, "Monster")] {
        register_npc_hp(&mut world, id, kind, 20, 100_000.0);
    }
    for (id, effects) in [
        (
            RAID_CURSE2,
            vec![model::skill::effects::SkillEffect::BlockActions { conditional: false }],
        ),
        (
            RAID_CURSE,
            vec![model::skill::effects::SkillEffect::StatModifier(
                model::skill::effects::StatModifierEffect {
                    stat: Stat::RunSpeed,
                    mode: model::stats::StatModifierType::Diff,
                    amount: -1.0,
                    ..Default::default()
                },
            )],
        ),
    ] {
        world.data.skill_data.insert_for_test(Skill {
            id,
            level: 1,
            abnormal_time: 120,
            effects,
            ..Default::default()
        });
    }
    (world, db, l)
}

fn set_level(world: &mut World, oid: i32, level: i32) {
    world
        .objects
        .get_component_mut::<Player>(&oid)
        .unwrap()
        .level = level;
}

/// An over-levelled attacker is petrified. The boss is level 20, so 29 is the
/// first cursed level (Java's `> level + 8`).
#[test]
fn attacking_a_raid_boss_nine_levels_below_curses_the_attacker() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_test_npc(&mut world, BOSS, BOSS_NPC, "RaidBoss", 20, 60, 0, 0);
    set_level(&mut world, PLAYER, 29);

    crate::game_loop::raid_curse::on_raid_attacked(&mut world, BOSS, PLAYER);
    assert!(
        has_buff(&world, PLAYER, RAID_CURSE2),
        "petrified for attacking it"
    );
}

/// Exactly 8 levels above is **not** cursed — the boundary Java writes as
/// `> level + 8`, and the one an "improvement" to `>= 9` would move.
#[test]
fn eight_levels_above_is_not_cursed() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_test_npc(&mut world, BOSS, BOSS_NPC, "RaidBoss", 20, 60, 0, 0);
    set_level(&mut world, PLAYER, 28);

    crate::game_loop::raid_curse::on_raid_attacked(&mut world, BOSS, PLAYER);
    assert!(
        !has_buff(&world, PLAYER, RAID_CURSE2),
        "28 vs 20 is exactly 8 — no curse"
    );
}

/// An ordinary monster never curses, however over-levelled the attacker.
#[test]
fn an_ordinary_monster_does_not_curse() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_test_npc(&mut world, BOSS, MOB_NPC, "Monster", 20, 60, 0, 0);
    set_level(&mut world, PLAYER, 80);

    crate::game_loop::raid_curse::on_raid_attacked(&mut world, BOSS, PLAYER);
    assert!(!has_buff(&world, PLAYER, RAID_CURSE2));
}

/// `DisableRaidCurse` is honoured rather than assumed.
#[test]
fn the_disable_config_is_honoured() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_test_npc(&mut world, BOSS, BOSS_NPC, "RaidBoss", 20, 60, 0, 0);
    set_level(&mut world, PLAYER, 40);
    world.cfg.npc.disable_raid_curse = true;

    crate::game_loop::raid_curse::on_raid_attacked(&mut world, BOSS, PLAYER);
    assert!(!has_buff(&world, PLAYER, RAID_CURSE2));
}

/// Casting a **bad** skill near a boss that is fighting petrifies; a **good**
/// one silences. This is the clause the damage-side check never sees — a
/// high-level player buffing a low-level party from outside the fight.
#[test]
fn casting_near_a_fighting_raid_boss_curses_by_skill_kind() {
    for (is_bad, expected) in [(true, RAID_CURSE2), (false, RAID_CURSE)] {
        let (mut world, _db, _l) = curse_world();
        let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
        add_test_npc(&mut world, BOSS, BOSS_NPC, "RaidBoss", 20, 60, 0, 0);
        set_level(&mut world, PLAYER, 40);
        // The boss must be in combat: someone else is fighting it.
        world
            .objects
            .get_component_mut::<AggroList>(&BOSS)
            .unwrap()
            .0
            .entry(PLAYER + 1)
            .or_default()
            .damage = 100.0;

        crate::game_loop::raid_curse::on_skill_cast_near_raid(&mut world, PLAYER, is_bad);
        assert!(
            has_buff(&world, PLAYER, expected),
            "is_bad={is_bad} should apply {expected}"
        );
    }
}

/// An **idle** boss curses nobody — casting near one that is not fighting is
/// free, which is what keeps ordinary travel past a spawn point safe.
#[test]
fn casting_near_an_idle_raid_boss_is_free() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_test_npc(&mut world, BOSS, BOSS_NPC, "RaidBoss", 20, 60, 0, 0);
    set_level(&mut world, PLAYER, 40);

    crate::game_loop::raid_curse::on_skill_cast_near_raid(&mut world, PLAYER, true);
    assert!(
        !has_buff(&world, PLAYER, RAID_CURSE2),
        "an idle boss does not curse"
    );
}

/// End-to-end through the real damage path: the helper being right proves
/// nothing if `apply_physical_damage` never calls it. Also pins Java's
/// ordering — *"in retail you deal damage to raid before curse"* — so the hit
/// that earns the curse still lands.
#[test]
fn a_real_hit_curses_and_still_deals_its_damage() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_test_npc(&mut world, BOSS, BOSS_NPC, "RaidBoss", 20, 60, 0, 0);
    set_level(&mut world, PLAYER, 40);

    let before = world.objects.get_component::<Vitals>(&BOSS).unwrap().cur_hp;
    combat::apply_physical_damage(&mut world, PLAYER, BOSS, 500.0, false, false);

    assert!(
        has_buff(&world, PLAYER, RAID_CURSE2),
        "the attacker was cursed"
    );
    assert!(
        world.objects.get_component::<Vitals>(&BOSS).unwrap().cur_hp < before,
        "and the hit still dealt its damage"
    );
}

const SERVITOR: i32 = BOSS + 1;
const SERVITOR_NPC: i32 = 39970;

fn spawn_servitor(world: &mut World, level: i32) {
    add_test_npc(world, SERVITOR, SERVITOR_NPC, "Servitor", level, 30, 0, 0);
    world.objects.add_components(
        &SERVITOR,
        model::components::summons::ServitorOf {
            owner_object_id: PLAYER,
            reference_skill: 0,
            expires_at_tick: u64::MAX,
            life_time_secs: 0,
            following: true,
            defending: false,
            consume_item_id: 0,
            consume_item_count: 0,
            next_consume_tick: u64::MAX,
        },
    );
}

fn hate_of_boss(world: &World, target: i32) -> f64 {
    world
        .objects
        .get_component::<AggroList>(&BOSS)
        .and_then(|aggro| aggro.0.get(&target).map(|info| info.hate))
        .unwrap_or(0.0)
}

#[test]
fn a_servitor_of_too_high_a_level_is_cursed_instead_of_its_master() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_test_npc(&mut world, BOSS, BOSS_NPC, "RaidBoss", 20, 60, 0, 0);
    spawn_servitor(&mut world, 29);

    combat::apply_physical_damage(&mut world, SERVITOR, BOSS, 50.0, false, false);
    assert!(has_buff(&world, SERVITOR, RAID_CURSE2));
    assert!(!has_buff(&world, PLAYER, RAID_CURSE2));
}

/// The level that counts is the one of the creature that hits.
#[test]
fn a_low_servitor_of_a_strong_master_is_not_cursed() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_test_npc(&mut world, BOSS, BOSS_NPC, "RaidBoss", 20, 60, 0, 0);
    set_level(&mut world, PLAYER, 80);
    spawn_servitor(&mut world, 28);

    combat::apply_physical_damage(&mut world, SERVITOR, BOSS, 50.0, false, false);
    assert!(!has_buff(&world, SERVITOR, RAID_CURSE2));
    assert!(!has_buff(&world, PLAYER, RAID_CURSE2));
    assert!(hate_of_boss(&world, SERVITOR) > 0.0);
}

#[test]
fn a_strong_servitor_that_casts_near_the_fight_is_silenced() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_test_npc(&mut world, BOSS, BOSS_NPC, "RaidBoss", 20, 60, 0, 0);
    spawn_servitor(&mut world, 40);
    combat::npc_receive_damage(&mut world, BOSS, PLAYER, 10.0, true);
    const BUFF: i32 = 90_001;
    world.data.skill_data.insert_for_test(Skill {
        id: BUFF,
        level: 1,
        target_type: model::skill::target::TargetType::Self_,
        ..Default::default()
    });

    crate::game_loop::servitor::summon_use_skill(
        &mut world, PLAYER, SERVITOR, BUFF, 1, None, false,
    );
    assert!(has_buff(&world, SERVITOR, RAID_CURSE));
    assert!(!has_buff(&world, PLAYER, RAID_CURSE));
}

/// The boss keeps the damage of a cursed attacker but no longer fights them.
#[test]
fn the_boss_and_its_minions_forget_the_cursed_attacker() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_test_npc(&mut world, BOSS, BOSS_NPC, "RaidBoss", 20, 60, 0, 0);
    let minion = BOSS + 2;
    add_test_npc(&mut world, minion, MOB_NPC, "Monster", 20, 90, 0, 0);
    world
        .objects
        .add_components(&minion, crate::game_loop::npc::minions::MinionOf(BOSS));
    world
        .objects
        .add_components(&BOSS, crate::game_loop::npc::minions::Minions(vec![minion]));
    set_level(&mut world, PLAYER, 29);

    combat::apply_physical_damage(&mut world, PLAYER, BOSS, 50.0, false, false);
    let is_fighting = |world: &World, npc: i32| {
        world.objects.get_component::<NpcAi>(&npc).unwrap().intention == NpcIntention::Attack
    };
    assert_eq!(hate_of_boss(&world, PLAYER), 0.0);
    assert!(!is_fighting(&world, minion));
    let aggro = world.objects.get_component::<AggroList>(&BOSS).unwrap();
    assert!(aggro.0[&PLAYER].damage > 0.0);

    let hp_before = pvit(&world, PLAYER).cur_hp;
    advance_world(&mut world, 30);
    assert!(!is_fighting(&world, BOSS));
    assert_eq!(pvit(&world, PLAYER).cur_hp, hp_before);
}

const HINDER_STRIDER: i32 = 4258;

/// Whether a boss of this kind casts Hinder Strider on a rider that hits it
/// while it runs after them.
fn slows_a_strider_rider(boss_npc_id: i32, type_name: &str) -> bool {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    register_npc_hp(&mut world, boss_npc_id, type_name, 20, 100_000.0);
    add_test_npc(&mut world, BOSS, boss_npc_id, type_name, 20, 600, 0, 0);
    world.data.skill_data.insert_for_test(Skill {
        id: HINDER_STRIDER,
        level: 1,
        target_type: model::skill::target::TargetType::Target,
        cast_range: 1000,
        hit_time: 500,
        abnormal_time: 1200,
        is_debuff: true,
        effects: vec![model::skill::effects::SkillEffect::StatModifier(
            model::skill::effects::StatModifierEffect {
                stat: Stat::RunSpeed,
                mode: model::stats::StatModifierType::Per,
                amount: -30.0,
                ..Default::default()
            },
        )],
        ..Default::default()
    });
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .mount_type = 1;
    combat::npc_receive_damage(&mut world, BOSS, PLAYER, 10.0, true);
    advance_world(&mut world, 5);
    combat::npc_receive_damage(&mut world, BOSS, PLAYER, 10.0, true);
    advance_world(&mut world, 30);
    has_buff(&world, PLAYER, HINDER_STRIDER)
}

#[test]
fn raid_bosses_slow_strider_riders() {
    use crate::scripts::{dr_chaos::CHAOS_GOLEM, orfen::ORFEN, queen_ant::QUEEN_ANT};
    const CORE: i32 = 29006;
    assert!(slows_a_strider_rider(39971, "RaidBoss"));
    for boss in [QUEEN_ANT, ORFEN, CHAOS_GOLEM] {
        assert!(slows_a_strider_rider(boss, "GrandBoss"), "{boss}");
    }
    assert!(!slows_a_strider_rider(CORE, "GrandBoss"));
    assert!(!slows_a_strider_rider(39972, "Monster"));
}

// ---------------------------------------------------------------------------
// Raid points (slice 2)
// ---------------------------------------------------------------------------

fn points_of(world: &World, oid: i32) -> i32 {
    world.raid_points.total(oid)
}

/// CT_0 `level / 2 + Rnd.get(-5, 5)`, with the roll forced to its middle.
fn expected_points(world: &World) -> i32 {
    crate::game_loop::helpers::level_of(world, BOSS).unwrap() / 2
}

/// Killing a raid boss gives the killer `level / 2 ± 5` points for that boss,
/// and the record shows them with rank 1.
#[test]
fn killing_a_raid_boss_awards_raid_points() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_test_npc(&mut world, BOSS, BOSS_NPC, "RaidBoss", 20, 60, 0, 0);

    world.force_rolls(std::iter::repeat_n(5, 64));
    crate::game_loop::npc::npc_do_die(&mut world, BOSS, PLAYER);
    let want = expected_points(&world);
    assert!(want > 0);
    assert_eq!(points_of(&world, PLAYER), want);
    assert_eq!(world.raid_points.0[&PLAYER][&BOSS_NPC], want, "kept per boss");
    assert_eq!(world.raid_points.rank_list()[&PLAYER], 1);
}

/// An ordinary monster awards none.
#[test]
fn an_ordinary_monster_awards_no_raid_points() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_test_npc(&mut world, BOSS, MOB_NPC, "Monster", 20, 60, 0, 0);

    crate::game_loop::npc::npc_do_die(&mut world, BOSS, PLAYER);
    assert_eq!(points_of(&world, PLAYER), 0);
}

/// Every party member gets the full award, wherever they stand (CT_0 has no
/// split and no range check).
#[test]
fn every_party_member_earns_the_raid_points() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let mate = PLAYER + 1;
    let _rx2 = ingame_caster(&mut world, CID + 1, mate, 40, 0);
    add_test_npc(&mut world, BOSS, BOSS_NPC, "RaidBoss", 20, 60, 0, 0);
    make_party(&mut world, &[PLAYER, mate], LootRule::FindersKeepers);
    world
        .objects
        .get_component_mut::<Position>(&mate)
        .unwrap()
        .x += 100_000;

    world.force_rolls(std::iter::repeat_n(5, 64));
    crate::game_loop::npc::npc_do_die(&mut world, BOSS, PLAYER);
    let want = expected_points(&world);
    assert_eq!(points_of(&world, PLAYER), want);
    assert_eq!(points_of(&world, mate), want, "far away, still rewarded");
}

/// The monthly reset pays the clan of a ranked member and wipes the points.
#[test]
fn the_monthly_reset_pays_clan_reputation_and_wipes_the_points() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let clan_id = 77;
    let mut clan = test_clan(clan_id, PLAYER);
    clan.members.push(clan_leader(PLAYER));
    world.clans.insert(clan_id, clan);
    world.raid_points.0.entry(PLAYER).or_default().insert(BOSS_NPC, 10);
    let before = world.clans[&clan_id].reputation_score;
    crate::game_loop::npc::raid_points::reset(&mut world);
    assert_eq!(world.clans[&clan_id].reputation_score, before + 1250, "1st place");
    assert!(world.raid_points.0.is_empty());
}

/// CT_0's datapack carries no `<acquire raidPoints>`: raid points come from
/// `RaidBoss.doDie`'s formula, and the port no longer reads the attribute.
#[test]
fn the_ct0_datapack_ships_no_raid_points() {
    let dir = format!("{}data/stats/npcs", crate::data::DIST_GAME);
    for entry in std::fs::read_dir(&dir).expect("npc dir") {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "xml") {
            let body = std::fs::read_to_string(&path).unwrap();
            assert!(!body.contains("raidPoints"), "{path:?}");
        }
    }
}
