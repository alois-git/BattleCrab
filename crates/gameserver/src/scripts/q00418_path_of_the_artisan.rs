//! Path to an Artisan (418) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00418_PathOfTheArtisan/Q00418_PathOfTheArtisan.java`.
//!
//! Two endings, chosen with Silvera's `30527-08a` / `30527-08b` at cond 2:
//! Kluto's (cond 3–7, through Pinter) or the Obi–Hitchi one (cond 8–12).
//! Hitchi's answers lead to one of four judges: Lockirin (cond 10), Obi
//! (cond 11), Rydel (cond 12), or Hitchi at once (cond 9). In CT_0 this ending
//! wants the certificates and the box of Kluto's, so nobody can finish it.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::npc::FirstAttackerMark;
use crate::model::quest::state;

// NPCs
const SILVERA: i32 = 30527;
const KLUTO: i32 = 30317;
const PINTER: i32 = 30298;
const OBI: i32 = 32052;
const HITCHI: i32 = 31963;
const LOCKIRIN: i32 = 30531;
const RYDEL: i32 = 31956;
// Monsters
const BOOGLE_RATMAN: i32 = 20389;
const BOOGLE_RATMAN_LEADER: i32 = 20390;
const VUKU_ORC_FIGHTER: i32 = 20017;
// Items
const SILVERA_RING: i32 = 1632;
const FIRST_PASS_CERTIFICATE: i32 = 1633;
const SECOND_PASS_CERTIFICATE: i32 = 1634;
const FINAL_PASS_CERTIFICATE: i32 = 1635;
const BOOGLE_RATMAN_TOOTH: i32 = 1636;
const BOOGLE_RATMAN_LEADER_TOOTH: i32 = 1637;
const KLUTO_LETTER: i32 = 1638;
const FOOTPRINT_OF_THIEF: i32 = 1639;
const STOLEN_SECRET_BOX: i32 = 1640;
const SECRET_BOX: i32 = 1641;

/// `PlayerClass.DWARVEN_FIGHTER` / `PlayerClass.ARTISAN`.
const DWARVEN_FIGHTER: i32 = 53;
const ARTISAN: i32 = 56;

pub struct Q00418PathOfTheArtisan;

/// Both endings: the two certificates and the secret box for the final one.
fn award_final_pass(ctx: &mut QuestCtx, sp: i64) {
    ctx.take_items(FIRST_PASS_CERTIFICATE, -1);
    ctx.take_items(SECOND_PASS_CERTIFICATE, -1);
    ctx.take_items(SECRET_BOX, -1);
    ctx.give_items(FINAL_PASS_CERTIFICATE, 1);
    ctx.add_exp_and_sp(3200, sp);
    let player = ctx.player;
    ctx.broadcast_social_action(player, 3);
    ctx.exit_quest(true, true);
}

/// The boogle ratman teeth of cond 1: `max` of `tooth`, and `other_max` of
/// the other kind, move to cond 2.
fn ratman_tooth(ctx: &mut QuestCtx, tooth: i32, max: i64, other: i32, other_max: i64) {
    if ctx.quest_items_count(tooth) < max {
        ctx.give_items(tooth, 1);
    }
    if ctx.quest_items_count(tooth) >= max && ctx.quest_items_count(other) >= other_max {
        ctx.set_cond(2, true);
    } else {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

impl QuestScript for Q00418PathOfTheArtisan {
    fn id(&self) -> i32 {
        418
    }

    fn name(&self) -> &'static str {
        "Q00418_PathOfTheArtisan"
    }

    fn description(&self) -> &'static str {
        "Path to an Artisan"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00418_PathOfTheArtisan"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SILVERA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[SILVERA, KLUTO, PINTER, OBI, HITCHI, LOCKIRIN, RYDEL]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[BOOGLE_RATMAN, BOOGLE_RATMAN_LEADER, VUKU_ORC_FIGHTER]
    }

    fn attack_npcs(&self) -> &[i32] {
        self.kill_npcs()
    }

    fn quest_items(&self) -> &[i32] {
        &[
            SILVERA_RING,
            FIRST_PASS_CERTIFICATE,
            SECOND_PASS_CERTIFICATE,
            BOOGLE_RATMAN_TOOTH,
            BOOGLE_RATMAN_LEADER_TOOTH,
            KLUTO_LETTER,
            FOOTPRINT_OF_THIEF,
            STOLEN_SECRET_BOX,
            SECRET_BOX,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let has_final_items = |ctx: &QuestCtx| {
            ctx.has_quest_items(&[FIRST_PASS_CERTIFICATE, SECOND_PASS_CERTIFICATE, SECRET_BOX])
        };

        match event {
            "30527-05.htm" => {
                if ctx.player_class_id() != DWARVEN_FIGHTER {
                    htmltext = if ctx.player_class_id() == ARTISAN {
                        "30527-02a.htm"
                    } else {
                        "30527-02.htm"
                    }
                    .into();
                } else if ctx.player_level() < 19 {
                    htmltext = "30527-03.htm".into();
                } else if ctx.has_quest_items(&[FINAL_PASS_CERTIFICATE]) {
                    htmltext = "30527-04.htm".into();
                }
            }
            "30527-06.htm" => {
                if ctx.is_created()
                    && ctx.player_class_id() == DWARVEN_FIGHTER
                    && ctx.player_level() >= 19
                {
                    ctx.start_quest();
                    ctx.give_items(SILVERA_RING, 1);
                }
            }
            "30527-08a.htm" | "30527-08b.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[SILVERA_RING]) {
                    let kluto = event == "30527-08a.htm";
                    ctx.set_cond(if kluto { 3 } else { 8 }, true);
                    ctx.take_items(BOOGLE_RATMAN_LEADER_TOOTH, -1);
                    ctx.take_items(BOOGLE_RATMAN_TOOTH, -1);
                    ctx.take_items(SILVERA_RING, -1);
                    if kluto {
                        ctx.give_items(FIRST_PASS_CERTIFICATE, 1);
                    }
                }
            }
            "30317-04.htm" | "30317-07.htm" => {
                if ctx.is_cond(3) && ctx.has_quest_items(&[FIRST_PASS_CERTIFICATE]) {
                    ctx.set_cond(4, true);
                    ctx.give_items(KLUTO_LETTER, 1);
                }
            }
            "30317-10.htm" => {
                if ctx.is_cond(7) && has_final_items(ctx) {
                    award_final_pass(ctx, 6980);
                }
            }
            "30317-12.htm" => {
                if ctx.is_cond(7) && has_final_items(ctx) {
                    award_final_pass(ctx, 3490);
                }
            }
            "31963-10.htm" | "30531-05.htm" | "32052-11.htm" | "31956-04.htm" => {
                let judge_cond = match event {
                    "31963-10.htm" => 9,
                    "30531-05.htm" => 10,
                    "32052-11.htm" => 11,
                    _ => 12,
                };
                if ctx.is_cond(judge_cond) {
                    award_final_pass(ctx, 3490);
                }
            }
            "30298-03.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[KLUTO_LETTER]) {
                    ctx.set_cond(5, true);
                    ctx.take_items(KLUTO_LETTER, -1);
                    ctx.give_items(FOOTPRINT_OF_THIEF, 1);
                }
            }
            "30298-06.htm" => {
                if ctx.is_cond(6) && ctx.has_quest_items(&[FOOTPRINT_OF_THIEF, STOLEN_SECRET_BOX]) {
                    ctx.set_cond(7, true);
                    ctx.take_items(FOOTPRINT_OF_THIEF, -1);
                    ctx.take_items(STOLEN_SECRET_BOX, -1);
                    ctx.give_items(SECOND_PASS_CERTIFICATE, 1);
                    ctx.give_items(SECRET_BOX, 1);
                }
            }
            "32052-06.htm" => {
                if ctx.is_cond(8) {
                    ctx.set_cond(9, true);
                }
            }
            "31963-03.htm" => {
                if ctx.is_cond(9) {
                    ctx.set_cond(10, true);
                }
            }
            "31963-05.htm" => {
                if ctx.is_cond(9) {
                    ctx.set_cond(11, true);
                }
            }
            "31963-07.htm" => {
                if ctx.is_cond(9) {
                    ctx.set_cond(12, true);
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
            state::CREATED => htmltext = "30527-01.htm".into(),
            state::STARTED => {
                let page = match (ctx.npc_id, ctx.cond()) {
                    (SILVERA, 1) => "30527-07.htm",
                    (SILVERA, 2) => "30527-08.htm",
                    (SILVERA, 3) => "30527-09.htm",
                    (SILVERA, 8) => "30527-09a.htm",
                    (KLUTO, 3) => "30317-01.htm",
                    (KLUTO, 4) => "30317-08.htm",
                    (KLUTO, 7) => "30317-09.htm",
                    (PINTER, 4) => "30298-01.htm",
                    (PINTER, 5) => "30298-04.htm",
                    (PINTER, 6) => "30298-05.htm",
                    (PINTER, 7) => "30298-07.htm",
                    (OBI, 8) => "32052-01.htm",
                    (OBI, 9) => "32052-06a.htm",
                    (OBI, 11) => "32052-07.htm",
                    (HITCHI, 9) => "31963-01.htm",
                    (HITCHI, 10) => "31963-04.htm",
                    (HITCHI, 11) => "31963-06a.htm",
                    (HITCHI, 12) => "31963-08.htm",
                    (LOCKIRIN, 10) => "30531-01.htm",
                    (RYDEL, 12) => "31956-01.htm",
                    _ => "",
                };
                if !page.is_empty() {
                    htmltext = page.into();
                }
            }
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
            BOOGLE_RATMAN => {
                if ctx.is_cond(1) && ctx.roll(10) < 7 {
                    ratman_tooth(ctx, BOOGLE_RATMAN_TOOTH, 10, BOOGLE_RATMAN_LEADER_TOOTH, 2);
                }
            }
            BOOGLE_RATMAN_LEADER => {
                if ctx.is_cond(1) && ctx.roll(10) < 5 {
                    ratman_tooth(ctx, BOOGLE_RATMAN_LEADER_TOOTH, 2, BOOGLE_RATMAN_TOOTH, 10);
                }
            }
            VUKU_ORC_FIGHTER => {
                if ctx.is_cond(5) && ctx.roll(10) < 2 {
                    ctx.give_items(STOLEN_SECRET_BOX, 1);
                    ctx.set_cond(6, true);
                }
            }
            _ => {}
        }
    }
}
