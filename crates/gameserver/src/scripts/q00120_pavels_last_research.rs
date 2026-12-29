//! Pavel's Research (120) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00120_PavelsLastResearch/Q00120_PavelsLastResearch.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const YUMI: i32 = 32041;
const WEATHER1: i32 = 32042; // north
const WEATHER2: i32 = 32043; // east
const WEATHER3: i32 = 32044; // west
const BOOKSHELF: i32 = 32045;
const STONES: i32 = 32046;
const WENDY: i32 = 32047;
// Items
const EAR_BINDING: i32 = 854;
const LOCKED_REPORT: i32 = 8058;
/// The Key of Enigma turns the locked report into this one (skill 2260).
const OPENED_REPORT: i32 = 8059;
const ENIGMA: i32 = 8060;
const FLOWER: i32 = 8290;
const HEART: i32 = 8291;
const NECKLACE: i32 = 8292;
/// `Q00114_ResurrectionOfAnOldManager.class.getSimpleName()`.
const Q114: &str = "Q00114_ResurrectionOfAnOldManager";

pub struct Q00120PavelsLastResearch;

impl Q00120PavelsLastResearch {
    /// `if (!qs.isCond(from)) break; qs.setCond(to, true);`
    fn step(ctx: &mut QuestCtx, from: i32, to: i32) -> bool {
        if !ctx.is_cond(from) {
            return false;
        }
        ctx.set_cond(to, true);
        true
    }

    fn talk(ctx: &QuestCtx, var: &str) -> i32 {
        ctx.get_int(var)
    }

    fn reset_talks(ctx: &mut QuestCtx, vars: &[&str]) {
        for v in vars {
            ctx.set_var(v, "0");
        }
    }
}

impl QuestScript for Q00120PavelsLastResearch {
    fn id(&self) -> i32 {
        120
    }
    fn name(&self) -> &'static str {
        "Q00120_PavelsLastResearch"
    }
    fn description(&self) -> &'static str {
        "Pavel's Research"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00120_PavelsLastResearch"
    }
    fn start_npcs(&self) -> &[i32] {
        &[STONES]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[BOOKSHELF, STONES, WEATHER1, WEATHER2, WEATHER3, WENDY, YUMI]
    }
    fn quest_items(&self) -> &[i32] {
        &[FLOWER, LOCKED_REPORT, OPENED_REPORT, ENIGMA, HEART, NECKLACE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "32041-03.htm" => {
                Self::step(ctx, 2, 3);
            }
            "32041-04.htm" => {
                // Yumi offers both answers at step 2.
                if ctx.is_cond(2) || ctx.is_cond(3) {
                    ctx.set_cond(4, true);
                }
            }
            "32041-12.htm" => {
                Self::step(ctx, 7, 8);
            }
            "32041-16.htm" => {
                if Self::step(ctx, 15, 16) {
                    ctx.give_items(ENIGMA, 1);
                }
            }
            "32041-22.htm" => {
                if ctx.is_cond(16) && ctx.has_quest_items(&[ENIGMA]) {
                    ctx.set_cond(17, true);
                    ctx.take_items(ENIGMA, 1);
                }
            }
            "32041-32.htm" => {
                if ctx.is_cond(25) && ctx.has_quest_items(&[NECKLACE]) {
                    ctx.take_items(NECKLACE, -1);
                    ctx.give_items(EAR_BINDING, 1);
                    ctx.exit_quest(false, true);
                }
            }
            "32042-06.htm" => {
                if ctx.is_cond(10) {
                    if Self::talk(ctx, "talk") + Self::talk(ctx, "talk1") == 2 {
                        ctx.set_cond(11, true);
                        Self::reset_talks(ctx, &["talk", "talk1"]);
                    } else {
                        htmltext = "32042-03.htm".into();
                    }
                }
            }
            "32042-10.htm" => {
                if Self::talk(ctx, "talk") + Self::talk(ctx, "talk1") + Self::talk(ctx, "talk2")
                    == 3
                {
                    htmltext = "32042-14.htm".into();
                }
            }
            "32042-11.htm" => {
                if Self::talk(ctx, "talk") == 0 {
                    ctx.set_var("talk", "1");
                }
            }
            "32042-12.htm" => {
                if Self::talk(ctx, "talk1") == 0 {
                    ctx.set_var("talk1", "1");
                }
            }
            "32042-13.htm" => {
                if Self::talk(ctx, "talk2") == 0 {
                    ctx.set_var("talk2", "1");
                }
            }
            "32042-15.htm" => {
                if Self::step(ctx, 11, 12) {
                    Self::reset_talks(ctx, &["talk", "talk1", "talk2"]);
                }
            }
            "32043-06.htm" => {
                if ctx.is_cond(17) {
                    if Self::talk(ctx, "talk") + Self::talk(ctx, "talk1") == 2 {
                        ctx.set_cond(18, true);
                        Self::reset_talks(ctx, &["talk", "talk1"]);
                    } else {
                        htmltext = "32043-03.htm".into();
                    }
                }
            }
            "32043-15.htm" => {
                if Self::talk(ctx, "talk") + Self::talk(ctx, "talk1") == 2 {
                    htmltext = "32043-29.htm".into();
                }
            }
            "32043-18.htm" => {
                if Self::talk(ctx, "talk") == 1 {
                    htmltext = "32043-21.htm".into();
                }
            }
            "32043-20.htm" => {
                ctx.set_var("talk", "1");
                ctx.play_sound(QuestSound::AMBSOUND_DRONE);
            }
            "32043-28.htm" => {
                ctx.set_var("talk1", "1");
            }
            "32043-30.htm" => {
                if ctx.is_cond(18) {
                    ctx.set_cond(19, false);
                    Self::reset_talks(ctx, &["talk", "talk1"]);
                }
            }
            "32044-06.htm" => {
                if ctx.is_cond(20) {
                    if Self::talk(ctx, "talk") + Self::talk(ctx, "talk1") == 2 {
                        ctx.set_cond(21, true);
                        Self::reset_talks(ctx, &["talk", "talk1"]);
                    } else {
                        htmltext = "32044-03.htm".into();
                    }
                }
            }
            "32044-08.htm" => {
                if Self::talk(ctx, "talk") + Self::talk(ctx, "talk1") == 2 {
                    htmltext = "32044-11.htm".into();
                }
            }
            "32044-09.htm" => {
                if Self::talk(ctx, "talk") == 0 {
                    ctx.set_var("talk", "1");
                }
            }
            "32044-10.htm" => {
                if Self::talk(ctx, "talk1") == 0 {
                    ctx.set_var("talk1", "1");
                }
            }
            "32044-17.htm" => {
                if Self::step(ctx, 21, 22) {
                    Self::reset_talks(ctx, &["talk", "talk1"]);
                }
            }
            "32045-02.htm" => {
                if Self::step(ctx, 14, 15) {
                    ctx.give_items(LOCKED_REPORT, 1);
                    let (npc, player) = (ctx.npc, ctx.player);
                    ctx.cast_visual_at(npc, player, 5073, 5, 1500);
                }
            }
            "32046-04.htm" | "32046-05.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, false);
                }
            }
            "32046-06.htm" => {
                if ctx.is_created() {
                    if ctx.player_level() >= 50 {
                        ctx.start_quest();
                    } else {
                        htmltext = "32046-00.htm".into();
                        ctx.exit_quest(true, false);
                    }
                }
            }
            "32046-08.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, false);
                }
            }
            "32046-12.htm" => {
                if Self::step(ctx, 5, 6) {
                    ctx.give_items(FLOWER, 1);
                }
            }
            "32046-22.htm" => {
                Self::step(ctx, 9, 10);
            }
            "32046-29.htm" => {
                Self::step(ctx, 12, 13);
            }
            "32046-35.htm" => {
                Self::step(ctx, 19, 20);
            }
            "32046-38.htm" => {
                if Self::step(ctx, 22, 23) {
                    ctx.give_items(HEART, 1);
                }
            }
            "32047-06.htm" => {
                // Wendy can be asked before Yumi, and after either answer to her.
                if (2..=4).contains(&ctx.cond()) {
                    ctx.set_cond(5, true);
                }
            }
            "32047-10.htm" => {
                if ctx.is_cond(6) && ctx.has_quest_items(&[FLOWER]) {
                    ctx.set_cond(7, true);
                    ctx.take_items(FLOWER, -1);
                }
            }
            "32047-15.htm" => {
                Self::step(ctx, 8, 9);
            }
            "32047-18.htm" => {
                Self::step(ctx, 13, 14);
            }
            "32047-26.htm" => {
                if ctx.is_cond(23) && ctx.has_quest_items(&[HEART]) {
                    ctx.set_cond(24, true);
                    ctx.take_items(HEART, -1);
                }
            }
            "32047-32.htm" => {
                if Self::step(ctx, 24, 25) {
                    ctx.give_items(NECKLACE, 1);
                }
            }
            "w1_1" => {
                ctx.set_var("talk", "1");
                htmltext = "32042-04.htm".into();
            }
            "w1_2" => {
                ctx.set_var("talk1", "1");
                htmltext = "32042-05.htm".into();
            }
            "w2_1" => {
                ctx.set_var("talk", "1");
                htmltext = "32043-04.htm".into();
            }
            "w2_2" => {
                ctx.set_var("talk1", "1");
                htmltext = "32043-05.htm".into();
            }
            "w3_1" => {
                ctx.set_var("talk", "1");
                htmltext = "32044-04.htm".into();
            }
            "w3_2" => {
                ctx.set_var("talk1", "1");
                htmltext = "32044-05.htm".into();
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        let state = ctx.state();
        let npc_id = ctx.npc_id;
        let cond = ctx.cond();
        let page = |s: &str| -> String { s.into() };
        if state == state::COMPLETED {
            htmltext = ctx.already_completed_html();
        } else if npc_id == STONES {
            if state == state::CREATED {
                match ctx.other_quest_state(Q114) {
                    Some(q114) => {
                        if ctx.player_level() >= 49 && q114 == state::COMPLETED {
                            htmltext = page("32046-01.htm");
                        } else {
                            htmltext = page("32046-00.htm");
                            ctx.exit_quest(true, false);
                        }
                    }
                    None => {
                        htmltext = page("32046-00.htm");
                        ctx.exit_quest(true, false);
                    }
                }
            } else {
                let p = match cond {
                    1 => "32046-06.htm",
                    2 => "32046-09.htm",
                    5 => "32046-10.htm",
                    6 => "32046-13.htm",
                    9 => "32046-14.htm",
                    10 => "32046-23.htm",
                    12 => "32046-26.htm",
                    13 => "32046-30.htm",
                    19 => "32046-31.htm",
                    20 => "32046-36.htm",
                    22 => "32046-37.htm",
                    23 => "32046-39.htm",
                    _ => "",
                };
                if !p.is_empty() {
                    htmltext = page(p);
                }
            }
        } else if npc_id == WENDY {
            let p = match cond {
                2..=4 => "32047-01.htm",
                5 => "32047-07.htm",
                6 => "32047-08.htm",
                7 => "32047-11.htm",
                8 => "32047-12.htm",
                9 => "32047-15.htm",
                13 => "32047-16.htm",
                14 => "32047-19.htm",
                15 => "32047-20.htm",
                23 => "32047-21.htm",
                24 => "32047-26.htm",
                25 => "32047-33.htm",
                _ => "",
            };
            if !p.is_empty() {
                htmltext = page(p);
            }
        } else if npc_id == YUMI {
            let p = match cond {
                2 => "32041-01.htm",
                3 => "32041-05.htm",
                4 => "32041-06.htm",
                7 => "32041-07.htm",
                8 => "32041-13.htm",
                15 => "32041-14.htm",
                16 => {
                    if ctx.quest_items_count(OPENED_REPORT) == 0 {
                        "32041-17.htm"
                    } else {
                        "32041-18.htm"
                    }
                }
                17 => "32041-22.htm",
                25 => "32041-26.htm",
                _ => "",
            };
            if !p.is_empty() {
                htmltext = page(p);
            }
        } else if npc_id == WEATHER1 {
            if cond == 10 {
                htmltext = page("32042-01.htm");
            } else if cond == 11 {
                htmltext = if Self::talk(ctx, "talk")
                    + Self::talk(ctx, "talk1")
                    + Self::talk(ctx, "talk2")
                    == 3
                {
                    page("32042-14.htm")
                } else {
                    page("32042-06.htm")
                };
            } else if cond == 12 {
                htmltext = page("32042-15.htm");
            }
        } else if npc_id == WEATHER2 {
            if cond == 17 {
                htmltext = page("32043-01.htm");
            } else if cond == 18 {
                htmltext = if Self::talk(ctx, "talk") + Self::talk(ctx, "talk1") == 2 {
                    page("32043-29.htm")
                } else {
                    page("32043-06.htm")
                };
            } else if cond == 19 {
                htmltext = page("32043-30.htm");
            }
        } else if npc_id == WEATHER3 {
            if cond == 20 {
                htmltext = page("32044-01.htm");
            } else if cond == 21 {
                htmltext = page("32044-06.htm");
            } else if cond > 21 {
                htmltext = page("32044-18.htm");
            }
        } else if npc_id == BOOKSHELF {
            if cond == 14 {
                htmltext = page("32045-01.htm");
            } else if cond == 15 {
                htmltext = page("32045-03.htm");
            }
        }
        Some(htmltext)
    }
}
