//! The Fisherman NPC (CT_0 `Fisherman.onBypassFeedback`): the fishing skill
//! list and the Fishing Championship pages, and the `FISHING` type of
//! `RequestAcquireSkill` / `RequestAcquireSkillInfo` it feeds.

use crate::game_loop::character::inventory;
use crate::game_loop::helpers::send_npc_html;
use crate::game_loop::helpers::{
    player_name_or_empty, send_message, send_sm_bare_to_client, send_sm_to_client, send_to_client,
};
use crate::model::Player;
use crate::model::components::skills::SkillBook;
use crate::network::enter_world::{AcquireSkillRow, acquire_skill_list, acquire_skill_type};
use crate::network::server_packets::{self as sp, SmParam, sm_ids};
use crate::world::World;

use super::championship;

/// The Fisherman's own bypass verbs; `false` hands the command on to the
/// generic NPC handlers (Java's `super.onBypassFeedback`).
pub(crate) fn npc_bypass(
    world: &mut World,
    client_id: u32,
    player: i32,
    npc_oid: i32,
    command: &str,
) -> bool {
    if !is_fisherman(world, npc_oid) {
        return false;
    }
    if command.eq_ignore_ascii_case("FishSkillList") {
        show_fish_skill_list(world, client_id, player);
    } else if command.starts_with("FishingChampionship") {
        if world.cfg.general.alt_fish_championship_enabled {
            championship::show_champ_screen(world, player, npc_oid);
        } else {
            send_page(world, client_id, player, npc_oid, "no_fish_event001.htm");
        }
    } else if command.starts_with("FishingReward") {
        if !world.cfg.general.alt_fish_championship_enabled {
            send_page(world, client_id, player, npc_oid, "no_fish_event001.htm");
        } else if world
            .fish_championship
            .is_winner(&player_name_or_empty(world, player))
        {
            championship::get_reward(world, player);
        } else {
            send_page(
                world,
                client_id,
                player,
                npc_oid,
                "no_fish_event_reward001.htm",
            );
        }
    } else {
        return false;
    }
    true
}

fn is_fisherman(world: &World, npc_oid: i32) -> bool {
    crate::game_loop::npc::npc_template(world, npc_oid).is_some_and(|t| t.type_name == "Fisherman")
}

/// `Fisherman.sendHtml`: a championship page under the Fisherman's id.
fn send_page(world: &World, client_id: u32, player: i32, npc_oid: i32, file: &str) {
    let html = crate::data::htm_cache::read_htm_for(
        world,
        player,
        format!("{}data/html/fisherman/championship/{file}", world.data.root),
    )
    .unwrap_or_default();
    send_npc_html(world, client_id, npc_oid, &html);
}

/// Java `Fisherman.showFishSkillList`.
pub(crate) fn show_fish_skill_list(world: &mut World, client_id: u32, player: i32) {
    let Some((race, level)) = world
        .objects
        .get_component::<Player>(&player)
        .map(|p| (p.race, p.level))
    else {
        return;
    };
    let known = world
        .objects
        .get_component::<SkillBook>(&player)
        .map(|b| b.0.clone())
        .unwrap_or_default();
    let rows: Vec<AcquireSkillRow> = world
        .data
        .skill_trees
        .available_fishing_skills(crate::enums::Race::from_ordinal(race), level, &known)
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
            sp_cost: s.level_up_sp.min(i64::from(i32::MAX)) as i32,
            requirements: 1,
        })
        .collect();
    if let Some(list) = acquire_skill_list(acquire_skill_type::FISHING, &rows) {
        send_to_client(world, client_id, list);
        return;
    }
    let min_level = world
        .data
        .skill_trees
        .min_level_for_new_fishing_skill(level);
    if min_level > 0 {
        send_sm_to_client(
            world,
            client_id,
            sm_ids::YOU_DO_NOT_HAVE_ANY_FURTHER_SKILLS_TO_LEARN_COME_BACK_WHEN_YOU_HAVE_REACHED_LEVEL_S1,
            &[SmParam::Int(min_level)],
        );
    } else {
        send_sm_bare_to_client(world, client_id, sm_ids::THERE_ARE_NO_OTHER_SKILLS_TO_LEARN);
    }
}

/// `RequestAcquireSkill.showSkillList` after a fishing learn: the fishing
/// list at a Fisherman, the class list at any other trainer.
fn show_skill_list_after_learn(world: &mut World, client_id: u32, player: i32, trainer: i32) {
    if is_fisherman(world, trainer) {
        show_fish_skill_list(world, client_id, player);
    } else if let Some(learning) = crate::game_loop::skills::trainer::learning_class(world, player)
    {
        crate::game_loop::skills::trainer::show_skill_list(
            world, client_id, player, trainer, learning,
        );
    }
}

/// `RequestAcquireSkillInfo`, `FISHING`: the entry's SP and items.
pub(crate) fn acquire_skill_info(world: &World, client_id: u32, skill_id: i32, skill_level: i32) {
    let Some(learn) = world.data.skill_trees.fishing_skill(skill_id, skill_level) else {
        return;
    };
    send_to_client(
        world,
        client_id,
        sp::acquire_skill_info(
            learn.skill_id,
            learn.skill_level,
            learn.level_up_sp.min(i64::from(i32::MAX)) as i32,
            acquire_skill_type::FISHING,
            &learn.required_items,
        ),
    );
}

/// `RequestAcquireSkill`, `FISHING`: `checkPlayerSkill` then `giveSkill`.
/// The caller has checked the packet data, the trainer and the skill.
///
/// Two checks CT_0 does not make: the skill must be the next level of what
/// the player knows (as for class skills), and the entry's race must be the
/// player's (Expand Dwarven Craft is Dwarven only, but Java teaches any
/// fishing entry a forged packet names).
pub(crate) fn learn(
    world: &mut World,
    client_id: u32,
    player: i32,
    trainer: i32,
    skill_id: i32,
    skill_level: i32,
) {
    let Some(learn) = world
        .data
        .skill_trees
        .fishing_skill(skill_id, skill_level)
        .cloned()
    else {
        return;
    };
    let Some((race, level, sp)) = world
        .objects
        .get_component::<Player>(&player)
        .map(|p| (p.race, p.level, p.sp))
    else {
        return;
    };
    let known_level = world
        .objects
        .get_component::<SkillBook>(&player)
        .and_then(|b| b.0.get(&skill_id).copied())
        .unwrap_or(0);
    if known_level == skill_level {
        return;
    }
    if known_level != skill_level - 1 || !learn.allows_race(crate::enums::Race::from_ordinal(race))
    {
        crate::game_loop::moderation::punishment::handle_illegal_player_action(
            world,
            player,
            &format!(
                "Player {player} is requesting fishing skill Id: {skill_id} level {skill_level} while knowing level {known_level}!"
            ),
            crate::model::punishment::IllegalActionPunishment::None,
        );
        return;
    }
    if learn.get_level > level {
        send_message(
            world,
            client_id,
            "You do not meet the skill level requirements.",
        );
        crate::game_loop::moderation::punishment::handle_illegal_player_action(
            world,
            player,
            &format!(
                "Player {player}, level {level} is requesting skill Id: {skill_id} level {skill_level} without having minimum required level, {}!",
                learn.get_level
            ),
            crate::model::punishment::IllegalActionPunishment::None,
        );
        return;
    }
    if learn.level_up_sp > 0 && learn.level_up_sp > sp {
        send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_DO_NOT_HAVE_ENOUGH_SP_TO_LEARN_THIS_SKILL,
        );
        show_skill_list_after_learn(world, client_id, player, trainer);
        return;
    }
    let book = world
        .objects
        .get_component::<SkillBook>(&player)
        .map(|b| b.0.clone())
        .unwrap_or_default();
    if learn
        .pre_req_skills
        .iter()
        .any(|&(id, lvl)| book.get(&id).copied().unwrap_or(0) < lvl)
    {
        send_sm_bare_to_client(
            world,
            client_id,
            sm_ids::YOU_DO_NOT_HAVE_THE_NECESSARY_MATERIALS_OR_PREREQUISITES_TO_LEARN_THIS_SKILL,
        );
        return;
    }
    if !learn.required_items.is_empty() {
        let short = world
            .objects
            .get_component::<crate::model::inventory::Inventory>(&player)
            .is_none_or(|inv| {
                learn
                    .required_items
                    .iter()
                    .any(|&(item_id, count)| inv.count_of(item_id) < count)
            });
        if short {
            send_sm_bare_to_client(
                world,
                client_id,
                sm_ids::YOU_DO_NOT_HAVE_THE_NECESSARY_MATERIALS_OR_PREREQUISITES_TO_LEARN_THIS_SKILL,
            );
            show_skill_list_after_learn(world, client_id, player, trainer);
            return;
        }
        // `destroyItemByItemId(FEE, …, sendMessage = true)`.
        for &(item_id, count) in &learn.required_items {
            if !inventory::take_items(world, client_id, player, item_id, count) {
                continue;
            }
            if count > 1 {
                send_sm_to_client(
                    world,
                    client_id,
                    sm_ids::S2_S1_HAS_DISAPPEARED,
                    &[SmParam::ItemName(item_id), SmParam::Long(count)],
                );
            } else {
                send_sm_to_client(
                    world,
                    client_id,
                    sm_ids::S1_HAS_DISAPPEARED,
                    &[SmParam::ItemName(item_id)],
                );
            }
        }
    }
    if learn.level_up_sp > 0 {
        if let Some(p) = world.objects.get_component_mut::<Player>(&player) {
            p.sp -= learn.level_up_sp;
        }
        crate::game_loop::character::player_info::send_user_info(world, player);
    }
    // `giveSkill`.
    send_sm_to_client(
        world,
        client_id,
        sm_ids::YOU_HAVE_EARNED_S1_2,
        &[SmParam::SkillName {
            id: skill_id,
            level: skill_level,
        }],
    );
    if let Some(book) = world.objects.get_component_mut::<SkillBook>(&player) {
        book.0.insert(skill_id, skill_level);
    }
    crate::game_loop::stats::passive_skills::recompute_conditioned_passives(world, player);
    crate::game_loop::admin::refresh_skill_list(world, player);
    crate::game_loop::client::shortcuts::update_skill_shortcuts(
        world,
        player,
        skill_id,
        skill_level,
    );
    show_skill_list_after_learn(world, client_id, player, trainer);
    if (1368..=1372).contains(&skill_id)
        && let Some(v) = crate::model::PlayerView::of_world(world, player)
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
