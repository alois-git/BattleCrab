use crate::game_loop::clans::clan_of_or_zero;
use crate::game_loop::helpers;

use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::region_cell_of;
use crate::model::Player;
use crate::model::components::space::Position;
use crate::model::components::stats::BaseStats;
use crate::model::components::stats::PlayerVitals;
use crate::model::components::stats::Vitals;
use crate::network::server_packets;
use crate::world::World;
use bevy_ecs::world::Mut;

/// Why a player who died on the battlefield of a running castle siege may not be
/// resurrected, as the system message to show. `None` means that it is allowed.
///
/// The rules are those of the official C4 server. An attacker needs the headquarters of the
/// clan, a defender needs two standing life control towers, and nobody else is resurrected
/// there. Until the castle is captured for the first time, defenders on the side of Dusk
/// are refused too.
pub(crate) fn siege_resurrection_refusal(
    world: &World,
    player_oid: i32,
    skill_id: i32,
) -> Option<i16> {
    use crate::network::server_packets::sm_ids;
    if skill_id == BATTLEGROUND_RESURRECTION_SKILL_ID
        || !world.objects.has_component::<Player>(&player_oid)
    {
        return None;
    }
    let pos = world.objects.get_component::<Position>(&player_oid)?;
    let castle_id = crate::game_loop::siege::active_siege_castle_at(world, pos.x, pos.y, pos.z)?;
    let siege = world.sieges.get(&castle_id)?;
    let clan_id = clan_of_or_zero(world, player_oid);
    if siege.is_attacker(clan_id) {
        return siege
            .flag_of(clan_id)
            .is_none()
            .then_some(sm_ids::IF_A_BASE_CAMP_DOES_NOT_EXIST_RESURRECTION_IS_NOT_POSSIBLE);
    }
    if !siege.is_defender(clan_id) {
        return Some(sm_ids::IT_IS_NOT_POSSIBLE_TO_RESURRECT_IN_BATTLEFIELDS_WHERE_A_SIEGE_WAR_IS_TAKING_PLACE);
    }
    let captured_during_this_siege = world.castle(castle_id).is_some_and(|c| c.first_mid_victory);
    if !captured_during_this_siege && fights_for_dusk(world, player_oid) {
        return Some(sm_ids::MEMBERS_OF_THE_REVOLUTIONARIES_OF_DUSK_WILL_NOT_BE_RESURRECTED);
    }
    (siege.control_tower_count < CONTROL_TOWERS_NEEDED_TO_RESURRECT)
        .then_some(sm_ids::THE_GUARDIAN_TOWER_HAS_BEEN_DESTROYED_AND_RESURRECTION_IS_NOT_POSSIBLE)
}

/// Whether the player signed up with Dusk in the current Seven Signs cycle. The
/// sides do not count during the 15 minutes before the competition.
fn fights_for_dusk(world: &World, player_oid: i32) -> bool {
    use crate::model::seven_signs::{Cabal, Period};
    world.seven_signs.period != Period::Recruiting
        && world.seven_signs.player_cabal(player_oid) == Cabal::Dusk
}

const CONTROL_TOWERS_NEEDED_TO_RESURRECT: i32 = 2;

/// The HP a resurrection gives when its skill names no share (C4).
const RESURRECTION_HP_PERCENT: i32 = 70;

/// Blessed Scroll of Resurrection (Battleground).
const BATTLEGROUND_RESURRECTION_SKILL_ID: i32 = 2393;

/// Offers a dead player a resurrection. The player decides in a dialog.
///
/// As on C4 a second offer replaces the first one if it gives back at least as much XP. A
/// lower one is refused, and so is an offer for the pet while one for its owner is open, or
/// the other way round.
#[allow(clippy::too_many_arguments)]
pub(crate) fn revive_request(
    world: &mut World,
    reviver_oid: i32,
    target_oid: i32,
    power: i32,
    hp_percent: i32,
    mp_percent: i32,
    cp_percent: i32,
    skill_id: i32,
) {
    use crate::network::server_packets::sm_ids;
    let send_to_reviver = |world: &World, id: i16| {
        helpers::send_sm_bare_to_player(world, reviver_oid, id);
    };
    if let Some(refusal) = siege_resurrection_refusal(world, target_oid, skill_id) {
        send_to_reviver(world, refusal);
        return;
    }
    // For a dead pet the owner is asked.
    let is_pet = world
        .objects
        .has_component::<crate::model::components::summons::PetOf>(&target_oid);
    let corpse_oid = target_oid;
    let target_oid = if is_pet {
        match crate::game_loop::servitor::owner_of(world, corpse_oid) {
            Some(owner) => owner,
            None => return,
        }
    } else {
        target_oid
    };

    let Some(target) = world.objects.get_component::<Player>(&target_oid) else {
        return;
    };
    if world
        .objects
        .get_component::<Vitals>(&corpse_oid)
        .is_none_or(|v| !v.dead)
    {
        return;
    }
    let pending_offer = target.revive_request;
    // The WIT of the reviver raises the restored share.
    let wit_bonus = world
        .objects
        .get_component::<BaseStats>(&reviver_oid)
        .map(|b| {
            world
                .data
                .stat_bonus
                .bonus(crate::model::stats::BaseStat::Wit, b.wit)
        })
        .unwrap_or(1.0);
    let restore_percent =
        crate::model::formulas::land_rate::calc_resurrect_restore_percent(power as f64, wit_bonus);
    if pending_offer.is_some_and(|p| p.is_pet != is_pet || p.restore_percent > restore_percent) {
        helpers::send_sm_bare_to_player(
            world,
            reviver_oid,
            sm_ids::RESURRECTION_HAS_ALREADY_BEEN_PROPOSED,
        );
        return;
    }
    let hp_percent = if hp_percent > 0 {
        hp_percent
    } else {
        RESURRECTION_HP_PERCENT
    };

    let lost = if is_pet {
        // A pet gets back a part of the experience it lost by dying.
        world
            .objects
            .get_component::<crate::model::components::summons::PetOf>(&corpse_oid)
            .map(|p| (p.exp_before_death - p.exp).max(0))
            .unwrap_or(0)
    } else {
        world
            .objects
            .get_component::<Player>(&target_oid)
            .map(|p| p.lost_exp_on_death)
            .unwrap_or(0)
    };
    let restore_exp = ((lost as f64 * restore_percent) / 100.0).round() as i64;

    if let Some(p) = world.objects.get_component_mut::<Player>(&target_oid) {
        p.revive_request = Some(crate::model::ReviveRequest {
            reviver: reviver_oid,
            restore_percent,
            hp_percent,
            mp_percent,
            cp_percent,
            is_pet,
        });
    }
    // The dialog can only show plain text here, so the server writes the message.
    let reviver_name = helpers::player_name_or_empty(world, reviver_oid);
    helpers::send_to_player(
        world,
        target_oid,
        server_packets::confirm_dlg_text(&format!(
            "{reviver_name} is attempting to resurrect you, restoring {restore_exp} XP ({restore_percent:.0}%). Accept?"
        )),
    );
}

/// The player answered the offer of a resurrection. Returns false when the answer belongs
/// to another question.
pub(crate) fn handle_revive_answer(world: &mut World, player_oid: i32, accepted: bool) -> bool {
    let Some(request) = world
        .objects
        .get_component_mut::<Player>(&player_oid)
        .and_then(|p| p.revive_request.take())
    else {
        return false;
    };
    // The pet if the offer was for the pet, otherwise the player.
    let corpse_oid = if request.is_pet {
        match crate::game_loop::servitor::pet_of(world, player_oid) {
            Some(oid) => oid,
            None => return true, // the pet went away while the dialog sat open
        }
    } else {
        player_oid
    };
    if world
        .objects
        .get_component::<Vitals>(&corpse_oid)
        .is_none_or(|v| !v.dead)
    {
        return true;
    }
    if !accepted {
        return true;
    }
    if request.is_pet {
        revive_pet(
            world,
            player_oid,
            corpse_oid,
            request.restore_percent,
            request.hp_percent,
            request.mp_percent,
        );
        return true;
    }
    let crate::model::ReviveRequest {
        restore_percent,
        hp_percent,
        mp_percent,
        cp_percent,
        ..
    } = request;
    do_revive_with(
        world,
        player_oid,
        hp_percent,
        mp_percent,
        cp_percent,
        restore_percent,
    );
    true
}

fn revive_target(
    world: &mut World,
    player_oid: i32,
) -> Option<(Mut<'_, Player>, Mut<'_, Vitals>, Mut<'_, PlayerVitals>)> {
    world
        .objects
        .get_many_mut::<(&mut Player, &mut Vitals, &mut PlayerVitals)>(&player_oid)
}

/// Fills HP, MP and CP up to a percentage of their maximum. A percentage of 0 leaves that
/// value as it is.
fn restore_pools(vitals: &mut Vitals, pvitals: &mut PlayerVitals, hp: f64, mp: f64, cp: f64) {
    if hp > 0.0 {
        vitals.cur_hp = (vitals.max_hp as f64 * hp / 100.0).min(vitals.max_hp as f64);
    }
    if mp > 0.0 {
        vitals.cur_mp = (vitals.max_mp as f64 * mp / 100.0).min(vitals.max_mp as f64);
    }
    if cp > 0.0 {
        pvitals.cur_cp = (pvitals.max_cp as f64 * cp / 100.0).min(pvitals.max_cp as f64);
    }
}

/// Brings a player back to life with the percentages of the resurrection skill and gives
/// back a part of the lost XP.
pub(crate) fn do_revive_with(
    world: &mut World,
    player_oid: i32,
    hp_percent: i32,
    mp_percent: i32,
    cp_percent: i32,
    restore_percent: f64,
) {
    // The exp comes first: a level gained back raises the maximum HP.
    super::progression::restore_lost_exp(world, player_oid, restore_percent);
    do_revive(world, player_oid);
    {
        let Some((_, mut vitals, mut pvitals)) = revive_target(world, player_oid) else {
            return;
        };
        // The percentages of the skill replace those of the settings.
        restore_pools(
            &mut vitals,
            &mut pvitals,
            hp_percent as f64,
            mp_percent as f64,
            cp_percent as f64,
        );
    }
    crate::game_loop::character::player_info::broadcast_user_info(world, player_oid);
}

/// Brings a player back to life with the percentages from the settings, such as
/// `RespawnRestoreHP`.
pub(crate) fn do_revive(world: &mut World, player_oid: i32) {
    {
        let c = &world.cfg.character;
        let (hp, mp, cp) = (
            c.respawn_restore_hp,
            c.respawn_restore_mp,
            c.respawn_restore_cp,
        );
        let Some((mut p, mut vitals, mut pvitals)) = revive_target(world, player_oid) else {
            return;
        };
        vitals.dead = false;
        p.pending_revive = false;
        p.revive_request = None;
        restore_pools(&mut vitals, &mut pvitals, hp, mp, cp);
    }
    super::charm_of_courage::use_up(world, player_oid);
    broadcast::broadcast_including_self(world, player_oid, &server_packets::revive(player_oid));
    crate::game_loop::seven_signs::rift::on_player_revived(world, player_oid);
    crate::game_loop::party::notify_party_vitals(world, player_oid);
    let Some((vitals, pvitals)) = helpers::vitals_pair(world, player_oid) else {
        return;
    };
    broadcast::broadcast_including_self(
        world,
        player_oid,
        &server_packets::status_update(
            player_oid,
            &[
                (
                    server_packets::status_update_type::CUR_HP,
                    vitals.cur_hp as i32,
                ),
                (
                    server_packets::status_update_type::CUR_MP,
                    vitals.cur_mp as i32,
                ),
                (
                    server_packets::status_update_type::CUR_CP,
                    pvitals.cur_cp as i32,
                ),
            ],
        ),
    );
}

/// Brings a pet or servitor back to life. A pet gets a part of its lost XP. Neither has CP.
pub(crate) fn revive_pet(
    world: &mut World,
    owner_oid: i32,
    pet_oid: i32,
    restore_percent: f64,
    hp_percent: i32,
    mp_percent: i32,
) {
    crate::game_loop::servitor::pet_restore_exp(world, pet_oid, restore_percent);

    if let Some(v) = world.objects.get_component_mut::<Vitals>(&pet_oid) {
        v.dead = false;
        v.cur_hp = (v.max_hp as f64 * hp_percent as f64 / 100.0).max(1.0);
        v.cur_mp = v.max_mp as f64 * mp_percent as f64 / 100.0;
    }
    if let Some(region) = region_cell_of(world, pet_oid) {
        broadcast::broadcast_near_region_in(
            world,
            region,
            helpers::instance_of(world, pet_oid),
            &server_packets::revive(pet_oid),
        );
    }
    // The food clock stopped when the pet died; start it again.
    crate::game_loop::servitor::start_feed(world, pet_oid);
    crate::game_loop::servitor::send_pet_info(
        world,
        owner_oid,
        pet_oid,
        crate::game_loop::servitor::PetInfoKind::Default,
    );
    crate::game_loop::servitor::broadcast_summon_info(world, pet_oid, false);
    // Otherwise the pet would be dead again if the owner logs out now.
    crate::game_loop::servitor::sync_pet_row(world, owner_oid);
}
