//! Casting and learning skills, and their effects.

pub(crate) mod abnormal;
pub(crate) mod affect;
pub(crate) mod cast;
pub(crate) mod conditions;
pub(in crate::game_loop) mod cubic;
pub(in crate::game_loop) mod effect_point;
pub(crate) mod effects;
pub(crate) mod enchant;
pub mod expertise;
pub(crate) mod instant;
pub(crate) mod shots;
pub(crate) mod trainer;

use crate::game_loop::admin::refresh_skill_list;
use crate::game_loop::character::inventory;
use crate::game_loop::helpers::send_sm_to_client;
use crate::game_loop::helpers::send_to_client;
use crate::model;
use crate::network::client_packets as cp;
use crate::network::server_packets;
use crate::world::World;

/// Takes a skill away from a player and ends its effects.
///
/// The effects must be ended here. The bonuses of a passive skill are a hidden buff, and
/// [`super::stats::passive_skills::recompute_conditioned_passives`] only looks at the
/// passives that the player still has.
pub(crate) fn remove_player_skill(world: &mut World, object_id: i32, skill_id: i32) {
    if let Some(book) = world
        .objects
        .get_component_mut::<crate::model::components::skills::SkillBook>(&object_id)
    {
        book.0.remove(&skill_id);
    }
    effects::handle_buff_expire(world, object_id, skill_id);
}

/// `RequestAcquireSkillInfo`: the player clicked a skill in a trainer's window. The answer
/// shows its cost in SP and the items it needs.
///
/// Clan skills are only shown to the clan leader. The trainer must be close, except for a
/// GM.
pub(crate) fn handle_request_acquire_skill_info(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::combat::RequestAcquireSkill::read(body) else {
        return;
    };
    if pkt.skill_id <= 0 || pkt.skill_level <= 0 {
        return;
    }
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    let Some(trainer_oid) = trainer::trainer_in_reach(world, object_id) else {
        return;
    };
    if world
        .data
        .skill_data
        .get(pkt.skill_id, pkt.skill_level)
        .is_none()
    {
        tracing::warn!(
            "RequestAcquireSkillInfo: Skill Id: {} level: {} is undefined.",
            pkt.skill_id,
            pkt.skill_level
        );
        return;
    }
    match pkt.acquire_type {
        cp::combat::RequestAcquireSkill::CLASS => {
            let Some(class_id) = world
                .objects
                .get_component::<crate::model::Player>(&object_id)
                .map(|p| p.class_id)
            else {
                return;
            };
            let Some(learning) = trainer::learning_class(world, object_id) else {
                return;
            };
            let Some(learn) =
                world
                    .data
                    .skill_trees
                    .skill_learn(learning, pkt.skill_id, pkt.skill_level)
            else {
                return;
            };
            if !enchant::can_teach(world, trainer_oid, learning) {
                return;
            }
            let sp = trainer::calculated_level_up_sp(world, learn.level_up_sp, class_id, learning);
            let packet = server_packets::acquire_skill_info(
                learn.skill_id,
                learn.skill_level,
                sp as i32,
                crate::network::enter_world::acquire_skill_type::CLASS,
                &learn.required_items,
            );
            send_to_client(world, client_id, packet);
        }
        cp::combat::RequestAcquireSkill::FISHING => {
            crate::game_loop::activities::fishing::fisherman::acquire_skill_info(
                world,
                client_id,
                pkt.skill_id,
                pkt.skill_level,
            );
        }
        cp::combat::RequestAcquireSkill::PLEDGE => {
            super::clans::handle_request_pledge_skill_info(
                world,
                client_id,
                pkt.skill_id,
                pkt.skill_level,
            );
        }
        _ => {}
    }
}

/// `RequestAcquireSkill`: the player learns a skill from the trainer's window. Class skills
/// are handled here, fishing and clan skills in their own modules.
///
/// A class skill comes from the list of the class that the trainer window showed last.
pub(crate) fn handle_request_acquire_skill(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = cp::combat::RequestAcquireSkill::read(body) else {
        return;
    };
    if pkt.acquire_type != cp::combat::RequestAcquireSkill::CLASS
        && pkt.acquire_type != cp::combat::RequestAcquireSkill::FISHING
        && pkt.acquire_type != cp::combat::RequestAcquireSkill::PLEDGE
    {
        return;
    }
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    // Only a manipulated client sends such values.
    if pkt.skill_level < 1 || pkt.skill_level > 1000 || pkt.skill_id < 1 {
        super::moderation::punishment::illegal_action(
            world,
            object_id,
            "Wrong Packet Data in Aquired Skill",
        );
        return;
    }
    // Every skill type is learned at the last folk NPC, within reach.
    if pkt.acquire_type == cp::combat::RequestAcquireSkill::PLEDGE {
        if trainer::trainer_in_reach(world, object_id).is_some() {
            super::clans::handle_learn_pledge_skill(
                world,
                client_id,
                pkt.skill_id,
                pkt.skill_level,
            );
        }
        return;
    }
    if pkt.acquire_type == cp::combat::RequestAcquireSkill::FISHING {
        let Some(trainer_oid) = trainer::trainer_in_reach(world, object_id) else {
            return;
        };
        if world
            .data
            .skill_data
            .get(pkt.skill_id, pkt.skill_level)
            .is_none()
        {
            tracing::warn!(
                "RequestAcquireSkill: player {object_id} is trying to learn a null skill Id: {} level: {}!",
                pkt.skill_id,
                pkt.skill_level
            );
            return;
        }
        crate::game_loop::activities::fishing::fisherman::learn(
            world,
            client_id,
            object_id,
            trainer_oid,
            pkt.skill_id,
            pkt.skill_level,
        );
        return;
    }
    // Class skills are learned one level at a time. Otherwise a forged packet could skip
    // levels, with their SP and books, or lower an enchanted skill. A level that the player
    // already has is refused silently, because it may be a double click.
    let known_level = world
        .objects
        .get_component::<crate::model::components::skills::SkillBook>(&object_id)
        .and_then(|b| b.0.get(&pkt.skill_id).copied())
        .unwrap_or(0);
    if known_level == pkt.skill_level {
        return;
    }
    if known_level != pkt.skill_level - 1 {
        super::moderation::punishment::handle_illegal_player_action(
            world,
            object_id,
            &format!(
                "Player {object_id} is requesting skill Id: {} level {} while knowing level {known_level}!",
                pkt.skill_id, pkt.skill_level
            ),
            crate::model::punishment::IllegalActionPunishment::None,
        );
        return;
    }
    let Some(trainer_oid) = trainer::trainer_in_reach(world, object_id) else {
        return;
    };
    if world
        .data
        .skill_data
        .get(pkt.skill_id, pkt.skill_level)
        .is_none()
    {
        tracing::warn!(
            "RequestAcquireSkill: player {object_id} is trying to learn a null skill Id: {} level: {}!",
            pkt.skill_id,
            pkt.skill_level
        );
        return;
    }
    let Some(learning) = trainer::learning_class(world, object_id) else {
        return;
    };

    let Some(player) = world
        .objects
        .get_component::<crate::model::Player>(&object_id)
    else {
        return;
    };
    let Some(learn) = world
        .data
        .skill_trees
        .skill_learn(learning, pkt.skill_id, pkt.skill_level)
    else {
        return;
    };
    // The level is checked first, then the SP. Each has its own message.
    if learn.get_level > player.level {
        let message = format!(
            "Player {object_id}, level {} is requesting skill Id: {} level {} without having minimum required level, {}!",
            player.level, pkt.skill_id, pkt.skill_level, learn.get_level
        );
        crate::game_loop::helpers::send_message(
            world,
            client_id,
            "You do not meet the skill level requirements.",
        );
        super::moderation::punishment::handle_illegal_player_action(
            world,
            object_id,
            &message,
            crate::model::punishment::IllegalActionPunishment::None,
        );
        return;
    }
    let level_up_sp =
        trainer::calculated_level_up_sp(world, learn.level_up_sp, player.class_id, learning);
    if level_up_sp > 0 && level_up_sp > player.sp {
        send_to_client(
            world,
            client_id,
            server_packets::system_message_with(
                server_packets::sm_ids::YOU_DO_NOT_HAVE_ENOUGH_SP_TO_LEARN_THIS_SKILL,
                &[],
            ),
        );
        trainer::show_skill_list(world, client_id, object_id, trainer_oid, learning);
        return;
    }
    let (skill_id, skill_level, mut level_up_sp) = (learn.skill_id, learn.skill_level, level_up_sp);
    // Only Divine Inspiration (1405) needs items.
    let required_items = learn.required_items.clone();

    // When `DivineInspirationSpBookNeeded` is off, Divine Inspiration costs no SP either.
    // The player must still have enough of them.
    let book_waived = !world.cfg.character.divine_inspiration_sp_book_needed
        && skill_id == crate::data::skill_tree::DIVINE_INSPIRATION_SKILL_ID;
    if book_waived {
        level_up_sp = 0;
    } else if !required_items.is_empty() {
        // All items are checked before any is taken.
        let Some(inv) = world
            .objects
            .get_component::<crate::model::inventory::Inventory>(&object_id)
        else {
            return;
        };
        if required_items
            .iter()
            .any(|&(item_id, count)| inv.count_of(item_id) < count)
        {
            send_to_client(
                world,
                client_id,
                server_packets::system_message_with(
                    server_packets::sm_ids::YOU_DO_NOT_HAVE_THE_NECESSARY_MATERIALS_OR_PREREQUISITES_TO_LEARN_THIS_SKILL,
                    &[],
                ),
            );
            trainer::show_skill_list(world, client_id, object_id, trainer_oid, learning);
            return;
        }
        for &(item_id, count) in &required_items {
            if !inventory::take_items(world, client_id, object_id, item_id, count) {
                continue;
            }
            if count > 1 {
                send_sm_to_client(
                    world,
                    client_id,
                    server_packets::sm_ids::S2_S1_HAS_DISAPPEARED,
                    &[
                        server_packets::SmParam::ItemName(item_id),
                        server_packets::SmParam::Long(count),
                    ],
                );
            } else {
                send_sm_to_client(
                    world,
                    client_id,
                    server_packets::sm_ids::S1_HAS_DISAPPEARED,
                    &[server_packets::SmParam::ItemName(item_id)],
                );
            }
        }
    }

    if let Some(player) = world
        .objects
        .get_component_mut::<crate::model::Player>(&object_id)
    {
        player.sp -= level_up_sp;
    }
    if let Some(book) = world
        .objects
        .get_component_mut::<crate::model::components::skills::SkillBook>(&object_id)
    {
        // Saved with the next save of the character.
        book.0.insert(skill_id, skill_level);
    }
    // A new passive skill works at once.
    super::stats::passive_skills::recompute_conditioned_passives(world, object_id);

    if level_up_sp > 0 {
        crate::game_loop::character::player_info::send_user_info(world, object_id);
    }
    send_sm_to_client(
        world,
        client_id,
        server_packets::sm_ids::YOU_HAVE_EARNED_S1_2,
        &[server_packets::SmParam::SkillName {
            id: skill_id,
            level: skill_level,
        }],
    );
    refresh_skill_list(world, object_id);
    // Shortcuts to the skill get its new level.
    super::client::shortcuts::update_skill_shortcuts(world, object_id, skill_id, skill_level);
    trainer::show_skill_list(world, client_id, object_id, trainer_oid, learning);
    // These skills enlarge the inventory, the warehouse, the shops or the recipe books. The
    // client only learns the new sizes from this packet.
    if (1368..=1372).contains(&skill_id)
        && let Some(v) = crate::model::PlayerView::of_world(world, object_id)
    {
        send_to_client(
            world,
            client_id,
            crate::network::enter_world::ex_storage_max_count(
                v.p.race,
                v.p.is_gm(&world.data),
                &world.cfg.character,
                v.mods,
            ),
        );
    }
}

/// A copy of the skill at this level, so that the caller can change the world while using
/// it. For enchanted skills there is `SkillData::get_enchanted`.
pub(crate) fn skill_by_id(world: &World, id: i32, level: i32) -> Option<model::skill::Skill> {
    world.data.skill_data.get(id, level).cloned()
}

/// The skills that using the item casts.
pub(crate) fn item_skills(world: &World, item_id: i32) -> Vec<(i32, i32)> {
    world
        .data
        .item_data
        .get(item_id)
        .map(|t| t.item_skills.clone())
        .unwrap_or_default()
}
