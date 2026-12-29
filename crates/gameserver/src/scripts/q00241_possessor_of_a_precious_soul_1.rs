//! Quest 241: Possessor of a Precious Soul - 1.
//!
//! The drops and the ending are as on the official C4 server.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const TALIEN: i32 = 31739;
const GABRIELLE: i32 = 30753;
const GILMORE: i32 = 30754;
const KANTABILON: i32 = 31042;
const STEDMIEL: i32 = 30692;
const VIRGIL: i32 = 31742;
const OGMAR: i32 = 31744;
const RAHORAKTI: i32 = 31336;
const KASSANDRA: i32 = 31743;
const CARADINE: i32 = 31740;
const NOEL: i32 = 31272;
// Monsters
const BARAHAM: i32 = 27113;
const MALRUK_SUCCUBUS: i32 = 20244;
const MALRUK_SUCCUBUS_TUREN: i32 = 20245;
const MALRUK_SUCCUBUS_2: i32 = 20283;
const MALRUK_SUCCUBUS_TUREN_2: i32 = 20284;
const SPLINTER_STAKATO: i32 = 21508;
const SPLINTER_STAKATO_WALKER: i32 = 21509;
const SPLINTER_STAKATO_SOLDIER: i32 = 21510;
const SPLINTER_STAKATO_DRONE1: i32 = 21511;
const SPLINTER_STAKATO_DRONE2: i32 = 21512;
// Items
const LEGEND_OF_SEVENTEEN: i32 = 7587;
const MALRUK_SUCCUBUS_CLAW: i32 = 7597;
const ECHO_CRYSTAL: i32 = 7589;
const POETRY_BOOK: i32 = 7588;
const CRIMSON_MOSS: i32 = 7598;
const RAHORAKTIS_MEDICINE: i32 = 7599;
const LUNARGENT: i32 = 6029;
const HELLFIRE_OIL: i32 = 6033;
const VIRGILS_LETTER: i32 = 7677;
const DROP_CHANCE_PERCENT: i32 = 10;

pub struct Q00241PossessorOfAPreciousSoul1;

/// Gives `item` to a party member at `cond`, who goes on to cond `next` once
/// they have `cap` of them.
fn party_drop(ctx: &mut QuestCtx, cond: i32, item: i32, cap: i64, next: i32) {
    let Some(member) = ctx.random_party_member_on_subclass(cond) else {
        return;
    };
    ctx.retarget(member);
    if ctx.roll(100) < DROP_CHANCE_PERCENT && ctx.quest_items_count(item) < cap {
        ctx.give_items(item, 1);
        if ctx.quest_items_count(item) >= cap {
            ctx.set_cond(next, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

impl QuestScript for Q00241PossessorOfAPreciousSoul1 {
    fn id(&self) -> i32 {
        241
    }
    fn name(&self) -> &'static str {
        "Q00241_PossessorOfAPreciousSoul1"
    }
    fn description(&self) -> &'static str {
        "Possessor of a Precious Soul - 1"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00241_PossessorOfAPreciousSoul1"
    }
    fn start_npcs(&self) -> &[i32] {
        &[TALIEN]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[
            TALIEN, GABRIELLE, GILMORE, KANTABILON, STEDMIEL, VIRGIL, OGMAR, RAHORAKTI, KASSANDRA,
            CARADINE, NOEL,
        ]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            BARAHAM,
            MALRUK_SUCCUBUS,
            MALRUK_SUCCUBUS_TUREN,
            MALRUK_SUCCUBUS_2,
            MALRUK_SUCCUBUS_TUREN_2,
            SPLINTER_STAKATO,
            SPLINTER_STAKATO_WALKER,
            SPLINTER_STAKATO_SOLDIER,
            SPLINTER_STAKATO_DRONE1,
            SPLINTER_STAKATO_DRONE2,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            LEGEND_OF_SEVENTEEN,
            MALRUK_SUCCUBUS_CLAW,
            ECHO_CRYSTAL,
            POETRY_BOOK,
            CRIMSON_MOSS,
            RAHORAKTIS_MEDICINE,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let ev = event.to_ascii_lowercase();
        let is = |page: &str| ev == page;
        // Talien
        if is("31739-03.htm")
            && ctx.is_created()
            && ctx.is_subclass_active()
            && ctx.player_level() >= 50
        {
            ctx.start_quest();
        } else if is("31739-07.htm")
            && ctx.is_cond(4)
            && ctx.has_quest_items(&[LEGEND_OF_SEVENTEEN])
        {
            ctx.set_cond(5, false);
            ctx.take_items(LEGEND_OF_SEVENTEEN, -1);
        } else if is("31739-10.htm") && ctx.is_cond(8) && ctx.has_quest_items(&[ECHO_CRYSTAL]) {
            ctx.set_cond(9, false);
            ctx.take_items(ECHO_CRYSTAL, -1);
        } else if is("31739-13.htm") && ctx.is_cond(10) && ctx.has_quest_items(&[POETRY_BOOK]) {
            ctx.set_cond(11, false);
            ctx.take_items(POETRY_BOOK, -1);
        }
        // Gabrielle
        else if is("30753-02.htm") && ctx.is_cond(1) {
            ctx.set_cond(2, false);
        }
        // Gilmore
        else if is("30754-02.htm") && ctx.is_cond(2) {
            ctx.set_cond(3, false);
        }
        // Kantabilon
        else if is("31042-02.htm") && ctx.is_cond(5) {
            ctx.set_cond(6, false);
        } else if is("31042-05.htm")
            && ctx.is_cond(7)
            && ctx.quest_items_count(MALRUK_SUCCUBUS_CLAW) >= 10
        {
            ctx.set_cond(8, false);
            ctx.take_items(MALRUK_SUCCUBUS_CLAW, 10);
            ctx.give_items(ECHO_CRYSTAL, 1);
        }
        // Stedmiel
        else if is("30692-02.htm") && ctx.is_cond(9) {
            ctx.set_cond(10, false);
            ctx.give_items(POETRY_BOOK, 1);
        }
        // Virgil
        else if is("31742-02.htm") && ctx.is_cond(11) {
            ctx.set_cond(12, false);
        } else if is("31742-05.htm") && ctx.is_cond(17) {
            ctx.set_cond(18, false);
        }
        // Ogmar
        else if is("31744-02.htm") && ctx.is_cond(12) {
            ctx.set_cond(13, false);
        }
        // Rahorakti
        else if is("31336-02.htm") && ctx.is_cond(13) {
            ctx.set_cond(14, false);
        } else if is("31336-05.htm") && ctx.is_cond(15) && ctx.quest_items_count(CRIMSON_MOSS) >= 5
        {
            ctx.set_cond(16, false);
            ctx.take_items(CRIMSON_MOSS, 5);
            ctx.give_items(RAHORAKTIS_MEDICINE, 1);
        }
        // Kassandra
        else if is("31743-02.htm")
            && ctx.is_cond(16)
            && ctx.has_quest_items(&[RAHORAKTIS_MEDICINE])
        {
            ctx.set_cond(17, false);
            ctx.take_items(RAHORAKTIS_MEDICINE, -1);
        }
        // Caradine
        else if is("31740-02.htm") && ctx.is_cond(18) {
            ctx.set_cond(19, false);
        } else if is("31740-05.htm") && ctx.is_cond(21) {
            ctx.give_items(VIRGILS_LETTER, 1);
            ctx.add_exp_and_sp(263043, 0);
            ctx.exit_quest(false, false);
        }
        // Noel
        else if is("31272-02.htm") && ctx.is_cond(19) {
            ctx.set_cond(20, false);
        } else if is("31272-05.htm") && ctx.is_cond(20) {
            if ctx.has_quest_items(&[HELLFIRE_OIL]) && ctx.quest_items_count(LUNARGENT) >= 5 {
                ctx.take_items(LUNARGENT, 5);
                ctx.take_items(HELLFIRE_OIL, 1);
                ctx.set_cond(21, false);
            } else {
                htmltext = "31272-07.htm".into();
            }
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        match ctx.state() {
            state::CREATED => {
                if !ctx.is_subclass_active() || ctx.player_level() < 50 {
                    htmltext = "31739-02.htm".into();
                    ctx.exit_quest(true, false);
                } else {
                    htmltext = "31739-01.htm".into();
                }
            }
            state::STARTED => {
                if !ctx.is_subclass_active() {
                    return Some(htmltext);
                }
                let cond = ctx.cond();
                let page = match (ctx.npc_id, cond) {
                    (TALIEN, 1) => "31739-04.htm",
                    (TALIEN, 2 | 3) => "31739-05.htm",
                    (TALIEN, 4) => "31739-06.htm",
                    (TALIEN, 5) => "31739-08.htm",
                    (TALIEN, 8) => "31739-09.htm",
                    (TALIEN, 9) => "31739-11.htm",
                    (TALIEN, 10) => "31739-12.htm",
                    (TALIEN, 11) => "31739-14.htm",
                    (GABRIELLE, 1) => "30753-01.htm",
                    (GABRIELLE, 2) => "30753-03.htm",
                    (GILMORE, 2) => "30754-01.htm",
                    (GILMORE, 3) => "30754-03.htm",
                    (KANTABILON, 5) => "31042-01.htm",
                    (KANTABILON, 6) => "31042-03.htm",
                    (KANTABILON, 7) => "31042-04.htm",
                    (KANTABILON, 8) => "31042-06.htm",
                    (STEDMIEL, 9) => "30692-01.htm",
                    (STEDMIEL, 10) => "30692-03.htm",
                    (VIRGIL, 11) => "31742-01.htm",
                    (VIRGIL, 12) => "31742-03.htm",
                    (VIRGIL, 17) => "31742-04.htm",
                    (VIRGIL, 18) => "31742-06.htm",
                    (OGMAR, 12) => "31744-01.htm",
                    (OGMAR, 13) => "31744-03.htm",
                    (RAHORAKTI, 13) => "31336-01.htm",
                    (RAHORAKTI, 14) => "31336-03.htm",
                    (RAHORAKTI, 15) => "31336-04.htm",
                    (RAHORAKTI, 16) => "31336-06.htm",
                    (KASSANDRA, 16) => "31743-01.htm",
                    (KASSANDRA, 17) => "31743-03.htm",
                    (CARADINE, 18) => "31740-01.htm",
                    (CARADINE, 19) => "31740-03.htm",
                    (CARADINE, 21) => "31740-04.htm",
                    (NOEL, 19) => "31272-01.htm",
                    (NOEL, 20) => {
                        if ctx.has_quest_items(&[HELLFIRE_OIL])
                            && ctx.quest_items_count(LUNARGENT) >= 5
                        {
                            "31272-04.htm"
                        } else {
                            "31272-03.htm"
                        }
                    }
                    (NOEL, 21) => "31272-06.htm",
                    _ => "",
                };
                if !page.is_empty() {
                    htmltext = page.into();
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        match ctx.npc_id {
            BARAHAM => {
                let Some(member) = ctx.random_party_member_on_subclass(3) else {
                    return;
                };
                ctx.retarget(member);
                ctx.give_items(LEGEND_OF_SEVENTEEN, 1);
                ctx.set_cond(4, true);
            }
            MALRUK_SUCCUBUS
            | MALRUK_SUCCUBUS_TUREN
            | MALRUK_SUCCUBUS_2
            | MALRUK_SUCCUBUS_TUREN_2 => {
                party_drop(ctx, 6, MALRUK_SUCCUBUS_CLAW, 10, 7);
            }
            SPLINTER_STAKATO
            | SPLINTER_STAKATO_WALKER
            | SPLINTER_STAKATO_SOLDIER
            | SPLINTER_STAKATO_DRONE1
            | SPLINTER_STAKATO_DRONE2 => party_drop(ctx, 14, CRIMSON_MOSS, 5, 15),
            _ => {}
        }
    }
}
