//! What the Seal of Strife does to castles: gate defence, the chamberlain's
//! prices, siege golems, siege dates, and the Orator and Preacher.

use super::*;
use crate::game_loop::seven_signs::castles;
use crate::model::seven_signs::{Cabal, Period, Seal};

const CID: u32 = 1;
const PLAYER: i32 = 100;
const CLAN: i32 = 77;
const CASTLE: i32 = 3;
const DAY_MS: i64 = 86_400_000;

fn hold_strife(world: &mut World, owner: Cabal) {
    world.seven_signs.seal_owners[Seal::Strife.index()] = owner;
}

#[test]
fn the_seal_of_strife_hardens_or_weakens_the_gates() {
    use crate::data::door_data::DoorOpenMethod;
    use crate::game_loop::skills::effects::damage::{target_m_def, target_p_def};
    let (mut world, ..) = quest_test_world();
    let door =
        model::door::spawn_door_for_test(&mut world, test_door(24190001, DoorOpenMethod::None));
    assert_eq!(target_p_def(&world, door), 100.0);
    hold_strife(&mut world, Cabal::Dawn);
    assert!((target_p_def(&world, door) - 110.0).abs() < 1e-9);
    assert!((target_m_def(&world, door) - 110.0).abs() < 1e-9);
    hold_strife(&mut world, Cabal::Dusk);
    assert!((target_p_def(&world, door) - 80.0).abs() < 1e-9);
}

#[test]
fn the_seal_of_strife_prices_the_castle_upgrades() {
    let (mut world, ..) = quest_test_world();
    assert_eq!(castles::upgrade_price(&world, 3_000_000), 3_000_000);
    hold_strife(&mut world, Cabal::Dawn);
    assert_eq!(castles::upgrade_price(&world, 3_000_000), 2_400_000);
    hold_strife(&mut world, Cabal::Dusk);
    assert_eq!(castles::upgrade_price(&world, 3_000_000), 9_000_000);
}

fn golem_world() -> (World, UnboundedReceiver<bytes::Bytes>) {
    let (mut world, ..) = quest_test_world();
    let rx = ingame_player(&mut world, CID, PLAYER, 0, 0, 0);
    insert_siege_zone(&mut world, CASTLE, -1000, 1000, -1000, 1000);
    let mut siege = model::siege::Siege::new(CASTLE);
    siege.in_progress = true;
    siege.clans.push(model::siege::SiegeClan {
        clan_id: CLAN,
        kind: model::siege::SiegeClanType::Attacker,
    });
    world.sieges.insert(CASTLE, siege);
    world.clans.insert(CLAN, test_clan(CLAN, PLAYER));
    world
        .objects
        .get_component_mut::<Player>(&PLAYER)
        .unwrap()
        .clan_id = CLAN;
    (world, rx)
}

fn may_summon_siege_golem(world: &World) -> bool {
    crate::game_loop::skills::conditions::check_for_test(
        world,
        PLAYER,
        PLAYER,
        &[crate::model::skill::condition::SkillCondition::CanSummonSiegeGolem],
    )
}

#[test]
fn dusk_cannot_summon_siege_golems_while_dawn_holds_strife() {
    let (mut world, _rx) = golem_world();
    assert!(may_summon_siege_golem(&world));
    world.seven_signs.sign_up(PLAYER, Cabal::Dusk, Seal::Strife);
    hold_strife(&mut world, Cabal::Dawn);
    world.seven_signs.period = Period::SealValidation;
    assert!(!may_summon_siege_golem(&world));
    world.seven_signs.period = Period::Competition;
    assert!(
        may_summon_siege_golem(&world),
        "only during the seal validation"
    );
}

#[test]
fn only_the_siege_attackers_summon_siege_golems() {
    let (mut world, _rx) = golem_world();
    world.sieges.get_mut(&CASTLE).unwrap().clans[0].kind = model::siege::SiegeClanType::Defender;
    assert!(!may_summon_siege_golem(&world));
    world.sieges.get_mut(&CASTLE).unwrap().in_progress = false;
    assert!(!may_summon_siege_golem(&world));
}

/// A siege date counts as in the seal validation from the next change of a
/// competition for one week.
#[test]
fn siege_dates_fall_in_the_seal_validation() {
    let (mut world, ..) = quest_test_world();
    let now = 1_797_811_200_000;
    world.seven_signs.period = Period::Competition;
    world.seven_signs.next_period_change_ms = now + 3 * DAY_MS;
    assert!(!castles::is_in_seal_validation(&world, now, now + DAY_MS));
    assert!(castles::is_in_seal_validation(
        &world,
        now,
        now + 4 * DAY_MS
    ));
    assert!(!castles::is_in_seal_validation(
        &world,
        now,
        now + 11 * DAY_MS
    ));
    assert!(castles::is_in_seal_validation(
        &world,
        now,
        now + 18 * DAY_MS
    ));
}

const ORATOR: i32 = 31094;
const PREACHER: i32 = 31093;
const BUFFER: i32 = 700;

fn run_buffer_timer(world: &mut World, timer: &str) {
    let script = world.quests.by_name("CabaleBuffer").expect("registered");
    let mut ctx = crate::game_loop::quests::QuestCtx::for_npc(world, BUFFER, "CabaleBuffer")
        .expect("the buffer");
    script.on_timer(&mut ctx, timer);
}

fn said(rx: &mut UnboundedReceiver<bytes::Bytes>, text: &str) -> bool {
    drain(rx).iter().any(|p| contains_utf16(p, text))
}

#[test]
fn the_orator_blesses_only_the_winners() {
    let (mut world, ..) = quest_test_world();
    let mut rx = ingame_player(&mut world, CID, PLAYER, 0, 0, 0);
    add_test_npc(&mut world, BUFFER, ORATOR, "Folk", 70, 100, 0, 0);
    world.seven_signs.dawn_stone_score = 100;
    world.seven_signs.sign_up(PLAYER, Cabal::Dusk, Seal::Strife);
    drain(&mut rx);
    world.force_rolls([0]);
    run_buffer_timer(&mut world, "CABAL_AI");
    assert!(!said(&mut rx, "I bestow upon you a blessing!"), "Dusk lost");

    world.seven_signs.players.clear();
    world.seven_signs.sign_up(PLAYER, Cabal::Dawn, Seal::Strife);
    world.force_rolls([0]);
    run_buffer_timer(&mut world, "CABAL_AI");
    assert!(said(&mut rx, "I bestow upon you a blessing!"));
}

#[test]
fn the_preacher_curses_the_losers_and_both_prophesy() {
    let (mut world, ..) = quest_test_world();
    let mut rx = ingame_player(&mut world, CID, PLAYER, 0, 0, 0);
    add_test_npc(&mut world, BUFFER, PREACHER, "Folk", 70, 100, 0, 0);
    world.seven_signs.dawn_stone_score = 100;
    world.seven_signs.sign_up(PLAYER, Cabal::Dusk, Seal::Strife);
    drain(&mut rx);
    world.force_rolls([0]);
    run_buffer_timer(&mut world, "CABAL_AI");
    assert!(said(&mut rx, "You don't have any hope! Your end has come!"));

    world.force_rolls([1]);
    run_buffer_timer(&mut world, "TALK");
    assert!(said(
        &mut rx,
        "All is lost! Prepare to meet the goddess of death!"
    ));
}
