//! Kamael: A Window to the Future (127) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00127_KamaelAWindowToTheFuture/Q00127_KamaelAWindowToTheFuture.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const DOMINIC: i32 = 31350;
const KLAUS: i32 = 30187;
const ALDER: i32 = 32092;
const AKLAN: i32 = 31288;
const OLTLIN: i32 = 30862;
const JURIS: i32 = 30113;
const RODEMAI: i32 = 30756;
// Items
const MARK_DOMINIC: i32 = 8939;
const MARK_HUMAN: i32 = 8940;
const MARK_DWARF: i32 = 8941;
const MARK_ORC: i32 = 8944;
const MARK_DELF: i32 = 8943;
const MARK_ELF: i32 = 8942;

pub struct Q00127KamaelAWindowToTheFuture;

impl QuestScript for Q00127KamaelAWindowToTheFuture {
    fn id(&self) -> i32 {
        127
    }
    fn name(&self) -> &'static str {
        "Q00127_KamaelAWindowToTheFuture"
    }
    fn description(&self) -> &'static str {
        "Kamael: A Window to the Future"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00127_KamaelAWindowToTheFuture"
    }
    fn start_npcs(&self) -> &[i32] {
        &[DOMINIC]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[DOMINIC, KLAUS, ALDER, AKLAN, OLTLIN, JURIS, RODEMAI]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            MARK_DOMINIC,
            MARK_HUMAN,
            MARK_DWARF,
            MARK_ORC,
            MARK_DELF,
            MARK_ELF,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        // `if (!st.isCond(from)) break; st.setCond(to, true); giveItems(mark)`.
        let mark_step = |ctx: &mut QuestCtx, from: i32, mark: i32| {
            if ctx.is_cond(from) {
                ctx.set_cond(from + 1, true);
                ctx.give_items(mark, 1);
            }
        };
        match event {
            "31350-04.htm" => {
                if ctx.is_created() {
                    ctx.start_quest();
                    ctx.give_items(MARK_DOMINIC, 1);
                }
            }
            "31350-06.htm" => {
                if ctx.is_cond(9) {
                    ctx.take_items(MARK_HUMAN, -1);
                    ctx.take_items(MARK_DWARF, -1);
                    ctx.take_items(MARK_ELF, -1);
                    ctx.take_items(MARK_DELF, -1);
                    ctx.take_items(MARK_ORC, -1);
                    ctx.take_items(MARK_DOMINIC, -1);
                    ctx.give_adena(159100, true);
                    ctx.exit_quest(false, true);
                }
            }
            "30187-06.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, false);
                }
            }
            "30187-08.htm" => mark_step(ctx, 2, MARK_HUMAN),
            "32092-05.htm" => mark_step(ctx, 3, MARK_DWARF),
            "31288-04.htm" => mark_step(ctx, 4, MARK_ORC),
            "30862-04.htm" => mark_step(ctx, 5, MARK_DELF),
            "30113-04.htm" => mark_step(ctx, 6, MARK_ELF),
            "kamaelstory" => {
                if ctx.is_cond(7) {
                    ctx.set_cond(8, true);
                    ctx.send_slideshow_kamael();
                    return None;
                }
            }
            "30756-05.htm" => {
                if ctx.is_cond(8) {
                    ctx.set_cond(9, true);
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
            state::CREATED => htmltext = "31350-01.htm".into(),
            state::STARTED => {
                let page = match ctx.npc_id {
                    KLAUS if ctx.is_cond(1) => "30187-01.htm",
                    KLAUS if ctx.is_cond(2) => "30187-06.htm",
                    ALDER if ctx.is_cond(3) => "32092-01.htm",
                    AKLAN if ctx.is_cond(4) => "31288-01.htm",
                    OLTLIN if ctx.is_cond(5) => "30862-01.htm",
                    JURIS if ctx.is_cond(6) => "30113-01.htm",
                    RODEMAI if ctx.is_cond(7) => "30756-01.htm",
                    RODEMAI if ctx.is_cond(8) => "30756-04.htm",
                    DOMINIC if ctx.is_cond(9) => "31350-05.htm",
                    _ => "",
                };
                if !page.is_empty() {
                    htmltext = page.into();
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }
}
