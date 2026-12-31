//! Soulshot/spiritshot/fishshot charging, the auto-shot toggle and the
//! shot visual broadcast.

use crate::data::item_data::kinds::ItemHandler;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers::is_dead;
use crate::game_loop::helpers::send_to_client;
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::maybe_position;
use crate::model::inventory::Inventory;
use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;
/// Switches on the automatic use of a shot. The client can send this twice, so the item
/// must not be added again.
pub(crate) fn add_auto_shot(world: &mut World, object_id: i32, item_id: i32) {
    if let Some(p) = world
        .objects
        .get_component_mut::<crate::model::Player>(&object_id)
        && !p.auto_shots.contains(&item_id)
    {
        p.auto_shots.push(item_id);
    }
}

/// Switches off the automatic use of a shot. Returns whether it was on.
pub(crate) fn remove_auto_shot(world: &mut World, object_id: i32, item_id: i32) -> bool {
    world
        .objects
        .get_component_mut::<crate::model::Player>(&object_id)
        .is_some_and(|p| {
            let before = p.auto_shots.len();
            p.auto_shots.retain(|&id| id != item_id);
            p.auto_shots.len() != before
        })
}

/// The shots that are used automatically, copied, because the callers change the list while
/// they go through it.
pub(crate) fn auto_shots(world: &World, object_id: i32) -> Vec<i32> {
    world
        .objects
        .get_component::<crate::model::Player>(&object_id)
        .map(|p| p.auto_shots.clone())
        .unwrap_or_default()
}

/// Charges the weapon with a shot. With `auto` the shot was used automatically, and the
/// player gets no messages about it. Returns whether the weapon was charged.
pub(crate) fn charge_shot(
    world: &mut World,
    object_id: i32,
    shot_item_id: i32,
    handler: ItemHandler,
    auto: bool,
) -> bool {
    use crate::model::{Player, ShotType};

    let physical = handler.is_soulshot();
    let shot_type = match handler {
        ItemHandler::SoulShots => ShotType::Soulshots,
        ItemHandler::SpiritShot => ShotType::Spiritshots,
        ItemHandler::BlessedSpiritShot => ShotType::BlessedSpiritshots,
        _ => return false,
    };
    let client_id = crate::game_loop::helpers::client_for_player(world, object_id);
    let send = |world: &World, msg: i16| {
        if !auto && let Some(cid) = client_id {
            crate::game_loop::helpers::send_sm_bare_to_client(world, cid, msg);
        }
    };

    // Equipped weapon + its per-charge shot count / grade.
    let (weapon_item_id, shot_visual) = {
        let Some(inv) = world.objects.get_component::<Inventory>(&object_id) else {
            return false;
        };
        let weapon = inv.paperdoll_item_id(crate::model::inventory::PaperdollSlot::RHand);
        let visual = world
            .data
            .item_data
            .get(shot_item_id)
            .map(|t| t.item_skills.clone())
            .unwrap_or_default();
        (weapon, visual)
    };
    let shot_count = if physical {
        world.data.item_data.soulshot_count(weapon_item_id)
    } else {
        world.data.item_data.spiritshot_count(weapon_item_id)
    };

    // No weapon, or a weapon that can't take this shot kind.
    if weapon_item_id == 0 || shot_count == 0 {
        send(
            world,
            if physical {
                sm_ids::CANNOT_USE_SOULSHOTS
            } else {
                sm_ids::YOU_MAY_NOT_USE_SPIRITSHOTS
            },
        );
        return false;
    }

    // The shot must have the grade of the weapon.
    let weapon_grade = world
        .data
        .item_data
        .get(weapon_item_id)
        .map(|t| t.crystal_type);
    let shot_grade = world
        .data
        .item_data
        .get(shot_item_id)
        .map(|t| t.crystal_type);
    if weapon_grade != shot_grade {
        send(
            world,
            if physical {
                sm_ids::THE_SOULSHOT_YOU_ARE_ATTEMPTING_TO_USE_DOES_NOT_MATCH_THE_GRADE_OF_YOUR_EQUIPPED_WEAPON
            } else {
                sm_ids::THE_SPIRITSHOT_DOES_NOT_MATCH_THE_WEAPON_S_GRADE
            },
        );
        return false;
    }

    // Already charged.
    if world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.is_charged_shot(shot_type))
    {
        return false;
    }

    // Without enough shots the automatic use is switched off.
    let have = world
        .objects
        .get_component::<Inventory>(&object_id)
        .map(|inv| inv.count_of(shot_item_id))
        .unwrap_or(0);
    if have < shot_count as i64 {
        remove_auto_shot(world, object_id, shot_item_id);
        send(
            world,
            if physical {
                sm_ids::YOU_DO_NOT_HAVE_ENOUGH_SOULSHOTS_FOR_THAT
            } else {
                sm_ids::YOU_DO_NOT_HAVE_ENOUGH_SPIRITSHOTS_FOR_THAT
            },
        );
        return false;
    }
    let changes = world
        .objects
        .get_component_mut::<Inventory>(&object_id)
        .map(|inv| inv.remove_item(shot_item_id, shot_count as i64))
        .unwrap_or_default();

    // Charge, notify, replay the count change, play the visual.
    if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
        p.charge_shot(shot_type);
    }
    if !changes.is_empty() {
        inventory::send_inventory_update(world, object_id, changes);
    }
    send(
        world,
        if physical {
            sm_ids::POWER_OF_THE_SPIRITS_ENABLED
        } else {
            sm_ids::POWER_OF_MANA_ENABLED
        },
    );
    broadcast_shot_visual(world, object_id, &shot_visual);
    true
}

/// `RequestAutoSoulShot`: switches the automatic use of a shot on (`type` 1) or off (0).
pub(crate) fn handle_request_auto_soul_shot(world: &mut World, client_id: u32, ex_body: &[u8]) {
    let mut r = commons::network::PacketReader::new(ex_body);
    let (Some(item_id), Some(kind)) = (r.read_i32(), r.read_i32()) else {
        return;
    };
    if kind != 0 && kind != 1 {
        return;
    }
    let enable = kind == 1;

    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    if is_dead(world, object_id)
        || crate::game_loop::commerce::trade::is_trading(world, object_id)
        || crate::game_loop::helpers::player(world, object_id).is_some_and(|p| p.store_type != 0)
    {
        return;
    }
    let is_refused_in_match = enable
        && crate::game_loop::olympiad::in_match(world, object_id)
        && world
            .data
            .item_data
            .get(item_id)
            .is_some_and(|shot| super::conditions::is_oly_restricted(world, shot));
    if is_refused_in_match {
        send_to_client(
            world,
            client_id,
            server_packets::system_message_with(
                sm_ids::YOU_CANNOT_USE_THAT_ITEM_IN_A_GRAND_OLYMPIAD_GAMES_MATCH,
                &[],
            ),
        );
        return;
    }
    // The item must be in the inventory, and be a player shot we handle.
    let handler = {
        let Some(inv) = world.objects.get_component::<Inventory>(&object_id) else {
            return;
        };
        if inv.count_of(item_id) == 0 {
            return;
        }
        world
            .data
            .item_data
            .get(item_id)
            .map(|t| t.handler)
            .unwrap_or_default()
    };
    if !handler.is_soulshot() && !handler.is_spiritshot() && !handler.is_fishshot() {
        return;
    }

    let send = |world: &World, msg: i16, params: &[SmParam]| {
        send_to_client(
            world,
            client_id,
            server_packets::system_message_with(msg, params),
        );
    };

    // A shot for a pet or servitor needs one of them, but not a certain weapon.
    let is_summon_shot = matches!(
        handler,
        ItemHandler::BeastSoulShot | ItemHandler::BeastSpiritShot
    );
    if enable && is_summon_shot {
        if crate::game_loop::servitor::pet_of(world, object_id).is_none()
            && crate::game_loop::servitor::servitor_of(world, object_id).is_none()
        {
            send(world, sm_ids::YOU_DO_NOT_HAVE_A_SERVITOR_OR_PET_AND_THEREFORE_CANNOT_USE_THE_AUTOMATIC_USE_FUNCTION, &[]);
            return;
        }
        add_auto_shot(world, object_id, item_id);
        send_to_client(
            world,
            client_id,
            crate::network::enter_world::ex_auto_soul_shot(item_id, true),
        );
        send(
            world,
            sm_ids::THE_AUTOMATIC_USE_OF_S1_HAS_BEEN_ACTIVATED,
            &[SmParam::ItemName(item_id)],
        );
        if let Some(summon) = crate::game_loop::servitor::pet_of(world, object_id)
            .or_else(|| crate::game_loop::servitor::servitor_of(world, object_id))
        {
            crate::game_loop::servitor::recharge_shots(world, summon, true);
            crate::game_loop::servitor::recharge_spiritshots(world, summon);
        }
        return;
    }

    // Fishing shots cannot be used automatically.
    if enable && handler.is_fishshot() {
        return;
    }
    if enable {
        // The shot must have the grade of the weapon. Without a weapon it does not work.
        let weapon_item_id = world
            .objects
            .get_component::<Inventory>(&object_id)
            .map(|inv| inv.paperdoll_item_id(crate::model::inventory::PaperdollSlot::RHand))
            .unwrap_or(0);
        let weapon_grade = world
            .data
            .item_data
            .get(weapon_item_id)
            .map(|t| t.crystal_type);
        let shot_grade = world.data.item_data.get(item_id).map(|t| t.crystal_type);
        if weapon_item_id == 0 || weapon_grade != shot_grade {
            send(
                world,
                if handler.is_soulshot() {
                    sm_ids::THE_SOULSHOT_YOU_ARE_ATTEMPTING_TO_USE_DOES_NOT_MATCH_THE_GRADE_OF_YOUR_EQUIPPED_WEAPON
                } else {
                    sm_ids::THE_SPIRITSHOT_DOES_NOT_MATCH_THE_WEAPON_S_GRADE
                },
                &[],
            );
            return;
        }
        // Activate.
        add_auto_shot(world, object_id, item_id);
        send_to_client(
            world,
            client_id,
            crate::network::enter_world::ex_auto_soul_shot(item_id, true),
        );
        send(
            world,
            sm_ids::THE_AUTOMATIC_USE_OF_S1_HAS_BEEN_ACTIVATED,
            &[SmParam::ItemName(item_id)],
        );
        recharge_shots(
            world,
            object_id,
            handler.is_soulshot(),
            handler.is_spiritshot(),
            handler.is_fishshot(),
        );
    } else {
        // Deactivate.
        remove_auto_shot(world, object_id, item_id);
        send_to_client(
            world,
            client_id,
            crate::network::enter_world::ex_auto_soul_shot(item_id, false),
        );
        send(
            world,
            sm_ids::THE_AUTOMATIC_USE_OF_S1_HAS_BEEN_DEACTIVATED,
            &[SmParam::ItemName(item_id)],
        );
    }
}

/// Uses the shots that are set to automatic, before an attack (`physical`), a spell
/// (`magic`) or fishing. A shot that has run out is switched off.
pub(crate) fn recharge_shots(
    world: &mut World,
    object_id: i32,
    physical: bool,
    magic: bool,
    fish: bool,
) {
    for item_id in auto_shots(world, object_id) {
        if world
            .objects
            .get_component::<Inventory>(&object_id)
            .map(|inv| inv.count_of(item_id))
            .unwrap_or(0)
            == 0
        {
            remove_auto_shot(world, object_id, item_id);
            continue;
        }
        let handler = world
            .data
            .item_data
            .get(item_id)
            .map(|t| t.handler)
            .unwrap_or_default();
        if (magic && handler.is_spiritshot()) || (physical && handler.is_soulshot()) {
            charge_shot(world, object_id, item_id, handler, true);
        } else if fish && handler.is_fishshot() {
            charge_fish_shot(world, object_id, item_id);
        }
    }
}

/// Charges the fishing rod with a shot of its grade. Returns whether it was charged.
pub(crate) fn charge_fish_shot(world: &mut World, object_id: i32, shot_item_id: i32) -> bool {
    use crate::data::item_data::kinds::WeaponType;
    use crate::model::{Player, ShotType};
    let rod = world
        .objects
        .get_component::<Inventory>(&object_id)
        .map_or(0, |inv| {
            inv.paperdoll_item_id(crate::model::inventory::PaperdollSlot::RHand)
        });
    if rod == 0 || world.data.item_data.weapon_type(rod) != WeaponType::FishingRod {
        return false;
    }
    let already = world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.is_charged_shot(ShotType::FishSoulshots));
    if already {
        return false;
    }
    let skills = crate::game_loop::skills::item_skills(world, shot_item_id);
    if skills.is_empty() {
        tracing::warn!("FishShots: is missing skills!");
        return false;
    }
    let rod_grade = world.data.item_data.get(rod).map(|t| t.crystal_type);
    let shot_grade = world
        .data
        .item_data
        .get(shot_item_id)
        .map(|t| t.crystal_type);
    if rod_grade != shot_grade {
        crate::game_loop::helpers::send_sm_bare_to_player(
            world,
            object_id,
            sm_ids::THAT_IS_THE_WRONG_GRADE_OF_SOULSHOT_FOR_THAT_FISHING_POLE,
        );
        return false;
    }
    let changes = world
        .objects
        .get_component_mut::<Inventory>(&object_id)
        .map(|inv| inv.remove_item(shot_item_id, 1))
        .unwrap_or_default();
    if changes.is_empty() {
        return false;
    }
    if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
        p.charge_shot(ShotType::FishSoulshots);
    }
    inventory::send_inventory_update(world, object_id, changes);
    broadcast_shot_visual(world, object_id, &skills[..1]);
    true
}

/// Shows the glow of the charged weapon to everyone nearby.
fn broadcast_shot_visual(world: &mut World, object_id: i32, skills: &[(i32, i32)]) {
    let Some((player, pos)) = ({
        let p = world
            .objects
            .get_component::<crate::model::Player>(&object_id)
            .cloned();
        let pos = maybe_position(world, object_id);
        p.zip(pos)
    }) else {
        return;
    };
    for &(skill_id, skill_level) in skills {
        let pkt = server_packets::magic_skill_use(
            &player,
            &pos,
            (object_id, pos.x, pos.y, pos.z),
            skill_id,
            skill_level,
            0,
            0,
        );
        broadcast::broadcast_including_self(world, object_id, &pkt);
    }
}
