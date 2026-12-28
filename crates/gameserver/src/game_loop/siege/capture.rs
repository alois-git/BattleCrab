//! The ownership change when a siege is won: `capture`, the post-siege
//! bookkeeping (blood alliance, hero diary, ticket reset), and the battlefield
//! teleports.

use super::is_siege_defender;
use super::mercenaries;
use super::owner_clan_id_opt;
use super::spawn_castle_doors;
use super::spawn_siege_npcs;
use super::update_player_siege_state_flags;
use crate::data::castle_zone_data::CastleRespawnPoints;
use crate::data::zone_data::ZoneKind;
use crate::db::DbCommand;
use crate::game_loop::clans::clan_of_or_zero;
use crate::game_loop::hall_siege;
use crate::game_loop::npc::npc_template;
use crate::game_loop::space::position::{maybe_position, pos_of};
use crate::model::components::space::{Position, RegionCell};
use crate::model::{Player, PlayerData};
use crate::model::siege::SiegeClanType;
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

/// Java `Castle.setTicketBuyCount(0)` + `SiegeGuardManager.deleteTickets` — the
/// castle changed hands, so the former owner's mercenary postings and the
/// counter behind them both go. A no-op (and no DB write) when the count was
/// already 0.
pub(super) fn reset_castle_ticket_count(world: &mut World, castle_id: i32) {
    // The postings themselves are cleared regardless of the counter: a castle
    // restored from the DB has mercenaries but no live buy count.
    mercenaries::clear_castle(world, castle_id);
    let Some(castle) = world.castle_mut(castle_id) else {
        return;
    };
    if castle.ticket_buy_count == 0 {
        return;
    }
    castle.ticket_buy_count = 0;
    let _ = world.db.send(DbCommand::UpdateCastleTicketCount {
        castle_id,
        count: 0,
    });
}

/// Java `endSiege`'s `Hero.setCastleTaken` loop: every online **noble** member
/// of the capturing clan gets a `heroes_diary` "castle taken" entry (the
/// hero-eligibility record). A player's object id is their character id, so it
/// keys the diary row directly.
pub(super) fn record_castle_taken_for_nobles(world: &mut World, clan_id: i32, castle_id: i32) {
    let nobles: Vec<i32> = crate::game_loop::clans::online_members(world, clan_id)
        .into_iter()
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

pub(crate) fn capture(world: &mut World, castle_id: i32, new_clan_id: i32) {
    if !world.sieges.get(&castle_id).is_some_and(|s| s.in_progress) {
        return;
    }
    let old_owner = owner_clan_id_opt(world, castle_id);
    // Transfer ownership: the old owner loses `hasCastle`, the captor gains it.
    if let Some(old) = old_owner {
        if let Some(c) = world.clans.get_mut(&old) {
            c.castle_id = 0;
        }
        let _ = world.db.send(DbCommand::UpdateClanCastle {
            clan_id: old,
            castle_id: 0,
        });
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

    // Java `Castle.setOwner`: strip the castle's residential skills from the
    // former owner's online members, and grant them to the captor's.
    if let Some(old) = old_owner {
        crate::game_loop::clans::strip_residential_skills_from_clan(world, old, castle_id);
        // …and take back this castle's circlet (`RemoveCastleCirclets`, True
        // on this dist). Java runs it once, guarded by `_formerOwner == null`,
        // so a second mid-siege flip does not strip the *new* former owner
        // twice — here `capture` is the only caller, so once per flip.
        super::treasury::remove_circlets_from_clan(world, old, castle_id);
    }
    crate::game_loop::clans::grant_residential_skills_to_clan(world, new_clan_id, castle_id);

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
    expel_non_defenders(world, castle_id);

    // The captor has no use for a headquarters once the castle is theirs.
    remove_headquarters_of(world, castle_id, new_clan_id);

    super::treasury::remove_upgrades(world, castle_id);
    // `_castle.restoreDoors(true)` — the captor's gates come back at 50% HP.
    spawn_castle_doors(world, castle_id, true);

    // `removeTowers()` then `spawnControlTower()`/`spawnFlameTower()` with
    // `_controlTowerCount = 0` in between — "each new siege midvictory CT are
    // completely respawned". The count reset matters: without it the respawn
    // would add to a stale count, and destroying the towers would no longer stop
    // the resurrection of the defenders.
    respawn_siege_towers(world, castle_id);

    // `updatePlayerSiegeStateFlags(false)` — every side just changed, so every
    // member's icon and attackability has to be re-pushed.
    update_player_siege_state_flags(world, castle_id, false);
    super::resume::save_running_siege(world, castle_id);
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

/// `CCastle::BanNonDefendingPlayers` of the official C4 server: everyone inside
/// the castle's walls who does not defend it is moved out. An attacker goes next
/// to their clan's headquarters. Anyone else goes to a village, or to a chaotic
/// restart point when they have karma. The siege field around the castle is left
/// alone.
fn expel_non_defenders(world: &mut World, castle_id: i32) {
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
        .collect();
    for oid in intruders {
        let clan_id = clan_of_or_zero(world, oid);
        let has_karma = world
            .objects
            .get_component::<Player>(&oid)
            .is_some_and(|p| p.karma > 0);
        let destination = point_near_headquarters(world, castle_id, clan_id)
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
    random_point(world, &world.data.castle_restart_points.get(&castle_id)?.spawn)
}

fn random_point(world: &World, points: &[(i32, i32, i32)]) -> Option<(i32, i32, i32)> {
    if points.is_empty() {
        return None;
    }
    Some(points[world.roll(points.len() as i32) as usize])
}

fn point_near_headquarters(
    world: &World,
    castle_id: i32,
    clan_id: i32,
) -> Option<(i32, i32, i32)> {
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

/// `removeTowers()` + `spawnControlTower()` / `spawnFlameTower()`: tear down the
/// castle's control and flame towers and put a fresh set up for the new owner.
///
/// Only the *towers* are recycled — the stationed siege guards are left alone,
/// matching Java (`midVictory` never touches `spawnSiegeGuard`).
fn respawn_siege_towers(world: &mut World, castle_id: i32) {
    let towers: Vec<i32> = world
        .sieges
        .get(&castle_id)
        .map(|s| {
            s.spawned_npcs
                .iter()
                .copied()
                .filter(|&oid| is_siege_tower(world, oid))
                .collect()
        })
        .unwrap_or_default();
    for oid in towers {
        crate::game_loop::npc::despawn_npc_by_oid(world, oid);
        if let Some(siege) = world.sieges.get_mut(&castle_id) {
            siege.spawned_npcs.retain(|&o| o != oid);
        }
    }
    if let Some(siege) = world.sieges.get_mut(&castle_id) {
        siege.control_tower_count = 0;
        siege
            .battlefield_npcs
            .retain(|npc| !is_siege_tower_id(&world.data, npc.spawn.npc_id));
    }
    let spawns = world
        .data
        .siege_towers
        .get(&castle_id)
        .cloned()
        .unwrap_or_default();
    spawn_siege_npcs(world, castle_id, &spawns);
}

/// Send each player home to their own race's town respawn — Java
/// `Siege.teleportPlayer(…, TeleportWhereType.TOWN)`, used both when a side is
/// unregistered mid-siege and when the zone is cleared at the end.
///
/// Anyone who has left the world in the meantime is skipped, and a race with
/// no respawn entry falls back to Human as the port does elsewhere.
pub(super) fn teleport_all_to_town(world: &mut World, targets: Vec<i32>) {
    for oid in targets {
        crate::game_loop::death::teleport_to_town(world, oid, 0);
    }
}

/// A control or flame tower, by template type.
fn is_siege_tower(world: &World, npc_oid: i32) -> bool {
    npc_template(world, npc_oid).is_some_and(|t| is_siege_tower_id(&world.data, t.id))
}

fn is_siege_tower_id(data: &crate::data::GameData, npc_id: i32) -> bool {
    data.npc_data
        .get(npc_id)
        .is_some_and(|t| matches!(t.type_name.as_str(), "ControlTower" | "FlameTower"))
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
