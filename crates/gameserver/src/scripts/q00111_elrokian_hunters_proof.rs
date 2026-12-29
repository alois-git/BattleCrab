//! Elrokian Hunter's Proof (111) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00111_ElrokianHuntersProof/Q00111_ElrokianHuntersProof.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const MARQUEZ: i32 = 32113;
const MUSHIKA: i32 = 32114;
const ASAMAH: i32 = 32115;
const KIRIKASHIN: i32 = 32116;
// Items
const DIARY_FRAGMENT: i32 = 8768;
const EXPEDITION_MEMBERS_LETTER: i32 = 8769;
const ORNITHOMINUS_CLAW: i32 = 8770;
const DEINONYCHUS_BONE: i32 = 8771;
const PACHYCEPHALOSAURUS_SKIN: i32 = 8772;
const PRACTICE_ELROKIAN_TRAP: i32 = 8773;

const DROP_CHANCE: f64 = 0.5;
const FRAGMENTS_NEEDED: i64 = 50;
const TROPHIES_NEEDED: i64 = 10;
const TROPHIES: [i32; 3] = [ORNITHOMINUS_CLAW, DEINONYCHUS_BONE, PACHYCEPHALOSAURUS_SKIN];

/// What a monster drops, and the step it drops it at.
fn drop_of(npc_id: i32) -> Option<(i32, i32)> {
    Some(match npc_id {
        22197 | 22198 | 22218 => (DIARY_FRAGMENT, 4),
        22201 | 22202 | 22219 => (ORNITHOMINUS_CLAW, 10),
        22204 | 22205 | 22220 => (DEINONYCHUS_BONE, 10),
        22208 | 22209 | 22210 | 22221 => (PACHYCEPHALOSAURUS_SKIN, 10),
        _ => return None,
    })
}

const KILL_IDS: [i32; 13] = [
    22197, 22198, 22218, 22201, 22202, 22219, 22204, 22205, 22220, 22208, 22209, 22210, 22221,
];

pub struct Q00111ElrokianHuntersProof;

impl QuestScript for Q00111ElrokianHuntersProof {
    fn id(&self) -> i32 {
        111
    }

    fn name(&self) -> &'static str {
        "Q00111_ElrokianHuntersProof"
    }

    fn description(&self) -> &'static str {
        "Elrokian Hunter's Proof"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00111_ElrokianHuntersProof"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MARQUEZ]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MARQUEZ, MUSHIKA, ASAMAH, KIRIKASHIN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_IDS
    }

    fn quest_items(&self) -> &[i32] {
        &[
            DIARY_FRAGMENT,
            EXPEDITION_MEMBERS_LETTER,
            ORNITHOMINUS_CLAW,
            DEINONYCHUS_BONE,
            PACHYCEPHALOSAURUS_SKIN,
            PRACTICE_ELROKIAN_TRAP,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "32113-002.htm" => {
                if ctx.is_created() && ctx.player_level() >= 75 {
                    ctx.start_quest();
                }
            }
            "32115-002.htm" => {
                if ctx.is_cond(2) {
                    ctx.set_cond(3, true);
                }
            }
            "32113-009.htm" => {
                if ctx.is_cond(3) {
                    ctx.set_cond(4, true);
                }
            }
            "32113-018.htm" => {
                if ctx.is_cond(5) {
                    ctx.set_cond(6, true);
                    ctx.take_items(DIARY_FRAGMENT, -1);
                    ctx.give_items(EXPEDITION_MEMBERS_LETTER, 1);
                }
            }
            "32116-003.htm" => {
                // No check of the letter: older versions took it one page too early.
                if ctx.is_cond(6) {
                    ctx.set_cond(7, false);
                    ctx.take_items(EXPEDITION_MEMBERS_LETTER, -1);
                    ctx.play_sound(QuestSound::ETCSOUND_ELROKI_SONG_FULL);
                }
            }
            "32116-005.htm" => {
                if ctx.is_cond(7) {
                    ctx.set_cond(8, true);
                }
            }
            "32115-004.htm" => {
                if ctx.is_cond(8) {
                    ctx.set_cond(9, true);
                }
            }
            "32115-006.htm" => {
                if ctx.is_cond(9) {
                    ctx.set_cond(10, true);
                }
            }
            "32116-007.htm" => {
                if ctx.is_cond(12) && ctx.has_quest_items(&[PRACTICE_ELROKIAN_TRAP]) {
                    ctx.take_items(PRACTICE_ELROKIAN_TRAP, -1);
                    ctx.give_items(8763, 1);
                    ctx.give_items(8764, 100);
                    ctx.give_adena(1022636, true);
                    ctx.exit_quest(false, true);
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
                    "32113-000.htm"
                } else {
                    "32113-001.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    MARQUEZ => {
                        if cond == 1 || cond == 2 {
                            htmltext = "32113-002.htm".into();
                        } else if cond == 3 {
                            htmltext = "32113-003.htm".into();
                        } else if cond == 4 {
                            htmltext = "32113-009.htm".into();
                        } else if cond == 5 {
                            htmltext = "32113-010.htm".into();
                        }
                    }
                    MUSHIKA => {
                        if cond == 1 {
                            ctx.set_cond(2, true);
                        }
                        htmltext = "32114-001.htm".into();
                    }
                    ASAMAH => {
                        if cond == 2 {
                            htmltext = "32115-001.htm".into();
                        } else if cond == 3 {
                            htmltext = "32115-002.htm".into();
                        } else if cond == 8 {
                            htmltext = "32115-003.htm".into();
                        } else if cond == 9 {
                            htmltext = "32115-004.htm".into();
                        } else if cond == 10 {
                            htmltext = "32115-006.htm".into();
                        } else if cond == 11 {
                            htmltext = "32115-007.htm".into();
                            ctx.set_cond(12, true);
                            ctx.take_items(DEINONYCHUS_BONE, -1);
                            ctx.take_items(ORNITHOMINUS_CLAW, -1);
                            ctx.take_items(PACHYCEPHALOSAURUS_SKIN, -1);
                            ctx.give_items(PRACTICE_ELROKIAN_TRAP, 3);
                        }
                    }
                    KIRIKASHIN => {
                        if cond < 6 {
                            htmltext = "32116-008.htm".into();
                        } else if cond == 6 {
                            htmltext = "32116-001.htm".into();
                        } else if cond == 7 {
                            htmltext = "32116-004.htm".into();
                        } else if cond == 12 {
                            htmltext = "32116-006.htm".into();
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
        let Some((item, hunting_step)) = drop_of(ctx.npc_id) else {
            return;
        };
        let Some(member) = ctx.random_nearby_party_member(None) else {
            return;
        };
        ctx.retarget(member);
        if !ctx.is_cond(hunting_step) {
            return;
        }
        if item == DIARY_FRAGMENT {
            if ctx.give_item_randomly(item, 1, FRAGMENTS_NEEDED, DROP_CHANCE, true) {
                ctx.set_cond(5, false);
            }
        } else if ctx.give_item_randomly(item, 1, TROPHIES_NEEDED, DROP_CHANCE, true)
            && TROPHIES.iter().all(|&trophy| ctx.quest_items_count(trophy) >= TROPHIES_NEEDED)
        {
            ctx.set_cond(11, false);
        }
    }
}
