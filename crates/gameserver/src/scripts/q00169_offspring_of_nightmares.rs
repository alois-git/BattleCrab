//! Offspring of Nightmares (169) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00169_OffspringOfNightmares/Q00169_OffspringOfNightmares.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

/// Vlasty.
const VLASTY: i32 = 30145;
// Items
const CRACKED_SKULL: i32 = 1030;
const PERFECT_SKULL: i32 = 1031;
const BONE_GAITERS: i32 = 31;
/// `Race.DARK_ELF`.
const DARK_ELF: i32 = 2;

pub struct Q00169OffspringOfNightmares;

impl QuestScript for Q00169OffspringOfNightmares {
    fn id(&self) -> i32 {
        169
    }
    fn name(&self) -> &'static str {
        "Q00169_OffspringOfNightmares"
    }
    fn description(&self) -> &'static str {
        "Offspring of Nightmares"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00169_OffspringOfNightmares"
    }
    fn start_npcs(&self) -> &[i32] {
        &[VLASTY]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[VLASTY]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[20105, 20025]
    }
    fn quest_items(&self) -> &[i32] {
        &[CRACKED_SKULL, PERFECT_SKULL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30145-04.htm"
            && ctx.is_created()
            && ctx.player_race() == DARK_ELF
            && ctx.player_level() >= 15
        {
            ctx.start_quest();
        } else if event == "30145-08.htm" && ctx.is_cond(2) {
            let reward = 17000 + ctx.quest_items_count(CRACKED_SKULL) * 20;
            ctx.take_items(PERFECT_SKULL, -1);
            ctx.take_items(CRACKED_SKULL, -1);
            ctx.give_items(BONE_GAITERS, 1);
            ctx.give_adena(reward, true);
            ctx.exit_quest(false, true);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != DARK_ELF {
                    "30145-00.htm"
                } else if ctx.player_level() < 15 {
                    "30145-02.htm"
                } else {
                    "30145-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                if cond == 1 {
                    htmltext = if ctx.has_quest_items(&[CRACKED_SKULL]) {
                        "30145-06.htm"
                    } else {
                        "30145-05.htm"
                    }
                    .into();
                } else if cond == 2 {
                    htmltext = "30145-07.htm".into();
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        if ctx.roll(10) > 7 && !ctx.has_quest_items(&[PERFECT_SKULL]) {
            ctx.give_items(PERFECT_SKULL, 1);
            ctx.set_cond(2, true);
        } else if ctx.roll(10) > 4 {
            ctx.give_items(CRACKED_SKULL, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
