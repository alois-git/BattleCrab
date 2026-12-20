//! Let's Become a Royal Member! (381) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00381_LetsBecomeARoyalMember/Q00381_LetsBecomeARoyalMember.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const SORINT: i32 = 30232;
const SANDRA: i32 = 30090;
// Monsters
const ANCIENT_GARGOYLE: i32 = 21018;
const FALLEN_CHIEFTAIN_VEGUS: i32 = 27316;
// Items
const KAIL_COIN: i32 = 5899;
const COIN_ALBUM: i32 = 5900;
const GOLDEN_CLOVER_COIN: i32 = 7569;
const COIN_COLLECTOR_MEMBERSHIP: i32 = 3813;
const ROYAL_MEMBERSHIP: i32 = 5898;
const MIN_LEVEL: i32 = 55;
/// Sandra's own step: 1 once she has asked for the golden clover coin.
const SANDRA_COND: &str = "aCond";

pub struct Q00381LetsBecomeARoyalMember;

impl QuestScript for Q00381LetsBecomeARoyalMember {
    fn id(&self) -> i32 {
        381
    }

    fn name(&self) -> &'static str {
        "Q00381_LetsBecomeARoyalMember"
    }

    fn description(&self) -> &'static str {
        "Let's Become a Royal Member!"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00381_LetsBecomeARoyalMember"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SORINT]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[SORINT, SANDRA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[ANCIENT_GARGOYLE, FALLEN_CHIEFTAIN_VEGUS]
    }

    fn quest_items(&self) -> &[i32] {
        &[KAIL_COIN, GOLDEN_CLOVER_COIN]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30090-02.htm" {
            ctx.set_var(SANDRA_COND, "1");
        } else if event == "30232-03.htm"
            && ctx.is_created()
            && ctx.player_level() >= MIN_LEVEL
            && ctx.has_quest_items(&[COIN_COLLECTOR_MEMBERSHIP])
        {
            ctx.start_quest();
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL || !ctx.has_quest_items(&[COIN_COLLECTOR_MEMBERSHIP]) {
                    "30232-02.htm"
                } else {
                    "30232-01.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                SORINT => {
                    if !ctx.has_quest_items(&[KAIL_COIN]) {
                        htmltext = "30232-04.htm".into();
                    } else if !ctx.has_quest_items(&[COIN_ALBUM]) {
                        htmltext = "30232-05.htm".into();
                    } else {
                        htmltext = "30232-06.htm".into();
                        ctx.take_items(KAIL_COIN, -1);
                        ctx.take_items(COIN_ALBUM, -1);
                        ctx.give_items(ROYAL_MEMBERSHIP, 1);
                        ctx.exit_quest(true, true);
                    }
                }
                SANDRA => {
                    if ctx.has_quest_items(&[COIN_ALBUM]) {
                        htmltext = "30090-05.htm".into();
                    } else if ctx.get_int(SANDRA_COND) == 0 {
                        htmltext = "30090-01.htm".into();
                    } else if !ctx.has_quest_items(&[GOLDEN_CLOVER_COIN]) {
                        htmltext = "30090-03.htm".into();
                    } else {
                        htmltext = "30090-04.htm".into();
                        ctx.take_items(GOLDEN_CLOVER_COIN, -1);
                        ctx.give_items(COIN_ALBUM, 1);
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        if ctx.npc_id == ANCIENT_GARGOYLE {
            if !ctx.has_quest_items(&[KAIL_COIN]) && ctx.roll(100) < 5 {
                ctx.give_items(KAIL_COIN, 1);
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        } else if ctx.get_int(SANDRA_COND) == 1 && !ctx.has_quest_items(&[GOLDEN_CLOVER_COIN]) {
            ctx.give_items(GOLDEN_CLOVER_COIN, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
