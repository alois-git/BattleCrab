//! Quest 414: Path to an Orc Raider.
//!
//! There are two endings: Kasman (the heads of the betrayers, conditions 3 and 4) or Tazeer
//! (the head of a Timora Orc, conditions 5 to 7). The player chooses with Karukia's buttons
//! `30570-07a` and `30570-07b` at condition 2.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::npc::FirstAttackerMark;
use crate::model::quest::state;

// NPCs
const KARUKIA: i32 = 30570;
const KASMAN: i32 = 30501;
const TAZEER: i32 = 31978;
// Monsters
const GOBLIN_TOMB_RAIDER_LEADER: i32 = 20320;
const KURUKA_RATMAN_LEADER: i32 = 27045;
const UMBAR_ORC: i32 = 27054;
const TIMORA_ORC: i32 = 27320;
// Items
const GREEN_BLOOD: i32 = 1578;
const GOBLIN_DWELLING_MAP: i32 = 1579;
const KURUKA_RATMAN_TOOTH: i32 = 1580;
const BETRAYER_REPORT_1: i32 = 1589;
const BETRAYER_REPORT_2: i32 = 1590;
const HEAD_OF_BETRAYER: i32 = 1591;
const MARK_OF_RAIDER: i32 = 1592;
const TIMORA_ORC_HEAD: i32 = 8544;

/// `PlayerClass.ORC_FIGHTER` / `PlayerClass.ORC_RAIDER`.
const ORC_FIGHTER: i32 = 44;
const ORC_RAIDER: i32 = 45;

/// The Kuruka Ratman Leader the green blood summons stays 5 minutes.
const RATMAN_LEADER_DESPAWN_MS: u64 = 300_000;

pub struct Q00414PathOfTheOrcRaider;

fn award_mark_of_raider(ctx: &mut QuestCtx) {
    ctx.give_items(MARK_OF_RAIDER, 1);
    ctx.add_exp_and_sp(3200, 2360);
    let player = ctx.player;
    ctx.broadcast_social_action(player, 3);
    ctx.exit_quest(true, true);
}

impl QuestScript for Q00414PathOfTheOrcRaider {
    fn id(&self) -> i32 {
        414
    }

    fn name(&self) -> &'static str {
        "Q00414_PathOfTheOrcRaider"
    }

    fn description(&self) -> &'static str {
        "Path to an Orc Raider"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00414_PathOfTheOrcRaider"
    }

    fn start_npcs(&self) -> &[i32] {
        &[KARUKIA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[KARUKIA, KASMAN, TAZEER]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            GOBLIN_TOMB_RAIDER_LEADER,
            KURUKA_RATMAN_LEADER,
            UMBAR_ORC,
            TIMORA_ORC,
        ]
    }

    fn attack_npcs(&self) -> &[i32] {
        &[GOBLIN_TOMB_RAIDER_LEADER, KURUKA_RATMAN_LEADER, UMBAR_ORC]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            GREEN_BLOOD,
            GOBLIN_DWELLING_MAP,
            KURUKA_RATMAN_TOOTH,
            BETRAYER_REPORT_1,
            BETRAYER_REPORT_2,
            HEAD_OF_BETRAYER,
            TIMORA_ORC_HEAD,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30570-05.htm" => {
                if ctx.player_class_id() != ORC_FIGHTER {
                    htmltext = if ctx.player_class_id() == ORC_RAIDER {
                        "30570-02a.htm"
                    } else {
                        "30570-03.htm"
                    }
                    .into();
                } else if ctx.player_level() < 19 {
                    htmltext = "30570-02.htm".into();
                } else if ctx.has_quest_items(&[MARK_OF_RAIDER]) {
                    htmltext = "30570-04.htm".into();
                } else {
                    ctx.start_quest();
                    ctx.give_items(GOBLIN_DWELLING_MAP, 1);
                }
            }
            "30570-07a.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[GOBLIN_DWELLING_MAP]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(GOBLIN_DWELLING_MAP, -1);
                    ctx.take_items(KURUKA_RATMAN_TOOTH, -1);
                    ctx.give_items(BETRAYER_REPORT_1, 1);
                    ctx.give_items(BETRAYER_REPORT_2, 1);
                }
            }
            "30570-07b.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[GOBLIN_DWELLING_MAP]) {
                    ctx.set_cond(5, true);
                    ctx.take_items(GOBLIN_DWELLING_MAP, -1);
                    ctx.take_items(KURUKA_RATMAN_TOOTH, -1);
                    ctx.give_items(BETRAYER_REPORT_2, 1);
                }
            }
            "31978-03.htm" => {
                if ctx.is_cond(5) {
                    ctx.set_cond(6, true);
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
            state::CREATED => htmltext = "30570-01.htm".into(),
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    KARUKIA => {
                        if cond == 1 {
                            htmltext = "30570-06.htm".into();
                        } else if cond == 2 {
                            htmltext = "30570-07.htm".into();
                        } else if cond == 3 || cond == 4 {
                            htmltext = "30570-08.htm".into();
                        } else if cond == 5 {
                            htmltext = "30570-07b.htm".into();
                        }
                    }
                    KASMAN => {
                        if cond == 3 {
                            htmltext = if ctx.has_quest_items(&[HEAD_OF_BETRAYER]) {
                                "30501-02.htm"
                            } else {
                                "30501-01.htm"
                            }
                            .into();
                        } else if cond == 4 {
                            htmltext = "30501-03.htm".into();
                            ctx.take_items(BETRAYER_REPORT_1, -1);
                            ctx.take_items(BETRAYER_REPORT_2, -1);
                            ctx.take_items(HEAD_OF_BETRAYER, -1);
                            award_mark_of_raider(ctx);
                        }
                    }
                    TAZEER => {
                        if cond == 5 {
                            htmltext = "31978-01.htm".into();
                        } else if cond == 6 {
                            htmltext = "31978-04.htm".into();
                        } else if cond == 7 {
                            htmltext = "31978-05.htm".into();
                            ctx.take_items(BETRAYER_REPORT_2, -1);
                            ctx.take_items(TIMORA_ORC_HEAD, -1);
                            award_mark_of_raider(ctx);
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
        // The Timora Orc pays its killer.
        if ctx.npc_id != TIMORA_ORC && !ctx.retarget_to_first_attacker(FirstAttackerMark::Shared) {
            return;
        }
        if !ctx.is_started() {
            return;
        }

        match ctx.npc_id {
            GOBLIN_TOMB_RAIDER_LEADER => {
                if ctx.is_cond(1) {
                    if ctx.quest_items_count(GREEN_BLOOD) <= i64::from(ctx.roll(20)) {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        ctx.give_items(GREEN_BLOOD, 1);
                    } else {
                        ctx.take_items(GREEN_BLOOD, -1);
                        let npc = ctx.npc;
                        ctx.add_spawn_at_object(
                            KURUKA_RATMAN_LEADER,
                            npc,
                            false,
                            RATMAN_LEADER_DESPAWN_MS,
                        );
                    }
                }
            }
            KURUKA_RATMAN_LEADER => {
                if ctx.is_cond(1) && ctx.quest_items_count(KURUKA_RATMAN_TOOTH) < 10 {
                    ctx.give_items(KURUKA_RATMAN_TOOTH, 1);
                    if ctx.quest_items_count(KURUKA_RATMAN_TOOTH) >= 10 {
                        ctx.set_cond(2, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            UMBAR_ORC => {
                if ctx.is_cond(3) && ctx.quest_items_count(HEAD_OF_BETRAYER) < 2 && ctx.roll(10) < 2
                {
                    ctx.give_items(HEAD_OF_BETRAYER, 1);
                    if ctx.quest_items_count(HEAD_OF_BETRAYER) >= 2 {
                        ctx.set_cond(4, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            TIMORA_ORC => {
                if ctx.is_cond(6) && ctx.roll(10) < 6 {
                    ctx.give_items(TIMORA_ORC_HEAD, 1);
                    ctx.set_cond(7, true);
                }
            }
            _ => {}
        }
    }
}
