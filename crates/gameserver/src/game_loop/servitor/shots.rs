//! Summon shots: Beast Soulshot/Spiritshot charging and spending.

use super::npc_template_id;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers::{send_sm_bare_to_player, send_sm_to_player, send_to_player};
use crate::game_loop::net::broadcast;
use crate::model::components::combat::ChargedShots;
use crate::model::inventory::Inventory;
use crate::network::server_packets::{self, sm_ids};
use crate::world::World;

/// Blessed Beast Spiritshot (CT_0 `BeastSpiritShot` also names it by id).
const BLESSED_BEAST_SPIRITSHOT: i32 = 6647;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SummonShot {
    Soulshot,
    Spiritshot,
    BlessedSpiritshot,
}

impl SummonShot {
    fn of_item(world: &World, item_id: i32) -> Option<Self> {
        use crate::data::item_data::kinds::ActionType;
        match world.data.item_data.get(item_id)?.default_action {
            ActionType::SummonSoulshot => Some(SummonShot::Soulshot),
            ActionType::SummonSpiritshot if item_id == BLESSED_BEAST_SPIRITSHOT => {
                Some(SummonShot::BlessedSpiritshot)
            }
            ActionType::SummonSpiritshot => Some(SummonShot::Spiritshot),
            _ => None,
        }
    }

    /// The pet level row's cost of one hit or one cast.
    fn per_hit(self, level: &crate::data::pet_data::PetLevel) -> i32 {
        match self {
            SummonShot::Soulshot => level.soulshot_count,
            SummonShot::Spiritshot | SummonShot::BlessedSpiritshot => level.spiritshot_count,
        }
    }

    fn charge(self, shots: &mut ChargedShots) -> &mut bool {
        match self {
            SummonShot::Soulshot => &mut shots.soulshot,
            SummonShot::Spiritshot => &mut shots.spiritshot,
            SummonShot::BlessedSpiritshot => &mut shots.blessed_spiritshot,
        }
    }

    fn not_enough_message(self) -> i16 {
        match self {
            SummonShot::Soulshot => {
                sm_ids::YOU_DON_T_HAVE_ENOUGH_SOULSHOTS_NEEDED_FOR_A_PET_SERVITOR
            }
            SummonShot::Spiritshot | SummonShot::BlessedSpiritshot => {
                sm_ids::YOU_DON_T_HAVE_ENOUGH_SPIRITSHOTS_NEEDED_FOR_A_PET_SERVITOR
            }
        }
    }
}

/// Java `Player.disableAutoShot` — take an item off the auto-use list and tell
/// the client, so the lit toggle in the shot bar actually goes dark.
///
/// The echo is the point: the server is turning this off on the player's
/// behalf, and without `ExAutoSoulShot` the client keeps showing auto-use
/// armed for a shot that will never fire again.
///
/// Returns whether the item was on the list.
fn disable_auto_shot(world: &mut World, owner: i32, item_id: i32) -> bool {
    if !crate::game_loop::items::remove_auto_shot(world, owner, item_id) {
        return false;
    }
    send_to_player(
        world,
        owner,
        crate::network::enter_world::ex_auto_soul_shot(item_id, false),
    );
    send_sm_to_player(
        world,
        owner,
        server_packets::sm_ids::THE_AUTOMATIC_USE_OF_S1_HAS_BEEN_DEACTIVATED,
        &[server_packets::SmParam::ItemName(item_id)],
    );
    true
}

/// CT_0 `BeastSoulShot`/`BeastSpiritShot.onItemUse`: charges the owner's pet or
/// servitor with one of the owner's Beast shots. Both a click on the item and
/// the automatic use come through here.
pub(crate) fn use_beast_shot(world: &mut World, owner: i32, item_id: i32) {
    let Some(shot) = SummonShot::of_item(world, item_id) else {
        return;
    };
    let Some(summon_oid) = super::pet_of(world, owner).or_else(|| super::servitor_of(world, owner))
    else {
        send_sm_bare_to_player(
            world,
            owner,
            sm_ids::PETS_AND_SERVITORS_ARE_NOT_AVAILABLE_AT_THIS_TIME,
        );
        return;
    };
    if crate::game_loop::helpers::is_dead(world, summon_oid) {
        send_sm_bare_to_player(
            world,
            owner,
            sm_ids::SOULSHOTS_AND_SPIRITSHOTS_ARE_NOT_AVAILABLE_FOR_A_DEAD_PET_OR_SERVITOR_SAD_ISN_T_IT,
        );
        return;
    }
    let shots_per_hit = shots_per_hit(world, summon_oid, shot);
    let owned_shots = world
        .objects
        .get_component::<Inventory>(&owner)
        .map_or(0, |inventory| inventory.count_of(item_id));
    if owned_shots < shots_per_hit {
        if !disable_auto_shot(world, owner, item_id) {
            send_sm_bare_to_player(world, owner, shot.not_enough_message());
        }
        return;
    }
    let mut charged = charged_shots(world, summon_oid);
    if *shot.charge(&mut charged) {
        return;
    }
    let changes = world
        .objects
        .get_component_mut::<Inventory>(&owner)
        .map(|inventory| inventory.remove_item(item_id, shots_per_hit))
        .unwrap_or_default();
    inventory::send_inventory_update(world, owner, changes);
    send_sm_bare_to_player(world, owner, sm_ids::PET_USES_THE_POWER_OF_SPIRIT);
    *shot.charge(&mut charged) = true;
    world.objects.add_components(&summon_oid, charged);
    show_shot_on_summon(world, owner, summon_oid, item_id);
}

fn charged_shots(world: &World, summon_oid: i32) -> ChargedShots {
    world
        .objects
        .get_component::<ChargedShots>(&summon_oid)
        .copied()
        .unwrap_or_default()
}

/// A pet's cost comes from its level row. A servitor has no such row and uses
/// one shot.
fn shots_per_hit(world: &World, summon_oid: i32, shot: SummonShot) -> i64 {
    world
        .objects
        .get_component::<crate::model::components::summons::PetOf>(&summon_oid)
        .and_then(|pet| {
            npc_template_id(world, summon_oid)
                .and_then(|npc_id| world.data.pet_data.get(npc_id))
                .and_then(|pet_data| pet_data.levels.get(&pet.level))
                .map(|level| shot.per_hit(level))
        })
        .unwrap_or(1)
        .max(1) as i64
}

fn show_shot_on_summon(world: &World, owner: i32, summon_oid: i32, item_id: i32) {
    let Some(&(skill_id, skill_level)) = world
        .data
        .item_data
        .get(item_id)
        .and_then(|item| item.item_skills.first())
    else {
        return;
    };
    let Some(position) = crate::game_loop::space::position::maybe_position(world, summon_oid)
    else {
        return;
    };
    let summon = (summon_oid, position.x, position.y, position.z);
    let packet = server_packets::magic_skill_use_raw(summon, summon, skill_id, skill_level, 0);
    broadcast::broadcast_including_self(world, owner, &packet);
}

/// Java `Summon.rechargeShots`: uses every Beast shot of the wanted kind that
/// the owner has switched on for automatic use.
///
/// Running out switches the automatic use off, also when the last shot is gone
/// from the bag. Otherwise the player keeps a lit toggle over a summon that
/// silently stopped using shots.
fn use_auto_shots(world: &mut World, summon_oid: i32, is_wanted: fn(SummonShot) -> bool) {
    let Some(owner) = super::owner_of(world, summon_oid) else {
        return;
    };
    for item_id in crate::game_loop::items::auto_shots(world, owner) {
        if SummonShot::of_item(world, item_id).is_some_and(is_wanted) {
            use_beast_shot(world, owner, item_id);
        }
    }
}

/// Charges a summon's Beast Soulshot before it swings. Returns whether it is
/// charged. `physical` false is the no-op arm of Java's `rechargeShots(physical, …)`.
pub(crate) fn recharge_shots(world: &mut World, summon_oid: i32, physical: bool) -> bool {
    if physical {
        use_auto_shots(world, summon_oid, |shot| shot == SummonShot::Soulshot);
    }
    charged_shots(world, summon_oid).soulshot
}

pub(crate) fn is_soulshot_charged(world: &World, summon_oid: i32) -> bool {
    charged_shots(world, summon_oid).soulshot
}

/// Spend a summon's charged soulshot (Java `unchargeShot(SOULSHOTS)`), which
/// happens on a landed hit only — a miss keeps the charge.
pub(crate) fn uncharge_soulshot(world: &mut World, summon_oid: i32) -> bool {
    match world.objects.get_component_mut::<ChargedShots>(&summon_oid) {
        Some(c) if c.soulshot => {
            c.soulshot = false;
            true
        }
        _ => false,
    }
}

/// Charges a summon's Beast Spiritshots, normal and blessed, before it casts.
/// Returns whether one is charged.
pub(crate) fn recharge_spiritshots(world: &mut World, summon_oid: i32) -> bool {
    use_auto_shots(world, summon_oid, |shot| shot != SummonShot::Soulshot);
    let charged = charged_shots(world, summon_oid);
    charged.spiritshot || charged.blessed_spiritshot
}

/// Spend a summon's charged spiritshot. Unlike the soulshot — spent by a
/// landed swing — a magic shot is consumed by the **cast**, so this is called
/// from the effect path.
pub(crate) fn uncharge_spiritshot(world: &mut World, summon_oid: i32) -> bool {
    match world.objects.get_component_mut::<ChargedShots>(&summon_oid) {
        Some(c) if c.spiritshot => {
            c.spiritshot = false;
            true
        }
        _ => false,
    }
}

/// [`uncharge_spiritshot`] for the blessed kind.
pub(crate) fn uncharge_blessed_spiritshot(world: &mut World, summon_oid: i32) -> bool {
    match world.objects.get_component_mut::<ChargedShots>(&summon_oid) {
        Some(c) if c.blessed_spiritshot => {
            c.blessed_spiritshot = false;
            true
        }
        _ => false,
    }
}
