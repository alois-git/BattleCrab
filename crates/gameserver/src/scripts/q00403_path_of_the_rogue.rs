//! Path to a Rogue (403) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00403_PathOfTheRogue/Q00403_PathOfTheRogue.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::npc::FirstAttackerMark;
use crate::model::quest::state;

// NPCs
const BEZIQUE: i32 = 30379;
const NETI: i32 = 30425;
// Items
const BEZIQUE_LETTER: i32 = 1180;
const NETI_BOW: i32 = 1181;
const NETI_DAGGER: i32 = 1182;
const SPARTOI_BONES: i32 = 1183;
const HORSESHOE_OF_LIGHT: i32 = 1184;
const MOST_WANTED_LIST: i32 = 1185;
const STOLEN_JEWELRY: i32 = 1186;
const STOLEN_TOMES: i32 = 1187;
const STOLEN_RING: i32 = 1188;
const STOLEN_NECKLACE: i32 = 1189;
const BEZIQUE_RECOMMENDATION: i32 = 1190;

/// `PlayerClass.FIGHTER` / `PlayerClass.ROGUE`.
const FIGHTER: i32 = 0;
const ROGUE: i32 = 7;

const CATS_EYE_BANDIT: i32 = 27038;
const YOU_CHILDISH_FOOL: i32 = 40306;
const SHAMEFUL_INCIDENT: i32 = 40307;

pub struct Q00403PathOfTheRogue;

/// The Spartoi bone drop shared by the cond-2 mobs; `chance` out of 10.
fn spartoi_bone(ctx: &mut QuestCtx, chance: i32) {
    if ctx.is_cond(2) && ctx.roll(10) < chance && ctx.quest_items_count(SPARTOI_BONES) < 10 {
        ctx.give_items(SPARTOI_BONES, 1);
        if ctx.quest_items_count(SPARTOI_BONES) >= 10 {
            ctx.set_cond(3, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

impl QuestScript for Q00403PathOfTheRogue {
    fn id(&self) -> i32 {
        403
    }

    fn name(&self) -> &'static str {
        "Q00403_PathOfTheRogue"
    }

    fn description(&self) -> &'static str {
        "Path to a Rogue"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00403_PathOfTheRogue"
    }

    fn start_npcs(&self) -> &[i32] {
        &[BEZIQUE]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[BEZIQUE, NETI]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[20035, 20042, 20045, 20051, 20054, 20060, CATS_EYE_BANDIT]
    }

    fn attack_npcs(&self) -> &[i32] {
        self.kill_npcs()
    }

    fn quest_items(&self) -> &[i32] {
        &[
            BEZIQUE_LETTER,
            NETI_BOW,
            NETI_DAGGER,
            SPARTOI_BONES,
            HORSESHOE_OF_LIGHT,
            MOST_WANTED_LIST,
            STOLEN_JEWELRY,
            STOLEN_TOMES,
            STOLEN_RING,
            STOLEN_NECKLACE,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30379-05.htm" => {
                if ctx.player_class_id() != FIGHTER {
                    htmltext = if ctx.player_class_id() == ROGUE {
                        "30379-02a.htm"
                    } else {
                        "30379-02.htm"
                    }
                    .into();
                } else if ctx.player_level() < 19 {
                    htmltext = "30379-02.htm".into();
                } else if ctx.has_quest_items(&[BEZIQUE_RECOMMENDATION]) {
                    htmltext = "30379-04.htm".into();
                }
            }
            "30379-06.htm" => {
                if ctx.is_created()
                    && ctx.player_class_id() == FIGHTER
                    && ctx.player_level() >= 19
                {
                    ctx.start_quest();
                    ctx.give_items(BEZIQUE_LETTER, 1);
                }
            }
            "30425-05.htm" => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    ctx.take_items(BEZIQUE_LETTER, 1);
                    ctx.give_items(NETI_BOW, 1);
                    ctx.give_items(NETI_DAGGER, 1);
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
            state::CREATED => htmltext = "30379-01.htm".into(),
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    BEZIQUE => {
                        if cond == 1 {
                            htmltext = "30379-07.htm".into();
                        } else if cond == 2 || cond == 3 {
                            htmltext = "30379-10.htm".into();
                        } else if cond == 4 {
                            htmltext = "30379-08.htm".into();
                            ctx.set_cond(5, true);
                            ctx.take_items(HORSESHOE_OF_LIGHT, -1);
                            ctx.give_items(MOST_WANTED_LIST, 1);
                        } else if cond == 5 {
                            htmltext = "30379-11.htm".into();
                        } else if cond == 6 {
                            htmltext = "30379-09.htm".into();
                            ctx.take_items(NETI_BOW, 1);
                            ctx.take_items(NETI_DAGGER, 1);
                            ctx.take_items(STOLEN_JEWELRY, 1);
                            ctx.take_items(STOLEN_NECKLACE, 1);
                            ctx.take_items(STOLEN_RING, 1);
                            ctx.take_items(STOLEN_TOMES, 1);
                            ctx.give_items(BEZIQUE_RECOMMENDATION, 1);
                            ctx.add_exp_and_sp(3200, 1500);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(true, true);
                        }
                    }
                    NETI => {
                        if cond == 1 {
                            htmltext = "30425-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "30425-06.htm".into();
                        } else if cond == 3 {
                            htmltext = "30425-07.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(SPARTOI_BONES, 10);
                            ctx.give_items(HORSESHOE_OF_LIGHT, 1);
                        } else if cond > 3 {
                            htmltext = "30425-08.htm".into();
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
        let weapon = ctx.equipped_weapon_id();
        let has_netis_weapon = weapon == NETI_BOW || weapon == NETI_DAGGER;
        if ctx.mark_first_attacker_with_weapon(FirstAttackerMark::WarriorAndRogue, has_netis_weapon)
            && ctx.npc_id == CATS_EYE_BANDIT
        {
            ctx.npc_say(YOU_CHILDISH_FOOL);
        }
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.retarget_to_first_attacker(FirstAttackerMark::WarriorAndRogue) {
            return;
        }

        match ctx.npc_id {
            20035 | 20045 | 20051 => spartoi_bone(ctx, 2),
            20042 => spartoi_bone(ctx, 3),
            20054 | 20060 => spartoi_bone(ctx, 8),
            CATS_EYE_BANDIT => {
                ctx.npc_say(SHAMEFUL_INCIDENT);
                if ctx.is_cond(5) {
                    let random_item = ctx.roll_range(STOLEN_JEWELRY, STOLEN_NECKLACE);
                    if !ctx.has_quest_items(&[random_item]) {
                        ctx.give_items(random_item, 1);
                        if ctx.has_quest_items(&[
                            STOLEN_JEWELRY,
                            STOLEN_TOMES,
                            STOLEN_RING,
                            STOLEN_NECKLACE,
                        ]) {
                            ctx.set_cond(6, true);
                        } else {
                            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
