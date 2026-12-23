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
