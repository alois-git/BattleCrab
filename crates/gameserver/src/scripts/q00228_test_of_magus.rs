//! Quest 228: Test of Magus.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_39, killer_is_in_range};

// NPCs
const PARINA: i32 = 30391;
const EARTH_SNAKE: i32 = 30409;
const FLAME_SALAMANDER: i32 = 30411;
const WIND_SYLPH: i32 = 30412;
const WATER_UNDINE: i32 = 30413;
const CASIAN: i32 = 30612;
const RUKAL: i32 = 30629;
// Monsters
const HARPY: i32 = 20145;
const MARSH_STAKATO: i32 = 20157;
const WYRM: i32 = 20176;
const MARSH_STAKATO_WORKER: i32 = 20230;
const TOAD_LORD: i32 = 20231;
const MARSH_STAKATO_SOLDIER: i32 = 20232;
const MARSH_STAKATO_DRONE: i32 = 20234;
const WINDSUS: i32 = 20553;
const ENCHANTED_MONSTEREYE: i32 = 20564;
const ENCHANTED_STONE_GOLEM: i32 = 20565;
const ENCHANTED_IRON_GOLEM: i32 = 20566;
const SINGING_FLOWER_PHANTASM: i32 = 27095;
const SINGING_FLOWER_NIGHTMARE: i32 = 27096;
const SINGING_FLOWER_DARKLING: i32 = 27097;
const GHOST_FIRE: i32 = 27098;
// Items
const RUKAL_LETTER: i32 = 2841;
const PARINA_LETTER: i32 = 2842;
const LILAC_CHARM: i32 = 2843;
const GOLDEN_SEED_1: i32 = 2844;
const GOLDEN_SEED_2: i32 = 2845;
const GOLDEN_SEED_3: i32 = 2846;
const SCORE_OF_ELEMENTS: i32 = 2847;
const DAZZLING_DROP: i32 = 2848;
const FLAME_CRYSTAL: i32 = 2849;
const HARPY_FEATHER: i32 = 2850;
const WYRM_WINGBONE: i32 = 2851;
const WINDSUS_MANE: i32 = 2852;
const EN_MONSTEREYE_SHELL: i32 = 2853;
const EN_STONEGOLEM_POWDER: i32 = 2854;
const EN_IRONGOLEM_SCRAP: i32 = 2855;
const TONE_OF_WATER: i32 = 2856;
const TONE_OF_FIRE: i32 = 2857;
const TONE_OF_WIND: i32 = 2858;
const TONE_OF_EARTH: i32 = 2859;
const SALAMANDER_CHARM: i32 = 2860;
const SYLPH_CHARM: i32 = 2861;
const UNDINE_CHARM: i32 = 2862;
const SERPENT_CHARM: i32 = 2863;
// Rewards
const MARK_OF_MAGUS: i32 = 2840;
// PlayerClass ordinals
const WIZARD: i32 = 11;
const ELVEN_WIZARD: i32 = 26;
const DARK_WIZARD: i32 = 39;

pub struct Q00228TestOfMagus;

/// Called when a tone is handed over. With the other three, the quest goes to condition 6.
fn tone(ctx: &mut QuestCtx, item: i32, others: [i32; 3]) {
    ctx.give_items(item, 1);
    if ctx.has_quest_items(&others) {
        ctx.set_cond(6, true);
    } else {
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

/// A golden seed (cond 3) with the flower's last words.
fn seed(ctx: &mut QuestCtx, item: i32, others: [i32; 2], say: &str) {
    if !ctx.has_quest_items(&[item]) {
        ctx.npc_say_text(say);
        ctx.give_items(item, 1);
        if ctx.has_quest_items(&others) {
            ctx.set_cond(4, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

/// At condition 5, gives a player with the `charm` one element, up to `cap`. The chance is
/// out of 10.
fn element(ctx: &mut QuestCtx, charm: i32, chance: i32, item: i32, cap: i64) {
    if ctx.has_quest_items(&[charm])
        && (chance >= 10 || ctx.roll(10) < chance)
        && ctx.quest_items_count(item) < cap
    {
        ctx.give_items(item, 1);
        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    }
}

impl QuestScript for Q00228TestOfMagus {
    fn id(&self) -> i32 {
        228
    }
    fn name(&self) -> &'static str {
        "Q00228_TestOfMagus"
    }
    fn description(&self) -> &'static str {
        "Test of Magus"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00228_TestOfMagus"
    }
    fn start_npcs(&self) -> &[i32] {
        &[RUKAL]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[
            PARINA,
            EARTH_SNAKE,
            FLAME_SALAMANDER,
            WIND_SYLPH,
            WATER_UNDINE,
            CASIAN,
            RUKAL,
        ]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            HARPY,
            MARSH_STAKATO,
            WYRM,
            MARSH_STAKATO_WORKER,
            TOAD_LORD,
            MARSH_STAKATO_SOLDIER,
            MARSH_STAKATO_DRONE,
            WINDSUS,
            ENCHANTED_MONSTEREYE,
            ENCHANTED_STONE_GOLEM,
            ENCHANTED_IRON_GOLEM,
            SINGING_FLOWER_PHANTASM,
            SINGING_FLOWER_NIGHTMARE,
            SINGING_FLOWER_DARKLING,
            GHOST_FIRE,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            RUKAL_LETTER,
            PARINA_LETTER,
            LILAC_CHARM,
            GOLDEN_SEED_1,
            GOLDEN_SEED_2,
            GOLDEN_SEED_3,
            SCORE_OF_ELEMENTS,
            DAZZLING_DROP,
            FLAME_CRYSTAL,
            HARPY_FEATHER,
            WYRM_WINGBONE,
            WINDSUS_MANE,
            EN_MONSTEREYE_SHELL,
            EN_STONEGOLEM_POWDER,
            EN_IRONGOLEM_SCRAP,
            TONE_OF_WATER,
            TONE_OF_FIRE,
            TONE_OF_WIND,
            TONE_OF_EARTH,
            SALAMANDER_CHARM,
            SYLPH_CHARM,
            UNDINE_CHARM,
            SERPENT_CHARM,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30629-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= 39 {
                    ctx.start_quest();
                    if give_diamonds_of_level_39(ctx) {
                        htmltext = "30629-04a.htm".into();
                    }
                    ctx.give_items(RUKAL_LETTER, 1);
                }
            }
            "30629-10.htm" => {
                if ctx.is_cond(4)
                    && ctx.has_quest_items(&[
                        GOLDEN_SEED_1,
                        GOLDEN_SEED_2,
                        GOLDEN_SEED_3,
                        LILAC_CHARM,
                    ])
                {
                    ctx.set_cond(5, true);
                    ctx.take_items(GOLDEN_SEED_1, -1);
                    ctx.take_items(GOLDEN_SEED_2, -1);
                    ctx.take_items(GOLDEN_SEED_3, -1);
                    ctx.take_items(LILAC_CHARM, -1);
                    ctx.give_items(SCORE_OF_ELEMENTS, 1);
                }
            }
            "30391-02.htm" => {
                if ctx.is_cond(1) && ctx.has_quest_items(&[RUKAL_LETTER]) {
                    ctx.set_cond(2, true);
                    ctx.take_items(RUKAL_LETTER, -1);
                    ctx.give_items(PARINA_LETTER, 1);
                }
            }
            "30612-02.htm" => {
                if ctx.is_cond(2) && ctx.has_quest_items(&[PARINA_LETTER]) {
                    ctx.set_cond(3, true);
                    ctx.take_items(PARINA_LETTER, -1);
                    ctx.give_items(LILAC_CHARM, 1);
                }
            }
            "30412-02.htm" => {
                if ctx.is_started() && !ctx.has_quest_items(&[SYLPH_CHARM]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(SYLPH_CHARM, 1);
                }
            }
            "30409-03.htm" => {
                if ctx.is_started() && !ctx.has_quest_items(&[SERPENT_CHARM]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(SERPENT_CHARM, 1);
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
                let class_id = ctx.player_class_id();
                htmltext =
                    if class_id != WIZARD && class_id != ELVEN_WIZARD && class_id != DARK_WIZARD {
                        "30629-01.htm"
                    } else if ctx.player_level() < 39 {
                        "30629-02.htm"
                    } else {
                        "30629-03.htm"
                    }
                    .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    RUKAL => {
                        if cond == 1 {
                            htmltext = "30629-05.htm".into();
                        } else if cond == 2 {
                            htmltext = "30629-06.htm".into();
                        } else if cond == 3 {
                            htmltext = "30629-07.htm".into();
                        } else if cond == 4 {
                            htmltext = "30629-08.htm".into();
                        } else if cond == 5 {
                            htmltext = "30629-11.htm".into();
                        } else if cond == 6 {
                            htmltext = "30629-12.htm".into();
                            ctx.take_items(SCORE_OF_ELEMENTS, -1);
                            ctx.take_items(TONE_OF_EARTH, -1);
                            ctx.take_items(TONE_OF_FIRE, -1);
                            ctx.take_items(TONE_OF_WATER, -1);
                            ctx.take_items(TONE_OF_WIND, -1);
                            ctx.give_items(MARK_OF_MAGUS, 1);
                            ctx.add_exp_and_sp(139039, 40000);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                        }
                    }
                    PARINA => {
                        if cond == 1 {
                            htmltext = "30391-01.htm".into();
                        } else if cond == 2 {
                            htmltext = "30391-03.htm".into();
                        } else if cond == 3 || cond == 4 {
                            htmltext = "30391-04.htm".into();
                        } else if cond > 4 {
                            htmltext = "30391-05.htm".into();
                        }
                    }
                    CASIAN => {
                        if cond == 2 {
                            htmltext = "30612-01.htm".into();
                        } else if cond == 3 {
                            htmltext = "30612-03.htm".into();
                        } else if cond == 4 {
                            htmltext = "30612-04.htm".into();
                        } else if cond > 4 {
                            htmltext = "30612-05.htm".into();
                        }
                    }
                    WATER_UNDINE => {
                        if cond == 5 {
                            if ctx.has_quest_items(&[UNDINE_CHARM]) {
                                if ctx.quest_items_count(DAZZLING_DROP) < 20 {
                                    htmltext = "30413-02.htm".into();
                                } else {
                                    htmltext = "30413-03.htm".into();
                                    ctx.take_items(DAZZLING_DROP, 20);
                                    ctx.take_items(UNDINE_CHARM, -1);
                                    tone(
                                        ctx,
                                        TONE_OF_WATER,
                                        [TONE_OF_FIRE, TONE_OF_WIND, TONE_OF_EARTH],
                                    );
                                }
                            } else if !ctx.has_quest_items(&[TONE_OF_WATER]) {
                                htmltext = "30413-01.htm".into();
                                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                ctx.give_items(UNDINE_CHARM, 1);
                            } else {
                                htmltext = "30413-04.htm".into();
                            }
                        } else if cond == 6 {
                            htmltext = "30413-04.htm".into();
                        }
                    }
                    FLAME_SALAMANDER => {
                        if cond == 5 {
                            if ctx.has_quest_items(&[SALAMANDER_CHARM]) {
                                if ctx.quest_items_count(FLAME_CRYSTAL) < 5 {
                                    htmltext = "30411-02.htm".into();
                                } else {
                                    htmltext = "30411-03.htm".into();
                                    ctx.take_items(FLAME_CRYSTAL, 5);
                                    ctx.take_items(SALAMANDER_CHARM, -1);
                                    tone(
                                        ctx,
                                        TONE_OF_FIRE,
                                        [TONE_OF_WATER, TONE_OF_WIND, TONE_OF_EARTH],
                                    );
                                }
                            } else if !ctx.has_quest_items(&[TONE_OF_FIRE]) {
                                htmltext = "30411-01.htm".into();
                                ctx.give_items(SALAMANDER_CHARM, 1);
                            } else {
                                htmltext = "30411-04.htm".into();
                            }
                        } else if cond == 6 {
                            htmltext = "30411-04.htm".into();
                        }
                    }
                    WIND_SYLPH => {
                        if cond == 5 {
                            if ctx.has_quest_items(&[SYLPH_CHARM]) {
                                if ctx.quest_items_count_sum(&[
                                    HARPY_FEATHER,
                                    WYRM_WINGBONE,
                                    WINDSUS_MANE,
                                ]) < 40
                                {
                                    htmltext = "30412-03.htm".into();
                                } else {
                                    htmltext = "30412-04.htm".into();
                                    ctx.take_items(HARPY_FEATHER, 20);
                                    ctx.take_items(SYLPH_CHARM, -1);
                                    ctx.take_items(WINDSUS_MANE, 10);
                                    ctx.take_items(WYRM_WINGBONE, 10);
                                    tone(
                                        ctx,
                                        TONE_OF_WIND,
                                        [TONE_OF_WATER, TONE_OF_FIRE, TONE_OF_EARTH],
                                    );
                                }
                            } else if !ctx.has_quest_items(&[TONE_OF_WIND]) {
                                htmltext = "30412-01.htm".into();
                            } else {
                                htmltext = "30412-05.htm".into();
                            }
                        } else if cond == 6 {
                            htmltext = "30412-05.htm".into();
                        }
                    }
                    EARTH_SNAKE => {
                        if cond == 5 {
                            if ctx.has_quest_items(&[SERPENT_CHARM]) {
                                if ctx.quest_items_count_sum(&[
                                    EN_MONSTEREYE_SHELL,
                                    EN_STONEGOLEM_POWDER,
                                    EN_IRONGOLEM_SCRAP,
                                ]) < 30
                                {
                                    htmltext = "30409-04.htm".into();
                                } else {
                                    htmltext = "30409-05.htm".into();
                                    ctx.take_items(EN_IRONGOLEM_SCRAP, 10);
                                    ctx.take_items(EN_MONSTEREYE_SHELL, 10);
                                    ctx.take_items(EN_STONEGOLEM_POWDER, 10);
                                    ctx.take_items(SERPENT_CHARM, -1);
                                    tone(
                                        ctx,
                                        TONE_OF_EARTH,
                                        [TONE_OF_WATER, TONE_OF_FIRE, TONE_OF_WIND],
                                    );
                                }
                            } else if !ctx.has_quest_items(&[TONE_OF_EARTH]) {
                                htmltext = "30409-01.htm".into();
                            } else {
                                htmltext = "30409-06.htm".into();
                            }
                        } else if cond == 6 {
                            htmltext = "30409-06.htm".into();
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
        let cond = ctx.cond();
        if cond == 3 {
            match ctx.npc_id {
                SINGING_FLOWER_PHANTASM => seed(
                    ctx,
                    GOLDEN_SEED_1,
                    [GOLDEN_SEED_2, GOLDEN_SEED_3],
                    "I am a tree of nothing... a tree... that knows where to return...",
                ),
                SINGING_FLOWER_NIGHTMARE => seed(
                    ctx,
                    GOLDEN_SEED_2,
                    [GOLDEN_SEED_1, GOLDEN_SEED_3],
                    "I am a creature that shows the truth of the place deep in my heart...",
                ),
                SINGING_FLOWER_DARKLING => seed(
                    ctx,
                    GOLDEN_SEED_3,
                    [GOLDEN_SEED_1, GOLDEN_SEED_2],
                    "I am a mirror of darkness... a virtual image of darkness...",
                ),
                _ => {}
            }
        } else if cond == 5 {
            match ctx.npc_id {
                GHOST_FIRE => element(ctx, SALAMANDER_CHARM, 5, FLAME_CRYSTAL, 5),
                TOAD_LORD | MARSH_STAKATO | MARSH_STAKATO_WORKER => {
                    element(ctx, UNDINE_CHARM, 3, DAZZLING_DROP, 20)
                }
                MARSH_STAKATO_SOLDIER => element(ctx, UNDINE_CHARM, 4, DAZZLING_DROP, 20),
                MARSH_STAKATO_DRONE => element(ctx, UNDINE_CHARM, 5, DAZZLING_DROP, 20),
                HARPY => element(ctx, SYLPH_CHARM, 10, HARPY_FEATHER, 20),
                WYRM => element(ctx, SYLPH_CHARM, 5, WYRM_WINGBONE, 10),
                WINDSUS => element(ctx, SYLPH_CHARM, 5, WINDSUS_MANE, 10),
                ENCHANTED_MONSTEREYE => element(ctx, SERPENT_CHARM, 10, EN_MONSTEREYE_SHELL, 10),
                ENCHANTED_STONE_GOLEM => element(ctx, SERPENT_CHARM, 10, EN_STONEGOLEM_POWDER, 10),
                ENCHANTED_IRON_GOLEM => element(ctx, SERPENT_CHARM, 10, EN_IRONGOLEM_SCRAP, 10),
                _ => {}
            }
        }
    }
}
