//! EtcItem "use" handlers: the ItemHandler dispatch, seeds, item skills,
//! consume checks and extractables.

use super::charge_fish_shot;
use super::charge_shot;
use super::destroy_item_by_id;
use crate::data::item_data::kinds::ItemHandler;
use crate::game_loop::skills::item_skills;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::{helpers, npc, skills};

use crate::game_loop::character::inventory;
use crate::game_loop::helpers::send_item_html;
use crate::game_loop::net::broadcast;
use crate::model::inventory::Inventory;
use crate::network::server_packets;
use crate::network::server_packets::SmParam;
use crate::network::server_packets::sm_ids;
use crate::world::World;
use tracing::warn;

/// Uses an item that cannot be worn. The handler named in the item data decides what
/// happens. An item with an unknown handler does nothing.
pub(super) fn use_etc_item(world: &mut World, client_id: u32, object_id: i32, item_object_id: i32) {
    if crate::game_loop::activities::fishing::hook_lure(world, object_id, item_object_id) {
        return;
    }
    let handler = {
        let Some(inventory) = world.objects.get_component::<Inventory>(&object_id) else {
            return;
        };
        let Some(item) = inventory.by_object_id(item_object_id) else {
            return;
        };
        world
            .data
            .item_data
            .get(item.item_id)
            .map(|t| t.handler)
            .unwrap_or_default()
    };
    match handler {
        ItemHandler::ExtractableItems => extract_item(world, client_id, object_id, item_object_id),
        ItemHandler::ItemSkills => use_item_skills(world, client_id, object_id, item_object_id),
        ItemHandler::CharmOfCourage => {
            crate::game_loop::combat::death::charm_of_courage::use_charm(
                world,
                client_id,
                object_id,
                item_object_id,
            )
        }
        ItemHandler::Seed => use_seed_item(world, client_id, object_id, item_object_id),
        ItemHandler::SoulShots | ItemHandler::SpiritShot | ItemHandler::BlessedSpiritShot => {
            let item_id = inventory::item_id_of(world, object_id, item_object_id);
            if let Some(item_id) = item_id {
                charge_shot(world, object_id, item_id, handler, false);
            }
        }
        ItemHandler::BeastSoulShot | ItemHandler::BeastSpiritShot => {
            if let Some(item_id) = inventory::item_id_of(world, object_id, item_object_id) {
                crate::game_loop::servitor::use_beast_shot(world, object_id, item_id);
            }
        }
        ItemHandler::EnchantScrolls => {
            crate::game_loop::items::enchant::open(world, client_id, object_id, item_object_id)
        }
        ItemHandler::Recipes => crate::game_loop::commerce::crafting::learn_recipe(
            world,
            client_id,
            object_id,
            item_object_id,
        ),
        // A fishing shot charges the rod at once.
        ItemHandler::FishShots => {
            let item_id = inventory::item_id_of(world, object_id, item_object_id);
            if let Some(item_id) = item_id {
                charge_fish_shot(world, object_id, item_id);
            }
        }
        // The item is needed to know which pet to summon.
        ItemHandler::SummonItems => {
            if summon_item_allowed(world, client_id, object_id) {
                use_item_skills(world, client_id, object_id, item_object_id)
            }
        }
        ItemHandler::Book => read_book(world, client_id, object_id, item_object_id),
        ItemHandler::RollingDice => roll_dice(world, client_id, object_id, item_object_id),
        ItemHandler::PetFood => feed_mount(world, client_id, object_id, item_object_id),
        ItemHandler::MercTicket => {
            if let Some(item_id) = inventory::item_id_of(world, object_id, item_object_id) {
                crate::game_loop::siege::use_mercenary_ticket(
                    world,
                    client_id,
                    object_id,
                    item_object_id,
                    item_id,
                );
            }
        }
        ItemHandler::SevenSignsRecord => {
            crate::game_loop::seven_signs::use_record(world, client_id, object_id)
        }
        ItemHandler::Harvester => use_harvester(world, client_id, object_id, item_object_id),
        ItemHandler::BeastSpice => use_beast_spice(world, client_id, object_id, item_object_id),
        ItemHandler::None => {}
    }
}

/// Whether the player may summon a pet or servitor with an item now. Tells the player if
/// not.
fn summon_item_allowed(world: &mut World, client_id: u32, object_id: i32) -> bool {
    use crate::network::server_packets::sm_ids;
    if !crate::game_loop::client::flood::gate(
        world,
        client_id,
        crate::config::flood_protector::FloodAction::ItemPetSummon,
    ) {
        return false;
    }
    if crate::game_loop::abnormal::all_skills_disabled(world, object_id)
        || world
            .objects
            .has_component::<crate::model::components::combat::Casting>(&object_id)
    {
        return false;
    }
    if crate::game_loop::character::sit_stand::is_sitting(world, object_id) {
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::YOU_CANNOT_MOVE_WHILE_SITTING);
        return false;
    }
    // A player can only have one pet and cannot summon one while mounted.
    let mounted = world
        .objects
        .get_component::<crate::model::Player>(&object_id)
        .is_some_and(crate::model::Player::is_mounted);
    if mounted || crate::game_loop::servitor::pet_of(world, object_id).is_some() {
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::YOU_ALREADY_HAVE_A_PET);
        return false;
    }
    if world
        .objects
        .get_component::<crate::model::components::combat::AttackState>(&object_id)
        .is_some_and(|st| st.attack_end_tick > world.tick)
    {
        helpers::send_sm_bare_to_client(world, client_id, sm_ids::YOU_CANNOT_SUMMON_DURING_COMBAT);
        return false;
    }
    true
}

/// Shows the page of a book. The book is not used up.
fn read_book(world: &mut World, client_id: u32, object_id: i32, item_object_id: i32) {
    let Some(item_id) = inventory::item_id_of(world, object_id, item_object_id) else {
        return;
    };
    let path = format!("{}data/html/help/{item_id}.htm", world.data.root);
    // Shows an error in the window, so that a missing page is noticed.
    let html = crate::data::htm_cache::read_htm_for(world, object_id, &path).unwrap_or_else(|| {
        format!("<html><body>My Text is missing:<br>data/html/help/{item_id}.htm</body></html>")
    });
    send_item_html(world, client_id, 0, item_id, &html);
    helpers::send_action_failed(world, client_id);
}

/// Rolls a die from 1 to 6 and shows it in front of the player.
fn roll_dice(world: &mut World, client_id: u32, object_id: i32, item_object_id: i32) {
    use crate::network::server_packets::sm_ids;
    let Some(item_id) = inventory::item_id_of(world, object_id, item_object_id) else {
        return;
    };
    if !crate::game_loop::client::flood::gate(
        world,
        client_id,
        crate::config::flood_protector::FloodAction::RollDice,
    ) {
        helpers::send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_MAY_NOT_THROW_THE_DICE_AT_THIS_TIME_TRY_AGAIN_LATER,
        );
        return;
    }
    let number = world.roll(6) + 1;

    // The die lies 40 units in front of the player, but not behind a wall.
    let Some(pos) = maybe_position(world, object_id) else {
        return;
    };
    let radian = (pos.heading as f64) * (360.0 / 65536.0) * std::f64::consts::PI / 180.0;
    let course = std::f64::consts::PI;
    let x = pos.x + ((std::f64::consts::PI + radian + course).cos() * 40.0) as i32;
    let y = pos.y + ((std::f64::consts::PI + radian + course).sin() * 40.0) as i32;
    let (dx, dy, dz) = world
        .geo
        .get_valid_location(pos.x, pos.y, pos.z, x, y, pos.z);

    broadcast::broadcast_including_self(
        world,
        object_id,
        &server_packets::dice(object_id, item_id, number, dx, dy, dz),
    );

    // The result is shown to the roller, and also to everyone nearby in a peace zone or to
    // the party elsewhere.
    let name = helpers::player_name(world, object_id).unwrap_or_default();
    let sm = server_packets::system_message_with(
        sm_ids::S1_HAS_ROLLED_S2,
        &[SmParam::Text(name), SmParam::Int(number)],
    );
    helpers::send_to_client(world, client_id, sm.clone());
    let in_peace = crate::game_loop::space::zones::has_zone_flag(
        world,
        object_id,
        crate::data::zone_data::ZoneKind::Peace,
    );
    if in_peace {
        broadcast::broadcast_from(world, object_id, &sm);
    } else if let Some(party) =
        crate::game_loop::party::command_channel::party_id_of(world, object_id)
    {
        crate::game_loop::party::broadcast_to_party(world, party, &sm, Some(object_id));
    }
}

/// A rider eats the food of the mount, which feeds the mount. Pets eat through
/// `servitor::handle_pet_use_item`.
fn feed_mount(world: &mut World, _client_id: u32, object_id: i32, item_object_id: i32) {
    use crate::network::server_packets::sm_ids;
    let Some(item_id) = inventory::item_id_of(world, object_id, item_object_id) else {
        return;
    };
    let mount_npc_id = world
        .objects
        .get_component::<crate::model::Player>(&object_id)
        .filter(|p| p.is_mounted())
        .map(|p| p.mount_npc_id)
        .unwrap_or(0);
    let eats = mount_npc_id != 0
        && world
            .data
            .pet_data
            .get(mount_npc_id)
            .is_some_and(|t| t.food_item_id == item_id);
    if !eats {
        helpers::send_sm_to_player(
            world,
            object_id,
            sm_ids::S1_CANNOT_BE_USED_DUE_TO_UNSUITABLE_TERMS,
            &[SmParam::ItemName(item_id)],
        );
        return;
    }
    let changes = destroy_item_by_id(world, object_id, item_id, 1);
    if changes.is_empty() {
        return;
    }
    inventory::send_inventory_update(world, object_id, changes);
    for (skill_id, skill_level) in item_skills(world, item_id) {
        if let Some(skill) = skills::skill_by_id(world, skill_id, skill_level) {
            skills::effects::apply_skill_effects(world, object_id, object_id, &skill);
        }
    }
}

/// Uses an item that works through its skills, such as a potion or a scroll.
///
/// - A potion or herb works at once, even during a cast.
/// - A scroll is cast like a skill and can be interrupted. A Scroll of Escape takes 20
///   seconds.
///
/// The item is used up at the start, so an interrupted scroll is lost. If the player is
/// already casting, a scroll waits until that cast is over.
fn use_seed_item(world: &mut World, client_id: u32, object_id: i32, item_object_id: i32) {
    if !world.cfg.general.allow_manor {
        return;
    }
    let Some(item_id) = inventory::item_id_of(world, object_id, item_object_id) else {
        return;
    };
    match sowable_target(world, object_id, item_id) {
        Ok(monster) => cast_item_skills_on(world, client_id, object_id, item_object_id, monster),
        Err(message_id) => {
            helpers::send_sm_and_action_failed(world, client_id, message_id, &[]);
        }
    }
}

/// The targeted monster, or the message that says why this seed cannot be sown on it.
fn sowable_target(world: &World, object_id: i32, seed_id: i32) -> Result<i32, i16> {
    use crate::model::npc::Npc;
    use crate::network::server_packets::sm_ids;

    let target = crate::game_loop::combat::target::current(world, object_id)
        .filter(|&oid| npc::npc_template(world, oid).is_some_and(|t| t.can_be_sown))
        .ok_or(sm_ids::THE_TARGET_IS_UNAVAILABLE_FOR_SEEDING)?;
    let seeds_castle_id = world.data.manor.seed_by_id(seed_id).map(|s| s.castle_id);
    match crate::game_loop::siege::treasury::npc_tax_castle(world, target) {
        None => return Err(sm_ids::THE_TARGET_IS_UNAVAILABLE_FOR_SEEDING),
        castle_id if castle_id != seeds_castle_id => {
            return Err(sm_ids::THIS_SEED_MAY_NOT_BE_SOWN_HERE);
        }
        Some(_) => {}
    }
    if helpers::is_dead(world, target) {
        return Err(sm_ids::INVALID_TARGET);
    }
    let is_seeded = world
        .objects
        .get_component::<Npc>(&target)
        .is_some_and(|n| n.seeded);
    if is_seeded {
        return Err(sm_ids::THE_SEED_HAS_BEEN_SOWN);
    }
    Ok(target)
}

/// Harvests the targeted corpse. The effect of the skill decides who gets the crop.
fn use_harvester(world: &mut World, client_id: u32, object_id: i32, item_object_id: i32) {
    if !world.cfg.general.allow_manor {
        return;
    }
    let dead_monster = crate::game_loop::combat::target::current(world, object_id).filter(|&oid| {
        npc::npc_template(world, oid).is_some_and(|t| t.is_auto_attackable())
            && helpers::is_dead(world, oid)
    });
    match dead_monster {
        Some(corpse) => cast_item_skills_on(world, client_id, object_id, item_object_id, corpse),
        None => helpers::send_sm_and_action_failed(
            world,
            client_id,
            server_packets::sm_ids::INVALID_TARGET,
            &[],
        ),
    }
}

/// Feeds the targeted beast. The cast uses up the spice.
fn use_beast_spice(world: &mut World, client_id: u32, object_id: i32, item_object_id: i32) {
    let feedable_beast =
        crate::game_loop::combat::target::current(world, object_id).filter(|&oid| {
            npc::npc_template(world, oid).is_some_and(|t| t.type_name == "FeedableBeast")
        });
    match feedable_beast {
        Some(beast) => cast_item_skills_on(world, client_id, object_id, item_object_id, beast),
        None => helpers::send_sm_bare_to_client(
            world,
            client_id,
            server_packets::sm_ids::INVALID_TARGET,
        ),
    }
}

/// Casts the skills of an item with the same checks as a skill from the skill
/// bar. The player walks to the target when it is too far away.
fn cast_item_skills_on(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    item_object_id: i32,
    target_object_id: i32,
) {
    let item_skills = inventory::item_id_of(world, object_id, item_object_id)
        .and_then(|item_id| world.data.item_data.get(item_id))
        .map(|template| template.item_skills.clone())
        .unwrap_or_default();
    for (skill_id, skill_level) in item_skills {
        if let Some(skill) = skills::skill_by_id(world, skill_id, skill_level) {
            skills::cast::use_item_skill_on(
                world,
                client_id,
                object_id,
                &skill,
                target_object_id,
                item_object_id,
            );
        }
    }
}

/// Uses an item for the player, exactly as if the player had clicked it. Called by the
/// automatic use of potions.
pub(crate) fn use_item_by_object_id(world: &mut World, player_oid: i32, item_object_id: i32) {
    let Some(client_id) = helpers::client_for_player(world, player_oid) else {
        return;
    };
    use_item_skills(world, client_id, player_oid, item_object_id);
}

fn use_item_skills(world: &mut World, client_id: u32, object_id: i32, item_object_id: i32) {
    use crate::game_loop::skills::cast::{
        CastOrigin, check_skill_reuse, has_skill_reagent, resolve_cast_target,
        set_item_skill_reuse, start_casting, take_skill_reagent,
    };
    use crate::game_loop::skills::effects::apply_skill_effects;
    use crate::model::Player;
    use crate::model::components::combat::Casting;
    use crate::model::skill::target::TargetType;

    let (item_skills, immediate_effect, ex_immediate_effect, default_action) = {
        let Some(inventory) = world.objects.get_component::<Inventory>(&object_id) else {
            return;
        };
        let Some(item) = inventory.by_object_id(item_object_id) else {
            return;
        };
        let Some(template) = world.data.item_data.get(item.item_id) else {
            return;
        };
        (
            template.item_skills.clone(),
            template.immediate_effect,
            template.ex_immediate_effect,
            template.default_action,
        )
    };
    if item_skills.is_empty() {
        return;
    }
    // The effect that summons the pet does not get the item, so its object id is kept here
    // until the effect takes it.
    {
        let is_collar = inventory::item_id_of(world, object_id, item_object_id)
            .is_some_and(|item_id| world.data.pet_data.is_pet_collar(item_id));
        if let Some(p) = world.objects.get_component_mut::<Player>(&object_id) {
            p.pending_pet_collar = if is_collar {
                Some(item_object_id)
            } else {
                None
            };
        }
    }

    let skill_uses_up_an_item = item_skills.iter().any(|&(skill_id, skill_level)| {
        skills::skill_by_id(world, skill_id, skill_level)
            .is_some_and(|skill| skill.item_consume_id > 0)
    });
    let handler_takes_item =
        handler_takes_item(default_action, skill_uses_up_an_item, immediate_effect);
    let mut used = false;
    let mut is_item_taken = false;
    for (skill_id, skill_level) in item_skills {
        let Some(skill) = skills::skill_by_id(world, skill_id, skill_level) else {
            continue;
        };
        if !check_skill_reuse(world, client_id, object_id, &skill) {
            continue;
        }
        let target_oid = match skill.target_type {
            TargetType::Self_ => object_id,
            _ => {
                let Some(player) = world.objects.get_component::<Player>(&object_id) else {
                    continue;
                };
                let Some(pos) = maybe_position(world, object_id) else {
                    continue;
                };
                let target_ref = crate::game_loop::combat::target::current(world, object_id);
                match resolve_cast_target(world, player, &pos, target_ref, &skill, true, false) {
                    Ok(oid) => oid,
                    Err(_) => continue,
                }
            }
        };
        if !has_skill_reagent(world, object_id, &skill) {
            helpers::send_message(
                world,
                client_id,
                "There are not enough necessary items to use the skill.",
            );
            continue;
        }
        if skill.without_action || immediate_effect || ex_immediate_effect {
            // An instant effect cannot be undone, so the item is taken first.
            if handler_takes_item && !is_item_taken {
                destroy_used_item(world, object_id, item_object_id);
                is_item_taken = true;
            }
            take_skill_reagent(world, client_id, object_id, &skill);
            if !crate::game_loop::items::cursed_weapon::blocks_support_skill(
                world, object_id, target_oid, &skill,
            ) {
                apply_skill_effects(world, object_id, target_oid, &skill);
            }
            set_item_skill_reuse(world, object_id, &skill);
        } else {
            if world.objects.has_component::<Casting>(&object_id) {
                // The item is used again when the running cast ends.
                world.objects.add_components(
                    &object_id,
                    crate::model::components::combat::QueuedAction::UseItem { item_object_id },
                );
                continue;
            }
            // `start_casting` registers the reuse itself.
            start_casting(
                world,
                client_id,
                object_id,
                &skill,
                target_oid,
                CastOrigin::Item { item_object_id },
            );
        }
        used = true;
    }

    if used && handler_takes_item && !is_item_taken {
        destroy_used_item(world, object_id, item_object_id);
    }
}

/// Whether using the item takes it here. If its skill uses up an item, the skill does that.
fn handler_takes_item(
    default_action: crate::data::item_data::kinds::ActionType,
    skill_uses_up_an_item: bool,
    immediate_effect: bool,
) -> bool {
    use crate::data::item_data::kinds::ActionType;
    matches!(
        default_action,
        ActionType::Capsule | ActionType::SkillReduce
    ) && !skill_uses_up_an_item
        && immediate_effect
}

/// Takes one of a used item and tells the client.
pub(crate) fn destroy_used_item(world: &mut World, object_id: i32, item_object_id: i32) {
    let Some(destroyed) = ({
        let Some(inventory) = world.objects.get_component_mut::<Inventory>(&object_id) else {
            return;
        };
        inventory.remove_by_object_id(item_object_id, 1)
    }) else {
        return;
    };
    // Memory-first: the count decrement / removal already applied to the
    // `Inventory` component; it persists on the next flush.
    inventory::send_inventory_update(world, object_id, vec![destroyed]);
}

/// Opens a box: destroys it and gives what its list yields. With `extractableCountMin`
/// above 0 the list is rolled again until that many items have come out. The number of
/// tries is limited, so a box with wrong data cannot block the server.
fn extract_item(world: &mut World, client_id: u32, object_id: i32, item_object_id: i32) {
    let (capsules, count_min, count_max) = {
        let Some(inventory) = world.objects.get_component::<Inventory>(&object_id) else {
            return;
        };
        let Some(item) = inventory.by_object_id(item_object_id) else {
            return;
        };
        let Some(template) = world.data.item_data.get(item.item_id) else {
            return;
        };
        (
            template.capsuled_items.clone(),
            template.extractable_count_min.max(0),
            template.extractable_count_max,
        )
    };
    if capsules.is_empty() {
        return;
    }

    // A box needs some free room in the bag. Otherwise it stays closed.
    if !crate::game_loop::stats::weight::is_inventory_under_80(world, object_id) {
        helpers::send_to_client(
            world,
            client_id,
            server_packets::system_message_with(sm_ids::YOUR_INVENTORY_IS_FULL, &[]),
        );
        return;
    }

    destroy_used_item(world, object_id, item_object_id);

    let mut granted: Vec<(i32, i64)> = Vec::new();
    for _ in 0..1000 {
        for product in &capsules {
            if count_max > 0 && granted.len() as i32 >= count_max {
                break;
            }
            if world.roll(100_000) > product.chance {
                continue;
            }
            let span = (product.max - product.min + 1).max(1) as i32;
            let amount = if product.max == product.min {
                product.min
            } else {
                product.min + world.roll(span) as i64
            };
            if amount != 0 {
                granted.push((product.item_id, amount));
            }
        }
        if granted.len() as i32 >= count_min {
            break;
        }
    }

    if granted.is_empty() {
        helpers::send_to_client(
            world,
            client_id,
            server_packets::system_message_with(
                sm_ids::THERE_WAS_NOTHING_FOUND_INSIDE_OF_THAT,
                &[],
            ),
        );
        return;
    }

    for (item_id, amount) in granted {
        let Some(changes) =
            inventory::add_inventory_item_changes(world, object_id, item_id, amount)
        else {
            warn!("ExtractableItems: object-id pool exhausted, dropping {item_id}x{amount}");
            continue;
        };
        helpers::send_to_client(
            world,
            client_id,
            server_packets::obtained_item_sm(item_id, amount),
        );
        inventory::send_inventory_update(world, object_id, changes);
    }
}
