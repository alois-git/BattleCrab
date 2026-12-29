//! Path to a Palus Knight (410) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00410_PathOfThePalusKnight/Q00410_PathOfThePalusKnight.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::npc::FirstAttackerMark;
use crate::model::quest::state;

// NPCs
const KALINTA: i32 = 30422;
const VIRGIL: i32 = 30329;
// Monsters
const POISON_SPIDER: i32 = 20038;
const ARACHNID_TRACKER: i32 = 20043;
const LYCANTHROPE: i32 = 20049;
// Items
const PALUS_TALISMAN: i32 = 1237;
const LYCANTHROPE_SKULL: i32 = 1238;
const VIRGIL_LETTER: i32 = 1239;
const MORTE_TALISMAN: i32 = 1240;
const PREDATOR_CARAPACE: i32 = 1241;
const ARACHNID_TRACKER_SILK: i32 = 1242;
const COFFIN_OF_ETERNAL_REST: i32 = 1243;
const GAZE_OF_ABYSS: i32 = 1244;

/// `PlayerClass.DARK_FIGHTER` / `PlayerClass.PALUS_KNIGHT`.
const DARK_FIGHTER: i32 = 31;
const PALUS_KNIGHT: i32 = 32;

pub struct Q00410PathOfThePalusKnight;

impl QuestScript for Q00410PathOfThePalusKnight {
    fn id(&self) -> i32 {
        410
    }

    fn name(&self) -> &'static str {
        "Q00410_PathOfThePalusKnight"
    }

    fn description(&self) -> &'static str {
        "Path to a Palus Knight"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00410_PathOfThePalusKnight"
    }

    fn start_npcs(&self) -> &[i32] {
        &[VIRGIL]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[VIRGIL, KALINTA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[POISON_SPIDER, ARACHNID_TRACKER, LYCANTHROPE]
    }

    fn attack_npcs(&self) -> &[i32] {
        self.kill_npcs()
    }

    fn quest_items(&self) -> &[i32] {
        &[
            PALUS_TALISMAN,
            LYCANTHROPE_SKULL,
            VIRGIL_LETTER,
            MORTE_TALISMAN,
            PREDATOR_CARAPACE,
            ARACHNID_TRACKER_SILK,
            COFFIN_OF_ETERNAL_REST,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30329-05.htm" => {
                if ctx.player_class_id() != DARK_FIGHTER {
                    htmltext = if ctx.player_class_id() == PALUS_KNIGHT {
                        "30329-02a.htm"
                    } else {
                        "30329-03.htm"
                    }
                    .into();
                } else if ctx.player_level() < 19 {
                    htmltext = "30329-02.htm".into();
                } else if ctx.has_quest_items(&[GAZE_OF_ABYSS]) {
                    htmltext = "30329-04.htm".into();
                }
            }
            "30329-06.htm" => {
                if ctx.is_created()
                    && ctx.player_class_id() == DARK_FIGHTER
                    && ctx.player_level() >= 19
                {
                    ctx.start_quest();
                    ctx.give_items(PALUS_TALISMAN, 1);
                }
            }
            "30329-10.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[PALUS_TALISMAN]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(LYCANTHROPE_SKULL, -1);
                    ctx.take_items(PALUS_TALISMAN, -1);
                    ctx.give_items(VIRGIL_LETTER, 1);
                }
            }
            "30422-02.htm" => {
                if ctx.is_cond(3) && ctx.has_quest_items(&[VIRGIL_LETTER]) {
                    ctx.set_cond(4, true);
                    ctx.take_items(VIRGIL_LETTER, -1);
                    ctx.give_items(MORTE_TALISMAN, 1);
                }
            }
            "30422-06.htm" => {
                if ctx.is_cond(5) && ctx.has_quest_items(&[MORTE_TALISMAN]) {
                    ctx.set_cond(6, true);
                    ctx.take_items(ARACHNID_TRACKER_SILK, -1);
                    ctx.take_items(MORTE_TALISMAN, -1);
                    ctx.take_items(PREDATOR_CARAPACE, -1);
                    ctx.give_items(COFFIN_OF_ETERNAL_REST, 1);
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
            state::CREATED => htmltext = "30329-01.htm".into(),
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    VIRGIL => {
                        if cond == 1 {
                            htmltext = if !ctx.has_quest_items(&[LYCANTHROPE_SKULL]) {
                                "30329-07.htm"
                            } else {
                                "30329-08.htm"
                            }
                            .into();
                        } else if cond == 2 {
                            htmltext = "30329-09.htm".into();
                        } else if cond > 2 && cond < 6 {
                            htmltext = "30329-12.htm".into();
                        } else if cond == 6 {
                            htmltext = "30329-11.htm".into();
                            ctx.take_items(COFFIN_OF_ETERNAL_REST, -1);
                            ctx.give_items(GAZE_OF_ABYSS, 1);
                            ctx.add_exp_and_sp(3200, 1500);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(true, true);
                        }
                    }
                    KALINTA => {
                        if cond == 3 {
                            htmltext = "30422-01.htm".into();
                        } else if cond == 4 {
                            htmltext = if !ctx.has_quest_items(&[ARACHNID_TRACKER_SILK])
                                || !ctx.has_quest_items(&[PREDATOR_CARAPACE])
                            {
                                "30422-03.htm"
                            } else {
                                "30422-04.htm"
                            }
                            .into();
                        } else if cond == 5 {
                            htmltext = "30422-05.htm".into();
                        } else if cond == 6 {
                            htmltext = "30422-06.htm".into();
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
            LYCANTHROPE => {
                if ctx.is_cond(1) && ctx.quest_items_count(LYCANTHROPE_SKULL) < 13 {
                    ctx.give_items(LYCANTHROPE_SKULL, 1);
                    if ctx.quest_items_count(LYCANTHROPE_SKULL) >= 13 {
                        ctx.set_cond(2, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            ARACHNID_TRACKER => {
                if ctx.is_cond(4) && ctx.quest_items_count(ARACHNID_TRACKER_SILK) < 5 {
                    ctx.give_items(ARACHNID_TRACKER_SILK, 1);
                    if ctx.quest_items_count(ARACHNID_TRACKER_SILK) >= 5
                        && ctx.has_quest_items(&[PREDATOR_CARAPACE])
                    {
                        ctx.set_cond(5, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            POISON_SPIDER => {
                if ctx.is_cond(4) && !ctx.has_quest_items(&[PREDATOR_CARAPACE]) {
                    ctx.give_items(PREDATOR_CARAPACE, 1);
                    if ctx.quest_items_count(ARACHNID_TRACKER_SILK) >= 5 {
                        ctx.set_cond(5, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            _ => {}
        }
    }
}
