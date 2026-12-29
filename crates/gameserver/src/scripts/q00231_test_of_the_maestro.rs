//! Quest 231: Test of the Maestro.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_39, killer_is_in_range};

// NPCs
const LOCKIRIN: i32 = 30531;
const SPIRON: i32 = 30532;
const BALANKI: i32 = 30533;
const KEEF: i32 = 30534;
const FILAUR: i32 = 30535;
const ARIN: i32 = 30536;
const TOMA: i32 = 30556;
const CROTO: i32 = 30671;
const DUBABAH: i32 = 30672;
const LORAIN: i32 = 30673;
// Monsters
const KING_BUGBEAR: i32 = 20150;
const GIANT_MIST_LEECH: i32 = 20225;
const STINGER_WASP: i32 = 20229;
const MARSH_SPIDER: i32 = 20233;
const EVIL_EYE_LORD: i32 = 27133;
// Items
const RECOMMENDATION_OF_BALANKI: i32 = 2864;
const RECOMMENDATION_OF_FILAUR: i32 = 2865;
const RECOMMENDATION_OF_ARIN: i32 = 2866;
const LETTER_OF_SOLDER_DETACHMENT: i32 = 2868;
const PAINT_OF_KAMURU: i32 = 2869;
const NECKLACE_OF_KAMURU: i32 = 2870;
const PAINT_OF_TELEPORT_DEVICE: i32 = 2871;
const TELEPORT_DEVICE: i32 = 2872;
const ARCHITECTURE_OF_KRUMA: i32 = 2873;
const REPORT_OF_KRUMA: i32 = 2874;
const INGREDIENTS_OF_ANTIDOTE: i32 = 2875;
const STINGER_WASP_NEEDLE: i32 = 2876;
const MARSH_SPIDER_WEB: i32 = 2877;
const BLOOD_OF_LEECH: i32 = 2878;
const BROKEN_TELEPORT_DEVICE: i32 = 2916;
// Rewards
const MARK_OF_MAESTRO: i32 = 2867;
// PlayerClass ordinals
const ARTISAN: i32 = 56;

pub struct Q00231TestOfTheMaestro;

/// An antidote ingredient: while the ingredients list is held, below 10.
fn ingredient(ctx: &mut QuestCtx, item: i32) {
    if ctx.has_quest_items(&[INGREDIENTS_OF_ANTIDOTE]) && ctx.quest_items_count(item) < 10 {
        ctx.give_items(item, 1);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

/// A recommendation handed over: cond 2 once the other two are in hand.
fn recommend(ctx: &mut QuestCtx, others: [i32; 2]) {
    if ctx.has_quest_items(&others) {
        ctx.set_cond(2, true);
    } else {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

impl QuestScript for Q00231TestOfTheMaestro {
    fn id(&self) -> i32 {
        231
    }
    fn name(&self) -> &'static str {
        "Q00231_TestOfTheMaestro"
    }
    fn description(&self) -> &'static str {
        "Test of the Maestro"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00231_TestOfTheMaestro"
    }
    fn start_npcs(&self) -> &[i32] {
        &[LOCKIRIN]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[
            LOCKIRIN, SPIRON, BALANKI, KEEF, FILAUR, ARIN, TOMA, CROTO, DUBABAH, LORAIN,
        ]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[GIANT_MIST_LEECH, STINGER_WASP, MARSH_SPIDER, EVIL_EYE_LORD]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            RECOMMENDATION_OF_BALANKI,
            RECOMMENDATION_OF_FILAUR,
            RECOMMENDATION_OF_ARIN,
            LETTER_OF_SOLDER_DETACHMENT,
            PAINT_OF_KAMURU,
            NECKLACE_OF_KAMURU,
            PAINT_OF_TELEPORT_DEVICE,
            TELEPORT_DEVICE,
            ARCHITECTURE_OF_KRUMA,
            REPORT_OF_KRUMA,
            INGREDIENTS_OF_ANTIDOTE,
            STINGER_WASP_NEEDLE,
            MARSH_SPIDER_WEB,
            BLOOD_OF_LEECH,
            BROKEN_TELEPORT_DEVICE,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30531-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 39 {
                    ctx.start_quest();
                    if give_diamonds_of_level_39(ctx) {
                        htmltext = "30531-04a.htm".into();
                    }
                }
            }
            "30533-02.htm" => ctx.set_var("bCond", "1"),
            "30671-02.htm" => {
                if ctx.is_started() && !ctx.has_quest_items(&[PAINT_OF_KAMURU]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(PAINT_OF_KAMURU, 1);
                }
            }
            // Both of Toma's "Press the button" links.
            "30556-05.htm" | "TELEPORT" => {
                htmltext = "30556-05.htm".into();
                if ctx.is_started() && ctx.has_quest_items(&[PAINT_OF_TELEPORT_DEVICE]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.take_items(PAINT_OF_TELEPORT_DEVICE, -1);
                    ctx.give_items(BROKEN_TELEPORT_DEVICE, 1);
                    ctx.teleport_to(140352, -194133, -3146);
                    let player = ctx.player;
                    ctx.start_script_timer("spawn_bugbears", 5000, 0, player, false);
                }
            }
            "30673-04.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[INGREDIENTS_OF_ANTIDOTE]) {
                    ctx.set_var("fCond", "2");
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.take_items(BLOOD_OF_LEECH, -1);
                    ctx.take_items(INGREDIENTS_OF_ANTIDOTE, -1);
                    ctx.take_items(MARSH_SPIDER_WEB, -1);
                    ctx.take_items(STINGER_WASP_NEEDLE, -1);
                    ctx.give_items(REPORT_OF_KRUMA, 1);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        if !ctx.has_qs() {
            return;
        }
        if name == "spawn_bugbears" {
            let player = ctx.player;
            for (x, y, z) in [
                (140333, -194153, -3138),
                (140395, -194147, -3146),
                (140304, -194082, -3157),
            ] {
                if let Some(bugbear) = ctx.add_spawn(KING_BUGBEAR, x, y, z, 0, false, 200_000) {
                    ctx.npc_attack(bugbear, player);
                }
            }
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_class_id() != ARTISAN {
                    "30531-01.htm"
                } else if ctx.player_level() < 39 {
                    "30531-02.htm"
                } else {
                    "30531-03.htm"
                }
                .into();
            }
            state::STARTED => match ctx.npc_id {
                LOCKIRIN => {
                    let cond = ctx.cond();
                    if cond == 1 {
                        htmltext = "30531-05.htm".into();
                    } else if cond == 2 {
                        htmltext = "30531-06.htm".into();
                        ctx.take_items(RECOMMENDATION_OF_ARIN, -1);
                        ctx.take_items(RECOMMENDATION_OF_BALANKI, -1);
                        ctx.take_items(RECOMMENDATION_OF_FILAUR, -1);
                        ctx.give_items(MARK_OF_MAESTRO, 1);
                        ctx.add_exp_and_sp(154499, 37500);
                        let player = ctx.player;
                        ctx.broadcast_social_action(player, 3);
                        ctx.exit_quest(false, true);
                    }
                }
                SPIRON => htmltext = "30532-01.htm".into(),
                KEEF => htmltext = "30534-01.htm".into(),
                BALANKI => match ctx.get_int("bCond") {
                    0 => htmltext = "30533-01.htm".into(),
                    1 => htmltext = "30533-03.htm".into(),
                    2 => {
                        htmltext = "30533-04.htm".into();
                        ctx.set_var("bCond", "3");
                        ctx.take_items(LETTER_OF_SOLDER_DETACHMENT, -1);
                        ctx.give_items(RECOMMENDATION_OF_BALANKI, 1);
                        recommend(ctx, [RECOMMENDATION_OF_ARIN, RECOMMENDATION_OF_FILAUR]);
                    }
                    3 => htmltext = "30533-05.htm".into(),
                    _ => {}
                },
                CROTO => {
                    let b_cond = ctx.get_int("bCond");
                    if b_cond == 1 {
                        if !ctx.has_quest_items(&[PAINT_OF_KAMURU]) {
                            htmltext = "30671-01.htm".into();
                        } else if !ctx.has_quest_items(&[NECKLACE_OF_KAMURU]) {
                            htmltext = "30671-03.htm".into();
                        } else {
                            htmltext = "30671-04.htm".into();
                            ctx.set_var("bCond", "2");
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                            ctx.take_items(NECKLACE_OF_KAMURU, 1);
                            ctx.take_items(PAINT_OF_KAMURU, -1);
                            ctx.give_items(LETTER_OF_SOLDER_DETACHMENT, 1);
                        }
                    } else if b_cond > 1 {
                        htmltext = "30671-05.htm".into();
                    }
                }
                DUBABAH => htmltext = "30672-01.htm".into(),
                ARIN => match ctx.get_int("aCond") {
                    0 => {
                        htmltext = "30536-01.htm".into();
                        ctx.set_var("aCond", "1");
                        ctx.give_items(PAINT_OF_TELEPORT_DEVICE, 1);
                    }
                    1 => htmltext = "30536-02.htm".into(),
                    2 => {
                        htmltext = "30536-03.htm".into();
                        ctx.set_var("aCond", "3");
                        ctx.take_items(TELEPORT_DEVICE, -1);
                        ctx.give_items(RECOMMENDATION_OF_ARIN, 1);
                        recommend(ctx, [RECOMMENDATION_OF_BALANKI, RECOMMENDATION_OF_FILAUR]);
                    }
                    3 => htmltext = "30536-04.htm".into(),
                    _ => {}
                },
                TOMA => {
                    let a_cond = ctx.get_int("aCond");
                    if a_cond == 1 {
                        if !ctx.has_quest_items(&[BROKEN_TELEPORT_DEVICE]) {
                            htmltext = "30556-01.htm".into();
                        } else if !ctx.has_quest_items(&[TELEPORT_DEVICE]) {
                            htmltext = "30556-06.htm".into();
                            ctx.set_var("aCond", "2");
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                            ctx.take_items(BROKEN_TELEPORT_DEVICE, -1);
                            ctx.give_items(TELEPORT_DEVICE, 5);
                        }
                    } else if a_cond > 1 {
                        htmltext = "30556-07.htm".into();
                    }
                }
                FILAUR => match ctx.get_int("fCond") {
                    0 => {
                        htmltext = "30535-01.htm".into();
                        ctx.set_var("fCond", "1");
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        ctx.give_items(ARCHITECTURE_OF_KRUMA, 1);
                    }
                    1 => htmltext = "30535-02.htm".into(),
                    2 => {
                        htmltext = "30535-03.htm".into();
                        ctx.set_var("fCond", "3");
                        ctx.take_items(REPORT_OF_KRUMA, -1);
                        ctx.give_items(RECOMMENDATION_OF_FILAUR, 1);
                        recommend(ctx, [RECOMMENDATION_OF_BALANKI, RECOMMENDATION_OF_ARIN]);
                    }
                    3 => htmltext = "30535-04.htm".into(),
                    _ => {}
                },
                LORAIN => {
                    let f_cond = ctx.get_int("fCond");
                    if f_cond == 1 {
                        if !ctx.has_quest_items(&[REPORT_OF_KRUMA]) {
                            if !ctx.has_quest_items(&[INGREDIENTS_OF_ANTIDOTE]) {
                                htmltext = "30673-01.htm".into();
                                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                ctx.take_items(ARCHITECTURE_OF_KRUMA, -1);
                                ctx.give_items(INGREDIENTS_OF_ANTIDOTE, 1);
                            } else if ctx.quest_items_count(STINGER_WASP_NEEDLE) < 10
                                || ctx.quest_items_count(MARSH_SPIDER_WEB) < 10
                                || ctx.quest_items_count(BLOOD_OF_LEECH) < 10
                            {
                                htmltext = "30673-02.htm".into();
                            } else {
                                htmltext = "30673-03.htm".into();
                            }
                        }
                    } else if f_cond > 1 {
                        htmltext = "30673-05.htm".into();
                    }
                }
                _ => {}
            },
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_cond(1) || !killer_is_in_range(ctx) {
            return;
        }
        match ctx.npc_id {
            GIANT_MIST_LEECH => ingredient(ctx, BLOOD_OF_LEECH),
            STINGER_WASP => ingredient(ctx, STINGER_WASP_NEEDLE),
            MARSH_SPIDER => ingredient(ctx, MARSH_SPIDER_WEB),
            EVIL_EYE_LORD => {
                if ctx.has_quest_items(&[PAINT_OF_KAMURU])
                    && !ctx.has_quest_items(&[NECKLACE_OF_KAMURU])
                {
                    ctx.give_items(NECKLACE_OF_KAMURU, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                }
            }
            _ => {}
        }
    }
}
