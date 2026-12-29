//! Trial of the Challenger (211) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00211_TrialOfTheChallenger/Q00211_TrialOfTheChallenger.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_35, killer_is_in_range};

// NPCs
const FILAUR: i32 = 30535;
const KASH: i32 = 30644;
const MARTIEN: i32 = 30645;
const RALDO: i32 = 30646;
const CHEST_OF_SHYSLASSYS: i32 = 30647;
// Monsters
const SHYSLASSYS: i32 = 27110;
const GORR: i32 = 27112;
const BARAHAM: i32 = 27113;
const SUCCUBUS_QUEEN: i32 = 27114;
// Items
const LETTER_OF_KASH: i32 = 2628;
const WATCHER_EYE_1: i32 = 2629;
const WATCHER_EYE_2: i32 = 2630;
const SCROLL_OF_SHYSLASSYS: i32 = 2631;
const BROKEN_KEY: i32 = 2632;
// Rewards
const ADENA: i32 = 57;
const ELVEN_NECKLACE_BEADS: i32 = 1904;
const WHITE_TUNIC_PATTERN: i32 = 1936;
const IRON_BOOTS_DESIGN: i32 = 1940;
const MANTICOR_SKIN_GAITERS_PATTERN: i32 = 1943;
const RIP_GAUNTLETS_PATTERN: i32 = 1946;
const TOME_OF_BLOOD_PAGE: i32 = 2030;
const MITHRIL_SCALE_GAITERS_MATERIAL: i32 = 2918;
const BRIGANDINE_GAUNTLETS_PATTERN: i32 = 2927;
const MARK_OF_CHALLENGER: i32 = 2627;
// `PlayerClass` ordinals.
const WARRIOR: i32 = 1;
const ELVEN_KNIGHT: i32 = 19;
const PALUS_KNIGHT: i32 = 32;
const ORC_RAIDER: i32 = 45;
const ORC_MONK: i32 = 47;

pub struct Q00211TrialOfTheChallenger;

impl QuestScript for Q00211TrialOfTheChallenger {
    fn id(&self) -> i32 {
        211
    }
    fn name(&self) -> &'static str {
        "Q00211_TrialOfTheChallenger"
    }
    fn description(&self) -> &'static str {
        "Trial of the Challenger"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00211_TrialOfTheChallenger"
    }
    fn start_npcs(&self) -> &[i32] {
        &[KASH]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[FILAUR, KASH, MARTIEN, RALDO, CHEST_OF_SHYSLASSYS]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[SHYSLASSYS, GORR, BARAHAM, SUCCUBUS_QUEEN]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            LETTER_OF_KASH,
            WATCHER_EYE_1,
            WATCHER_EYE_2,
            SCROLL_OF_SHYSLASSYS,
            BROKEN_KEY,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30644-05.htm" => {
                if ctx.is_created() && ctx.player_level() >= 35 {
                    ctx.start_quest();
                    if give_diamonds_of_level_35(ctx) {
                        htmltext = "30644-05a.htm".into();
                    }
                }
            }
            "30645-02.htm" => {
                if ctx.is_cond(3) && ctx.has_quest_items(&[LETTER_OF_KASH]) {
                    ctx.set_cond(4, true);
                    ctx.take_items(LETTER_OF_KASH, -1);
                }
            }
            "30646-04.htm" | "30646-06.htm" => {
                if ctx.is_cond(7) && ctx.has_quest_items(&[WATCHER_EYE_2]) {
                    ctx.set_cond(8, true);
                    ctx.take_items(WATCHER_EYE_2, -1);
                }
            }
            "30647-04.htm" => {
                if ctx.has_quest_items(&[BROKEN_KEY]) {
                    if ctx.roll(10) < 2 {
                        htmltext = "30647-03.htm".into();
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_JACKPOT);
                        ctx.take_items(BROKEN_KEY, 1);
                        let chance = ctx.roll(100);
                        if chance > 90 {
                            ctx.reward_items(BRIGANDINE_GAUNTLETS_PATTERN, 1);
                            ctx.reward_items(IRON_BOOTS_DESIGN, 1);
                            ctx.reward_items(MANTICOR_SKIN_GAITERS_PATTERN, 1);
                            ctx.reward_items(MITHRIL_SCALE_GAITERS_MATERIAL, 1);
                            ctx.reward_items(RIP_GAUNTLETS_PATTERN, 1);
                        } else if chance > 70 {
                            ctx.reward_items(ELVEN_NECKLACE_BEADS, 1);
                            ctx.reward_items(TOME_OF_BLOOD_PAGE, 1);
                        } else if chance > 40 {
                            ctx.reward_items(WHITE_TUNIC_PATTERN, 1);
                        } else {
                            ctx.reward_items(IRON_BOOTS_DESIGN, 1);
                        }
                    } else {
                        htmltext = "30647-02.htm".into();
                        ctx.take_items(BROKEN_KEY, 1);
                        let amount = ctx.roll_range(1, 1000);
                        ctx.reward_items(ADENA, i64::from(amount));
                    }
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
            state::CREATED => {
                let class = ctx.player_class_id();
                htmltext = if class != WARRIOR
                    && class != ELVEN_KNIGHT
                    && class != PALUS_KNIGHT
                    && class != ORC_RAIDER
                    && class != ORC_MONK
                {
                    "30644-02.htm"
                } else if ctx.player_level() < 35 {
                    "30644-01.htm"
                } else {
                    "30644-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    KASH => {
                        if cond == 1 {
                            htmltext = "30644-06.htm".into();
                        } else if cond == 2 {
                            htmltext = "30644-07.htm".into();
                            ctx.set_cond(3, true);
                            ctx.take_items(SCROLL_OF_SHYSLASSYS, -1);
                            ctx.give_items(LETTER_OF_KASH, 1);
                        } else if cond == 3 {
                            htmltext = "30644-08.htm".into();
                        } else if cond > 3 {
                            htmltext = "30644-09.htm".into();
                        }
                    }
                    CHEST_OF_SHYSLASSYS => {
                        htmltext = "30647-01.htm".into();
                    }
                    MARTIEN => {
                        if cond == 3 {
                            htmltext = "30645-01.htm".into();
                        } else if cond == 4 {
                            htmltext = "30645-03.htm".into();
                        } else if cond == 5 {
                            htmltext = "30645-04.htm".into();
                            ctx.set_cond(6, true);
                            ctx.take_items(WATCHER_EYE_1, -1);
                        } else if cond == 6 {
                            htmltext = "30645-05.htm".into();
                        } else if cond == 7 {
                            htmltext = "30645-07.htm".into();
                        } else if cond > 7 {
                            htmltext = "30645-06.htm".into();
                        }
                    }
                    RALDO => {
                        if cond == 7 {
                            htmltext = "30646-01.htm".into();
                        } else if cond == 8 {
                            htmltext = "30646-06a.htm".into();
                        } else if cond == 10 {
                            htmltext = "30646-07.htm".into();
                            ctx.take_items(BROKEN_KEY, -1);
                            ctx.give_items(MARK_OF_CHALLENGER, 1);
                            ctx.add_exp_and_sp(72394, 11250);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                        }
                    }
                    FILAUR => {
                        if cond == 8 {
                            if ctx.player_level() >= 36 {
                                htmltext = "30535-01.htm".into();
                                ctx.set_cond(9, true);
                            } else {
                                htmltext = "30535-03.htm".into();
                            }
                        } else if cond == 9 {
                            htmltext = "30535-02.htm".into();
                            ctx.add_radar(176560, -184969, -3729);
                        } else if cond == 10 {
                            htmltext = "30535-04.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() || !killer_is_in_range(ctx) {
            return;
        }
        let npc = ctx.npc;
        match ctx.npc_id {
            SHYSLASSYS => {
                if ctx.is_cond(1) {
                    ctx.set_cond(2, true);
                    ctx.give_items(BROKEN_KEY, 1);
                    ctx.give_items(SCROLL_OF_SHYSLASSYS, 1);
                    ctx.add_spawn_at_object(CHEST_OF_SHYSLASSYS, npc, false, 200000);
                }
            }
            GORR => {
                if ctx.is_cond(4) {
                    ctx.give_items(WATCHER_EYE_1, 1);
                    ctx.set_cond(5, true);
                }
            }
            BARAHAM => {
                if ctx.is_cond(6) {
                    ctx.give_items(WATCHER_EYE_2, 1);
                    ctx.set_cond(7, true);
                }
                ctx.add_spawn_at_object(RALDO, npc, false, 100000);
            }
            SUCCUBUS_QUEEN => {
                if ctx.is_cond(9) {
                    ctx.set_cond(10, true);
                }
                ctx.add_spawn_at_object(RALDO, npc, false, 100000);
            }
            _ => {}
        }
    }
}
