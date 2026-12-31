//! The matches: choosing the opponents, the way into one of the 22 stadiums, the
//! countdowns, the fight, the result and the way back.

use super::fire_at;
use super::registration::has_room_to_fight;
use super::save_all;
use super::send_sm_int;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::helpers::send_sm_bare_to_player as send_sm;
use crate::game_loop::helpers::send_sm_to_player;
use crate::game_loop::helpers::send_to_player;
use crate::game_loop::space::position::pos_of;
use crate::game_loop::time::TICKS_PER_SECOND;
use crate::model::Player;
use crate::model::ShotType;
use crate::model::components::player::OlympiadObserver;
use crate::model::olympiad::CompetitionType;
use crate::model::olympiad::NobleStats;
use crate::model::olympiad::OLYMPIAD_MANAGER_NPC;
use crate::model::olympiad::OlympiadMatch;
use crate::network::server_packets::{self as sp, SmParam, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::scheduler::ms_to_ticks;
use crate::world::World;

type Place = (i32, i32, i32);

/// Where the first and the second fighter start, and where the spectators are.
#[derive(Clone, Copy)]
pub(crate) struct Stadium {
    pub first_fighter: Place,
    pub second_fighter: Place,
    pub spectators: Place,
}

const fn stadium(first_fighter: Place, second_fighter: Place, spectators: Place) -> Stadium {
    Stadium {
        first_fighter,
        second_fighter,
        spectators,
    }
}

pub(crate) const STADIUMS: [Stadium; 22] = [
    stadium(
        (-21680, -21028, -3022),
        (-19953, -21028, -3022),
        (-20816, -21028, -3022),
    ),
    stadium(
        (-119418, -225003, -3327),
        (-121143, -225003, -3327),
        (-120280, -225003, -3327),
    ),
    stadium(
        (-101625, -209004, -3327),
        (-103350, -209004, -3327),
        (-102487, -209004, -3327),
    ),
    stadium(
        (-119385, -207371, -3327),
        (-121110, -207371, -3327),
        (-120247, -207371, -3327),
    ),
    stadium(
        (-86650, -224987, -3327),
        (-88375, -224987, -3327),
        (-87512, -224987, -3327),
    ),
    stadium(
        (-80875, -213211, -3327),
        (-82600, -213211, -3327),
        (-81737, -213211, -3327),
    ),
    stadium(
        (-86610, -207354, -3327),
        (-88335, -207354, -3327),
        (-87472, -207354, -3327),
    ),
    stadium(
        (-92940, -218254, -3327),
        (-94665, -218254, -3327),
        (-93802, -218254, -3327),
    ),
    stadium(
        (-76250, -218700, -3327),
        (-77975, -218700, -3327),
        (-77112, -218700, -3327),
    ),
    stadium(
        (-68857, -209034, -3327),
        (-70582, -209034, -3327),
        (-69719, -209034, -3327),
    ),
    stadium(
        (-75962, -201226, -3327),
        (-77687, -201226, -3327),
        (-76824, -201226, -3327),
    ),
    stadium(
        (-109018, -218699, -3327),
        (-110743, -218699, -3327),
        (-109880, -218699, -3327),
    ),
    stadium(
        (-125722, -218251, -3327),
        (-127447, -218251, -3327),
        (-126584, -218251, -3327),
    ),
    stadium(
        (-108730, -201227, -3327),
        (-110455, -201227, -3327),
        (-109592, -201227, -3327),
    ),
    stadium(
        (-86618, -240142, -3327),
        (-88343, -240142, -3327),
        (-87480, -240142, -3327),
    ),
    stadium(
        (-80890, -245964, -3327),
        (-82615, -245964, -3327),
        (-81752, -245964, -3327),
    ),
    stadium(
        (-76249, -251482, -3327),
        (-77974, -251482, -3327),
        (-77111, -251482, -3327),
    ),
    stadium(
        (-68857, -241771, -3327),
        (-70582, -241771, -3327),
        (-69719, -241771, -3327),
    ),
    stadium(
        (-75961, -233995, -3327),
        (-77686, -233995, -3327),
        (-76823, -233995, -3327),
    ),
    stadium(
        (-92953, -251034, -3327),
        (-94678, -251034, -3327),
        (-93815, -251034, -3327),
    ),
    stadium(
        (-86650, -257787, -3327),
        (-88375, -257787, -3327),
        (-87512, -257787, -3327),
    ),
    stadium(
        (-113674, -213194, -3327),
        (-115399, -213194, -3327),
        (-114536, -213194, -3327),
    ),
];
/// How often nobles whose list is too short are told that the games may be delayed.
const DELAY_NOTICE_INTERVAL_TICKS: u64 = 300 * TICKS_PER_SECOND;
/// New matches start one second apart, to spread the managers' shouts.
const MATCH_START_SPACING_MS: i64 = 1000;
/// How often a running fight is checked for a winner, and the HP bars of the
/// fighters are sent.
const BATTLE_POLL_MS: i64 = 1000;
const PAUSE_AFTER_PORT_MS: u64 = 5000;
/// The buffs each fighter gets as the fight starts.
const FIGHTER_BUFFS: [(i32, i32); 2] = [(1086, 2), (1204, 1)]; // Haste, Wind Walk
const MAGE_BUFFS: [(i32, i32); 1] = [(1204, 2)]; // Wind Walk
/// The winner takes `min(points) / divider` from the loser. In a draw each side
/// loses `points / divider`.
const CLASSED_POINT_DIVIDER: i32 = 3;
const NON_CLASSED_POINT_DIVIDER: i32 = 5;
/// A noble who gives up before the teleport loses a third of the points.
const FORFEIT_POINT_DIVIDER: i32 = 3;

/// One step of a match's timeline, run by `ScheduledTask::OlympiadCountdown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// "You will be moved to the Olympiad Stadium in N seconds."
    MovedIn(i32),
    Enter,
    /// "The Grand Olympiad match will start in N seconds."
    StartsIn(i32),
    /// Buff, heal and start the fight; the battle poll takes over.
    Fight,
    /// "You will be moved back to town in N seconds."
    BackToTown(i32),
    /// Give both fighters back what they had, send them back and free the stadium.
    Finish,
}

/// A match's timeline: `(step, pause after it in ms)`. The teleport
/// countdown follows `OlympiadWaitTime`; the pause shrinks at 60, 30, 15 and
/// 5 seconds left. The battle and back-to-town countdowns are fixed.
fn timeline(wait_time_secs: i64) -> Vec<(Step, u64)> {
    let mut steps = Vec::new();
    countdown(
        &mut steps,
        wait_time_secs as i32,
        60,
        TELEPORT_STEPS,
        Step::MovedIn,
    );
    steps.push((Step::Enter, PAUSE_AFTER_PORT_MS));
    countdown(&mut steps, 45, 10, BATTLE_STEPS, Step::StartsIn);
    steps.push((Step::Fight, 0));
    countdown(&mut steps, 40, 10, BACK_TO_TOWN_STEPS, Step::BackToTown);
    steps.push((Step::Finish, 0));
    steps
}

/// As `(seconds left, new pause in seconds)`: the messages come more often near the end of
/// a countdown.
const TELEPORT_STEPS: &[(i32, i32)] = &[(60, 30), (30, 15), (15, 5), (5, 1)];
const BATTLE_STEPS: &[(i32, i32)] = &[(15, 5), (10, 5), (5, 1)];
const BACK_TO_TOWN_STEPS: &[(i32, i32)] = &[(10, 5), (5, 1)];

/// A countdown from `from` seconds, with a message at each step. `rules` say when the pause
/// between messages changes.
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

/// Whether the player is in a stadium for a match that is not over.
pub(crate) fn in_match(world: &World, object_id: i32) -> bool {
    world
        .olympiad
        .matches
        .iter()
        .any(|m| m.is_fighting_in_arena(object_id))
}

/// Whether the player is in a stadium while the fight has not started yet, or is over.
pub(crate) fn is_waiting_in_stadium(world: &World, object_id: i32) -> bool {
    world
        .olympiad
        .matches
        .iter()
        .any(|m| !m.started && m.is_fighting_in_arena(object_id))
}

/// Whether a fighter may attack the target. Only the opponent can be attacked, and only
/// while the fight runs. `None` if the attacker is not in a match.
pub(crate) fn match_attack_rule(world: &World, attacker: i32, target: i32) -> Option<bool> {
    let m = world
        .olympiad
        .matches
        .iter()
        .find(|m| m.is_fighting_in_arena(attacker))?;
    Some(m.started && m.has(target) && attacker != target)
}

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

/// Fill the free stadiums. Every second stadium takes a match between nobles of
/// one class first, so that both kinds get their share.
pub(crate) fn make_matches(world: &mut World) {
    if !world.olympiad.in_comp_period {
        return;
    }
    let ready_classes = ready_classes(world);
    let is_non_classed_ready =
        world.olympiad.non_class_registers.len() >= world.cfg.olympiad.nonclassed_participants;
    warn_of_delays(world, ready_classes.is_empty(), is_non_classed_ready);

    let mut started = 0;
    for arena in 0..STADIUMS.len() {
        if world.olympiad.matches.iter().any(|m| m.arena == arena) {
            continue;
        }
        let class_id = random_class_with_pair(world, &ready_classes);
        let has_non_classed_pair =
            is_non_classed_ready && world.olympiad.non_class_registers.len() >= 2;
        let prefers_classed = arena % 2 == 0;
        let (kind, class_id) = match class_id {
            Some(class_id) if prefers_classed || !has_non_classed_pair => {
                (CompetitionType::Classed, class_id)
            }
            _ if has_non_classed_pair => (CompetitionType::NonClassed, 0),
            _ => break,
        };
        let a = take_random(world, kind, class_id);
        let b = take_random(world, kind, class_id);
        start_match(world, arena, kind, a, b, started * MATCH_START_SPACING_MS);
        started += 1;
    }
}

fn random_class_with_pair(world: &mut World, classes: &[i32]) -> Option<i32> {
    let with_pair: Vec<i32> = classes
        .iter()
        .copied()
        .filter(|class_id| {
            world
                .olympiad
                .class_registers
                .get(class_id)
                .is_some_and(|list| list.len() >= 2)
        })
        .collect();
    (!with_pair.is_empty()).then(|| with_pair[world.roll(with_pair.len() as i32) as usize])
}

/// Each kind of match has its own notice.
fn warn_of_delays(world: &mut World, no_class_is_ready: bool, is_non_classed_ready: bool) {
    let is_due = |last_tick: u64| world.tick >= last_tick + DELAY_NOTICE_INTERVAL_TICKS;
    let mut waiting: Vec<i32> = Vec::new();
    if no_class_is_ready && is_due(world.olympiad.last_classed_delay_notice_tick) {
        let classed: Vec<i32> = world
            .olympiad
            .class_registers
            .values()
            .flatten()
            .copied()
            .collect();
        if !classed.is_empty() {
            waiting.extend(classed);
            world.olympiad.last_classed_delay_notice_tick = world.tick;
        }
    }
    if !is_non_classed_ready
        && is_due(world.olympiad.last_non_classed_delay_notice_tick)
        && !world.olympiad.non_class_registers.is_empty()
    {
        waiting.extend(&world.olympiad.non_class_registers);
        world.olympiad.last_non_classed_delay_notice_tick = world.tick;
    }
    for oid in waiting {
        send_sm(
            world,
            oid,
            sm_ids::THE_GAMES_MAY_BE_DELAYED_DUE_TO_AN_INSUFFICIENT_NUMBER_OF_PLAYERS_WAITING,
        );
    }
}

/// Takes a random noble from the list.
fn take_random(world: &mut World, kind: CompetitionType, class_id: i32) -> i32 {
    let len = match kind {
        CompetitionType::NonClassed => world.olympiad.non_class_registers.len(),
        CompetitionType::Classed => world
            .olympiad
            .class_registers
            .get(&class_id)
            .map_or(0, Vec::len),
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
        start_ms: 0,
        deadline_tick: 0,
        damage_by_a: 0.0,
        damage_by_b: 0.0,
        return_a: (0, 0, 0),
        return_b: (0, 0, 0),
    });
    tracing::info!(
        "Olympiad: match in arena {}: {player_a} vs {player_b}.",
        arena + 1
    );
    world.scheduler.schedule(
        world.tick + ms_to_ticks(delay_ms),
        ScheduledTask::OlympiadCountdown { arena, step: 0 },
    );
}

fn match_at(world: &World, arena: usize) -> Option<OlympiadMatch> {
    world
        .olympiad
        .matches
        .iter()
        .find(|m| m.arena == arena)
        .cloned()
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
                send_sm_int(
                    world,
                    oid,
                    sm_ids::YOU_WILL_BE_MOVED_TO_THE_OLYMPIAD_STADIUM_IN_S1_SECOND_S,
                    secs,
                );
            }
        }
        Step::Enter => {
            if check_defaulted(world, &m) {
                finish(world, arena);
                return;
            }
            port_in(world, arena);
            for oid in [m.player_a, m.player_b] {
                prepare_fighter(world, oid);
            }
            if world.cfg.olympiad.announce_games {
                announce(world, &m);
            }
        }
        Step::StartsIn(secs) => {
            broadcast_sm(
                world,
                &m,
                true,
                sm_ids::THE_GRAND_OLYMPIAD_MATCH_WILL_START_IN_S1_SECOND_S,
                &[SmParam::Int(secs)],
            );
        }
        Step::Fight => {
            start_fight(world, arena);
            return;
        }
        Step::BackToTown(secs) => {
            for oid in [m.player_a, m.player_b] {
                send_sm_int(
                    world,
                    oid,
                    sm_ids::YOU_WILL_BE_MOVED_BACK_TO_TOWN_IN_S1_SECOND_S,
                    secs,
                );
            }
        }
        Step::Finish => {
            finish(world, arena);
            return;
        }
    }
    world.scheduler.schedule(
        fire_at(world, pause_ms as i64),
        ScheduledTask::OlympiadCountdown {
            arena,
            step: step + 1,
        },
    );
}

/// What a fighter who may not enter the stadium is told. A player who has left
/// the game is told nothing.
fn entry_refusal(world: &World, oid: i32) -> Option<Option<(i16, SmParam)>> {
    let Some(player) = world.objects.get_component::<Player>(&oid) else {
        return Some(None);
    };
    let name = || SmParam::PlayerName(player.name.clone());
    let is_observing = super::is_observing(world, oid)
        || crate::game_loop::space::observation::is_observing(world, oid);
    let refusal = if is_observing {
        return Some(None);
    } else if is_dead(world, oid) {
        (
            sm_ids::YOU_CANNOT_PARTICIPATE_IN_THE_OLYMPIAD_WHILE_DEAD,
            name(),
        )
    } else if player.class_id != player.base_class_id {
        (
            sm_ids::YOU_HAVE_CHANGED_FROM_YOUR_MAIN_CLASS_TO_A_SUBCLASS_AND_THEREFORE_ARE_REMOVED_FROM_THE_GRAND_OLYMPIAD_GAMES_WAITING_LIST,
            name(),
        )
    } else if player.cursed_weapon_equipped_id != 0 {
        (
            sm_ids::IF_YOU_POSSESS_S1_YOU_CANNOT_PARTICIPATE_IN_THE_OLYMPIAD,
            SmParam::ItemName(player.cursed_weapon_equipped_id),
        )
    } else if !has_room_to_fight(world, oid) {
        (
            sm_ids::YOU_CAN_T_JOIN_A_GRAND_OLYMPIAD_GAME_MATCH_WITH_THAT_MUCH_STUFF_ON_YOU_REDUCE_YOUR_WEIGHT_TO_BELOW_80_PERCENT_FULL_AND_REQUEST_TO_JOIN_AGAIN,
            name(),
        )
    } else if player.teleporting {
        (
            sm_ids::YOU_CANNOT_PARTICIPATE_IN_THE_OLYMPIAD_DURING_TELEPORT,
            name(),
        )
    } else {
        return None;
    };
    Some(Some(refusal))
}

/// A fighter who may not enter forfeits: the match is cancelled, counts for
/// nobody, and costs that fighter points.
fn check_defaulted(world: &mut World, m: &OlympiadMatch) -> bool {
    let mut defaulted = [false, false];
    for (side, (oid, other)) in [(m.player_a, m.player_b), (m.player_b, m.player_a)]
        .into_iter()
        .enumerate()
    {
        let Some(message) = entry_refusal(world, oid) else {
            continue;
        };
        if let Some((sm, param)) = message {
            send_sm_to_player(world, oid, sm, &[param]);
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
    let max_points = world.cfg.olympiad.max_points;
    for (side, (oid, name)) in [(m.player_a, &m.name_a), (m.player_b, &m.name_b)]
        .into_iter()
        .enumerate()
    {
        if !defaulted[side] {
            continue;
        }
        let lost = world
            .olympiad
            .nobles
            .get(&oid)
            .map_or(0, |n| (n.points / FORFEIT_POINT_DIVIDER).min(max_points));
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

fn port_in(world: &mut World, arena: usize) {
    let Some(m) = match_at(world, arena) else {
        return;
    };
    let stadium = STADIUMS[arena];
    let return_a = pos_of(world, m.player_a).unwrap_or(stadium.spectators);
    let return_b = pos_of(world, m.player_b).unwrap_or(stadium.spectators);
    update_match(world, arena, |m| {
        m.return_a = return_a;
        m.return_b = return_b;
        m.in_arena = true;
    });
    for (oid, (x, y, z), mode) in [
        (m.player_a, stadium.first_fighter, sp::olympiad_mode::BLUE),
        (m.player_b, stadium.second_fighter, sp::olympiad_mode::RED),
    ] {
        crate::game_loop::character::sit_stand::stand_up(world, oid);
        if let Some(client_id) = crate::game_loop::helpers::client_for_player(world, oid) {
            crate::game_loop::combat::target::set_target(world, client_id, oid, None);
        }
        crate::game_loop::death::teleport_player(world, oid, x, y, z);
        send_to_player(world, oid, sp::ex_olympiad_mode(mode));
        let limit = world.cfg.olympiad.enchant_limit;
        set_enchant_cap(world, oid, (limit >= 0).then_some(limit));
    }
}

/// Limits the enchant levels that count for the player's stats (`OlympiadEnchantLimit`, -1
/// for no limit). The stats must be computed again when the limit starts and ends.
fn set_enchant_cap(world: &mut World, oid: i32, cap: Option<i32>) {
    let Some(inventory) = world
        .objects
        .get_component_mut::<crate::model::inventory::Inventory>(&oid)
    else {
        return;
    };
    inventory.set_olympiad_enchant_cap(cap);
    crate::game_loop::helpers::recalculate_player_stats_and_vitals(world, oid);
}

/// Strip and reset a fighter who has just entered the stadium.
fn prepare_fighter(world: &mut World, oid: i32) {
    strip_buffs(world, oid);
    take_match_skills(world, oid);
    crate::game_loop::skills::cast::abort_cast(world, oid);
    crate::game_loop::skills::cubic::remove_cubics_given_by_others(world, oid);
    make_visible(world, oid);
    heal_fully(world, oid);
    if world
        .objects
        .get_component::<Player>(&oid)
        .is_some_and(Player::is_mounted)
    {
        crate::game_loop::admin::mounts::dismount(world, oid);
    }
    let summons = world
        .objects
        .get_component::<crate::model::components::summons::SummonRef>(&oid)
        .copied();
    if let Some(summons) = summons {
        if let Some(servitor) = summons.servitor {
            stop_servitor(world, servitor);
            strip_buffs(world, servitor);
            heal_fully(world, servitor);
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
        crate::game_loop::party::remove_party_member(
            world,
            party,
            oid,
            crate::game_loop::party::LeaveType::Disconnected,
        );
    }
    crate::game_loop::items::check_item_restriction(world, oid);
    disable_shots(world, oid);
    if let Some(pkt) = crate::game_loop::helpers::skill_list_packet(world, oid) {
        send_to_player(world, oid, pkt);
    }
}

/// A GM who fights gives up the `//hide` mode.
fn make_visible(world: &mut World, oid: i32) {
    let is_hidden = world
        .objects
        .get_component::<crate::model::components::player::AdminFlags>(&oid)
        .is_some_and(|flags| flags.hidden);
    if is_hidden {
        crate::game_loop::helpers::update_admin_flags(world, oid, |flags| flags.hidden = false);
        crate::game_loop::character::player_info::broadcast_user_info(world, oid);
    }
}

fn stop_servitor(world: &mut World, servitor: i32) {
    crate::game_loop::skills::cast::abort_cast(world, servitor);
    world
        .objects
        .remove_component::<crate::model::components::combat::Intent>(&servitor);
    crate::game_loop::space::position::stop_movement(world, servitor);
}

/// A fighter whose HP reached 0 lies still until the result, which comes within a
/// second. It is no real death: no death window, no penalties, nothing dropped.
pub(crate) fn fighter_falls(world: &mut World, oid: i32) {
    if let Some(vitals) = world
        .objects
        .get_component_mut::<crate::model::components::stats::Vitals>(&oid)
    {
        vitals.dead = true;
        vitals.cur_hp = 0.0;
    }
    stop_fighter(world, oid);
}

fn stop_fighter(world: &mut World, oid: i32) {
    crate::game_loop::skills::cast::abort_cast(world, oid);
    world
        .objects
        .remove_component::<crate::model::components::combat::Intent>(&oid);
    world
        .objects
        .remove_component::<crate::model::components::combat::QueuedAction>(&oid);
    crate::game_loop::space::position::stop_movement(world, oid);
    if let Some(servitor) = crate::game_loop::servitor::servitor_of(world, oid) {
        stop_servitor(world, servitor);
    }
}

/// Damage to the opponent decides a fight that runs out of time. The damage of a
/// fighter's servitor counts as the fighter's own.
pub(crate) fn count_damage(world: &mut World, attacker: i32, victim: i32, damage: f64) {
    if world.olympiad.matches.is_empty() {
        return;
    }
    let attacker = crate::game_loop::combat::pvp::acting_player(world, attacker);
    let Some(m) = world
        .olympiad
        .matches
        .iter_mut()
        .find(|m| m.started && m.has(victim))
    else {
        return;
    };
    if attacker == victim {
        return;
    }
    if attacker == m.player_a {
        m.damage_by_a += damage;
    } else if attacker == m.player_b {
        m.damage_by_b += damage;
    }
}

/// The clan, castle and hero skills a fighter loses for the match.
fn take_match_skills(world: &mut World, oid: i32) {
    let Some((clan_id, is_hero)) = world
        .objects
        .get_component::<Player>(&oid)
        .map(|p| (p.clan_id, p.is_hero))
    else {
        return;
    };
    if clan_id != 0 {
        // This also removes the skills of the castle.
        crate::game_loop::clans::clan_skills::remove_clan_skills_from_member(world, oid);
    }
    if is_hero {
        let hero_skills: Vec<i32> = world
            .data
            .skill_trees
            .hero_skills()
            .iter()
            .map(|&(id, _)| id)
            .collect();
        if let Some(book) = world
            .objects
            .get_component_mut::<crate::model::components::skills::SkillBook>(&oid)
        {
            for id in hero_skills {
                book.0.remove(&id);
            }
        }
    }
}

/// Gives back the skills of the clan, the castle and the hero after the match. This
/// includes the siege skills of a clan leader, which [`take_match_skills`] also removes.
fn give_match_skills_back(world: &mut World, oid: i32) {
    let Some((clan_id, is_hero)) = world
        .objects
        .get_component::<Player>(&oid)
        .map(|p| (p.clan_id, p.is_hero))
    else {
        return;
    };
    if clan_id != 0 {
        crate::game_loop::clans::clan_skills::apply_clan_skills_to_member(world, clan_id, oid);
        crate::game_loop::clans::clan_skills::apply_siege_skills_to_leader(world, clan_id, oid);
    }
    if is_hero {
        let hero_skills: Vec<(i32, i32)> = world.data.skill_trees.hero_skills().to_vec();
        if let Some(book) = world
            .objects
            .get_component_mut::<crate::model::components::skills::SkillBook>(&oid)
        {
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
        send_to_player(
            world,
            oid,
            crate::network::enter_world::ex_auto_soul_shot(item_id, false),
        );
        send_sm_to_player(
            world,
            oid,
            sm_ids::THE_AUTOMATIC_USE_OF_S1_HAS_BEEN_DEACTIVATED,
            &[SmParam::ItemName(item_id)],
        );
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&oid) {
        p.auto_shots.clear();
        for shot in [
            ShotType::Soulshots,
            ShotType::Spiritshots,
            ShotType::BlessedSpiritshots,
        ] {
            p.uncharge_shot(shot);
        }
    }
}

/// All Olympiad Managers announce the match.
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

/// Buff and heal both, then start the fight unless a fighter has left the game.
fn start_fight(world: &mut World, arena: usize) {
    let Some(m) = match_at(world, arena) else {
        return;
    };
    for oid in [m.player_a, m.player_b] {
        apply_buffs(world, oid);
        heal_fully(world, oid);
    }
    let deadline = world.tick + ms_to_ticks(world.cfg.olympiad.battle_ms);
    let now = commons::util::now_millis();
    let someone_left = m.disconnected_a || m.disconnected_b;
    update_match(world, arena, |m| {
        m.started = !someone_left;
        m.start_ms = now;
        m.deadline_tick = deadline;
    });
    if someone_left {
        resolve(world, arena);
        return;
    }
    broadcast_sm(world, &m, true, sm_ids::THE_MATCH_HAS_STARTED_FIGHT, &[]);
    show_hp_bars(world, &m);
    world.scheduler.schedule(
        fire_at(world, BATTLE_POLL_MS),
        ScheduledTask::OlympiadMatchTick { arena },
    );
}

/// Each fighter sees the bars of the opponent, and the spectators those of both.
fn show_hp_bars(world: &mut World, m: &OlympiadMatch) {
    let (bars_a, bars_b) = (
        olympiad_user_info(world, m.player_a, 1),
        olympiad_user_info(world, m.player_b, 2),
    );
    if let Some(pkt) = bars_b.clone() {
        send_to_player(world, m.player_a, pkt);
    }
    if let Some(pkt) = bars_a.clone() {
        send_to_player(world, m.player_b, pkt);
    }
    for spectator in spectators(world, m.arena) {
        for pkt in [bars_a.clone(), bars_b.clone()].into_iter().flatten() {
            send_to_player(world, spectator, pkt);
        }
    }
}

/// Haste and Wind Walk for fighters, a stronger Wind Walk for mages.
fn apply_buffs(world: &mut World, oid: i32) {
    let Some(class_id) = world
        .objects
        .get_component::<Player>(&oid)
        .map(|p| p.class_id)
    else {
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
        world
            .objects
            .get_component::<crate::model::components::space::Position>(&oid),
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

/// Look at a running fight: it ends when one side is down or gone, or when
/// `OlympiadBattle` runs out.
pub(crate) fn handle_match_tick(world: &mut World, arena: usize) {
    let Some(m) = match_at(world, arena) else {
        return;
    };
    let is_decided = m.disconnected_a
        || m.disconnected_b
        || [m.player_a, m.player_b]
            .into_iter()
            .any(|oid| !is_online(world, oid) || is_dead(world, oid));
    if is_decided || world.tick >= m.deadline_tick {
        resolve(world, arena);
        return;
    }
    show_hp_bars(world, &m);
    world.scheduler.schedule(
        fire_at(world, BATTLE_POLL_MS),
        ScheduledTask::OlympiadMatchTick { arena },
    );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Win {
        winner_is_a: bool,
    },
    Draw,
    /// Both fighters have left the game: both lose.
    BothGone,
}

fn outcome_of(world: &World, m: &OlympiadMatch) -> Outcome {
    let is_gone_a = m.disconnected_a || !is_online(world, m.player_a);
    let is_gone_b = m.disconnected_b || !is_online(world, m.player_b);
    if is_gone_a && is_gone_b {
        return Outcome::BothGone;
    }
    let is_down_a = is_gone_a || is_dead(world, m.player_a);
    let is_down_b = is_gone_b || is_dead(world, m.player_b);
    match (is_down_a, is_down_b) {
        (false, true) => Outcome::Win { winner_is_a: true },
        (true, false) => Outcome::Win { winner_is_a: false },
        (true, true) if is_gone_a != is_gone_b => Outcome::Win {
            winner_is_a: is_gone_b,
        },
        (false, false) if m.damage_by_a != m.damage_by_b => Outcome::Win {
            winner_is_a: m.damage_by_a > m.damage_by_b,
        },
        _ => Outcome::Draw,
    }
}

/// Record the result, put both fighters back on their feet, and start the
/// countdown for the trip home.
fn resolve(world: &mut World, arena: usize) {
    let Some(m) = match_at(world, arena) else {
        return;
    };
    let outcome = outcome_of(world, &m);
    update_match(world, arena, |m| m.started = false);
    record_outcome(world, &m, outcome);
    for oid in [m.player_a, m.player_b] {
        if let Some(noble) = world.olympiad.nobles.get_mut(&oid) {
            noble.comp_done += 1;
        }
        if in_match(world, oid) {
            stop_fighter(world, oid);
            revive_and_heal(world, oid);
        }
    }
    let index = step_index(world, Step::BackToTown(40));
    world.scheduler.schedule(
        world.tick,
        ScheduledTask::OlympiadCountdown { arena, step: index },
    );
}

fn revive_and_heal(world: &mut World, oid: i32) {
    if is_dead(world, oid) {
        crate::game_loop::death::do_revive(world, oid);
    }
    heal_fully(world, oid);
}

/// The points, counts, messages, reward and fight log of a result.
fn record_outcome(world: &mut World, m: &OlympiadMatch, outcome: Outcome) {
    let divider = match m.kind {
        CompetitionType::NonClassed => NON_CLASSED_POINT_DIVIDER,
        CompetitionType::Classed => CLASSED_POINT_DIVIDER,
    };
    let max_points = world.cfg.olympiad.max_points;
    let points = |oid: i32| world.olympiad.nobles.get(&oid).map_or(0, |n| n.points);
    let (points_a, points_b) = (points(m.player_a), points(m.player_b));
    let moved_points = (points_a.min(points_b) / divider).min(max_points).max(1);
    let fighters = [(m.player_a, &m.name_a), (m.player_b, &m.name_b)];
    let (outcome_name, winner_side) = match outcome {
        Outcome::BothGone => {
            broadcast_sm(
                world,
                m,
                true,
                sm_ids::THERE_IS_NO_VICTOR_THE_MATCH_ENDS_IN_A_TIE,
                &[],
            );
            for (oid, name) in fighters {
                change_noble(world, oid, |noble| noble.comp_lost += 1);
                take_points(world, m, oid, name, moved_points);
            }
            ("both_gone", 0)
        }
        Outcome::Win { winner_is_a } => {
            let (winner, loser) = if winner_is_a {
                (fighters[0], fighters[1])
            } else {
                (fighters[1], fighters[0])
            };
            broadcast_sm(
                world,
                m,
                true,
                sm_ids::CONGRATULATIONS_S1_YOU_WIN_THE_MATCH,
                &[SmParam::Text(winner.1.clone())],
            );
            change_noble(world, winner.0, |noble| {
                noble.comp_won += 1;
                noble.points += moved_points;
            });
            change_noble(world, loser.0, |noble| noble.comp_lost += 1);
            broadcast_sm(
                world,
                m,
                false,
                sm_ids::S1_HAS_EARNED_S2_POINTS_IN_THE_GRAND_OLYMPIAD_GAMES,
                &[SmParam::Text(winner.1.clone()), SmParam::Int(moved_points)],
            );
            take_points(world, m, loser.0, loser.1, moved_points);
            reward_winner(world, m.kind, winner.0);
            ("win", if winner_is_a { 1 } else { 2 })
        }
        Outcome::Draw => {
            broadcast_sm(
                world,
                m,
                true,
                sm_ids::THERE_IS_NO_VICTOR_THE_MATCH_ENDS_IN_A_TIE,
                &[],
            );
            for ((oid, name), own_points) in fighters.into_iter().zip([points_a, points_b]) {
                change_noble(world, oid, |noble| noble.comp_drawn += 1);
                take_points(world, m, oid, name, (own_points / divider).min(max_points));
            }
            ("draw", 0)
        }
    };
    save_fight(world, m, winner_side);
    commons::audit::record(
        commons::audit::Category::Olympiad,
        serde_json::json!({
            "outcome": outcome_name,
            "player_a": m.name_a,
            "player_a_oid": m.player_a,
            "player_b": m.name_b,
            "player_b_oid": m.player_b,
            "winner_side": winner_side,
            "points": moved_points,
            "classed": m.kind == CompetitionType::Classed,
        }),
    );
}

fn change_noble(world: &mut World, oid: i32, change: impl FnOnce(&mut NobleStats)) {
    if let Some(noble) = world.olympiad.nobles.get_mut(&oid) {
        change(noble);
    }
}

/// A noble never has fewer than 0 points.
fn take_points(world: &mut World, m: &OlympiadMatch, oid: i32, name: &str, points: i32) {
    change_noble(world, oid, |noble| {
        noble.points = (noble.points - points).max(0)
    });
    broadcast_sm(
        world,
        m,
        false,
        sm_ids::S1_HAS_LOST_S2_POINTS_IN_THE_GRAND_OLYMPIAD_GAMES,
        &[SmParam::Text(name.to_string()), SmParam::Int(points)],
    );
}

fn reward_winner(world: &mut World, kind: CompetitionType, winner: i32) {
    let cfg = &world.cfg.olympiad;
    let count = match kind {
        CompetitionType::NonClassed => cfg.nonclassed_reward_count,
        CompetitionType::Classed => cfg.classed_reward_count,
    };
    let item_id = cfg.battle_reward_item;
    if let Some(client_id) = crate::game_loop::helpers::client_for_player(world, winner) {
        crate::game_loop::character::inventory::give_item_with_earned_message(
            world, client_id, winner, item_id, count,
        );
    }
}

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

/// Ends the match: gives both fighters back what they had, sends them back and frees the
/// stadium. If the match was cancelled before the teleport, the fighters are not changed.
fn finish(world: &mut World, arena: usize) {
    let Some(m) = match_at(world, arena) else {
        return;
    };
    for (oid, return_pos) in [(m.player_a, m.return_a), (m.player_b, m.return_b)] {
        world.olympiad.in_competition.remove(&oid);
        if in_match(world, oid) {
            send_home(world, oid, return_pos);
        }
    }
    for spec in spectators(world, arena) {
        send_to_player(world, spec, sp::ex_olympiad_match_end());
    }
    world.olympiad.matches.retain(|x| x.arena != arena);
    save_all(world);
}

fn send_home(world: &mut World, oid: i32, (x, y, z): (i32, i32, i32)) {
    set_enchant_cap(world, oid, None);
    send_to_player(world, oid, sp::ex_olympiad_mode(sp::olympiad_mode::NONE));
    give_match_skills_back(world, oid);
    if let Some(pkt) = crate::game_loop::helpers::skill_list_packet(world, oid) {
        send_to_player(world, oid, pkt);
    }
    strip_buffs(world, oid);
    if let Some(servitor) = crate::game_loop::servitor::servitor_of(world, oid) {
        strip_buffs(world, servitor);
    }
    if let Some(player) = world.objects.get_component_mut::<Player>(&oid) {
        player.charges = 0;
    }
    revive_and_heal(world, oid);
    send_to_player(world, oid, sp::ex_olympiad_match_end());
    crate::game_loop::death::teleport_player(world, oid, x, y, z);
}

/// `stopAllEffectsExceptThoseThatLastThroughDeath`: drop every active buff.
pub(crate) fn strip_buffs(world: &mut World, object_id: i32) {
    crate::game_loop::skills::effects::expire_active_buffs(world, object_id);
}

fn heal_fully(world: &mut World, oid: i32) {
    let mut updates = Vec::new();
    if let Some(v) = world
        .objects
        .get_component_mut::<crate::model::components::stats::Vitals>(&oid)
    {
        v.cur_hp = f64::from(v.max_hp);
        v.cur_mp = f64::from(v.max_mp);
        updates.push((sp::status_update_type::CUR_HP, v.max_hp));
        updates.push((sp::status_update_type::CUR_MP, v.max_mp));
    }
    if let Some(pv) = world
        .objects
        .get_component_mut::<crate::model::components::stats::PlayerVitals>(&oid)
    {
        pv.cur_cp = f64::from(pv.max_cp);
        updates.push((sp::status_update_type::CUR_CP, pv.max_cp));
    }
    if !updates.is_empty() {
        send_to_player(world, oid, sp::status_update(oid, &updates));
    }
}

/// Sends a message to both fighters, and with `to_all` also to the observers.
fn broadcast_sm(world: &mut World, m: &OlympiadMatch, to_all: bool, sm: i16, params: &[SmParam]) {
    let mut to = vec![m.player_a, m.player_b];
    if to_all {
        to.extend(spectators(world, m.arena));
    }
    for oid in to {
        send_sm_to_player(world, oid, sm, params);
    }
}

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
        let pauses: u64 = steps
            .iter()
            .take_while(|(s, _)| *s != Step::Enter)
            .map(|(_, p)| p)
            .sum();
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
            .filter_map(|s| {
                if let Step::StartsIn(n) = s {
                    Some(*n)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(battle, vec![45, 35, 25, 15, 10, 5, 4, 3, 2, 1]);
        let home: Vec<i32> = said
            .iter()
            .filter_map(|s| {
                if let Step::BackToTown(n) = s {
                    Some(*n)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(home, vec![40, 30, 20, 10, 5, 4, 3, 2, 1]);
        let first: Vec<i32> = timeline(120)
            .iter()
            .filter_map(|(s, _)| {
                if let Step::MovedIn(n) = s {
                    Some(*n)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(first, vec![120, 60, 30, 15, 10, 5, 4, 3, 2, 1]);
    }
}
