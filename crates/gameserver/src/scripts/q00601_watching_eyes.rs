//! Quest 601: Watching Eyes.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const EYE_OF_ARGOS: i32 = 31683;
// Monsters
const DISCIPLES_OF_PROTECTION: i32 = 21306;
const DISCIPLES_OF_PUNISHMENT: i32 = 21308;
const DISCIPLES_OF_PUNISHMENT_2: i32 = 21309;
const DISCIPLES_OF_AUTHORITY: i32 = 21310;
const DISCIPLES_OF_AUTHORITY_2: i32 = 21311;
// Items
const PROOF_OF_AVENGER: i32 = 7188;
const MIN_LEVEL: i32 = 71;
/// Reward item (0 = adena only, no exp), adena, and the roll (of 100) it
/// is below.
const REWARDS: [(i32, i64, i32); 4] = [
    (6699, 90000, 20),
    (6698, 80000, 40),
    (6700, 40000, 50),
    (0, 230000, 100),
];

pub struct Q00601WatchingEyes;

impl QuestScript for Q00601WatchingEyes {
    fn id(&self) -> i32 {
        601
    }

    fn name(&self) -> &'static str {
        "Q00601_WatchingEyes"
    }

    fn description(&self) -> &'static str {
        "Watching Eyes"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00601_WatchingEyes"
    }

    fn start_npcs(&self) -> &[i32] {
        &[EYE_OF_ARGOS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[EYE_OF_ARGOS]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            DISCIPLES_OF_PROTECTION,
            DISCIPLES_OF_PUNISHMENT,
            DISCIPLES_OF_PUNISHMENT_2,
            DISCIPLES_OF_AUTHORITY,
            DISCIPLES_OF_AUTHORITY_2,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[PROOF_OF_AVENGER]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        if event == "31683-03.htm" && ctx.is_created() {
            if ctx.player_level() < MIN_LEVEL {
                htmltext = "31683-02.htm".into();
            } else {
                ctx.start_quest();
            }
        } else if event == "31683-07.htm" && ctx.is_cond(2) {
            ctx.take_items(PROOF_OF_AVENGER, -1);
            let random = ctx.roll(100);
            if let Some(&(item, adena, _)) = REWARDS.iter().find(|r| random < r.2) {
                ctx.give_adena(adena, true);
                if item != 0 {
                    ctx.give_items(item, 5);
                    ctx.add_exp_and_sp(120000, 10000);
                }
            }
            ctx.exit_quest(true, true);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => htmltext = "31683-01.htm".into(),
            state::STARTED => match ctx.cond() {
                1 => {
                    htmltext = if ctx.has_quest_items(&[PROOF_OF_AVENGER]) {
                        "31683-05.htm"
                    } else {
                        "31683-04.htm"
                    }
                    .into();
                }
                2 => htmltext = "31683-06.htm".into(),
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(1, 1) else {
            return;
        };
        if ctx.roll_bool() {
            ctx.retarget(member);
            ctx.give_items(PROOF_OF_AVENGER, 1);
            if ctx.quest_items_count(PROOF_OF_AVENGER) < 100 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
