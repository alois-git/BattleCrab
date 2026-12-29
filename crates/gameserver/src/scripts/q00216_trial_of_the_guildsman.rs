//! Quest 216: Trial of the Guildsman.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_35, killer_is_in_range};

// NPCs
const VALKON: i32 = 30103;
const NORMAN: i32 = 30210;
const ALTRAN: i32 = 30283;
const PINTER: i32 = 30298;
const DUNING: i32 = 30688;
// Monsters
const ANT: i32 = 20079;
const ANT_CAPTAIN: i32 = 20080;
const ANT_OVERSEER: i32 = 20081;
const GRANITE_GOLEM: i32 = 20083;
const MANDRAGORA_SPROUT_1: i32 = 20154;
const MANDRAGORA_SAPLING: i32 = 20155;
const MANDRAGORA_BLOSSOM: i32 = 20156;
const SILENOS: i32 = 20168;
const STRAIN: i32 = 20200;
const GHOUL: i32 = 20201;
const DEAD_SEEKER: i32 = 20202;
const MANDRAGORA_SPROUT_2: i32 = 20223;
const BREKA_ORC: i32 = 20267;
const BREKA_ORC_ARCHER: i32 = 20268;
const BREKA_ORC_SHAMAN: i32 = 20269;
const BREKA_ORC_OVERLORD: i32 = 20270;
const BREKA_ORC_WARRIOR: i32 = 20271;
// Items
const RECIPE_JOURNEYMAN_RING: i32 = 3024;
const RECIPE_AMBER_BEAD: i32 = 3025;
const VALKON_RECOMMENDATION: i32 = 3120;
const MANDRAGORA_BERRY: i32 = 3121;
const ALTRAN_INSTRUCTIONS: i32 = 3122;
const ALTRAN_RECOMMENDATION_1: i32 = 3123;
const ALTRAN_RECOMMENDATION_2: i32 = 3124;
const NORMAN_INSTRUCTIONS: i32 = 3125;
const NORMAN_RECEIPT: i32 = 3126;
const DUNING_INSTRUCTIONS: i32 = 3127;
const DUNING_KEY: i32 = 3128;
const NORMAN_LIST: i32 = 3129;
const GRAY_BONE_POWDER: i32 = 3130;
const GRANITE_WHETSTONE: i32 = 3131;
const RED_PIGMENT: i32 = 3132;
const BRAIDED_YARN: i32 = 3133;
const JOURNEYMAN_GEM: i32 = 3134;
const PINTER_INSTRUCTIONS: i32 = 3135;
const AMBER_BEAD: i32 = 3136;
const AMBER_LUMP: i32 = 3137;
const JOURNEYMAN_DECO_BEADS: i32 = 3138;
const JOURNEYMAN_RING: i32 = 3139;
// Rewards
const MARK_OF_GUILDSMAN: i32 = 3119;
// `PlayerClass` ordinals.
const SCAVENGER: i32 = 54;
const ARTISAN: i32 = 56;

pub struct Q00216TrialOfTheGuildsman;

const NORMAN_MATERIALS_NEEDED: i64 = 70;
const NORMAN_MATERIALS_PER_KILL: i64 = 2;

fn give_norman_material(ctx: &mut QuestCtx, item: i32) {
    let missing = NORMAN_MATERIALS_NEEDED - ctx.quest_items_count(item);
    if !ctx.has_quest_items(&[NORMAN_LIST]) || missing <= 0 {
        return;
    }
    ctx.give_items(item, missing.min(NORMAN_MATERIALS_PER_KILL));
    ctx.play_sound(if missing <= NORMAN_MATERIALS_PER_KILL {
        QuestSound::ITEMSOUND_QUEST_MIDDLE
    } else {
        QuestSound::ITEMSOUND_QUEST_ITEMGET
    });
}

impl QuestScript for Q00216TrialOfTheGuildsman {
    fn id(&self) -> i32 {
        216
    }
    fn name(&self) -> &'static str {
        "Q00216_TrialOfTheGuildsman"
    }
    fn description(&self) -> &'static str {
        "Trial of the Guildsman"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00216_TrialOfTheGuildsman"
    }
    fn start_npcs(&self) -> &[i32] {
        &[VALKON]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[VALKON, NORMAN, ALTRAN, PINTER, DUNING]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            ANT,
            ANT_CAPTAIN,
            ANT_OVERSEER,
            GRANITE_GOLEM,
            MANDRAGORA_SPROUT_1,
            MANDRAGORA_SPROUT_2,
            MANDRAGORA_SAPLING,
            MANDRAGORA_BLOSSOM,
            SILENOS,
            STRAIN,
            GHOUL,
            DEAD_SEEKER,
            BREKA_ORC,
            BREKA_ORC_ARCHER,
            BREKA_ORC_SHAMAN,
            BREKA_ORC_OVERLORD,
            BREKA_ORC_WARRIOR,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            RECIPE_JOURNEYMAN_RING,
            RECIPE_AMBER_BEAD,
            VALKON_RECOMMENDATION,
            MANDRAGORA_BERRY,
            ALTRAN_INSTRUCTIONS,
            ALTRAN_RECOMMENDATION_1,
            ALTRAN_RECOMMENDATION_2,
            NORMAN_INSTRUCTIONS,
            NORMAN_RECEIPT,
            DUNING_INSTRUCTIONS,
            DUNING_KEY,
            NORMAN_LIST,
            GRAY_BONE_POWDER,
            GRANITE_WHETSTONE,
            RED_PIGMENT,
            BRAIDED_YARN,
            JOURNEYMAN_GEM,
            PINTER_INSTRUCTIONS,
            AMBER_BEAD,
            AMBER_LUMP,
            JOURNEYMAN_DECO_BEADS,
            JOURNEYMAN_RING,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30103-06.htm" => {
                if ctx.is_created() && ctx.player_level() >= 35 {
                    if ctx.quest_items_count(57) >= 2000 {
                        ctx.start_quest();
                        if give_diamonds_of_level_35(ctx) {
                            htmltext = "30103-06d.htm".into();
                        }
                        ctx.take_items(57, 2000);
                        ctx.give_items(VALKON_RECOMMENDATION, 1);
                    } else {
                        htmltext = "30103-05a.htm".into();
                    }
                }
            }
            "30103-06c.htm" | "30103-07c.htm" => {
                if ctx.is_started() && ctx.cond() < 3 {
                    ctx.set_cond(3, true);
                }
            }
            "30103-09a.htm" | "30103-09b.htm" => {
                if ctx.is_cond(6)
                    && ctx.quest_items_count(JOURNEYMAN_RING) >= 7
                    && ctx.has_quest_items(&[ALTRAN_INSTRUCTIONS])
                {
                    ctx.take_items(ALTRAN_INSTRUCTIONS, -1);
                    ctx.take_items(JOURNEYMAN_RING, -1);
                    ctx.give_items(MARK_OF_GUILDSMAN, 1);
                    ctx.add_exp_and_sp(80993, 12250);
                    let player = ctx.player;
                    ctx.broadcast_social_action(player, 3);
                    ctx.exit_quest(false, true);
                }
            }
            "30210-04.htm" => {
                if ctx.is_cond(5) && ctx.has_quest_items(&[ALTRAN_RECOMMENDATION_1]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.take_items(ALTRAN_RECOMMENDATION_1, -1);
                    ctx.give_items(NORMAN_INSTRUCTIONS, 1);
                    ctx.give_items(NORMAN_RECEIPT, 1);
                }
            }
            "30210-10.htm" => {
                if ctx.is_cond(5)
                    && ctx.has_quest_items(&[NORMAN_INSTRUCTIONS])
                    && !ctx.has_at_least_one_quest_item(&[
                        NORMAN_LIST,
                        NORMAN_RECEIPT,
                        DUNING_INSTRUCTIONS,
                    ])
                {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.take_items(DUNING_KEY, -1);
                    ctx.give_items(NORMAN_LIST, 1);
                }
            }
            "30283-03.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[MANDRAGORA_BERRY, VALKON_RECOMMENDATION])
                {
                    ctx.set_cond(5, true);
                    ctx.take_items(MANDRAGORA_BERRY, -1);
                    ctx.take_items(VALKON_RECOMMENDATION, -1);
                    ctx.give_items(ALTRAN_INSTRUCTIONS, 1);
                    ctx.give_items(ALTRAN_RECOMMENDATION_1, 1);
                    ctx.give_items(ALTRAN_RECOMMENDATION_2, 1);
                    ctx.give_items(RECIPE_JOURNEYMAN_RING, 1);
                }
            }
            "30298-04.htm" => {
                if ctx.is_cond(5) && ctx.has_quest_items(&[ALTRAN_RECOMMENDATION_2]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.take_items(ALTRAN_RECOMMENDATION_2, -1);
                    ctx.give_items(PINTER_INSTRUCTIONS, 1);
                    // Artisan receives a recipe to craft Amber Beads, while spoiler case is handled in onKill section.
                    if ctx.player_class_id() == ARTISAN {
                        htmltext = "30298-05.htm".into();
                        ctx.give_items(RECIPE_AMBER_BEAD, 1);
                    }
                }
            }
            "30688-02.htm" => {
                if ctx.is_cond(5) && ctx.has_quest_items(&[NORMAN_RECEIPT]) {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.take_items(NORMAN_RECEIPT, -1);
                    ctx.give_items(DUNING_INSTRUCTIONS, 1);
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
                htmltext = if class != SCAVENGER && class != ARTISAN {
                    "30103-01.htm"
                } else if ctx.player_level() < 35 {
                    "30103-02.htm"
                } else {
                    "30103-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    VALKON => {
                        if cond == 1 {
                            htmltext = "30103-06c.htm".into();
                        } else if cond < 5 {
                            htmltext = "30103-07.htm".into();
                        } else if cond == 5 {
                            htmltext = "30103-08.htm".into();
                        } else if cond == 6 {
                            htmltext = if ctx.quest_items_count(JOURNEYMAN_RING) >= 7 {
                                "30103-09.htm"
                            } else {
                                "30103-08.htm"
                            }
                            .into();
                        }
                    }
                    ALTRAN => {
                        if cond < 4 {
                            htmltext = "30283-01.htm".into();
                            if cond == 1 {
                                ctx.set_cond(2, true);
                            }
                        } else if cond == 4 {
                            htmltext = "30283-02.htm".into();
                        } else if cond > 4 {
                            htmltext = "30283-04.htm".into();
                        }
                    }
                    NORMAN => {
                        if cond == 5 {
                            if ctx.has_quest_items(&[ALTRAN_RECOMMENDATION_1]) {
                                htmltext = "30210-01.htm".into();
                            } else if ctx.has_quest_items(&[NORMAN_RECEIPT]) {
                                htmltext = "30210-05.htm".into();
                            } else if ctx.has_quest_items(&[DUNING_INSTRUCTIONS]) {
                                htmltext = "30210-06.htm".into();
                            } else if ctx.has_quest_items(&[NORMAN_INSTRUCTIONS])
                                && !ctx.has_quest_items(&[NORMAN_LIST])
                            {
                                htmltext = "30210-07.htm".into();
                            } else if ctx.has_quest_items(&[NORMAN_LIST]) {
                                if ctx.quest_items_count(GRAY_BONE_POWDER) >= 70
                                    && ctx.quest_items_count(GRANITE_WHETSTONE) >= 70
                                    && ctx.quest_items_count(RED_PIGMENT) >= 70
                                    && ctx.quest_items_count(BRAIDED_YARN) >= 70
                                {
                                    htmltext = "30210-12.htm".into();
                                    ctx.take_items(NORMAN_INSTRUCTIONS, -1);
                                    ctx.take_items(NORMAN_LIST, -1);
                                    ctx.take_items(BRAIDED_YARN, -1);
                                    ctx.take_items(GRANITE_WHETSTONE, -1);
                                    ctx.take_items(GRAY_BONE_POWDER, -1);
                                    ctx.take_items(RED_PIGMENT, -1);
                                    ctx.give_items(JOURNEYMAN_GEM, 7);
                                    if ctx.quest_items_count(JOURNEYMAN_DECO_BEADS) >= 7 {
                                        ctx.set_cond(6, true);
                                    } else {
                                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                    }
                                } else {
                                    htmltext = "30210-11.htm".into();
                                }
                            }
                        }
                    }
                    DUNING => {
                        if cond == 5 {
                            if ctx.has_quest_items(&[NORMAN_RECEIPT]) {
                                htmltext = "30688-01.htm".into();
                            } else if ctx.has_quest_items(&[DUNING_INSTRUCTIONS]) {
                                if ctx.quest_items_count(DUNING_KEY) < 30 {
                                    htmltext = "30688-03.htm".into();
                                } else {
                                    htmltext = "30688-04.htm".into();
                                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                    ctx.take_items(DUNING_INSTRUCTIONS, -1);
                                }
                            } else {
                                htmltext = "30688-05.htm".into();
                            }
                        }
                    }
                    PINTER => {
                        if cond == 5 {
                            if ctx.has_quest_items(&[ALTRAN_RECOMMENDATION_2]) {
                                htmltext = if ctx.player_level() < 36 {
                                    "30298-01.htm"
                                } else {
                                    "30298-02.htm"
                                }
                                .into();
                            } else if ctx.has_quest_items(&[PINTER_INSTRUCTIONS]) {
                                if ctx.quest_items_count(AMBER_BEAD) < 70 {
                                    htmltext = "30298-06.htm".into();
                                } else {
                                    htmltext = "30298-07.htm".into();
                                    ctx.take_items(AMBER_BEAD, -1);
                                    ctx.take_items(PINTER_INSTRUCTIONS, -1);
                                    ctx.give_items(JOURNEYMAN_DECO_BEADS, 7);
                                    if ctx.quest_items_count(JOURNEYMAN_GEM) >= 7 {
                                        ctx.set_cond(6, true);
                                    } else {
                                        ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                    }
                                }
                            }
                        } else if ctx.has_quest_items(&[JOURNEYMAN_DECO_BEADS]) {
                            htmltext = "30298-08.htm".into();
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
        match ctx.npc_id {
            MANDRAGORA_SPROUT_1 | MANDRAGORA_SPROUT_2 | MANDRAGORA_SAPLING | MANDRAGORA_BLOSSOM => {
                if ctx.is_cond(3) {
                    ctx.give_items(MANDRAGORA_BERRY, 1);
                    ctx.set_cond(4, true);
                }
            }
            BREKA_ORC | BREKA_ORC_ARCHER | BREKA_ORC_WARRIOR | BREKA_ORC_OVERLORD
            | BREKA_ORC_SHAMAN => {
                if ctx.has_quest_items(&[DUNING_INSTRUCTIONS])
                    && ctx.quest_items_count(DUNING_KEY) < 30
                {
                    ctx.give_items(DUNING_KEY, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                }
            }
            GHOUL | STRAIN => give_norman_material(ctx, GRAY_BONE_POWDER),
            GRANITE_GOLEM => give_norman_material(ctx, GRANITE_WHETSTONE),
            DEAD_SEEKER => give_norman_material(ctx, RED_PIGMENT),
            SILENOS => give_norman_material(ctx, BRAIDED_YARN),
            ANT | ANT_CAPTAIN | ANT_OVERSEER => {
                if !ctx.has_quest_items(&[PINTER_INSTRUCTIONS]) {
                    return;
                }
                let class = ctx.player_class_id();
                if class == ARTISAN && ctx.roll_bool() {
                    ctx.give_items(AMBER_LUMP, 1);
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
                }
                let has_spoiled_it = ctx.npc_spoiler_object_id() == ctx.player;
                let beads = if class == SCAVENGER && has_spoiled_it {
                    10
                } else {
                    5
                };
                ctx.give_item_randomly(AMBER_BEAD, beads, 70, 1.0, true);
            }
            _ => {}
        }
    }
}
