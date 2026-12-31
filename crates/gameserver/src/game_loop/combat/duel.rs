//! Duels between two players or two parties.
//!
//! Nobody dies in a duel, and karma and PvP counters do not change. Everybody gets their
//! HP, MP and CP back at the end.
//!
//! A party duel is fought in an arena of its own and lasts at most 5 minutes. When a member
//! surrenders, the whole party loses. When a member is knocked out while others of the
//! party still stand, that party wins. When the last member of a party falls, there is no
//! winner and the duel runs until its time is over.

use crate::game_loop::character::player_info;
use crate::game_loop::space::instances;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::{combat, helpers, party};
use crate::model::Player;
use crate::model::components::combat::PvpState;
use crate::model::components::social::{DuelRef, PendingRequest, RequestKind};
use crate::model::components::space::Position;
use crate::model::components::stats::{PlayerVitals, Vitals};
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::scheduler::ScheduledTask;
use crate::world::World;

const DUEL_DURATION_TICKS: u64 = 1200;
const PARTY_DUEL_DURATION_TICKS: u64 = 3000;
/// The arena instances for party duels.
const DUEL_ARENAS: [i32; 4] = [147, 148, 149, 150];
/// Where the two teams of a party duel start in the arena.
const DUEL_SPAWN_A: (i32, i32, i32) = (-89597, -252841, -3320);
const DUEL_SPAWN_B: (i32, i32, i32) = (-86544, -252846, -3320);
/// Seconds before a duel. Party duels teleport at 4, so a duel of two starts there.
const COUNTDOWN_START: i32 = 5;
const COUNTDOWN_STEP_TICKS: u64 = 10;
const DUEL_REQUEST_RANGE: f64 = 2000.0;
/// A duel is cancelled when the two are farther apart than this.
const DUEL_MAX_SEPARATION: f64 = 1600.0;

/// One running duel, stored in `World.duels`.
#[derive(Debug, Clone)]
pub struct Duel {
    pub id: u32,
    pub player_a: i32,
    pub player_b: i32,
    /// Seconds until the fight starts, 0 while it runs.
    pub countdown: i32,
    /// The duel ends without a winner at this tick.
    pub ends_at_tick: u64,
    /// The HP, MP and CP of both players before the duel. They get them back at the end.
    pub snapshot: [(f64, f64, f64); 2],
    /// Whether this is a party duel. The fields below are empty otherwise.
    pub party: bool,
    /// Both teams, the leaders first. They do not change after the countdown has started.
    pub team_a: Vec<i32>,
    pub team_b: Vec<i32>,
    /// HP, MP and CP and the place of every member before the teleport to the arena.
    pub member_snapshot: Vec<(i32, (f64, f64, f64), (i32, i32, i32))>,
    /// The arena of a party duel, 0 before the teleport.
    pub instance_id: i32,
    /// Members who lost their fight. They stay at 1 HP.
    pub defeated: Vec<i32>,
    /// The team that has won: 1, 2, or 0 while it is undecided.
    pub winner_team: u8,
}

impl Duel {
    fn other(&self, oid: i32) -> i32 {
        if oid == self.player_a {
            self.player_b
        } else {
            self.player_a
        }
    }

    fn everyone(&self) -> Vec<i32> {
        if self.party {
            self.team_a.iter().chain(&self.team_b).copied().collect()
        } else {
            vec![self.player_a, self.player_b]
        }
    }

    fn team_of(&self, oid: i32) -> u8 {
        if self.team_a.contains(&oid) {
            1
        } else if self.team_b.contains(&oid) {
            2
        } else {
            0
        }
    }
}

/// How a duel ended.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DuelResult {
    Win {
        winner: i32,
        loser: i32,
    },
    /// The loser gave up.
    Surrender {
        winner: i32,
        loser: i32,
    },
    /// No winner: the time is over, the two are too far apart, or one has left.
    Canceled,
}

/// Whether the player can fight a duel. The error is the message that says why not.
///
/// These cannot: players who are fighting, jailed, dead, below half of their HP or MP, in
/// another duel, in the Olympiad, flagged for PvP, with karma or a cursed weapon, on a side of a siege, with
/// a private shop, mounted, on a boat, fishing, or in a zone without duels.
pub(crate) fn can_duel(world: &World, oid: i32) -> Result<(), i16> {
    use crate::data::zone_data::ZoneKind;
    use crate::game_loop::space::zones::has_zone_flag;
    let player = world.objects.get_component::<Player>(&oid);
    if combat::has_attack_stance(world, oid) || player.is_some_and(|p| p.jailed) {
        return Err(sm_ids::S1_CANNOT_DUEL_BECAUSE_S1_IS_CURRENTLY_ENGAGED_IN_BATTLE);
    }
    let Some(v) = world.objects.get_component::<Vitals>(&oid) else {
        return Err(sm_ids::YOU_ARE_UNABLE_TO_REQUEST_A_DUEL_AT_THIS_TIME);
    };
    if v.dead || v.cur_hp < (v.max_hp as f64 / 2.0) || v.cur_mp < (v.max_mp as f64 / 2.0) {
        return Err(sm_ids::S1_CANNOT_DUEL_BECAUSE_S1_S_HP_OR_MP_IS_BELOW_50_PERCENT);
    }
    if world.objects.has_component::<DuelRef>(&oid) {
        return Err(sm_ids::S1_CANNOT_DUEL_BECAUSE_S1_IS_ALREADY_ENGAGED_IN_A_DUEL);
    }
    if crate::game_loop::olympiad::in_match(world, oid) {
        return Err(sm_ids::S1_CANNOT_DUEL_BECAUSE_S1_IS_PARTICIPATING_IN_THE_OLYMPIAD);
    }
    let is_flagged = world
        .objects
        .get_component::<PvpState>(&oid)
        .is_some_and(|pvp| pvp.flag > 0);
    if is_flagged || player.is_some_and(|p| p.cursed_weapon_equipped_id != 0 || p.karma > 0) {
        return Err(sm_ids::S1_CANNOT_DUEL_BECAUSE_S1_IS_IN_A_CHAOTIC_STATE);
    }
    if player.is_some_and(|p| p.siege_state != 0) {
        return Err(sm_ids::S1_CANNOT_DUEL_BECAUSE_S1_IS_PARTICIPATING_IN_A_SIEGE_WAR);
    }
    if player.is_some_and(|p| p.store_type != 0) {
        return Err(
            sm_ids::S1_CANNOT_DUEL_BECAUSE_S1_IS_CURRENTLY_ENGAGED_IN_A_PRIVATE_STORE_OR_MANUFACTURE,
        );
    }
    if player.is_some_and(|p| p.is_mounted())
        || crate::game_loop::space::boats::is_in_boat(world, oid)
    {
        return Err(sm_ids::S1_CANNOT_DUEL_BECAUSE_S1_IS_CURRENTLY_RIDING_A_BOAT_WYVERN_OR_STRIDER);
    }
    if crate::game_loop::activities::fishing::is_fishing(world, oid) {
        return Err(sm_ids::S1_CANNOT_DUEL_BECAUSE_S1_IS_CURRENTLY_FISHING);
    }
    if [
        ZoneKind::Pvp,
        ZoneKind::Peace,
        ZoneKind::Siege,
        ZoneKind::NoRestart,
    ]
    .into_iter()
    .any(|kind| has_zone_flag(world, oid, kind))
    {
        return Err(sm_ids::S1_CANNOT_MAKE_A_CHALLENGE_TO_A_DUEL_BECAUSE_S1_IS_CURRENTLY_IN_A_DUEL_PROHIBITED_AREA_PEACEFUL_ZONE_SEVEN_SIGNS_ZONE_NEAR_WATER_RESTART_PROHIBITED_AREA);
    }
    Ok(())
}

/// Whether `target` still fights in the duel of `attacker`. False during the countdown and
/// once the duel is decided.
pub(crate) fn is_running_duel_opponent(world: &World, attacker: i32, target: i32) -> bool {
    are_dueling(world, attacker, target)
        && world
            .objects
            .get_component::<DuelRef>(&target)
            .and_then(|duel_ref| world.duels.get(&duel_ref.0))
            .is_some_and(|duel| {
                duel.ends_at_tick > 0 && duel.winner_team == 0 && !duel.defeated.contains(&target)
            })
}

pub(crate) fn is_in_duel(world: &World, oid: i32) -> bool {
    world.objects.has_component::<DuelRef>(&oid)
}

/// Whether these two fight a duel with each other. The loser of a duel does not die, and
/// nobody is flagged.
pub(crate) fn are_dueling(world: &World, a: i32, b: i32) -> bool {
    match (
        world.objects.get_component::<DuelRef>(&a).map(|r| r.0),
        world.objects.get_component::<DuelRef>(&b).map(|r| r.0),
    ) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

/// `RequestDuelStart`: challenges the named player, or the party of that player. The checks
/// and their order are those of aCis.
pub(crate) fn handle_request_duel_start(world: &mut World, client_id: u32, body: &[u8]) {
    let Some((name, party_duel)) = crate::network::client_packets::combat::read_duel_start(body)
    else {
        return;
    };
    let is_party_duel = party_duel == 1;
    let Some(challenger) = world.player_oid(client_id) else {
        return;
    };
    let target = party::find_player_by_name(world, &name).map(|(_, target)| target);
    let answerer = match find_answerer(world, challenger, target, is_party_duel) {
        Ok(answerer) => answerer,
        Err((message_id, params)) => {
            helpers::send_sm_to_player(world, challenger, message_id, &params);
            return;
        }
    };

    party::install_request(
        world,
        challenger,
        answerer,
        RequestKind::Duel { is_party_duel },
        party::REQUEST_TIMEOUT_TICKS,
    );
    let challenger_name = helpers::player_name_or_empty(world, challenger);
    let question = server_packets::ex_duel_ask_start(&challenger_name, i32::from(is_party_duel));
    helpers::send_to_player(world, answerer, question);
    let (told_challenger, told_target) = if is_party_duel {
        (
            sm_ids::S1_S_PARTY_HAS_BEEN_CHALLENGED_TO_A_DUEL,
            sm_ids::S1_S_PARTY_HAS_CHALLENGED_YOUR_PARTY_TO_A_DUEL,
        )
    } else {
        (
            sm_ids::S1_HAS_BEEN_CHALLENGED_TO_A_DUEL,
            sm_ids::S1_HAS_CHALLENGED_YOU_TO_A_DUEL,
        )
    };
    let answerer_name = [name_param(world, answerer)];
    helpers::send_sm_to_player(world, challenger, told_challenger, &answerer_name);
    if let Some(target) = target {
        let challenger_name = [name_param(world, challenger)];
        helpers::send_sm_to_player(world, target, told_target, &challenger_name);
    }
}

fn name_param(world: &World, player_oid: i32) -> SmParam {
    SmParam::PlayerName(helpers::player_name_or_empty(world, player_oid))
}

/// The message that says why a duel is not possible.
type DuelRefusal = (i16, Vec<SmParam>);

/// The player who must answer the challenge: the target, or the leader of the target's
/// party.
fn find_answerer(
    world: &World,
    challenger: i32,
    target: Option<i32>,
    is_party_duel: bool,
) -> Result<i32, DuelRefusal> {
    let refuse = |message_id: i16| Err((message_id, vec![]));
    let Some(target) = target.filter(|&target| target != challenger) else {
        return refuse(sm_ids::THERE_IS_NO_OPPONENT_TO_RECEIVE_YOUR_CHALLENGE_FOR_A_DUEL);
    };
    if can_duel(world, challenger).is_err() {
        return refuse(sm_ids::YOU_ARE_UNABLE_TO_REQUEST_A_DUEL_AT_THIS_TIME);
    }
    if let Err(reason) = can_duel(world, target) {
        return Err((reason, vec![name_param(world, target)]));
    }
    check_duel_distance(world, challenger, target)?;
    if is_party_duel {
        check_duel_parties(world, challenger, target)?;
    }
    let answerer = match party_members_of(world, target).first() {
        Some(&leader) if is_party_duel => leader,
        _ => target,
    };
    let is_busy = |oid: i32| world.objects.has_component::<PendingRequest>(&oid);
    if is_busy(challenger) {
        return refuse(sm_ids::WAITING_FOR_ANOTHER_REPLY);
    }
    if is_busy(answerer) {
        let message_id = sm_ids::S1_IS_BUSY_PLEASE_TRY_AGAIN_LATER;
        return Err((message_id, vec![name_param(world, answerer)]));
    }
    Ok(answerer)
}

/// The error names `target`, who is too far away.
fn check_duel_distance(world: &World, player_oid: i32, target: i32) -> Result<(), DuelRefusal> {
    if distance(world, player_oid, target) <= DUEL_REQUEST_RANGE {
        return Ok(());
    }
    let message_id = sm_ids::S1_CANNOT_RECEIVE_A_DUEL_CHALLENGE_BECAUSE_S1_IS_TOO_FAR_AWAY;
    Err((message_id, vec![name_param(world, target)]))
}

/// The challenger must lead a party, the target must be in another one, and every member of
/// both must be able to fight.
fn check_duel_parties(world: &World, challenger: i32, target: i32) -> Result<(), DuelRefusal> {
    let refuse = |message_id: i16| Err((message_id, vec![]));
    let own_team = party_members_of(world, challenger);
    if own_team.first() != Some(&challenger) || own_team.contains(&target) {
        return refuse(sm_ids::YOU_ARE_UNABLE_TO_REQUEST_A_DUEL_AT_THIS_TIME);
    }
    let other_team = party_members_of(world, target);
    if other_team.is_empty() {
        return refuse(sm_ids::SINCE_THE_PERSON_YOU_CHALLENGED_IS_NOT_CURRENTLY_IN_A_PARTY_THEY_CANNOT_DUEL_AGAINST_YOUR_PARTY);
    }
    let can_all_duel = |team: &[i32]| team.iter().all(|&member| can_duel(world, member).is_ok());
    if !can_all_duel(&own_team) {
        return refuse(sm_ids::YOU_ARE_UNABLE_TO_REQUEST_A_DUEL_AT_THIS_TIME);
    }
    if !can_all_duel(&other_team) {
        return refuse(
            sm_ids::THE_OPPOSING_PARTY_IS_CURRENTLY_UNABLE_TO_ACCEPT_A_CHALLENGE_TO_A_DUEL,
        );
    }
    Ok(())
}

/// `RequestDuelAnswerStart`: accepts or declines the challenge. Everybody must still be able
/// to fight.
pub(crate) fn handle_request_duel_answer(world: &mut World, client_id: u32, body: &[u8]) {
    let Some((party_duel, response)) =
        crate::network::client_packets::combat::read_duel_answer(body)
    else {
        return;
    };
    let Some(responder) = world.player_oid(client_id) else {
        return;
    };
    let is_party_duel = party_duel == 1;
    let kind = RequestKind::Duel { is_party_duel };
    let request = world
        .objects
        .get_component::<PendingRequest>(&responder)
        .copied()
        .filter(|request| request.answerer && request.kind == kind);
    let Some(request) = request else {
        return;
    };
    party::clear_linked_request(world, responder);
    let challenger = request.other;

    if response != 1 {
        let (message_id, params) = if is_party_duel {
            let message_id = sm_ids::THE_OPPOSING_PARTY_HAS_DECLINED_YOUR_CHALLENGE_TO_A_DUEL;
            (message_id, vec![])
        } else {
            let message_id = sm_ids::S1_HAS_DECLINED_YOUR_CHALLENGE_TO_A_DUEL;
            (message_id, vec![name_param(world, responder)])
        };
        helpers::send_sm_to_player(world, challenger, message_id, &params);
        return;
    }
    if let Err((message_id, params)) =
        check_accepted_duel(world, challenger, responder, is_party_duel)
    {
        helpers::send_sm_to_player(world, responder, message_id, &params);
        return;
    }

    let (told_responder, told_challenger) = if is_party_duel {
        (
            sm_ids::YOU_HAVE_ACCEPTED_S1_S_CHALLENGE_TO_A_PARTY_DUEL_THE_DUEL_WILL_BEGIN_IN_A_FEW_MOMENTS,
            sm_ids::S1_HAS_ACCEPTED_YOUR_CHALLENGE_TO_DUEL_AGAINST_THEIR_PARTY_THE_DUEL_WILL_BEGIN_IN_A_FEW_MOMENTS,
        )
    } else {
        (
            sm_ids::YOU_HAVE_ACCEPTED_S1_S_CHALLENGE_TO_A_DUEL_THE_DUEL_WILL_BEGIN_IN_A_FEW_MOMENTS,
            sm_ids::S1_HAS_ACCEPTED_YOUR_CHALLENGE_TO_A_DUEL_THE_DUEL_WILL_BEGIN_IN_A_FEW_MOMENTS,
        )
    };
    let challenger_name = [name_param(world, challenger)];
    helpers::send_sm_to_player(world, responder, told_responder, &challenger_name);
    let responder_name = [name_param(world, responder)];
    helpers::send_sm_to_player(world, challenger, told_challenger, &responder_name);

    let mut fighters = vec![challenger, responder];
    if is_party_duel {
        fighters = party_members_of(world, challenger);
        fighters.extend(party_members_of(world, responder));
    }
    for fighter in fighters {
        party::rooms::leave_party_matching(world, fighter);
    }
    let (team_a, team_b) = if is_party_duel {
        for player_oid in [challenger, responder] {
            if let Some(party_id) = party::command_channel::party_id_of(world, player_oid) {
                party::command_channel::take_party_out_of_channel(world, party_id);
            }
        }
        (
            party_members_of(world, challenger),
            party_members_of(world, responder),
        )
    } else {
        (Vec::new(), Vec::new())
    };
    start_countdown(world, challenger, responder, is_party_duel, team_a, team_b);
}

/// The error is the message for the player who accepted.
fn check_accepted_duel(
    world: &World,
    challenger: i32,
    responder: i32,
    is_party_duel: bool,
) -> Result<(), DuelRefusal> {
    let unable = (
        sm_ids::YOU_ARE_UNABLE_TO_REQUEST_A_DUEL_AT_THIS_TIME,
        vec![],
    );
    if let Err(reason) = can_duel(world, challenger) {
        return Err((reason, vec![name_param(world, challenger)]));
    }
    if can_duel(world, responder).is_err() {
        return Err(unable);
    }
    check_duel_distance(world, responder, challenger)?;
    if !is_party_duel {
        return Ok(());
    }
    check_duel_parties(world, challenger, responder)?;
    // Only the present leader can commit the party.
    if party_members_of(world, responder).first() == Some(&responder) {
        Ok(())
    } else {
        Err(unable)
    }
}

/// The members of the player's party, the leader first. Empty without a party.
fn party_members_of(world: &World, oid: i32) -> Vec<i32> {
    crate::game_loop::party::party_members(world, oid).unwrap_or_default()
}

/// `RequestDuelSurrender`: the player gives up and the opponent wins.
pub(crate) fn handle_request_duel_surrender(world: &mut World, client_id: u32) {
    let Some(oid) = world.player_oid(client_id) else {
        return;
    };
    let Some(duel_id) = world.objects.get_component::<DuelRef>(&oid).map(|r| r.0) else {
        return;
    };
    let Some(duel) = world.duels.get(&duel_id) else {
        return;
    };
    if duel.party {
        // When one member surrenders, the whole team loses.
        let (winner, loser) = match duel.team_of(oid) {
            1 => (duel.player_b, duel.player_a),
            2 => (duel.player_a, duel.player_b),
            _ => return,
        };
        end_duel(world, duel_id, DuelResult::Surrender { winner, loser });
        return;
    }
    let winner = duel.other(oid);
    end_duel(world, duel_id, DuelResult::Surrender { winner, loser: oid });
}

fn start_countdown(
    world: &mut World,
    a: i32,
    b: i32,
    party: bool,
    team_a: Vec<i32>,
    team_b: Vec<i32>,
) {
    let id = world.next_duel_id;
    world.next_duel_id += 1;
    let snap = |oid: i32| {
        let v = world.objects.get_component::<Vitals>(&oid);
        let pv = world.objects.get_component::<PlayerVitals>(&oid);
        (
            v.map_or(0.0, |v| v.cur_hp),
            v.map_or(0.0, |v| v.cur_mp),
            pv.map_or(0.0, |p| p.cur_cp),
        )
    };
    let snapshot = [snap(a), snap(b)];
    let everyone: Vec<i32> = if party {
        team_a.iter().chain(&team_b).copied().collect()
    } else {
        Vec::new()
    };
    world.duels.insert(
        id,
        Duel {
            id,
            player_a: a,
            player_b: b,
            countdown: COUNTDOWN_START,
            ends_at_tick: 0,
            snapshot,
            party,
            team_a,
            team_b,
            member_snapshot: Vec::new(),
            instance_id: 0,
            defeated: Vec::new(),
            winner_team: 0,
        },
    );
    // From the countdown on nobody else can challenge them.
    if party {
        for &oid in &everyone {
            world.objects.add_components(&oid, DuelRef(id));
            helpers::send_sm_to_player(
                world,
                oid,
                sm_ids::IN_A_MOMENT_YOU_WILL_BE_TRANSPORTED_TO_THE_SITE_WHERE_THE_DUEL_WILL_TAKE_PLACE,
                &[],
            );
        }
    } else {
        world.objects.add_components(&a, DuelRef(id));
        world.objects.add_components(&b, DuelRef(id));
    }
    world.scheduler.schedule(
        world.tick + COUNTDOWN_STEP_TICKS,
        ScheduledTask::DuelCountdown { duel_id: id },
    );
}

/// One second of the countdown. At 4 a party duel moves to its arena, and the countdown
/// then waits 20 seconds before it goes on.
pub(crate) fn handle_countdown(world: &mut World, duel_id: u32) {
    let Some(duel) = world.duels.get_mut(&duel_id) else {
        return;
    };
    duel.countdown -= 1;
    let count = duel.countdown;
    let (a, b) = (duel.player_a, duel.player_b);
    let party = duel.party;

    if party && count == 4 {
        teleport_party_duel(world, duel_id);
        world
            .scheduler
            .schedule(world.tick + 200, ScheduledTask::DuelCountdown { duel_id });
        return;
    }
    let members = world
        .duels
        .get(&duel_id)
        .map(|d| d.everyone())
        .unwrap_or_default();
    if count > 0 {
        for oid in members {
            helpers::send_sm_to_player(
                world,
                oid,
                sm_ids::THE_DUEL_WILL_BEGIN_IN_S1_SECOND_S,
                &[SmParam::Long(count as i64)],
            );
        }
        world.scheduler.schedule(
            world.tick + COUNTDOWN_STEP_TICKS,
            ScheduledTask::DuelCountdown { duel_id },
        );
        return;
    }
    for oid in members {
        helpers::send_sm_to_player(world, oid, sm_ids::LET_THE_DUEL_BEGIN, &[]);
    }
    let _ = (a, b);
    start_duel(world, duel_id);
}

/// Moves both parties to an arena and remembers the HP, MP, CP and position of every
/// member.
fn teleport_party_duel(world: &mut World, duel_id: u32) {
    let Some(duel) = world.duels.get(&duel_id) else {
        return;
    };
    let (team_a, team_b) = (duel.team_a.clone(), duel.team_b.clone());
    let template = DUEL_ARENAS[world.roll(DUEL_ARENAS.len() as i32) as usize];
    let instance_id = instances::create_from_template(world, template)
        .unwrap_or_else(|| world.instances.create(0));

    let mut snapshot = Vec::new();
    for &oid in team_a.iter().chain(&team_b) {
        let v = world.objects.get_component::<Vitals>(&oid);
        let pv = world.objects.get_component::<PlayerVitals>(&oid);
        let pos = world
            .objects
            .get_component::<Position>(&oid)
            .map_or((0, 0, 0), |p| (p.x, p.y, p.z));
        snapshot.push((
            oid,
            (
                v.map_or(0.0, |v| v.cur_hp),
                v.map_or(0.0, |v| v.cur_mp),
                pv.map_or(0.0, |p| p.cur_cp),
            ),
            pos,
        ));
    }
    if let Some(d) = world.duels.get_mut(&duel_id) {
        d.member_snapshot = snapshot;
        d.instance_id = instance_id;
    }
    for (team, spawn) in [(team_a, DUEL_SPAWN_A), (team_b, DUEL_SPAWN_B)] {
        for oid in team {
            world.objects.add_components(
                &oid,
                crate::model::components::space::InstanceId(instance_id),
            );
            crate::game_loop::death::teleport_player(world, oid, spawn.0, spawn.1, spawn.2);
        }
    }
}

/// Starts the fight of a duel between two players.
fn start_duel(world: &mut World, duel_id: u32) {
    let Some(duel) = world.duels.get_mut(&duel_id) else {
        return;
    };
    let party = duel.party;
    duel.ends_at_tick = world.tick
        + if party {
            PARTY_DUEL_DURATION_TICKS
        } else {
            DUEL_DURATION_TICKS
        };
    let (a, b) = (duel.player_a, duel.player_b);
    let flag = i32::from(party);
    let (team_a, team_b) = (duel.team_a.clone(), duel.team_b.clone());

    if party {
        // Every member gets the start packets and the HP bars of all opponents.
        for (mine, theirs) in [(&team_a, &team_b), (&team_b, &team_a)] {
            for &oid in mine {
                helpers::send_to_player(world, oid, server_packets::ex_duel_ready(flag));
                helpers::send_to_player(world, oid, server_packets::ex_duel_start(flag));
                for &opponent in theirs {
                    if let Some(pkt) = duel_user_info(world, opponent) {
                        helpers::send_to_player(world, oid, pkt);
                    }
                }
            }
        }
    } else {
        for oid in [a, b] {
            helpers::send_to_player(world, oid, server_packets::ex_duel_ready(flag));
            helpers::send_to_player(world, oid, server_packets::ex_duel_start(flag));
            let opponent = if oid == a { b } else { a };
            if let Some(pkt) = duel_user_info(world, opponent) {
                helpers::send_to_player(world, oid, pkt);
            }
        }
    }
    world
        .scheduler
        .schedule(world.tick + 10, ScheduledTask::DuelTick { duel_id });
}

/// Checks every second whether the duel is over.
pub(crate) fn handle_tick(world: &mut World, duel_id: u32) {
    let Some(duel) = world.duels.get(&duel_id).cloned() else {
        return;
    };
    let (a, b) = (duel.player_a, duel.player_b);

    // Without one of the leaders the duel is cancelled.
    if !world.objects.has_component::<Player>(&a) || !world.objects.has_component::<Player>(&b) {
        end_duel(world, duel_id, DuelResult::Canceled);
        return;
    }
    if duel.party {
        match duel.winner_team {
            1 => {
                end_duel(
                    world,
                    duel_id,
                    DuelResult::Win {
                        winner: a,
                        loser: b,
                    },
                );
                return;
            }
            2 => {
                end_duel(
                    world,
                    duel_id,
                    DuelResult::Win {
                        winner: b,
                        loser: a,
                    },
                );
                return;
            }
            _ => {}
        }
        if world.tick >= duel.ends_at_tick {
            end_duel(world, duel_id, DuelResult::Canceled);
            return;
        }
        // Party duels need no checks for distance or interruption, because they are fought
        // in an arena.
        world
            .scheduler
            .schedule(world.tick + 10, ScheduledTask::DuelTick { duel_id });
        return;
    }
    for (loser, winner) in [(a, b), (b, a)] {
        if world
            .objects
            .get_component::<Vitals>(&loser)
            .is_some_and(|v| v.dead)
        {
            end_duel(world, duel_id, DuelResult::Win { winner, loser });
            return;
        }
    }
    if world.tick >= duel.ends_at_tick {
        end_duel(world, duel_id, DuelResult::Canceled);
        return;
    }
    if distance(world, a, b) > DUEL_MAX_SEPARATION {
        end_duel(world, duel_id, DuelResult::Canceled);
        return;
    }
    world
        .scheduler
        .schedule(world.tick + 10, ScheduledTask::DuelTick { duel_id });
}

/// Ends the attack and the cast of a player and their summon. Otherwise they would go on
/// fighting after the duel.
fn stop_to_fight(world: &mut World, oid: i32) {
    world
        .objects
        .remove_component::<crate::model::components::combat::Intent>(&oid);
    world
        .objects
        .remove_component::<crate::model::components::combat::QueuedAction>(&oid);
    combat::attack::abort_attack(world, oid);
    crate::game_loop::skills::cast::abort_all_skill_casters(world, oid);
    crate::game_loop::space::position::stop_movement(world, oid);
    combat::target::drop_target_notify(world, oid);
    helpers::send_to_player(world, oid, server_packets::action_failed());
    if let Some(summon) = crate::game_loop::servitor::summon_of(world, oid) {
        crate::game_loop::servitor::summon_stop(world, summon);
    }
}

fn losers_bow(world: &World, duel: &Duel, loser: i32) {
    const BOW: i32 = 7;
    let losers = match duel.team_of(loser) {
        1 => duel.team_a.clone(),
        2 => duel.team_b.clone(),
        _ => vec![loser],
    };
    for oid in losers {
        if !helpers::is_dead(world, oid) {
            let bow = server_packets::social_action(oid, BOW);
            crate::game_loop::net::broadcast::broadcast_including_self(world, oid, &bow);
        }
    }
}

fn won_message(world: &World, duel: &Duel, winner: i32) -> Vec<u8> {
    let id = if duel.party {
        sm_ids::S1_S_PARTY_HAS_WON_THE_DUEL
    } else {
        sm_ids::S1_HAS_WON_THE_DUEL
    };
    let name = SmParam::PlayerName(helpers::player_name_or_empty(world, winner));
    server_packets::system_message_with(id, &[name])
}

fn withdrew_message(world: &World, duel: &Duel, winner: i32, loser: i32) -> Vec<u8> {
    let id = if duel.party {
        sm_ids::SINCE_S1_S_PARTY_WITHDREW_FROM_THE_DUEL_S2_S_PARTY_HAS_WON
    } else {
        sm_ids::SINCE_S1_WITHDREW_FROM_THE_DUEL_S2_HAS_WON
    };
    let names =
        [loser, winner].map(|oid| SmParam::PlayerName(helpers::player_name_or_empty(world, oid)));
    server_packets::system_message_with(id, &names)
}

/// Announces the result, ends the duel and gives everybody their HP, MP and CP back.
pub(crate) fn end_duel(world: &mut World, duel_id: u32, result: DuelResult) {
    let Some(duel) = world.duels.remove(&duel_id) else {
        return;
    };
    let (a, b) = (duel.player_a, duel.player_b);
    let snapshot = duel.snapshot;
    let flag = i32::from(duel.party);
    let everyone = duel.everyone();

    for &oid in &everyone {
        stop_to_fight(world, oid);
        world.objects.remove_component::<DuelRef>(&oid);
        helpers::send_to_player(world, oid, server_packets::ex_duel_end(flag));
    }

    let result_messages = match result {
        DuelResult::Win { winner, loser } => {
            losers_bow(world, &duel, loser);
            vec![won_message(world, &duel, winner)]
        }
        DuelResult::Surrender { winner, loser } => {
            losers_bow(world, &duel, loser);
            vec![
                withdrew_message(world, &duel, winner, loser),
                won_message(world, &duel, winner),
            ]
        }
        DuelResult::Canceled => {
            vec![server_packets::system_message_with(
                sm_ids::THE_DUEL_HAS_ENDED_IN_A_TIE,
                &[],
            )]
        }
    };
    for &oid in &everyone {
        for message in &result_messages {
            helpers::send_to_player(world, oid, message.clone());
        }
    }

    // Everybody gets back the HP, MP and CP from before the duel.
    if duel.party {
        // A party duel also takes everyone back and removes the arena.
        for (oid, (hp, mp, cp), (x, y, z)) in duel.member_snapshot {
            restore_condition(world, oid, (hp, mp, cp));
            world
                .objects
                .remove_component::<crate::model::components::space::InstanceId>(&oid);
            crate::game_loop::death::teleport_player(world, oid, x, y, z);
            player_info::broadcast_user_info(world, oid);
        }
        if duel.instance_id != 0 {
            instances::destroy(world, duel.instance_id);
        }
        return;
    }
    for (i, oid) in [a, b].into_iter().enumerate() {
        let (hp, mp, cp) = snapshot[i];
        restore_condition(world, oid, (hp, mp, cp));
        player_info::broadcast_user_info(world, oid);
    }
}

/// Stops a blow that would kill the opponent in a duel. The opponent keeps 1 HP and the
/// duel ends. Returns whether this happened.
pub(crate) fn duel_lethal_guard(
    world: &mut World,
    attacker: i32,
    target: i32,
    damage: f64,
) -> bool {
    // A blow by a summon counts as one by its owner.
    let attacker = crate::game_loop::combat::pvp::acting_player(world, attacker);
    if !are_dueling(world, attacker, target) {
        return false;
    }
    let Some(v) = world.objects.get_component::<Vitals>(&target) else {
        return false;
    };
    if damage < v.cur_hp {
        return false;
    }
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&target) {
        v.cur_hp = 1.0;
    }
    let Some(duel_id) = world.objects.get_component::<DuelRef>(&target).map(|r| r.0) else {
        return true;
    };
    let is_party = world.duels.get(&duel_id).is_some_and(|d| d.party);
    if is_party {
        stop_to_fight(world, target);
        // The other team wins when the last member of the victim's team falls.
        if let Some(d) = world.duels.get_mut(&duel_id) {
            if !d.defeated.contains(&target) {
                d.defeated.push(target);
            }
            let victim_team = d.team_of(target);
            let team_is_defeated = match victim_team {
                1 => d.team_a.iter().all(|m| d.defeated.contains(m)),
                2 => d.team_b.iter().all(|m| d.defeated.contains(m)),
                _ => false,
            };
            if team_is_defeated && d.winner_team == 0 {
                d.winner_team = if victim_team == 1 { 2 } else { 1 };
            }
        }
        return true;
    }
    end_duel(
        world,
        duel_id,
        DuelResult::Win {
            winner: attacker,
            loser: target,
        },
    );
    true
}

fn duel_user_info(world: &World, oid: i32) -> Option<Vec<u8>> {
    let p = world.objects.get_component::<Player>(&oid)?;
    let v = world.objects.get_component::<Vitals>(&oid)?;
    let pv = world.objects.get_component::<PlayerVitals>(&oid)?;
    Some(server_packets::ex_duel_update_user_info(
        &p.name,
        oid,
        p.class_id,
        v.cur_hp as i32,
        v.max_hp,
        v.cur_mp as i32,
        v.max_mp,
        pv.cur_cp as i32,
        pv.max_cp,
        p.level,
    ))
}

fn distance(world: &World, a: i32, b: i32) -> f64 {
    let (Some(pa), Some(pb)) = (maybe_position(world, a), maybe_position(world, b)) else {
        return f64::MAX;
    };
    let (dx, dy) = ((pa.x - pb.x) as f64, (pa.y - pb.y) as f64);
    (dx * dx + dy * dy).sqrt()
}

/// Gives a player back the HP, MP and CP from before the duel, limited to the current
/// maximum.
fn restore_condition(world: &mut World, oid: i32, (hp, mp, cp): (f64, f64, f64)) {
    if let Some(v) = world.objects.get_component_mut::<Vitals>(&oid) {
        v.dead = false;
        v.cur_hp = hp.min(v.max_hp as f64);
        v.cur_mp = mp.min(v.max_mp as f64);
    }
    if let Some(pv) = world.objects.get_component_mut::<PlayerVitals>(&oid) {
        pv.cur_cp = cp.min(pv.max_cp as f64);
    }
}
