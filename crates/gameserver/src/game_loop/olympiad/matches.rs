//! The matches (CT_0 `OlympiadManager.run`, `OlympiadGame`,
//! `OlympiadGameTask`): pairing nobles into the 22 stadiums, the countdowns,
//! the fight, the result and the trip home.

use super::GAME_MANAGER_PERIOD_MS;
use super::fire_at;
use super::registration::has_room_to_fight;
use super::save_all;
use super::send_sm_int;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::helpers::send_sm_bare_to_player as send_sm;
use crate::game_loop::helpers::send_sm_to_player;
use crate::game_loop::helpers::send_to_player;
use crate::game_loop::space::position::pos_of;
use crate::model::Player;
use crate::model::ShotType;
use crate::model::components::player::OlympiadObserver;
use crate::model::olympiad::CompetitionType;
use crate::model::olympiad::OLYMPIAD_MANAGER_NPC;
use crate::model::olympiad::OlympiadMatch;
use crate::network::server_packets::{self as sp, SmParam, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::scheduler::ms_to_ticks;
use crate::world::World;

/// CT_0 `OlympiadManager.STADIUMS`: the centre of each arena. Fighter one
/// stands 900 east of it, fighter two 900 west.
pub(crate) const STADIUMS: [(i32, i32, i32); 22] = [
    (-20814, -21189, -3030),
    (-120324, -225077, -3331),
    (-102495, -209023, -3331),
    (-120156, -207378, -3331),
    (-87628, -225021, -3331),
    (-81705, -213209, -3331),
    (-87593, -207339, -3331),
    (-93709, -218304, -3331),
    (-77157, -218608, -3331),
    (-69682, -209027, -3331),
    (-76887, -201256, -3331),
    (-109985, -218701, -3331),
    (-126367, -218228, -3331),
    (-109629, -201292, -3331),
    (-87523, -240169, -3331),
    (-81748, -245950, -3331),
    (-77123, -251473, -3331),
    (-69778, -241801, -3331),
    (-76754, -234014, -3331),
    (-93742, -251032, -3331),
    (-87466, -257752, -3331),
    (-114413, -213241, -3331),
];
const FIGHTER_OFFSET_X: i32 = 900;
/// The first half of the stadiums prefers non-classed matches, the second
/// half classed ones.
const NON_CLASSED_PREFERRED_STADIUMS: usize = STADIUMS.len() / 2;
/// Sweeps in a row without enough nobles before they are told the games may
/// be delayed (10 sweeps of 30 s, "every 5 minutes").
const IDLE_SWEEPS_BEFORE_DELAY_NOTICE: u32 = 10;
/// New matches start one second apart, to spread the managers' shouts.
const MATCH_START_SPACING_MS: i64 = 1000;
/// How often a running fight is checked for a winner.
const BATTLE_POLL_MS: i64 = 10_000;
/// The pause between the port into the stadium and the battle countdown.
const PAUSE_AFTER_PORT_MS: u64 = 5000;
/// Skills whose reuse is reset on the way in: reuse up to 15 minutes.
const MAX_RESET_REUSE_MS: i32 = 900_000;
/// The buffs each fighter gets as the fight starts.
const FIGHTER_BUFFS: [(i32, i32); 2] = [(1086, 2), (1204, 1)]; // Haste, Wind Walk
const MAGE_BUFFS: [(i32, i32); 1] = [(1204, 2)]; // Wind Walk
/// The point divider of a match: `min(points) / divider` changes hands.
const CLASSED_POINT_DIVIDER: i32 = 3;
const NON_CLASSED_POINT_DIVIDER: i32 = 5;
/// What a defaulted noble loses: `points / 3`.
const DEFAULT_POINT_DIVIDER: i32 = 3;
/// What each side of a draw loses: `points / 5`.
const DRAW_POINT_DIVIDER: i32 = 5;

/// One step of a match's timeline, run by `ScheduledTask::OlympiadCountdown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// "You will be moved to the Olympiad Stadium in N seconds."
    MovedIn(i32),
    /// Check both fighters, port them in, strip them, announce the match.
    Enter,
    /// "The Grand Olympiad match will start in N seconds."
    StartsIn(i32),
    /// Buff, heal and start the fight; the battle poll takes over.
    Fight,
    /// "You will be moved back to town in N seconds."
    BackToTown(i32),
    /// Restore both fighters, port them back and free the stadium.
    Finish,
}

/// A match's timeline: `(step, pause after it in ms)`. The teleport
/// countdown follows `OlympiadWaitTime`; the pause shrinks at 60, 30, 15 and
/// 5 seconds left. The battle and back-to-town countdowns are fixed.
fn timeline(wait_time_secs: i64) -> Vec<(Step, u64)> {
    let mut steps = Vec::new();
    countdown(&mut steps, wait_time_secs as i32, 60, TELEPORT_STEPS, Step::MovedIn);
    steps.push((Step::Enter, PAUSE_AFTER_PORT_MS));
    countdown(&mut steps, 45, 10, BATTLE_STEPS, Step::StartsIn);
    steps.push((Step::Fight, 0));
    countdown(&mut steps, 40, 10, BACK_TO_TOWN_STEPS, Step::BackToTown);
    steps.push((Step::Finish, 0));
    steps
}

/// `(seconds left, new pause in seconds)`: where each CT_0 countdown loop
/// shortens its pause.
const TELEPORT_STEPS: &[(i32, i32)] = &[(60, 30), (30, 15), (15, 5), (5, 1)];
const BATTLE_STEPS: &[(i32, i32)] = &[(15, 5), (10, 5), (5, 1)];
const BACK_TO_TOWN_STEPS: &[(i32, i32)] = &[(10, 5), (5, 1)];

/// CT_0's countdown loops: announce `i`, then pause `step` seconds, where the
/// pause changes as `rules` say.
fn countdown(
    steps: &mut Vec<(Step, u64)>,
    from: i32,
    first_pause_secs: i32,
    rules: &[(i32, i32)],
    say: fn(i32) -> Step,
) {
    let mut pause = first_pause_secs;
    let mut i = from;
    while i > 0 {
        if let Some(&(_, new_pause)) = rules.iter().find(|(at, _)| *at == i) {
            pause = new_pause;
        }
        steps.push((say(i), pause as u64 * 1000));
        i -= pause;
    }
}

fn step_index(world: &World, target: Step) -> usize {
    timeline(world.cfg.olympiad.wait_time_secs)
        .iter()
        .position(|(s, _)| *s == target)
        .unwrap_or(0)
}

/// Java `Player.isInOlympiadMode()`: the player has been ported into a
/// stadium for a match that is not over yet.
pub(crate) fn in_match(world: &World, object_id: i32) -> bool {
    world
        .olympiad
        .matches
        .iter()
        .any(|m| m.in_arena && m.has(object_id))
}

/// `Player.isAutoAttackable`'s olympiad leg: a fighter in a stadium may only
/// attack, and be attacked by, the opponent once the fight has started.
/// `None` when the attacker is not in a match.
pub(crate) fn match_attack_rule(world: &World, attacker: i32, target: i32) -> Option<bool> {
    let m = world
        .olympiad
        .matches
        .iter()
        .find(|m| m.in_arena && m.has(attacker))?;
    Some(m.started && m.has(target) && attacker != target)
}

/// `OlympiadManager.run`, one sweep every 30 s while the window is open: fill
/// the free stadiums with matches.
pub(crate) fn handle_game_manager(world: &mut World) {
    if !world.olympiad.in_comp_period {
        return;
    }
    make_matches(world);
    world.scheduler.schedule(
        fire_at(world, GAME_MANAGER_PERIOD_MS),
        ScheduledTask::OlympiadGameManager,
    );
}

/// The class lists with enough nobles waiting (`hasEnoughRegisteredClassed`).
fn ready_classes(world: &World) -> Vec<i32> {
    let mut classes: Vec<i32> = world
        .olympiad
        .class_registers
        .iter()
        .filter(|(_, list)| list.len() >= world.cfg.olympiad.classed_participants)
        .map(|(&class_id, _)| class_id)
        .collect();
    classes.sort_unstable();
    classes
}

fn make_matches(world: &mut World) {
    let ready = ready_classes(world);
    let ready_non_classed =
        world.olympiad.non_class_registers.len() >= world.cfg.olympiad.nonclassed_participants;
    if ready.is_empty() && !ready_non_classed {
        world.olympiad.idle_sweeps += 1;
        if world.olympiad.idle_sweeps >= IDLE_SWEEPS_BEFORE_DELAY_NOTICE {
            let waiting: Vec<i32> = world
                .olympiad
                .non_class_registers
                .iter()
                .chain(world.olympiad.class_registers.values().flatten())
                .copied()
                .collect();
            for oid in waiting {
                send_sm(
                    world,
                    oid,
                    sm_ids::THE_GAMES_MAY_BE_DELAYED_DUE_TO_AN_INSUFFICIENT_NUMBER_OF_PLAYERS_WAITING,
                );
            }
            world.olympiad.idle_sweeps = 0;
        }
        return;
    }
    world.olympiad.idle_sweeps = 0;
    let mut started = 0;
    for arena in 0..STADIUMS.len() {
        // A random ready class with a pair still waiting (CT_0
        // `getRandomClassList`).
        let class_list = {
            let with_pair: Vec<i32> = ready
                .iter()
                .copied()
                .filter(|c| world.olympiad.class_registers.get(c).is_some_and(|l| l.len() >= 2))
                .collect();
            (!with_pair.is_empty()).then(|| with_pair[world.roll(with_pair.len() as i32) as usize])
        };
        let non_classed_pair = world.olympiad.non_class_registers.len() >= 2;
        if !non_classed_pair && class_list.is_none() {
            break;
        }
        if world.olympiad.matches.iter().any(|m| m.arena == arena) {
            continue;
        }
        let non_classed = ready_non_classed && non_classed_pair;
        let kind = if arena < NON_CLASSED_PREFERRED_STADIUMS {
            if non_classed {
                Some(CompetitionType::NonClassed)
            } else {
                class_list.map(|_| CompetitionType::Classed)
            }
        } else if class_list.is_some() {
            Some(CompetitionType::Classed)
        } else {
            non_classed.then_some(CompetitionType::NonClassed)
        };
        let Some(kind) = kind else {
            continue;
        };
        let class_id = class_list.unwrap_or(0);
        let a = take_random(world, kind, class_id);
        let b = take_random(world, kind, class_id);
        start_match(world, arena, kind, a, b, started as i64 * MATCH_START_SPACING_MS);
        started += 1;
    }
}

/// `OlympiadManager.nextOpponents`, one draw: take a random noble off the
/// list. CT_0 draws the second index from the list's size *before* the first
/// was removed, so one pairing in `size` throws and silently drops the first
/// noble from the queue; the port draws from the remaining size.
fn take_random(world: &mut World, kind: CompetitionType, class_id: i32) -> i32 {
    let len = match kind {
        CompetitionType::NonClassed => world.olympiad.non_class_registers.len(),
        CompetitionType::Classed => world.olympiad.class_registers.get(&class_id).map_or(0, Vec::len),
    };
    let index = world.roll(len as i32) as usize;
    match kind {
        CompetitionType::NonClassed => world.olympiad.non_class_registers.remove(index),
        CompetitionType::Classed => world
            .olympiad
            .class_registers
            .get_mut(&class_id)
            .map_or(0, |list| list.remove(index)),
    }
}

/// `OlympiadGame`'s constructor plus the start of its `OlympiadGameTask`.
pub(crate) fn start_match(
    world: &mut World,
    arena: usize,
    kind: CompetitionType,
    player_a: i32,
    player_b: i32,
    delay_ms: i64,
) {
    let name_and_class = |oid: i32| {
        world
            .objects
            .get_component::<Player>(&oid)
            .map_or((String::new(), 0), |p| (p.name.clone(), p.base_class_id))
    };
    let (name_a, class_a) = name_and_class(player_a);
    let (name_b, class_b) = name_and_class(player_b);
    world.olympiad.in_competition.insert(player_a);
    world.olympiad.in_competition.insert(player_b);
    world.olympiad.matches.push(OlympiadMatch {
        arena,
        kind,
        player_a,
        player_b,
        name_a,
        name_b,
        class_a,
        class_b,
        in_arena: false,
        started: false,
        disconnected_a: false,
        disconnected_b: false,
        aborted: false,
        start_ms: 0,
        deadline_tick: 0,
        return_a: (0, 0, 0),
        return_b: (0, 0, 0),
    });
    tracing::info!("Olympiad: match in arena {}: {player_a} vs {player_b}.", arena + 1);
    world.scheduler.schedule(
        world.tick + ms_to_ticks(delay_ms),
        ScheduledTask::OlympiadCountdown { arena, step: 0 },
    );
}

fn match_at(world: &World, arena: usize) -> Option<OlympiadMatch> {
    world.olympiad.matches.iter().find(|m| m.arena == arena).cloned()
}

fn update_match(world: &mut World, arena: usize, f: impl FnOnce(&mut OlympiadMatch)) {
    if let Some(m) = world.olympiad.matches.iter_mut().find(|m| m.arena == arena) {
        f(m);
    }
}

/// Run one step of the match in `arena` and schedule the next.
pub(crate) fn handle_countdown(world: &mut World, arena: usize, step: usize) {
    let Some(m) = match_at(world, arena) else {
        return;
    };
    let steps = timeline(world.cfg.olympiad.wait_time_secs);
    let Some(&(action, pause_ms)) = steps.get(step) else {
        return;
    };
    match action {
        Step::MovedIn(secs) => {
            for oid in [m.player_a, m.player_b] {
                send_sm_int(world, oid, sm_ids::YOU_WILL_BE_MOVED_TO_THE_OLYMPIAD_STADIUM_IN_S1_SECOND_S, secs);
            }
        }
        Step::Enter => {
            if check_defaulted(world, &m) {
                finish(world, arena);
                return;
            }
            port_in(world, arena);
            for oid in [m.player_a, m.player_b] {
                removals(world, oid);
            }
            if world.cfg.olympiad.announce_games {
                announce(world, &m);
            }
        }
        Step::StartsIn(secs) => {
            broadcast_sm(world, &m, true, sm_ids::THE_GRAND_OLYMPIAD_MATCH_WILL_START_IN_S1_SECOND_S, &[SmParam::Int(secs)]);
        }
        Step::Fight => {
            start_fight(world, arena);
            return;
        }
        Step::BackToTown(secs) => {
            for oid in [m.player_a, m.player_b] {
                send_sm_int(world, oid, sm_ids::YOU_WILL_BE_MOVED_BACK_TO_TOWN_IN_S1_SECOND_S, secs);
            }
        }
        Step::Finish => {
            finish(world, arena);
            return;
        }
    }
    world.scheduler.schedule(
        fire_at(world, pause_ms as i64),
        ScheduledTask::OlympiadCountdown { arena, step: step + 1 },
    );
}

/// `OlympiadGameTask.checkDefaulted`: a fighter who is gone, dead, on a
/// subclass, holding a cursed weapon or overloaded forfeits before the port.
fn check_defaulted(world: &mut World, m: &OlympiadMatch) -> bool {
    let mut defaulted = [false, false];
    for (side, (oid, other)) in [(m.player_a, m.player_b), (m.player_b, m.player_a)].into_iter().enumerate() {
        let player = world
            .objects
            .get_component::<Player>(&oid)
            .map(|p| (p.name.clone(), p.class_id != p.base_class_id, p.cursed_weapon_equipped_id));
        let refusal: Option<Option<(i16, Vec<SmParam>)>> = match player {
            None => Some(None),
            Some((name, _, _)) if is_dead(world, oid) => Some(Some((
                sm_ids::YOU_CANNOT_PARTICIPATE_IN_THE_OLYMPIAD_WHILE_DEAD,
                vec![SmParam::PlayerName(name)],
            ))),
            Some((name, true, _)) => Some(Some((
                sm_ids::YOU_HAVE_CHANGED_FROM_YOUR_MAIN_CLASS_TO_A_SUBCLASS_AND_THEREFORE_ARE_REMOVED_FROM_THE_GRAND_OLYMPIAD_GAMES_WAITING_LIST,
                vec![SmParam::PlayerName(name)],
            ))),
            Some((_, _, cursed)) if cursed != 0 => Some(Some((
                sm_ids::IF_YOU_POSSESS_S1_YOU_CANNOT_PARTICIPATE_IN_THE_OLYMPIAD,
                vec![SmParam::ItemName(cursed)],
            ))),
            Some((name, _, _)) if !has_room_to_fight(world, oid) => Some(Some((
                sm_ids::YOU_CAN_T_JOIN_A_GRAND_OLYMPIAD_GAME_MATCH_WITH_THAT_MUCH_STUFF_ON_YOU_REDUCE_YOUR_WEIGHT_TO_BELOW_80_PERCENT_FULL_AND_REQUEST_TO_JOIN_AGAIN,
                vec![SmParam::PlayerName(name)],
            ))),
            Some(_) => None,
        };
        let Some(message) = refusal else {
            continue;
        };
        if let Some((sm, params)) = message {
            send_sm_to_player(world, oid, sm, &params);
        }
        send_sm(
            world,
            other,
            sm_ids::YOUR_OPPONENT_DOES_NOT_MEET_THE_REQUIREMENTS_TO_DO_BATTLE_THE_MATCH_HAS_BEEN_CANCELLED,
        );
        defaulted[side] = true;
    }
    if !defaulted.contains(&true) {
        return false;
    }
    // `validateWinner`'s defaulted branch: the forfeiting side loses a third
    // of its points (at most `OlympiadMaxPoints`), and the match counts for
    // nobody.
    let max_points = world.cfg.olympiad.max_points;
    for (side, (oid, name)) in [(m.player_a, &m.name_a), (m.player_b, &m.name_b)].into_iter().enumerate() {
        if !defaulted[side] {
            continue;
        }
        let lost = world.olympiad.nobles.get(&oid).map_or(0, |n| (n.points / DEFAULT_POINT_DIVIDER).min(max_points));
        if let Some(n) = world.olympiad.nobles.get_mut(&oid) {
            n.points -= lost;
        }
        broadcast_sm(
            world,
            m,
            false,
            sm_ids::S1_HAS_LOST_S2_POINTS_IN_THE_GRAND_OLYMPIAD_GAMES,
            &[SmParam::Text(name.clone()), SmParam::Int(lost)],
        );
    }
    true
}

/// `OlympiadGame.portPlayersToArena`: remember where each fighter stood,
/// stand them up and port them to their side of the stadium.
fn port_in(world: &mut World, arena: usize) {
    let Some(m) = match_at(world, arena) else {
        return;
    };
    let (x, y, z) = STADIUMS[arena];
    let return_a = pos_of(world, m.player_a).unwrap_or((x, y, z));
    let return_b = pos_of(world, m.player_b).unwrap_or((x, y, z));
    update_match(world, arena, |m| {
        m.return_a = return_a;
        m.return_b = return_b;
        m.in_arena = true;
    });
    for (oid, fighter_x) in [(m.player_a, x + FIGHTER_OFFSET_X), (m.player_b, x - FIGHTER_OFFSET_X)] {
        crate::game_loop::character::sit_stand::stand_up(world, oid);
        if let Some(client_id) = crate::game_loop::helpers::client_for_player(world, oid) {
            crate::game_loop::combat::target::set_target(world, client_id, oid, None);
        }
        crate::game_loop::death::teleport_player(world, oid, fighter_x, y, z);
        send_to_player(world, oid, sp::ex_olympiad_mode(sp::olympiad_mode::RED));
        let limit = world.cfg.olympiad.enchant_limit;
        set_enchant_cap(world, oid, (limit >= 0).then_some(limit));
    }
}

/// `OlympiadEnchantLimit` (-1 = none): CT_0 reads it whenever a stat is
/// computed for a player in olympiad mode; the cached stats here are redone
/// when the mode starts and ends.
fn set_enchant_cap(world: &mut World, oid: i32, cap: Option<i32>) {
    let Some(inventory) = world.objects.get_component_mut::<crate::model::inventory::Inventory>(&oid) else {
        return;
    };
    inventory.set_olympiad_enchant_cap(cap);
    crate::game_loop::helpers::recalculate_player_stats_and_vitals(world, oid);
}

/// `OlympiadGame.removals`: strip and reset a fighter on the way in.
///
/// CT_0 also stops the cubics other players gave and takes off an agathion;
/// Interlude has neither (every cubic is the caster's own).
fn removals(world: &mut World, oid: i32) {
    strip_buffs(world, oid);
    take_match_skills(world, oid);
    crate::game_loop::skills::cast::abort_cast(world, oid);
    heal_fully(world, oid);
    let summons = world
        .objects
        .get_component::<crate::model::components::summons::SummonRef>(&oid)
        .copied();
    if let Some(summons) = summons {
        if let Some(servitor) = summons.servitor {
            strip_buffs(world, servitor);
        }
        if let Some(pet) = summons.pet {
            strip_buffs(world, pet);
            crate::game_loop::servitor::unsummon_summon(world, oid, pet);
        }
    }
    if let Some(party) = world
        .objects
        .get_component::<crate::model::components::social::PartyRef>(&oid)
        .map(|r| r.0)
    {
        crate::game_loop::party::remove_party_member(world, party, oid, crate::game_loop::party::LeaveType::Disconnected);
    }
    crate::game_loop::items::check_item_restriction(world, oid);
    disable_shots(world, oid);
    if let Some(reuses) = crate::game_loop::helpers::reuses_mut(world, oid) {
        reuses.0.retain(|_, r| r.total_ms > MAX_RESET_REUSE_MS);
    }
    if let Some(pkt) = crate::game_loop::helpers::skill_list_packet(world, oid) {
        send_to_player(world, oid, pkt);
    }
}

/// The clan, castle and hero skills a fighter loses for the match.
fn take_match_skills(world: &mut World, oid: i32) {
    let Some((clan_id, is_hero)) = world.objects.get_component::<Player>(&oid).map(|p| (p.clan_id, p.is_hero)) else {
        return;
    };
    if clan_id != 0 {
        // The residential skills ride the clan-skill channel, so this takes
        // the castle's as well.
        crate::game_loop::clans::clan_skills::remove_clan_skills_from_member(world, oid);
    }
    if is_hero {
        let hero_skills: Vec<i32> = world.data.skill_trees.hero_skills().iter().map(|&(id, _)| id).collect();
        if let Some(book) = world.objects.get_component_mut::<crate::model::components::skills::SkillBook>(&oid) {
            for id in hero_skills {
                book.0.remove(&id);
            }
        }
    }
}

/// `PlayersStatusBack`: the clan, castle and hero skills come back. So do a
/// clan leader's siege skills: CT_0 never takes them, but here they ride the
/// clan-skill channel [`take_match_skills`] empties.
fn give_match_skills_back(world: &mut World, oid: i32) {
    let Some((clan_id, is_hero)) = world.objects.get_component::<Player>(&oid).map(|p| (p.clan_id, p.is_hero)) else {
        return;
    };
    if clan_id != 0 {
        crate::game_loop::clans::clan_skills::apply_clan_skills_to_member(world, clan_id, oid);
        crate::game_loop::clans::clan_skills::apply_siege_skills_to_leader(world, clan_id, oid);
    }
    if is_hero {
        let hero_skills: Vec<(i32, i32)> = world.data.skill_trees.hero_skills().to_vec();
        if let Some(book) = world.objects.get_component_mut::<crate::model::components::skills::SkillBook>(&oid) {
            for (id, level) in hero_skills {
                book.0.insert(id, level);
            }
        }
    }
}

/// `disableAutoShotsAll` and `unChargeAllShots`: every auto-shot is switched
/// off with its message, and the weapon's charged shots are spent.
fn disable_shots(world: &mut World, oid: i32) {
    for item_id in crate::game_loop::items::auto_shots(world, oid) {
        send_to_player(world, oid, crate::network::enter_world::ex_auto_soul_shot(item_id, false));
        send_sm_to_player(
            world,
            oid,
            sm_ids::THE_AUTOMATIC_USE_OF_S1_HAS_BEEN_DEACTIVATED,
            &[SmParam::ItemName(item_id)],
        );
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&oid) {
        p.auto_shots.clear();
        for shot in [ShotType::Soulshots, ShotType::Spiritshots, ShotType::BlessedSpiritshots] {
            p.uncharge_shot(shot);
        }
    }
}

/// `OlympiadGame.announceGame`: every Olympiad Manager shouts that a match is
/// about to begin.
fn announce(world: &mut World, m: &OlympiadMatch) {
    let kind = match m.kind {
        CompetitionType::NonClassed => "class-free individual match",
        CompetitionType::Classed => "class-specific individual match",
    };
    let text = format!(
        "Olympiad {kind} is going to begin in Arena {} in a moment.",
        m.arena + 1
    );
    let mut managers = Vec::new();
    world
        .objects
        .for_each_mut::<&crate::model::npc::Npc>(|npc| {
            if npc.npc_id == OLYMPIAD_MANAGER_NPC {
                managers.push(npc.object_id);
            }
        });
    for npc in managers {
        crate::game_loop::npc::say::npc_shout_text(world, npc, &text);
    }
}

/// `runGame` after the countdown: buff and heal both, then start the fight
/// (`makeCompetitionStart`) unless a fighter dropped out.
fn start_fight(world: &mut World, arena: usize) {
    let Some(m) = match_at(world, arena) else {
        return;
    };
    for oid in [m.player_a, m.player_b] {
        apply_buffs(world, oid);
        heal_fully(world, oid);
    }
    if m.disconnected_a || m.disconnected_b || m.aborted {
        resolve(world, arena);
        return;
    }
    let deadline = world.tick + ms_to_ticks(world.cfg.olympiad.battle_ms);
    let now = commons::util::now_millis();
    update_match(world, arena, |m| {
        m.started = true;
        m.start_ms = now;
        m.deadline_tick = deadline;
    });
    broadcast_sm(world, &m, true, sm_ids::THE_MATCH_HAS_STARTED_FIGHT, &[]);
    // Each fighter sees the other as side 1; spectators see both sides.
    let info_a = olympiad_user_info(world, m.player_a, 1);
    let info_b = olympiad_user_info(world, m.player_b, 1);
    if let Some(pkt) = info_b {
        send_to_player(world, m.player_a, pkt);
    }
    if let Some(pkt) = info_a.clone() {
        send_to_player(world, m.player_b, pkt);
    }
    let side_b = olympiad_user_info(world, m.player_b, 2);
    for spec in spectators(world, arena) {
        for pkt in [info_a.clone(), side_b.clone()].into_iter().flatten() {
            send_to_player(world, spec, pkt);
        }
    }
    world.scheduler.schedule(
        fire_at(world, BATTLE_POLL_MS),
        ScheduledTask::OlympiadMatchTick { arena },
    );
}

/// `OlympiadGameTask.applyBuffs`: Haste and Wind Walk for fighters, a
/// stronger Wind Walk for mages.
fn apply_buffs(world: &mut World, oid: i32) {
    let Some(class_id) = world.objects.get_component::<Player>(&oid).map(|p| p.class_id) else {
        return;
    };
    let buffs: &[(i32, i32)] = if world.data.categories.contains("MAGE_GROUP", class_id) {
        &MAGE_BUFFS
    } else {
        &FIGHTER_BUFFS
    };
    for &(id, level) in buffs {
        let Some(skill) = crate::game_loop::skills::skill_by_id(world, id, level) else {
            continue;
        };
        broadcast_self_cast(world, oid, &skill);
        crate::game_loop::skills::effects::apply_skill_effects(world, oid, oid, &skill);
    }
}

fn broadcast_self_cast(world: &World, oid: i32, skill: &crate::model::skill::Skill) {
    let (Some(player), Some(pos)) = (
        world.objects.get_component::<Player>(&oid),
        world.objects.get_component::<crate::model::components::space::Position>(&oid),
    ) else {
        return;
    };
    let pkt = sp::magic_skill_use(
        player,
        pos,
        (oid, pos.x, pos.y, pos.z),
        skill.id,
        skill.level,
        skill.hit_time,
        skill.reuse_delay,
    );
    crate::game_loop::net::broadcast::broadcast_from(world, oid, &pkt);
}

/// The battle poll (`OlympiadGameTask.runGame`'s 10 s loop): end the fight on
/// a winner (`haveWinner`) or when `OlympiadBattle` runs out.
pub(crate) fn handle_match_tick(world: &mut World, arena: usize) {
    let Some(m) = match_at(world, arena) else {
        return;
    };
    let fighter_down = |oid: i32| {
        world.objects.get_component::<Player>(&oid).is_none() || is_dead(world, oid)
    };
    let have_winner = m.aborted
        || m.disconnected_a
        || m.disconnected_b
        || fighter_down(m.player_a)
        || fighter_down(m.player_b);
    if !have_winner && world.tick < m.deadline_tick {
        world.scheduler.schedule(
            fire_at(world, BATTLE_POLL_MS),
            ScheduledTask::OlympiadMatchTick { arena },
        );
        return;
    }
    resolve(world, arena);
}

/// The result of a fight that was not defaulted.
enum Outcome {
    /// One side disconnected after the port in (both, if both did).
    Crash { a: bool, b: bool },
    Win { winner_is_a: bool },
    Draw,
    /// Both fighters gone without a crash flag: a draw with no point change.
    BothGone,
}

/// `OlympiadGame.validateWinner` (all but the defaulted branch), then the
/// back-to-town countdown, or the finish straight away after a crash.
fn resolve(world: &mut World, arena: usize) {
    let Some(m) = match_at(world, arena) else {
        return;
    };
    update_match(world, arena, |m| m.started = false);
    if m.aborted {
        schedule_step(world, arena, Step::Finish);
        return;
    }
    let online = |oid: i32| world.objects.get_component::<Player>(&oid).is_some();
    let hp = |oid: i32| -> f64 {
        if !online(oid) || is_dead(world, oid) {
            return 0.0;
        }
        let v = world.objects.get_component::<crate::model::components::stats::Vitals>(&oid).map_or(0.0, |v| v.cur_hp);
        let cp = world
            .objects
            .get_component::<crate::model::components::stats::PlayerVitals>(&oid)
            .map_or(0.0, |pv| pv.cur_cp);
        v + cp
    };
    let outcome = if m.disconnected_a || m.disconnected_b {
        Outcome::Crash { a: m.disconnected_a, b: m.disconnected_b }
    } else {
        let (hp_a, hp_b) = (hp(m.player_a), hp(m.player_b));
        let (on_a, on_b) = (online(m.player_a), online(m.player_b));
        if !on_a && !on_b {
            Outcome::BothGone
        } else if !on_b || (hp_b == 0.0 && hp_a != 0.0) {
            Outcome::Win { winner_is_a: true }
        } else if !on_a || (hp_a == 0.0 && hp_b != 0.0) {
            Outcome::Win { winner_is_a: false }
        } else {
            Outcome::Draw
        }
    };
    record_outcome(world, &m, &outcome);
    for oid in [m.player_a, m.player_b] {
        if let Some(n) = world.olympiad.nobles.get_mut(&oid) {
            n.comp_done += 1;
        }
    }
    match outcome {
        Outcome::Crash { .. } => schedule_step(world, arena, Step::Finish),
        _ => schedule_step(world, arena, Step::BackToTown(40)),
    }
}

fn schedule_step(world: &mut World, arena: usize, step: Step) {
    let index = step_index(world, step);
    world.scheduler.schedule(world.tick, ScheduledTask::OlympiadCountdown { arena, step: index });
}

/// The points, counts, messages, reward and fight log of a result.
fn record_outcome(world: &mut World, m: &OlympiadMatch, outcome: &Outcome) {
    let o = &world.cfg.olympiad;
    let (divider, reward_count) = match m.kind {
        CompetitionType::NonClassed => (NON_CLASSED_POINT_DIVIDER, o.nonclassed_reward_count),
        CompetitionType::Classed => (CLASSED_POINT_DIVIDER, o.classed_reward_count),
    };
    let (max_points, reward_item) = (o.max_points, o.battle_reward_item);
    let points = |oid: i32| world.olympiad.nobles.get(&oid).map_or(0, |n| n.points);
    let (points_a, points_b) = (points(m.player_a), points(m.player_b));
    let point_diff = (points_a.min(points_b) / divider).min(max_points);
    let change = |world: &mut World, oid: i32, delta: i32, won: i32, lost: i32, drawn: i32| {
        if let Some(n) = world.olympiad.nobles.get_mut(&oid) {
            n.points += delta;
            n.comp_won += won;
            n.comp_lost += lost;
            n.comp_drawn += drawn;
        }
    };
    let fighters = [(m.player_a, &m.name_a), (m.player_b, &m.name_b)];
    let mut winner_side = 0;
    match *outcome {
        Outcome::Crash { a, b } => {
            for (crashed, (oid, _)) in [a, b].into_iter().zip(fighters) {
                if crashed {
                    change(world, oid, -point_diff, 0, 1, 0);
                }
            }
            if a != b {
                let (oid, name) = if a { fighters[1] } else { fighters[0] };
                change(world, oid, point_diff, 1, 0, 0);
                broadcast_sm(world, m, true, sm_ids::CONGRATULATIONS_S1_YOU_WIN_THE_MATCH, &[SmParam::Text(name.clone())]);
                broadcast_sm(
                    world,
                    m,
                    false,
                    sm_ids::S1_HAS_EARNED_S2_POINTS_IN_THE_GRAND_OLYMPIAD_GAMES,
                    &[SmParam::Text(name.clone()), SmParam::Int(point_diff)],
                );
            }
        }
        Outcome::BothGone => {
            change(world, m.player_a, 0, 0, 0, 1);
            change(world, m.player_b, 0, 0, 0, 1);
            broadcast_sm(world, m, true, sm_ids::THERE_IS_NO_VICTOR_THE_MATCH_ENDS_IN_A_TIE, &[]);
        }
        Outcome::Win { winner_is_a } => {
            let (winner, loser) = if winner_is_a { (fighters[0], fighters[1]) } else { (fighters[1], fighters[0]) };
            winner_side = if winner_is_a { 1 } else { 2 };
            change(world, winner.0, point_diff, 1, 0, 0);
            change(world, loser.0, -point_diff, 0, 1, 0);
            broadcast_sm(world, m, true, sm_ids::CONGRATULATIONS_S1_YOU_WIN_THE_MATCH, &[SmParam::Text(winner.1.clone())]);
            broadcast_sm(
                world,
                m,
                false,
                sm_ids::S1_HAS_EARNED_S2_POINTS_IN_THE_GRAND_OLYMPIAD_GAMES,
                &[SmParam::Text(winner.1.clone()), SmParam::Int(point_diff)],
            );
            broadcast_sm(
                world,
                m,
                false,
                sm_ids::S1_HAS_LOST_S2_POINTS_IN_THE_GRAND_OLYMPIAD_GAMES,
                &[SmParam::Text(loser.1.clone()), SmParam::Int(point_diff)],
            );
            save_fight(world, m, winner_side);
            if let Some(client_id) = crate::game_loop::helpers::client_for_player(world, winner.0) {
                crate::game_loop::character::inventory::give_item_with_earned_message(
                    world,
                    client_id,
                    winner.0,
                    reward_item,
                    reward_count,
                );
            }
        }
        Outcome::Draw => {
            save_fight(world, m, 0);
            broadcast_sm(world, m, true, sm_ids::THERE_IS_NO_VICTOR_THE_MATCH_ENDS_IN_A_TIE, &[]);
            for ((oid, name), fighter_points) in fighters.into_iter().zip([points_a, points_b]) {
                let lost = (fighter_points / DRAW_POINT_DIVIDER).min(max_points);
                change(world, oid, -lost, 0, 0, 1);
                broadcast_sm(
                    world,
                    m,
                    false,
                    sm_ids::S1_HAS_LOST_S2_POINTS_IN_THE_GRAND_OLYMPIAD_GAMES,
                    &[SmParam::Text(name.clone()), SmParam::Int(lost)],
                );
            }
        }
    }
    let outcome_name = match outcome {
        Outcome::Crash { .. } => "crash",
        Outcome::BothGone | Outcome::Draw => "draw",
        Outcome::Win { .. } => "win",
    };
    commons::audit::record(
        commons::audit::Category::Olympiad,
        serde_json::json!({
            "outcome": outcome_name,
            "player_a": m.name_a,
            "player_a_oid": m.player_a,
            "player_b": m.name_b,
            "player_b_oid": m.player_b,
            "winner_side": winner_side,
            "points": point_diff,
            "classed": m.kind == CompetitionType::Classed,
        }),
    );
}

/// `OlympiadGame.saveResults`: one row of `olympiad_fights`.
fn save_fight(world: &World, m: &OlympiadMatch, winner: i32) {
    let _ = world.db.send(crate::db::DbCommand::SaveOlympiadFight {
        char_one_id: m.player_a,
        char_two_id: m.player_b,
        char_one_class: m.class_a,
        char_two_class: m.class_b,
        winner,
        start_ms: m.start_ms,
        duration_ms: commons::util::now_millis() - m.start_ms,
        classed: m.kind == CompetitionType::Classed,
    });
}

/// The end of `OlympiadGameTask.run`: `PlayersStatusBack`, `cleanEffects`,
/// `portPlayersBack` and the stadium is free again.
fn finish(world: &mut World, arena: usize) {
    let Some(m) = match_at(world, arena) else {
        return;
    };
    for (oid, ret) in [(m.player_a, m.return_a), (m.player_b, m.return_b)] {
        world.olympiad.in_competition.remove(&oid);
        if world.objects.get_component::<Player>(&oid).is_none() {
            continue;
        }
        if m.in_arena {
            set_enchant_cap(world, oid, None);
            if is_dead(world, oid) {
                crate::game_loop::death::do_revive(world, oid);
            }
            heal_fully(world, oid);
        }
        send_to_player(world, oid, sp::ex_olympiad_mode(sp::olympiad_mode::NONE));
        if m.in_arena {
            give_match_skills_back(world, oid);
        }
        if let Some(pkt) = crate::game_loop::helpers::skill_list_packet(world, oid) {
            send_to_player(world, oid, pkt);
        }
        strip_buffs(world, oid);
        if m.in_arena {
            send_to_player(world, oid, sp::ex_olympiad_match_end());
            crate::game_loop::death::teleport_player(world, oid, ret.0, ret.1, ret.2);
        }
    }
    for spec in spectators(world, arena) {
        send_to_player(world, spec, sp::ex_olympiad_match_end());
    }
    world.olympiad.matches.retain(|x| x.arena != arena);
    save_all(world);
}

/// `stopAllEffectsExceptThoseThatLastThroughDeath`: drop every active buff.
pub(crate) fn strip_buffs(world: &mut World, object_id: i32) {
    crate::game_loop::skills::effects::expire_active_buffs(world, object_id);
}

/// `setCurrentCp/Hp/Mp(max)`.
fn heal_fully(world: &mut World, oid: i32) {
    let mut updates = Vec::new();
    if let Some(v) = world.objects.get_component_mut::<crate::model::components::stats::Vitals>(&oid) {
        v.cur_hp = f64::from(v.max_hp);
        v.cur_mp = f64::from(v.max_mp);
        updates.push((sp::status_update_type::CUR_HP, v.max_hp));
        updates.push((sp::status_update_type::CUR_MP, v.max_mp));
    }
    if let Some(pv) = world.objects.get_component_mut::<crate::model::components::stats::PlayerVitals>(&oid) {
        pv.cur_cp = f64::from(pv.max_cp);
        updates.push((sp::status_update_type::CUR_CP, pv.max_cp));
    }
    if !updates.is_empty() {
        send_to_player(world, oid, sp::status_update(oid, &updates));
    }
}

/// `OlympiadGame.broadcastMessage`: to both fighters, and with `to_all` to the
/// stadium's spectators too.
fn broadcast_sm(world: &mut World, m: &OlympiadMatch, to_all: bool, sm: i16, params: &[SmParam]) {
    let mut to = vec![m.player_a, m.player_b];
    if to_all {
        to.extend(spectators(world, m.arena));
    }
    for oid in to {
        send_sm_to_player(world, oid, sm, params);
    }
}

/// CT_0 `ExOlympiadUserInfo(player, side)` for a fighter.
pub(super) fn olympiad_user_info(world: &World, object_id: i32, side: u8) -> Option<Vec<u8>> {
    let p = world.objects.get_component::<Player>(&object_id)?;
    let v = world
        .objects
        .get_component::<crate::model::components::stats::Vitals>(&object_id)?;
    let pv = world
        .objects
        .get_component::<crate::model::components::stats::PlayerVitals>(&object_id)?;
    Some(sp::ex_olympiad_user_info(
        side,
        object_id,
        &p.name,
        p.class_id,
        (v.cur_hp as i32, v.max_hp),
        (pv.cur_cp as i32, pv.max_cp),
    ))
}

/// The players spectating stadium `arena`.
pub(super) fn spectators(world: &mut World, arena: usize) -> Vec<i32> {
    let mut out = Vec::new();
    world
        .objects
        .for_each_mut::<(&Player, &OlympiadObserver)>(|(p, o)| {
            if o.arena == arena as i32 {
                out.push(p.object_id);
            }
        });
    out
}

pub(super) fn is_online(world: &World, object_id: i32) -> bool {
    world.objects.get_component::<Player>(&object_id).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_countdowns_follow_ct0s_steps() {
        let steps = timeline(30);
        let said: Vec<Step> = steps.iter().map(|(s, _)| *s).collect();
        let pauses: u64 = steps.iter().take_while(|(s, _)| *s != Step::Enter).map(|(_, p)| p).sum();
        assert_eq!(pauses, 30_000, "the teleport countdown lasts the wait time");
        assert_eq!(
            &said[..9],
            &[
                Step::MovedIn(30),
                Step::MovedIn(15),
                Step::MovedIn(10),
                Step::MovedIn(5),
                Step::MovedIn(4),
                Step::MovedIn(3),
                Step::MovedIn(2),
                Step::MovedIn(1),
                Step::Enter,
            ]
        );
        let battle: Vec<i32> = said
            .iter()
            .filter_map(|s| if let Step::StartsIn(n) = s { Some(*n) } else { None })
            .collect();
        assert_eq!(battle, vec![45, 35, 25, 15, 10, 5, 4, 3, 2, 1]);
        let home: Vec<i32> = said
            .iter()
            .filter_map(|s| if let Step::BackToTown(n) = s { Some(*n) } else { None })
            .collect();
        assert_eq!(home, vec![40, 30, 20, 10, 5, 4, 3, 2, 1]);
        let first: Vec<i32> = timeline(120)
            .iter()
            .filter_map(|(s, _)| if let Step::MovedIn(n) = s { Some(*n) } else { None })
            .collect();
        assert_eq!(first, vec![120, 60, 30, 15, 10, 5, 4, 3, 2, 1]);
    }
}
