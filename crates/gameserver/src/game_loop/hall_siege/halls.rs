//! What each conquerable-hall script changes in `ClanHallSiegeEngine`: the
//! registration lead time, the start and end hooks, and who wins. The bosses'
//! own events are the hall scripts in `scripts/conquerable_halls.rs`.

use crate::model::hall_siege::{
    BANDIT_STRONGHOLD, BEAST_FARM, DEVASTATED_CASTLE, FORTRESS_OF_RESISTANCE, FORTRESS_OF_THE_DEAD,
    RAINBOW_SPRINGS,
};
use crate::scheduler::ScheduledTask;
use crate::world::World;

/// Bloody Lord Nurka, the Fortress of Resistance boss.
pub(crate) const BLOODY_LORD_NURKA: i32 = 35375;
/// CT_0 spawns Nurka at the first of its three locations; the random choice
/// between them is commented out.
const NURKA_SPAWN: (i32, i32, i32) = (45109, 112124, -1900);
/// Nurka's `setRespawnDelay(10800)`.
const NURKA_RESPAWN_SECONDS: i64 = 10_800;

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

/// The script's class name, which CT_0 prints in "The registration term for
/// S1 has ended."
pub(crate) fn script_name(hall_id: i32) -> &'static str {
    match hall_id {
        FORTRESS_OF_RESISTANCE => "FortressOfResistance",
        DEVASTATED_CASTLE => "DevastatedCastle",
        FORTRESS_OF_THE_DEAD => "FortressOfTheDead",
        BANDIT_STRONGHOLD => "BanditStronghold",
        BEAST_FARM => "WildBeastReserve",
        RAINBOW_SPRINGS => "RainbowSpringsChateau",
        _ => "",
    }
}

/// CT_0 `getRegistrationLeadTime`.
pub(crate) fn registration_lead_time_ms(hall_id: i32) -> i64 {
    match hall_id {
        DEVASTATED_CASTLE | FORTRESS_OF_THE_DEAD => LONG_LEAD_TIME_MS,
        _ => LEAD_TIME_MS,
    }
}

/// Fortress of Resistance has no attacker list: its siege runs without one.
pub(crate) fn needs_attackers(hall_id: i32) -> bool {
    hall_id != FORTRESS_OF_RESISTANCE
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
        // CT_0 never clears the damage dealt to Nurka, so it adds up from one
        // siege to the next.
        FORTRESS_OF_RESISTANCE => spawn_nurka(world),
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

/// The scripts' `getWinner`: the clan that dealt the boss the most damage.
/// Fortress of Resistance and Fortress of the Dead need more than 0; ties go
/// to the lowest clan id.
pub(crate) fn winner(world: &World, hall_id: i32) -> Option<i32> {
    if super::flag_war::is_flag_war(hall_id) {
        return super::flag_war::winner(world, hall_id);
    }
    if super::rainbow_springs::is_rainbow_springs(hall_id) {
        return super::rainbow_springs::winner(world);
    }
    let siege = world.hall_sieges.get(&hall_id)?;
    let mut best: Option<(i32, i64)> = None;
    for (&clan_id, &damage) in &siege.boss_damage {
        let beats = match best {
            Some((_, top)) => damage > top,
            None => hall_id == DEVASTATED_CASTLE || damage > 0,
        };
        if beats {
            best = Some((clan_id, damage));
        }
    }
    best.map(|(clan_id, _)| clan_id)
}

/// Fortress of Resistance's `onSiegeStarts`: `_nurka.init()`, which spawns
/// another Nurka even if the last one still stands.
fn spawn_nurka(world: &mut World) {
    let (x, y, z) = NURKA_SPAWN;
    let Some(oid) = crate::game_loop::npc::spawn_npc_at(world, BLOODY_LORD_NURKA, x, y, z, 0)
    else {
        return;
    };
    crate::game_loop::npc::introduce_npc(world, oid);
    if let Some(siege) = world.hall_sieges.get_mut(&FORTRESS_OF_RESISTANCE) {
        siege.boss_oids.push(oid);
    }
}

/// A hall boss decayed. Nurka killed in a siege is deleted on the spot
/// (`stopRespawn` + `deleteMe`) and never decays; killed at any other time it
/// comes back after its respawn delay, as CT_0's spawn does.
pub(crate) fn on_boss_decayed(world: &mut World, npc_oid: i32) -> bool {
    let Some(siege) = world.hall_sieges.get_mut(&FORTRESS_OF_RESISTANCE) else {
        return false;
    };
    let Some(at) = siege.boss_oids.iter().position(|&oid| oid == npc_oid) else {
        return false;
    };
    siege.boss_oids.remove(at);
    crate::game_loop::time::schedule_in_ms(
        world,
        NURKA_RESPAWN_SECONDS * 1000,
        ScheduledTask::HallSiegeBossRespawn {
            hall_id: FORTRESS_OF_RESISTANCE,
        },
    );
    true
}

/// A hall boss's respawn timer fired.
pub(crate) fn handle_boss_respawn(world: &mut World, hall_id: i32) {
    if hall_id == FORTRESS_OF_RESISTANCE {
        spawn_nurka(world);
    }
}

/// Nurka died in the siege: `stopRespawn` + `deleteMe`.
pub(crate) fn forget_boss(world: &mut World, hall_id: i32, npc_oid: i32) {
    if let Some(siege) = world.hall_sieges.get_mut(&hall_id) {
        siege.boss_oids.retain(|&oid| oid != npc_oid);
    }
}
