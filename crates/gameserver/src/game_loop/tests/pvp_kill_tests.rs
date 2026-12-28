//! PvP / PK kill consequences (G20): counters, karma, and the zone exemptions.

use super::*;

use crate::game_loop::combat::pvp;
use crate::model::Player;
use crate::model::components::combat::PvpState;
use crate::model::components::space::ZoneFlags;

const KILLER: i32 = 2001;
const VICTIM: i32 = 2002;
const KILLER_CID: u32 = 1;
const VICTIM_CID: u32 = 2;

fn karma(world: &World, oid: i32) -> i32 {
    world.objects.get_component::<Player>(&oid).unwrap().karma
}
fn pvp_kills(world: &World, oid: i32) -> i32 {
    world
        .objects
        .get_component::<Player>(&oid)
        .unwrap()
        .pvp_kills
}
fn pk_kills(world: &World, oid: i32) -> i32 {
    world
        .objects
        .get_component::<Player>(&oid)
        .unwrap()
        .pk_kills
}

fn two_players(world: &mut World) {
    let _k = ingame_caster(world, KILLER_CID, KILLER, 0, 0);
    let _v = ingame_caster(world, VICTIM_CID, VICTIM, 50, 0);
}

/// A servitor owned by `owner`, next to them.
fn spawn_test_servitor(world: &mut World, owner: i32) -> i32 {
    use crate::model::components::summons::ServitorOf;
    let oid = NPC_OID + 30;
    add_test_npc(world, oid, 12564, "Servitor", 20, 60, 0, 0);
    world.objects.add_components(
        &oid,
        ServitorOf {
            owner_object_id: owner,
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
    oid
}

fn kill(world: &mut World) {
    pvp::on_kill_update_pvp_karma(world, KILLER, VICTIM);
}

// ---------------------------------------------------------------------------
// The karma-gain curve
// ---------------------------------------------------------------------------

/// The C4 curve, from the PK count after the kill: 240 for the first PK, 120
/// more for each following one, flat from the 180th on.
#[test]
fn karma_gain_follows_the_pk_count() {
    assert_eq!(pvp::calculate_karma_gain(1, false), 240);
    assert_eq!(pvp::calculate_karma_gain(2, false), 360);
    assert_eq!(pvp::calculate_karma_gain(99, false), 12_000);
    assert_eq!(pvp::calculate_karma_gain(100, false), 12_030);
    assert_eq!(pvp::calculate_karma_gain(180, false), 14_400);
    assert_eq!(pvp::calculate_karma_gain(500, false), 14_400);
}

#[test]
fn a_summon_costs_a_quarter_of_the_karma() {
    assert_eq!(pvp::calculate_karma_gain(0, true), 30);
    assert_eq!(pvp::calculate_karma_gain(21, true), 660);
}

// ---------------------------------------------------------------------------
// The kill outcomes (`onKillUpdatePvPKarma`)
// ---------------------------------------------------------------------------

/// Killing a **flagged** player is lawful: a PvP kill, no karma.
#[test]
fn killing_a_flagged_player_is_a_pvp_kill() {
    let (mut world, _db, _l) = cast_test_world();
    two_players(&mut world);
    world.objects.add_components(
        &VICTIM,
        PvpState {
            flag: 1,
            ..Default::default()
        },
    );

    kill(&mut world);

    assert_eq!(pvp_kills(&world, KILLER), 1, "counted as a PvP kill");
    assert_eq!(pk_kills(&world, KILLER), 0, "not a PK");
    assert_eq!(karma(&world, KILLER), 0, "no karma taken");
}

/// A clean, unflagged victim makes the killer a **PK**: karma from
/// `calculateKarmaGain` (off the PK count after the kill) and `pk_kills + 1`.
/// Karma only ever adds up — there is no Classic "first offence" reset.
#[test]
fn killing_a_clean_player_costs_karma() {
    let (mut world, _db, _l) = cast_test_world();
    two_players(&mut world);

    kill(&mut world);

    assert_eq!(pk_kills(&world, KILLER), 1);
    assert_eq!(pvp_kills(&world, KILLER), 0);
    assert_eq!(
        karma(&world, KILLER),
        240,
        "karma for the first PK"
    );

    // A second PK costs more, from the now-higher pk count.
    let after_first = karma(&world, KILLER);
    kill(&mut world);
    assert_eq!(pk_kills(&world, KILLER), 2);
    assert_eq!(
        karma(&world, KILLER),
        after_first + 360
    );
}

/// Killing an unflagged **PK** is neither: no karma, no PK, and — with
/// `AwardPKKillPVPPoint = False` — no pvp kill either.
#[test]
fn killing_a_pk_is_lawful_but_scores_nothing() {
    let (mut world, _db, _l) = cast_test_world();
    two_players(&mut world);
    world
        .objects
        .get_component_mut::<Player>(&VICTIM)
        .unwrap()
        .karma = 5000;

    kill(&mut world);

    assert_eq!(pvp_kills(&world, KILLER), 0);
    assert_eq!(pk_kills(&world, KILLER), 0);
    assert_eq!(karma(&world, KILLER), 0, "no karma for killing a PK");

    // `AwardPKKillPVPPoint = True` makes it a pvp kill.
    world.cfg.pvp.karma_award_pk_kill = true;
    kill(&mut world);
    assert_eq!(pvp_kills(&world, KILLER), 1);
    assert_eq!(karma(&world, KILLER), 0);
}

/// `setKarma` pushes the new value: `StatusUpdate(KARMA)` to the player.
#[test]
fn a_pk_is_told_their_karma() {
    let (mut world, _db, _l) = cast_test_world();
    let mut rx = ingame_caster(&mut world, KILLER_CID, KILLER, 0, 0);
    let _v = ingame_caster(&mut world, VICTIM_CID, VICTIM, 50, 0);
    drain(&mut rx);

    kill(&mut world);

    let expected = crate::network::server_packets::status_update(
        KILLER,
        &[(
            crate::network::server_packets::status_update_type::KARMA,
            240,
        )],
    );
    let got = drain(&mut rx);
    assert!(got.contains(&expected), "StatusUpdate(KARMA = 240) sent");
}

/// Killing a clean player's **summon** costs karma too (CT_0 calls
/// `onKillUpdatePvPKarma` from `Playable.doDie`), but is no PK.
#[test]
fn killing_a_clean_players_summon_costs_karma_but_no_pk() {
    let (mut world, _db, _l) = cast_test_world();
    two_players(&mut world);
    let summon = spawn_test_servitor(&mut world, VICTIM);

    pvp::on_kill_update_pvp_karma(&mut world, KILLER, summon);

    assert_eq!(karma(&world, KILLER), 30);
    assert_eq!(
        pk_kills(&world, KILLER),
        0,
        "only a player kill counts as a PK"
    );
}

/// Neither a duel nor the olympiad moves counters or karma.
#[test]
fn duel_kills_count_for_nothing() {
    let (mut world, _db, _l) = cast_test_world();
    two_players(&mut world);
    for oid in [KILLER, VICTIM] {
        world
            .objects
            .add_components(&oid, crate::model::components::social::DuelRef(1));
    }

    kill(&mut world);

    assert_eq!(pk_kills(&world, KILLER), 0);
    assert_eq!(karma(&world, KILLER), 0);
}

// ---------------------------------------------------------------------------
// Exemptions
// ---------------------------------------------------------------------------

/// Inside a PVP zone nothing is counted at all — neither side takes karma or
/// gains a kill ("Do nothing when in PVP zone").
#[test]
fn pvp_zone_kills_count_for_nothing() {
    let (mut world, _db, _l) = cast_test_world();
    two_players(&mut world);
    for oid in [KILLER, VICTIM] {
        world
            .objects
            .get_component_mut::<ZoneFlags>(&oid)
            .unwrap()
            .mask = crate::data::zone_data::ZoneKind::Pvp.bit();
    }

    kill(&mut world);

    assert_eq!(pvp_kills(&world, KILLER), 0, "arena kills are not counted");
    assert_eq!(pk_kills(&world, KILLER), 0);
    assert_eq!(karma(&world, KILLER), 0);
}

/// A monster killer moves none of this (the block is player-on-player only).
#[test]
fn monster_kills_move_no_counters() {
    let (mut world, _db, _l) = cast_test_world();
    two_players(&mut world);
    add_test_npc(&mut world, NPC_OID, 20001, "Monster", 5, 40, 0, 0);

    pvp::on_kill_update_pvp_karma(&mut world, NPC_OID, VICTIM);

    assert_eq!(pk_kills(&world, VICTIM), 0);
    assert_eq!(karma(&world, VICTIM), 0);
}

/// `check_if_pvp` itself: only a flagged target without karma is lawful, and
/// the karma of the attacker does not matter (C4); self never is.
#[test]
fn check_if_pvp_classifies_targets() {
    let (mut world, _db, _l) = cast_test_world();
    two_players(&mut world);

    assert!(
        !pvp::check_if_pvp(&world, KILLER, VICTIM),
        "a clean stranger is not a lawful target"
    );
    assert!(
        !pvp::check_if_pvp(&world, KILLER, KILLER),
        "self is never PvP"
    );

    world.objects.add_components(
        &VICTIM,
        PvpState {
            flag: 1,
            ..Default::default()
        },
    );
    assert!(
        pvp::check_if_pvp(&world, KILLER, VICTIM),
        "a flagged target is lawful"
    );

    world.objects.add_components(&VICTIM, PvpState::default());
    world
        .objects
        .get_component_mut::<Player>(&VICTIM)
        .unwrap()
        .karma = 1;
    assert!(
        !pvp::check_if_pvp(&world, KILLER, VICTIM),
        "a PK is not lawful (CT_0 checkIfPvP)"
    );

    world.objects.add_components(
        &VICTIM,
        PvpState {
            flag: 1,
            ..Default::default()
        },
    );
    assert!(
        !pvp::check_if_pvp(&world, KILLER, VICTIM),
        "a flagged PK is not lawful either"
    );

    world
        .objects
        .get_component_mut::<Player>(&VICTIM)
        .unwrap()
        .karma = 0;
    world
        .objects
        .get_component_mut::<Player>(&KILLER)
        .unwrap()
        .karma = 1;
    assert!(
        pvp::check_if_pvp(&world, KILLER, VICTIM),
        "a red player gets no karma for killing a flagged one"
    );
}

/// Blessing of Protection (`PlayableAI`'s pair): a chaotic character 10+
/// levels above a blessed newbie can't start an attack on them — refused with
/// INCORRECT_TARGET, no intent — and the shield is symmetric (the blessed
/// newbie can't engage the PK either). A clean attacker of the same level gap
/// engages normally, and a PVP zone suspends the protection.
#[test]
fn blessing_of_protection_blocks_the_pk_both_ways() {
    use crate::model::components::combat::Intent;
    use crate::model::skill::BuffSlot;
    use crate::model::skill::active_buff::ActiveBuff;

    let (mut world, ..) = combat_test_world();
    two_players(&mut world);
    {
        let p = world.objects.get_component_mut::<Player>(&KILLER).unwrap();
        p.level = 30;
        p.karma = 500; // chaotic
    }
    set_level(&mut world, VICTIM, 15);
    world.objects.add_components(
        &VICTIM,
        Buffs(vec![ActiveBuff {
            skill_id: 5182,
            abnormal_type: "PK_PROTECT".to_string(),
            abnormal_level: 1,
            slot: BuffSlot::Uncapped,
            ..test_buff()
        }]),
    );

    // The PK can't engage the blessed newbie.
    combat::start_attack_intent(&mut world, KILLER_CID, KILLER, VICTIM);
    assert!(
        !world.objects.has_component::<Intent>(&KILLER),
        "the chaotic attacker is refused"
    );

    // …and the blessed newbie can't engage the PK.
    combat::start_attack_intent(&mut world, VICTIM_CID, VICTIM, KILLER);
    assert!(
        !world.objects.has_component::<Intent>(&VICTIM),
        "the shield is symmetric"
    );

    // A clean high-level attacker engages normally.
    world
        .objects
        .get_component_mut::<Player>(&KILLER)
        .unwrap()
        .karma = 0;
    combat::start_attack_intent(&mut world, KILLER_CID, KILLER, VICTIM);
    assert!(
        world.objects.has_component::<Intent>(&KILLER),
        "no karma, no protection"
    );
    world.objects.remove_component::<Intent>(&KILLER);

    // Back to chaotic, but inside a PVP zone the protection is suspended.
    world
        .objects
        .get_component_mut::<Player>(&KILLER)
        .unwrap()
        .karma = 500;
    let z = ZoneFlags {
        mask: crate::data::zone_data::ZoneKind::Pvp.bit(),
        ..Default::default()
    };
    world.objects.add_components(&VICTIM, z);
    combat::start_attack_intent(&mut world, KILLER_CID, KILLER, VICTIM);
    assert!(
        world.objects.has_component::<Intent>(&KILLER),
        "a PVP zone suspends the blessing"
    );
}

/// A clean victim killed by an enemy of a clan war drops nothing.
#[test]
fn war_deaths_never_drop_items() {
    use crate::model::clan::ClanWarDeclaration;

    let (mut world, ..) = combat_test_world();
    two_players(&mut world);
    {
        let p = world.objects.get_component_mut::<Player>(&VICTIM).unwrap();
        p.clan_id = 10;
        p.karma = 0;
    }
    world
        .objects
        .get_component_mut::<Player>(&KILLER)
        .unwrap()
        .clan_id = 20;
    world.clan_wars.push(ClanWarDeclaration {
        declarer_id: 20,
        target_id: 10,
    });

    give_item(&mut world, VICTIM, 0x6000_0000, 1, 1);
    world.force_rolls([0; 20]);
    crate::game_loop::death::drop_player_items(&mut world, VICTIM, KILLER);
    let dropped = world
        .ground_item_regions
        .values()
        .map(|v| v.len())
        .sum::<usize>();
    assert_eq!(dropped, 0, "a war death leaves nothing on the ground");
}

// ---------------------------------------------------------------------------
// Karma decay — `PlayerStat.addExp`'s "Set new karma" block
// ---------------------------------------------------------------------------

use crate::game_loop::combat::death::add_exp_and_sp;

/// Give the world a karma table and put `oid` at `level` with `karma`.
fn pk_at(world: &mut World, oid: i32, level: i32, karma: i32) {
    // Two rows far enough apart to show the divisor doing its job: level 10 is
    // cheap redemption, level 70 is ~100x dearer, both taken from the shape of
    // the shipped table rather than its exact values.
    world.data.karma.insert_for_test(10, 2.0);
    world.data.karma.insert_for_test(70, 200.0);
    let p = world
        .objects
        .get_component_mut::<Player>(&oid)
        .expect("player");
    p.level = level;
    p.karma = karma;
}

/// A PK grinding experience works their karma off.
#[test]
fn hunting_works_a_pks_karma_off() {
    let (mut world, ..) = test_world();
    two_players(&mut world);
    pk_at(&mut world, KILLER, 10, 50_000);

    // 15 · 2.0 · 12 000 = 360 000 exp buys 12 000 karma back at level 10.
    add_exp_and_sp(&mut world, KILLER, 360_000.0, 0.0, false);

    assert_eq!(karma(&world, KILLER), 38_000, "karma worked off by hunting");
}

/// `setKarma` clamps at 0: redemption stops at clean.
#[test]
fn karma_decay_stops_at_zero() {
    let (mut world, ..) = test_world();
    two_players(&mut world);
    pk_at(&mut world, KILLER, 10, 100);

    add_exp_and_sp(&mut world, KILLER, 360_000.0, 0.0, false);

    assert_eq!(karma(&world, KILLER), 0, "clamped at clean");
}

/// The per-level divisor is the whole point of `karmaLoss.xml`: the same hunt
/// buys a high-level PK far less redemption.
#[test]
fn karma_decay_slows_down_with_level() {
    let redeemed = |level: i32| {
        let (mut world, ..) = test_world();
        two_players(&mut world);
        pk_at(&mut world, KILLER, level, 1_000_000);
        add_exp_and_sp(&mut world, KILLER, 360_000.0, 0.0, false);
        1_000_000 - karma(&world, KILLER)
    };
    let (low, high) = (redeemed(10), redeemed(70));
    assert!(low > 0 && high > 0, "both redeem something ({low}, {high})");
    assert_eq!(
        low / high,
        100,
        "the level-70 divisor is 100x the level-10 one, so redemption is 100x slower"
    );
}

/// The arena exemption: experience earned inside a PvP zone works nothing off
/// — GM or not (CT_0 has no GM carve-out).
#[test]
fn a_pvp_zone_exempts_karma_decay() {
    let in_arena_redeems = |gm: bool| {
        let (mut world, ..) = test_world();
        two_players(&mut world);
        pk_at(&mut world, KILLER, 10, 50_000);
        world.objects.add_components(
            &KILLER,
            ZoneFlags {
                mask: crate::data::zone_data::ZoneKind::Pvp.bit(),
                ..Default::default()
            },
        );
        if gm {
            world.data.admin = crate::data::AdminData::load_from(crate::data::DIST_GAME);
            world
                .objects
                .get_component_mut::<Player>(&KILLER)
                .unwrap()
                .access_level = 100;
        }
        add_exp_and_sp(&mut world, KILLER, 360_000.0, 0.0, false);
        karma(&world, KILLER) != 50_000
    };
    assert!(!in_arena_redeems(false), "an arena grind buys nothing");
    assert!(!in_arena_redeems(true), "nor does a GM's");
}

/// `!player.isCursedWeaponEquipped()` — the bearer's karma belongs to the
/// weapon and is restored when it leaves, so hunting must not chip at it.
#[test]
fn a_cursed_weapon_bearer_works_nothing_off() {
    let (mut world, ..) = test_world();
    two_players(&mut world);
    pk_at(&mut world, KILLER, 10, 50_000);
    world
        .objects
        .get_component_mut::<Player>(&KILLER)
        .unwrap()
        .cursed_weapon_equipped_id = 8190;

    add_exp_and_sp(&mut world, KILLER, 360_000.0, 0.0, false);

    assert_eq!(
        karma(&world, KILLER),
        50_000,
        "the weapon's karma is untouched"
    );
}

/// `RateKarmaLost` divides the experience *before* the per-level divisor, so a
/// server that leaves it at `-1` (this dist → `RateXp`) sees the two cancel:
/// raising the XP rate does not make karma cheaper to shed.
#[test]
fn the_xp_rate_does_not_make_redemption_cheaper() {
    let redeemed = |rate: f64| {
        let (mut world, ..) = test_world();
        two_players(&mut world);
        world.cfg.rates.rate_karma_lost = rate;
        pk_at(&mut world, KILLER, 10, 1_000_000);
        // The hunt yields `rate` times as much exp on a `rate`-times server.
        add_exp_and_sp(&mut world, KILLER, 360_000.0 * rate, 0.0, false);
        1_000_000 - karma(&world, KILLER)
    };
    assert!(redeemed(1.0) > 0, "the baseline actually redeems something");
    assert_eq!(
        redeemed(1.0),
        redeemed(10.0),
        "ten times the exp at ten times the rate redeems the same karma"
    );
}

// ---------------------------------------------------------------------------
// PVP.ini, wired (row 14)
// ---------------------------------------------------------------------------

/// **The flag timers come from `PvPVsNormalTime`/`PvPVsPvPTime`, not from
/// constants.**
#[test]
fn pvp_flag_durations_follow_the_config() {
    let (mut world, _db, _l) = cast_test_world();
    two_players(&mut world);
    // A clean target: the *normal* timer applies.
    world.cfg.pvp.pvp_normal_time_ms = 30_000; // 300 ticks
    world.cfg.pvp.pvp_pvp_time_ms = 5_000; // 50 ticks
    world.tick = 1_000;

    pvp::update_pvp_status_target(&mut world, KILLER, VICTIM);
    let st = world.objects.get_component::<PvpState>(&KILLER).unwrap();
    assert_eq!(st.flag, 1, "attacker is flagged");
    assert_eq!(
        st.expires_tick,
        1_000 + 300,
        "the clean-target flag lasts PvPVsNormalTime"
    );

    // A flagged target shortens it to PvPVsPvPTime, for somebody whose flag
    // did not start with an attack on a clean player.
    pvp::update_pvp_flag(&mut world, KILLER, 0);
    world
        .objects
        .get_component_mut::<PvpState>(&VICTIM)
        .unwrap()
        .flag = 1;
    world.tick = 2_000;
    pvp::update_pvp_status_target(&mut world, KILLER, VICTIM);
    assert_eq!(
        world
            .objects
            .get_component::<PvpState>(&KILLER)
            .unwrap()
            .expires_tick,
        2_000 + 50,
        "against a flagged target it is PvPVsPvPTime"
    );
}

/// A servitor's hit on a player lands on CP first, as a player's would: the
/// servitor is an NPC object, but it is playable.
#[test]
fn a_servitors_hit_on_a_player_lands_on_cp_first() {
    use crate::model::components::stats::{PlayerVitals, Vitals};
    let (mut world, _db, _l) = combat_test_world();
    two_players(&mut world);
    let servitor = spawn_test_servitor(&mut world, KILLER);
    world
        .objects
        .get_component_mut::<PlayerVitals>(&VICTIM)
        .unwrap()
        .cur_cp = 500.0;
    let hp_before = world
        .objects
        .get_component::<Vitals>(&VICTIM)
        .unwrap()
        .cur_hp;

    crate::game_loop::combat::player_receive_damage_ex(&mut world, VICTIM, servitor, 100.0, false);

    let cp = world
        .objects
        .get_component::<PlayerVitals>(&VICTIM)
        .unwrap()
        .cur_cp;
    let hp = world
        .objects
        .get_component::<Vitals>(&VICTIM)
        .unwrap()
        .cur_hp;
    assert_eq!(cp, 400.0, "CP took the hit");
    assert_eq!(hp, hp_before, "HP untouched");
}
