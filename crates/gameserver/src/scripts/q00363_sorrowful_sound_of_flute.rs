//! Sorrowful Sound of Flute (363) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00363_SorrowfulSoundOfFlute/Q00363_SorrowfulSoundOfFlute.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const NANARIN: i32 = 30956;
const OPIX: i32 = 30595;
const ALDO: i32 = 30057;
const RANSPO: i32 = 30594;
const HOLVAS: i32 = 30058;
const BARBADO: i32 = 30959;
const POITAN: i32 = 30458;
// Items
const NANARIN_FLUTE: i32 = 4319;
const BLACK_BEER: i32 = 4320;
const CLOTHES: i32 = 4318;
const THEME_OF_SOLITUDE: i32 = 4420;
const MIN_LEVEL: i32 = 15;

pub struct Q00363SorrowfulSoundOfFlute;

impl QuestScript for Q00363SorrowfulSoundOfFlute {
    fn id(&self) -> i32 {
        363
    }

    fn name(&self) -> &'static str {
        "Q00363_SorrowfulSoundOfFlute"
    }

    fn description(&self) -> &'static str {
        "Sorrowful Sound of Flute"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00363_SorrowfulSoundOfFlute"
    }

    fn start_npcs(&self) -> &[i32] {
        &[NANARIN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[NANARIN, OPIX, ALDO, RANSPO, HOLVAS, BARBADO, POITAN]
    }

    fn quest_items(&self) -> &[i32] {
        &[NANARIN_FLUTE, BLACK_BEER, CLOTHES]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        let gift = match event {
            "30956-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
                None
            }
            "30956-05.htm" => Some(CLOTHES),
            "30956-06.htm" => Some(NANARIN_FLUTE),
            "30956-07.htm" => Some(BLACK_BEER),
            _ => None,
        };
        if let Some(gift) = gift
            && ctx.is_cond(2)
        {
            ctx.set_cond(3, true);
            ctx.give_items(gift, 1);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL { "30956-03.htm" } else { "30956-01.htm" }.into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                let npc_id = ctx.npc_id;
                match npc_id {
                    NANARIN => match cond {
                        1 => htmltext = "30956-02.htm".into(),
                        2 => htmltext = "30956-04.htm".into(),
                        3 => htmltext = "30956-08.htm".into(),
                        4 => {
                            if ctx.get_int("success") == 1 {
                                htmltext = "30956-09.htm".into();
                                ctx.give_items(THEME_OF_SOLITUDE, 1);
                                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_FINISH);
                            } else {
                                htmltext = "30956-10.htm".into();
                                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_GIVEUP);
                            }
                            ctx.exit_quest(true, false);
                        }
                        _ => {}
                    },
                    OPIX | POITAN | ALDO | RANSPO | HOLVAS => {
                        htmltext = format!("{npc_id}-01.htm");
                        if cond == 1 {
                            ctx.set_cond(2, true);
                        }
                    }
                    BARBADO => {
                        if cond == 3 {
                            ctx.set_cond(4, true);
                            if ctx.has_quest_items(&[NANARIN_FLUTE]) {
                                htmltext = "30959-02.htm".into();
                                ctx.set_var("success", "1");
                            } else {
                                htmltext = "30959-01.htm".into();
                            }
                            ctx.take_items(BLACK_BEER, -1);
                            ctx.take_items(CLOTHES, -1);
                            ctx.take_items(NANARIN_FLUTE, -1);
                        } else if cond == 4 {
                            htmltext = "30959-03.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Some(htmltext)
    }
}
