//! Jumble, Tumble, Diamond Fuss (108) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00108_JumbleTumbleDiamondFuss/Q00108_JumbleTumbleDiamondFuss.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const GOUPH: i32 = 30523;
const REEP: i32 = 30516;
const MURDOC: i32 = 30521;
const AIRY: i32 = 30522;
const BRUNON: i32 = 30526;
const MARON: i32 = 30529;
const TOROCCO: i32 = 30555;
// Monsters
const GOBLIN_BRIGAND_LEADER: i32 = 20323;
const GOBLIN_BRIGAND_LIEUTENANT: i32 = 20324;
const BLADE_BAT: i32 = 20480;
// Items
const GOUPH_CONTRACT: i32 = 1559;
const REEP_CONTRACT: i32 = 1560;
const ELVEN_WINE: i32 = 1561;
const BRUNON_DICE: i32 = 1562;
const BRUNON_CONTRACT: i32 = 1563;
const AQUAMARINE: i32 = 1564;
const CHRYSOBERYL: i32 = 1565;
const GEM_BOX: i32 = 1566;
const COAL_PIECE: i32 = 1567;
const BRUNON_LETTER: i32 = 1568;
const BERRY_TART: i32 = 1569;
const BAT_DIAGRAM: i32 = 1570;
const STAR_DIAMOND: i32 = 1571;
// Rewards
const SILVERSMITH_HAMMER: i32 = 1511;
const SPIRITSHOT_FOR_BEGINNERS: i32 = 5790;
const SOULSHOT_FOR_BEGINNERS: i32 = 5789;
const ECHO_BATTLE: i32 = 4412;
const ECHO_LOVE: i32 = 4413;
const ECHO_SOLITUDE: i32 = 4414;
const ECHO_FEAST: i32 = 4415;
const ECHO_CELEBRATION: i32 = 4416;
const LESSER_HEALING_POTION: i32 = 1060;
// Misc
const MAX_GEM_COUNT: i64 = 10;

/// `GOBLIN_DROP_CHANCES`.
fn goblin_drop_chance(npc_id: i32) -> f64 {
    match npc_id {
        GOBLIN_BRIGAND_LEADER => 0.8,
        GOBLIN_BRIGAND_LIEUTENANT => 0.6,
        _ => 0.0,
    }
}

/// `PlayerVariables.NEWBIE_SHOTS_RECEIVED`.
const NEWBIE_SHOTS_RECEIVED: &str = "NEWBIE_SHOTS_RECEIVED";
/// `Race.DWARF`.
const DWARF: i32 = 4;

pub struct Q00108JumbleTumbleDiamondFuss;

impl QuestScript for Q00108JumbleTumbleDiamondFuss {
    fn id(&self) -> i32 {
        108
    }

    fn name(&self) -> &'static str {
        "Q00108_JumbleTumbleDiamondFuss"
    }

    fn description(&self) -> &'static str {
        "Jumble, Tumble, Diamond Fuss"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00108_JumbleTumbleDiamondFuss"
    }

    fn start_npcs(&self) -> &[i32] {
        &[GOUPH]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[GOUPH, REEP, MURDOC, AIRY, BRUNON, MARON, TOROCCO]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[GOBLIN_BRIGAND_LEADER, GOBLIN_BRIGAND_LIEUTENANT, BLADE_BAT]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            GOUPH_CONTRACT,
            REEP_CONTRACT,
            ELVEN_WINE,
            BRUNON_DICE,
            BRUNON_CONTRACT,
            AQUAMARINE,
            CHRYSOBERYL,
            GEM_BOX,
            COAL_PIECE,
            BRUNON_LETTER,
            BERRY_TART,
            BAT_DIAGRAM,
            STAR_DIAMOND,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30523-03.htm" => {
                if ctx.is_created() && ctx.player_race() == DWARF && ctx.player_level() >= 10 {
                    ctx.start_quest();
                    ctx.give_items(GOUPH_CONTRACT, 1);
                }
            }
            "30555-02.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[REEP_CONTRACT]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(REEP_CONTRACT, -1);
                    ctx.give_items(ELVEN_WINE, 1);
                }
            }
            "30526-02.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[BRUNON_DICE]) {
                    ctx.set_cond(5, true);
                    ctx.take_items(BRUNON_DICE, -1);
                    ctx.give_items(BRUNON_CONTRACT, 1);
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
                htmltext = if ctx.player_race() != DWARF {
                    "30523-00.htm"
                } else if ctx.player_level() < 10 {
                    "30523-01.htm"
                } else {
                    "30523-02.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    GOUPH => {
                        if cond == 1 {
                            htmltext = "30523-04.htm".into();
                        } else if cond > 1 && cond < 7 {
                            htmltext = "30523-05.htm".into();
                        } else if cond == 7 {
                            htmltext = "30523-06.htm".into();
                            ctx.set_cond(8, true);
                            ctx.take_items(GEM_BOX, -1);
                            ctx.give_items(COAL_PIECE, 1);
                        } else if cond > 7 && cond < 12 {
                            htmltext = "30523-07.htm".into();
                        } else if cond == 12 {
                            htmltext = "30523-08.htm".into();
                            ctx.take_items(STAR_DIAMOND, -1);
                            ctx.give_items(SILVERSMITH_HAMMER, 1);
                            ctx.give_items(LESSER_HEALING_POTION, 100);

                            // Give newbie reward if player is eligible
                            if ctx.is_newbie() {
                                let mut new_player_rewards_received =
                                    ctx.player_var_int(NEWBIE_SHOTS_RECEIVED, 0);
                                if new_player_rewards_received < 2 {
                                    ctx.tutorial_show_question_mark(26);
                                    if ctx.is_mage_class() {
                                        ctx.play_tutorial_voice("tutorial_voice_027");
                                        ctx.give_items(SPIRITSHOT_FOR_BEGINNERS, 3000);
                                        new_player_rewards_received += 1;
                                        ctx.set_player_var_int(
                                            NEWBIE_SHOTS_RECEIVED,
                                            new_player_rewards_received,
                                        );
                                    } else {
                                        ctx.play_tutorial_voice("tutorial_voice_026");
                                        ctx.give_items(SOULSHOT_FOR_BEGINNERS, 7000);
                                        new_player_rewards_received += 1;
                                        ctx.set_player_var_int(
                                            NEWBIE_SHOTS_RECEIVED,
                                            new_player_rewards_received,
                                        );
                                    }
                                }
                            }

                            ctx.give_items(ECHO_BATTLE, 10);
                            ctx.give_items(ECHO_LOVE, 10);
                            ctx.give_items(ECHO_SOLITUDE, 10);
                            ctx.give_items(ECHO_FEAST, 10);
                            ctx.give_items(ECHO_CELEBRATION, 10);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                        }
                    }
                    REEP => {
                        if cond == 1 {
                            htmltext = "30516-01.htm".into();
                            ctx.set_cond(2, true);
                            ctx.take_items(GOUPH_CONTRACT, -1);
                            ctx.give_items(REEP_CONTRACT, 1);
                        } else if cond > 1 {
                            htmltext = "30516-02.htm".into();
                        }
                    }
                    TOROCCO => {
                        if cond == 2 {
                            htmltext = "30555-01.htm".into();
                        } else if cond == 3 {
                            htmltext = "30555-03.htm".into();
                        } else if cond == 7 {
                            htmltext = "30555-04.htm".into();
                        } else if cond > 7 {
                            htmltext = "30555-05.htm".into();
                        }
                    }
                    MARON => {
                        if cond == 3 {
                            htmltext = "30529-01.htm".into();
                            ctx.set_cond(4, true);
                            ctx.take_items(ELVEN_WINE, -1);
                            ctx.give_items(BRUNON_DICE, 1);
                        } else if cond == 4 {
                            htmltext = "30529-02.htm".into();
                        } else if cond > 4 {
                            htmltext = "30529-03.htm".into();
                        }
                    }
                    BRUNON => {
                        if cond == 4 {
                            htmltext = "30526-01.htm".into();
                        } else if cond == 5 {
                            htmltext = "30526-03.htm".into();
                        } else if cond == 6 {
                            htmltext = "30526-04.htm".into();
                            ctx.set_cond(7, true);
                            ctx.take_items(BRUNON_CONTRACT, -1);
                            ctx.take_items(AQUAMARINE, -1);
                            ctx.take_items(CHRYSOBERYL, -1);
                            ctx.give_items(GEM_BOX, 1);
                        } else if cond == 7 {
                            htmltext = "30526-05.htm".into();
                        } else if cond == 8 {
                            htmltext = "30526-06.htm".into();
                            ctx.set_cond(9, true);
                            ctx.take_items(COAL_PIECE, -1);
                            ctx.give_items(BRUNON_LETTER, 1);
                        } else if cond == 9 {
                            htmltext = "30526-07.htm".into();
                        } else if cond > 9 {
                            htmltext = "30526-08.htm".into();
                        }
                    }
                    MURDOC => {
                        if cond == 9 {
                            htmltext = "30521-01.htm".into();
                            ctx.set_cond(10, true);
                            ctx.take_items(BRUNON_LETTER, -1);
                            ctx.give_items(BERRY_TART, 1);
                        } else if cond == 10 {
                            htmltext = "30521-02.htm".into();
                        } else if cond > 10 {
                            htmltext = "30521-03.htm".into();
                        }
                    }
                    AIRY => {
                        if cond == 10 {
                            htmltext = "30522-01.htm".into();
                            ctx.set_cond(11, true);
                            ctx.take_items(BERRY_TART, -1);
                            ctx.give_items(BAT_DIAGRAM, 1);
                        } else if cond == 11 {
                            htmltext = if ctx.roll_bool() {
                                "30522-02.htm"
                            } else {
                                "30522-04.htm"
                            }
                            .into();
                        } else if cond == 12 {
                            htmltext = "30522-03.htm".into();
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
        let killer = ctx.player;
        if !(ctx.has_qs() && ctx.in_party_range(killer, true)) {
            return;
        }

        match ctx.npc_id {
            GOBLIN_BRIGAND_LEADER | GOBLIN_BRIGAND_LIEUTENANT => {
                if ctx.is_cond(5) && ctx.has_quest_items(&[BRUNON_CONTRACT]) {
                    let drop_chance = goblin_drop_chance(ctx.npc_id);
                    let mut play_sound = false;
                    if ctx.give_item_randomly(AQUAMARINE, 1, MAX_GEM_COUNT, drop_chance, false) {
                        if ctx.quest_items_count(CHRYSOBERYL) >= MAX_GEM_COUNT {
                            ctx.set_cond(6, true);
                            return;
                        }
                        play_sound = true;
                    }
                    if ctx.give_item_randomly(CHRYSOBERYL, 1, MAX_GEM_COUNT, drop_chance, false) {
                        if ctx.quest_items_count(AQUAMARINE) >= MAX_GEM_COUNT {
                            ctx.set_cond(6, true);
                            return;
                        }
                        play_sound = true;
                    }
                    if play_sound {
                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    }
                }
            }
            BLADE_BAT => {
                if ctx.is_cond(11)
                    && ctx.has_quest_items(&[BAT_DIAGRAM])
                    && ctx.give_item_randomly(STAR_DIAMOND, 1, 1, 0.2, true)
                {
                    ctx.take_items(BAT_DIAGRAM, -1);
                    ctx.set_cond(12, false);
                }
            }
            _ => {}
        }
    }
}
