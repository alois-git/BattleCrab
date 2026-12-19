//! Bones Tell the Future (320) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00320_BonesTellTheFuture/Q00320_BonesTellTheFuture.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const KAITAR: i32 = 30359;
// Monsters
const SKELETON_HUNTER: i32 = 20517;
const SKELETON_HUNTER_ARCHER: i32 = 20518;
// Item
const BONE_FRAGMENT: i32 = 809;
const RACE_DARK_ELF: i32 = 2;
const MIN_LEVEL: i32 = 10;

pub struct Q00320BonesTellTheFuture;

impl QuestScript for Q00320BonesTellTheFuture {
    fn id(&self) -> i32 {
        320
    }

    fn name(&self) -> &'static str {
        "Q00320_BonesTellTheFuture"
    }

    fn description(&self) -> &'static str {
        "Bones Tell the Future"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00320_BonesTellTheFuture"
    }

    fn start_npcs(&self) -> &[i32] {
        &[KAITAR]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[KAITAR]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[SKELETON_HUNTER, SKELETON_HUNTER_ARCHER]
    }

    fn quest_items(&self) -> &[i32] {
        &[BONE_FRAGMENT]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30359-04.htm"
            && ctx.is_created()
            && ctx.player_race() == RACE_DARK_ELF
            && ctx.player_level() >= MIN_LEVEL
        {
            ctx.start_quest();
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != RACE_DARK_ELF {
                    "30359-00.htm"
                } else if ctx.player_level() < MIN_LEVEL {
                    "30359-02.htm"
                } else {
                    "30359-03.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.is_cond(1) {
                    htmltext = "30359-05.htm".into();
                } else {
                    htmltext = "30359-06.htm".into();
                    ctx.take_items(BONE_FRAGMENT, -1);
                    ctx.give_adena(8470, true);
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) {
            return;
        }
        if ctx.roll(100) < if ctx.npc_id == SKELETON_HUNTER { 18 } else { 20 } {
            ctx.give_items(BONE_FRAGMENT, 1);
            if ctx.quest_items_count(BONE_FRAGMENT) < 10 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
