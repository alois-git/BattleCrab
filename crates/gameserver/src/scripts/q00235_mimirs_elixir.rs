//! Quest 235: Mimir's Elixir.
//!
//! Pure Silver comes from quest 373, Supplier of Reagents. Nothing here gives it.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPCs
const JOAN: i32 = 30718;
const LADD: i32 = 30721;
const MIXING_URN: i32 = 31149;
// Items
const STAR_OF_DESTINY: i32 = 5011;
const PURE_SILVER: i32 = 6320;
const TRUE_GOLD: i32 = 6321;
const SAGE_STONE: i32 = 6322;
const BLOOD_FIRE: i32 = 6318;
const MIMIR_ELIXIR: i32 = 6319;
const MAGISTER_MIXING_STONE: i32 = 5905;
// Reward
const SCROLL_ENCHANT_WEAPON_A: i32 = 729;

pub struct Q00235MimirsElixir;

/// An urn step: its page if all of `needed` are held, else "31149-havent".
fn urn(ctx: &QuestCtx, event: &str, needed: &[i32]) -> String {
    if ctx.has_quest_items(needed) {
        event.into()
    } else {
        "31149-havent.htm".into()
    }
}

impl QuestScript for Q00235MimirsElixir {
    fn id(&self) -> i32 {
        235
    }
    fn name(&self) -> &'static str {
        "Q00235_MimirsElixir"
    }
    fn description(&self) -> &'static str {
        "Mimir's Elixir"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00235_MimirsElixir"
    }
    fn start_npcs(&self) -> &[i32] {
        &[LADD]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[LADD, JOAN, MIXING_URN]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[20965, 21090]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            PURE_SILVER,
            TRUE_GOLD,
            SAGE_STONE,
            BLOOD_FIRE,
            MAGISTER_MIXING_STONE,
            MIMIR_ELIXIR,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30721-06.htm" => {
                if ctx.is_created() && ctx.player_level() >= 75 {
                    ctx.start_quest();
                }
            }
            "30721-12.htm" => {
                if ctx.has_quest_items(&[TRUE_GOLD]) {
                    ctx.set_cond(6, true);
                    ctx.give_items(MAGISTER_MIXING_STONE, 1);
                }
            }
            "30721-16.htm" => {
                if ctx.has_quest_items(&[MIMIR_ELIXIR]) {
                    let player = ctx.player;
                    ctx.cast_visual_at(player, player, 4339, 1, 1);
                    ctx.take_items(MAGISTER_MIXING_STONE, -1);
                    ctx.take_items(MIMIR_ELIXIR, -1);
                    ctx.take_items(STAR_OF_DESTINY, -1);
                    ctx.give_items(SCROLL_ENCHANT_WEAPON_A, 1);
                    ctx.broadcast_social_action(player, 3);
                    ctx.exit_quest(false, true);
                }
            }
            "30718-03.htm" => {
                if ctx.is_cond(2) {
                    ctx.set_cond(3, true);
                }
            }
            "31149-02.htm" => htmltext = urn(ctx, event, &[MAGISTER_MIXING_STONE]),
            "31149-03.htm" => htmltext = urn(ctx, event, &[MAGISTER_MIXING_STONE, PURE_SILVER]),
            "31149-05.htm" => {
                htmltext = urn(ctx, event, &[MAGISTER_MIXING_STONE, PURE_SILVER, TRUE_GOLD])
            }
            "31149-07.htm" => {
                htmltext = urn(
                    ctx,
                    event,
                    &[MAGISTER_MIXING_STONE, PURE_SILVER, TRUE_GOLD, BLOOD_FIRE],
                );
            }
            "31149-success.htm" => {
                if ctx.has_quest_items(&[MAGISTER_MIXING_STONE, PURE_SILVER, TRUE_GOLD, BLOOD_FIRE])
                {
                    ctx.set_cond(8, true);
                    ctx.take_items(PURE_SILVER, -1);
                    ctx.take_items(TRUE_GOLD, -1);
                    ctx.take_items(BLOOD_FIRE, -1);
                    ctx.give_items(MIMIR_ELIXIR, 1);
                } else {
                    htmltext = "31149-havent.htm".into();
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
                htmltext = if ctx.player_level() < 75 {
                    "30721-01b.htm"
                } else if !ctx.has_quest_items(&[STAR_OF_DESTINY]) {
                    "30721-01a.htm"
                } else {
                    "30721-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    LADD => {
                        if cond == 1 {
                            if ctx.has_quest_items(&[PURE_SILVER]) {
                                htmltext = "30721-08.htm".into();
                                ctx.set_cond(2, true);
                            } else {
                                htmltext = "30721-07.htm".into();
                            }
                        } else if cond < 5 {
                            htmltext = "30721-10.htm".into();
                        } else if cond == 5 && ctx.has_quest_items(&[TRUE_GOLD]) {
                            htmltext = "30721-11.htm".into();
                        } else if cond == 6 || cond == 7 {
                            htmltext = "30721-13.htm".into();
                        } else if cond == 8 && ctx.has_quest_items(&[MIMIR_ELIXIR]) {
                            htmltext = "30721-14.htm".into();
                        }
                    }
                    JOAN => {
                        if cond == 2 {
                            htmltext = "30718-01.htm".into();
                        } else if cond == 3 {
                            htmltext = "30718-04.htm".into();
                        } else if cond == 4 && ctx.has_quest_items(&[SAGE_STONE]) {
                            htmltext = "30718-05.htm".into();
                            ctx.set_cond(5, true);
                            ctx.take_items(SAGE_STONE, -1);
                            ctx.give_items(TRUE_GOLD, 1);
                        } else if cond > 4 {
                            htmltext = "30718-06.htm".into();
                        }
                    }
                    // The urn gives the same first htm. Bypasses' events will do all the job.
                    MIXING_URN => htmltext = "31149-01.htm".into(),
                    _ => {}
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
        match ctx.npc_id {
            20965 => {
                if ctx.is_cond(3) && ctx.roll(10) < 2 {
                    ctx.give_items(SAGE_STONE, 1);
                    ctx.set_cond(4, true);
                }
            }
            21090 => {
                if ctx.is_cond(6) && ctx.roll(10) < 2 {
                    ctx.give_items(BLOOD_FIRE, 1);
                    ctx.set_cond(7, true);
                }
            }
            _ => {}
        }
    }
}
