//! Trial of the Pilgrim (215) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00215_TrialOfThePilgrim/Q00215_TrialOfThePilgrim.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_35, killer_is_in_range};

// NPCs
const SANTIAGO: i32 = 30648;
const TANAPI: i32 = 30571;
const ANCESTOR_MARTANKUS: i32 = 30649;
const GAURI_TWINKLEROCK: i32 = 30550;
const DORF: i32 = 30651;
const GERALD: i32 = 30650;
const PRIMOS: i32 = 30117;
const PETRON: i32 = 30036;
const ANDELLIA: i32 = 30362;
const URUHA: i32 = 30652;
const CASIAN: i32 = 30612;
// Monsters
const LAVA_SALAMANDER: i32 = 27116;
const NAHIR: i32 = 27117;
const BLACK_WILLOW: i32 = 27118;
// Items
const BOOK_OF_SAGE: i32 = 2722;
const VOUCHER_OF_TRIAL: i32 = 2723;
const SPIRIT_OF_FLAME: i32 = 2724;
const ESSENCE_OF_FLAME: i32 = 2725;
const BOOK_OF_GERALD: i32 = 2726;
const GRAY_BADGE: i32 = 2727;
const PICTURE_OF_NAHIR: i32 = 2728;
const HAIR_OF_NAHIR: i32 = 2729;
const STATUE_OF_EINHASAD: i32 = 2730;
const BOOK_OF_DARKNESS: i32 = 2731;
const DEBRIS_OF_WILLOW: i32 = 2732;
const TAG_OF_RUMOR: i32 = 2733;
// Rewards
const MARK_OF_PILGRIM: i32 = 2721;
// `PlayerClass` ordinals.
const CLERIC: i32 = 15;
const ORACLE: i32 = 29;
const SHILLIEN_ORACLE: i32 = 42;
const ORC_SHAMAN: i32 = 50;

pub struct Q00215TrialOfThePilgrim;

impl QuestScript for Q00215TrialOfThePilgrim {
    fn id(&self) -> i32 {
        215
    }
    fn name(&self) -> &'static str {
        "Q00215_TrialOfThePilgrim"
    }
    fn description(&self) -> &'static str {
        "Trial of the Pilgrim"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00215_TrialOfThePilgrim"
    }
    fn start_npcs(&self) -> &[i32] {
        &[SANTIAGO]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[
            SANTIAGO,
            TANAPI,
            ANCESTOR_MARTANKUS,
            GAURI_TWINKLEROCK,
            DORF,
            GERALD,
            PRIMOS,
            PETRON,
            ANDELLIA,
            URUHA,
            CASIAN,
        ]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[LAVA_SALAMANDER, NAHIR, BLACK_WILLOW]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            BOOK_OF_SAGE,
            VOUCHER_OF_TRIAL,
            SPIRIT_OF_FLAME,
            ESSENCE_OF_FLAME,
            BOOK_OF_GERALD,
            GRAY_BADGE,
            PICTURE_OF_NAHIR,
            HAIR_OF_NAHIR,
            STATUE_OF_EINHASAD,
            BOOK_OF_DARKNESS,
            DEBRIS_OF_WILLOW,
            TAG_OF_RUMOR,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30648-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 35 {
                    ctx.start_quest();
                    if give_diamonds_of_level_35(ctx) {
                        htmltext = "30648-04a.htm".into();
                    }
                    ctx.give_items(VOUCHER_OF_TRIAL, 1);
                }
            }
            "30649-04.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[ESSENCE_OF_FLAME]) {
                    ctx.set_cond(5, true);
                    ctx.take_items(ESSENCE_OF_FLAME, -1);
                    ctx.give_items(SPIRIT_OF_FLAME, 1);
                }
            }
            "30650-02.htm" => {
                if ctx.is_cond(7) && !ctx.has_quest_items(&[BOOK_OF_GERALD]) {
                    if ctx.quest_items_count(57) >= 100000 {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        ctx.take_items(57, 100000);
                        ctx.give_items(BOOK_OF_GERALD, 1);
                    } else {
                        htmltext = "30650-03.htm".into();
                    }
                }
            }
            "30652-02.htm" => {
                if ctx.is_cond(14) && ctx.has_quest_items(&[DEBRIS_OF_WILLOW]) {
                    ctx.set_cond(15, true);
                    ctx.take_items(DEBRIS_OF_WILLOW, -1);
                    ctx.give_items(BOOK_OF_DARKNESS, 1);
                }
            }
            "30362-04.htm" => {
                if ctx.is_cond(15) {
                    ctx.set_cond(16, true);
                }
            }
            "30362-05.htm" => {
                if ctx.is_cond(15) && ctx.has_quest_items(&[BOOK_OF_DARKNESS]) {
                    ctx.set_cond(16, true);
                    ctx.take_items(BOOK_OF_DARKNESS, -1);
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
                let class = ctx.player_class_id();
                htmltext = if class != CLERIC
                    && class != ORACLE
                    && class != SHILLIEN_ORACLE
                    && class != ORC_SHAMAN
                {
                    "30648-02.htm"
                } else if ctx.player_level() < 35 {
                    "30648-01.htm"
                } else {
                    "30648-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    SANTIAGO => {
                        if cond < 17 {
                            htmltext = "30648-09.htm".into();
                        } else if cond == 17 {
                            htmltext = "30648-10.htm".into();
                            ctx.take_items(BOOK_OF_SAGE, -1);
                            ctx.give_items(MARK_OF_PILGRIM, 1);
                            ctx.add_exp_and_sp(77382, 16000);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                        }
                    }
                    TANAPI => {
                        if cond == 1 {
                            htmltext = "30571-01.htm".into();
                            ctx.set_cond(2, true);
                            ctx.take_items(VOUCHER_OF_TRIAL, -1);
                        } else if cond < 5 {
                            htmltext = "30571-02.htm".into();
                        } else if cond >= 5 {
                            htmltext = "30571-03.htm".into();
                            if cond == 5 {
                                ctx.set_cond(6, true);
                            }
                        }
                    }
                    ANCESTOR_MARTANKUS => {
                        if cond == 2 {
                            htmltext = "30649-01.htm".into();
                            ctx.set_cond(3, true);
                        } else if cond == 3 {
                            htmltext = "30649-02.htm".into();
                        } else if cond == 4 {
                            htmltext = "30649-03.htm".into();
                        }
                    }
                    GAURI_TWINKLEROCK => {
                        if cond == 6 {
                            htmltext = "30550-01.htm".into();
                            ctx.set_cond(7, true);
                            ctx.give_items(TAG_OF_RUMOR, 1);
                        } else if cond > 6 {
                            htmltext = "30550-02.htm".into();
                        }
                    }
                    DORF => {
                        if cond == 7 {
                            htmltext = if !ctx.has_quest_items(&[BOOK_OF_GERALD]) {
                                "30651-01.htm"
                            } else {
                                "30651-02.htm"
                            }
                            .into();
                            ctx.set_cond(8, true);
                            ctx.take_items(TAG_OF_RUMOR, -1);
                            ctx.give_items(GRAY_BADGE, 1);
                        } else if cond > 7 {
                            htmltext = "30651-03.htm".into();
                        }
                    }
                    GERALD => {
                        if cond == 7 && !ctx.has_quest_items(&[BOOK_OF_GERALD]) {
                            htmltext = "30650-01.htm".into();
                        } else if cond == 8 && ctx.has_quest_items(&[BOOK_OF_GERALD]) {
                            htmltext = "30650-04.htm".into();
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                            ctx.take_items(BOOK_OF_GERALD, -1);
                            ctx.give_adena(100000, true);
                        }
                    }
                    PRIMOS => {
                        if cond == 8 {
                            htmltext = "30117-01.htm".into();
                            ctx.set_cond(9, true);
                        } else if cond > 8 {
                            htmltext = "30117-02.htm".into();
                        }
                    }
                    PETRON => {
                        if cond == 9 {
                            htmltext = "30036-01.htm".into();
                            ctx.set_cond(10, true);
                            ctx.give_items(PICTURE_OF_NAHIR, 1);
                        } else if cond == 10 {
                            htmltext = "30036-02.htm".into();
                        } else if cond == 11 {
                            htmltext = "30036-03.htm".into();
                            ctx.set_cond(12, true);
                            ctx.take_items(HAIR_OF_NAHIR, -1);
                            ctx.take_items(PICTURE_OF_NAHIR, -1);
                            ctx.give_items(STATUE_OF_EINHASAD, 1);
                        } else if cond > 11 {
                            htmltext = "30036-04.htm".into();
                        }
                    }
                    ANDELLIA => {
                        if cond == 12 {
                            if ctx.player_level() < 36 {
                                htmltext = "30362-01a.htm".into();
                            } else {
                                htmltext = "30362-01.htm".into();
                                ctx.set_cond(13, true);
                            }
                        } else if cond == 13 {
                            htmltext = if ctx.roll_bool() {
                                "30362-02.htm"
                            } else {
                                "30362-02a.htm"
                            }
                            .into();
                        } else if cond == 14 {
                            htmltext = "30362-07.htm".into();
                        } else if cond == 15 {
                            htmltext = "30362-03.htm".into();
                        } else if cond == 16 {
                            htmltext = "30362-06.htm".into();
                        }
                    }
                    URUHA => {
                        if cond == 14 {
                            htmltext = "30652-01.htm".into();
                        } else if cond == 15 {
                            htmltext = "30652-03.htm".into();
                        }
                    }
                    CASIAN => {
                        if cond == 16 {
                            htmltext = "30612-01.htm".into();
                            ctx.set_cond(17, true);
                            ctx.take_items(BOOK_OF_DARKNESS, -1);
                            ctx.take_items(GRAY_BADGE, -1);
                            ctx.take_items(SPIRIT_OF_FLAME, -1);
                            ctx.take_items(STATUE_OF_EINHASAD, -1);
                            ctx.give_items(BOOK_OF_SAGE, 1);
                        } else if cond == 17 {
                            htmltext = "30612-02.htm".into();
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
        match ctx.npc_id {
            LAVA_SALAMANDER => {
                if ctx.is_cond(3) && ctx.roll(10) < 2 {
                    ctx.give_items(ESSENCE_OF_FLAME, 1);
                    ctx.set_cond(4, true);
                }
            }
            NAHIR => {
                if ctx.is_cond(10) && ctx.roll(10) < 2 {
                    ctx.give_items(HAIR_OF_NAHIR, 1);
                    ctx.set_cond(11, true);
                }
            }
            BLACK_WILLOW => {
                if ctx.is_cond(13) && ctx.roll(10) < 2 {
                    ctx.give_items(DEBRIS_OF_WILLOW, 1);
                    ctx.set_cond(14, true);
                }
            }
            _ => {}
        }
    }
}
