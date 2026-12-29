//! Quest 384: Warehouse Keeper's Pastime.
//!
//! Cliff and Baxt play bingo for Irongate medals: 10 for the small game, 100 for the big
//! one. Three lines or none after the sixth pick win a reward. The board is in
//! `quest_bingo`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::scripts::quest_bingo;

// NPCs
const CLIFF: i32 = 30182;
const WAREHOUSE_CHIEF_BAXT: i32 = 30685;
// Items
const Q_IRONGATE_MEDAL: i32 = 5964;
const MOONSTONE_EARING: i32 = 852;
const DRAKE_LEATHER_BOOTS: i32 = 2437;
const DRAKE_LEATHER_MAIL: i32 = 401;
const MOLD_HARDENER: i32 = 4041;
const NECKLACE_OF_MERMAID: i32 = 917;
const SCRL_OF_ENCH_AM_C: i32 = 952;
const BLACKSMITH_S_FRAME: i32 = 1892;
const SCRL_OF_ENCH_WP_C: i32 = 951;
const ORIHARUKON: i32 = 1893;
const SAMURAI_LONGSWORD: i32 = 135;
const AQUASTONE_RING: i32 = 883;
const SYNTHESIS_COKES: i32 = 1888;
const MITHIRL_ALLOY: i32 = 1890;
const GREAT_HELMET: i32 = 500;
const VARNISH_OF_PURITY: i32 = 1887;
const BLESSED_GLOVES: i32 = 2463;
const CRAFTED_LEATHER: i32 = 1894;
const MIN_LEVEL: i32 = 40;
/// Memo state of the small (10 medals) and big (100 medals) game.
const SMALL_GAME: i32 = 10;
const BIG_GAME: i32 = 20;
/// Monster and its medal chance of 100.
const MEDAL_CHANCES: [(i32, i32); 26] = [
    (20241, 22),
    (20242, 22),
    (20243, 21),
    (20281, 22),
    (20282, 21),
    (20286, 22),
    (20556, 14),
    (20559, 14),
    (20605, 15),
    (20635, 15),
    (20668, 21),
    (20677, 34),
    (20758, 24),
    (20759, 23),
    (20760, 24),
    (20773, 61),
    (20774, 60),
    (20942, 9),
    (20943, 12),
    (20944, 11),
    (20945, 12),
    (20946, 15),
    (20947, 16),
    (20948, 18),
    (20949, 19),
    (20950, 20),
];
const KILL_NPCS: [i32; 26] = {
    let mut ids = [0; 26];
    let mut i = 0;
    while i < MEDAL_CHANCES.len() {
        ids[i] = MEDAL_CHANCES[i].0;
        i += 1;
    }
    ids
};

/// Cut (of 100) and item: the first row the roll is below.
fn pick(ctx: &mut QuestCtx, rows: &[(i32, &[i32])]) {
    let roll = ctx.roll(100);
    if let Some((_, items)) = rows.iter().find(|row| roll < row.0) {
        for &item in *items {
            ctx.give_items(item, 1);
        }
    }
}

/// `reward`: three lines or none, in the small or big game.
fn reward(ctx: &mut QuestCtx, lines: usize) {
    match (lines, ctx.memo_state()) {
        (3, SMALL_GAME) => pick(
            ctx,
            &[
                (16, &[SYNTHESIS_COKES]),
                (32, &[VARNISH_OF_PURITY]),
                (50, &[CRAFTED_LEATHER]),
                (80, &[SCRL_OF_ENCH_AM_C]),
                (89, &[MITHIRL_ALLOY]),
                (98, &[ORIHARUKON]),
                (100, &[SCRL_OF_ENCH_WP_C]),
            ],
        ),
        (3, BIG_GAME) => pick(
            ctx,
            &[
                (50, &[AQUASTONE_RING]),
                (80, &[SCRL_OF_ENCH_WP_C]),
                (98, &[MOONSTONE_EARING]),
                (100, &[DRAKE_LEATHER_MAIL]),
            ],
        ),
        (0, SMALL_GAME) => pick(
            ctx,
            &[
                (50, &[MOLD_HARDENER]),
                (80, &[SCRL_OF_ENCH_AM_C]),
                (98, &[BLACKSMITH_S_FRAME]),
                (100, &[NECKLACE_OF_MERMAID]),
            ],
        ),
        (0, BIG_GAME) => pick(
            ctx,
            &[
                (50, &[SCRL_OF_ENCH_WP_C]),
                (80, &[GREAT_HELMET]),
                (98, &[DRAKE_LEATHER_BOOTS, BLESSED_GLOVES]),
                (100, &[SAMURAI_LONGSWORD]),
            ],
        ),
        _ => {}
    }
}

/// The asks both NPCs share: pages, quitting, buying a game and the picks.
fn shared_ask(ctx: &mut QuestCtx, npc: i32, ask: i32) -> Option<String> {
    match ask {
        6 => {
            if !ctx.is_started() {
                return None;
            }
            ctx.exit_quest(true, false);
            Some(format!("{npc}-08.html"))
        }
        9 => Some(format!("{npc}-09.html")),
        7 | 8 => {
            let (cost, game, page) = if ask == 7 {
                (10, SMALL_GAME, 10)
            } else {
                (100, BIG_GAME, 12)
            };
            if ctx.quest_items_count(Q_IRONGATE_MEDAL) >= cost {
                ctx.take_items(Q_IRONGATE_MEDAL, cost);
                ctx.set_memo_state(game);
                quest_bingo::create_board(ctx);
                Some(format!("{npc}-{page}.html"))
            } else {
                Some(format!("{npc}-11.html"))
            }
        }
        10..=18 => {
            quest_bingo::select(ctx, ask - 9)?;
            let html = ctx.get_htm(&format!("{npc}-13.html"));
            quest_bingo::fill_board(ctx, html)
        }
        19..=27 => quest_bingo::take_html(ctx, ask - 18, npc),
        55..=63 => quest_bingo::before_reward(ctx, ask - 54, npc, reward),
        _ => None,
    }
}

pub struct Q00384WarehouseKeepersPastime;

impl QuestScript for Q00384WarehouseKeepersPastime {
    fn id(&self) -> i32 {
        384
    }

    fn name(&self) -> &'static str {
        "Q00384_WarehouseKeepersPastime"
    }

    fn description(&self) -> &'static str {
        "Warehouse Keeper's Pastime"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00384_WarehouseKeepersPastime"
    }

    fn start_npcs(&self) -> &[i32] {
        &[CLIFF]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[CLIFF, WAREHOUSE_CHIEF_BAXT]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[Q_IRONGATE_MEDAL]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return None;
        }
        if event.contains(".htm") {
            return Some(event.to_string());
        }
        match ctx.npc_id {
            CLIFF => {
                if event == "QUEST_ACCEPTED" {
                    if !ctx.is_created() || ctx.player_level() < MIN_LEVEL {
                        return None;
                    }
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ACCEPT);
                    ctx.set_memo_state(384);
                    ctx.start_quest();
                    ctx.tutorial_show_question_mark(384);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                    return Some("30182-05.htm".into());
                }
                let ask: i32 = event.parse().ok()?;
                match ask {
                    3 => Some("30182-09a.htm".into()),
                    4 => Some("30182-02.htm".into()),
                    5 => Some("30182-03.htm".into()),
                    _ => shared_ask(ctx, CLIFF, ask),
                }
            }
            WAREHOUSE_CHIEF_BAXT => {
                let ask: i32 = event.parse().ok()?;
                match ask {
                    3 => Some("30685-09a.html".into()),
                    _ => shared_ask(ctx, WAREHOUSE_CHIEF_BAXT, ask),
                }
            }
            _ => None,
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let enough = ctx.quest_items_count(Q_IRONGATE_MEDAL) >= 10;
        match ctx.npc_id {
            CLIFF => {
                if ctx.is_created() {
                    return Some(
                        if ctx.player_level() >= MIN_LEVEL {
                            "30182-01.htm"
                        } else {
                            "30182-04.html"
                        }
                        .into(),
                    );
                }
                Some(
                    if enough {
                        "30182-07.html"
                    } else {
                        "30182-06.html"
                    }
                    .into(),
                )
            }
            WAREHOUSE_CHIEF_BAXT if ctx.memo_state() > 0 => Some(
                if enough {
                    "30685-07.html"
                } else {
                    "30685-06.html"
                }
                .into(),
            ),
            _ => Some(ctx.no_quest_html()),
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(-1, 1) else {
            return;
        };
        let Some(&(_, chance)) = MEDAL_CHANCES.iter().find(|c| c.0 == ctx.npc_id) else {
            return;
        };
        if ctx.roll(100) < chance {
            ctx.retarget(member);
            ctx.give_item_randomly(Q_IRONGATE_MEDAL, 1, 0, 1.0, true);
        }
    }
}
