//! Path to a Warrior (401) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00401_PathOfTheWarrior/Q00401_PathOfTheWarrior.java`.
//!
//! Reference port for the first-class-change test shape (see
//! `docs/pure-interlude/quest_port_brief.md`): class/level gates in
//! `onEvent`, a kill stage gated on the weapon in the right hand, the
//! Medallion of Warrior (1145) + XP/SP + a broadcast `SocialAction(3)` at the
//! end and a **repeatable** exit. The class change itself is the village
//! master's (`ElfHumanFighterChange1`), not the quest's.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::npc::FirstAttackerMark;
use crate::model::quest::state;

// Items
const AURON_LETTER: i32 = 1138;
const WARRIOR_GUILD_MARK: i32 = 1139;
const RUSTED_BRONZE_SWORD_1: i32 = 1140;
const RUSTED_BRONZE_SWORD_2: i32 = 1141;
const RUSTED_BRONZE_SWORD_3: i32 = 1142;
const SIMPLON_LETTER: i32 = 1143;
const POISON_SPIDER_LEG: i32 = 1144;
const MEDALLION_OF_WARRIOR: i32 = 1145;

// NPCs
const AURON: i32 = 30010;
const SIMPLON: i32 = 30253;

/// `PlayerClass.FIGHTER` / `PlayerClass.WARRIOR`.
const FIGHTER: i32 = 0;
const WARRIOR: i32 = 1;

pub struct Q00401PathOfTheWarrior;

impl QuestScript for Q00401PathOfTheWarrior {
    fn id(&self) -> i32 {
        401
    }

    fn name(&self) -> &'static str {
        "Q00401_PathOfTheWarrior"
    }

    fn description(&self) -> &'static str {
        "Path to a Warrior"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00401_PathOfTheWarrior"
    }

    fn start_npcs(&self) -> &[i32] {
        &[AURON]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[AURON, SIMPLON]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[20035, 20038, 20042, 20043]
    }

    fn attack_npcs(&self) -> &[i32] {
        &[20038, 20043]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            AURON_LETTER,
            WARRIOR_GUILD_MARK,
            RUSTED_BRONZE_SWORD_1,
            RUSTED_BRONZE_SWORD_2,
            RUSTED_BRONZE_SWORD_3,
            SIMPLON_LETTER,
            POISON_SPIDER_LEG,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        if event == "30010-05.htm" {
            if ctx.player_class_id() != FIGHTER {
                htmltext = if ctx.player_class_id() == WARRIOR {
                    "30010-03.htm"
                } else {
                    "30010-02b.htm"
                }
                .into();
            } else if ctx.player_level() < 19 {
                htmltext = "30010-02.htm".into();
            } else if ctx.has_quest_items(&[MEDALLION_OF_WARRIOR]) {
                htmltext = "30010-04.htm".into();
            }
        } else if event == "30010-06.htm"
            && ctx.is_created()
            && ctx.player_class_id() == FIGHTER
            && ctx.player_level() >= 19
        {
            ctx.start_quest();
            ctx.give_items(AURON_LETTER, 1);
        } else if event == "30253-02.htm" && ctx.is_cond(1) && ctx.has_quest_items(&[AURON_LETTER])
        {
            ctx.set_cond(2, true);
            ctx.take_items(AURON_LETTER, -1);
            ctx.give_items(WARRIOR_GUILD_MARK, 1);
        } else if event == "30010-11.htm"
            && ctx.is_cond(4)
            && ctx.has_quest_items(&[RUSTED_BRONZE_SWORD_2, SIMPLON_LETTER])
        {
            ctx.set_cond(5, true);
            ctx.take_items(RUSTED_BRONZE_SWORD_2, -1);
            ctx.take_items(SIMPLON_LETTER, -1);
            ctx.give_items(RUSTED_BRONZE_SWORD_3, 1);
        }

        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => htmltext = "30010-01.htm".into(),
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    AURON => {
                        if cond == 1 {
                            htmltext = "30010-07.htm".into();
                        } else if cond == 2 || cond == 3 {
                            htmltext = "30010-08.htm".into();
                        } else if cond == 4 {
                            htmltext = "30010-09.htm".into();
                        } else if cond == 5 {
                            htmltext = "30010-12.htm".into();
                        } else if cond == 6 {
                            htmltext = "30010-13.htm".into();
                            ctx.take_items(POISON_SPIDER_LEG, -1);
                            ctx.take_items(RUSTED_BRONZE_SWORD_3, 1);
                            ctx.give_items(MEDALLION_OF_WARRIOR, 1);
                            ctx.add_exp_and_sp(3200, 1500);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(true, true);
                        }
                    }
                    SIMPLON => {
                        if cond == 1 {
                            htmltext = "30253-01.htm".into();
                        } else if cond == 2 {
                            if !ctx.has_quest_items(&[RUSTED_BRONZE_SWORD_1]) {
                                htmltext = "30253-03.htm".into();
                            } else if ctx.quest_items_count(RUSTED_BRONZE_SWORD_1) <= 9 {
                                htmltext = "30253-03b.htm".into();
                            }
                        } else if cond == 3 {
                            htmltext = "30253-04.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(RUSTED_BRONZE_SWORD_1, 10);
                            ctx.take_items(WARRIOR_GUILD_MARK, -1);
                            ctx.give_items(RUSTED_BRONZE_SWORD_2, 1);
                            ctx.give_items(SIMPLON_LETTER, 1);
                        } else if cond == 4 {
                            htmltext = "30253-05.htm".into();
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
        let has_sword = ctx.equipped_weapon_id() == RUSTED_BRONZE_SWORD_3;
        ctx.mark_first_attacker_with_weapon(FirstAttackerMark::WarriorAndRogue, has_sword);
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        // A skeleton pays its killer, a spider its first attacker.
        let is_spider = matches!(ctx.npc_id, 20038 | 20043);
        if is_spider && !ctx.retarget_to_first_attacker(FirstAttackerMark::WarriorAndRogue) {
            return;
        }
        if !ctx.is_started() {
            return;
        }

        match ctx.npc_id {
            20035 | 20042 => {
                if ctx.is_cond(2)
                    && ctx.roll(10) < 4
                    && ctx.quest_items_count(RUSTED_BRONZE_SWORD_1) < 10
                {
                    ctx.give_items(RUSTED_BRONZE_SWORD_1, 1);
                    if ctx.quest_items_count(RUSTED_BRONZE_SWORD_1) >= 10 {
                        ctx.set_cond(3, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            20038 | 20043 => {
                if ctx.is_cond(5)
                    && ctx.quest_items_count(POISON_SPIDER_LEG) < 20
                {
                    ctx.give_items(POISON_SPIDER_LEG, 1);
                    if ctx.quest_items_count(POISON_SPIDER_LEG) >= 20 {
                        ctx.set_cond(6, true);
                    } else {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            _ => {}
        }
    }
}
