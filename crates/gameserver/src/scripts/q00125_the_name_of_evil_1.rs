//! The Name of Evil - 1 (125) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00125_TheNameOfEvil1/Q00125_TheNameOfEvil1.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

const MUSHIKA: i32 = 32114;
const KARAKAWEI: i32 = 32117;
const ULU_KAIMU: i32 = 32119;
const BALU_KAIMU: i32 = 32120;
const CHUTA_KAIMU: i32 = 32121;
const ORNITHOMIMUS_CLAW: i32 = 8779;
const DEINONYCHUS_BONE: i32 = 8780;
const EPITAPH_OF_WISDOM: i32 = 8781;
const GAZKH_FRAGMENT: i32 = 8782;
/// `Q00124_MeetingTheElroki.class.getSimpleName()`.
const Q124: &str = "Q00124_MeetingTheElroki";
/// The Kaimu's representation cast (`SkillData.getSkill(5089, 1)`).
const KAIMU_CAST: i32 = 5089;

fn ornithomimus(npc_id: i32) -> Option<i32> {
    matches!(npc_id, 22200 | 22201 | 22202 | 22219 | 22224).then_some(50)
}

fn deinonychus(npc_id: i32) -> Option<i32> {
    matches!(npc_id, 22203 | 22204 | 22205 | 22220 | 22225).then_some(50)
}

pub struct Q00125TheNameOfEvil1;

impl Q00125TheNameOfEvil1 {
    /// `npc.doCast(SkillData.getSkill(5089, 1))` — at the talking player.
    fn kaimu_cast(ctx: &mut QuestCtx) {
        let (npc, player) = (ctx.npc, ctx.player);
        ctx.npc_cast(npc, player, KAIMU_CAST, 1);
    }
}

impl QuestScript for Q00125TheNameOfEvil1 {
    fn id(&self) -> i32 {
        125
    }
    fn name(&self) -> &'static str {
        "Q00125_TheNameOfEvil1"
    }
    fn description(&self) -> &'static str {
        "The Name of Evil - 1"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00125_TheNameOfEvil1"
    }
    fn start_npcs(&self) -> &[i32] {
        &[MUSHIKA]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[MUSHIKA, KARAKAWEI, ULU_KAIMU, BALU_KAIMU, CHUTA_KAIMU]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            22200, 22201, 22202, 22219, 22224, 22203, 22204, 22205, 22220, 22225,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            ORNITHOMIMUS_CLAW,
            DEINONYCHUS_BONE,
            EPITAPH_OF_WISDOM,
            GAZKH_FRAGMENT,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "32114-05.htm" => {
                if ctx.is_created() && ctx.player_level() >= 76 {
                    ctx.start_quest();
                }
            }
            "32114-09.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    ctx.give_items(GAZKH_FRAGMENT, 1);
                }
            }
            "32117-08.htm" => {
                if ctx.is_cond(2) {
                    ctx.set_cond(3, true);
                }
            }
            "32117-14.htm" => {
                if ctx.is_cond(4) {
                    ctx.set_cond(5, true);
                }
            }
            "32119-14.htm" => {
                if ctx.is_cond(5) {
                    ctx.set_cond(6, true);
                }
            }
            "32120-15.htm" => {
                if ctx.is_cond(6) {
                    ctx.set_cond(7, true);
                }
            }
            "32121-16.htm" => {
                if ctx.is_cond(7) && ctx.has_quest_items(&[GAZKH_FRAGMENT]) {
                    ctx.set_cond(8, true);
                    ctx.take_items(GAZKH_FRAGMENT, -1);
                    ctx.give_items(EPITAPH_OF_WISDOM, 1);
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
                htmltext = if ctx.other_quest_completed(Q124) && ctx.player_level() >= 76 {
                    "32114-01.htm"
                } else {
                    "32114-00.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    MUSHIKA => {
                        if cond == 1 {
                            htmltext = "32114-07.htm".into();
                        } else if cond == 2 {
                            htmltext = "32114-10.htm".into();
                        } else if cond > 2 && cond < 8 {
                            htmltext = "32114-11.htm".into();
                        } else if cond == 8 {
                            htmltext = "32114-12.htm".into();
                            ctx.take_items(EPITAPH_OF_WISDOM, -1);
                            ctx.exit_quest(false, true);
                        }
                    }
                    KARAKAWEI => {
                        if cond == 2 {
                            htmltext = "32117-01.htm".into();
                        } else if cond == 3 {
                            htmltext = "32117-09.htm".into();
                        } else if cond == 4 {
                            if ctx.quest_items_count(ORNITHOMIMUS_CLAW) >= 2
                                && ctx.quest_items_count(DEINONYCHUS_BONE) >= 2
                            {
                                htmltext = "32117-10.htm".into();
                                ctx.take_items(ORNITHOMIMUS_CLAW, -1);
                                ctx.take_items(DEINONYCHUS_BONE, -1);
                                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                            } else {
                                htmltext = "32117-09.htm".into();
                                ctx.set_cond(3, false);
                            }
                        } else if cond == 5 {
                            htmltext = "32117-15.htm".into();
                        } else if cond == 6 || cond == 7 {
                            htmltext = "32117-16.htm".into();
                        } else if cond == 8 {
                            htmltext = "32117-17.htm".into();
                        }
                    }
                    ULU_KAIMU => {
                        if cond == 5 {
                            Self::kaimu_cast(ctx);
                            htmltext = "32119-01.htm".into();
                        } else if cond == 6 {
                            htmltext = "32119-14.htm".into();
                        }
                    }
                    BALU_KAIMU => {
                        if cond == 6 {
                            Self::kaimu_cast(ctx);
                            htmltext = "32120-01.htm".into();
                        } else if cond == 7 {
                            htmltext = "32120-16.htm".into();
                        }
                    }
                    CHUTA_KAIMU => {
                        if cond == 7 {
                            Self::kaimu_cast(ctx);
                            htmltext = "32121-01.htm".into();
                        } else if cond == 8 {
                            htmltext = "32121-17.htm".into();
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
        let Some(party_member) = ctx.random_party_member_cond(3) else {
            return;
        };
        // As in CT_0: the claws and bones go to the killer, the cond to the
        // chosen member.
        let npc_id = ctx.npc_id;
        if let Some(chance) = ornithomimus(npc_id) {
            if ctx.quest_items_count(ORNITHOMIMUS_CLAW) < 2 && ctx.roll(1000) < chance {
                ctx.give_items(ORNITHOMIMUS_CLAW, 1);
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            }
        } else if let Some(chance) = deinonychus(npc_id)
            && ctx.quest_items_count(DEINONYCHUS_BONE) < 2
            && ctx.roll(1000) < chance
        {
            ctx.give_items(DEINONYCHUS_BONE, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
        if ctx.quest_items_count(ORNITHOMIMUS_CLAW) >= 2
            && ctx.quest_items_count(DEINONYCHUS_BONE) >= 2
        {
            ctx.retarget(party_member);
            ctx.set_cond(4, true);
        }
    }
}
