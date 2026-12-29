//! Quest 217: Testimony of Trust.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_37, killer_is_in_range};

// NPCs
const HOLLINT: i32 = 30191;
const ASTERIOS: i32 = 30154;
const THIFIELL: i32 = 30358;
const CLAYTON: i32 = 30464;
const SERESIN: i32 = 30657;
const KAKAI: i32 = 30565;
const MANAKIA: i32 = 30515;
const LOCKIRIN: i32 = 30531;
const NIKOLA: i32 = 30621;
const BIOTIN: i32 = 30031;
// Monsters
const DRYAD: i32 = 20013;
const DRYAD_ELDER: i32 = 20019;
const LIREIN: i32 = 20036;
const LIREIN_ELDER: i32 = 20044;
const ACTEA_OF_VERDANT_WILDS: i32 = 27121;
const LUELL_OF_ZEPHYR_WINDS: i32 = 27120;
const GUARDIAN_BASILIK: i32 = 20550;
const ANT_RECRUIT: i32 = 20082;
const ANT_PATROL: i32 = 20084;
const ANT_GUARD: i32 = 20086;
const ANT_SOLDIER: i32 = 20087;
const ANT_WARRIOR_CAPTAIN: i32 = 20088;
const MARSH_STAKATO: i32 = 20157;
const MARSH_STAKATO_WORKER: i32 = 20230;
const MARSH_STAKATO_SOLDIER: i32 = 20232;
const MARSH_STAKATO_DRONE: i32 = 20234;
const WINDSUS: i32 = 20553;
const PORTA: i32 = 20213;
// Items
const LETTER_TO_ELF: i32 = 2735;
const LETTER_TO_DARK_ELF: i32 = 2736;
const LETTER_TO_DWARF: i32 = 2737;
const LETTER_TO_ORC: i32 = 2738;
const LETTER_TO_SERESIN: i32 = 2739;
const SCROLL_OF_DARK_ELF_TRUST: i32 = 2740;
const SCROLL_OF_ELF_TRUST: i32 = 2741;
const SCROLL_OF_DWARF_TRUST: i32 = 2742;
const SCROLL_OF_ORC_TRUST: i32 = 2743;
const RECOMMENDATION_OF_HOLLINT: i32 = 2744;
const ORDER_OF_ASTERIOS: i32 = 2745;
const BREATH_OF_WINDS: i32 = 2746;
const SEED_OF_VERDURE: i32 = 2747;
const LETTER_FROM_THIFIELL: i32 = 2748;
const BLOOD_GUARDIAN_BASILIK: i32 = 2749;
const GIANT_APHID: i32 = 2750;
const STAKATO_FLUIDS: i32 = 2751;
const BASILIK_PLASMA: i32 = 2752;
const HONEY_DEW: i32 = 2753;
const STAKATO_ICHOR: i32 = 2754;
const ORDER_OF_CLAYTON: i32 = 2755;
const PARASITE_OF_LOTA: i32 = 2756;
const LETTER_TO_MANAKIA: i32 = 2757;
const LETTER_OF_MANAKIA: i32 = 2758;
const LETTER_TO_NIKOLA: i32 = 2759;
const ORDER_OF_NIKOLA: i32 = 2760;
const HEARTSTONE_OF_PORTA: i32 = 2761;
// Rewards
const MARK_OF_TRUST: i32 = 2734;
const HUMAN: i32 = 0;

pub struct Q00217TestimonyOfTrust;

/// Gives one `part` per kill while the player lacks `product`. The tenth part turns into
/// `product`. With both `others`, the quest goes to condition 7.
fn clayton_part(ctx: &mut QuestCtx, part: i32, product: i32, others: &[i32]) {
    if ctx.is_cond(6) && !ctx.has_quest_items(&[product]) {
        ctx.give_items(part, 1);
        if ctx.quest_items_count(part) >= 10 {
            ctx.take_items(part, -1);
            ctx.give_items(product, 1);
            if ctx.has_quest_items(others) {
                ctx.set_cond(7, true);
            }
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

/// Whether this Dryad or Lirein calls Actea or Luell: 33 % for the first one,
/// then 66 % and 99 %. The count starts again when one of them appears.
fn spirit_appears(ctx: &mut QuestCtx) -> bool {
    const KILLS: &str = "spirit_kills";
    let kills = ctx.get_int(KILLS) + 1;
    let appears = ctx.roll(100) < kills * 33;
    ctx.set_int(KILLS, if appears { 0 } else { kills });
    appears
}

impl QuestScript for Q00217TestimonyOfTrust {
    fn id(&self) -> i32 {
        217
    }
    fn name(&self) -> &'static str {
        "Q00217_TestimonyOfTrust"
    }
    fn description(&self) -> &'static str {
        "Testimony of Trust"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00217_TestimonyOfTrust"
    }
    fn start_npcs(&self) -> &[i32] {
        &[HOLLINT]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[
            HOLLINT, ASTERIOS, THIFIELL, CLAYTON, SERESIN, KAKAI, MANAKIA, LOCKIRIN, NIKOLA, BIOTIN,
        ]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            DRYAD,
            DRYAD_ELDER,
            LIREIN,
            LIREIN_ELDER,
            ACTEA_OF_VERDANT_WILDS,
            LUELL_OF_ZEPHYR_WINDS,
            GUARDIAN_BASILIK,
            ANT_RECRUIT,
            ANT_PATROL,
            ANT_GUARD,
            ANT_SOLDIER,
            ANT_WARRIOR_CAPTAIN,
            MARSH_STAKATO,
            MARSH_STAKATO_WORKER,
            MARSH_STAKATO_SOLDIER,
            MARSH_STAKATO_DRONE,
            WINDSUS,
            PORTA,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            LETTER_TO_ELF,
            LETTER_TO_DARK_ELF,
            LETTER_TO_DWARF,
            LETTER_TO_ORC,
            LETTER_TO_SERESIN,
            SCROLL_OF_DARK_ELF_TRUST,
            SCROLL_OF_ELF_TRUST,
            SCROLL_OF_DWARF_TRUST,
            SCROLL_OF_ORC_TRUST,
            RECOMMENDATION_OF_HOLLINT,
            ORDER_OF_ASTERIOS,
            BREATH_OF_WINDS,
            SEED_OF_VERDURE,
            LETTER_FROM_THIFIELL,
            BLOOD_GUARDIAN_BASILIK,
            GIANT_APHID,
            STAKATO_FLUIDS,
            BASILIK_PLASMA,
            HONEY_DEW,
            STAKATO_ICHOR,
            ORDER_OF_CLAYTON,
            PARASITE_OF_LOTA,
            LETTER_TO_MANAKIA,
            LETTER_OF_MANAKIA,
            LETTER_TO_NIKOLA,
            ORDER_OF_NIKOLA,
            HEARTSTONE_OF_PORTA,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30191-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 37 {
                    ctx.start_quest();
                    if give_diamonds_of_level_37(ctx) {
                        htmltext = "30191-04a.htm".into();
                    }
                    ctx.give_items(LETTER_TO_ELF, 1);
                    ctx.give_items(LETTER_TO_DARK_ELF, 1);
                }
            }
            "30154-03.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[LETTER_TO_ELF]) {
                    ctx.set_cond(2, true);
                    ctx.take_items(LETTER_TO_ELF, -1);
                    ctx.give_items(ORDER_OF_ASTERIOS, 1);
                }
            }
            "30358-02.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[LETTER_TO_DARK_ELF]) {
                    ctx.set_cond(5, true);
                    ctx.take_items(LETTER_TO_DARK_ELF, -1);
                    ctx.give_items(LETTER_FROM_THIFIELL, 1);
                }
            }
            "30515-02.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[LETTER_TO_MANAKIA]) {
                    ctx.set_cond(14, true);
                    ctx.take_items(LETTER_TO_MANAKIA, -1);
                }
            }
            "30531-02.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[LETTER_TO_DWARF]) {
                    ctx.set_cond(18, true);
                    ctx.take_items(LETTER_TO_DWARF, -1);
                    ctx.give_items(LETTER_TO_NIKOLA, 1);
                }
            }
            "30565-02.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[LETTER_TO_ORC]) {
                    ctx.set_cond(13, true);
                    ctx.take_items(LETTER_TO_ORC, -1);
                    ctx.give_items(LETTER_TO_MANAKIA, 1);
                }
            }
            "30621-02.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[LETTER_TO_NIKOLA]) {
                    ctx.set_cond(19, true);
                    ctx.take_items(LETTER_TO_NIKOLA, -1);
                    ctx.give_items(ORDER_OF_NIKOLA, 1);
                }
            }
            "30657-03.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[LETTER_TO_SERESIN]) {
                    if ctx.player_level() < 38 {
                        htmltext = "30657-02.htm".into();
                        if ctx.is_cond(10) {
                            ctx.set_cond(11, true);
                        }
                    } else {
                        ctx.set_cond(12, true);
                        ctx.take_items(LETTER_TO_SERESIN, -1);
                        ctx.give_items(LETTER_TO_DWARF, 1);
                        ctx.give_items(LETTER_TO_ORC, 1);
                    }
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
                htmltext = if ctx.player_class_level() != 1 {
                    "30191-01a.htm"
                } else if ctx.player_race() != HUMAN {
                    "30191-02.htm"
                } else if ctx.player_level() < 37 {
                    "30191-01.htm"
                } else {
                    "30191-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    HOLLINT => {
                        if cond < 9 {
                            htmltext = "30191-08.htm".into();
                        } else if cond == 9 {
                            htmltext = "30191-05.htm".into();
                            ctx.set_cond(10, true);
                            ctx.take_items(SCROLL_OF_DARK_ELF_TRUST, -1);
                            ctx.take_items(SCROLL_OF_ELF_TRUST, -1);
                            ctx.give_items(LETTER_TO_SERESIN, 1);
                        } else if cond > 9 && cond < 22 {
                            htmltext = "30191-09.htm".into();
                        } else if cond == 22 {
                            htmltext = "30191-06.htm".into();
                            ctx.set_cond(23, true);
                            ctx.take_items(SCROLL_OF_DWARF_TRUST, -1);
                            ctx.take_items(SCROLL_OF_ORC_TRUST, -1);
                            ctx.give_items(RECOMMENDATION_OF_HOLLINT, 1);
                        } else if cond == 23 {
                            htmltext = "30191-07.htm".into();
                        }
                    }
                    ASTERIOS => {
                        if cond == 1 {
                            htmltext = "30154-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "30154-04.htm".into();
                        } else if cond == 3 {
                            htmltext = "30154-05.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(BREATH_OF_WINDS, -1);
                            ctx.take_items(SEED_OF_VERDURE, -1);
                            ctx.take_items(ORDER_OF_ASTERIOS, -1);
                            ctx.give_items(SCROLL_OF_ELF_TRUST, 1);
                        } else if cond > 3 {
                            htmltext = "30154-06.htm".into();
                        }
                    }
                    THIFIELL => {
                        if cond == 4 {
                            htmltext = "30358-01.htm".into();
                        } else if cond > 4 && cond < 8 {
                            htmltext = "30358-05.htm".into();
                        } else if cond == 8 {
                            htmltext = "30358-03.htm".into();
                            ctx.set_cond(9, true);
                            ctx.take_items(BASILIK_PLASMA, -1);
                            ctx.take_items(HONEY_DEW, -1);
                            ctx.take_items(STAKATO_ICHOR, -1);
                            ctx.give_items(SCROLL_OF_DARK_ELF_TRUST, 1);
                        } else if cond > 8 {
                            htmltext = "30358-04.htm".into();
                        }
                    }
                    CLAYTON => {
                        if cond == 5 {
                            htmltext = "30464-01.htm".into();
                            ctx.set_cond(6, true);
                            ctx.take_items(LETTER_FROM_THIFIELL, -1);
                            ctx.give_items(ORDER_OF_CLAYTON, 1);
                        } else if cond == 6 {
                            htmltext = "30464-02.htm".into();
                        } else if cond > 6 {
                            htmltext = "30464-03.htm".into();
                            if cond == 7 {
                                ctx.set_cond(8, true);
                                ctx.take_items(ORDER_OF_CLAYTON, -1);
                            }
                        }
                    }
                    SERESIN => {
                        if cond == 10 || cond == 11 {
                            htmltext = "30657-01.htm".into();
                        } else if cond > 11 && cond < 22 {
                            htmltext = "30657-04.htm".into();
                        } else if cond == 22 {
                            htmltext = "30657-05.htm".into();
                        }
                    }
                    KAKAI => {
                        if cond == 12 {
                            htmltext = "30565-01.htm".into();
                        } else if cond > 12 && cond < 16 {
                            htmltext = "30565-03.htm".into();
                        } else if cond == 16 {
                            htmltext = "30565-04.htm".into();
                            ctx.set_cond(17, true);
                            ctx.take_items(LETTER_OF_MANAKIA, -1);
                            ctx.give_items(SCROLL_OF_ORC_TRUST, 1);
                        } else if cond > 16 {
                            htmltext = "30565-05.htm".into();
                        }
                    }
                    MANAKIA => {
                        if cond == 13 {
                            htmltext = "30515-01.htm".into();
                        } else if cond == 14 {
                            htmltext = "30515-03.htm".into();
                        } else if cond == 15 {
                            htmltext = "30515-04.htm".into();
                            ctx.set_cond(16, true);
                            ctx.take_items(PARASITE_OF_LOTA, -1);
                            ctx.give_items(LETTER_OF_MANAKIA, 1);
                        } else if cond > 15 {
                            htmltext = "30515-05.htm".into();
                        }
                    }
                    LOCKIRIN => {
                        if cond == 17 {
                            htmltext = "30531-01.htm".into();
                        } else if cond > 17 && cond < 21 {
                            htmltext = "30531-03.htm".into();
                        } else if cond == 21 {
                            htmltext = "30531-04.htm".into();
                            ctx.set_cond(22, true);
                            ctx.give_items(SCROLL_OF_DWARF_TRUST, 1);
                        } else if cond == 22 {
                            htmltext = "30531-05.htm".into();
                        }
                    }
                    NIKOLA => {
                        if cond == 18 {
                            htmltext = "30621-01.htm".into();
                        } else if cond == 19 {
                            htmltext = "30621-03.htm".into();
                        } else if cond == 20 {
                            htmltext = "30621-04.htm".into();
                            ctx.set_cond(21, true);
                            ctx.take_items(HEARTSTONE_OF_PORTA, -1);
                            ctx.take_items(ORDER_OF_NIKOLA, -1);
                        } else if cond > 20 {
                            htmltext = "30621-05.htm".into();
                        }
                    }
                    BIOTIN => {
                        if cond == 23 {
                            htmltext = "30031-01.htm".into();
                            ctx.take_items(RECOMMENDATION_OF_HOLLINT, -1);
                            ctx.give_items(MARK_OF_TRUST, 1);
                            ctx.add_exp_and_sp(39571, 2500);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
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
            DRYAD | DRYAD_ELDER => {
                if ctx.is_cond(2) && !ctx.has_quest_items(&[SEED_OF_VERDURE]) && spirit_appears(ctx)
                {
                    ctx.add_spawn_at_object(ACTEA_OF_VERDANT_WILDS, npc, true, 200000);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_BEFORE_BATTLE);
                }
            }
            LIREIN | LIREIN_ELDER => {
                if ctx.is_cond(2) && !ctx.has_quest_items(&[BREATH_OF_WINDS]) && spirit_appears(ctx)
                {
                    ctx.add_spawn_at_object(LUELL_OF_ZEPHYR_WINDS, npc, true, 200000);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_BEFORE_BATTLE);
                }
            }
            ACTEA_OF_VERDANT_WILDS => {
                if ctx.is_cond(2) && !ctx.has_quest_items(&[SEED_OF_VERDURE]) {
                    ctx.give_items(SEED_OF_VERDURE, 1);
                    if ctx.has_quest_items(&[BREATH_OF_WINDS]) {
                        ctx.set_cond(3, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            LUELL_OF_ZEPHYR_WINDS => {
                if ctx.is_cond(2) && !ctx.has_quest_items(&[BREATH_OF_WINDS]) {
                    ctx.give_items(BREATH_OF_WINDS, 1);
                    if ctx.has_quest_items(&[SEED_OF_VERDURE]) {
                        ctx.set_cond(3, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            MARSH_STAKATO | MARSH_STAKATO_WORKER | MARSH_STAKATO_SOLDIER | MARSH_STAKATO_DRONE => {
                clayton_part(
                    ctx,
                    STAKATO_FLUIDS,
                    STAKATO_ICHOR,
                    &[BASILIK_PLASMA, HONEY_DEW],
                );
            }
            ANT_RECRUIT | ANT_PATROL | ANT_GUARD | ANT_SOLDIER | ANT_WARRIOR_CAPTAIN => {
                clayton_part(
                    ctx,
                    GIANT_APHID,
                    HONEY_DEW,
                    &[BASILIK_PLASMA, STAKATO_ICHOR],
                );
            }
            GUARDIAN_BASILIK => {
                clayton_part(
                    ctx,
                    BLOOD_GUARDIAN_BASILIK,
                    BASILIK_PLASMA,
                    &[HONEY_DEW, STAKATO_ICHOR],
                );
            }
            WINDSUS => {
                if ctx.is_cond(14) && ctx.roll_bool() {
                    ctx.give_items(PARASITE_OF_LOTA, 1);
                    if ctx.quest_items_count(PARASITE_OF_LOTA) >= 10 {
                        ctx.set_cond(15, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            PORTA => {
                if ctx.is_cond(19) {
                    ctx.give_items(HEARTSTONE_OF_PORTA, 1);
                    if ctx.quest_items_count(HEARTSTONE_OF_PORTA) >= 10 {
                        ctx.set_cond(20, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            _ => {}
        }
    }
}
