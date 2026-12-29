//! Quest 688: Defeat the Elrokian Raiders!

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const DINN: i32 = 32105;
// Monster
const ELROKI: i32 = 22214;
// Item
const DINOSAUR_FANG_NECKLACE: i32 = 8785;
const MIN_LEVEL: i32 = 75;

pub struct Q00688DefeatTheElrokianRaiders;

impl QuestScript for Q00688DefeatTheElrokianRaiders {
    fn id(&self) -> i32 {
        688
    }

    fn name(&self) -> &'static str {
        "Q00688_DefeatTheElrokianRaiders"
    }

    fn description(&self) -> &'static str {
        "Defeat the Elrokian Raiders!"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00688_DefeatTheElrokianRaiders"
    }

    fn start_npcs(&self) -> &[i32] {
        &[DINN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[DINN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[ELROKI]
    }

    fn quest_items(&self) -> &[i32] {
        &[DINOSAUR_FANG_NECKLACE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let count = ctx.quest_items_count(DINOSAUR_FANG_NECKLACE);
        match event {
            "32105-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "32105-08.htm" => {
                if count > 0 {
                    ctx.take_items(DINOSAUR_FANG_NECKLACE, -1);
                    ctx.give_adena(count * 3000, true);
                }
                ctx.exit_quest(true, true);
            }
            "32105-06.htm" => {
                ctx.take_items(DINOSAUR_FANG_NECKLACE, -1);
                ctx.give_adena(count * 3000, true);
            }
            "32105-07.htm" => {
                if count >= 100 {
                    ctx.take_items(DINOSAUR_FANG_NECKLACE, 100);
                    ctx.give_adena(450000, true);
                } else {
                    htmltext = "32105-04.htm".into();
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
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "32105-00.htm"
                } else {
                    "32105-01.htm"
                }
                .into()
            }
            state::STARTED => {
                htmltext = if ctx.has_quest_items(&[DINOSAUR_FANG_NECKLACE]) {
                    "32105-05.htm"
                } else {
                    "32105-04.htm"
                }
                .into()
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 3) else {
            return;
        };
        ctx.retarget(member);
        if ctx.is_started() && ctx.roll(1000) < 448 {
            ctx.give_items(DINOSAUR_FANG_NECKLACE, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
