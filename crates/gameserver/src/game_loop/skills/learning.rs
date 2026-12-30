//! Learning skills in the window of a trainer.

use super::{enchant, trainer};
use crate::game_loop::activities::fishing::fisherman;
use crate::game_loop::admin::refresh_skill_list;
use crate::game_loop::character::{inventory, player_info};
use crate::game_loop::helpers::{self, send_sm_to_client, send_to_client};
use crate::game_loop::moderation::punishment;
use crate::model::Player;
use crate::model::components::skills::SkillBook;
use crate::model::inventory::Inventory;
use crate::model::punishment::IllegalActionPunishment;
use crate::network::client_packets::combat::RequestAcquireSkill;
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::world::World;

/// `RequestAcquireSkillInfo`: the player clicked a skill in a trainer's window. The answer
/// shows its cost in SP and the items it needs.
///
/// Clan skills are only shown to the clan leader. The trainer must be close, except for a
/// GM.
pub(crate) fn handle_request_acquire_skill_info(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = RequestAcquireSkill::read(body) else {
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
        RequestAcquireSkill::CLASS => {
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
        RequestAcquireSkill::FISHING => {
            crate::game_loop::activities::fishing::fisherman::acquire_skill_info(
                world,
                client_id,
                pkt.skill_id,
                pkt.skill_level,
            );
        }
        RequestAcquireSkill::PLEDGE => {
            crate::game_loop::clans::handle_request_pledge_skill_info(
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
pub(crate) fn handle_request_acquire_skill(world: &mut World, client_id: u32, body: &[u8]) {
    let Some(pkt) = RequestAcquireSkill::read(body) else {
        return;
    };
    if !matches!(
        pkt.acquire_type,
        RequestAcquireSkill::CLASS | RequestAcquireSkill::FISHING | RequestAcquireSkill::PLEDGE
    ) {
        return;
    }
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    let (skill_id, skill_level) = (pkt.skill_id, pkt.skill_level);
    // Only a manipulated client sends such values.
    if !(1..=1000).contains(&skill_level) || skill_id < 1 {
        punishment::illegal_action(world, object_id, "Wrong Packet Data in Aquired Skill");
        return;
    }
    if pkt.acquire_type == RequestAcquireSkill::CLASS
        && !is_next_level(world, object_id, skill_id, skill_level)
    {
        return;
    }
    // Every skill type is learned at the last folk NPC, within reach.
    let Some(trainer_oid) = trainer::trainer_in_reach(world, object_id) else {
        return;
    };
    if pkt.acquire_type == RequestAcquireSkill::PLEDGE {
        crate::game_loop::clans::handle_learn_pledge_skill(world, client_id, skill_id, skill_level);
        return;
    }
    if world.data.skill_data.get(skill_id, skill_level).is_none() {
        tracing::warn!(
            "RequestAcquireSkill: player {object_id} is trying to learn a null skill Id: {skill_id} level: {skill_level}!"
        );
        return;
    }
    if pkt.acquire_type == RequestAcquireSkill::FISHING {
        fisherman::learn(
            world,
            client_id,
            object_id,
            trainer_oid,
            skill_id,
            skill_level,
        );
        return;
    }
    let Some(class_id) = trainer::learning_class(world, object_id) else {
        return;
    };
    let lesson = ClassLesson {
        client_id,
        object_id,
        trainer_oid,
        class_id,
    };
    learn_class_skill(world, &lesson, skill_id, skill_level);
}

/// Class skills are learned one level at a time. Otherwise a forged packet could skip
/// levels, with their SP and books, or lower an enchanted skill. A level that the player
/// already has is refused silently, because it may be a double click.
fn is_next_level(world: &mut World, object_id: i32, skill_id: i32, skill_level: i32) -> bool {
    let known_level = world
        .objects
        .get_component::<SkillBook>(&object_id)
        .and_then(|b| b.0.get(&skill_id).copied())
        .unwrap_or(0);
    if known_level != skill_level && known_level != skill_level - 1 {
        punishment::handle_illegal_player_action(
            world,
            object_id,
            &format!(
                "Player {object_id} is requesting skill Id: {skill_id} level {skill_level} while knowing level {known_level}!"
            ),
            IllegalActionPunishment::None,
        );
    }
    known_level == skill_level - 1
}

/// A player who learns class skills from a trainer.
struct ClassLesson {
    client_id: u32,
    object_id: i32,
    trainer_oid: i32,
    /// The class that the trainer window showed last. Its skills can be learned.
    class_id: i32,
}

impl ClassLesson {
    fn show_skill_list(&self, world: &mut World) {
        trainer::show_skill_list(
            world,
            self.client_id,
            self.object_id,
            self.trainer_oid,
            self.class_id,
        );
    }

    fn refuse(&self, world: &mut World, message_id: i16) {
        helpers::send_sm_bare_to_client(world, self.client_id, message_id);
        self.show_skill_list(world);
    }
}

fn learn_class_skill(world: &mut World, lesson: &ClassLesson, skill_id: i32, skill_level: i32) {
    let object_id = lesson.object_id;
    let Some(player) = helpers::player(world, object_id) else {
        return;
    };
    let Some(learn) = world
        .data
        .skill_trees
        .skill_learn(lesson.class_id, skill_id, skill_level)
        .cloned()
    else {
        return;
    };
    // The level is checked first, then the SP. Each has its own message.
    if learn.get_level > player.level {
        let report = format!(
            "Player {object_id}, level {} is requesting skill Id: {skill_id} level {skill_level} without having minimum required level, {}!",
            player.level, learn.get_level
        );
        helpers::send_message(
            world,
            lesson.client_id,
            "You do not meet the skill level requirements.",
        );
        punishment::handle_illegal_player_action(
            world,
            object_id,
            &report,
            IllegalActionPunishment::None,
        );
        return;
    }
    let level_up_sp =
        trainer::calculated_level_up_sp(world, learn.level_up_sp, player.class_id, lesson.class_id);
    if level_up_sp > 0 && level_up_sp > player.sp {
        lesson.refuse(world, sm_ids::YOU_DO_NOT_HAVE_ENOUGH_SP_TO_LEARN_THIS_SKILL);
        return;
    }

    // When `DivineInspirationSpBookNeeded` is off, Divine Inspiration costs no SP either.
    // The player must still have enough of them.
    let is_free = !world.cfg.character.divine_inspiration_sp_book_needed
        && skill_id == crate::data::skill_tree::DIVINE_INSPIRATION_SKILL_ID;
    let sp_cost = if is_free { 0 } else { level_up_sp };
    // Only Divine Inspiration (1405) needs items.
    if !is_free && !learn.required_items.is_empty() {
        // All items are checked before any is taken.
        let Some(inv) = world.objects.get_component::<Inventory>(&object_id) else {
            return;
        };
        let lacks = |&(item_id, count): &(i32, i64)| inv.count_of(item_id) < count;
        if learn.required_items.iter().any(lacks) {
            lesson.refuse(
                world,
                sm_ids::YOU_DO_NOT_HAVE_THE_NECESSARY_MATERIALS_OR_PREREQUISITES_TO_LEARN_THIS_SKILL,
            );
            return;
        }
        take_required_items(world, lesson, &learn.required_items);
    }

    add_learned_skill(world, object_id, (skill_id, skill_level), sp_cost);
    show_learned_skill(world, lesson, skill_id, skill_level);
}

fn take_required_items(world: &mut World, lesson: &ClassLesson, items: &[(i32, i64)]) {
    for &(item_id, count) in items {
        if !inventory::take_items(world, lesson.client_id, lesson.object_id, item_id, count) {
            continue;
        }
        let item_name = SmParam::ItemName(item_id);
        if count > 1 {
            send_sm_to_client(
                world,
                lesson.client_id,
                sm_ids::S2_S1_HAS_DISAPPEARED,
                &[item_name, SmParam::Long(count)],
            );
        } else {
            send_sm_to_client(
                world,
                lesson.client_id,
                sm_ids::S1_HAS_DISAPPEARED,
                &[item_name],
            );
        }
    }
}

fn add_learned_skill(
    world: &mut World,
    object_id: i32,
    (skill_id, skill_level): (i32, i32),
    sp_cost: i64,
) {
    if let Some(player) = world.objects.get_component_mut::<Player>(&object_id) {
        player.sp -= sp_cost;
    }
    if let Some(book) = world.objects.get_component_mut::<SkillBook>(&object_id) {
        // Saved with the next save of the character.
        book.0.insert(skill_id, skill_level);
    }
    // A new passive skill works at once.
    crate::game_loop::stats::passive_skills::recompute_conditioned_passives(world, object_id);
    if sp_cost > 0 {
        player_info::send_user_info(world, object_id);
    }
}

fn show_learned_skill(world: &mut World, lesson: &ClassLesson, skill_id: i32, skill_level: i32) {
    let &ClassLesson {
        client_id,
        object_id,
        ..
    } = lesson;
    send_sm_to_client(
        world,
        client_id,
        sm_ids::YOU_HAVE_EARNED_S1_2,
        &[SmParam::SkillName {
            id: skill_id,
            level: skill_level,
        }],
    );
    refresh_skill_list(world, object_id);
    // Shortcuts to the skill get its new level.
    crate::game_loop::client::shortcuts::update_skill_shortcuts(
        world,
        object_id,
        skill_id,
        skill_level,
    );
    lesson.show_skill_list(world);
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
