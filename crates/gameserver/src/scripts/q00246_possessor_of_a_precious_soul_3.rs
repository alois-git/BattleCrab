//! Possessor of a Precious Soul - 3 (246) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00246_PossessorOfAPreciousSoul3/Q00246_PossessorOfAPreciousSoul3.java`,
//! with the party drops of the C4 server.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const CARADINE: i32 = 31740;
const OSSIAN: i32 = 31741;
const LADD: i32 = 30721;
// Items
const CARADINE_LETTER_2: i32 = 7678;
const WATERBINDER: i32 = 7591;
const EVERGREEN: i32 = 7592;
const RAIN_SONG: i32 = 7593;
const RELIC_BOX: i32 = 7594;
const CARADINE_LETTER_3: i32 = 7679;
// Mobs
const PILGRIM_OF_SPLENDOR: i32 = 21541;
const JUDGE_OF_SPLENDOR: i32 = 21544;
const BARAKIEL: i32 = 25325;

pub struct Q00246PossessorOfAPreciousSoul3;

/// Barakiel's rain song for one player at cond 4.
fn rain_song(ctx: &mut QuestCtx) {
    if ctx.has_qs() && ctx.is_cond(4) && ctx.is_subclass_active() && !ctx.has_quest_items(&[RAIN_SONG]) {
        ctx.give_items(RAIN_SONG, 1);
        ctx.set_cond(5, true);
    }
}

impl QuestScript for Q00246PossessorOfAPreciousSoul3 {
    fn id(&self) -> i32 {
        246
    }
    fn name(&self) -> &'static str {
        "Q00246_PossessorOfAPreciousSoul3"
    }
    fn description(&self) -> &'static str {
        "Possessor of a Precious Soul - 3"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00246_PossessorOfAPreciousSoul3"
    }
    fn start_npcs(&self) -> &[i32] {
        &[CARADINE]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[CARADINE, OSSIAN, LADD]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[PILGRIM_OF_SPLENDOR, JUDGE_OF_SPLENDOR, BARAKIEL]
    }
    fn quest_items(&self) -> &[i32] {
        &[WATERBINDER, EVERGREEN, RAIN_SONG, RELIC_BOX]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let ev = event.to_ascii_lowercase();
        // Caradine
        if ev == "31740-04.htm"
            && ctx.is_created()
            && ctx.is_subclass_active()
            && ctx.player_level() >= 65
            && ctx.has_quest_items(&[CARADINE_LETTER_2])
        {
            ctx.start_quest();
            ctx.take_items(CARADINE_LETTER_2, 1);
        }
        // Ossian
        else if ev == "31741-02.htm" && ctx.is_cond(1) {
            ctx.set_cond(2, false);
        } else if ev == "31741-05.htm" {
            if !(ctx.has_quest_items(&[WATERBINDER]) && ctx.has_quest_items(&[EVERGREEN])) {
                return None;
            }
            ctx.set_cond(4, false);
            ctx.take_items(WATERBINDER, 1);
            ctx.take_items(EVERGREEN, 1);
        } else if ev == "31741-08.htm" {
            if !ctx.has_quest_items(&[RAIN_SONG]) {
                return None;
            }
            ctx.set_cond(6, false);
            ctx.take_items(RAIN_SONG, -1);
            ctx.give_items(RELIC_BOX, 1);
        }
        // Ladd
        else if ev == "30721-02.htm" {
            if !ctx.has_quest_items(&[RELIC_BOX]) {
                return None;
            }
            ctx.take_items(RELIC_BOX, -1);
            ctx.give_items(CARADINE_LETTER_3, 1);
            ctx.add_exp_and_sp(719843, 0);
            ctx.exit_quest(false, false);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        match ctx.state() {
            state::CREATED => {
                if ctx.has_quest_items(&[CARADINE_LETTER_2]) {
                    if !ctx.is_subclass_active() || ctx.player_level() < 65 {
                        htmltext = "31740-02.htm".into();
                        ctx.exit_quest(true, false);
                    } else {
                        htmltext = "31740-01.htm".into();
                    }
                }
            }
            state::STARTED => {
                if !ctx.is_subclass_active() {
                    return Some(htmltext);
                }
                match ctx.npc_id {
                    CARADINE => {
                        if ctx.is_cond(1) {
                            htmltext = "31740-05.htm".into();
                        }
                    }
                    OSSIAN => match ctx.cond() {
                        1 => htmltext = "31741-01.htm".into(),
                        2 => htmltext = "31741-03.htm".into(),
                        3 => {
                            if ctx.has_quest_items(&[WATERBINDER]) && ctx.has_quest_items(&[EVERGREEN]) {
                                htmltext = "31741-04.htm".into();
                            }
                        }
                        4 => htmltext = "31741-06.htm".into(),
                        5 => {
                            if ctx.has_quest_items(&[RAIN_SONG]) {
                                htmltext = "31741-07.htm".into();
                            }
                        }
                        6 => htmltext = "31741-09.htm".into(),
                        _ => {}
                    },
                    LADD => {
                        if ctx.is_cond(6) && ctx.has_quest_items(&[RELIC_BOX]) {
                            htmltext = "30721-01.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc_id = ctx.npc_id;
        if npc_id == BARAKIEL {
            if let Some(members) = ctx.party_members() {
                for member in members {
                    if !ctx.within_party_range_of_npc(member) {
                        continue;
                    }
                    ctx.retarget(member);
                    rain_song(ctx);
                }
            } else {
                rain_song(ctx);
            }
            return;
        }
        let Some(member) = ctx.random_party_member_on_subclass(2) else {
            return;
        };
        ctx.retarget(member);
        if ctx.roll(10) >= 2 {
            return;
        }
        let (dropped, other) = if npc_id == PILGRIM_OF_SPLENDOR {
            (WATERBINDER, EVERGREEN)
        } else {
            (EVERGREEN, WATERBINDER)
        };
        // As in C4, the drop is lost when the picked member already has the item.
        if ctx.has_quest_items(&[dropped]) {
            return;
        }
        ctx.give_items(dropped, 1);
        if ctx.has_quest_items(&[other]) {
            ctx.set_cond(3, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
