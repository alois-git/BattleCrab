//! Registration rules: who may register on which side, the caps, and the
//! rule against two sieges at the same time.

use super::SIEGE_LENGTH_MS;
use super::owner_clan_id_opt;
use super::schedule::siege_start_millis;
use crate::db::DbCommand;
use crate::game_loop::time::{MILLIS_PER_DAY, MILLIS_PER_MINUTE};
use crate::model::siege::SiegeClanType;
use crate::network::server_packets::sm_ids;
use crate::world::World;
/// Also the clan level that gives the leader the siege skills.
pub(crate) const SIEGE_CLAN_MIN_LEVEL: i32 = 4;
const ATTACKER_MAX_CLANS: usize = 256;
const DEFENDER_MAX_CLANS: usize = 255;
pub(super) const REGISTRATION_CLOSE_BEFORE_MS: i64 = MILLIS_PER_DAY;

/// The result of a clan trying to register for a siege. Each refusal has its own message
/// for the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterOutcome {
    /// The clan may register (and, from [`register`], now has).
    Approved,
    /// Attacker-only: the clan is allied with the castle owner.
    AllianceWithOwner,
    /// A clan of the same alliance is on the other side.
    AllyOnOtherSide,
    /// Defender-only: the castle is held by an NPC, so there is nothing to defend.
    DefendingNpcCastle,
    /// The registration deadline (24 h before the siege) has passed.
    RegistrationOver,
    SiegeInProgress,
    /// Below the minimum clan level.
    ClanTooLow,
    /// The castle owner is registered on the defence automatically.
    OwnerAutoRegistered,
    /// The clan already owns a castle, so it can't join another siege.
    OwnsAnotherCastle,
    /// Already registered for *this* siege.
    AlreadyRegistered,
    /// Already registered for another siege at about the same time.
    AlreadyInAnotherSiege,
    /// The attacker side is full.
    AttackerSideFull,
    /// The defender side is full.
    DefenderSideFull,
}

/// Registration closes a day before the siege. Without a siege date it stays open.
pub(crate) fn is_registration_over(world: &World, castle_id: i32, now_millis: i64) -> bool {
    let siege_start = siege_start_millis(world, castle_id);
    siege_start != 0 && siege_start - now_millis <= REGISTRATION_CLOSE_BEFORE_MS
}

/// Whether clans may still join or leave the castle's siege.
pub(crate) fn is_registration_open(world: &World, castle_id: i32, now_millis: i64) -> bool {
    !world.sieges.get(&castle_id).is_some_and(|s| s.in_progress)
        && !is_registration_over(world, castle_id, now_millis)
}

/// Whether a clan cannot be in both sieges. It needs 30 minutes between two battles.
pub(crate) fn sieges_overlap(one_start_millis: i64, other_start_millis: i64) -> bool {
    const BREAK_MS: i64 = 30 * MILLIS_PER_MINUTE;
    (one_start_millis - other_start_millis).abs() < SIEGE_LENGTH_MS + BREAK_MS
}

/// Whether the clan takes part in the siege of another castle, or attacks a clan
/// hall, at about the same time.
fn is_in_another_siege(world: &World, castle_id: i32, clan_id: i32) -> bool {
    let siege_start = siege_start_millis(world, castle_id);
    let attacks_hall = world
        .hall_sieges
        .values()
        .any(|hall| hall.is_attacker(clan_id) && sieges_overlap(siege_start, hall.next_siege_ms));
    let is_at_another_castle = world.sieges.values().any(|siege| {
        siege.castle_id != castle_id
            && siege.is_registered(clan_id)
            && sieges_overlap(siege_start, siege_start_millis(world, siege.castle_id))
    });
    attacks_hall || is_at_another_castle
}

/// An alliance cannot fight itself. Clans that asked to defend count as defenders.
fn is_ally_on_other_side(world: &World, castle_id: i32, clan_id: i32, attacker: bool) -> bool {
    let ally_id = world.clans.get(&clan_id).map_or(0, |c| c.ally_id);
    let Some(siege) = world.sieges.get(&castle_id).filter(|_| ally_id != 0) else {
        return false;
    };
    siege.clans.iter().any(|registered| {
        let is_attacker = registered.kind == SiegeClanType::Attacker;
        registered.clan_id != clan_id
            && is_attacker != attacker
            && world
                .clans
                .get(&registered.clan_id)
                .is_some_and(|c| c.ally_id == ally_id)
    })
}

/// Whether the clan may register on this side. The order of the checks decides which
/// message the player sees.
pub(crate) fn check_can_register(
    world: &World,
    castle_id: i32,
    clan_id: i32,
    attacker: bool,
    now_millis: i64,
) -> RegisterOutcome {
    let owner = owner_clan_id_opt(world, castle_id);

    if attacker {
        // Allied with the owner? A castle owner's allies can't besiege it.
        if let Some(owner_id) = owner {
            let owner_ally = world.clans.get(&owner_id).map(|c| c.ally_id).unwrap_or(0);
            let my_ally = world.clans.get(&clan_id).map(|c| c.ally_id).unwrap_or(0);
            if owner_ally != 0 && my_ally == owner_ally {
                return RegisterOutcome::AllianceWithOwner;
            }
        }
    } else if owner.is_none() {
        // Nothing to defend on an NPC-held castle.
        return RegisterOutcome::DefendingNpcCastle;
    }
    if is_ally_on_other_side(world, castle_id, clan_id, attacker) {
        return RegisterOutcome::AllyOnOtherSide;
    }

    // The common ladder.
    if is_registration_over(world, castle_id, now_millis) {
        return RegisterOutcome::RegistrationOver;
    }
    if world.sieges.get(&castle_id).is_some_and(|s| s.in_progress) {
        return RegisterOutcome::SiegeInProgress;
    }
    if world
        .clans
        .get(&clan_id)
        .is_none_or(|c| c.level < SIEGE_CLAN_MIN_LEVEL)
    {
        return RegisterOutcome::ClanTooLow;
    }
    if owner == Some(clan_id) {
        return RegisterOutcome::OwnerAutoRegistered;
    }
    if world.clans.get(&clan_id).is_some_and(|c| c.castle_id > 0) {
        return RegisterOutcome::OwnsAnotherCastle;
    }
    if world
        .sieges
        .get(&castle_id)
        .is_some_and(|s| s.is_registered(clan_id))
    {
        return RegisterOutcome::AlreadyRegistered;
    }
    if is_in_another_siege(world, castle_id, clan_id) {
        return RegisterOutcome::AlreadyInAnotherSiege;
    }

    let (attackers, defenders) = side_counts(world, castle_id);
    if attacker {
        if attackers >= ATTACKER_MAX_CLANS {
            return RegisterOutcome::AttackerSideFull;
        }
    } else if defenders >= DEFENDER_MAX_CLANS {
        return RegisterOutcome::DefenderSideFull;
    }

    RegisterOutcome::Approved
}

/// `(attacker count, defender+pending count)` for the side-limit checks.
fn side_counts(world: &World, castle_id: i32) -> (usize, usize) {
    let Some(siege) = world.sieges.get(&castle_id) else {
        return (0, 0);
    };
    let attackers = siege
        .clans
        .iter()
        .filter(|c| c.kind == SiegeClanType::Attacker)
        .count();
    let defenders = siege
        .clans
        .iter()
        .filter(|c| {
            matches!(
                c.kind,
                SiegeClanType::Defender | SiegeClanType::DefenderPending
            )
        })
        .count();
    (attackers, defenders)
}

/// Registers a clan if [`check_can_register`] allows it. A defender then waits for the
/// owner's approval.
pub(crate) fn register(
    world: &mut World,
    castle_id: i32,
    clan_id: i32,
    attacker: bool,
    now_millis: i64,
) -> RegisterOutcome {
    let outcome = check_can_register(world, castle_id, clan_id, attacker, now_millis);
    if outcome != RegisterOutcome::Approved {
        return outcome;
    }
    enlist(world, castle_id, clan_id, attacker);
    RegisterOutcome::Approved
}

/// A game master registers a clan. Its level, its alliance and the deadline do not matter.
pub(crate) fn register_by_game_master(
    world: &mut World,
    castle_id: i32,
    clan_id: i32,
    attacker: bool,
) -> RegisterOutcome {
    if !attacker && owner_clan_id_opt(world, castle_id).is_none() {
        return RegisterOutcome::DefendingNpcCastle;
    }
    if world.clans.get(&clan_id).is_some_and(|c| c.castle_id > 0) {
        return RegisterOutcome::OwnsAnotherCastle;
    }
    if world
        .sieges
        .get(&castle_id)
        .is_some_and(|s| s.is_registered(clan_id))
    {
        return RegisterOutcome::AlreadyRegistered;
    }
    enlist(world, castle_id, clan_id, attacker);
    RegisterOutcome::Approved
}

fn enlist(world: &mut World, castle_id: i32, clan_id: i32, attacker: bool) {
    let kind = if attacker {
        SiegeClanType::Attacker
    } else {
        SiegeClanType::DefenderPending
    };
    if let Some(siege) = world.sieges.get_mut(&castle_id) {
        siege.add_clan(clan_id, kind);
    }
    let _ = world.db.send(DbCommand::SaveSiegeClan {
        castle_id,
        clan_id,
        kind: kind.as_db(),
    });
}

/// Returns how many clans waited.
pub(crate) fn approve_all_defenders(world: &mut World, castle_id: i32) -> usize {
    let waiting: Vec<i32> = world
        .sieges
        .get(&castle_id)
        .into_iter()
        .flat_map(|siege| &siege.clans)
        .filter(|c| c.kind == SiegeClanType::DefenderPending)
        .map(|c| c.clan_id)
        .collect();
    for clan_id in &waiting {
        approve_defender(world, castle_id, *clan_id);
    }
    waiting.len()
}

/// The owner approves a waiting defender. Returns whether that clan was waiting.
pub(crate) fn approve_defender(world: &mut World, castle_id: i32, clan_id: i32) -> bool {
    let promoted = world.sieges.get_mut(&castle_id).is_some_and(|siege| {
        siege
            .clans
            .iter_mut()
            .find(|c| c.clan_id == clan_id && c.kind == SiegeClanType::DefenderPending)
            .map(|c| c.kind = SiegeClanType::Defender)
            .is_some()
    });
    if promoted {
        let _ = world.db.send(DbCommand::SaveSiegeClan {
            castle_id,
            clan_id,
            kind: SiegeClanType::Defender.as_db(),
        });
    }
    promoted
}

/// A clan asks to leave the siege. Refused, with the system message to show,
/// for the clan that owns a castle and once the registration has closed.
pub(crate) fn cancel_registration(
    world: &mut World,
    castle_id: i32,
    clan_id: i32,
    now_millis: i64,
) -> Result<(), i16> {
    match world.clans.get(&clan_id).map_or(0, |c| c.castle_id) {
        0 => {}
        owned if owned == castle_id => return Err(
            sm_ids::THE_CLAN_THAT_OWNS_THE_CASTLE_IS_AUTOMATICALLY_REGISTERED_ON_THE_DEFENDING_SIDE,
        ),
        _ => return Err(sm_ids::A_CLAN_THAT_OWNS_A_CASTLE_CANNOT_PARTICIPATE_IN_ANOTHER_SIEGE),
    }
    if !is_registration_open(world, castle_id, now_millis) {
        return Err(sm_ids::THIS_IS_NOT_THE_TIME_FOR_SIEGE_REGISTRATION_AND_SO_REGISTRATION_AND_CANCELLATION_CANNOT_BE_DONE);
    }
    if !remove_registration(world, castle_id, clan_id) {
        return Err(sm_ids::YOU_ARE_NOT_YET_REGISTERED_FOR_THE_CASTLE_SIEGE);
    }
    Ok(())
}

/// Removes a clan's registration, even during the siege. Returns whether it was registered.
pub(crate) fn remove_registration(world: &mut World, castle_id: i32, clan_id: i32) -> bool {
    if clan_id <= 0 {
        return false;
    }
    let removed = world
        .sieges
        .get_mut(&castle_id)
        .is_some_and(|s| s.remove_clan(clan_id));
    if removed {
        let _ = world
            .db
            .send(DbCommand::RemoveSiegeClan { castle_id, clan_id });
    }
    removed
}
