//! Tragedy in von Hellmann Forest (22) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00022_TragedyInVonHellmannForest/Q00022_TragedyInVonHellmannForest.java`.
//!
//! Java's `private static int _tifarenOwner` / `Npc _soulWellNpc` are the
//! [`TIFAREN_OWNER`] / [`SOUL_WELL_NPC`] statics (object ids, 0 = none).

use std::sync::atomic::{AtomicI32, Ordering};

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};

// NPCs
const INNOCENTIN: i32 = 31328;
const TIFAREN: i32 = 31334;
const WELL: i32 = 31527;
const GHOST_OF_PRIEST: i32 = 31528;
const GHOST_OF_ADVENTURER: i32 = 31529;

// Monsters
const MOBS: [i32; 5] = [
    21553, // Trampled Man
    21554, // Trampled Man
    21555, // Slaughter Executioner
    21556, // Slaughter Executioner
    21561, // Sacrificed Man
];
const SOUL_OF_WELL: i32 = 27217;

// Items
const CROSS_OF_EINHASAD: i32 = 7141;
const LOST_SKULL_OF_ELF: i32 = 7142;
const LETTER_OF_INNOCENTIN: i32 = 7143;
const JEWEL_OF_ADVENTURER_1: i32 = 7144;
const JEWEL_OF_ADVENTURER_2: i32 = 7145;
const SEALED_REPORT_BOX: i32 = 7146;
const REPORT_BOX: i32 = 7147;

// Misc
const MIN_LEVEL: i32 = 63;
/// Q00023, which Innocentin offers next.
const LIDIAS_HEART_MIN_LEVEL: i32 = 64;
const PRIEST_LOC: (i32, i32, i32) = (38354, -49777, -1128);
const SOUL_WELL_LOC: (i32, i32, i32) = (34706, -54590, -2054);

/// Java `_tifarenOwner` (player object id, 0 = free).
static TIFAREN_OWNER: AtomicI32 = AtomicI32::new(0);
/// Java `_soulWellNpc` (object id, 0 = null).
static SOUL_WELL_NPC: AtomicI32 = AtomicI32::new(0);

/// `_soulWellNpc`, read as `null` (and cleared) once its NPC is no longer in
/// this world: the static outlives a world, so a stale id must not block the
/// next spawn.
fn soul_well_npc(ctx: &QuestCtx) -> i32 {
    let oid = SOUL_WELL_NPC.load(Ordering::Relaxed);
    if oid != 0 && ctx.object_pos(oid).is_none() {
        SOUL_WELL_NPC.store(0, Ordering::Relaxed);
        return 0;
    }
    oid
}

pub struct Q00022TragedyInVonHellmannForest;

impl QuestScript for Q00022TragedyInVonHellmannForest {
    fn id(&self) -> i32 {
        22
    }

    fn name(&self) -> &'static str {
        "Q00022_TragedyInVonHellmannForest"
    }

    fn description(&self) -> &'static str {
        "Tragedy in von Hellmann Forest"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00022_TragedyInVonHellmannForest"
    }

    fn start_npcs(&self) -> &[i32] {
        &[TIFAREN]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[INNOCENTIN, TIFAREN, WELL, GHOST_OF_PRIEST, GHOST_OF_ADVENTURER]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[MOBS[0], MOBS[1], MOBS[2], MOBS[3], MOBS[4], SOUL_OF_WELL]
    }

    fn attack_npcs(&self) -> &[i32] {
        &[SOUL_OF_WELL]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            LOST_SKULL_OF_ELF,
            CROSS_OF_EINHASAD,
            REPORT_BOX,
            JEWEL_OF_ADVENTURER_1,
            JEWEL_OF_ADVENTURER_2,
            SEALED_REPORT_BOX,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext: Option<String> = None;
        if !ctx.has_qs() {
            return htmltext;
        }

        match event {
            "31529-02.htm" | "31529-04.htm" | "31529-05.htm" | "31529-06.htm" | "31529-07.htm"
            | "31529-09.htm" | "31529-13.htm" | "31529-13a.htm" | "31528-02.htm"
            | "31528-05.htm" | "31528-06.htm" | "31528-07.htm" | "31328-13.htm"
            | "31328-06.htm" | "31328-05.htm" | "31328-02.htm" | "31328-07.htm"
            | "31328-08.htm" | "31328-14.htm" | "31328-15.htm" | "31328-16.htm"
            | "31328-17.htm" | "31328-18.htm" | "31334-12.htm" => {
                htmltext = Some(event.to_string());
            }
            "31334-02.htm" => {
                if ctx.is_created() {
                    if ctx.player_level() >= MIN_LEVEL
                        && ctx.other_quest_completed("Q00021_HiddenTruth")
                    {
                        htmltext = Some(event.to_string());
                    } else {
                        htmltext = Some("31334-03.htm".into());
                    }
                }
            }
            "31334-04.htm" => {
                if ctx.is_created() {
                    ctx.start_quest();
                    htmltext = Some(event.to_string());
                }
            }
            "31334-07.htm" => {
                if !ctx.has_quest_items(&[CROSS_OF_EINHASAD]) {
                    ctx.set_cond(2, false);
                    htmltext = Some(event.to_string());
                } else {
                    htmltext = Some("31334-06.htm".into());
                    ctx.set_cond(3, false);
                }
            }
            "31334-08.htm" => {
                if ctx.is_cond(3) {
                    ctx.set_cond(4, true);
                    htmltext = Some(event.to_string());
                }
            }
            "31334-13.htm" => {
                let cond = ctx.cond();
                if (5..=7).contains(&cond) && ctx.has_quest_items(&[CROSS_OF_EINHASAD]) {
                    if TIFAREN_OWNER.load(Ordering::Relaxed) == 0 {
                        let player = ctx.player;
                        TIFAREN_OWNER.store(player, Ordering::Relaxed);
                        let (x, y, z) = PRIEST_LOC;
                        if let Some(ghost2) = ctx.add_spawn(GHOST_OF_PRIEST, x, y, z, 0, true, 0) {
                            ctx.set_script_value_of(ghost2, player);
                            ctx.start_script_timer("DESPAWN_GHOST2", 1000 * 120, ghost2, player, false);
                            let text = format!("Did you call me, {}?", ctx.player_name());
                            ctx.broadcast_npc_text(ghost2, &text);
                        }
                        if (cond == 5 || cond == 6) && ctx.has_quest_items(&[LOST_SKULL_OF_ELF]) {
                            ctx.take_items(LOST_SKULL_OF_ELF, -1);
                            ctx.set_cond(7, true);
                        }

                        htmltext = Some(event.to_string());
                    } else {
                        ctx.set_cond(6, false);
                        htmltext = Some("31334-14.htm".into());
                    }
                }
            }
            "31528-04.htm" => {
                if ctx.npc_script_value() == ctx.player {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ACCEPT);
                    htmltext = Some(event.to_string());
                }
            }
            "31528-08.htm" => {
                let (npc, player) = (ctx.npc, ctx.player);
                if ctx.has_script_timer("DESPAWN_GHOST2", npc, player)
                    && ctx.npc_script_value() == player
                {
                    ctx.cancel_script_timer("DESPAWN_GHOST2", npc, player);
                    ctx.set_npc_script_value(0);
                    ctx.start_script_timer("DESPAWN_GHOST2", 1000 * 3, npc, player, false);
                    ctx.set_cond(8, true);
                    htmltext = Some(event.to_string());
                }
            }
            "31328-03.htm" => {
                if ctx.is_cond(8) {
                    ctx.take_items(CROSS_OF_EINHASAD, -1);
                    htmltext = Some(event.to_string());
                }
            }
            "31328-09.htm" => {
                if ctx.is_cond(8) {
                    ctx.give_items(LETTER_OF_INNOCENTIN, 1);
                    ctx.set_cond(9, true);
                    htmltext = Some(event.to_string());
                }
            }
            "31328-11.htm" => {
                if ctx.is_cond(14) && ctx.has_quest_items(&[REPORT_BOX]) {
                    ctx.take_items(REPORT_BOX, -1);
                    ctx.set_cond(15, true);
                    htmltext = Some(event.to_string());
                }
            }
            "31328-19.htm" => {
                if ctx.is_cond(15) {
                    ctx.set_cond(16, true);
                    htmltext = Some(event.to_string());
                }
            }
            "31527-02.htm" => {
                if ctx.is_cond(10) && soul_well_npc(ctx) == 0 {
                    let (x, y, z) = SOUL_WELL_LOC;
                    if let Some(well) = ctx.add_spawn(SOUL_OF_WELL, x, y, z, 0, true, 0) {
                        SOUL_WELL_NPC.store(well, Ordering::Relaxed);
                        let player = ctx.player;
                        ctx.start_script_timer("activateSoulOfWell", 90000, well, player, false);
                        ctx.start_script_timer("despawnSoulOfWell", 120000, well, player, false);
                        ctx.npc_attack(well, player);
                    }

                    htmltext = Some(event.to_string());
                } else {
                    htmltext = Some("31527-03.htm".into());
                }
            }
            "31529-03.htm" => {
                if ctx.is_cond(9) && ctx.has_quest_items(&[LETTER_OF_INNOCENTIN]) {
                    ctx.take_items(LETTER_OF_INNOCENTIN, -1);
                    ctx.set_var("memoState", "8");
                    htmltext = Some(event.to_string());
                }
            }
            "31529-08.htm" => {
                if ctx.get_int("memoState") == 8 {
                    ctx.set_var("memoState", "9");
                    htmltext = Some(event.to_string());
                }
            }
            "31529-11.htm" => {
                if ctx.get_int("memoState") == 9 {
                    ctx.give_items(JEWEL_OF_ADVENTURER_1, 1);
                    ctx.set_cond(10, true);
                    ctx.set_var("memoState", "10");
                    htmltext = Some(event.to_string());
                }
            }
            _ => {}
        }

        htmltext
    }

    fn on_timer(&self, ctx: &mut QuestCtx, event: &str) {
        if !ctx.has_qs() {
            return;
        }

        match event {
            "DESPAWN_GHOST2" => {
                TIFAREN_OWNER.store(0, Ordering::Relaxed);
                if ctx.npc_script_value() != 0 {
                    ctx.npc_say_text("I_M_CONFUSED_MAYBE_IT_S_TIME_TO_GO_BACK");
                }

                ctx.delete_npc();
            }
            "activateSoulOfWell" => {
                // This enables onAttack ELSE IF block which allows the player to proceed the quest.
                ctx.set_npc_script_value(1);
            }
            "despawnSoulOfWell" => {
                // If the player fails to proceed the quest in 2 minutes, the soul is unspawned.
                if !ctx.is_oid_dead(ctx.npc) {
                    SOUL_WELL_NPC.store(0, Ordering::Relaxed);
                }

                ctx.delete_npc();
            }
            _ => {}
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        match ctx.npc_id {
            TIFAREN => match ctx.cond() {
                0 => {
                    if ctx.is_created() {
                        htmltext = "31334-01.htm".into();
                    } else if ctx.is_completed() {
                        htmltext = ctx.already_completed_html();
                    }
                }
                1 | 3 => htmltext = "31334-05.htm".into(),
                4 | 5 => {
                    if ctx.has_quest_items(&[CROSS_OF_EINHASAD]) {
                        htmltext = if !ctx.has_quest_items(&[LOST_SKULL_OF_ELF]) {
                            "31334-09.htm"
                        } else if TIFAREN_OWNER.load(Ordering::Relaxed) == 0 {
                            "31334-10.htm"
                        } else {
                            "31334-11.htm"
                        }
                        .into();
                    }
                }
                6 | 7 => {
                    if ctx.has_quest_items(&[CROSS_OF_EINHASAD]) {
                        let owner = TIFAREN_OWNER.load(Ordering::Relaxed);
                        if owner == 0 {
                            htmltext = "31334-17.htm".into();
                        } else if owner == ctx.player {
                            htmltext = "31334-15.htm".into();
                        } else {
                            htmltext = "31334-16.htm".into();
                            ctx.set_cond(6, false);
                        }
                    }
                }
                8 => {
                    if ctx.has_quest_items(&[CROSS_OF_EINHASAD]) {
                        htmltext = "31334-18.htm".into();
                    }
                }
                _ => {}
            },
            GHOST_OF_PRIEST => {
                htmltext = if ctx.npc_script_value() == ctx.player {
                    "31528-01.htm"
                } else {
                    "31528-03.htm"
                }
                .into();
            }
            INNOCENTIN => match ctx.cond() {
                2 => {
                    if !ctx.has_quest_items(&[CROSS_OF_EINHASAD]) {
                        ctx.give_items(CROSS_OF_EINHASAD, 1);
                        ctx.set_cond(3, false);
                        htmltext = "31328-01.htm".into();
                    }
                }
                3 => {
                    if ctx.has_quest_items(&[CROSS_OF_EINHASAD]) {
                        htmltext = "31328-01b.htm".into();
                    }
                }
                8 => {
                    htmltext = if ctx.has_quest_items(&[CROSS_OF_EINHASAD]) {
                        "31328-02.htm"
                    } else {
                        "31328-04.htm"
                    }
                    .into();
                }
                9 => htmltext = "31328-09a.htm".into(),
                14 => {
                    if ctx.has_quest_items(&[REPORT_BOX]) {
                        htmltext = "31328-10.htm".into();
                    }
                }
                15 => htmltext = "31328-12.htm".into(),
                16 => {
                    ctx.add_exp_and_sp(345966, 31578);
                    ctx.exit_quest(false, false);
                    htmltext = if ctx.player_level() >= LIDIAS_HEART_MIN_LEVEL {
                        "31328-20.htm"
                    } else {
                        "31328-21.htm"
                    }
                    .into();
                }
                _ => {}
            },
            WELL => match ctx.cond() {
                10 => {
                    if ctx.has_quest_items(&[JEWEL_OF_ADVENTURER_1]) {
                        htmltext = "31527-01.htm".into();
                    }
                }
                12 => {
                    if ctx.has_quest_items(&[JEWEL_OF_ADVENTURER_2])
                        && !ctx.has_quest_items(&[SEALED_REPORT_BOX])
                    {
                        ctx.give_items(SEALED_REPORT_BOX, 1);
                        ctx.set_cond(13, false);
                        htmltext = "31527-04.htm".into();
                    }
                }
                13..=16 => htmltext = "31527-05.htm".into(),
                _ => {}
            },
            GHOST_OF_ADVENTURER => match ctx.cond() {
                9 => match ctx.get_int("memoState") {
                    0 => {
                        if ctx.has_quest_items(&[LETTER_OF_INNOCENTIN]) {
                            htmltext = "31529-01.htm".into();
                        }
                    }
                    8 => htmltext = "31529-03a.htm".into(),
                    9 => htmltext = "31529-10.htm".into(),
                    _ => {}
                },
                10 => {
                    if ctx.has_quest_items(&[JEWEL_OF_ADVENTURER_1]) {
                        let id = ctx.get_int("memoState");
                        if id == 10 {
                            htmltext = "31529-12.htm".into();
                        } else if id == 11 {
                            htmltext = "31529-14.htm".into();
                        }
                    }
                }
                11 => {
                    if ctx.has_quest_items(&[JEWEL_OF_ADVENTURER_2])
                        && !ctx.has_quest_items(&[SEALED_REPORT_BOX])
                    {
                        htmltext = "31529-15.htm".into();
                        ctx.set_cond(12, false);
                    }
                }
                13 => {
                    if ctx.has_quest_items(&[JEWEL_OF_ADVENTURER_2])
                        && ctx.has_quest_items(&[SEALED_REPORT_BOX])
                    {
                        ctx.give_items(REPORT_BOX, 1);
                        ctx.take_items(SEALED_REPORT_BOX, -1);
                        ctx.take_items(JEWEL_OF_ADVENTURER_2, -1);
                        ctx.set_cond(14, false);
                        htmltext = "31529-16.htm".into();
                    }
                }
                14 => {
                    if ctx.has_quest_items(&[REPORT_BOX]) {
                        htmltext = "31529-17.htm".into();
                    }
                }
                _ => {}
            },
            _ => {}
        }

        Some(htmltext)
    }

    fn on_attack(&self, ctx: &mut QuestCtx) {
        if ctx.has_qs() && ctx.is_cond(10) && ctx.has_quest_items(&[JEWEL_OF_ADVENTURER_1]) {
            if ctx.get_int("memoState") == 10 {
                ctx.set_var("memoState", "11");
            } else if ctx.npc_script_value() == 1 {
                ctx.take_items(JEWEL_OF_ADVENTURER_1, -1);
                ctx.give_items(JEWEL_OF_ADVENTURER_2, 1);
                ctx.set_cond(11, false);
            }
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let killer = ctx.player;
        if ctx.in_party_range(killer, true) {
            if ctx.npc_id == SOUL_OF_WELL {
                SOUL_WELL_NPC.store(0, Ordering::Relaxed);
            } else if ctx.has_qs()
                && ctx.is_cond(4)
                && ctx.has_quest_items(&[CROSS_OF_EINHASAD])
                && !ctx.has_quest_items(&[LOST_SKULL_OF_ELF])
                && ctx.roll(100) < 10
            {
                ctx.give_items(LOST_SKULL_OF_ELF, 1);
                ctx.set_cond(5, true);
            }
        }
    }
}
