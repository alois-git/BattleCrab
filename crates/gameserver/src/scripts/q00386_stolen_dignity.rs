//! Stolen Dignity (386) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00386_StolenDignity/Q00386_StolenDignity.java`.
//!
//! Stolen infernium ore buys Romp's bingo game (100 ore). Three lines on
//! the sixth pick pay four of one random A-grade weapon part, no line pays
//! ten; the board itself is in `quest_bingo`.
//!
//! Deviations: ask 9 serves `30843-09.html` and ask 3 `30843-09a.htm`; CT_0
//! swaps the two extensions, naming files that do not exist.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::scripts::quest_bingo;

// NPC
const WAREHOUSE_KEEPER_ROMP: i32 = 30843;
// Items
const Q_STOLEN_INF_ORE: i32 = 6363;
const MIN_LEVEL: i32 = 58;
const GAME_COST: i64 = 100;
/// The weapon parts, one of which a win pays (Dragon Slayer edge to Crystal
/// of Daemon piece).
const WEAPON_PARTS: [i32; 33] = [
    5529, 5532, 5533, 5534, 5535, 5536, 5537, 5538, 5539, 5541, 5542, 5543, 5544, 5545, 5546, 5547, 5548, 8331, 8341,
    8342, 8349, 8346, 8712, 8713, 8714, 8715, 8716, 8717, 8718, 8719, 8720, 8721, 8722,
];
/// Monster, then its ore chance as `(of, below)`. Crimson Drake's
/// `getRandom(1000) < 20.200001` is below 21.
const ORE_CHANCES: [(i32, i32, i32); 26] = [
    (20670, 1000, 21),
    (20671, 1000, 211),
    (20954, 1000, 184),
    (20956, 1000, 216),
    (20958, 100, 17),
    (20959, 1000, 273),
    (20960, 1000, 149),
    (20963, 1000, 199),
    (20967, 1000, 257),
    (20969, 1000, 205),
    (20970, 1000, 208),
    (20971, 1000, 299),
    (20974, 100, 44),
    (20975, 100, 39),
    (21001, 1000, 214),
    (21003, 1000, 173),
    (21005, 1000, 211),
    (21020, 1000, 478),
    (21021, 1000, 234),
    (21108, 1000, 245),
    (21110, 100, 26),
    (21113, 100, 37),
    (21114, 1000, 352),
    (21116, 1000, 487),
    (21258, 1000, 487),
    (21259, 1000, 487),
];
const KILL_NPCS: [i32; 26] = {
    let mut ids = [0; 26];
    let mut i = 0;
    while i < ORE_CHANCES.len() {
        ids[i] = ORE_CHANCES[i].0;
        i += 1;
    }
    ids
};

/// Three lines pay four parts, none pays ten.
fn reward(ctx: &mut QuestCtx, lines: usize) {
    let count = if lines == 3 { 4 } else { 10 };
    let part = WEAPON_PARTS[ctx.roll(WEAPON_PARTS.len() as i32) as usize];
    ctx.give_items(part, count);
}

pub struct Q00386StolenDignity;

impl QuestScript for Q00386StolenDignity {
    fn id(&self) -> i32 {
        386
    }

    fn name(&self) -> &'static str {
        "Q00386_StolenDignity"
    }

    fn description(&self) -> &'static str {
        "Stolen Dignity"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00386_StolenDignity"
    }

    fn start_npcs(&self) -> &[i32] {
        &[WAREHOUSE_KEEPER_ROMP]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[WAREHOUSE_KEEPER_ROMP]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() || ctx.npc_id != WAREHOUSE_KEEPER_ROMP {
            return None;
        }
        if event == "QUEST_ACCEPTED" {
            if !ctx.is_created() || ctx.player_level() < MIN_LEVEL {
                return None;
            }
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ACCEPT);
            ctx.set_memo_state(336);
            ctx.start_quest();
            ctx.tutorial_show_question_mark(336);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
            return Some("30843-05.htm".into());
        }
        if event.contains(".html") {
            return Some(event.to_string());
        }
        let npc = WAREHOUSE_KEEPER_ROMP;
        match event.parse::<i32>().ok()? {
            3 => Some("30843-09a.htm".into()),
            5 => Some("30843-03.html".into()),
            6 => {
                if !ctx.is_started() {
                    return None;
                }
                ctx.exit_quest(true, false);
                Some("30843-08.html".into())
            }
            9 => Some("30843-09.html".into()),
            8 => {
                if ctx.quest_items_count(Q_STOLEN_INF_ORE) >= GAME_COST {
                    ctx.take_items(Q_STOLEN_INF_ORE, GAME_COST);
                    quest_bingo::create_board(ctx);
                    Some("30843-12.html".into())
                } else {
                    Some("30843-11.html".into())
                }
            }
            ask @ 10..=18 => {
                quest_bingo::select(ctx, ask - 9)?;
                let html = ctx.get_htm("30843-13.html");
                quest_bingo::fill_board(ctx, html)
            }
            ask @ 19..=27 => quest_bingo::take_html(ctx, ask - 18, npc),
            ask @ 55..=63 => quest_bingo::before_reward(ctx, ask - 54, npc, reward),
            _ => None,
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        if ctx.is_created() {
            return Some(if ctx.player_level() >= MIN_LEVEL { "30843-01.htm" } else { "30843-04.html" }.into());
        }
        Some(if ctx.quest_items_count(Q_STOLEN_INF_ORE) < GAME_COST { "30843-06.html" } else { "30843-07.html" }.into())
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_started_weighted() else {
            return;
        };
        let Some(&(_, of, below)) = ORE_CHANCES.iter().find(|c| c.0 == ctx.npc_id) else {
            return;
        };
        if ctx.roll(of) < below {
            ctx.retarget(member);
            ctx.give_item_randomly(Q_STOLEN_INF_ORE, 1, 0, 1.0, true);
        }
    }
}
