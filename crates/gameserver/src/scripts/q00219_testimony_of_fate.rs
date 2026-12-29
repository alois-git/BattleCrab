//! Testimony of Fate (219) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00219_TestimonyOfFate/Q00219_TestimonyOfFate.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_37, killer_is_in_range};

// NPCs
const KAIRA: i32 = 30476;
const METHEUS: i32 = 30614;
const IXIA: i32 = 30463;
const ALDER_SPIRIT: i32 = 30613;
const ROA: i32 = 30114;
const NORMAN: i32 = 30210;
const THIFIELL: i32 = 30358;
const ARKENIA: i32 = 30419;
const BLOODY_PIXY: i32 = 31845;
const BLIGHT_TREANT: i32 = 31850;
// Monsters
const HANGMAN_TREE: i32 = 20144;
const MARSH_STAKATO: i32 = 20157;
const MEDUSA: i32 = 20158;
const TYRANT: i32 = 20192;
const TYRANT_KINGPIN: i32 = 20193;
const DEAD_SEEKER: i32 = 20202;
const MARSH_STAKATO_WORKER: i32 = 20230;
const MARSH_STAKATO_SOLDIER: i32 = 20232;
const MARSH_SPIDER: i32 = 20233;
const MARSH_STAKATO_DRONE: i32 = 20234;
const BREKA_ORC_OVERLORD: i32 = 20270;
const GRANDIS: i32 = 20554;
const LETO_LIZARDMAN_OVERLORD: i32 = 20582;
const KARUL_BUGBEAR: i32 = 20600;
const BLACK_WILLOW_LURKER: i32 = 27079;
// Items
const KAIRA_LETTER: i32 = 3173;
const METHEUS_FUNERAL_JAR: i32 = 3174;
const KASANDRA_REMAINS: i32 = 3175;
const HERBALISM_TEXTBOOK: i32 = 3176;
const IXIA_LIST: i32 = 3177;
const MEDUSA_ICHOR: i32 = 3178;
const MARSH_SPIDER_FLUIDS: i32 = 3179;
const DEAD_SEEKER_DUNG: i32 = 3180;
const TYRANT_BLOOD: i32 = 3181;
const NIGHTSHADE_ROOT: i32 = 3182;
const BELLADONNA: i32 = 3183;
const ALDER_SKULL_1: i32 = 3184;
const ALDER_SKULL_2: i32 = 3185;
const ALDER_RECEIPT: i32 = 3186;
const REVELATIONS_MANUSCRIPT: i32 = 3187;
const KAIRA_RECOMMENDATION: i32 = 3189;
const KAIRA_INSTRUCTIONS: i32 = 3188;
const PALUS_CHARM: i32 = 3190;
const THIFIELL_LETTER: i32 = 3191;
const ARKENIA_NOTE: i32 = 3192;
const PIXY_GARNET: i32 = 3193;
const GRANDIS_SKULL: i32 = 3194;
const KARUL_BUGBEAR_SKULL: i32 = 3195;
const BREKA_OVERLORD_SKULL: i32 = 3196;
const LETO_OVERLORD_SKULL: i32 = 3197;
const RED_FAIRY_DUST: i32 = 3198;
const BLIGHT_TREANT_SEED: i32 = 3199;
const BLACK_WILLOW_LEAF: i32 = 3200;
const BLIGHT_TREANT_SAP: i32 = 3201;
const ARKENIA_LETTER: i32 = 3202;
// Rewards
const MARK_OF_FATE: i32 = 3172;
/// CT_0 `Race.DARK_ELF` ordinal.
const DARK_ELF: i32 = 2;

/// Cond 6 drop chances.
fn chances(npc_id: i32) -> i32 {
    match npc_id {
        DEAD_SEEKER => 500000,
        TYRANT => 500000,
        TYRANT_KINGPIN => 600000,
        MEDUSA => 500000,
        MARSH_STAKATO => 400000,
        MARSH_STAKATO_WORKER => 300000,
        MARSH_STAKATO_SOLDIER => 500000,
        MARSH_STAKATO_DRONE => 600000,
        MARSH_SPIDER => 500000,
        _ => 0,
    }
}

/// Ixia's five ingredients, ten of each.
const IXIA_INGREDIENTS: [i32; 5] = [
    DEAD_SEEKER_DUNG,
    TYRANT_BLOOD,
    MEDUSA_ICHOR,
    NIGHTSHADE_ROOT,
    MARSH_SPIDER_FLUIDS,
];

pub struct Q00219TestimonyOfFate;

/// A cond 6 kill: below 10 and on `getRandom(1000000) < CHANCES`, one
/// `item`; all five at 10 → cond 7, else ITEMGET.
fn ixia_ingredient(ctx: &mut QuestCtx, item: i32) {
    if ctx.is_cond(6) && ctx.quest_items_count(item) < 10 && ctx.roll(1_000_000) < chances(ctx.npc_id) {
        ctx.give_items(item, 1);
        if IXIA_INGREDIENTS.iter().all(|&id| ctx.quest_items_count(id) >= 10) {
            ctx.set_cond(7, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

/// The Bloody Pixy's skulls: with her garnet, one skull below 10.
fn pixy_skull(ctx: &mut QuestCtx, skull: i32) {
    if ctx.has_quest_items(&[PIXY_GARNET]) && ctx.quest_items_count(skull) < 10 {
        ctx.give_items(skull, 1);
    }
}

/// Kaira gives the skull when she calls the spirit. A player who reached that
/// step before she did so gets it here.
fn give_alder_skull_2_once(ctx: &mut QuestCtx) {
    if !ctx.has_quest_items(&[ALDER_SKULL_2]) {
        ctx.give_items(ALDER_SKULL_2, 1);
    }
}

impl QuestScript for Q00219TestimonyOfFate {
    fn id(&self) -> i32 {
        219
    }
    fn name(&self) -> &'static str {
        "Q00219_TestimonyOfFate"
    }
    fn description(&self) -> &'static str {
        "Testimony of Fate"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00219_TestimonyOfFate"
    }
    fn start_npcs(&self) -> &[i32] {
        &[KAIRA]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[
            KAIRA,
            METHEUS,
            IXIA,
            ALDER_SPIRIT,
            ROA,
            NORMAN,
            THIFIELL,
            ARKENIA,
            BLOODY_PIXY,
            BLIGHT_TREANT,
        ]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            HANGMAN_TREE,
            MARSH_STAKATO,
            MEDUSA,
            TYRANT,
            TYRANT_KINGPIN,
            DEAD_SEEKER,
            MARSH_STAKATO_WORKER,
            MARSH_STAKATO_SOLDIER,
            MARSH_SPIDER,
            MARSH_STAKATO_DRONE,
            BREKA_ORC_OVERLORD,
            GRANDIS,
            LETO_LIZARDMAN_OVERLORD,
            KARUL_BUGBEAR,
            BLACK_WILLOW_LURKER,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            KAIRA_LETTER,
            METHEUS_FUNERAL_JAR,
            KASANDRA_REMAINS,
            HERBALISM_TEXTBOOK,
            IXIA_LIST,
            MEDUSA_ICHOR,
            MARSH_SPIDER_FLUIDS,
            DEAD_SEEKER_DUNG,
            TYRANT_BLOOD,
            NIGHTSHADE_ROOT,
            BELLADONNA,
            ALDER_SKULL_1,
            ALDER_SKULL_2,
            ALDER_RECEIPT,
            REVELATIONS_MANUSCRIPT,
            KAIRA_RECOMMENDATION,
            KAIRA_INSTRUCTIONS,
            PALUS_CHARM,
            THIFIELL_LETTER,
            ARKENIA_NOTE,
            PIXY_GARNET,
            GRANDIS_SKULL,
            KARUL_BUGBEAR_SKULL,
            BREKA_OVERLORD_SKULL,
            LETO_OVERLORD_SKULL,
            RED_FAIRY_DUST,
            BLIGHT_TREANT_SEED,
            BLACK_WILLOW_LEAF,
            BLIGHT_TREANT_SAP,
            ARKENIA_LETTER,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30476-05.htm" => {
                if ctx.is_created() && ctx.player_level() >= 37 && ctx.player_class_level() == 1 {
                    ctx.start_quest();
                    if give_diamonds_of_level_37(ctx) {
                        htmltext = "30476-05a.htm".into();
                    }
                    ctx.give_items(KAIRA_LETTER, 1);
                }
            }
            "30114-04.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[ALDER_SKULL_2]) {
                    ctx.set_cond(12, true);
                    ctx.take_items(ALDER_SKULL_2, -1);
                    ctx.give_items(ALDER_RECEIPT, 1);
                }
            }
            "30476-12.htm" => {
                if ctx.is_started() {
                    if ctx.player_level() < 38 {
                        htmltext = "30476-13.htm".into();
                        ctx.set_cond(14, true);
                        ctx.give_items(KAIRA_INSTRUCTIONS, 1);
                    } else {
                        ctx.set_cond(15, true);
                        ctx.take_items(REVELATIONS_MANUSCRIPT, -1);
                        ctx.give_items(KAIRA_RECOMMENDATION, 1);
                    }
                }
            }
            "30419-02.htm" => {
                if ctx.is_started() && ctx.has_quest_items(&[THIFIELL_LETTER]) {
                    ctx.set_cond(17, true);
                    ctx.take_items(THIFIELL_LETTER, -1);
                    ctx.give_items(ARKENIA_NOTE, 1);
                }
            }
            "31845-02.htm" => {
                if ctx.is_started()
                    && ctx.has_quest_items(&[ARKENIA_NOTE])
                    && !ctx.has_quest_items(&[PIXY_GARNET])
                {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(PIXY_GARNET, 1);
                }
            }
            "31850-02.htm" => {
                if ctx.is_started()
                    && ctx.has_quest_items(&[ARKENIA_NOTE])
                    && !ctx.has_quest_items(&[BLIGHT_TREANT_SEED])
                {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    ctx.give_items(BLIGHT_TREANT_SEED, 1);
                }
            }
            "30419-05.htm" => {
                if ctx.is_cond(17)
                    && ctx.has_quest_items(&[ARKENIA_NOTE, BLIGHT_TREANT_SAP, RED_FAIRY_DUST])
                {
                    ctx.set_cond(18, true);
                    ctx.take_items(ARKENIA_NOTE, -1);
                    ctx.take_items(BLIGHT_TREANT_SAP, -1);
                    ctx.take_items(RED_FAIRY_DUST, -1);
                    ctx.give_items(ARKENIA_LETTER, 1);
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
                htmltext = if ctx.player_race() != DARK_ELF {
                    "30476-02.htm"
                } else if ctx.player_level() < 37 || ctx.player_class_level() != 1 {
                    "30476-01.htm"
                } else {
                    "30476-03.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    KAIRA => {
                        if cond == 1 {
                            htmltext = "30476-06.htm".into();
                        } else if cond == 2 || cond == 3 {
                            htmltext = "30476-07.htm".into();
                        } else if cond > 3 && cond < 9 {
                            htmltext = "30476-08.htm".into();
                        } else if cond == 9 {
                            htmltext = "30476-09.htm".into();
                            ctx.set_cond(10, true);
                            ctx.take_items(ALDER_SKULL_1, -1);
                            ctx.give_items(ALDER_SKULL_2, 1);
                            ctx.add_spawn(ALDER_SPIRIT, 78977, 149036, -3597, 0, false, 200_000);
                        } else if cond == 10 {
                            htmltext = "30476-10.htm".into();
                            ctx.set_cond(11, true);
                            give_alder_skull_2_once(ctx);
                        } else if cond > 10 && cond < 13 {
                            htmltext = "30476-10.htm".into();
                        } else if cond == 13 {
                            htmltext = "30476-11.htm".into();
                        } else if cond == 14 {
                            if ctx.player_level() < 38 {
                                htmltext = "30476-14.htm".into();
                            } else {
                                htmltext = "30476-12.htm".into();
                                ctx.set_cond(15, true);
                                ctx.take_items(KAIRA_INSTRUCTIONS, -1);
                                ctx.take_items(REVELATIONS_MANUSCRIPT, -1);
                                ctx.give_items(KAIRA_RECOMMENDATION, 1);
                            }
                        } else if cond == 15 {
                            htmltext = "30476-16.htm".into();
                        } else if cond > 15 {
                            htmltext = "30476-17.htm".into();
                        }
                    }
                    METHEUS => {
                        if cond == 1 {
                            htmltext = "30614-01.htm".into();
                            ctx.set_cond(2, true);
                            ctx.take_items(KAIRA_LETTER, -1);
                            ctx.give_items(METHEUS_FUNERAL_JAR, 1);
                        } else if cond == 2 {
                            htmltext = "30614-02.htm".into();
                        } else if cond == 3 {
                            htmltext = "30614-03.htm".into();
                            ctx.set_cond(4, false);
                            ctx.set_cond(5, true);
                            ctx.take_items(KASANDRA_REMAINS, -1);
                            ctx.give_items(HERBALISM_TEXTBOOK, 1);
                        } else if cond > 3 && cond < 8 {
                            htmltext = "30614-04.htm".into();
                        } else if cond == 8 {
                            htmltext = "30614-05.htm".into();
                            ctx.set_cond(9, true);
                            ctx.take_items(BELLADONNA, -1);
                            ctx.give_items(ALDER_SKULL_1, 1);
                        } else if cond > 8 {
                            htmltext = "30614-06.htm".into();
                        }
                    }
                    IXIA => {
                        if cond == 5 {
                            htmltext = "30463-01.htm".into();
                            ctx.set_cond(6, true);
                            ctx.take_items(HERBALISM_TEXTBOOK, -1);
                            ctx.give_items(IXIA_LIST, 1);
                        } else if cond == 6 {
                            htmltext = "30463-02.htm".into();
                        } else if cond == 7 {
                            htmltext = "30463-03.htm".into();
                            ctx.set_cond(8, true);
                            ctx.take_items(IXIA_LIST, -1);
                            ctx.take_items(DEAD_SEEKER_DUNG, -1);
                            ctx.take_items(MARSH_SPIDER_FLUIDS, -1);
                            ctx.take_items(MEDUSA_ICHOR, -1);
                            ctx.take_items(NIGHTSHADE_ROOT, -1);
                            ctx.take_items(TYRANT_BLOOD, -1);
                            ctx.give_items(BELLADONNA, 1);
                        } else if cond == 8 {
                            htmltext = "30463-04.htm".into();
                        } else if cond > 8 {
                            htmltext = "30463-05.htm".into();
                        }
                    }
                    ALDER_SPIRIT => {
                        if cond == 10 {
                            htmltext = "30613-01.htm".into();
                            ctx.set_cond(11, true);
                            give_alder_skull_2_once(ctx);
                            ctx.delete_npc();
                        }
                    }
                    ROA => {
                        if cond == 11 {
                            htmltext = "30114-01.htm".into();
                        } else if cond == 12 {
                            htmltext = "30114-05.htm".into();
                        } else if cond > 12 {
                            htmltext = "30114-06.htm".into();
                        }
                    }
                    NORMAN => {
                        if cond == 12 {
                            htmltext = "30210-01.htm".into();
                            ctx.set_cond(13, true);
                            ctx.take_items(ALDER_RECEIPT, -1);
                            ctx.give_items(REVELATIONS_MANUSCRIPT, 1);
                        } else if cond > 12 {
                            htmltext = "30210-02.htm".into();
                        }
                    }
                    THIFIELL => {
                        if cond == 15 {
                            htmltext = "30358-01.htm".into();
                            ctx.set_cond(16, true);
                            ctx.take_items(KAIRA_RECOMMENDATION, -1);
                            ctx.give_items(PALUS_CHARM, 1);
                            ctx.give_items(THIFIELL_LETTER, 1);
                        } else if cond == 16 {
                            htmltext = "30358-02.htm".into();
                        } else if cond == 17 {
                            htmltext = "30358-03.htm".into();
                        } else if cond == 18 {
                            htmltext = "30358-04.htm".into();
                            ctx.take_items(PALUS_CHARM, -1);
                            ctx.take_items(ARKENIA_LETTER, -1);
                            ctx.give_items(MARK_OF_FATE, 1);
                            ctx.add_exp_and_sp(68183, 1750);
                            let player = ctx.player;
                            ctx.broadcast_social_action(player, 3);
                            ctx.exit_quest(false, true);
                        }
                    }
                    ARKENIA => {
                        if cond == 16 {
                            htmltext = "30419-01.htm".into();
                        } else if cond == 17 {
                            htmltext = if ctx.has_quest_items(&[BLIGHT_TREANT_SAP])
                                && ctx.has_quest_items(&[RED_FAIRY_DUST])
                            {
                                "30419-04.htm"
                            } else {
                                "30419-03.htm"
                            }
                            .into();
                        } else if cond == 18 {
                            htmltext = "30419-06.htm".into();
                        }
                    }
                    BLOODY_PIXY => {
                        if cond == 17 {
                            if ctx.has_quest_items(&[PIXY_GARNET]) {
                                if ctx.quest_items_count(GRANDIS_SKULL) >= 10
                                    && ctx.quest_items_count(KARUL_BUGBEAR_SKULL) >= 10
                                    && ctx.quest_items_count(BREKA_OVERLORD_SKULL) >= 10
                                    && ctx.quest_items_count(LETO_OVERLORD_SKULL) >= 10
                                {
                                    htmltext = "31845-04.htm".into();
                                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                    ctx.take_items(BREKA_OVERLORD_SKULL, -1);
                                    ctx.take_items(GRANDIS_SKULL, -1);
                                    ctx.take_items(KARUL_BUGBEAR_SKULL, -1);
                                    ctx.take_items(LETO_OVERLORD_SKULL, -1);
                                    ctx.take_items(PIXY_GARNET, -1);
                                    ctx.give_items(RED_FAIRY_DUST, 1);
                                } else {
                                    htmltext = "31845-03.htm".into();
                                }
                            } else if ctx.has_quest_items(&[RED_FAIRY_DUST]) {
                                htmltext = "31845-05.htm".into();
                            } else {
                                htmltext = "31845-01.htm".into();
                            }
                        } else if cond == 18 {
                            htmltext = "31845-05.htm".into();
                        }
                    }
                    BLIGHT_TREANT => {
                        if cond == 17 {
                            if ctx.has_quest_items(&[BLIGHT_TREANT_SEED]) {
                                if ctx.has_quest_items(&[BLACK_WILLOW_LEAF]) {
                                    htmltext = "31850-04.htm".into();
                                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                                    ctx.take_items(BLACK_WILLOW_LEAF, 1);
                                    ctx.take_items(BLIGHT_TREANT_SEED, -1);
                                    ctx.give_items(BLIGHT_TREANT_SAP, 1);
                                } else {
                                    htmltext = "31850-03.htm".into();
                                }
                            } else if ctx.has_quest_items(&[BLIGHT_TREANT_SAP]) {
                                htmltext = "31850-05.htm".into();
                            } else {
                                htmltext = "31850-01.htm".into();
                            }
                        } else if cond == 18 {
                            htmltext = "31850-05.htm".into();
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
            HANGMAN_TREE => {
                if ctx.is_cond(2) {
                    ctx.set_cond(3, true);
                    ctx.take_items(METHEUS_FUNERAL_JAR, -1);
                    ctx.give_items(KASANDRA_REMAINS, 1);
                }
            }
            DEAD_SEEKER => ixia_ingredient(ctx, DEAD_SEEKER_DUNG),
            TYRANT | TYRANT_KINGPIN => ixia_ingredient(ctx, TYRANT_BLOOD),
            MEDUSA => ixia_ingredient(ctx, MEDUSA_ICHOR),
            MARSH_STAKATO | MARSH_STAKATO_WORKER | MARSH_STAKATO_SOLDIER | MARSH_STAKATO_DRONE => {
                ixia_ingredient(ctx, NIGHTSHADE_ROOT);
            }
            MARSH_SPIDER => ixia_ingredient(ctx, MARSH_SPIDER_FLUIDS),
            GRANDIS => pixy_skull(ctx, GRANDIS_SKULL),
            LETO_LIZARDMAN_OVERLORD => pixy_skull(ctx, LETO_OVERLORD_SKULL),
            BREKA_ORC_OVERLORD => pixy_skull(ctx, BREKA_OVERLORD_SKULL),
            KARUL_BUGBEAR => pixy_skull(ctx, KARUL_BUGBEAR_SKULL),
            BLACK_WILLOW_LURKER => {
                if ctx.has_quest_items(&[BLIGHT_TREANT_SEED])
                    && ctx.quest_items_count(BLACK_WILLOW_LEAF) < 1
                {
                    ctx.give_items(BLACK_WILLOW_LEAF, 1);
                }
            }
            _ => {}
        }
    }
}
