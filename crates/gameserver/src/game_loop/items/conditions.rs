//! The conditions an item sets for being used or worn (`<cond>` in the item data, parsed by
//! [`crate::data::item_cond`]).
//!
//! Game masters pass all of them unless `GMItemRestriction` is on. Hero items and some
//! others are refused in an Olympiad match, and some items during an event. Then the
//! conditions of the item are checked in order, and the first one that fails decides the
//! message.
//!
//! A pet can also use items. Most conditions then look at its owner, for example the sex.
//! The level is that of the pet itself. The category of a pet comes from its NPC id, which
//! is how pet gear is limited to one kind of pet.

use crate::data::item_cond::{Cond, CondMessage};
use crate::data::item_data::template::ItemTemplate;
use crate::game_loop::clans;
use crate::game_loop::helpers::{level_of, player_race, send_sm_to_player};
use crate::game_loop::npc::npc_id_of;
use crate::model::Player;
use crate::model::components::combat::PvpState;
use crate::model::inventory::Inventory;
use crate::network::server_packets::{SmParam, sm_ids};
use crate::world::World;

/// Whether the creature, a player or a pet, may use or wear the item. Tells the player if
/// not and `send_message` is on.
pub(crate) fn check_condition(
    world: &World,
    object_id: i32,
    template: &ItemTemplate,
    send_message: bool,
) -> bool {
    let effector = Effector::of(world, object_id, template.item_id);

    if !world.cfg.general.gm_item_restriction
        && world
            .objects
            .get_component::<Player>(&object_id)
            .is_some_and(|p| p.can_override_cond(crate::game_loop::admin::ITEM_CONDITIONS_ORDINAL))
    {
        return true;
    }

    if (is_oly_restricted(world, template) || is_hero_item(template.item_id))
        && effector.player.is_some_and(|p| in_olympiad_mode(world, p))
    {
        send_sm(
            world,
            object_id,
            if template.is_equipable() {
                sm_ids::YOU_CANNOT_EQUIP_THAT_ITEM_IN_A_GRAND_OLYMPIAD_GAMES_MATCH
            } else {
                sm_ids::YOU_CANNOT_USE_THAT_ITEM_IN_A_GRAND_OLYMPIAD_GAMES_MATCH
            },
            &[],
        );
        return false;
    }

    if template.is_event_restricted && effector.player.is_some_and(|p| on_event(world, p)) {
        send_sm(
            world,
            object_id,
            sm_ids::S1_2,
            &[SmParam::Text(
                "You cannot use this item in the event.".into(),
            )],
        );
        return false;
    }

    for condition in &template.pre_conditions {
        if eval(world, &effector, &condition.node) {
            continue;
        }
        // A pet always gets this message, because its window would otherwise refuse without
        // a word.
        if effector.is_summon {
            send_sm(world, object_id, sm_ids::THIS_PET_CANNOT_USE_THIS_ITEM, &[]);
            return false;
        }
        if send_message {
            send_refusal(world, object_id, template.item_id, &condition.message);
        }
        return false;
    }
    true
}

/// Whether the item has conditions at all. Something to wear without any is not pet gear.
pub(crate) fn is_condition_attached(template: &ItemTemplate) -> bool {
    !template.pre_conditions.is_empty()
}

/// The creature that wants to use an item, and the item.
struct Effector {
    /// The creature itself. Its level, position and zones count.
    object_id: i32,
    /// The player, or the owner of the pet.
    player: Option<i32>,
    /// Conditions on race, hero status and clan always fail for a pet.
    is_summon: bool,
    /// The item whose conditions are being checked.
    checked_item_id: i32,
}

impl Effector {
    fn of(world: &World, object_id: i32, checked_item_id: i32) -> Self {
        let owner = crate::game_loop::servitor::owner_of(world, object_id);
        let is_player = world.objects.get_component::<Player>(&object_id).is_some();
        Self {
            object_id,
            player: if is_player { Some(object_id) } else { owner },
            is_summon: !is_player && owner.is_some(),
            checked_item_id,
        }
    }

    fn is_player(&self) -> bool {
        !self.is_summon && self.player.is_some()
    }
}

fn eval(world: &World, who: &Effector, node: &Cond) -> bool {
    match node {
        Cond::And(cs) => cs.iter().all(|c| eval(world, who, c)),
        Cond::Or(cs) => cs.iter().any(|c| eval(world, who, c)),
        Cond::Not(c) => !eval(world, who, c),

        // `ConditionPlayerRace`: a non-player effector fails outright.
        Cond::Race(races) => {
            who.is_player() && player_race(world, who.object_id).is_some_and(|r| races.contains(&r))
        }
        // A pet answers with its own level.
        Cond::Level(min) => level_of(world, who.object_id).is_some_and(|l| l >= *min),
        Cond::IsHero(required) => who.with_player(world, |p| p.is_hero) == Some(*required),
        Cond::IsNoble(required) => who.with_player(world, |p| p.is_noble) == Some(*required),
        Cond::IsPvpFlagged(required) => who.player.is_some_and(|player| {
            let is_flagged = world
                .objects
                .get_component::<PvpState>(&player)
                .is_some_and(|pvp| pvp.flag > 0);
            is_flagged == *required
        }),
        Cond::Academy => who.player.is_some_and(|player| {
            clans::academy::is_academy_member(world, player)
                || is_wearing(world, player, who.checked_item_id)
        }),
        // This is a maximum, despite the name.
        Cond::PkCount(max) => who
            .with_player(world, |p| p.pk_kills <= *max)
            .unwrap_or(false),
        Cond::PledgeClass(min) => pledge_class(world, who, *min),
        Cond::HasClanHall(halls) => match acting_clan_of(world, who) {
            // Without a clan, only the list `[0]` fits.
            None => halls.len() == 1 && halls[0] == 0,
            Some(clan_id) => {
                let hideout = hideout_of(world, clan_id);
                if halls.len() == 1 && halls[0] == -1 {
                    hideout > 0
                } else {
                    halls.contains(&hideout)
                }
            }
        },
        Cond::HasCastle(castle) => match acting_clan_of(world, who) {
            None => *castle == 0,
            Some(clan_id) => {
                let owned = castle_of(world, clan_id);
                if *castle == -1 {
                    owned > 0
                } else {
                    owned == *castle
                }
            }
        },
        Cond::Sex(sex) => who.with_player(world, |p| i32::from(p.is_female) == *sex) == Some(true),
        Cond::CategoryType(names) => match category_id(world, who) {
            None => false,
            Some(id) => names
                .iter()
                .any(|name| world.data.categories.contains(name, id)),
        },
    }
}

fn is_wearing(world: &World, player: i32, item_id: i32) -> bool {
    world
        .objects
        .get_component::<Inventory>(&player)
        .is_some_and(|inventory| {
            inventory
                .equipped_items()
                .iter()
                .any(|item| item.item_id == item_id)
        })
}

impl Effector {
    /// Reads something from the player or the owner of the pet. `None` if there is none.
    fn with_player<T>(&self, world: &World, f: impl FnOnce(&Player) -> T) -> Option<T> {
        self.player
            .and_then(|oid| world.objects.get_component::<Player>(&oid))
            .map(f)
    }
}

/// The social rank. A clan leader passes any value, and -1 means leaders only. No clan is
/// needed, so a noble without one has his own rank, as in aCis.
fn pledge_class(world: &World, who: &Effector, min: i32) -> bool {
    let Some(player_oid) = who.player else {
        return false;
    };
    let leader = acting_clan_of(world, who).is_some() && is_clan_leader(world, player_oid);
    if min == -1 {
        return leader;
    }
    leader
        || world
            .objects
            .get_component::<Player>(&player_oid)
            .is_some_and(|p| i32::from(p.pledge_class) >= min)
}

/// The clan of the player or the owner. `None` if there is none or it does not exist any
/// more.
fn acting_clan_of(world: &World, who: &Effector) -> Option<i32> {
    who.player
        .and_then(|oid| clans::clan_of(world, oid))
        .filter(|id| world.clans.contains_key(id))
}

fn is_clan_leader(world: &World, player_oid: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&player_oid)
        .and_then(|p| world.clans.get(&p.clan_id))
        .is_some_and(|c| c.leader_id == player_oid)
}

fn hideout_of(world: &World, clan_id: i32) -> i32 {
    world
        .clan_halls
        .values()
        .find(|h| h.owner_id == clan_id)
        .map(|h| h.id)
        .unwrap_or(0)
}

fn castle_of(world: &World, clan_id: i32) -> i32 {
    world.clans.get(&clan_id).map(|c| c.castle_id).unwrap_or(0)
}

/// The number used to look up a category: the class of a player, or the NPC id of a pet.
fn category_id(world: &World, who: &Effector) -> Option<i32> {
    if let Some(p) = world.objects.get_component::<Player>(&who.object_id) {
        return Some(p.class_id);
    }
    npc_id_of(world, who.object_id)
}

/// The blessed spiritshots of players, and those of their pets and servitors.
fn is_blessed_spiritshot(template: &ItemTemplate) -> bool {
    const BLESSED_BEAST_SPIRITSHOT: i32 = 6647;
    template.handler == crate::data::item_data::kinds::ItemHandler::BlessedSpiritShot
        || template.item_id == BLESSED_BEAST_SPIRITSHOT
}

pub(super) fn is_oly_restricted(world: &World, template: &ItemTemplate) -> bool {
    template.is_oly_restricted
        || (world.cfg.olympiad.disable_blessed_spiritshots && is_blessed_spiritshot(template))
        || world
            .cfg
            .olympiad
            .restricted_items
            .contains(&template.item_id)
}

/// The hero weapons (6611-6621) and the hero circlet (6842).
pub(crate) fn is_hero_item(item_id: i32) -> bool {
    (6611..=6621).contains(&item_id) || item_id == 6842
}

fn in_olympiad_mode(world: &World, player_oid: i32) -> bool {
    crate::game_loop::olympiad::in_match(world, player_oid)
}

fn on_event(world: &World, player_oid: i32) -> bool {
    world
        .objects
        .get_component::<Player>(&player_oid)
        .is_some_and(|p| p.on_event)
}

/// The failing block's own message: a literal string, a `SystemMessageId`, or
/// nothing at all.
fn send_refusal(world: &World, object_id: i32, item_id: i32, message: &CondMessage) {
    match message {
        CondMessage::Silent => {}
        CondMessage::Text(text) => send_sm(
            world,
            object_id,
            sm_ids::S1_2,
            &[SmParam::Text(text.clone())],
        ),
        CondMessage::Sm { id, add_name } => {
            let params: &[SmParam] = if *add_name {
                &[SmParam::ItemName(item_id)]
            } else {
                &[]
            };
            send_sm(world, object_id, *id, params);
        }
    }
}

/// Sends a message to the player, or to the owner of the pet.
fn send_sm(world: &World, object_id: i32, message_id: i16, params: &[SmParam]) {
    let target = crate::game_loop::servitor::owner_of(world, object_id).unwrap_or(object_id);
    send_sm_to_player(world, target, message_id, params);
}

/// Takes off every worn item whose conditions are no longer met. Must be called when
/// something changes that a condition can depend on, for example the level, class, clan
/// rank or zone.
///
/// After a cloak nothing else is checked, so another item that fails stays on until the
/// next call.
pub(crate) fn check_item_restriction(world: &mut World, player_oid: i32) {
    let Some(client_id) = crate::game_loop::helpers::client_for_player(world, player_oid) else {
        // Not connected: nothing to send, and the next login re-checks.
        return;
    };
    // Copy the list first, because the loop takes items off.
    let worn: Vec<(i32, i32, i32)> = world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&player_oid)
        .map(|inv| {
            inv.equipped_items()
                .iter()
                .map(|i| (i.object_id, i.item_id, i.enchant_level))
                .collect()
        })
        .unwrap_or_default();

    for (item_object_id, item_id, enchant) in worn {
        let Some(template) = world.data.item_data.get(item_id) else {
            continue;
        };
        if check_condition(world, player_oid, template, false) {
            continue;
        }
        let is_cloak = template.body_part == crate::data::item_data::SLOT_BACK;
        crate::game_loop::items::unequip_if_worn(world, client_id, player_oid, item_object_id);
        if is_cloak {
            crate::game_loop::helpers::send_message_to_player(
                world,
                player_oid,
                "Your cloak has been unequipped because your armor set is no longer complete.",
            );
            return;
        }
        if enchant > 0 {
            send_sm(
                world,
                player_oid,
                sm_ids::THE_EQUIPMENT_S1_S2_HAS_BEEN_REMOVED,
                &[SmParam::Int(enchant), SmParam::ItemName(item_id)],
            );
        } else {
            send_sm(
                world,
                player_oid,
                sm_ids::S1_HAS_BEEN_DISARMED,
                &[SmParam::ItemName(item_id)],
            );
        }
    }
}
