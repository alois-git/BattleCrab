//! Quest 374: Whisper of Dreams, Part 1.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const MANAKIA: i32 = 30515;
const TORAI: i32 = 30557;
// Monsters
const CAVE_BEAST: i32 = 20620;
const DEATH_WAVE: i32 = 20621;
// Items
const CAVE_BEAST_TOOTH: i32 = 5884;
const DEATH_WAVE_LIGHT: i32 = 5885;
const SEALED_MYSTERIOUS_STONE: i32 = 5886;
const MYSTERIOUS_STONE: i32 = 5887;
const MIN_LEVEL: i32 = 56;
/// Picked by number: armor part, count, adena (Dark Crystal, Nightmare,
/// Majestic, Tallum Tunic, Tallum Stockings).
const REWARDS: [(i32, i64, i64); 5] = [
    (5486, 3, 2950),
    (5487, 2, 18050),
    (5488, 2, 18050),
    (5485, 4, 10450),
    (5489, 6, 15550),
];

pub struct Q00374WhisperOfDreamsPart1;

impl QuestScript for Q00374WhisperOfDreamsPart1 {
    fn id(&self) -> i32 {
        374
    }

    fn name(&self) -> &'static str {
        "Q00374_WhisperOfDreamsPart1"
    }

    fn description(&self) -> &'static str {
        "Whisper of Dreams, Part 1"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00374_WhisperOfDreamsPart1"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MANAKIA]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MANAKIA, TORAI]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[CAVE_BEAST, DEATH_WAVE]
    }

    fn quest_items(&self) -> &[i32] {
        &[DEATH_WAVE_LIGHT, CAVE_BEAST_TOOTH, SEALED_MYSTERIOUS_STONE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let choice = event.parse::<usize>().ok().filter(|&n| n < REWARDS.len());
        if event == "30515-03.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
            ctx.set_var("condStone", "1");
        } else if let Some(choice) = choice
            && ctx.is_started()
        {
            if ctx.quest_items_count(CAVE_BEAST_TOOTH) >= 65
                && ctx.quest_items_count(DEATH_WAVE_LIGHT) >= 65
            {
                htmltext = "30515-06.htm".into();
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                let (item, count, adena) = REWARDS[choice];
                ctx.take_items(CAVE_BEAST_TOOTH, -1);
                ctx.take_items(DEATH_WAVE_LIGHT, -1);
                ctx.give_adena(adena, true);
                ctx.reward_items(item, count);
            } else {
                htmltext = "30515-07.htm".into();
            }
        } else if event == "30515-08.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        } else if event == "30557-02.htm" {
            if ctx.is_cond(2) && ctx.has_quest_items(&[SEALED_MYSTERIOUS_STONE]) {
                ctx.set_cond(3, true);
                ctx.take_items(SEALED_MYSTERIOUS_STONE, -1);
                ctx.give_items(MYSTERIOUS_STONE, 1);
            } else {
                htmltext = "30557-03.htm".into();
            }
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30515-01.htm"
                } else {
                    "30515-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    MANAKIA => {
                        if !ctx.has_quest_items(&[SEALED_MYSTERIOUS_STONE]) {
                            htmltext = if ctx.quest_items_count(CAVE_BEAST_TOOTH) >= 65
                                && ctx.quest_items_count(DEATH_WAVE_LIGHT) >= 65
                            {
                                "30515-05.htm"
                            } else {
                                "30515-04.htm"
                            }
                            .into();
                        } else if cond == 1 {
                            htmltext = "30515-09.htm".into();
                            ctx.set_cond(2, true);
                        } else {
                            htmltext = "30515-10.htm".into();
                        }
                    }
                    TORAI => {
                        if cond == 2 && ctx.has_quest_items(&[SEALED_MYSTERIOUS_STONE]) {
                            htmltext = "30557-01.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_with_state(state::STARTED) else {
            return;
        };
        let killer = ctx.player;
        if ctx.roll_bool() {
            let item = if ctx.npc_id == CAVE_BEAST {
                CAVE_BEAST_TOOTH
            } else {
                DEATH_WAVE_LIGHT
            };
            ctx.retarget(member);
            if ctx.quest_items_count(item) < 65 {
                ctx.give_items(item, 1);
                ctx.play_sound(if ctx.quest_items_count(item) >= 65 {
                    QuestSound::ITEMSOUND_QUEST_MIDDLE
                } else {
                    QuestSound::ITEMSOUND_QUEST_ITEMGET
                });
            }
            ctx.retarget(killer);
        }
        // Every party member still owed the sealed stone rolls for it.
        for member in ctx.party_members().unwrap_or_else(|| vec![killer]) {
            ctx.retarget(member);
            if ctx.has_qs()
                && ctx.get_var("condStone").as_deref() == Some("1")
                && ctx.in_party_range(member, true)
                && ctx.roll(100) < 1
            {
                ctx.give_items(SEALED_MYSTERIOUS_STONE, 1);
                ctx.unset("condStone");
            }
        }
        ctx.retarget(killer);
    }
}
