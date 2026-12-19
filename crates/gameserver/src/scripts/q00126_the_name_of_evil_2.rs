//! The Name of Evil - 2 (126) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00126_TheNameOfEvil2/Q00126_TheNameOfEvil2.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

const MUSHIKA: i32 = 32114;
const ASAMANAH: i32 = 32115;
const ULU_KAIMU: i32 = 32119;
const BALU_KAIMU: i32 = 32120;
const CHUTA_KAIMU: i32 = 32121;
const WARRIOR_GRAVE: i32 = 32122;
const SHILEN_STONE_STATUE: i32 = 32109;
const BONEPOWDER: i32 = 8783;
const EWA: i32 = 729;
/// `Q00125_TheNameOfEvil1.class.getSimpleName()`.
const Q125: &str = "Q00125_TheNameOfEvil1";

/// The plain `if (!st.isCond(from)) break; st.setCond(to, true);` events.
const STEPS: &[(&str, i32, i32)] = &[
    ("32115-10.htm", 1, 2),
    ("32119-02.htm", 2, 3),
    ("32119-09.htm", 3, 4),
    ("32119-11.htm", 4, 5),
    ("32120-07.htm", 5, 6),
    ("32120-09.htm", 6, 7),
    ("32120-11.htm", 7, 8),
    ("32121-07.htm", 8, 9),
    ("32121-10.htm", 9, 10),
    ("32121-15.htm", 10, 11),
    ("32122-03.htm", 11, 12),
    ("32122-15.htm", 12, 13),
    ("32122-18.htm", 13, 14),
    ("32122-90.htm", 17, 18),
    ("32109-02.htm", 18, 19),
    ("32115-21.htm", 20, 21),
    ("32115-28.htm", 21, 22),
    ("32114-08.htm", 22, 23),
];

/// The song notes: `event → (page, var)`; `if (st.getInt(var) < 1) st.set(var, "1")`.
const NOTES: &[(&str, &str, &str)] = &[
    ("DOOne", "32122-26.htm", "DO"),
    ("MIOne", "32122-30.htm", "MI"),
    ("FAOne", "32122-34.htm", "FA"),
    ("SOLOne", "32122-38.htm", "SOL"),
    ("FATwo", "32122-47.htm", "FA"),
    ("SOLTwo", "32122-51.htm", "SOL"),
    ("TITwo", "32122-55.htm", "TI"),
    ("SOL_2Two", "32122-59.htm", "SOL_2"),
    ("SOLTri", "32122-68.htm", "SOL"),
    ("FATri", "32122-72.htm", "FA"),
    ("MITri", "32122-76.htm", "MI"),
    ("FA_2Tri", "32122-80.htm", "FA_2"),
];

pub struct Q00126TheNameOfEvil2;

impl Q00126TheNameOfEvil2 {
    fn note(ctx: &mut QuestCtx, var: &str) {
        if ctx.get_int(var) < 1 {
            ctx.set_var(var, "1");
        }
    }

    /// `getSongOne` / `getSongTwo` / `getSongTri`: when every note of the
    /// song is set at `cond`, advance and clear `unset` (Java's own list —
    /// song two clears a misspelt `FA3_2`, leaving `FA_2` set).
    fn song(
        ctx: &mut QuestCtx,
        cond: i32,
        notes: [&str; 5],
        unset: [&str; 5],
        fail: &str,
        ok: &str,
    ) -> String {
        if ctx.is_cond(cond) && notes.iter().all(|n| ctx.get_int(n) > 0) {
            ctx.set_cond(cond + 1, true);
            for v in unset {
                ctx.unset(v);
            }
            return ok.into();
        }
        fail.into()
    }
}

impl QuestScript for Q00126TheNameOfEvil2 {
    fn id(&self) -> i32 {
        126
    }
    fn name(&self) -> &'static str {
        "Q00126_TheNameOfEvil2"
    }
    fn description(&self) -> &'static str {
        "The Name of Evil - 2"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00126_TheNameOfEvil2"
    }
    fn start_npcs(&self) -> &[i32] {
        &[ASAMANAH]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[
            ASAMANAH,
            MUSHIKA,
            ULU_KAIMU,
            BALU_KAIMU,
            CHUTA_KAIMU,
            WARRIOR_GRAVE,
            SHILEN_STONE_STATUE,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if let Some(&(_, from, to)) = STEPS.iter().find(|(e, _, _)| *e == event) {
            if ctx.is_cond(from) {
                ctx.set_cond(to, true);
            }
            return Some(htmltext);
        }
        if let Some(&(_, page, var)) = NOTES.iter().find(|(e, _, _)| *e == event) {
            htmltext = page.into();
            Self::note(ctx, var);
            return Some(htmltext);
        }
        match event {
            "32115-05.htm" => {
                if ctx.is_created() && ctx.player_level() >= 77 {
                    ctx.start_quest();
                }
            }
            "32122-87.htm" => {
                if ctx.is_started() && !ctx.has_quest_items(&[BONEPOWDER]) {
                    ctx.give_items(BONEPOWDER, 1);
                }
            }
            "32109-19.htm" => {
                if ctx.is_cond(19) && ctx.has_quest_items(&[BONEPOWDER]) {
                    ctx.set_cond(20, true);
                    ctx.take_items(BONEPOWDER, -1);
                }
            }
            "32114-09.htm" => {
                if ctx.is_cond(23) {
                    ctx.give_items(EWA, 1);
                    ctx.exit_quest(false, true);
                }
            }
            "FA_2One" => {
                Self::note(ctx, "FA_2");
                htmltext = Self::song(
                    ctx,
                    14,
                    ["DO", "MI", "FA", "SOL", "FA_2"],
                    ["DO", "MI", "FA", "SOL", "FA_2"],
                    "32122-24.htm",
                    "32122-42.htm",
                );
            }
            "FA_2Two" => {
                Self::note(ctx, "FA_2");
                htmltext = Self::song(
                    ctx,
                    15,
                    ["FA", "SOL", "TI", "SOL_2", "FA_2"],
                    ["FA", "SOL", "TI", "SOL_2", "FA3_2"],
                    "32122-45.htm",
                    "32122-63.htm",
                );
            }
            "MI_2Tri" => {
                Self::note(ctx, "MI_2");
                htmltext = Self::song(
                    ctx,
                    16,
                    ["SOL", "FA", "MI", "FA_2", "MI_2"],
                    ["SOL", "FA", "MI", "FA_2", "MI_2"],
                    "32122-66.htm",
                    "32122-84.htm",
                );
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
                htmltext = if ctx.player_level() < 77 {
                    "32115-02.htm"
                } else if ctx.other_quest_completed(Q125) {
                    "32115-01.htm"
                } else {
                    "32115-04.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                let page: &str = match ctx.npc_id {
                    ASAMANAH => {
                        if cond == 1 {
                            ctx.set_cond(2, true);
                            "32115-11.htm"
                        } else if cond > 1 && cond < 20 {
                            "32115-12.htm"
                        } else if cond == 20 {
                            "32115-13.htm"
                        } else if cond == 21 {
                            "32115-22.htm"
                        } else if cond == 22 {
                            "32115-29.htm"
                        } else {
                            ""
                        }
                    }
                    ULU_KAIMU => match cond {
                        1 => "32119-01a.htm",
                        2 => "32119-02.htm",
                        3 => "32119-08.htm",
                        4 => "32119-09.htm",
                        c if c > 4 => "32119-12.htm",
                        _ => "",
                    },
                    BALU_KAIMU => match cond {
                        c if c < 5 => "32120-02.htm",
                        5 => "32120-01.htm",
                        6 => "32120-03.htm",
                        7 => "32120-08.htm",
                        _ => "32120-12.htm",
                    },
                    CHUTA_KAIMU => match cond {
                        c if c < 8 => "32121-02.htm",
                        8 => "32121-01.htm",
                        9 => "32121-03.htm",
                        10 => "32121-10.htm",
                        _ => "32121-16.htm",
                    },
                    WARRIOR_GRAVE => match cond {
                        c if c < 11 => "32122-02.htm",
                        11 => "32122-01.htm",
                        12 => "32122-15.htm",
                        13 => "32122-18.htm",
                        14 => "32122-24.htm",
                        15 => "32122-45.htm",
                        16 => "32122-66.htm",
                        17 => "32122-84.htm",
                        18 => "32122-91.htm",
                        _ => "",
                    },
                    SHILEN_STONE_STATUE => match cond {
                        c if c < 18 => "32109-03.htm",
                        18 => "32109-02.htm",
                        19 => "32109-05.htm",
                        _ => "32109-04.htm",
                    },
                    MUSHIKA => match cond {
                        c if c < 22 => "32114-02.htm",
                        22 => "32114-01.htm",
                        23 => "32114-04.htm",
                        _ => "",
                    },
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
