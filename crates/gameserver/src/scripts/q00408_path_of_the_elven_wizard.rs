//! Path to an Elven Wizard (408) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00408_PathOfTheElvenWizard/Q00408_PathOfTheElvenWizard.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::npc::FirstAttackerMark;
use crate::model::quest::state;

// NPCs
const ROSELLA: i32 = 30414;
const GREENIS: i32 = 30157;
const THALIA: i32 = 30371;
const NORTHWIND: i32 = 30423;
// Items
const ROSELLA_LETTER: i32 = 1218;
const RED_DOWN: i32 = 1219;
const MAGICAL_POWERS_RUBY: i32 = 1220;
const PURE_AQUAMARINE: i32 = 1221;
const APPETIZING_APPLE: i32 = 1222;
const GOLD_LEAVES: i32 = 1223;
const IMMORTAL_LOVE: i32 = 1224;
const AMETHYST: i32 = 1225;
const NOBILITY_AMETHYST: i32 = 1226;
const FERTILITY_PERIDOT: i32 = 1229;
const ETERNITY_DIAMOND: i32 = 1230;
const CHARM_OF_GRAIN: i32 = 1272;
const SAP_OF_THE_MOTHER_TREE: i32 = 1273;
const LUCKY_POTPOURRI: i32 = 1274;

/// `PlayerClass.ELVEN_MAGE` / `PlayerClass.ELVEN_WIZARD`.
const ELVEN_MAGE: i32 = 25;
const ELVEN_WIZARD: i32 = 26;

pub struct Q00408PathOfTheElvenWizard;

/// A kill drop gated on holding `errand_item`: `chance` out of 10, up to
/// `needed`, with Java's `ITEMGET` below the target and `MIDDLE` at it.
fn errand_drop(ctx: &mut QuestCtx, errand_item: i32, drop: i32, needed: i64, chance: i32) {
    if ctx.has_quest_items(&[errand_item])
        && ctx.quest_items_count(drop) < needed
        && ctx.roll(10) < chance
    {
        ctx.give_items(drop, 1);
        if ctx.quest_items_count(drop) < needed {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
        }
    }
}

impl QuestScript for Q00408PathOfTheElvenWizard {
    fn id(&self) -> i32 {
        408
    }

    fn name(&self) -> &'static str {
        "Q00408_PathOfTheElvenWizard"
    }

    fn description(&self) -> &'static str {
        "Path to an Elven Wizard"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00408_PathOfTheElvenWizard"
    }

    fn start_npcs(&self) -> &[i32] {
        &[ROSELLA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[ROSELLA, GREENIS, THALIA, NORTHWIND]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[20047, 20019, 20466]
    }

    fn attack_npcs(&self) -> &[i32] {
        self.kill_npcs()
    }

    fn quest_items(&self) -> &[i32] {
        &[
            ROSELLA_LETTER,
            RED_DOWN,
            MAGICAL_POWERS_RUBY,
            PURE_AQUAMARINE,
            APPETIZING_APPLE,
            GOLD_LEAVES,
            IMMORTAL_LOVE,
            AMETHYST,
            NOBILITY_AMETHYST,
            FERTILITY_PERIDOT,
            CHARM_OF_GRAIN,
            SAP_OF_THE_MOTHER_TREE,
            LUCKY_POTPOURRI,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30414-06.htm" => {
                if ctx.player_class_id() != ELVEN_MAGE {
                    htmltext = if ctx.player_class_id() == ELVEN_WIZARD {
                        "30414-02a.htm"
                    } else {
                        "30414-03.htm"
                    }
                    .into();
                } else if ctx.player_level() < 19 {
                    htmltext = "30414-04.htm".into();
                } else if ctx.has_quest_items(&[ETERNITY_DIAMOND]) {
                    htmltext = "30414-05.htm".into();
                } else {
                    ctx.start_quest();
                    ctx.give_items(FERTILITY_PERIDOT, 1);
                }
            }
            "30414-07.htm" => {
                if !ctx.has_quest_items(&[MAGICAL_POWERS_RUBY]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                    ctx.give_items(ROSELLA_LETTER, 1);
                } else {
                    htmltext = "30414-10.htm".into();
                }
            }
            "30414-14.htm" => {
                if !ctx.has_quest_items(&[PURE_AQUAMARINE]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                    ctx.give_items(APPETIZING_APPLE, 1);
                } else {
                    htmltext = "30414-13.htm".into();
                }
            }
            "30414-18.htm" => {
                if !ctx.has_quest_items(&[NOBILITY_AMETHYST]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                    ctx.give_items(IMMORTAL_LOVE, 1);
                } else {
                    htmltext = "30414-17.htm".into();
                }
            }
            "30157-02.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[ROSELLA_LETTER]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                    ctx.take_items(ROSELLA_LETTER, -1);
                    ctx.give_items(CHARM_OF_GRAIN, 1);
                }
            }
            "30371-02.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[APPETIZING_APPLE]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                    ctx.take_items(APPETIZING_APPLE, -1);
                    ctx.give_items(SAP_OF_THE_MOTHER_TREE, 1);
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
            state::CREATED => htmltext = "30414-01.htm".into(),
            state::STARTED => match ctx.npc_id {
                ROSELLA => {
                    if ctx.has_quest_items(&[MAGICAL_POWERS_RUBY, NOBILITY_AMETHYST, PURE_AQUAMARINE]) {
                        htmltext = "30414-24.htm".into();
                        ctx.take_items(FERTILITY_PERIDOT, -1);
                        ctx.take_items(MAGICAL_POWERS_RUBY, -1);
                        ctx.take_items(NOBILITY_AMETHYST, -1);
                        ctx.take_items(PURE_AQUAMARINE, -1);
                        ctx.give_items(ETERNITY_DIAMOND, 1);
                        ctx.add_exp_and_sp(3200, 1890);
                        let player = ctx.player;
                        ctx.broadcast_social_action(player, 3);
                        ctx.exit_quest(true, true);
                    } else if ctx.has_quest_items(&[ROSELLA_LETTER]) {
                        htmltext = "30414-08.htm".into();
                    } else if ctx.has_quest_items(&[CHARM_OF_GRAIN]) {
                        htmltext = if ctx.quest_items_count(RED_DOWN) >= 5 {
                            "30414-25.htm"
                        } else {
                            "30414-09.htm"
                        }
                        .into();
                    } else if ctx.has_quest_items(&[APPETIZING_APPLE]) {
                        htmltext = "30414-15.htm".into();
                    } else if ctx.has_quest_items(&[SAP_OF_THE_MOTHER_TREE]) {
                        htmltext = if ctx.quest_items_count(GOLD_LEAVES) >= 5 {
                            "30414-26.htm"
                        } else {
                            "30414-16.htm"
                        }
                        .into();
                    } else if ctx.has_quest_items(&[IMMORTAL_LOVE]) {
                        htmltext = "30414-19.htm".into();
                    } else if ctx.has_quest_items(&[LUCKY_POTPOURRI]) {
                        htmltext = if ctx.quest_items_count(AMETHYST) >= 2 {
                            "30414-27.htm"
                        } else {
                            "30414-20.htm"
                        }
                        .into();
                    } else {
                        htmltext = "30414-11.htm".into();
                    }
                }
                GREENIS => {
                    if ctx.has_quest_items(&[ROSELLA_LETTER]) {
                        htmltext = "30157-01.htm".into();
                    } else if ctx.quest_items_count(RED_DOWN) >= 5 {
                        htmltext = "30157-04.htm".into();
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                        ctx.take_items(CHARM_OF_GRAIN, -1);
                        ctx.take_items(RED_DOWN, -1);
                        ctx.give_items(MAGICAL_POWERS_RUBY, 1);
                    } else if ctx.has_quest_items(&[CHARM_OF_GRAIN]) {
                        htmltext = "30157-03.htm".into();
                    }
                }
                THALIA => {
                    if ctx.has_quest_items(&[APPETIZING_APPLE]) {
                        htmltext = "30371-01.htm".into();
                    } else if ctx.quest_items_count(GOLD_LEAVES) >= 5 {
                        htmltext = "30371-04.htm".into();
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                        ctx.take_items(GOLD_LEAVES, -1);
                        ctx.take_items(SAP_OF_THE_MOTHER_TREE, -1);
                        ctx.give_items(PURE_AQUAMARINE, 1);
                    } else if ctx.has_quest_items(&[SAP_OF_THE_MOTHER_TREE]) {
                        htmltext = "30371-03.htm".into();
                    }
                }
                NORTHWIND => {
                    if ctx.has_quest_items(&[IMMORTAL_LOVE]) {
                        htmltext = "30423-01.htm".into();
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                        ctx.take_items(IMMORTAL_LOVE, -1);
                        ctx.give_items(LUCKY_POTPOURRI, 1);
                    } else if ctx.quest_items_count(AMETHYST) >= 2 {
                        htmltext = "30423-03.htm".into();
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                        ctx.take_items(AMETHYST, -1);
                        ctx.take_items(LUCKY_POTPOURRI, -1);
                        ctx.give_items(NOBILITY_AMETHYST, 1);
                    } else if ctx.has_quest_items(&[LUCKY_POTPOURRI]) {
                        htmltext = "30423-02.htm".into();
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
            20019 => errand_drop(ctx, SAP_OF_THE_MOTHER_TREE, GOLD_LEAVES, 5, 4),
            20047 => errand_drop(ctx, LUCKY_POTPOURRI, AMETHYST, 2, 4),
            20466 => errand_drop(ctx, CHARM_OF_GRAIN, RED_DOWN, 5, 7),
            _ => {}
        }
    }
}
