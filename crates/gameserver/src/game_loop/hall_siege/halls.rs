//! What each conquerable-hall script changes in `ClanHallSiegeEngine`: the
//! registration lead time, the start and end hooks, and who wins. The bosses'
//! own events are the hall scripts in `scripts/conquerable_halls.rs`.

use crate::game_loop::clans::hall_ownership::hall_of_clan;
use crate::model::hall_siege::{
    BANDIT_STRONGHOLD, BEAST_FARM, DEVASTATED_CASTLE, FORTRESS_OF_RESISTANCE, FORTRESS_OF_THE_DEAD,
    RAINBOW_SPRINGS,
};
use crate::world::World;

/// The default `getRegistrationLeadTime`, and Devastated Castle's and
/// Fortress of the Dead's longer one.
const LEAD_TIME_MS: i64 = 3_600_000;
const LONG_LEAD_TIME_MS: i64 = 7_200_000;

/// Fortress of the Dead's siege only starts at night (game hours 0 to 6).
const LAST_NIGHT_HOUR: i32 = 6;
/// Real milliseconds per game hour (10 minutes).
const MILLIS_PER_GAME_HOUR: i64 = 10 * 60_000;

/// The halls whose siege script is ported.
pub(crate) fn has_engine(hall_id: i32) -> bool {
    matches!(
        hall_id,
        FORTRESS_OF_RESISTANCE
            | DEVASTATED_CASTLE
            | FORTRESS_OF_THE_DEAD
            | BANDIT_STRONGHOLD
            | BEAST_FARM
            | RAINBOW_SPRINGS
    )
}

/// How long before the battle the registration closes.
pub(crate) fn registration_lead_time_ms(hall_id: i32) -> i64 {
    match hall_id {
        DEVASTATED_CASTLE | FORTRESS_OF_THE_DEAD => LONG_LEAD_TIME_MS,
        FORTRESS_OF_RESISTANCE => 0,
        _ => LEAD_TIME_MS,
    }
}

/// Fortress of the Dead's `startSiege`: by day the start waits until the next
/// in-game midnight. `game_minutes` is the in-game time of day.
pub(crate) fn start_delay_ms(hall_id: i32, game_minutes: i32) -> Option<i64> {
    if hall_id != FORTRESS_OF_THE_DEAD {
        return None;
    }
    let hour = game_minutes / 60 % 24;
    (hour > LAST_NIGHT_HOUR).then(|| i64::from(24 - hour) * MILLIS_PER_GAME_HOUR)
}

/// The scripts' `onSiegeStarts`.
pub(crate) fn on_siege_starts(world: &mut World, hall_id: i32) {
    match hall_id {
        DEVASTATED_CASTLE => {
            clear_boss_damage(world, hall_id);
            // The castle becomes a battleground: everyone inside is moved out.
            super::banish_foreigners(world, hall_id);
        }
        FORTRESS_OF_THE_DEAD => clear_boss_damage(world, hall_id),
        BANDIT_STRONGHOLD | BEAST_FARM => super::flag_war::on_siege_starts(world, hall_id),
        _ => {}
    }
}

/// The scripts' `onSiegeEnds`. Fortress of Resistance rebuilds its
/// messenger's page with the new date, which the port reads when the page is
/// shown.
pub(crate) fn on_siege_ends(world: &mut World, hall_id: i32) {
    if super::flag_war::is_flag_war(hall_id) {
        super::flag_war::on_siege_ends(world, hall_id);
    }
    if super::rainbow_springs::is_rainbow_springs(hall_id) {
        super::rainbow_springs::on_siege_ends(world);
    }
}

fn clear_boss_damage(world: &mut World, hall_id: i32) {
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.boss_damage.clear();
    }
}

/// The clan that did most damage to the hall's boss, among those that may own the
/// hall. A clan can lose levels or get another hall after its registration.
pub(crate) fn winner(world: &World, hall_id: i32) -> Option<i32> {
    if super::flag_war::is_flag_war(hall_id) {
        return super::flag_war::winner(world, hall_id);
    }
    if super::rainbow_springs::is_rainbow_springs(hall_id) {
        return super::rainbow_springs::winner(world);
    }
    let damage_by_clan = &world.hall_sieges.get(&hall_id)?.boss_damage;
    damage_by_clan
        .iter()
        .filter(|&(&clan_id, _)| may_own_hall(world, clan_id, hall_id))
        .max_by_key(|&(&clan_id, &damage)| (damage, std::cmp::Reverse(clan_id)))
        .map(|(&clan_id, _)| clan_id)
}

fn may_own_hall(world: &World, clan_id: i32, hall_id: i32) -> bool {
    let lowest_level = world.cfg.conquerable_hall_siege.min_clan_level;
    let clan = world.clans.get(&clan_id);
    clan.is_some_and(|c| c.level >= lowest_level)
        && hall_of_clan(world, clan_id).is_none_or(|hall| hall.id == hall_id)
}
