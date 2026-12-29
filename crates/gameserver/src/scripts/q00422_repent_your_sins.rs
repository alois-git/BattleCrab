//! Quest 422: Repent Your Sins.
//!
//! The Black Judge sends a player with PKs to one of four penance masters, chosen by level.
//! After the errand Pushkin forges the Penitent Manacles, and the Black Judge turns them
//! into the collar of the Sin Eater pet. Each time the Sin Eater has gained a level, the
//! Black Judge removes 1 to 10 PKs.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const BLACK_JUDGE: i32 = 30981;
const KATARI: i32 = 30668;
const PIOTUR: i32 = 30597;
const CASIAN: i32 = 30612;
const JOAN: i32 = 30718;
const PUSHKIN: i32 = 30300;
// Items
const RATMAN_SCAVENGER_SKULL: i32 = 4326;
const TUREK_WAR_HOUND_TAIL: i32 = 4327;
const TYRANT_KINGPIN_HEART: i32 = 4328;
const TRISALIM_TARANTULA_VENOM_SAC: i32 = 4329;
const QITEM_PENITENT_MANACLES: i32 = 4330;
const MANUAL_OF_MANACLES: i32 = 4331;
const PENITENT_MANACLES: i32 = 4425;
const LEFT_PENITENT_MANACLES: i32 = 4426;
const SILVER_NUGGET: i32 = 1873;
const ADAMANTINE_NUGGET: i32 = 1877;
const BLACKSMITH_FRAME: i32 = 1892;
const COKES: i32 = 1879;
const STEEL: i32 = 1880;
// Monsters
const RATMAN_SCAVENGER: i32 = 20039;
const TUREK_WAR_HOUND: i32 = 20494;
const TYRANT_KINGPIN: i32 = 20193;
const TRISALIM_TARANTULA: i32 = 20561;
const SIN_EATER: i32 = 12564;

pub struct Q00422RepentYourSins;

/// The Sin Eater's level, which is stored as the enchant level of the manacles.
fn sin_eater_level(ctx: &QuestCtx) -> Option<i32> {
    ctx.item_enchant_level(PENITENT_MANACLES)
}

/// A penance master: the start page at `start_cond`, the trophies at
/// `hunt_cond` (`needed` of them), and the done page after.
struct Master {
    start_cond: i32,
    hunt_cond: i32,
    done_cond: i32,
    trophy: i32,
    needed: i64,
    pages: [&'static str; 4],
}

fn master_talk(ctx: &mut QuestCtx, cond: i32, m: &Master) -> Option<&'static str> {
    if cond == m.start_cond {
        ctx.set_cond(m.hunt_cond, true);
        Some(m.pages[0])
    } else if cond == m.hunt_cond {
        if ctx.quest_items_count(m.trophy) < m.needed {
            Some(m.pages[1])
        } else {
            ctx.set_cond(m.done_cond, true);
            ctx.take_items(m.trophy, -1);
            Some(m.pages[2])
        }
    } else if cond == m.done_cond {
        Some(m.pages[3])
    } else {
        None
    }
}

impl QuestScript for Q00422RepentYourSins {
    fn id(&self) -> i32 {
        422
    }

    fn name(&self) -> &'static str {
        "Q00422_RepentYourSins"
    }

    fn description(&self) -> &'static str {
        "Repent Your Sins"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00422_RepentYourSins"
    }

    fn start_npcs(&self) -> &[i32] {
        &[BLACK_JUDGE]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[BLACK_JUDGE, KATARI, PIOTUR, CASIAN, JOAN, PUSHKIN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            RATMAN_SCAVENGER,
            TUREK_WAR_HOUND,
            TYRANT_KINGPIN,
            TRISALIM_TARANTULA,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            RATMAN_SCAVENGER_SKULL,
            TUREK_WAR_HOUND_TAIL,
            TYRANT_KINGPIN_HEART,
            TRISALIM_TARANTULA_VENOM_SAC,
            MANUAL_OF_MANACLES,
            PENITENT_MANACLES,
            QITEM_PENITENT_MANACLES,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "Start" => {
                if ctx.is_created() {
                    let level = ctx.player_level();
                    // A level-80 main class cannot take the quest; a subclass can.
                    if level >= 80 && !ctx.is_subclass_active() {
                        return Some("30981-21.htm".into());
                    }
                    ctx.start_quest();
                    let (page, cond) = match level {
                        ..=20 => ("30981-03.htm", 2),
                        21..=30 => ("30981-04.htm", 3),
                        31..=40 => ("30981-05.htm", 4),
                        _ => ("30981-06.htm", 5),
                    };
                    ctx.set_cond(cond, false);
                    htmltext = page.into();
                }
            }
            "30981-11.htm" => {
                if !ctx.has_quest_items(&[PENITENT_MANACLES]) {
                    let cond = ctx.cond();
                    // Pushkin's manacles back to the Black Judge: the pet collar.
                    if cond == 15 {
                        ctx.set_cond(16, false);
                        ctx.set_var("level", ctx.player_level().to_string());
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        ctx.take_items(QITEM_PENITENT_MANACLES, -1);
                        ctx.give_items(PENITENT_MANACLES, 1);
                    } else if cond == 16 {
                        // Back with the leftover of an earlier penance.
                        ctx.set_var("level", ctx.player_level().to_string());
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        ctx.take_items(LEFT_PENITENT_MANACLES, -1);
                        ctx.give_items(PENITENT_MANACLES, 1);
                    }
                }
            }
            "30981-19.htm" => {
                if ctx.has_quest_items(&[LEFT_PENITENT_MANACLES]) {
                    ctx.set_state(state::STARTED);
                    ctx.set_cond(16, true);
                }
            }
            "Pk" => {
                if ctx.summon_npc_id() == Some(SIN_EATER) {
                    // The Sin Eater must not be out.
                    htmltext = "30981-16.htm".into();
                } else {
                    // Without the manacles there is no page.
                    let sin_eater = sin_eater_level(ctx)?;
                    if sin_eater > ctx.get_int("level") {
                        ctx.take_items(PENITENT_MANACLES, 1);
                        ctx.give_items(LEFT_PENITENT_MANACLES, 1);
                        let remove_pk_amount = ctx.roll(10) + 1;
                        let pk_kills = ctx.pk_kills();
                        if pk_kills <= remove_pk_amount {
                            htmltext = "30981-15.htm".into();
                            ctx.exit_quest(true, true);
                            ctx.set_pk_kills(0);
                        } else {
                            htmltext = "30981-14.htm".into();
                            ctx.set_var("level", ctx.player_level().to_string());
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                            ctx.set_pk_kills(pk_kills - remove_pk_amount);
                        }
                    }
                }
            }
            "Quit" => {
                if ctx.is_started() {
                    htmltext = "30981-20.htm".into();
                    for item in [
                        RATMAN_SCAVENGER_SKULL,
                        TUREK_WAR_HOUND_TAIL,
                        TYRANT_KINGPIN_HEART,
                        TRISALIM_TARANTULA_VENOM_SAC,
                        MANUAL_OF_MANACLES,
                        PENITENT_MANACLES,
                        QITEM_PENITENT_MANACLES,
                    ] {
                        ctx.take_items(item, -1);
                    }
                    ctx.exit_quest(true, true);
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        // Only the Black Judge can start the quest.
        if !ctx.has_qs() && ctx.npc_id != BLACK_JUDGE {
            return Some(ctx.already_completed_html());
        }
        ctx.ensure_qs();
        let mut htmltext = ctx.already_completed_html();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() >= 80 && !ctx.is_subclass_active() {
                    "30981-21.htm"
                } else if ctx.pk_kills() >= 1 {
                    if ctx.has_quest_items(&[LEFT_PENITENT_MANACLES]) {
                        "30981-18.htm"
                    } else {
                        "30981-02.htm"
                    }
                } else {
                    "30981-01.htm"
                }
                .into();
            }
            state::STARTED => {
                if let Some(page) = started_talk(ctx) {
                    htmltext = page.into();
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        // The trophies go to a random party member at the matching step.
        let (cond, trophy, max) = match ctx.npc_id {
            RATMAN_SCAVENGER => (6, RATMAN_SCAVENGER_SKULL, 10),
            TUREK_WAR_HOUND => (7, TUREK_WAR_HOUND_TAIL, 10),
            TYRANT_KINGPIN => (8, TYRANT_KINGPIN_HEART, 1),
            TRISALIM_TARANTULA => (9, TRISALIM_TARANTULA_VENOM_SAC, 3),
            _ => return,
        };
        let Some(member) = ctx.random_party_member_cond(cond) else {
            return;
        };
        ctx.retarget(member);
        if ctx.quest_items_count(trophy) >= max {
            return;
        }
        ctx.give_items(trophy, 1);
        if ctx.quest_items_count(trophy) < max {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
        }
    }
}

fn started_talk(ctx: &mut QuestCtx) -> Option<&'static str> {
    let cond = ctx.cond();
    match ctx.npc_id {
        BLACK_JUDGE => match cond {
            ..=9 => Some("30981-07.htm"),
            10..=13 => {
                ctx.set_cond(14, true);
                ctx.give_items(MANUAL_OF_MANACLES, 1);
                Some("30981-08.htm")
            }
            14 => Some("30981-09.htm"),
            15 => Some("30981-10.htm"),
            16 => {
                if !ctx.has_quest_items(&[PENITENT_MANACLES]) {
                    Some("30981-18.htm")
                } else if sin_eater_level(ctx).unwrap_or(0) > ctx.get_int("level") {
                    Some("30981-13.htm")
                } else {
                    Some("30981-12.htm")
                }
            }
            _ => None,
        },
        KATARI => master_talk(
            ctx,
            cond,
            &Master {
                start_cond: 2,
                hunt_cond: 6,
                done_cond: 10,
                trophy: RATMAN_SCAVENGER_SKULL,
                needed: 10,
                pages: [
                    "30668-01.htm",
                    "30668-02.htm",
                    "30668-03.htm",
                    "30668-04.htm",
                ],
            },
        ),
        PIOTUR => master_talk(
            ctx,
            cond,
            &Master {
                start_cond: 3,
                hunt_cond: 7,
                done_cond: 11,
                trophy: TUREK_WAR_HOUND_TAIL,
                needed: 10,
                pages: [
                    "30597-01.htm",
                    "30597-02.htm",
                    "30597-03.htm",
                    "30597-04.htm",
                ],
            },
        ),
        CASIAN => master_talk(
            ctx,
            cond,
            &Master {
                start_cond: 4,
                hunt_cond: 8,
                done_cond: 12,
                trophy: TYRANT_KINGPIN_HEART,
                needed: 1,
                pages: [
                    "30612-01.htm",
                    "30612-02.htm",
                    "30612-03.htm",
                    "30612-04.htm",
                ],
            },
        ),
        JOAN => master_talk(
            ctx,
            cond,
            &Master {
                start_cond: 5,
                hunt_cond: 9,
                done_cond: 13,
                trophy: TRISALIM_TARANTULA_VENOM_SAC,
                needed: 3,
                pages: [
                    "30718-01.htm",
                    "30718-02.htm",
                    "30718-03.htm",
                    "30718-04.htm",
                ],
            },
        ),
        PUSHKIN => {
            if cond == 14 && ctx.quest_items_count(MANUAL_OF_MANACLES) >= 1 {
                let short = ctx.quest_items_count(SILVER_NUGGET) < 10
                    || ctx.quest_items_count(STEEL) < 5
                    || ctx.quest_items_count(ADAMANTINE_NUGGET) < 2
                    || ctx.quest_items_count(COKES) < 10
                    || ctx.quest_items_count(BLACKSMITH_FRAME) < 1;
                if short {
                    return Some("30300-02.htm");
                }
                ctx.set_cond(15, true);
                ctx.take_items(MANUAL_OF_MANACLES, -1);
                ctx.take_items(SILVER_NUGGET, 10);
                ctx.take_items(ADAMANTINE_NUGGET, 2);
                ctx.take_items(COKES, 10);
                ctx.take_items(STEEL, 5);
                ctx.take_items(BLACKSMITH_FRAME, 1);
                ctx.give_items(QITEM_PENITENT_MANACLES, 1);
                Some("30300-01.htm")
            } else if ctx.has_at_least_one_quest_item(&[
                QITEM_PENITENT_MANACLES,
                PENITENT_MANACLES,
                LEFT_PENITENT_MANACLES,
            ]) {
                Some("30300-03.htm")
            } else {
                None
            }
        }
        _ => None,
    }
}
