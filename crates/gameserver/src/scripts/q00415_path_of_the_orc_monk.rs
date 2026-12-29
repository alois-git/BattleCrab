//! Quest 415: Path to a Monk.
//!
//! There are two endings: Kasman's (conditions 9 to 13, through Toruku) or Moira's
//! (conditions 14 to 20, through Aren). The player chooses with Gantaki's buttons
//! `30587-09a` and `30587-09b` at condition 8. A monster hit with a weapon that is not a
//! fist weapon gives nothing.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::npc::FirstAttackerMark;
use crate::model::quest::state;

// NPCs
const GANTAKI: i32 = 30587;
const ROSHEEK: i32 = 30590;
const KASMAN: i32 = 30501;
const TORUKU: i32 = 30591;
const AREN: i32 = 32056;
const MOIRA: i32 = 31979;
// Items
const POMEGRANATE: i32 = 1593;
const LEATHER_POUCH_1: i32 = 1594;
const LEATHER_POUCH_2: i32 = 1595;
const LEATHER_POUCH_3: i32 = 1596;
const LEATHER_POUCH_FULL_1: i32 = 1597;
const LEATHER_POUCH_FULL_2: i32 = 1598;
const LEATHER_POUCH_FULL_3: i32 = 1599;
const KASHA_BEAR_CLAW: i32 = 1600;
const KASHA_BLADE_SPIDER_TALON: i32 = 1601;
const SCARLET_SALAMANDER_SCALE: i32 = 1602;
const FIERY_SPIRIT_SCROLL: i32 = 1603;
const ROSHEEK_LETTER: i32 = 1604;
const GANTAKI_LETTER_OF_RECOMMENDATION: i32 = 1605;
const FIG: i32 = 1606;
const LEATHER_POUCH_4: i32 = 1607;
const LEATHER_POUCH_FULL_4: i32 = 1608;
const VUKU_ORC_TUSK: i32 = 1609;
const RATMAN_FANG: i32 = 1610;
const LANG_KLIZARDMAN_TOOTH: i32 = 1611;
const FELIM_LIZARDMAN_TOOTH: i32 = 1612;
const IRON_WILL_SCROLL: i32 = 1613;
const TORUKU_LETTER: i32 = 1614;
const KHAVATARI_TOTEM: i32 = 1615;
const KASHA_SPIDER_TOOTH: i32 = 8545;
const HORN_OF_BAAR_DRE_VANUL: i32 = 8546;

/// `PlayerClass.ORC_FIGHTER` / `PlayerClass.ORC_MONK`.
const ORC_FIGHTER: i32 = 44;
const ORC_MONK: i32 = 47;

pub struct Q00415PathOfTheOrcMonk;

/// Rosheek's three pouches: five of `trophy` at `cond` fill `pouch` into
/// `full_pouch` and move to `cond + 1`.
fn fill_pouch(ctx: &mut QuestCtx, trophy: i32, pouch: i32, full_pouch: i32, cond: i32) {
    ctx.give_items(trophy, 1);
    if ctx.quest_items_count(trophy) < 5 {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    } else {
        ctx.set_cond(cond + 1, true);
        ctx.take_items(trophy, -1);
        ctx.take_items(pouch, -1);
        ctx.give_items(full_pouch, 1);
    }
}

/// Toruku's pouch: three each of four trophies, taken at cond 11.
fn toruku_trophy(ctx: &mut QuestCtx, trophy: i32) {
    if ctx.quest_items_count(trophy) < 3 {
        ctx.give_items(trophy, 1);
    }
    if ctx.quest_items_count(FELIM_LIZARDMAN_TOOTH) >= 3
        && ctx.quest_items_count(RATMAN_FANG) >= 3
        && ctx.quest_items_count(LANG_KLIZARDMAN_TOOTH) >= 3
        && ctx.quest_items_count(VUKU_ORC_TUSK) >= 3
    {
        ctx.set_cond(12, true);
        ctx.take_items(VUKU_ORC_TUSK, -1);
        ctx.take_items(RATMAN_FANG, -1);
        ctx.take_items(LANG_KLIZARDMAN_TOOTH, -1);
        ctx.take_items(FELIM_LIZARDMAN_TOOTH, -1);
        ctx.take_items(LEATHER_POUCH_4, -1);
        ctx.give_items(LEATHER_POUCH_FULL_4, 1);
    } else {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

/// Gives a Kasha spider tooth for Aren's ending with a 50 % chance.
fn kasha_spider_tooth(ctx: &mut QuestCtx) {
    if ctx.is_cond(15) && ctx.roll_bool() {
        ctx.give_items(KASHA_SPIDER_TOOTH, 1);
        if ctx.quest_items_count(KASHA_SPIDER_TOOTH) < 6 {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        } else {
            ctx.set_cond(16, true);
        }
    }
}

fn award_khavatari_totem(ctx: &mut QuestCtx, sp: i64) {
    ctx.give_items(KHAVATARI_TOTEM, 1);
    ctx.add_exp_and_sp(3200, sp);
    let player = ctx.player;
    ctx.broadcast_social_action(player, 3);
    ctx.exit_quest(true, true);
}

impl QuestScript for Q00415PathOfTheOrcMonk {
    fn id(&self) -> i32 {
        415
    }

    fn name(&self) -> &'static str {
        "Q00415_PathOfTheOrcMonk"
    }

    fn description(&self) -> &'static str {
        "Path to a Monk"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00415_PathOfTheOrcMonk"
    }

    fn start_npcs(&self) -> &[i32] {
        &[GANTAKI]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[GANTAKI, ROSHEEK, KASMAN, TORUKU, AREN, MOIRA]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            20014, 20017, 20024, 20359, 20415, 20476, 20478, 20479, 21118,
        ]
    }

    fn attack_npcs(&self) -> &[i32] {
        &[20014, 20017, 20024, 20359, 20415, 20478, 20479]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            POMEGRANATE,
            LEATHER_POUCH_1,
            LEATHER_POUCH_2,
            LEATHER_POUCH_3,
            LEATHER_POUCH_FULL_1,
            LEATHER_POUCH_FULL_2,
            LEATHER_POUCH_FULL_3,
            KASHA_BEAR_CLAW,
            KASHA_BLADE_SPIDER_TALON,
            SCARLET_SALAMANDER_SCALE,
            FIERY_SPIRIT_SCROLL,
            ROSHEEK_LETTER,
            GANTAKI_LETTER_OF_RECOMMENDATION,
            FIG,
            LEATHER_POUCH_4,
            LEATHER_POUCH_FULL_4,
            VUKU_ORC_TUSK,
            RATMAN_FANG,
            LANG_KLIZARDMAN_TOOTH,
            FELIM_LIZARDMAN_TOOTH,
            IRON_WILL_SCROLL,
            TORUKU_LETTER,
            KASHA_SPIDER_TOOTH,
            HORN_OF_BAAR_DRE_VANUL,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30587-05.htm" => {
                if ctx.player_class_id() != ORC_FIGHTER {
                    htmltext = if ctx.player_class_id() == ORC_MONK {
                        "30587-02a.htm"
                    } else {
                        "30587-02.htm"
                    }
                    .into();
                } else if ctx.player_level() < 19 {
                    htmltext = "30587-03.htm".into();
                } else if ctx.has_quest_items(&[KHAVATARI_TOTEM]) {
                    htmltext = "30587-04.htm".into();
                }
            }
            "30587-06.htm" => {
                if ctx.is_created()
                    && ctx.player_class_id() == ORC_FIGHTER
                    && ctx.player_level() >= 19
                {
                    ctx.start_quest();
                    ctx.give_items(POMEGRANATE, 1);
                }
            }
            "30587-09a.htm" => {
                if ctx.is_cond(8) && ctx.has_quest_items(&[ROSHEEK_LETTER]) {
                    ctx.set_cond(9, true);
                    ctx.take_items(ROSHEEK_LETTER, -1);
                    ctx.give_items(GANTAKI_LETTER_OF_RECOMMENDATION, 1);
                }
            }
            "30587-09b.htm" => {
                if ctx.is_cond(8) && ctx.has_quest_items(&[ROSHEEK_LETTER]) {
                    ctx.set_cond(14, true);
                    ctx.take_items(ROSHEEK_LETTER, -1);
                }
            }
            "32056-03.htm" => {
                if ctx.is_cond(14) {
                    ctx.set_cond(15, true);
                }
            }
            "32056-08.htm" => {
                if ctx.is_cond(19) {
                    ctx.set_cond(20, true);
                }
            }
            "31979-03.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[FIERY_SPIRIT_SCROLL]) {
                    ctx.take_items(FIERY_SPIRIT_SCROLL, -1);
                    award_khavatari_totem(ctx, 4230);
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
            state::CREATED => htmltext = "30587-01.htm".into(),
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    GANTAKI => {
                        if cond == 1 {
                            htmltext = "30587-07.htm".into();
                        } else if cond > 1 && cond < 8 {
                            htmltext = "30587-08.htm".into();
                        } else if cond == 8 {
                            htmltext = "30587-09.htm".into();
                        } else if cond == 9 {
                            htmltext = "30587-10.htm".into();
                        } else if cond > 9 {
                            htmltext = "30587-11.htm".into();
                        }
                    }
                    ROSHEEK => {
                        if cond == 1 {
                            htmltext = "30590-01.htm".into();
                            ctx.set_cond(2, true);
                            ctx.take_items(POMEGRANATE, -1);
                            ctx.give_items(LEATHER_POUCH_1, 1);
                        } else if cond == 2 {
                            htmltext = "30590-02.htm".into();
                        } else if cond == 3 {
                            htmltext = "30590-03.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(LEATHER_POUCH_FULL_1, -1);
                            ctx.give_items(LEATHER_POUCH_2, 1);
                        } else if cond == 4 {
                            htmltext = "30590-04.htm".into();
                        } else if cond == 5 {
                            htmltext = "30590-05.htm".into();
                            ctx.set_cond(6, true);
                            ctx.take_items(LEATHER_POUCH_FULL_2, -1);
                            ctx.give_items(LEATHER_POUCH_3, 1);
                        } else if cond == 6 {
                            htmltext = "30590-06.htm".into();
                        } else if cond == 7 {
                            htmltext = "30590-07.htm".into();
                            ctx.set_cond(8, true);
                            ctx.take_items(LEATHER_POUCH_FULL_3, -1);
                            ctx.give_items(FIERY_SPIRIT_SCROLL, 1);
                            ctx.give_items(ROSHEEK_LETTER, 1);
                        } else if cond == 8 {
                            htmltext = "30590-08.htm".into();
                        } else if cond > 8 {
                            htmltext = "30590-09.htm".into();
                        }
                    }
                    KASMAN => {
                        if cond == 9 {
                            htmltext = "30501-01.htm".into();
                            ctx.set_cond(10, true);
                            ctx.take_items(GANTAKI_LETTER_OF_RECOMMENDATION, -1);
                            ctx.give_items(FIG, 1);
                        } else if cond == 10 {
                            htmltext = "30501-02.htm".into();
                        } else if cond == 11 || cond == 12 {
                            htmltext = "30501-03.htm".into();
                        } else if cond == 13 {
                            htmltext = "30501-04.htm".into();
                            ctx.take_items(FIERY_SPIRIT_SCROLL, -1);
                            ctx.take_items(IRON_WILL_SCROLL, -1);
                            ctx.take_items(TORUKU_LETTER, -1);
                            award_khavatari_totem(ctx, 1500);
                        }
                    }
                    TORUKU => {
                        if cond == 10 {
                            htmltext = "30591-01.htm".into();
                            ctx.set_cond(11, true);
                            ctx.take_items(FIG, -1);
                            ctx.give_items(LEATHER_POUCH_4, 1);
                        } else if cond == 11 {
                            htmltext = "30591-02.htm".into();
                        } else if cond == 12 {
                            htmltext = "30591-03.htm".into();
                            ctx.set_cond(13, true);
                            ctx.take_items(LEATHER_POUCH_FULL_4, -1);
                            ctx.give_items(IRON_WILL_SCROLL, 1);
                            ctx.give_items(TORUKU_LETTER, 1);
                        } else if cond == 13 {
                            htmltext = "30591-04.htm".into();
                        }
                    }
                    AREN => {
                        if cond == 14 {
                            htmltext = "32056-01.htm".into();
                        } else if cond == 15 {
                            htmltext = "32056-04.htm".into();
                        } else if cond == 16 {
                            htmltext = "32056-05.htm".into();
                            ctx.set_cond(17, true);
                            ctx.take_items(KASHA_SPIDER_TOOTH, -1);
                        } else if cond == 17 {
                            htmltext = "32056-06.htm".into();
                        } else if cond == 18 || cond == 19 {
                            htmltext = "32056-07.htm".into();
                            if cond == 18 {
                                ctx.set_cond(19, true);
                                ctx.take_items(HORN_OF_BAAR_DRE_VANUL, -1);
                            }
                        } else if cond == 20 {
                            htmltext = "32056-09.htm".into();
                        }
                    }
                    MOIRA => {
                        if cond == 20 {
                            htmltext = "31979-01.htm".into();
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
        let has_fists = ctx.is_bare_or_fist_handed();
        ctx.mark_first_attacker_with_weapon(FirstAttackerMark::Shared, has_fists);
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        // Aren's monsters pay their killer, who needs fists for the last blow only.
        if ctx.is_started() && ctx.is_bare_or_fist_handed() {
            match ctx.npc_id {
                20476 | 20478 => kasha_spider_tooth(ctx),
                21118 => {
                    if ctx.is_cond(17) {
                        ctx.set_cond(18, true);
                        ctx.give_items(HORN_OF_BAAR_DRE_VANUL, 1);
                    }
                }
                _ => {}
            }
        }
        if !ctx.retarget_to_first_attacker(FirstAttackerMark::Shared) {
            return;
        }

        match ctx.npc_id {
            20479 => {
                if ctx.is_cond(2) {
                    fill_pouch(
                        ctx,
                        KASHA_BEAR_CLAW,
                        LEATHER_POUCH_1,
                        LEATHER_POUCH_FULL_1,
                        2,
                    );
                }
            }
            20478 => {
                if ctx.is_cond(4) {
                    fill_pouch(
                        ctx,
                        KASHA_BLADE_SPIDER_TALON,
                        LEATHER_POUCH_2,
                        LEATHER_POUCH_FULL_2,
                        4,
                    );
                }
            }
            20415 => {
                if ctx.is_cond(6) {
                    fill_pouch(
                        ctx,
                        SCARLET_SALAMANDER_SCALE,
                        LEATHER_POUCH_3,
                        LEATHER_POUCH_FULL_3,
                        6,
                    );
                }
            }
            20014 => {
                if ctx.is_cond(11) {
                    toruku_trophy(ctx, FELIM_LIZARDMAN_TOOTH);
                }
            }
            20017 => {
                if ctx.is_cond(11) {
                    toruku_trophy(ctx, VUKU_ORC_TUSK);
                }
            }
            20024 => {
                if ctx.is_cond(11) {
                    toruku_trophy(ctx, LANG_KLIZARDMAN_TOOTH);
                }
            }
            20359 => {
                if ctx.is_cond(11) {
                    toruku_trophy(ctx, RATMAN_FANG);
                }
            }
            _ => {}
        }
    }
}
