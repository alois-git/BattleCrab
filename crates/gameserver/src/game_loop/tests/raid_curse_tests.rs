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

#[test]
fn casting_near_a_fighting_raid_boss_silences() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_test_npc(&mut world, BOSS, BOSS_NPC, "RaidBoss", 20, 60, 0, 0);
    set_level(&mut world, PLAYER, 40);
    record_damage(&mut world, PLAYER + 1, 100.0);

    crate::game_loop::raid_curse::on_skill_cast_near_raid(&mut world, PLAYER);
    assert!(has_buff(&world, PLAYER, RAID_CURSE));
    assert!(!has_buff(&world, PLAYER, RAID_CURSE2));
}

/// An **idle** boss curses nobody — casting near one that is not fighting is
/// free, which is what keeps ordinary travel past a spawn point safe.
#[test]
fn casting_near_an_idle_raid_boss_is_free() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_test_npc(&mut world, BOSS, BOSS_NPC, "RaidBoss", 20, 60, 0, 0);
    set_level(&mut world, PLAYER, 40);

    crate::game_loop::raid_curse::on_skill_cast_near_raid(&mut world, PLAYER);
    assert!(
        !has_buff(&world, PLAYER, RAID_CURSE),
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

const BOSS_POINTS: i32 = 1000;

fn record_damage(world: &mut World, player: i32, damage: f64) {
    let aggro = world.objects.get_component_mut::<AggroList>(&BOSS).unwrap();
    aggro.0.entry(player).or_default().damage = damage;
}

/// Players stand near a level 20 boss who is worth [`BOSS_POINTS`].
fn boss_fight(players: &[i32]) -> (World, Vec<UnboundedReceiver<bytes::Bytes>>) {
    let (mut world, _db, _l) = curse_world();
    let mut template = world.data.npc_data.get(BOSS_NPC).unwrap().clone();
    template.raid_points = BOSS_POINTS;
    world.data.npc_data.insert_for_test(template);
    add_test_npc(&mut world, BOSS, BOSS_NPC, "RaidBoss", 20, 60, 0, 0);
    let receivers = (CID..)
        .zip(players)
        .map(|(client_id, &player)| ingame_caster(&mut world, client_id, player, 0, 0))
        .collect();
    for &player in players {
        set_level(&mut world, player, 20);
    }
    (world, receivers)
}

fn kill_boss(world: &mut World, damages: &[(i32, f64)]) {
    for &(player, damage) in damages {
        record_damage(world, player, damage);
    }
    crate::game_loop::npc::npc_do_die(world, BOSS, damages[0].0);
}

#[test]
fn raid_points_are_shared_by_damage() {
    const OTHER: i32 = PLAYER + 1;
    let (mut world, mut receivers) = boss_fight(&[PLAYER, OTHER]);
    for rx in &mut receivers {
        drain(rx);
    }
    kill_boss(&mut world, &[(PLAYER, 750.0), (OTHER, 250.0)]);

    assert_eq!(points_of(&world, PLAYER), 750);
    assert_eq!(points_of(&world, OTHER), 250);
    assert_eq!(
        world.raid_points.0[&PLAYER][&BOSS_NPC], 750,
        "kept per boss"
    );
    assert_eq!(world.raid_points.rank_list()[&PLAYER], 1);
    let messages = ids_after_opcode(
        &drain(&mut receivers[1]),
        server_packets::opcodes::SYSTEM_MESSAGE,
    );
    let sm_ids = [
        server_packets::sm_ids::YOU_HAVE_EARNED_S1_RAID_POINT_S,
        server_packets::sm_ids::CONGRATULATIONS_YOUR_RAID_WAS_SUCCESSFUL,
    ];
    for id in sm_ids {
        assert!(messages.contains(&id), "{id}");
    }
}

#[test]
fn a_high_level_player_earns_fewer_raid_points() {
    let (mut world, _receivers) = boss_fight(&[PLAYER]);
    set_level(&mut world, PLAYER, 26);
    kill_boss(&mut world, &[(PLAYER, 100.0)]);
    assert_eq!(points_of(&world, PLAYER), 833, "6 levels above the boss");
}

#[test]
fn an_ordinary_monster_awards_no_raid_points() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    add_test_npc(&mut world, BOSS, MOB_NPC, "Monster", 20, 60, 0, 0);
    kill_boss(&mut world, &[(PLAYER, 100.0)]);
    assert_eq!(points_of(&world, PLAYER), 0);
}

#[test]
fn a_party_shares_its_raid_points_among_those_near_the_boss() {
    const HEALER: i32 = PLAYER + 1;
    const FAR_AWAY: i32 = PLAYER + 2;
    let (mut world, _receivers) = boss_fight(&[PLAYER, HEALER, FAR_AWAY]);
    make_party(
        &mut world,
        &[PLAYER, HEALER, FAR_AWAY],
        LootRule::FindersKeepers,
    );
    let far = world.objects.get_component_mut::<Position>(&FAR_AWAY);
    far.unwrap().x += 100_000;
    kill_boss(&mut world, &[(PLAYER, 100.0)]);

    let bonus = crate::model::party::exp_sp_bonus(2, 1.0);
    let share = (f64::from(BOSS_POINTS) * bonus / 2.0) as i32;
    assert_eq!(points_of(&world, PLAYER), share);
    assert_eq!(points_of(&world, HEALER), share, "without a hit");
    assert_eq!(points_of(&world, FAR_AWAY), 0);
}

#[test]
fn a_small_clan_earns_nothing_from_the_monthly_reset() {
    let (mut world, _db, _l) = curse_world();
    let _rx = ingame_caster(&mut world, CID, PLAYER, 0, 0);
    let clan_id = 77;
    let mut clan = test_clan(clan_id, PLAYER);
    clan.level = 4;
    clan.members.push(clan_leader(PLAYER));
    world.clans.insert(clan_id, clan);
    world
        .raid_points
        .0
        .entry(PLAYER)
        .or_default()
        .insert(BOSS_NPC, 10);
    crate::game_loop::npc::raid_points::reset(&mut world);
    assert_eq!(world.clans[&clan_id].reputation_score, 0);
    assert!(world.raid_points.0.is_empty());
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

#[test]
fn the_datapack_says_what_each_boss_is_worth() {
    let npcs = crate::data::NpcData::load_from(crate::data::DIST_GAME);
    for (npc_id, points) in [
        (29068, 38_248),
        (29028, 30_780),
        (29001, 1680),
        (25339, 1352),
    ] {
        assert_eq!(npcs.get(npc_id).unwrap().raid_points, points, "{npc_id}");
    }
}

#[test]
fn the_monthly_reset_follows_the_clock_of_the_server() {
    const HOUR_MS: i64 = 3_600_000;
    let (mut world, _db, _l) = curse_world();
    world
        .raid_points
        .0
        .entry(PLAYER)
        .or_default()
        .insert(BOSS_NPC, 10);
    let first_of_january_2027_ms = 1_798_761_600_000;
    world.forced_now_millis = Some(first_of_january_2027_ms - HOUR_MS);

    crate::game_loop::npc::raid_points::handle_reset(&mut world);
    assert!(!world.raid_points.0.is_empty(), "31 December at 23:00");

    crate::game_loop::time::set_test_zone_offset(2 * HOUR_MS);
    crate::game_loop::npc::raid_points::handle_reset(&mut world);
    crate::game_loop::time::set_test_zone_offset(0);
    assert!(world.raid_points.0.is_empty(), "1 January at 01:00");
}
