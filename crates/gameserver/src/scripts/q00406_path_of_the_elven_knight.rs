//! Path to an Elven Knight (406) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00406_PathOfTheElvenKnight/Q00406_PathOfTheElvenKnight.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::npc::FirstAttackerMark;
use crate::model::quest::state;

// NPCs
const SORIUS: i32 = 30327;
const KLUTO: i32 = 30317;
// Items
const SORIUS_LETTER: i32 = 1202;
const KLUTO_BOX: i32 = 1203;
const ELVEN_KNIGHT_BROOCH: i32 = 1204;
const TOPAZ_PIECE: i32 = 1205;
const EMERALD_PIECE: i32 = 1206;
const KLUTO_MEMO: i32 = 1276;

/// `PlayerClass.ELVEN_FIGHTER` / `PlayerClass.ELVEN_KNIGHT`.
const ELVEN_FIGHTER: i32 = 18;
const ELVEN_KNIGHT: i32 = 19;

pub struct Q00406PathOfTheElvenKnight;

/// A collection drop: `chance` out of 10 while at `cond`, up to 20 pieces,
/// then `next_cond`.
fn collect_piece(ctx: &mut QuestCtx, cond: i32, chance: i32, piece: i32, next_cond: i32) {
    if ctx.is_cond(cond) && ctx.roll(10) < chance && ctx.quest_items_count(piece) < 20 {
        ctx.give_items(piece, 1);
        if ctx.quest_items_count(piece) >= 20 {
            ctx.set_cond(next_cond, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

impl QuestScript for Q00406PathOfTheElvenKnight {
    fn id(&self) -> i32 {
        406
    }

    fn name(&self) -> &'static str {
        "Q00406_PathOfTheElvenKnight"
    }

    fn description(&self) -> &'static str {
        "Path to an Elven Knight"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00406_PathOfTheElvenKnight"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SORIUS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[SORIUS, KLUTO]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[20035, 20042, 20045, 20051, 20054, 20060, 20782]
    }

    fn attack_npcs(&self) -> &[i32] {
        self.kill_npcs()
    }

    fn quest_items(&self) -> &[i32] {
        &[SORIUS_LETTER, KLUTO_BOX, TOPAZ_PIECE, EMERALD_PIECE, KLUTO_MEMO]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30327-05.htm" => {
                if ctx.player_class_id() != ELVEN_FIGHTER {
                    htmltext = if ctx.player_class_id() == ELVEN_KNIGHT {
                        "30327-02a.htm"
                    } else {
                        "30327-02.htm"
                    }
                    .into();
                } else if ctx.player_level() < 19 {
                    htmltext = "30327-03.htm".into();
                } else if ctx.has_quest_items(&[ELVEN_KNIGHT_BROOCH]) {
                    htmltext = "30327-04.htm".into();
                }
            }
            "30327-06.htm" => {
                if ctx.is_created()
                    && ctx.player_class_id() == ELVEN_FIGHTER
                    && ctx.player_level() >= 19
                {
                    ctx.start_quest();
                }
            }
            "30317-02.htm" => {
                if ctx.is_cond(3) && ctx.has_quest_items(&[SORIUS_LETTER]) {
                    ctx.set_cond(4, true);
                    ctx.take_items(SORIUS_LETTER, -1);
                    ctx.give_items(KLUTO_MEMO, 1);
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
            state::CREATED => htmltext = "30327-01.htm".into(),
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    SORIUS => {
                        if cond == 1 {
                            htmltext = if !ctx.has_quest_items(&[TOPAZ_PIECE]) {
                                "30327-07.htm"
                            } else {
                                "30327-08.htm"
                            }
                            .into();
                        } else if cond == 2 {
                            htmltext = "30327-09.htm".into();
                            ctx.set_cond(3, true);
                            ctx.give_items(SORIUS_LETTER, 1);
                        } else if cond > 2 && cond < 6 {
                            htmltext = "30327-11.htm".into();
                        } else if cond == 6 {
                            htmltext = "30327-10.htm".into();
                            ctx.take_items(KLUTO_BOX, -1);
                            ctx.take_items(KLUTO_MEMO, -1);
                            ctx.give_items(ELVEN_KNIGHT_BROOCH, 1);
                            ctx.add_exp_and_sp(3200, 2280);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(true, true);
                        }
                    }
                    KLUTO => {
                        if cond == 3 {
                            htmltext = "30317-01.htm".into();
                        } else if cond == 4 {
                            htmltext = if !ctx.has_quest_items(&[EMERALD_PIECE]) {
                                "30317-03.htm"
                            } else {
                                "30317-04.htm"
                            }
                            .into();
                        } else if cond == 5 {
                            htmltext = "30317-05.htm".into();
                            ctx.set_cond(6, true);
                            ctx.take_items(EMERALD_PIECE, -1);
                            ctx.take_items(TOPAZ_PIECE, -1);
                            ctx.give_items(KLUTO_BOX, 1);
                        } else if cond == 6 {
                            htmltext = "30317-06.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        ctx.mark_first_attacker();
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.retarget_to_first_attacker(FirstAttackerMark::Shared) {
            return;
        }

        match ctx.npc_id {
            20035 | 20042 | 20045 | 20051 | 20054 | 20060 => {
                collect_piece(ctx, 1, 7, TOPAZ_PIECE, 2);
            }
            20782 => collect_piece(ctx, 4, 5, EMERALD_PIECE, 5),
            _ => {}
        }
    }
}
