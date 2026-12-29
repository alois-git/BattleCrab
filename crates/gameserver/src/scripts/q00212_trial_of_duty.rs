//! Trial of Duty (212) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00212_TrialOfDuty/Q00212_TrialOfDuty.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_35, killer_is_in_range};

// NPCs
const HANNAVALT: i32 = 30109;
const DUSTIN: i32 = 30116;
const SIR_COLLIN: i32 = 30311;
const SIR_ARON: i32 = 30653;
const SIR_KIEL: i32 = 30654;
const SILVERSHADOW: i32 = 30655;
const SPIRIT_TALIANUS: i32 = 30656;
// Items
const LETTER_OF_DUSTIN: i32 = 2634;
const KNIGHTS_TEAR: i32 = 2635;
const MIRROR_OF_ORPIC: i32 = 2636;
const TEAR_OF_CONFESSION: i32 = 2637;
const REPORT_PIECE_1: i32 = 2638;
const REPORT_PIECE_2: i32 = 2639;
const TEAR_OF_LOYALTY: i32 = 2640;
const MILITAS_ARTICLE: i32 = 2641;
const SAINTS_ASHES_URN: i32 = 2642;
const ATHEBALDT_SKULL: i32 = 2643;
const ATHEBALDT_RIBS: i32 = 2644;
const ATHEBALDT_SHIN: i32 = 2645;
const LETTER_OF_WINDAWOOD: i32 = 2646;
const OLD_KNIGHT_SWORD: i32 = 3027;
// Rewards
const MARK_OF_DUTY: i32 = 2633;
// `PlayerClass` ordinals.
const KNIGHT: i32 = 4;
const ELVEN_KNIGHT: i32 = 19;
const PALUS_KNIGHT: i32 = 32;

pub struct Q00212TrialOfDuty;

/// Whether this kill calls the spirit. The first kills never do. After them, each
/// kill that calls nothing makes the next one `chance_step_percent` more likely.
/// The count starts again when the spirit appears.
fn spirit_appears(
    ctx: &mut QuestCtx,
    kills_var: &str,
    kills_without_chance: i32,
    chance_step_percent: i32,
) -> bool {
    let earlier_kills = ctx.get_int(kills_var);
    let chance_percent = (earlier_kills - kills_without_chance) * chance_step_percent;
    let appears = chance_percent > 0 && ctx.roll(100) < chance_percent;
    let kills = if appears { 0 } else { earlier_kills + 1 };
    ctx.set_var(kills_var, kills.to_string());
    appears
}

impl QuestScript for Q00212TrialOfDuty {
    fn id(&self) -> i32 {
        212
    }
    fn name(&self) -> &'static str {
        "Q00212_TrialOfDuty"
    }
    fn description(&self) -> &'static str {
        "Trial of Duty"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00212_TrialOfDuty"
    }
    fn start_npcs(&self) -> &[i32] {
        &[HANNAVALT]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[
            HANNAVALT,
            DUSTIN,
            SIR_COLLIN,
            SIR_ARON,
            SIR_KIEL,
            SILVERSHADOW,
            SPIRIT_TALIANUS,
        ]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            20144, 20190, 20191, 20200, 20201, 20270, 27119, 20577, 20578, 20579, 20580, 20581,
            20582,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            LETTER_OF_DUSTIN,
            KNIGHTS_TEAR,
            MIRROR_OF_ORPIC,
            TEAR_OF_CONFESSION,
            REPORT_PIECE_1,
            REPORT_PIECE_2,
            TEAR_OF_LOYALTY,
            MILITAS_ARTICLE,
            SAINTS_ASHES_URN,
            ATHEBALDT_SKULL,
            ATHEBALDT_RIBS,
            ATHEBALDT_SHIN,
            LETTER_OF_WINDAWOOD,
            OLD_KNIGHT_SWORD,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30109-04.htm" && ctx.is_created() && ctx.player_level() >= 35 {
            ctx.start_quest();
            if give_diamonds_of_level_35(ctx) {
                htmltext = "30109-04a.htm".into();
            }
        } else if event == "30116-05.htm"
            && ctx.is_cond(13)
            && ctx.has_quest_items(&[TEAR_OF_LOYALTY])
        {
            ctx.set_cond(14, true);
            ctx.take_items(TEAR_OF_LOYALTY, -1);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                let class = ctx.player_class_id();
                htmltext = if class != KNIGHT && class != ELVEN_KNIGHT && class != PALUS_KNIGHT {
                    "30109-02.htm"
                } else if ctx.player_level() < 35 {
                    "30109-01.htm"
                } else {
                    "30109-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    HANNAVALT => {
                        if cond == 18 {
                            htmltext = "30109-05.htm".into();
                            ctx.take_items(LETTER_OF_DUSTIN, -1);
                            ctx.give_items(MARK_OF_DUTY, 1);
                            ctx.add_exp_and_sp(79832, 3750);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                        } else {
                            htmltext = "30109-04a.htm".into();
                        }
                    }
                    SIR_ARON => {
                        if cond == 1 {
                            htmltext = "30653-01.htm".into();
                            ctx.set_cond(2, true);
                            ctx.give_items(OLD_KNIGHT_SWORD, 1);
                        } else if cond == 2 {
                            htmltext = "30653-02.htm".into();
                        } else if cond == 3 {
                            htmltext = "30653-03.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(KNIGHTS_TEAR, -1);
                            ctx.take_items(OLD_KNIGHT_SWORD, 1);
                        } else if cond > 3 {
                            htmltext = "30653-04.htm".into();
                        }
                    }
                    SIR_KIEL => {
                        if cond == 4 {
                            htmltext = "30654-01.htm".into();
                            ctx.set_cond(5, true);
                        } else if cond == 5 {
                            htmltext = "30654-02.htm".into();
                        } else if cond == 6 {
                            htmltext = "30654-03.htm".into();
                            ctx.set_cond(7, true);
                            ctx.give_items(MIRROR_OF_ORPIC, 1);
                        } else if cond == 7 {
                            htmltext = "30654-04.htm".into();
                        } else if cond == 9 {
                            htmltext = "30654-05.htm".into();
                            ctx.set_cond(10, true);
                            ctx.take_items(TEAR_OF_CONFESSION, -1);
                        } else if cond > 9 {
                            htmltext = "30654-06.htm".into();
                        }
                    }
                    SPIRIT_TALIANUS => {
                        if cond == 8 {
                            htmltext = "30656-01.htm".into();
                            ctx.set_cond(9, true);
                            ctx.take_items(MIRROR_OF_ORPIC, -1);
                            ctx.take_items(REPORT_PIECE_2, -1);
                            ctx.give_items(TEAR_OF_CONFESSION, 1);
                            // Despawn the spirit.
                            ctx.delete_npc();
                        }
                    }
                    SILVERSHADOW => {
                        if cond == 10 {
                            if ctx.player_level() < 36 {
                                htmltext = "30655-01.htm".into();
                            } else {
                                htmltext = "30655-02.htm".into();
                                ctx.set_cond(11, true);
                            }
                        } else if cond == 11 {
                            htmltext = "30655-03.htm".into();
                        } else if cond == 12 {
                            htmltext = "30655-04.htm".into();
                            ctx.set_cond(13, true);
                            ctx.take_items(MILITAS_ARTICLE, -1);
                            ctx.give_items(TEAR_OF_LOYALTY, 1);
                        } else if cond == 13 {
                            htmltext = "30655-05.htm".into();
                        }
                    }
                    DUSTIN => {
                        if cond == 13 {
                            htmltext = "30116-01.htm".into();
                        } else if cond == 14 {
                            htmltext = "30116-06.htm".into();
                        } else if cond == 15 {
                            htmltext = "30116-07.htm".into();
                            ctx.set_cond(16, true);
                            ctx.take_items(ATHEBALDT_SKULL, -1);
                            ctx.take_items(ATHEBALDT_RIBS, -1);
                            ctx.take_items(ATHEBALDT_SHIN, -1);
                            ctx.give_items(SAINTS_ASHES_URN, 1);
                        } else if cond == 16 {
                            htmltext = "30116-09.htm".into();
                        } else if cond == 17 {
                            htmltext = "30116-08.htm".into();
                            ctx.set_cond(18, true);
                            ctx.take_items(LETTER_OF_WINDAWOOD, -1);
                            ctx.give_items(LETTER_OF_DUSTIN, 1);
                        } else if cond == 18 {
                            htmltext = "30116-10.htm".into();
                        }
                    }
                    SIR_COLLIN => {
                        if cond == 16 {
                            htmltext = "30311-01.htm".into();
                            ctx.set_cond(17, true);
                            ctx.take_items(SAINTS_ASHES_URN, -1);
                            ctx.give_items(LETTER_OF_WINDAWOOD, 1);
                        } else if cond > 16 {
                            htmltext = "30311-02.htm".into();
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
        if !ctx.has_qs() || !ctx.is_started() || !killer_is_in_range(ctx) {
            return;
        }
        let npc = ctx.npc;
        match ctx.npc_id {
            20190 | 20191 => {
                if ctx.is_cond(2) && spirit_appears(ctx, "skeleton_kills", 40, 10) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_BEFORE_BATTLE);
                    ctx.add_spawn_at_object(27119, npc, false, 120000);
                }
            }
            27119 => {
                if ctx.is_cond(2) && ctx.equipped_weapon_id() == OLD_KNIGHT_SWORD {
                    ctx.set_cond(3, true);
                    ctx.give_items(KNIGHTS_TEAR, 1);
                }
            }
            20201 | 20200 => {
                if ctx.is_cond(5) && ctx.roll_bool() {
                    ctx.give_items(REPORT_PIECE_1, 1);
                    if ctx.quest_items_count(REPORT_PIECE_1) >= 10 {
                        ctx.set_cond(6, false);
                        ctx.take_items(REPORT_PIECE_1, -1);
                        ctx.give_items(REPORT_PIECE_2, 1);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            20144 => {
                if (ctx.is_cond(7) || ctx.is_cond(8))
                    && spirit_appears(ctx, "ripper_kills", 3, 33)
                {
                    if ctx.is_cond(7) {
                        ctx.set_cond(8, true);
                    }
                    ctx.add_spawn_at_object(30656, npc, false, 300000);
                }
            }
            20577..=20582 => {
                if ctx.is_cond(11) {
                    ctx.give_items(MILITAS_ARTICLE, 1);
                    if ctx.quest_items_count(MILITAS_ARTICLE) >= 20 {
                        ctx.set_cond(12, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            20270 => {
                if ctx.is_cond(14) && ctx.roll_bool() {
                    if !ctx.has_quest_items(&[ATHEBALDT_SKULL]) {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        ctx.give_items(ATHEBALDT_SKULL, 1);
                    } else if !ctx.has_quest_items(&[ATHEBALDT_RIBS]) {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        ctx.give_items(ATHEBALDT_RIBS, 1);
                    } else if !ctx.has_quest_items(&[ATHEBALDT_SHIN]) {
                        ctx.set_cond(15, true);
                        ctx.give_items(ATHEBALDT_SHIN, 1);
                    }
                }
            }
            _ => {}
        }
    }
}
