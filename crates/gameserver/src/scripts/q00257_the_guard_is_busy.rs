//! The Guard is Busy (257) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00257_TheGuardIsBusy/Q00257_TheGuardIsBusy.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// Items
const GLUDIO_LORD_MARK: i32 = 1084;
const ORC_AMULET: i32 = 752;
const ORC_NECKLACE: i32 = 1085;
const WEREWOLF_FANG: i32 = 1086;
// Newbie Items
const SPIRITSHOT_FOR_BEGINNERS: i32 = 5790;
const SOULSHOT_FOR_BEGINNERS: i32 = 5789;

const GILBERT: i32 = 30039;
const MONSTERS: [i32; 9] = [20006, 20093, 20096, 20098, 20130, 20131, 20132, 20342, 20343];
const RACE_ORC: i32 = 3;
/// `PlayerVariables.NEWBIE_SHOTS_RECEIVED`.
const NEWBIE_SHOTS_RECEIVED: &str = "NEWBIE_SHOTS_RECEIVED";

pub struct Q00257TheGuardIsBusy;

impl QuestScript for Q00257TheGuardIsBusy {
    fn id(&self) -> i32 {
        257
    }
    fn name(&self) -> &'static str {
        "Q00257_TheGuardIsBusy"
    }
    fn description(&self) -> &'static str {
        "The Guard is Busy"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00257_TheGuardIsBusy"
    }
    fn start_npcs(&self) -> &[i32] {
        &[GILBERT]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[GILBERT]
    }
    fn kill_npcs(&self) -> &[i32] {
        &MONSTERS
    }
    fn quest_items(&self) -> &[i32] {
        &[ORC_AMULET, ORC_NECKLACE, WEREWOLF_FANG, GLUDIO_LORD_MARK]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "30039-03.htm" && ctx.is_created() && ctx.player_level() >= 6 {
            ctx.start_quest();
            ctx.give_items(GLUDIO_LORD_MARK, 1);
        } else if event == "30039-05.htm"
            && ctx.is_started()
            && ctx.has_quest_items(&[GLUDIO_LORD_MARK])
        {
            ctx.take_items(GLUDIO_LORD_MARK, -1);
            ctx.exit_quest(true, true);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let mut htmltext = ctx.no_quest_html();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < 6 { "30039-01.htm" } else { "30039-02.htm" }.into();
            }
            state::STARTED => {
                let amulets = ctx.quest_items_count(ORC_AMULET);
                let necklaces = ctx.quest_items_count(ORC_NECKLACE);
                let fangs = ctx.quest_items_count(WEREWOLF_FANG);
                if amulets + necklaces + fangs == 0 {
                    htmltext = "30039-04.htm".into();
                } else {
                    htmltext = "30039-07.htm".into();
                    let mut reward = 10 * amulets + 20 * fangs + 20 * necklaces;
                    if !ctx.alt_villages_rep_quest_reward() && amulets + necklaces + fangs >= 10 {
                        reward += 1000;
                    }
                    ctx.take_items(ORC_AMULET, -1);
                    ctx.take_items(ORC_NECKLACE, -1);
                    ctx.take_items(WEREWOLF_FANG, -1);
                    ctx.give_adena(reward, true);
                    // Give newbie reward if player is eligible.
                    if ctx.is_newbie() && ctx.get_int("Reward") == 0 {
                        let received = ctx.player_var_int(NEWBIE_SHOTS_RECEIVED, 0);
                        if received < 1 {
                            ctx.tutorial_show_question_mark(26);
                            ctx.set_var("Reward", "1");
                            if ctx.is_mage_class() && ctx.player_race() != RACE_ORC {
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
        let (item, chance) = match ctx.npc_id {
            20006 | 20130 | 20131 => (ORC_AMULET, 5),
            20093 | 20096 | 20098 => (ORC_NECKLACE, 5),
            20342 => (WEREWOLF_FANG, 2),
            20343 => (WEREWOLF_FANG, 4),
            20132 => (WEREWOLF_FANG, 5),
            _ => return,
        };
        if ctx.roll(10) < chance {
            ctx.give_items(item, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
