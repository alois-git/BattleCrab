//! Path to become a Scavenger (417) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00417_PathOfTheScavenger/Q00417_PathOfTheScavenger.java`.
//!
//! Mion hands out one of three errand items at random (Bronk's ingot, Shari's
//! axe or Zimenf's potion). The `id` var counts errands in its tens and Mion's
//! small talk in its units. Honey bears and tarantulas pay the first player who
//! hit them, if anybody used Spoil on them.
//!
//! At cond 8 Toma offers two endings, Raut's (`30556-05b`) or Yasheni's
//! (`30556-06b`).

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::npc::FirstAttackerMark;
use crate::model::quest::state;

// NPCs
const RAUT: i32 = 30316;
const SHARI: i32 = 30517;
const MION: i32 = 30519;
const PIPPI: i32 = 30524;
const BRONK: i32 = 30525;
const ZIMENF: i32 = 30538;
const TOMA: i32 = 30556;
const TORAI: i32 = 30557;
const YASHENI: i32 = 31958;
// Monsters
const HUNTER_TARANTULA: i32 = 20403;
const PLUNDER_TARANTULA: i32 = 20508;
const HUNTER_BEAR: i32 = 20777;
const HONEY_BEAR: i32 = 27058;
// Items
const RING_OF_RAVEN: i32 = 1642;
const PIPPI_LETTER: i32 = 1643;
const RAUT_TELEPORT_SCROLL: i32 = 1644;
const SUCCUBUS_UNDIES: i32 = 1645;
const MION_LETTER: i32 = 1646;
const BRONK_INGOT: i32 = 1647;
const SHARI_AXE: i32 = 1648;
const ZIMENF_POTION: i32 = 1649;
const BRONK_PAY: i32 = 1650;
const SHARI_PAY: i32 = 1651;
const ZIMENF_PAY: i32 = 1652;
const BEAR_PICTURE: i32 = 1653;
const TARANTULA_PICTURE: i32 = 1654;
const HONEY_JAR: i32 = 1655;
const BEAD: i32 = 1656;
const BEAD_PARCEL_1: i32 = 1657;
const BEAD_PARCEL_2: i32 = 8543;

/// `PlayerClass.DWARVEN_FIGHTER` / `PlayerClass.SCAVENGER`.
const DWARVEN_FIGHTER: i32 = 53;
const SCAVENGER: i32 = 54;

/// The Honey Bear a Hunter Bear may summon stays 5 minutes.
const HONEY_BEAR_DESPAWN_MS: u64 = 300_000;

const SPOIL: i32 = 254;
/// NPC var: somebody used Spoil on the monster, successfully or not.
const WAS_SPOIL_USED: &str = "wasSpoilUsed";

pub struct Q00417PathOfTheScavenger;

/// Mion's errand: one of Zimenf's potion, Shari's axe or Bronk's ingot
/// (`ZIMENF_POTION - random`), with the matching `30519-02..04` page.
fn give_mion_errand(ctx: &mut QuestCtx) -> String {
    let random = ctx.roll(3);
    ctx.give_items(ZIMENF_POTION - random, 1);
    format!("30519-0{}.htm", random + 2)
}

/// Shari, Bronk and Zimenf: take one errand item, pay for it and count it
/// in the tens of `id`; the third errand (id >= 20) moves to cond 3.
fn deliver_errand(
    ctx: &mut QuestCtx,
    errand: i32,
    pay: i32,
    npc_page_prefix: &str,
) -> Option<String> {
    if ctx.has_quest_items(&[errand]) {
        let id = ctx.get_int("id");
        let htmltext = if id < 20 {
            format!("{npc_page_prefix}-01.htm")
        } else {
            ctx.set_cond(3, true);
            format!("{npc_page_prefix}-02.htm")
        };
        ctx.set_var("id", (id + 10).to_string());
        ctx.take_items(errand, 1);
        ctx.give_items(pay, 1);
        Some(htmltext)
    } else if ctx.has_quest_items(&[pay]) {
        Some(format!("{npc_page_prefix}-03.htm"))
    } else {
        None
    }
}

fn award_ring_of_raven(ctx: &mut QuestCtx) {
    ctx.give_items(RING_OF_RAVEN, 1);
    ctx.add_exp_and_sp(3200, 7080);
    let player = ctx.player;
    ctx.broadcast_social_action(player, 3);
    ctx.exit_quest(true, true);
}

impl QuestScript for Q00417PathOfTheScavenger {
    fn id(&self) -> i32 {
        417
    }

    fn name(&self) -> &'static str {
        "Q00417_PathOfTheScavenger"
    }

    fn description(&self) -> &'static str {
        "Path to become a Scavenger"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00417_PathOfTheScavenger"
    }

    fn start_npcs(&self) -> &[i32] {
        &[PIPPI]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[
            RAUT, SHARI, MION, PIPPI, BRONK, ZIMENF, TOMA, TORAI, YASHENI,
        ]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[HUNTER_TARANTULA, PLUNDER_TARANTULA, HUNTER_BEAR, HONEY_BEAR]
    }

    fn attack_npcs(&self) -> &[i32] {
        self.kill_npcs()
    }

    fn quest_items(&self) -> &[i32] {
        &[
            PIPPI_LETTER,
            RAUT_TELEPORT_SCROLL,
            SUCCUBUS_UNDIES,
            MION_LETTER,
            BRONK_INGOT,
            SHARI_AXE,
            ZIMENF_POTION,
            BRONK_PAY,
            SHARI_PAY,
            ZIMENF_PAY,
            BEAR_PICTURE,
            TARANTULA_PICTURE,
            HONEY_JAR,
            BEAD,
            BEAD_PARCEL_1,
            BEAD_PARCEL_2,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30524-05.htm" => {
                if ctx.player_class_id() != DWARVEN_FIGHTER {
                    htmltext = if ctx.player_class_id() == SCAVENGER {
                        "30524-02a.htm"
                    } else {
                        "30524-08.htm"
                    }
                    .into();
                } else if ctx.player_level() < 19 {
                    htmltext = "30524-02.htm".into();
                } else if ctx.has_quest_items(&[RING_OF_RAVEN]) {
                    htmltext = "30524-04.htm".into();
                } else {
                    ctx.start_quest();
                    ctx.give_items(PIPPI_LETTER, 1);
                }
            }
            "30519_1" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[PIPPI_LETTER]) {
                    ctx.set_cond(2, true);
                    ctx.take_items(PIPPI_LETTER, -1);
                    htmltext = give_mion_errand(ctx);
                }
            }
            "30519_2" => {
                if ctx.has_at_least_one_quest_item(&[BRONK_PAY, SHARI_PAY, ZIMENF_PAY]) {
                    ctx.take_items(BRONK_PAY, -1);
                    ctx.take_items(SHARI_PAY, -1);
                    ctx.take_items(ZIMENF_PAY, -1);
                    htmltext = give_mion_errand(ctx);
                }
            }
            "30519-07.htm" => {
                let id = ctx.get_int("id");
                ctx.set_var("id", (id + 1).to_string());
            }
            "30519-09.htm" => {
                let id = ctx.get_int("id");
                let refusals = id % 10;
                let has_three_deliveries = ctx.is_cond(3);
                if refusals < 2 {
                    htmltext = "30519-07.htm".into();
                    ctx.set_var("id", (id + 1).to_string());
                } else if !has_three_deliveries {
                    htmltext = "30519-07.htm".into();
                } else if refusals == 2 {
                    ctx.set_var("id", (id + 1).to_string());
                } else if ctx.has_at_least_one_quest_item(&[SHARI_AXE, ZIMENF_POTION, BRONK_INGOT]) {
                    htmltext = "30519-10.htm".into();
                    ctx.set_cond(4, true);
                    ctx.take_items(SHARI_AXE, -1);
                    ctx.take_items(ZIMENF_POTION, -1);
                    ctx.take_items(BRONK_INGOT, -1);
                    ctx.give_items(MION_LETTER, 1);
                }
            }
            "30519-11.htm" => {
                if ctx.roll_bool() {
                    htmltext = "30519-06.htm".into();
                }
            }
            "30556-05b.htm" => {
                if ctx.is_cond(8) && ctx.has_quest_items(&[TARANTULA_PICTURE]) {
                    ctx.set_cond(9, true);
                    ctx.take_items(BEAD, -1);
                    ctx.take_items(TARANTULA_PICTURE, -1);
                    ctx.give_items(BEAD_PARCEL_1, 1);
                }
            }
            "30556-06b.htm" => {
                if ctx.is_cond(8) && ctx.has_quest_items(&[TARANTULA_PICTURE]) {
                    ctx.set_cond(12, true);
                    ctx.take_items(BEAD, -1);
                    ctx.take_items(TARANTULA_PICTURE, -1);
                    ctx.give_items(BEAD_PARCEL_2, 1);
                }
            }
            "30316-02.htm" | "30316-03.htm" => {
                if ctx.is_cond(9) && ctx.has_quest_items(&[BEAD_PARCEL_1]) {
                    ctx.set_cond(10, true);
                    ctx.take_items(BEAD_PARCEL_1, -1);
                    ctx.give_items(RAUT_TELEPORT_SCROLL, 1);
                }
            }
            "30557-03.htm" => {
                if ctx.is_cond(10) && ctx.has_quest_items(&[RAUT_TELEPORT_SCROLL]) {
                    ctx.set_cond(11, true);
                    ctx.take_items(RAUT_TELEPORT_SCROLL, -1);
                    ctx.give_items(SUCCUBUS_UNDIES, 1);
                    crate::game_loop::npc::remove_and_respawn(ctx.world, ctx.npc);
                }
            }
            "31958-02.htm" => {
                if ctx.is_cond(12) && ctx.has_quest_items(&[BEAD_PARCEL_2]) {
                    ctx.take_items(BEAD_PARCEL_2, -1);
                    award_ring_of_raven(ctx);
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
            state::CREATED => htmltext = "30524-01.htm".into(),
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    PIPPI => {
                        if cond == 1 {
                            htmltext = "30524-06.htm".into();
                        } else if cond > 1 {
                            htmltext = "30524-07.htm".into();
                        }
                    }
                    MION => {
                        if ctx.has_quest_items(&[PIPPI_LETTER]) {
                            htmltext = "30519-01.htm".into();
                        } else if ctx.has_at_least_one_quest_item(&[
                            BRONK_INGOT,
                            SHARI_AXE,
                            ZIMENF_POTION,
                        ]) {
                            htmltext = if ctx.get_int("id") % 10 == 0 {
                                "30519-05.htm"
                            } else {
                                "30519-08.htm"
                            }
                            .into();
                        } else if ctx
                            .has_at_least_one_quest_item(&[BRONK_PAY, SHARI_PAY, ZIMENF_PAY])
                        {
                            if ctx.get_int("id") < 50 {
                                htmltext = "30519-12.htm".into();
                            } else {
                                htmltext = "30519-15.htm".into();
                                ctx.set_cond(4, true);
                                ctx.take_items(BRONK_PAY, -1);
                                ctx.take_items(SHARI_PAY, -1);
                                ctx.take_items(ZIMENF_PAY, -1);
                                ctx.give_items(MION_LETTER, 1);
                            }
                        } else if cond == 4 {
                            htmltext = "30519-13.htm".into();
                        } else if cond > 4 {
                            htmltext = "30519-14.htm".into();
                        }
                    }
                    SHARI => {
                        if let Some(page) = deliver_errand(ctx, SHARI_AXE, SHARI_PAY, "30517") {
                            htmltext = page;
                        }
                    }
                    BRONK => {
                        if let Some(page) = deliver_errand(ctx, BRONK_INGOT, BRONK_PAY, "30525") {
                            htmltext = page;
                        }
                    }
                    ZIMENF => {
                        if let Some(page) = deliver_errand(ctx, ZIMENF_POTION, ZIMENF_PAY, "30538")
                        {
                            htmltext = page;
                        }
                    }
                    TOMA => {
                        if cond == 4 {
                            htmltext = "30556-01.htm".into();
                            ctx.set_cond(5, true);
                            ctx.take_items(MION_LETTER, -1);
                            ctx.give_items(BEAR_PICTURE, 1);
                        } else if cond == 5 {
                            htmltext = "30556-02.htm".into();
                        } else if cond == 6 {
                            htmltext = "30556-03.htm".into();
                            ctx.set_cond(7, true);
                            ctx.take_items(HONEY_JAR, -1);
                            ctx.take_items(BEAR_PICTURE, -1);
                            ctx.give_items(TARANTULA_PICTURE, 1);
                        } else if cond == 7 {
                            htmltext = "30556-04.htm".into();
                        } else if cond == 8 {
                            htmltext = "30556-05a.htm".into();
                        } else if cond == 9 {
                            htmltext = "30556-06a.htm".into();
                        } else if cond == 10 || cond == 11 {
                            htmltext = "30556-07.htm".into();
                        } else if cond == 12 {
                            htmltext = "30556-06c.htm".into();
                        }
                    }
                    RAUT => {
                        if cond == 9 {
                            htmltext = "30316-01.htm".into();
                        } else if cond == 10 {
                            htmltext = "30316-04.htm".into();
                        } else if cond == 11 {
                            htmltext = "30316-05.htm".into();
                            ctx.take_items(SUCCUBUS_UNDIES, -1);
                            award_ring_of_raven(ctx);
                        }
                    }
                    TORAI => {
                        if cond == 10 {
                            htmltext = "30557-01.htm".into();
                        }
                    }
                    YASHENI => {
                        if cond == 12 {
                            htmltext = "31958-01.htm".into();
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
        if ctx.npc_id == HUNTER_BEAR {
            ctx.mark_first_attacker();
            return;
        }
        ctx.mark_first_attacker_of_all();
        if ctx.attack_skill_id() == Some(SPOIL) {
            ctx.set_npc_var_int(WAS_SPOIL_USED, 1);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let needs_spoil = ctx.npc_id != HUNTER_BEAR;
        if needs_spoil && !ctx.has_npc_var(WAS_SPOIL_USED) {
            return;
        }
        if !ctx.retarget_to_first_attacker(FirstAttackerMark::Shared) {
            return;
        }

        match ctx.npc_id {
            HUNTER_BEAR => {
                if ctx.is_cond(5) {
                    let step = ctx.get_int("step");
                    if step > 20 && (step - 20) * 10 >= ctx.roll(100) {
                        let npc = ctx.npc;
                        ctx.add_spawn_at_object(HONEY_BEAR, npc, false, HONEY_BEAR_DESPAWN_MS);
                        ctx.unset("step");
                    } else {
                        ctx.set_var("step", (step + 1).to_string());
                    }
                }
            }
            HONEY_BEAR => {
                if ctx.is_cond(5) && ctx.quest_items_count(HONEY_JAR) < 5 {
                    ctx.give_items(HONEY_JAR, 1);
                    if ctx.quest_items_count(HONEY_JAR) >= 5 {
                        ctx.set_cond(6, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            HUNTER_TARANTULA | PLUNDER_TARANTULA => {
                let chance = if ctx.npc_id == HUNTER_TARANTULA {
                    33
                } else {
                    60
                };
                if ctx.is_cond(7) && ctx.roll(100) < chance && ctx.quest_items_count(BEAD) < 20 {
                    ctx.give_items(BEAD, 1);
                    if ctx.quest_items_count(BEAD) >= 20 {
                        ctx.set_cond(8, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            _ => {}
        }
    }
}
