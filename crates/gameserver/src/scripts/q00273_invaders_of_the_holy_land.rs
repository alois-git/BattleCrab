//! Invaders of the Holy Land (273) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00273_InvadersOfTheHolyLand/Q00273_InvadersOfTheHolyLand.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const VARKEES: i32 = 30566;
// Monsters
const RAKECLAW_IMP: i32 = 20311;
const RAKECLAW_IMP_HUNTER: i32 = 20312;
const RAKECLAW_IMP_CHIEFTAIN: i32 = 20313;
// Items
const BLACK_SOULSTONE: i32 = 1475;
const RED_SOULSTONE: i32 = 1476;
// Reward
const SOULSHOT_FOR_BEGINNERS: i32 = 5789;
const RACE_ORC: i32 = 3;
const MIN_LEVEL: i32 = 6;
/// `PlayerVariables.NEWBIE_SHOTS_RECEIVED`.
const NEWBIE_SHOTS_RECEIVED: &str = "NEWBIE_SHOTS_RECEIVED";

pub struct Q00273InvadersOfTheHolyLand;

impl QuestScript for Q00273InvadersOfTheHolyLand {
    fn id(&self) -> i32 {
        273
    }

    fn name(&self) -> &'static str {
        "Q00273_InvadersOfTheHolyLand"
    }

    fn description(&self) -> &'static str {
        "Invaders of the Holy Land"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00273_InvadersOfTheHolyLand"
    }

    fn start_npcs(&self) -> &[i32] {
        &[VARKEES]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[VARKEES]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[RAKECLAW_IMP, RAKECLAW_IMP_HUNTER, RAKECLAW_IMP_CHIEFTAIN]
    }

    fn quest_items(&self) -> &[i32] {
        &[BLACK_SOULSTONE, RED_SOULSTONE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "30566-03.htm"
            && ctx.is_created()
            && ctx.player_race() == RACE_ORC
            && ctx.player_level() >= MIN_LEVEL
        {
            ctx.start_quest();
        } else if event == "30566-07.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_race() != RACE_ORC {
                    "30566-00.htm"
                } else if ctx.player_level() < MIN_LEVEL {
                    "30566-01.htm"
                } else {
                    "30566-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let red = ctx.quest_items_count(RED_SOULSTONE);
                let black = ctx.quest_items_count(BLACK_SOULSTONE);
                if red + black == 0 {
                    htmltext = "30566-04.htm".into();
                } else {
                    htmltext = if red == 0 { "30566-05.htm" } else { "30566-06.htm" }.into();
                    let mut reward = black * 3 + red * 10;
                    if !ctx.alt_villages_rep_quest_reward() && black >= 10 {
                        reward += if red >= 1 { 1800 } else { 1500 };
                    }
                    ctx.take_items(BLACK_SOULSTONE, -1);
                    ctx.take_items(RED_SOULSTONE, -1);
                    ctx.give_adena(reward, true);
                    // Give newbie reward if player is eligible.
                    if ctx.is_newbie() && ctx.get_int("Reward") == 0 {
                        let received = ctx.player_var_int(NEWBIE_SHOTS_RECEIVED, 0);
                        if received < 1 {
                            ctx.give_items(SOULSHOT_FOR_BEGINNERS, 6000);
                            ctx.play_tutorial_voice("tutorial_voice_026");
                            ctx.set_var("Reward", "1");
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
        let probability = match ctx.npc_id {
            RAKECLAW_IMP => 90,
            RAKECLAW_IMP_HUNTER => 87,
            _ => 77,
        };
        let item = if ctx.roll(100) <= probability { BLACK_SOULSTONE } else { RED_SOULSTONE };
        ctx.give_items(item, 1);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}
