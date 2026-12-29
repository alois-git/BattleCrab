//! A siege that was running when the server stopped continues at the next boot
//! with the time it had left, as on the official C4 server. The time during
//! which the server was down does not count.
//!
//! The sides are in `siege_clans`. Everything else is in `running_castle_sieges`,
//! written every 10 seconds and when the castle is captured.

use tracing::{info, warn};

use super::battlefield::{plant_headquarters, spawn_siege_npc};
use super::doors::{
    FULL_HP_PERCENT, close_castle_doors, damage_castle_doors, damaged_castle_doors,
    repair_castle_doors,
};
use super::{arm_battle_end, battlefield_spawns, owner_clan_id_opt, schedule};
use crate::db::DbCommand;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::space::position::maybe_position;
use crate::model::components::player::AdvancedHeadquarter;
use crate::model::components::stats::Vitals;
use crate::model::siege::{
    BattlefieldNpc, SavedBattlefield, SavedHeadquarters, SavedNpcDamage, Siege, SiegeSpawn,
};
use crate::scheduler::ScheduledTask;
use crate::world::World;
use models::entity::running_castle_sieges;

const SAVE_PERIOD_MS: i64 = 10_000;

pub(super) fn save_running_siege(world: &World, castle_id: i32) {
    let Some(siege) = world.sieges.get(&castle_id).filter(|s| s.in_progress) else {
        return;
    };
    let battlefield = SavedBattlefield {
        mercenaries: siege.mercenaries.clone(),
        doors: damaged_castle_doors(world, castle_id),
        npcs: siege
            .battlefield_npcs
            .iter()
            .filter_map(|npc| damage_of(world, npc))
            .collect(),
        headquarters: saved_headquarters(world, siege),
    };
    let battlefield = match serde_json::to_string(&battlefield) {
        Ok(json) => json,
        Err(e) => {
            warn!("The siege of castle {castle_id} cannot be saved: {e}");
            return;
        }
    };
    let captured = world.castle(castle_id).is_some_and(|c| c.first_mid_victory);
    let _ = world.db.send(DbCommand::SaveRunningCastleSiege {
        siege: running_castle_sieges::Model {
            castle_id,
            time_left_ms: siege.time_left_ms(world.tick),
            first_owner_clan_id: siege.first_owner_clan_id,
            captured: captured.into(),
            battlefield,
        },
    });
}

pub(super) fn forget_running_siege(world: &World, castle_id: i32) {
    let _ = world
        .db
        .send(DbCommand::RemoveRunningCastleSiege { castle_id });
}

/// Saves the siege every 10 seconds until its timer changes, which happens when
/// the siege ends.
pub(super) fn arm_periodic_save(world: &mut World, castle_id: i32) {
    let Some(timer_seq) = world.sieges.get(&castle_id).map(|s| s.timer_seq) else {
        return;
    };
    let task = ScheduledTask::SiegeSave {
        castle_id,
        timer_seq,
    };
    crate::game_loop::time::schedule_in_ms(world, SAVE_PERIOD_MS, task);
}

pub(crate) fn handle_scheduled_siege_save(world: &mut World, castle_id: i32, timer_seq: u64) {
    if schedule::is_current_timer(world, castle_id, timer_seq) {
        save_running_siege(world, castle_id);
        arm_periodic_save(world, castle_id);
    }
}

/// `None` for an NPC at full health.
fn damage_of(world: &World, npc: &BattlefieldNpc) -> Option<SavedNpcDamage> {
    let vitals = npc
        .npc_oid
        .and_then(|oid| world.objects.get_component::<Vitals>(&oid))
        .filter(|v| !v.dead);
    let hp = vitals.map_or(0, |v| (v.cur_hp as i32).max(1));
    if vitals.is_some_and(|v| hp >= v.max_hp) {
        return None;
    }
    let SiegeSpawn {
        npc_id, x, y, z, ..
    } = npc.spawn;
    Some(SavedNpcDamage {
        npc_id,
        x,
        y,
        z,
        hp,
    })
}

fn saved_headquarters(world: &World, siege: &Siege) -> Vec<SavedHeadquarters> {
    siege
        .flags
        .iter()
        .filter(|(_, flag_oid)| !is_dead(world, *flag_oid))
        .filter_map(|&(clan_id, flag_oid)| {
            let position = maybe_position(world, flag_oid)?;
            let vitals = world.objects.get_component::<Vitals>(&flag_oid)?;
            Some(SavedHeadquarters {
                clan_id,
                x: position.x,
                y: position.y,
                z: position.z,
                heading: position.heading,
                advanced: world
                    .objects
                    .has_component::<AdvancedHeadquarter>(&flag_oid),
                hp: (vitals.cur_hp as i32).max(1),
            })
        })
        .collect()
}

/// Sets the interrupted sieges aside until the clans are loaded, because the
/// owner of a castle is known from its clan.
pub(crate) fn keep_interrupted_sieges(
    world: &mut World,
    interrupted: Vec<running_castle_sieges::Model>,
) {
    for saved in interrupted {
        let castle_id = saved.castle_id;
        match world.sieges.get_mut(&castle_id) {
            Some(siege) => siege.interrupted = Some(saved),
            None => {
                warn!("A running siege was saved for castle {castle_id}, which does not exist.");
                forget_running_siege(world, castle_id);
            }
        }
    }
}

/// A siege whose saved state cannot be used is given up, and its castle waits
/// for the next siege date.
pub(crate) fn resume_interrupted_sieges(world: &mut World) {
    let interrupted: Vec<running_castle_sieges::Model> = world
        .sieges
        .values_mut()
        .filter_map(|s| s.interrupted.take())
        .collect();
    for saved in interrupted {
        let castle_id = saved.castle_id;
        let time_left_ms = saved.time_left_ms;
        match resume_siege(world, saved) {
            Ok(()) => info!(
                "The siege of castle {castle_id} continues, {} seconds left.",
                time_left_ms / 1000
            ),
            Err(reason) => {
                warn!("The siege of castle {castle_id} cannot continue: {reason}");
                forget_running_siege(world, castle_id);
                schedule::schedule_at_boot(world, castle_id, commons::util::now_millis());
            }
        }
    }
}

fn resume_siege(world: &mut World, saved: running_castle_sieges::Model) -> Result<(), String> {
    let castle_id = saved.castle_id;
    let battlefield: SavedBattlefield = serde_json::from_str(&saved.battlefield)
        .map_err(|e| format!("the saved battlefield is damaged ({e})"))?;
    if !(0..=super::SIEGE_LENGTH_MS).contains(&saved.time_left_ms) {
        return Err(format!("{} ms cannot be left", saved.time_left_ms));
    }
    let captured = saved.captured != 0;
    let owner = owner_clan_id_opt(world, castle_id);
    if captured && owner.is_none() {
        return Err("it was captured, but nobody owns it".into());
    }
    let Some(siege) = world.sieges.get_mut(&castle_id) else {
        return Err("the castle does not exist".into());
    };
    if !captured && !siege.has_attackers() {
        return Err("it has no attackers".into());
    }

    siege.in_progress = true;
    siege.mercenaries = battlefield.mercenaries;
    siege.first_owner_clan_id = saved.first_owner_clan_id;
    if let Some(owner) = owner {
        siege.enlist_owner(owner);
    }
    if let Some(castle) = world.castle_mut(castle_id) {
        castle.first_mid_victory = captured;
    }
    arm_battle_end(world, castle_id, saved.time_left_ms);
    arm_periodic_save(world, castle_id);

    repair_castle_doors(world, castle_id, FULL_HP_PERCENT);
    close_castle_doors(world, castle_id);
    damage_castle_doors(world, castle_id, &battlefield.doors);
    spawn_surviving_npcs(world, castle_id, battlefield.npcs);
    super::traps::turn_on_traps(world, castle_id);
    for headquarters in &battlefield.headquarters {
        restore_headquarters(world, castle_id, headquarters);
    }

    // The offline shops are already in the world.
    crate::game_loop::space::zones::refresh_siege_zone_for_all(world);
    super::update_player_siege_state_flags(world, castle_id, false);
    crate::game_loop::quests::notify_castle_siege_start(world, castle_id);
    Ok(())
}

fn spawn_surviving_npcs(world: &mut World, castle_id: i32, mut damaged: Vec<SavedNpcDamage>) {
    for spawn in battlefield_spawns(world, castle_id) {
        let saved_hp = damaged
            .iter()
            .position(|d| d.is_of(&spawn))
            .map(|index| damaged.swap_remove(index).hp);
        match saved_hp {
            Some(hp) if hp <= 0 => {
                if let Some(siege) = world.sieges.get_mut(&castle_id) {
                    siege.battlefield_npcs.push(BattlefieldNpc {
                        spawn,
                        npc_oid: None,
                    });
                }
            }
            Some(hp) => {
                if let Some(npc_oid) = spawn_siege_npc(world, castle_id, spawn) {
                    set_hp(world, npc_oid, hp);
                }
            }
            None => {
                spawn_siege_npc(world, castle_id, spawn);
            }
        }
    }
}

fn restore_headquarters(world: &mut World, castle_id: i32, saved: &SavedHeadquarters) {
    let still_attacks = world
        .sieges
        .get(&castle_id)
        .is_some_and(|s| s.is_attacker(saved.clan_id));
    if !still_attacks {
        return;
    }
    let place = (saved.x, saved.y, saved.z, saved.heading);
    if let Some(flag_oid) =
        plant_headquarters(world, castle_id, saved.clan_id, place, saved.advanced)
    {
        set_hp(world, flag_oid, saved.hp);
    }
}

fn set_hp(world: &mut World, npc_oid: i32, hp: i32) {
    if let Some(vitals) = world.objects.get_component_mut::<Vitals>(&npc_oid) {
        vitals.cur_hp = f64::from(hp.clamp(1, vitals.max_hp.max(1)));
    }
}
