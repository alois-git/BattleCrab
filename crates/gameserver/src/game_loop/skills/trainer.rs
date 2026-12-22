//! The class-skill trainer, ported from CT_0 Interlude: the `SkillList` bypass
//! handler, `Folk.showSkillList` (the `AcquireSkillList` window) and the
//! learning class that `RequestAcquireSkill(Info)` learn from.
//!
//! With `AltGameSkillLearn` a trainer also teaches the skills of the other
//! classes it trains, for twice the SP (three times across fighter and mage),
//! and the bypass without a class id opens a class picker.

use super::enchant::{can_teach, is_folk, show_no_teach_html};
use crate::game_loop::helpers::{
    class_level, send_action_failed, send_message, send_sm_bare_to_client, send_sm_to_client,
    send_to_client,
};
use crate::model::Player;
use crate::model::components::player::LastFolkNpc;
use crate::model::components::skills::{LearningClass, SkillBook};
use crate::model::player_class;
use crate::network::enter_world::{AcquireSkillRow, acquire_skill_list, acquire_skill_type};
use crate::network::server_packets::{self, SmParam, sm_ids};
use crate::world::World;

/// Java `player.getLearningClass()`: the class the trainer window last listed,
/// the player's own class until then.
pub(crate) fn learning_class(world: &World, object_id: i32) -> Option<i32> {
    if let Some(&LearningClass(class_id)) = world.objects.get_component::<LearningClass>(&object_id)
    {
        return Some(class_id);
    }
    world
        .objects
        .get_component::<Player>(&object_id)
        .map(|p| p.class_id)
}

/// The subclass switch's `setLearningClass(getPlayerClass())`.
pub(crate) fn reset_learning_class(world: &mut World, object_id: i32) {
    world.objects.remove_component::<LearningClass>(&object_id);
}

/// Java `SkillLearn.getCalculatedLevelUpSp(playerClass, learningClass)`.
pub(crate) fn calculated_level_up_sp(
    world: &World,
    level_up_sp: i64,
    class_id: i32,
    learning_class_id: i32,
) -> i64 {
    if !world.cfg.character.alt_game_skill_learn || class_id == learning_class_id {
        return level_up_sp;
    }
    if player_class::is_mage(class_id) != player_class::is_mage(learning_class_id) {
        level_up_sp * 3
    } else {
        level_up_sp * 2
    }
}

/// The trainer both `RequestAcquireSkill` and `RequestAcquireSkillInfo` act
/// through: `player.getLastFolkNPC()`, any NPC, within
/// `INTERACTION_DISTANCE` unless the player is a GM.
pub(crate) fn trainer_in_reach(world: &World, object_id: i32) -> Option<i32> {
    let &LastFolkNpc(npc) = world.objects.get_component::<LastFolkNpc>(&object_id)?;
    crate::game_loop::npc::npc_template(world, npc)?;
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

/// Port of the `SkillList` bypass handler (`SkillList` or `SkillList <classId>`).
pub(crate) fn skill_list_bypass(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    npc_oid: i32,
    command: &str,
) {
    let Some(class_id) = world
        .objects
        .get_component::<Player>(&object_id)
        .map(|p| p.class_id)
    else {
        return;
    };
    if !world.cfg.character.alt_game_skill_learn {
        show_skill_list(world, client_id, object_id, npc_oid, class_id);
        return;
    }
    let id = command.get("SkillList".len()..).unwrap_or("").trim();
    if !id.is_empty() {
        // `PlayerClass.getPlayerClass(Integer.parseInt(id))`: anything else
        // throws, and the handler logs it.
        match id.parse::<i32>() {
            Ok(learning) if player_class::exists(learning) => {
                show_skill_list(world, client_id, object_id, npc_oid, learning);
            }
            _ => tracing::warn!("Exception in SkillList: bad class id [{id}]"),
        }
        return;
    }
    // `((Folk) target).getClassesToTeach()` throws for any other NPC.
    if !is_folk(world, npc_oid) {
        return;
    }
    show_class_picker(world, client_id, object_id, npc_oid, class_id);
}

/// The `AltGameSkillLearn` class picker of the `SkillList` bypass.
fn show_class_picker(world: &World, client_id: u32, object_id: i32, npc_oid: i32, class_id: i32) {
    let Some(npc_id) = crate::game_loop::npc::npc_template(world, npc_oid).map(|t| t.id) else {
        return;
    };
    let classes = world.data.skill_learn.classes_to_teach(npc_id);
    let own_class = classes
        .iter()
        .any(|&taught| is_same_or_child_class(world, taught, class_id));

    let mut text = String::from("<html><body><center>Skill learning:</center><br>");
    if !own_class {
        let char_type = if player_class::is_mage(class_id) {
            "fighter"
        } else {
            "mage"
        };
        // Java's text, its double space and missing space before "skills" included.
        text.push_str(&format!(
            "Skills of your class are the easiest to learn.<br>Skills of another class of your race are a little harder.<br>Skills for classes of another race are extremely difficult.<br>But the hardest of all to learn are the  {char_type}skills!<br>"
        ));
    }
    if classes.is_empty() {
        text.push_str("No Skills.<br>");
    } else {
        // Java walks up from the player's class until a pass lists something,
        // but a pass only differs from the last by its class-level bound.
        let mut count = 0;
        let mut class_check = Some(class_id);
        while count == 0 {
            let Some(check) = class_check else {
                break;
            };
            let check_level = class_level(world, check);
            for &taught in classes {
                if class_level(world, taught) > check_level {
                    continue;
                }
                if available_skill_rows(world, object_id, taught).is_empty() {
                    continue;
                }
                text.push_str(&format!(
                    "<a action=\"bypass -h npc_%objectId%_SkillList {taught}\">Learn {}'s class Skills</a><br>\n",
                    player_class::enum_name(taught)
                ));
                count += 1;
            }
            class_check = world.data.skill_trees.parent_class(check);
        }
    }
    text.push_str("</body></html>");
    let html = text.replace("%objectId%", &npc_oid.to_string());
    send_to_client(
        world,
        client_id,
        server_packets::npc_html_message(npc_oid, &html),
    );
    send_action_failed(world, client_id);
}

/// `PlayerClass.equalsOrChildOf(other)` over the skill-tree class parents.
fn is_same_or_child_class(world: &World, class_id: i32, other: i32) -> bool {
    let mut current = Some(class_id);
    for _ in 0..8 {
        let Some(c) = current else {
            return false;
        };
        if c == other {
            return true;
        }
        current = world.data.skill_trees.parent_class(c);
    }
    false
}

/// `getAvailableSkills(player, learningClass, false, false)` as the list rows
/// `Folk.showSkillList` sends: only skills the datapack defines, at the SP the
/// player pays for that class.
fn available_skill_rows(world: &World, object_id: i32, learning: i32) -> Vec<AcquireSkillRow> {
    let Some((class_id, level)) = world
        .objects
        .get_component::<Player>(&object_id)
        .map(|p| (p.class_id, p.level))
    else {
        return Vec::new();
    };
    let Some(book) = world.objects.get_component::<SkillBook>(&object_id) else {
        return Vec::new();
    };
    world
        .data
        .skill_trees
        .available_skills(learning, level, &book.0)
        .into_iter()
        .filter(|s| {
            world
                .data
                .skill_data
                .get(s.skill_id, s.skill_level)
                .is_some()
        })
        .map(|s| AcquireSkillRow {
            id: s.skill_id,
            next_level: s.skill_level,
            max_level: s.skill_level,
            sp_cost: calculated_level_up_sp(world, s.level_up_sp, class_id, learning)
                .min(i32::MAX as i64) as i32,
            requirements: 0,
        })
        .collect()
}

/// Port of `Folk.showSkillList(player, npc, playerClass)`: the trainer's
/// `AcquireSkillList` for `learning`, or why there is none. Records `learning`
/// as the class `RequestAcquireSkill` learns from.
pub(crate) fn show_skill_list(
    world: &mut World,
    client_id: u32,
    object_id: i32,
    npc_oid: i32,
    learning: i32,
) {
    if !can_teach(world, npc_oid, learning) {
        show_no_teach_html(world, client_id, npc_oid);
        return;
    }
    // Java's "My class list is empty" page sits behind `canTeach`, which an
    // empty class list never passes, so it cannot be reached.
    world
        .objects
        .add_components(&object_id, LearningClass(learning));
    let rows = available_skill_rows(world, object_id, learning);
    if let Some(list) = acquire_skill_list(acquire_skill_type::CLASS, &rows) {
        send_to_client(world, client_id, list);
        return;
    }
    let Some((class_id, level)) = world
        .objects
        .get_component::<Player>(&object_id)
        .map(|p| (p.class_id, p.level))
    else {
        return;
    };
    let min_level = world
        .data
        .skill_trees
        .min_level_for_new_skill(learning, level);
    if min_level > 0 {
        send_sm_to_client(
            world,
            client_id,
            sm_ids::YOU_DO_NOT_HAVE_ANY_FURTHER_SKILLS_TO_LEARN_COME_BACK_WHEN_YOU_HAVE_REACHED_LEVEL_S1,
            &[SmParam::Int(min_level)],
        );
    } else if class_level(world, class_id) == 1 {
        send_message(
            world,
            client_id,
            "There are no other skills to learn. Please come back after 2nd class change.",
        );
    } else {
        send_sm_bare_to_client(world, client_id, sm_ids::THERE_ARE_NO_OTHER_SKILLS_TO_LEARN);
        send_to_client(world, client_id, server_packets::acquire_skill_done());
    }
}
