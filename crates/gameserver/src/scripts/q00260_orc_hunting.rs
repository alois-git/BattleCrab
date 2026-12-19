//! Hunt the Orcs (260) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00260_OrcHunting/Q00260_OrcHunting.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const RAYEN: i32 = 30221;
// Monsters
const KABOO_ORC: i32 = 20468;
const KABOO_ORC_ARCHER: i32 = 20469;
const KABOO_ORC_GRUNT: i32 = 20470;
const KABOO_ORC_FIGHTER: i32 = 20471;
const KABOO_ORC_FIGHTER_LEADER: i32 = 20472;
const KABOO_ORC_FIGHTER_LIEUTENANT: i32 = 20473;
// Items
const ORC_AMULET: i32 = 1114;
const ORC_NECKLACE: i32 = 1115;
// Newbie Items
const SPIRITSHOT_FOR_BEGINNERS: i32 = 5790;
const SOULSHOT_FOR_BEGINNERS: i32 = 5789;

const RACE_ELF: i32 = 1;
/// `PlayerVariables.NEWBIE_SHOTS_RECEIVED`.
const NEWBIE_SHOTS_RECEIVED: &str = "NEWBIE_SHOTS_RECEIVED";

pub struct Q00260OrcHunting;

impl QuestScript for Q00260OrcHunting {
    fn id(&self) -> i32 {
        260
    }
    fn name(&self) -> &'static str {
        "Q00260_OrcHunting"
    }
    fn description(&self) -> &'static str {
        "Hunt the Orcs"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00260_OrcHunting"
    }
    fn start_npcs(&self) -> &[i32] {
        &[RAYEN]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[RAYEN]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            KABOO_ORC,
            KABOO_ORC_ARCHER,
            KABOO_ORC_GRUNT,
            KABOO_ORC_FIGHTER,
            KABOO_ORC_FIGHTER_LEADER,
            KABOO_ORC_FIGHTER_LIEUTENANT,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[ORC_AMULET, ORC_NECKLACE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30221-03.htm"
            && ctx.is_created()
            && ctx.player_race() == RACE_ELF
            && ctx.player_level() >= 6
        {
            ctx.start_quest();
        } else if event == "30221-06.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != RACE_ELF {
                    "30221-00.htm"
                } else if ctx.player_level() < 6 {
                    "30221-01.htm"
                } else {
                    "30221-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let amulet = ctx.quest_items_count(ORC_AMULET);
                let necklace = ctx.quest_items_count(ORC_NECKLACE);
                if amulet == 0 && necklace == 0 {
                    htmltext = "30221-04.htm".into();
                } else {
                    htmltext = "30221-05.htm".into();
                    let mut reward = amulet * 12 + necklace * 30;
                    if !ctx.alt_villages_rep_quest_reward() && amulet + necklace >= 10 {
                        reward += 1000;
                    }
                    ctx.take_items(ORC_AMULET, -1);
                    ctx.take_items(ORC_NECKLACE, -1);
                    ctx.give_adena(reward, true);
                    // Give newbie reward if player is eligible.
                    if ctx.is_newbie() && ctx.get_int("Reward") == 0 {
                        let received = ctx.player_var_int(NEWBIE_SHOTS_RECEIVED, 0);
                        if received < 1 {
                            ctx.tutorial_show_question_mark(26);
                            ctx.set_var("Reward", "1");
                            if ctx.is_mage_class() {
                                ctx.play_tutorial_voice("tutorial_voice_027");
                                ctx.give_items(SPIRITSHOT_FOR_BEGINNERS, 3000);
                            } else {
                                ctx.play_tutorial_voice("tutorial_voice_026");
                                ctx.give_items(SOULSHOT_FOR_BEGINNERS, 6000);
                            }
                            ctx.set_player_var_int(NEWBIE_SHOTS_RECEIVED, received + 1);
                        }
                    }
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let item = match ctx.npc_id {
            KABOO_ORC | KABOO_ORC_GRUNT | KABOO_ORC_ARCHER => ORC_AMULET,
            KABOO_ORC_FIGHTER | KABOO_ORC_FIGHTER_LEADER | KABOO_ORC_FIGHTER_LIEUTENANT => {
                ORC_NECKLACE
            }
            _ => return,
        };
        if ctx.roll(10) < 5 {
            ctx.give_items(item, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
