//! Skill enchanting at a class master: the list of possible enchants, the details of one,
//! and the enchant itself.
//!
//! A character needs level 76 and the highest normal level of the skill. Each step costs SP
//! and XP and has a chance that depends on the character's level. The enchanted skill keeps
//! its level and gets a sub-level: 101-130 for route 1 and 141-170 for route 2.
//!
//! A failure resets the skill to its normal level. It costs no SP or XP, only the Secret
//! Book of Giants that the first step of a route needs.

use crate::data::enchant_skill_tree_data::EnchantSkillLearn;
use crate::game_loop::admin::refresh_skill_list;
use crate::game_loop::character::inventory;
use crate::game_loop::character::player_info::send_user_info;
use crate::game_loop::helpers::send_npc_html;
use crate::game_loop::helpers::{
    class_level, send_action_failed, send_message, send_sm_bare_to_client, send_sm_to_client,
    send_to_client,
};
use crate::model::Player;
use crate::model::components::player::LastFolkNpc;
use crate::model::components::skills::{Reuses, SkillBook, SkillEnchants};
use crate::model::punishment::IllegalActionPunishment;
use crate::network::server_packets::{self, EnchantSkillOffer, SmParam, sm_ids};
use crate::world::World;
use commons::network::PacketReader;

const MIN_ENCHANT_LEVEL: i32 = 76;

/// The first class id of the third classes (Duelist).
const FIRST_THIRD_CLASS_ID: i32 = 88;

/// The costs of a step that the character cannot take but `AltGameSkillLearn` allows.
const ALT_LEARN_SP: i64 = 10_000_000;
const ALT_LEARN_EXP: i64 = 100_000;
const ALT_LEARN_BASE_LEVEL: i32 = 1;

/// Secret Book of Giants. The first step of a route takes one if `EnchantSkillSpBookNeeded`
/// is on.
const SP_BOOK_ITEM_ID: i32 = 6622;

/// The NPC types that can teach enchanting.
const FOLK_TYPES: &[&str] = &[
    "Folk",
    "Merchant",
    "Warehouse",
    "Trainer",
    "Adventurer",
    "Doorman",
    "CastleDoorman",
    "ClanHallDoorman",
    "PetManager",
    "Teleporter",
    "ClanHallManager",
    "Fisherman",
];

/// Whether this is the first step of a route, which costs the Secret Book of Giants.
fn is_route_first_step(skill_level: i32) -> bool {
    skill_level == 101 || skill_level == 141
}

pub(super) fn is_folk(world: &World, npc_oid: i32) -> bool {
    crate::game_loop::npc::npc_template(world, npc_oid)
        .is_some_and(|t| FOLK_TYPES.contains(&t.type_name.as_str()))
}

/// Whether the NPC teaches this class. For a third class its second class counts.
pub(super) fn can_teach(world: &World, npc_oid: i32, class_id: i32) -> bool {
    let Some(npc_id) = crate::game_loop::npc::npc_template(world, npc_oid).map(|t| t.id) else {
        return false;
    };
    let taught = if class_level(world, class_id) == 3 {
        match world.data.skill_trees.parent_class(class_id) {
            Some(parent) => parent,
            None => return false,
        }
    } else {
        class_id
    };
    world.data.skill_learn.can_teach(npc_id, taught)
}

/// The trainer whom the player talked to last, if still close enough. A GM can be anywhere.
fn trainer_in_reach(world: &World, object_id: i32) -> Option<i32> {
    let &LastFolkNpc(npc) = world.objects.get_component::<LastFolkNpc>(&object_id)?;
    if !is_folk(world, npc) {
        return None;
    }
    let in_range = crate::geo::distance::within_3d(
        world,
        object_id,
        npc,
        crate::game_loop::combat::target::INTERACTION_DISTANCE,
    );
    let gm = world
        .objects
        .get_component::<Player>(&object_id)
        .is_some_and(|p| p.is_gm(&world.data));
    (in_range || gm).then_some(npc)
}

/// The level that is compared with the requirement of the next step: the sub-level of an
/// enchanted skill, otherwise its normal level.
fn known_level(world: &World, object_id: i32, skill_id: i32) -> Option<i32> {
    let level = world
        .objects
        .get_component::<SkillBook>(&object_id)?
        .0
        .get(&skill_id)
        .copied()?;
    let sub = world
        .objects
        .get_component::<SkillEnchants>(&object_id)
        .and_then(|e| e.0.get(&skill_id).copied())
        .unwrap_or(0);
    Some(if sub > 0 { sub } else { level })
}

/// The enchant steps that the character can take now.
fn available(world: &World, object_id: i32) -> Vec<EnchantSkillLearn> {
    let level = world
        .objects
        .get_component::<Player>(&object_id)
        .map_or(0, |p| p.level);
    world
        .data
        .enchant_skill_tree
        .available(level, |id| known_level(world, object_id, id))
        .into_iter()
        .cloned()
        .collect()
}

/// Whether the skill exists at this level. A level above 100 is a sub-level.
fn skill_exists(world: &World, skill_id: i32, level: i32) -> bool {
    let data = &world.data.skill_data;
    if level > 100 {
        data.get_enchanted(skill_id, data.max_level(skill_id), level)
            .is_some()
    } else {
        data.get(skill_id, level).is_some()
    }
}

fn read_request(ex_body: &[u8]) -> Option<(i32, i32)> {
    let mut r = PacketReader::new(ex_body);
    Some((r.read_i32()?, r.read_i32()?))
}

/// Only a trainer opens the enchant window.
pub(crate) fn show_enchant_skill_list_bypass(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    npc_oid: i32,
) {
    if is_folk(world, npc_oid) {
        show_enchant_skill_list(world, client_id, object_id, npc_oid);
    }
}

/// Shows the list of skills that can be enchanted. It is shown again after every attempt.
pub(crate) fn show_enchant_skill_list(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    npc_oid: i32,
) {
    let Some((class_id, level)) = world
        .objects
        .get_component::<Player>(&object_id)
        .map(|p| (p.class_id, p.level))
    else {
        return;
    };
    if !can_teach(world, npc_oid, class_id) {
        show_no_teach_html(world, client_id, npc_oid);
        return;
    }
    if class_level(world, class_id) < 3 {
        send_npc_html(
            world,
            client_id,
            npc_oid,
            "<html><body>You must have 3rd class change quest completed.</body></html>",
        );
        return;
    }

    let offers: Vec<EnchantSkillOffer> = available(world, object_id)
        .into_iter()
        .filter(|s| skill_exists(world, s.id, s.level))
        .map(|s| EnchantSkillOffer {
            skill_id: s.id,
            next_level: s.level,
            sp: s.sp,
            exp: s.exp,
        })
        .collect();
    if offers.is_empty() {
        send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::THERE_IS_NO_SKILL_THAT_ENABLES_ENCHANT,
        );
        if level < 74 {
            send_sm_to_client(
                world,
                client_id,
                sm_ids::YOU_DO_NOT_HAVE_ANY_FURTHER_SKILLS_TO_LEARN_COME_BACK_WHEN_YOU_HAVE_REACHED_LEVEL_S1,
                &[SmParam::Int(74)],
            );
        } else {
            send_sm_bare_to_client(world, client_id, sm_ids::THERE_ARE_NO_OTHER_SKILLS_TO_LEARN);
        }
        send_to_client(world, client_id, server_packets::acquire_skill_done());
    } else {
        send_to_client(
            world,
            client_id,
            server_packets::ex_enchant_skill_list(&offers),
        );
    }
    send_action_failed(world, client_id);
}

/// Shows the trainer's own page for a class it does not teach, or a general one.
pub(super) fn show_no_teach_html(world: &World, client_id: u32, npc_oid: i32) {
    let Some((npc_id, type_name)) =
        crate::game_loop::npc::npc_template(world, npc_oid).map(|t| (t.id, t.type_name.clone()))
    else {
        return;
    };
    let root = &world.data.root;
    let read = |path: String| crate::data::htm_cache::read_htm_for_client(world, client_id, path);
    let html = match type_name.as_str() {
        "Warehouse" => read(format!("{root}data/html/warehouse/{npc_id}-noteach.htm")),
        "Trainer" => read(format!("{root}data/html/trainer/{npc_id}-noteach.htm")).or_else(|| {
            read(format!(
                "{root}data/scripts/ai/others/HealerTrainer/{npc_id}-noteach.html"
            ))
        }),
        _ => None,
    };
    let html = match html {
        Some(html) => html.replace("%objectId%", &npc_oid.to_string()),
        None => {
            tracing::warn!("Npc {npc_id} missing noTeach html!");
            "<html><body>I cannot teach you any skills.<br>You must find your current class teachers.</body></html>".to_string()
        }
    };
    send_npc_html(world, client_id, npc_oid, &html);
}

/// `RequestExEnchantSkillInfo`: the player wants to see the details of one enchant step.
/// Every refusal is silent.
pub(crate) fn handle_request_enchant_skill_info(world: &mut World, client_id: u32, ex_body: &[u8]) {
    let Some((skill_id, skill_level)) = read_request(ex_body) else {
        return;
    };
    if skill_id <= 0 || skill_level <= 0 {
        return;
    }
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    let Some((class_id, level)) = world
        .objects
        .get_component::<Player>(&object_id)
        .map(|p| (p.class_id, p.level))
    else {
        return;
    };
    if level < MIN_ENCHANT_LEVEL {
        return;
    }
    let Some(trainer) = trainer_in_reach(world, object_id) else {
        return;
    };
    if !skill_exists(world, skill_id, skill_level) {
        return;
    }
    if !can_teach(world, trainer, class_id) {
        return;
    }
    // The character must be able to take this step now.
    let Some(step) = available(world, object_id)
        .into_iter()
        .find(|s| s.id == skill_id && s.level == skill_level)
    else {
        return;
    };
    let mut requirements = Vec::new();
    if world.cfg.character.enchant_skill_sp_book_needed && is_route_first_step(skill_level) {
        requirements.push((4, SP_BOOK_ITEM_ID, 1, 0));
    }
    send_to_client(
        world,
        client_id,
        server_packets::ex_enchant_skill_info(
            skill_id,
            skill_level,
            step.sp,
            step.exp,
            step.rate_for(level) as i32,
            &requirements,
        ),
    );
}

/// `RequestExEnchantSkill`: the player pays for one enchant step and tries it.
pub(crate) fn handle_request_enchant_skill(world: &mut World, client_id: u32, ex_body: &[u8]) {
    let Some((skill_id, skill_level)) = read_request(ex_body) else {
        return;
    };
    if !crate::game_loop::client::flood::gate(
        world,
        client_id,
        crate::config::flood_protector::FloodAction::PlayerAction,
    ) {
        return;
    }
    let Some(object_id) = world.player_oid(client_id) else {
        return;
    };
    let Some(trainer) = trainer_in_reach(world, object_id) else {
        return;
    };
    if known_level(world, object_id, skill_id).unwrap_or(0) >= skill_level {
        return;
    }
    let Some((class_id, level, exp, sp)) = world
        .objects
        .get_component::<Player>(&object_id)
        .map(|p| (p.class_id, p.level, p.exp, p.sp))
    else {
        return;
    };
    if class_id < FIRST_THIRD_CLASS_ID || level < MIN_ENCHANT_LEVEL {
        return;
    }

    // The client only offers steps that the character can take at this trainer. Any other
    // request is forged, and the player is kicked.
    let step = if skill_exists(world, skill_id, skill_level) && can_teach(world, trainer, class_id)
    {
        available(world, object_id)
            .into_iter()
            .find(|s| s.id == skill_id && s.level == skill_level)
    } else {
        None
    };
    let (required_sp, required_exp, rate, base_level) = match step {
        Some(step) => (
            step.sp as i64,
            step.exp as i64,
            step.rate_for(level) as i32,
            step.base_level,
        ),
        // `AltGameSkillLearn` allows any other step too, but it always fails.
        None if world.cfg.character.alt_game_skill_learn => {
            (ALT_LEARN_SP, ALT_LEARN_EXP, 0, ALT_LEARN_BASE_LEVEL)
        }
        None => {
            let name = world
                .objects
                .get_component::<Player>(&object_id)
                .map(|p| p.name.clone())
                .unwrap_or_default();
            send_message(
                world,
                client_id,
                "You are trying to learn skill that you can't...",
            );
            crate::game_loop::moderation::punishment::handle_illegal_player_action(
                world,
                object_id,
                &format!("{name} tried to learn skill that he can't!!!"),
                IllegalActionPunishment::Kick,
            );
            return;
        }
    };

    // SP first, then XP, which may not take the character below the start of its level,
    // then the book.
    if sp < required_sp {
        send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_DO_NOT_HAVE_ENOUGH_SP_TO_ENCHANT_THAT_SKILL,
        );
        return;
    }
    if exp < required_exp || exp - required_exp < world.data.experience.exp_for_level(level) {
        send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_DO_NOT_HAVE_ENOUGH_EXPERIENCE_EXP_TO_ENCHANT_THAT_SKILL,
        );
        return;
    }
    let mut book_used = false;
    if world.cfg.character.enchant_skill_sp_book_needed && is_route_first_step(skill_level) {
        let has_book = world
            .objects
            .get_component::<crate::model::inventory::Inventory>(&object_id)
            .is_some_and(|inv| inv.count_of(SP_BOOK_ITEM_ID) > 0);
        if !has_book {
            send_sm_bare_to_client(
                world,
                client_id,
                sm_ids::YOU_DO_NOT_HAVE_ALL_OF_THE_ITEMS_NEEDED_TO_ENCHANT_THAT_SKILL,
            );
            return;
        }
        // The book is lost even if the enchant fails.
        if inventory::take_items(world, client_id, object_id, SP_BOOK_ITEM_ID, 1) {
            book_used = true;
            send_sm_to_client(
                world,
                client_id,
                sm_ids::S1_HAS_DISAPPEARED,
                &[SmParam::ItemName(SP_BOOK_ITEM_ID)],
            );
        }
    }

    let success = world.roll(100) < rate;
    if world.cfg.general.log_skill_enchants {
        let char_name = world
            .objects
            .get_component::<Player>(&object_id)
            .map(|p| p.name.clone());
        commons::audit::record(
            commons::audit::Category::Enchant,
            serde_json::json!({
                "kind": "skill",
                "result": if success { "success" } else { "fail" },
                "char_name": char_name,
                "oid": object_id,
                "skill_id": skill_id,
                "skill_level": skill_level,
                "spb": book_used,
                "rate": rate,
            }),
        );
    }

    let previous_sub = world
        .objects
        .get_component::<SkillEnchants>(&object_id)
        .and_then(|e| e.0.get(&skill_id).copied())
        .unwrap_or(0);
    // The shortcuts move to the new level, or after a failure to the base level.
    let shortcut_level = if success {
        let top_level = world.data.skill_data.max_level(skill_id);
        set_skill(world, object_id, skill_id, top_level, skill_level);
        send_sm_to_client(
            world,
            client_id,
            sm_ids::YOUR_EXPERIENCE_HAS_DECREASED_BY_S1,
            &[SmParam::Long(required_exp)],
        );
        send_sm_to_client(
            world,
            client_id,
            sm_ids::YOUR_SP_HAS_DECREASED_BY_S1,
            &[SmParam::Long(required_sp)],
        );
        crate::game_loop::combat::death::remove_exp_and_sp(
            world,
            object_id,
            required_exp,
            required_sp,
        );
        send_sm_to_client(
            world,
            client_id,
            sm_ids::SKILL_ENCHANT_WAS_SUCCESSFUL_S1_HAS_BEEN_ENCHANTED,
            &[SmParam::SkillName {
                id: skill_id,
                level: 1,
            }],
        );
        skill_level
    } else {
        // A failure takes no SP or XP, and the skill goes back to its normal level. With
        // `AltGameSkillLearn` the requested level may be a normal one, or may not exist.
        // Then the skill stays as it is.
        if skill_level > 100 {
            if !skill_exists(world, skill_id, skill_level) {
                return;
            }
            set_skill(world, object_id, skill_id, base_level, 0);
            refresh_skill_list(world, object_id);
        } else if world.data.skill_data.get(skill_id, skill_level).is_none() {
            return;
        }
        send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::SKILL_ENCHANT_FAILED_THE_SKILL_WILL_BE_INITIALIZED,
        );
        if skill_level > 100 {
            base_level
        } else {
            skill_level
        }
    };
    // The other level of a passive skill can have other bonuses. Boost HP for example adds
    // maximum CP on route 2.
    crate::game_loop::stats::passive_skills::recompute_conditioned_passives(world, object_id);
    let new_sub = if success { skill_level } else { 0 };
    if new_sub != previous_sub {
        orphan_reuse(world, object_id, skill_id, shortcut_level);
    }

    show_enchant_skill_list(world, client_id, object_id, trainer);
    send_user_info(world, object_id);
    refresh_skill_list(world, object_id);
    super::super::client::shortcuts::update_skill_shortcuts(
        world,
        object_id,
        skill_id,
        shortcut_level,
    );
}

/// Stores the level of the skill and its enchant sub-level, 0 if it is not enchanted.
fn set_skill(world: &mut World, object_id: i32, skill_id: i32, level: i32, sub_level: i32) {
    if let Some(book) = world.objects.get_component_mut::<SkillBook>(&object_id) {
        book.0.insert(skill_id, level);
    }
    match world.objects.get_component_mut::<SkillEnchants>(&object_id) {
        Some(enchants) if sub_level > 0 => {
            enchants.0.insert(skill_id, sub_level);
        }
        Some(enchants) => {
            enchants.0.remove(&skill_id);
        }
        None if sub_level > 0 => {
            let mut enchants = SkillEnchants::default();
            enchants.0.insert(skill_id, sub_level);
            world.objects.add_components(&object_id, enchants);
        }
        None => {}
    }
}

/// A changed enchant level ends the running cooldown of the skill.
fn orphan_reuse(world: &mut World, object_id: i32, skill_id: i32, level: i32) {
    let key = world
        .data
        .skill_data
        .get(skill_id, level)
        .map_or(skill_id, |s| s.reuse_key());
    if let Some(reuses) = world.objects.get_component_mut::<Reuses>(&object_id) {
        reuses.0.remove(&key);
    }
}
