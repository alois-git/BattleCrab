//! Quest 660: Aiding the Floran Village.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const MARIA: i32 = 30608;
const ALEX: i32 = 30291;
// Monsters
const PLAIN_WATCHMAN: i32 = 21102;
const ROCK_GOLEM: i32 = 21103;
const LIZARDMEN_SUPPLIER: i32 = 21104;
const LIZARDMEN_AGENT: i32 = 21105;
const CURSED_SEER: i32 = 21106;
const LIZARDMEN_COMMANDER: i32 = 21107;
const LIZARDMEN_SHAMAN: i32 = 20781;
// Items
const WATCHING_EYES: i32 = 8074;
const GOLEM_SHARD: i32 = 8075;
const LIZARDMEN_SCALE: i32 = 8076;
const ADENA: i32 = 57;
const ENCHANT_WEAPON_D: i32 = 955;
const ENCHANT_ARMOR_D: i32 = 956;
const MIN_LEVEL: i32 = 30;

fn proof_count(ctx: &QuestCtx) -> i64 {
    ctx.quest_items_count(WATCHING_EYES)
        + ctx.quest_items_count(LIZARDMEN_SCALE)
        + ctx.quest_items_count(GOLEM_SHARD)
}

/// 100 adena each, and 9,000 more for a sale of 45 proofs or more.
fn price_of(proofs: i64) -> i64 {
    proofs * 100 + if proofs >= 45 { 9000 } else { 0 }
}

fn take_all_proofs(ctx: &mut QuestCtx) {
    ctx.take_items(GOLEM_SHARD, -1);
    ctx.take_items(LIZARDMEN_SCALE, -1);
    ctx.take_items(WATCHING_EYES, -1);
}

/// Takes `needed` proofs: first eyes, then scales, then shards. Takes nothing and returns
/// false if the player has fewer.
fn verify_and_remove_items(ctx: &mut QuestCtx, needed: i64) -> bool {
    let eyes = ctx.quest_items_count(WATCHING_EYES);
    let scale = ctx.quest_items_count(LIZARDMEN_SCALE);
    let shard = ctx.quest_items_count(GOLEM_SHARD);
    if eyes + scale + shard < needed {
        return false;
    }
    if eyes >= needed {
        ctx.take_items(WATCHING_EYES, needed);
    } else {
        let mut rest = needed - eyes;
        ctx.take_items(WATCHING_EYES, -1);
        if scale >= rest {
            ctx.take_items(LIZARDMEN_SCALE, rest);
        } else {
            rest -= scale;
            ctx.take_items(LIZARDMEN_SCALE, -1);
            ctx.take_items(GOLEM_SHARD, rest);
        }
    }
    true
}

pub struct Q00660AidingTheFloranVillage;

impl QuestScript for Q00660AidingTheFloranVillage {
    fn id(&self) -> i32 {
        660
    }

    fn name(&self) -> &'static str {
        "Q00660_AidingTheFloranVillage"
    }

    fn description(&self) -> &'static str {
        "Aiding the Floran Village"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00660_AidingTheFloranVillage"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MARIA, ALEX]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MARIA, ALEX]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            CURSED_SEER,
            PLAIN_WATCHMAN,
            ROCK_GOLEM,
            LIZARDMEN_SHAMAN,
            LIZARDMEN_SUPPLIER,
            LIZARDMEN_COMMANDER,
            LIZARDMEN_AGENT,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[WATCHING_EYES, LIZARDMEN_SCALE, GOLEM_SHARD]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        match event {
            "30608-04.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                }
            }
            "30291-02.htm" => {
                if ctx.is_created() {
                    if ctx.player_level() < MIN_LEVEL {
                        htmltext = "30291-02a.htm".into();
                    } else {
                        ctx.start_quest();
                        ctx.set_cond(2, false);
                    }
                }
            }
            "30291-05.htm" => {
                let count = proof_count(ctx);
                if count == 0 {
                    htmltext = "30291-05a.htm".into();
                } else {
                    take_all_proofs(ctx);
                    ctx.reward_items(ADENA, price_of(count));
                }
            }
            "30291-06.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
            }
            "30291-11.htm" => {
                if ctx.is_cond(2) {
                    if !verify_and_remove_items(ctx, 100) {
                        htmltext = "30291-11a.htm".into();
                    } else if ctx.roll(99) <= 50 {
                        ctx.reward_items(ADENA, 1000);
                    } else {
                        ctx.reward_items(ADENA, 13000);
                        ctx.reward_items(ENCHANT_ARMOR_D, 1);
                    }
                }
            }
            "30291-12.htm" => {
                if ctx.is_cond(2) {
                    if !verify_and_remove_items(ctx, 200) {
                        htmltext = "30291-12a.htm".into();
                    } else if ctx.roll(100) < 50 {
                        ctx.reward_items(ADENA, 2000);
                    } else if ctx.roll(2) == 0 {
                        ctx.reward_items(ADENA, 20000);
                        ctx.reward_items(ENCHANT_ARMOR_D, 1);
                    } else {
                        ctx.reward_items(ENCHANT_WEAPON_D, 1);
                    }
                }
            }
            "30291-13.htm" => {
                if ctx.is_cond(2) {
                    if !verify_and_remove_items(ctx, 500) {
                        htmltext = "30291-13a.htm".into();
                    } else if ctx.roll(100) < 50 {
                        ctx.reward_items(ADENA, 5000);
                    } else {
                        ctx.reward_items(ADENA, 45000);
                        ctx.reward_items(ENCHANT_WEAPON_D, 1);
                    }
                }
            }
            "30291-17.htm" => {
                let count = proof_count(ctx);
                if count != 0 {
                    htmltext = "30291-17a.htm".into();
                    take_all_proofs(ctx);
                    ctx.reward_items(ADENA, price_of(count));
                }
                ctx.exit_quest(true, true);
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match (ctx.state(), ctx.npc_id) {
            (state::CREATED, MARIA) => {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30608-01.htm"
                } else {
                    "30608-02.htm"
                }
                .into()
            }
            (state::CREATED, ALEX) => htmltext = "30291-01.htm".into(),
            (state::STARTED, MARIA) => htmltext = "30608-06.htm".into(),
            (state::STARTED, ALEX) => match ctx.cond() {
                1 => {
                    htmltext = "30291-03.htm".into();
                    ctx.set_cond(2, true);
                }
                2 => {
                    htmltext = if ctx.has_at_least_one_quest_item(&[
                        WATCHING_EYES,
                        LIZARDMEN_SCALE,
                        GOLEM_SHARD,
                    ]) {
                        "30291-04.htm"
                    } else {
                        "30291-05a.htm"
                    }
                    .into();
                }
                _ => {}
            },
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_state(2, 3) else {
            return;
        };
        ctx.retarget(member);
        let (item, chance) = match ctx.npc_id {
            PLAIN_WATCHMAN => (WATCHING_EYES, 50),
            CURSED_SEER => (WATCHING_EYES, 63),
            ROCK_GOLEM => (GOLEM_SHARD, 52),
            LIZARDMEN_SHAMAN | LIZARDMEN_SUPPLIER => (LIZARDMEN_SCALE, 65),
            LIZARDMEN_AGENT => (LIZARDMEN_SCALE, 75),
            LIZARDMEN_COMMANDER => {
                let count = if ctx.roll(100) < 33 { 2 } else { 1 };
                ctx.give_items(LIZARDMEN_SCALE, count);
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                return;
            }
            _ => return,
        };
        if ctx.roll(100) < chance {
            ctx.give_items(item, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
        }
    }
}
