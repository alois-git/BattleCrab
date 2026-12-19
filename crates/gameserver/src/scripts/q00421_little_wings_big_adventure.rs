//! Little Wing's Big Adventure (421) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00421_LittleWingsBigAdventure/Q00421_LittleWingsBigAdventure.java`.
//!
//! A level-45 player with exactly one Dragonflute whose hatchling is level 55
//! takes Mimyu's four Fairy Leaves to the four fairy trees. Only the bound
//! hatchling's hits count, and past each tree's hit threshold a lucky hit
//! takes a leaf. With all four trees done, Mimyu turns the flute into a
//! strider bugle that keeps the hatchling's name, level and experience.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const CRONOS: i32 = 30610;
const MIMYU: i32 = 30747;
// Monsters
const TREE_OF_WIND: i32 = 27185;
const TREE_OF_ABYSS: i32 = 27188;
const SOUL_OF_TREE_GUARDIAN: i32 = 27189;
const TREES: [i32; 4] = [27185, 27186, 27187, 27188];
// Item
const FAIRY_LEAF: i32 = 4325;
// Skills
const CURSE_OF_MYMYU: i32 = 4167;
const DRYAD_ROOT: i32 = 1201;
const VENOMOUS_POISON: i32 = 4243;
/// The Dragonflutes of Wind, Star and Twilight; each strider bugle is the
/// flute's id + 922.
const FLUTES: [i32; 3] = [3500, 3501, 3502];
const BUGLE_OFFSET: i32 = 922;
const MIN_LEVEL: i32 = 45;
const MIN_HATCHLING_LEVEL: i32 = 55;
/// `iCond` once all four trees took their leaf (3 | 4 | 8 | 16 | 32).
const ALL_TREES_DONE: i32 = 63;
// Trees of wind, star, twilight and abyss.
const MIN_HITS: [i32; 4] = [270, 400, 150, 270];
const LEAF_CHANCES: [i32; 4] = [3, 2, 2, 2];
const DRUNK_MESSAGES: [&str; 4] = [
    "Hey, you've already drunk the essence of wind!",
    "Hey, you've already drunk the essence of a star!",
    "Hey, you've already drunk the essence of dusk!",
    "Hey, you've already drunk the essence of the abyss!",
];

pub struct Q00421LittleWingsBigAdventure;

fn flute_count(ctx: &QuestCtx) -> i64 {
    FLUTES.iter().map(|&f| ctx.quest_items_count(f)).sum()
}

/// The first flute (by id, then Java's first instance) whose hatchling is
/// level 55 or more: `(flute id, its object id)`.
fn grown_flute(ctx: &QuestCtx) -> Option<(i32, i32)> {
    FLUTES.iter().find_map(|&flute| {
        let level = ctx.item_enchant_level(flute)?;
        (level >= MIN_HATCHLING_LEVEL).then_some((flute, ctx.item_object_id(flute)?))
    })
}

/// Whether the summoned pet is the hatchling the quest was bound to.
fn bound_pet_out(ctx: &QuestCtx) -> bool {
    ctx.pet_control_object_id() == Some(ctx.get_int("summonOid"))
}

impl QuestScript for Q00421LittleWingsBigAdventure {
    fn id(&self) -> i32 {
        421
    }

    fn name(&self) -> &'static str {
        "Q00421_LittleWingsBigAdventure"
    }

    fn description(&self) -> &'static str {
        "Little Wing's Big Adventure"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00421_LittleWingsBigAdventure"
    }

    fn start_npcs(&self) -> &[i32] {
        &[CRONOS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[CRONOS, MIMYU]
    }

    fn kill_npcs(&self) -> &[i32] {
        &TREES
    }

    fn attack_npcs(&self) -> &[i32] {
        &TREES
    }

    fn quest_items(&self) -> &[i32] {
        &[FAIRY_LEAF]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30610-06.htm" => {
                if flute_count(ctx) == 1
                    && let Some((_, flute_oid)) = grown_flute(ctx)
                {
                    ctx.start_quest();
                    ctx.set_var("iCond", "1");
                    ctx.set_var("summonOid", flute_oid.to_string());
                    return Some("30610-05.htm".into());
                }
                // More than one flute, or the hatchling is too young.
                ctx.exit_quest(true, false);
            }
            "30747-02.htm" => {
                if ctx.has_summon() {
                    htmltext = if bound_pet_out(ctx) { "30747-04.htm" } else { "30747-03.htm" }.into();
                }
            }
            "30747-05.htm" => {
                if !bound_pet_out(ctx) {
                    htmltext = "30747-06.htm".into();
                } else {
                    ctx.set_cond(2, true);
                    ctx.set_var("iCond", "3");
                    ctx.give_items(FAIRY_LEAF, 4);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            // Cronos' pages, from either NPC (CT_0 checks no NPC here).
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30610-01.htm"
                } else if flute_count(ctx) != 1 {
                    "30610-02.htm"
                } else if grown_flute(ctx).is_some() {
                    "30610-04.htm"
                } else {
                    "30610-03.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                CRONOS => htmltext = "30610-07.htm".into(),
                MIMYU => {
                    if let Some(page) = mimyu_talk(ctx) {
                        htmltext = page.into();
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        // The guardian ghosts scream whatever the attacker's quest state.
        for ghost in ctx.live_minions(npc) {
            if ctx.roll(100) < 1 {
                ctx.broadcast_npc_text(ghost, "We must protect the fairy tree!");
            }
        }
        let player = ctx.player;
        if ctx.has_qs() && ctx.is_cond(2) {
            if ctx.attack_is_summon() {
                pet_hits_tree(ctx);
            } else if ctx.roll(100) < 30 {
                ctx.npc_cast(npc, player, VENOMOUS_POISON, 1);
            }
        } else if ctx.npc_hp_ratio() < 0.67 && ctx.roll(100) < 30 {
            ctx.npc_cast(npc, player, VENOMOUS_POISON, 1);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let original_killer = ctx.killing_playable();
        let npc = ctx.npc;
        let Some((x, y, z)) = ctx.npc_xyz(npc) else {
            return;
        };
        // 20 guardian ghosts on the killer; the first one poisons it.
        for i in 0..20 {
            let heading = ctx.roll(65536);
            let Some(ghost) = ctx.add_spawn(SOUL_OF_TREE_GUARDIAN, x, y, z, heading, true, 300_000) else {
                continue;
            };
            if i == 0 {
                ctx.npc_cast(ghost, original_killer, VENOMOUS_POISON, 1);
            }
            ctx.npc_attack(ghost, original_killer);
        }
    }
}

/// A pet hit on a tree at cond 2.
fn pet_hits_tree(ctx: &mut QuestCtx) {
    let npc = ctx.npc;
    let player = ctx.player;
    let index = (ctx.npc_id - TREE_OF_WIND) as usize;
    let id_mask = 1 << (ctx.npc_id - 27182 - 1);
    let i_cond = ctx.get_int("iCond");
    if (i_cond | id_mask) == i_cond {
        let message = match ctx.roll(3) {
            0 => "Why do you bother me again?",
            1 => DRUNK_MESSAGES[index],
            _ => "Leave now, before you incur the wrath of the guardian ghost...",
        };
        ctx.npc_say_text(message);
        return;
    }
    // Only the bound hatchling's hits count; the leaf goes past the threshold.
    if !bound_pet_out(ctx) {
        return;
    }
    let hits = ctx.get_int("hits") + 1;
    ctx.set_var("hits", hits.to_string());
    if hits < MIN_HITS[index] {
        if ctx.npc_id == TREE_OF_ABYSS && ctx.roll(100) < 2 {
            ctx.npc_cast(npc, player, DRYAD_ROOT, 33);
        }
    } else if ctx.roll(100) < LEAF_CHANCES[index] && ctx.has_quest_items(&[FAIRY_LEAF]) {
        ctx.set_var("iCond", (i_cond | id_mask).to_string());
        ctx.unset("hits");
        ctx.npc_say_text("Give me a Fairy Leaf...!");
        ctx.take_items(FAIRY_LEAF, 1);
        if ctx.get_int("iCond") == ALL_TREES_DONE {
            ctx.set_cond(3, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
        }
    }
}

/// Mimyu's pages for a started quest, by `iCond`.
fn mimyu_talk(ctx: &mut QuestCtx) -> Option<&'static str> {
    let id = ctx.get_int("iCond");
    match id {
        1 => {
            ctx.set_var("iCond", "2");
            Some("30747-01.htm")
        }
        2 => Some(if !ctx.has_summon() {
            "30747-02.htm"
        } else if bound_pet_out(ctx) {
            "30747-04.htm"
        } else {
            "30747-03.htm"
        }),
        3 => Some("30747-07.htm"),
        4..=62 => Some("30747-11.htm"),
        // All trees done: Mimyu meets the hatchling.
        ALL_TREES_DONE => {
            if !ctx.has_summon() {
                return Some("30747-12.htm");
            }
            if !bound_pet_out(ctx) {
                return Some("30747-14.htm");
            }
            ctx.set_var("iCond", "100");
            Some("30747-13.htm")
        }
        // The hatchling is ready to grow.
        100 => {
            if bound_pet_out(ctx) {
                return Some("30747-15.htm");
            }
            if flute_count(ctx) > 1 {
                return Some("30747-17.htm");
            }
            let summon_oid = ctx.get_int("summonOid");
            for flute in FLUTES {
                if ctx.item_object_id(flute) == Some(summon_oid) {
                    let level = ctx.item_enchant_level(flute).unwrap_or(0);
                    ctx.hand_pet_record_to_new_collar(summon_oid, flute + BUGLE_OFFSET, level);
                    ctx.take_items(flute, 1);
                    ctx.exit_quest(true, true);
                    return Some("30747-16.htm");
                }
            }
            // Another flute than the bound one: Mimyu curses the player.
            let (npc, player) = (ctx.npc, ctx.player);
            ctx.npc_cast(npc, player, CURSE_OF_MYMYU, 1);
            Some("30747-18.htm")
        }
        _ => None,
    }
}
