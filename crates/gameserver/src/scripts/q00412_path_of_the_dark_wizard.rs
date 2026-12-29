//! Path to a Dark Wizard (412) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00412_PathOfTheDarkWizard/Q00412_PathOfTheDarkWizard.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::npc::FirstAttackerMark;
use crate::model::quest::state;

// NPCs
const VARIKA: i32 = 30421;
const CHARKEREN: i32 = 30415;
const ANNIKA: i32 = 30418;
const ARKENIA: i32 = 30419;
// Items
const SEED_OF_ANGER: i32 = 1253;
const SEED_OF_DESPAIR: i32 = 1254;
const SEED_OF_HORROR: i32 = 1255;
const SEED_OF_LUNACY: i32 = 1256;
const FAMILY_REMAINS: i32 = 1257;
const VARIKA_LIQUOR: i32 = 1258;
const KNEE_BONE: i32 = 1259;
const HEART_OF_LUNACY: i32 = 1260;
const JEWEL_OF_DARKNESS: i32 = 1261;
const LUCKY_KEY: i32 = 1277;
const CANDLE: i32 = 1278;
const HUB_SCENT: i32 = 1279;

/// `PlayerClass.DARK_MAGE` / `PlayerClass.DARK_WIZARD`.
const DARK_MAGE: i32 = 38;
const DARK_WIZARD: i32 = 39;

pub struct Q00412PathOfTheDarkWizard;

/// A kill drop gated on holding `errand_item`: on `getRandom(10) < 5`, up to
/// `needed`, with Java's `ITEMGET` below the target and `MIDDLE` at it.
fn errand_drop(ctx: &mut QuestCtx, errand_item: i32, drop: i32, needed: i64) {
    if ctx.has_quest_items(&[errand_item]) && ctx.quest_items_count(drop) < needed && ctx.roll(10) < 5 {
        ctx.give_items(drop, 1);
        if ctx.quest_items_count(drop) < needed {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
        }
    }
}

impl QuestScript for Q00412PathOfTheDarkWizard {
    fn id(&self) -> i32 {
        412
    }

    fn name(&self) -> &'static str {
        "Q00412_PathOfTheDarkWizard"
    }

    fn description(&self) -> &'static str {
        "Path to a Dark Wizard"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00412_PathOfTheDarkWizard"
    }

    fn start_npcs(&self) -> &[i32] {
        &[VARIKA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[VARIKA, CHARKEREN, ANNIKA, ARKENIA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[20015, 20022, 20045, 20517, 20518]
    }

    fn attack_npcs(&self) -> &[i32] {
        self.kill_npcs()
    }

    fn quest_items(&self) -> &[i32] {
        &[
            SEED_OF_ANGER,
            SEED_OF_DESPAIR,
            SEED_OF_HORROR,
            SEED_OF_LUNACY,
            FAMILY_REMAINS,
            VARIKA_LIQUOR,
            KNEE_BONE,
            HEART_OF_LUNACY,
            LUCKY_KEY,
            CANDLE,
            HUB_SCENT,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30421-05.htm" => {
                if ctx.player_class_id() != DARK_MAGE {
                    htmltext = if ctx.player_class_id() == DARK_WIZARD {
                        "30421-02a.htm"
                    } else {
                        "30421-03.htm"
                    }
                    .into();
                } else if ctx.player_level() < 19 {
                    htmltext = "30421-02.htm".into();
                } else if ctx.has_quest_items(&[JEWEL_OF_DARKNESS]) {
                    htmltext = "30421-04.htm".into();
                } else {
                    ctx.start_quest();
                    ctx.give_items(SEED_OF_DESPAIR, 1);
                }
            }
            "30421-07.htm" => {
                if ctx.has_quest_items(&[SEED_OF_ANGER]) {
                    htmltext = "30421-06.htm".into();
                } else if ctx.has_quest_items(&[LUCKY_KEY]) {
                    htmltext = "30421-08.htm".into();
                } else if ctx.quest_items_count(FAMILY_REMAINS) >= 3 {
                    htmltext = "30421-18.htm".into();
                }
            }
            "30421-10.htm" => {
                if ctx.has_quest_items(&[SEED_OF_HORROR]) {
                    htmltext = "30421-09.htm".into();
                } else if ctx.quest_items_count(KNEE_BONE) >= 2 {
                    htmltext = "30421-19.htm".into();
                }
            }
            "30421-13.htm" => {
                if ctx.has_quest_items(&[SEED_OF_LUNACY]) {
                    htmltext = "30421-12.htm".into();
                }
            }
            "30415-03.htm" => {
                if ctx.is_started() && !ctx.has_quest_items(&[LUCKY_KEY]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                    ctx.give_items(LUCKY_KEY, 1);
                }
            }
            "30418-02.htm" => {
                if ctx.is_started() && !ctx.has_quest_items(&[CANDLE]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                    ctx.give_items(CANDLE, 1);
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
            state::CREATED => htmltext = "30421-01.htm".into(),
            state::STARTED => match ctx.npc_id {
                VARIKA => {
                    if ctx.has_quest_items(&[SEED_OF_ANGER, SEED_OF_HORROR, SEED_OF_LUNACY]) {
                        htmltext = "30421-16.htm".into();
                        ctx.take_items(SEED_OF_ANGER, -1);
                        ctx.take_items(SEED_OF_DESPAIR, -1);
                        ctx.take_items(SEED_OF_HORROR, -1);
                        ctx.take_items(SEED_OF_LUNACY, -1);
                        ctx.give_items(JEWEL_OF_DARKNESS, 1);
                        ctx.add_exp_and_sp(3200, 1650);
                        let player = ctx.player;
                        ctx.broadcast_social_action(player, 3);
                        ctx.exit_quest(true, true);
                    } else {
                        htmltext = "30421-17.htm".into();
                    }
                }
                CHARKEREN => {
                    if ctx.has_quest_items(&[SEED_OF_ANGER]) {
                        htmltext = "30415-06.htm".into();
                    } else if !ctx.has_quest_items(&[LUCKY_KEY]) {
                        htmltext = "30415-01.htm".into();
                    } else if ctx.quest_items_count(FAMILY_REMAINS) >= 3 {
                        htmltext = "30415-05.htm".into();
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                        ctx.take_items(FAMILY_REMAINS, -1);
                        ctx.take_items(LUCKY_KEY, -1);
                        ctx.give_items(SEED_OF_ANGER, 1);
                    } else {
                        htmltext = "30415-04.htm".into();
                    }
                }
                ANNIKA => {
                    if ctx.has_quest_items(&[SEED_OF_HORROR]) {
                        htmltext = "30418-04.htm".into();
                    } else if !ctx.has_quest_items(&[CANDLE]) {
                        htmltext = "30418-01.htm".into();
                    } else if ctx.quest_items_count(KNEE_BONE) >= 2 {
                        htmltext = "30418-04.htm".into();
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                        ctx.take_items(CANDLE, -1);
                        ctx.take_items(KNEE_BONE, -1);
                        ctx.give_items(SEED_OF_HORROR, 1);
                    } else {
                        htmltext = "30418-03.htm".into();
                    }
                }
                ARKENIA => {
                    if ctx.has_quest_items(&[SEED_OF_LUNACY]) {
                        htmltext = "30419-03.htm".into();
                    } else if !ctx.has_quest_items(&[HUB_SCENT]) {
                        htmltext = "30419-01.htm".into();
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                        ctx.give_items(HUB_SCENT, 1);
                    } else if ctx.quest_items_count(HEART_OF_LUNACY) >= 3 {
                        htmltext = "30419-03.htm".into();
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                        ctx.take_items(HEART_OF_LUNACY, -1);
                        ctx.take_items(HUB_SCENT, -1);
                        ctx.give_items(SEED_OF_LUNACY, 1);
                    } else {
                        htmltext = "30419-02.htm".into();
                    }
                }
                _ => {}
            },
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
            20015 => errand_drop(ctx, LUCKY_KEY, FAMILY_REMAINS, 3),
            20022 | 20517 | 20518 => errand_drop(ctx, CANDLE, KNEE_BONE, 2),
            20045 => errand_drop(ctx, HUB_SCENT, HEART_OF_LUNACY, 3),
            _ => {}
        }
    }
}
