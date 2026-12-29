//! The ownership change when a siege is won: `capture`, the post-siege
//! bookkeeping (blood alliance, hero diary, ticket reset), and the battlefield
//! teleports.

use super::doors::{repair_castle_doors, return_castle_doors_to_normal};
use super::is_siege_defender;
use super::mercenaries;
use super::owner_clan_id_opt;
use super::spawn_siege_npcs;
use super::update_player_siege_state_flags;
use crate::data::castle_zone_data::CastleRespawnPoints;
use crate::data::zone_data::ZoneKind;
use crate::db::DbCommand;
use crate::game_loop::admin::mounts;
use crate::game_loop::clans::{self, clan_of_or_zero};
use crate::game_loop::space::position::{maybe_position, pos_of};
use crate::game_loop::{hall_siege, servitor};
use crate::model::castle::CastleSide;
use crate::model::components::player::Observing;
use crate::model::components::space::{Position, RegionCell};
use crate::model::siege::{SiegeClanType, SiegeSide};
use crate::model::{Player, PlayerData};
use crate::network::server_packets::sm_ids;
use crate::world::{World, region_of};
/// `SiegeManager.getBloodAllianceReward()` — `Siege.ini BloodAllianceReward = 0`
/// on this dist, so holding a castle awards nothing in Interlude Classic. Kept
/// as the single knob: raising it lights up the whole [`increase_blood_alliance`]
/// path without any other change.
pub(crate) const BLOOD_ALLIANCE_REWARD: i32 = 0;

/// Java `Clan.increaseBloodAllianceCount` — the owner held its castle through
/// the siege, so bump (and persist) its blood-alliance count by the reward.
pub(super) fn increase_blood_alliance(world: &mut World, clan_id: i32) {
    let Some(clan) = world.clans.get_mut(&clan_id) else {
        return;
    };
    clan.blood_alliance_count += BLOOD_ALLIANCE_REWARD;
    let count = clan.blood_alliance_count;
    let _ = world
        .db
        .send(DbCommand::UpdateClanBloodAlliance { clan_id, count });
}

/// The nobles of the clans that hold the castle after a capture get an entry in the hero
/// diary.
pub(super) fn record_castle_taken_for_nobles(world: &mut World, castle_id: i32) {
    let defending_clans: Vec<i32> = world
        .sieges
        .get(&castle_id)
        .into_iter()
        .flat_map(|siege| &siege.clans)
        .filter(|c| SiegeSide::Defenders.includes(c.kind))
        .map(|c| c.clan_id)
        .collect();
    let nobles: Vec<i32> = defending_clans
        .into_iter()
        .flat_map(|clan_id| clans::online_members(world, clan_id))
        .filter(|oid| {
            world
                .objects
                .get_component::<Player>(oid)
                .is_some_and(|p| p.is_noble)
        })
        .collect();
    for char_id in nobles {
        crate::game_loop::olympiad::add_diary_entry(
            world,
            char_id,
            crate::game_loop::olympiad::HERO_ACTION_CASTLE_TAKEN,
            castle_id,
        );
    }
}

/// Java `Castle.setOwner` (from the throne-room artifact) + `Siege.midVictory`
/// core: an attacker captures the castle mid-siege. Ownership transfers to
/// `new_clan_id`. The registered clans of the captor's alliance now defend with
/// it, and every other clan attacks.
///
/// Reached in production: the Holy Artifact (type `Artefact`, e.g. Gludio's
/// 35063) is a permanent castle spawn, and an attacking clan's leader who
/// finishes an Imprint cast on it during an active siege lands in
/// [`super::engrave`] → here.
///
/// Castle crests are modelled end to end even though the display is inert on
/// this dist: `Npc.onSpawn`'s tax-zone `setClanId` lives in
/// `spawn_npc_entity` (gated on `ShowCrestWithoutQuest ||
/// castle.show_npc_crest` — `NPC.ini` ships the former `False`, the DB column
/// defaults `'false'`, and `setShowNpcCrest(true)` appears nowhere in the
/// Java tree, so only an operator flipping one of them shows anything),
/// `NpcInfo` carries the CLAN component (`visibility::npc_clan_block`), and
/// every ownership change resets the castle flag to false exactly like
/// `Castle.setOwner`.
/// `Castle.setShowNpcCrest` — flip the flag and persist it when it changes.
pub(crate) fn set_show_npc_crest(world: &mut World, castle_id: i32, show: bool) {
    if let Some(c) = world.castle_mut(castle_id)
        && c.show_npc_crest != show
    {
        c.show_npc_crest = show;
        let _ = world
            .db
            .send(DbCommand::UpdateCastleShowNpcCrest { castle_id, show });
    }
}

/// The clan loses the castle, and everything that only its owner may have.
fn take_castle_from(world: &mut World, castle_id: i32, clan_id: i32) {
    let Some(clan) = world.clans.get_mut(&clan_id) else {
        return;
    };
    clan.castle_id = 0;
    let leader_id = clan.leader_id;
    let _ = world.db.send(DbCommand::UpdateClanCastle {
        clan_id,
        castle_id: 0,
    });
    set_show_npc_crest(world, castle_id, false);
    clans::strip_residential_skills_from_clan(world, clan_id, castle_id);
    super::treasury::remove_circlets_from_clan(world, clan_id, castle_id);
    super::treasury::take_lords_crown(world, clan_id);
    let is_on_wyvern = world
        .objects
        .get_component::<Player>(&leader_id)
        .is_some_and(|lord| lord.mount_type == mounts::WYVERN);
    if is_on_wyvern {
        mounts::dismount(world, leader_id);
    }
    if let Some(clan_info) = clans::pledge_show_info_update_of(world, clan_id) {
        clans::broadcast_to_clan(world, clan_id, &clan_info);
    }
    for member in clans::online_members(world, clan_id) {
        crate::game_loop::items::check_item_restriction(world, member);
    }
}

/// A game master takes the castle away, or its clan is dissolved.
pub(crate) fn leave_castle_without_owner(world: &mut World, castle_id: i32) {
    let Some(clan_id) = owner_clan_id_opt(world, castle_id) else {
        return;
    };
    take_castle_from(world, castle_id, clan_id);
    if let Some(castle) = world.castle_mut(castle_id) {
        castle.side = CastleSide::Neutral;
    }
    let _ = world.db.send(DbCommand::UpdateCastleSide {
        castle_id,
        side: CastleSide::Neutral.as_db().to_string(),
    });
    super::remove_registration(world, castle_id, clan_id);
    mercenaries::clear_castle(world, castle_id);
    super::treasury::remove_upgrades(world, castle_id);
    super::treasury::remove_functions(world, castle_id);
    if world.sieges.get(&castle_id).is_some_and(|s| s.in_progress) {
        replace_battlefield_npcs(world, castle_id);
    }
    super::treasury::reset_finances(world, castle_id);
    crate::game_loop::manor::clear_plans(world, castle_id);
}

/// A dissolved clan leaves its castle and every siege.
pub(crate) fn on_clan_destroyed(world: &mut World, clan_id: i32) {
    let castle_id = world.clans.get(&clan_id).map_or(0, |c| c.castle_id);
    if castle_id != 0 {
        leave_castle_without_owner(world, castle_id);
    }
    let castle_ids: Vec<i32> = world.sieges.keys().copied().collect();
    for castle_id in castle_ids {
        super::remove_registration(world, castle_id, clan_id);
    }
}

pub(crate) fn capture(world: &mut World, castle_id: i32, new_clan_id: i32) {
    if !world.sieges.get(&castle_id).is_some_and(|s| s.in_progress) {
        return;
    }
    let old_owner = owner_clan_id_opt(world, castle_id);
    if let Some(old_owner) = old_owner {
        take_castle_from(world, castle_id, old_owner);
    }
    if let Some(c) = world.clans.get_mut(&new_clan_id) {
        c.castle_id = castle_id;
    }
    let _ = world.db.send(DbCommand::UpdateClanCastle {
        clan_id: new_clan_id,
        castle_id,
    });
    // `Castle.setOwner` → `setShowNpcCrest(false)`: a change of hands always
    // resets the crest display.
    set_show_npc_crest(world, castle_id, false);

    if let Some(clan_info) = clans::pledge_show_info_update_of(world, new_clan_id) {
        clans::broadcast_to_clan(world, new_clan_id, &clan_info);
    }
    crate::game_loop::clans::grant_residential_skills_to_clan(world, new_clan_id, castle_id);

    super::announce(
        world,
        castle_id,
        SiegeSide::Attackers,
        sm_ids::THE_TEMPORARY_ALLIANCE_OF_THE_CASTLE_ATTACKER_TEAM_HAS_BEEN_DISSOLVED,
        &[],
    );
    // Reshuffle the sides, then persist them.
    let captor_allies = allies_of(world, new_clan_id);
    let changed: Vec<(i32, i32)> = match world.sieges.get_mut(&castle_id) {
        Some(siege) => {
            for sc in siege.clans.iter_mut() {
                sc.kind = if captor_allies.contains(&sc.clan_id) {
                    SiegeClanType::Defender
                } else {
                    SiegeClanType::Attacker
                };
            }
            match siege.clans.iter_mut().find(|c| c.clan_id == new_clan_id) {
                Some(sc) => sc.kind = SiegeClanType::Owner,
                None => siege.add_clan(new_clan_id, SiegeClanType::Owner),
            }
            siege
                .clans
                .iter()
                .map(|c| (c.clan_id, c.kind.as_db()))
                .collect()
        }
        None => Vec::new(),
    };
    for (clan_id, kind) in changed {
        let _ = world.db.send(DbCommand::SaveSiegeClan {
            castle_id,
            clan_id,
            kind,
        });
    }

    // `_castle.setFirstMidVictory(true)` — the castle has now been engraved
    // once, which is what finally lets two *attacker* clans fight each other
    // (`isAutoAttackable`'s siege block reads this).
    if let Some(c) = world.castle_mut(castle_id) {
        c.first_mid_victory = true;
    }
    banish_non_defenders(world, castle_id, BanishedAttackers::ToHeadquarters);

    // The captor has no use for a headquarters once the castle is theirs.
    remove_headquarters_of(world, castle_id, new_clan_id);

    super::traps::turn_off_all_traps(world, castle_id);
    super::treasury::remove_upgrades(world, castle_id);
    super::treasury::remove_functions(world, castle_id);
    repair_castle_doors(world, castle_id, CAPTURED_DOOR_HP_PERCENT);
    return_castle_doors_to_normal(world, castle_id);

    replace_battlefield_npcs(world, castle_id);
    unsummon_siege_weapons(world, castle_id);

    // `updatePlayerSiegeStateFlags(false)` — every side just changed, so every
    // member's icon and attackability has to be re-pushed.
    update_player_siege_state_flags(world, castle_id, false);
    super::resume::save_running_siege(world, castle_id);
}

const CAPTURED_DOOR_HP_PERCENT: i32 = 50;

fn unsummon_siege_weapons(world: &mut World, castle_id: i32) {
    let owners: Vec<i32> = world
        .in_game_player_oids()
        .filter(|owner| {
            servitor::servitor_of(world, *owner).is_some_and(|summon| {
                servitor::is_siege_weapon(world, summon)
                    && maybe_position(world, summon)
                        .and_then(|p| world.data.zone_data.siege_castle_at(p.x, p.y, p.z))
                        == Some(castle_id)
            })
        })
        .collect();
    for owner in owners {
        servitor::unsummon_servitor(world, owner);
    }
}

fn allies_of(world: &World, clan_id: i32) -> Vec<i32> {
    let ally_id = world.clans.get(&clan_id).map_or(0, |c| c.ally_id);
    if ally_id == 0 {
        return Vec::new();
    }
    world
        .clans
        .values()
        .filter(|c| c.ally_id == ally_id && c.id != clan_id)
        .map(|c| c.id)
        .collect()
}

fn remove_headquarters_of(world: &mut World, castle_id: i32, clan_id: i32) {
    while let Some(flag_oid) = world
        .sieges
        .get(&castle_id)
        .and_then(|s| s.flag_of(clan_id))
    {
        crate::game_loop::npc::despawn_npc_by_oid(world, flag_oid);
        if let Some(siege) = world.sieges.get_mut(&castle_id) {
            siege.remove_flag(flag_oid);
        }
    }
}

/// Where attackers go whose clan has a headquarters.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum BanishedAttackers {
    ToHeadquarters,
    ToVillage,
}

/// `CCastle::BanNonDefendingPlayers` of the official C4 server: everyone inside
/// the castle's walls who does not defend it is moved out, to a village, or to a chaotic
/// restart point when they have karma. The siege field around the castle is left alone.
pub(super) fn banish_non_defenders(
    world: &mut World,
    castle_id: i32,
    attackers: BanishedAttackers,
) {
    let intruders: Vec<i32> = world
        .in_game_player_oids()
        .filter(|oid| {
            maybe_position(world, *oid)
                .and_then(|p| world.data.zone_data.castle_zone_at(p.x, p.y, p.z))
                == Some(castle_id)
        })
        .filter(|&oid| !is_siege_defender(world, castle_id, oid))
        .filter(|oid| {
            world
                .objects
                .get_component::<Player>(oid)
                .is_some_and(|p| !p.is_gm(&world.data))
        })
        .filter(|oid| !world.objects.has_component::<Observing>(oid))
        .collect();
    for oid in intruders {
        let clan_id = clan_of_or_zero(world, oid);
        let has_karma = world
            .objects
            .get_component::<Player>(&oid)
            .is_some_and(|p| p.karma > 0);
        let destination = if attackers == BanishedAttackers::ToHeadquarters {
            point_near_headquarters(world, castle_id, clan_id)
        } else {
            None
        }
        .or_else(|| village_restart_point(world, castle_id, has_karma));
        match destination {
            Some((x, y, z)) => crate::game_loop::death::teleport_player(world, oid, x, y, z),
            None => crate::game_loop::death::teleport_to_town(world, oid, 0),
        }
    }
}

/// `User::AdjustStartPoint` of the official C4 server: a character who logs in on
/// the field of a running siege appears somewhere else. Game masters are left
/// alone.
///
/// This runs before the client is told where the character stands, so the player
/// sees no teleport.
pub(crate) fn move_off_battlefield_at_login(world: &World, character: &mut PlayerData) {
    if character.player.is_gm(&world.data) {
        return;
    }
    let Position { x, y, z, .. } = character.position;
    let clan_id = character.player.clan_id;
    let has_karma = character.player.karma > 0;
    let destination = if let Some(castle_id) = super::active_siege_castle_at(world, x, y, z) {
        let is_in_peace_zone = world
            .data
            .zone_data
            .zones_at(x, y, z)
            .any(|zone| zone.kind == ZoneKind::Peace);
        if is_in_peace_zone {
            return;
        }
        castle_login_point(world, castle_id, clan_id, has_karma)
    } else if let Some(hall_id) = hall_siege::active_hall_at(world, x, y, z) {
        hall_siege::login_point(world, hall_id, clan_id, has_karma)
    } else {
        return;
    };
    if let Some((x, y, z)) = destination {
        character.position.x = x;
        character.position.y = y;
        character.position.z = world.geo.get_height(x, y, z);
        character.region = RegionCell(region_of(x, y));
    }
}

/// `CCastle::OnStartInBattleField`: a defender appears inside the castle, and an
/// attacker next to their clan's headquarters. Anyone else appears in a village,
/// or at a chaotic restart point when they have karma.
fn castle_login_point(
    world: &World,
    castle_id: i32,
    clan_id: i32,
    has_karma: bool,
) -> Option<(i32, i32, i32)> {
    point_inside_castle(world, castle_id, clan_id)
        .or_else(|| point_near_headquarters(world, castle_id, clan_id))
        .or_else(|| village_restart_point(world, castle_id, has_karma))
}

/// One of the castle's own restart points, for a clan that defends it.
fn point_inside_castle(world: &World, castle_id: i32, clan_id: i32) -> Option<(i32, i32, i32)> {
    if !super::is_defending_clan(world, castle_id, clan_id) {
        return None;
    }
    random_point(
        world,
        &world.data.castle_restart_points.get(&castle_id)?.spawn,
    )
}

fn random_point(world: &World, points: &[(i32, i32, i32)]) -> Option<(i32, i32, i32)> {
    if points.is_empty() {
        return None;
    }
    Some(points[world.roll(points.len() as i32) as usize])
}

fn point_near_headquarters(world: &World, castle_id: i32, clan_id: i32) -> Option<(i32, i32, i32)> {
    let siege = world.sieges.get(&castle_id)?;
    if !siege.is_attacker(clan_id) {
        return None;
    }
    point_near_flag(world, siege.flag_of(clan_id)?)
}

/// A random spot around a clan's headquarters: 50 to 140 units away on x, and 50
/// to 110 on y (`CBattleCamp::GetTeleportPos`).
pub(crate) fn point_near_flag(world: &World, flag_oid: i32) -> Option<(i32, i32, i32)> {
    let (x, y, z) = pos_of(world, flag_oid)?;
    let distance_x = 50 + 10 * world.roll(10);
    let distance_y = 50 + 10 * world.roll(7);
    let to_x = if world.roll(2) == 0 {
        x - distance_x
    } else {
        x + distance_x
    };
    let to_y = if world.roll(2) == 0 {
        y - distance_y
    } else {
        y + distance_y
    };
    Some(world.geo.get_valid_location(x, y, z, to_x, to_y, z))
}

/// One of the villages the castle sends people to, or of the chaotic restart
/// points for a player with karma.
fn village_restart_point(
    world: &World,
    castle_id: i32,
    has_karma: bool,
) -> Option<(i32, i32, i32)> {
    let restart_points = world.data.castle_restart_points.get(&castle_id)?;
    random_village_point(world, restart_points, has_karma)
}

pub(crate) fn random_village_point(
    world: &World,
    restart_points: &CastleRespawnPoints,
    has_karma: bool,
) -> Option<(i32, i32, i32)> {
    let candidates = if has_karma {
        &restart_points.chaotic
    } else {
        &restart_points.other
    };
    random_point(world, candidates)
}

/// The captor gets every life tower back, and the guards of a castle with an
/// owner. The flame towers are gone for the rest of the siege, as on aCis.
fn replace_battlefield_npcs(world: &mut World, castle_id: i32) {
    let Some(siege) = world.sieges.get_mut(&castle_id) else {
        return;
    };
    siege.control_tower_count = 0;
    siege.mercenaries.clear();
    let old_npcs: Vec<i32> = std::mem::take(&mut siege.battlefield_npcs)
        .into_iter()
        .filter_map(|npc| npc.npc_oid)
        .collect();
    siege.spawned_npcs.retain(|oid| !old_npcs.contains(oid));
    for npc_oid in old_npcs {
        crate::game_loop::npc::despawn_npc_by_oid(world, npc_oid);
    }
    let spawns = super::battlefield_spawns(world, castle_id);
    spawn_siege_npcs(world, castle_id, &spawns);
}

#[cfg(test)]
pub(crate) fn spawn_towers_for_test(world: &mut World, castle_id: i32) {
    let towers = world
        .data
        .siege_towers
        .get(&castle_id)
        .cloned()
        .unwrap_or_default();
    spawn_siege_npcs(world, castle_id, &towers);
}
