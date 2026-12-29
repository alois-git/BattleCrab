//! Quest 222: Test of the Duelist.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;
use crate::scripts::second_class_quest::{give_diamonds_of_level_39, killer_is_in_range};

// NPC
const KAIEN: i32 = 30623;
// Monsters
const PUNCHER: i32 = 20085;
const NOBLE_ANT_LEADER: i32 = 20090;
const MARSH_STAKATO_DRONE: i32 = 20234;
const DEAD_SEEKER: i32 = 20202;
const BREKA_ORC_OVERLORD: i32 = 20270;
const FETTERED_SOUL: i32 = 20552;
const LETO_LIZARDMAN_OVERLORD: i32 = 20582;
const ENCHANTED_MONSTEREYE: i32 = 20564;
const TAMLIN_ORC: i32 = 20601;
const TAMLIN_ORC_ARCHER: i32 = 20602;
const EXCURO: i32 = 20214;
const KRATOR: i32 = 20217;
const GRANDIS: i32 = 20554;
const TIMAK_ORC_OVERLORD: i32 = 20588;
const LAKIN: i32 = 20604;
// Items
const ORDER_GLUDIO: i32 = 2763;
const ORDER_DION: i32 = 2764;
const ORDER_GIRAN: i32 = 2765;
const ORDER_OREN: i32 = 2766;
const ORDER_ADEN: i32 = 2767;
const PUNCHER_SHARD: i32 = 2768;
const NOBLE_ANT_FEELER: i32 = 2769;
const DRONE_CHITIN: i32 = 2770;
const DEAD_SEEKER_FANG: i32 = 2771;
const OVERLORD_NECKLACE: i32 = 2772;
const FETTERED_SOUL_CHAIN: i32 = 2773;
const CHIEF_AMULET: i32 = 2774;
const ENCHANTED_EYE_MEAT: i32 = 2775;
const TAMRIN_ORC_RING: i32 = 2776;
const TAMRIN_ORC_ARROW: i32 = 2777;
const FINAL_ORDER: i32 = 2778;
const EXCURO_SKIN: i32 = 2779;
const KRATOR_SHARD: i32 = 2780;
const GRANDIS_SKIN: i32 = 2781;
const TIMAK_ORC_BELT: i32 = 2782;
const LAKIN_MACE: i32 = 2783;
// Rewards
const MARK_OF_DUELIST: i32 = 2762;
const ORC: i32 = 3;

/// The ten cond-2 trophies (10 each).
const FIRST_TROPHIES: [i32; 10] = [
    PUNCHER_SHARD,
    NOBLE_ANT_FEELER,
    DRONE_CHITIN,
    DEAD_SEEKER_FANG,
    OVERLORD_NECKLACE,
    FETTERED_SOUL_CHAIN,
    CHIEF_AMULET,
    ENCHANTED_EYE_MEAT,
    TAMRIN_ORC_RING,
    TAMRIN_ORC_ARROW,
];
/// The five cond-4 trophies (3 each).
const SECOND_TROPHIES: [i32; 5] = [
    EXCURO_SKIN,
    KRATOR_SHARD,
    LAKIN_MACE,
    GRANDIS_SKIN,
    TIMAK_ORC_BELT,
];

pub struct Q00222TestOfTheDuelist;

/// Gives one `item` while the player has fewer than `cap`. When every trophy of `set` has
/// reached `cap`, the quest goes to `next_cond`.
fn trophy(ctx: &mut QuestCtx, item: i32, cap: i64, set: &[i32], next_cond: i32) {
    if ctx.quest_items_count(item) < cap {
        ctx.give_items(item, 1);
        if set.iter().all(|&id| ctx.quest_items_count(id) >= cap) {
            ctx.set_cond(next_cond, true);
        } else {
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}

impl QuestScript for Q00222TestOfTheDuelist {
    fn id(&self) -> i32 {
        222
    }
    fn name(&self) -> &'static str {
        "Q00222_TestOfTheDuelist"
    }
    fn description(&self) -> &'static str {
        "Test of the Duelist"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00222_TestOfTheDuelist"
    }
    fn start_npcs(&self) -> &[i32] {
        &[KAIEN]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[KAIEN]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            PUNCHER,
            NOBLE_ANT_LEADER,
            MARSH_STAKATO_DRONE,
            DEAD_SEEKER,
            BREKA_ORC_OVERLORD,
            FETTERED_SOUL,
            LETO_LIZARDMAN_OVERLORD,
            ENCHANTED_MONSTEREYE,
            TAMLIN_ORC,
            TAMLIN_ORC_ARCHER,
            EXCURO,
            KRATOR,
            GRANDIS,
            TIMAK_ORC_OVERLORD,
            LAKIN,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[
            ORDER_GLUDIO,
            ORDER_DION,
            ORDER_GIRAN,
            ORDER_OREN,
            ORDER_ADEN,
            FINAL_ORDER,
            PUNCHER_SHARD,
            NOBLE_ANT_FEELER,
            DRONE_CHITIN,
            DEAD_SEEKER_FANG,
            OVERLORD_NECKLACE,
            FETTERED_SOUL_CHAIN,
            CHIEF_AMULET,
            ENCHANTED_EYE_MEAT,
            TAMRIN_ORC_RING,
            TAMRIN_ORC_ARROW,
            EXCURO_SKIN,
            KRATOR_SHARD,
            GRANDIS_SKIN,
            TIMAK_ORC_BELT,
            LAKIN_MACE,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30623-04.htm" => {
                if ctx.player_race() == ORC {
                    htmltext = "30623-05.htm".into();
                }
            }
            "30623-07.htm" => {
                if !ctx.is_created() || ctx.player_level() < 39 {
                    return Some(htmltext);
                }
                ctx.start_quest();
                if give_diamonds_of_level_39(ctx) {
                    htmltext = "30623-07a.htm".into();
                }
                ctx.set_cond(2, false);
                for id in [
                    ORDER_GLUDIO,
                    ORDER_DION,
                    ORDER_GIRAN,
                    ORDER_OREN,
                    ORDER_ADEN,
                ] {
                    ctx.give_items(id, 1);
                }
            }
            "30623-16.htm" => {
                if ctx.is_cond(3) {
                    ctx.set_cond(4, true);
                    for id in [
                        ORDER_GLUDIO,
                        ORDER_DION,
                        ORDER_GIRAN,
                        ORDER_OREN,
                        ORDER_ADEN,
                    ] {
                        ctx.take_items(id, -1);
                    }
                    for id in FIRST_TROPHIES {
                        ctx.take_items(id, -1);
                    }
                    ctx.give_items(FINAL_ORDER, 1);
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
                    if class_id != 0x01 && class_id != 0x2f && class_id != 0x13 && class_id != 0x20
                    {
                        "30623-02.htm"
                    } else if ctx.player_level() < 39 {
                        "30623-01.htm"
                    } else {
                        "30623-03.htm"
                    }
                    .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                if cond == 2 {
                    htmltext = "30623-07a.htm".into();
                } else if cond == 3 {
                    htmltext = "30623-13.htm".into();
                } else if cond == 4 {
                    htmltext = "30623-17.htm".into();
                } else if cond == 5 {
                    htmltext = "30623-18.htm".into();
                    ctx.take_items(FINAL_ORDER, -1);
                    for id in SECOND_TROPHIES {
                        ctx.take_items(id, -1);
                    }
                    ctx.give_items(MARK_OF_DUELIST, 1);
                    ctx.add_exp_and_sp(47015, 20000);
                    let player = ctx.player;
                    ctx.broadcast_social_action(player, 3);
                    ctx.exit_quest(false, true);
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
        if ctx.is_cond(2) {
            let item = match ctx.npc_id {
                PUNCHER => PUNCHER_SHARD,
                NOBLE_ANT_LEADER => NOBLE_ANT_FEELER,
                MARSH_STAKATO_DRONE => DRONE_CHITIN,
                DEAD_SEEKER => DEAD_SEEKER_FANG,
                BREKA_ORC_OVERLORD => OVERLORD_NECKLACE,
                FETTERED_SOUL => FETTERED_SOUL_CHAIN,
                LETO_LIZARDMAN_OVERLORD => CHIEF_AMULET,
                ENCHANTED_MONSTEREYE => ENCHANTED_EYE_MEAT,
                TAMLIN_ORC => TAMRIN_ORC_RING,
                TAMLIN_ORC_ARCHER => TAMRIN_ORC_ARROW,
                _ => return,
            };
            trophy(ctx, item, 10, &FIRST_TROPHIES, 3);
        } else if ctx.is_cond(4) {
            let item = match ctx.npc_id {
                EXCURO => EXCURO_SKIN,
                KRATOR => KRATOR_SHARD,
                LAKIN => LAKIN_MACE,
                GRANDIS => GRANDIS_SKIN,
                TIMAK_ORC_OVERLORD => TIMAK_ORC_BELT,
                _ => return,
            };
            trophy(ctx, item, 3, &SECOND_TROPHIES, 5);
        }
    }
}
