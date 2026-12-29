//! Quest 344: 1000 years, the End of Lamentation.
//!
//! Gilmore buys the articles of the dead heroes. With a chance of the number of articles
//! out of 1,000, he gives a relic instead, which its owner exchanges for a prize.
//!
//! The memo state is 1 or 2 while hunting, 3 when a relic is due, 4 when the player holds
//! it, and 5 to 8 after delivery to Rodemai, Kaien, Garvarentz or Orven.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};

// NPCs
const GILMORE: i32 = 30754;
const RODEMAI: i32 = 30756;
const ORVEN: i32 = 30857;
const KAIEN: i32 = 30623;
const GARVARENTZ: i32 = 30704;
// Items
const ARTICLE_DEAD_HERO: i32 = 4269;
const OLD_KEY: i32 = 4270;
const OLD_HILT: i32 = 4271;
const OLD_TOTEM: i32 = 4272;
const CRUCIFIX: i32 = 4273;
const MIN_LEVEL: i32 = 48;

/// Drop chances of the articles, of 100.
const CHANCES: [(i32, i32); 10] = [
    (20236, 38),
    (20237, 49),
    (20238, 46),
    (20239, 49),
    (20240, 53),
    (20272, 38),
    (20273, 49),
    (20274, 46),
    (20275, 49),
    (20276, 53),
];

fn give_relic(ctx: &mut QuestCtx) -> String {
    let chance = ctx.roll(100);
    let (relic, page) = if chance < 25 {
        (OLD_KEY, "30754-09.htm")
    } else if chance < 50 {
        (OLD_HILT, "30754-10.htm")
    } else if chance < 75 {
        (OLD_TOTEM, "30754-11.htm")
    } else {
        (CRUCIFIX, "30754-12.htm")
    };
    ctx.give_items(relic, 1);
    ctx.set_memo_state(4);
    ctx.set_cond(2, true);
    page.into()
}

/// A relic's owner takes it for a prize: (under a roll of 100, item, count).
fn deliver_relic(ctx: &mut QuestCtx, relic: i32, memo_state: i32) -> String {
    let npc_id = ctx.npc_id;
    if ctx.has_quest_items(&[relic]) {
        let chance = ctx.roll(100);
        let prizes: &[(i32, i32, i64)] = match relic {
            // Cokes, Scroll: Enchant Weapon (C), Ring of Ages
            OLD_KEY => &[(40, 1879, 55), (90, 951, 1), (100, 885, 1)],
            // Oriharukon Ore, Varnish of Purity, Scroll: Enchant Weapon (C), Raid Sword
            OLD_HILT => &[(53, 1874, 25), (77, 1887, 10), (99, 951, 1), (100, 133, 1)],
            // Leather, Coarse Bone Powder, Heavy Doom Hammer
            OLD_TOTEM => &[(48, 1882, 70), (98, 1881, 50), (100, 191, 1)],
            // Stone of Purity, Scroll: Enchant Armor (C), Drake Leather Boots
            _ => &[(50, 1875, 19), (70, 952, 5), (100, 2437, 1)],
        };
        if let Some(&(_, item, count)) = prizes.iter().find(|p| chance < p.0) {
            ctx.give_items(item, count);
        }
        ctx.take_items(relic, -1);
        ctx.set_memo_state(memo_state);
        return format!("{npc_id}-01.htm");
    }
    if ctx.is_memo_state(memo_state) {
        return format!("{npc_id}-02.htm");
    }
    ctx.no_quest_html()
}

pub struct Q00344TheEndOfLamentation;

impl QuestScript for Q00344TheEndOfLamentation {
    fn id(&self) -> i32 {
        344
    }

    fn name(&self) -> &'static str {
        "Q00344_1000YearsTheEndOfLamentation"
    }

    fn description(&self) -> &'static str {
        "1000 years, the End of Lamentation"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00344_1000YearsTheEndOfLamentation"
    }

    fn start_npcs(&self) -> &[i32] {
        &[GILMORE]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[GILMORE, RODEMAI, ORVEN, GARVARENTZ, KAIEN]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            20236, 20237, 20238, 20239, 20240, 20272, 20273, 20274, 20275, 20276,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[ARTICLE_DEAD_HERO, OLD_KEY, OLD_HILT, OLD_TOTEM, CRUCIFIX]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return None;
        }
        let started = ctx.is_started();
        match event {
            "accept" => {
                if !ctx.is_created() || ctx.player_level() < MIN_LEVEL {
                    return None;
                }
                ctx.start_quest();
                ctx.set_memo_state(0);
                Some("30754-03.htm".into())
            }
            "30754-04.htm" => {
                if !started {
                    return None;
                }
                ctx.set_memo_state(1);
                Some(event.into())
            }
            "exchange" => {
                if !started {
                    return None;
                }
                let articles = ctx.quest_items_count(ARTICLE_DEAD_HERO);
                if articles < 1 {
                    return Some("30754-06a.htm".into());
                }
                ctx.take_items(ARTICLE_DEAD_HERO, -1);
                if i64::from(ctx.roll(1000)) >= articles {
                    ctx.give_adena(articles * 60, true);
                    Some("30754-07.htm".into())
                } else {
                    ctx.set_memo_state_ex(1, articles as i32);
                    ctx.set_memo_state(3);
                    Some("30754-08.htm".into())
                }
            }
            "relic" => (started && ctx.is_memo_state(3)).then(|| give_relic(ctx)),
            "continue" => {
                if !started {
                    return None;
                }
                ctx.set_memo_state(1);
                Some("30754-15.htm".into())
            }
            "quit" => {
                if !started {
                    return None;
                }
                ctx.exit_quest(true, true);
                Some("30754-16.htm".into())
            }
            _ => None,
        }
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        if ctx.is_created() {
            if ctx.npc_id == GILMORE {
                htmltext = if ctx.player_level() < MIN_LEVEL {
                    "30754-01.htm"
                } else {
                    "30754-02.htm"
                }
                .into();
            }
        } else if ctx.is_started() {
            let memo_state = ctx.memo_state();
            match ctx.npc_id {
                GILMORE => match memo_state {
                    0 => {
                        ctx.set_memo_state(1);
                        htmltext = "30754-04.htm".into();
                    }
                    1 | 2 => {
                        htmltext = if ctx.has_quest_items(&[ARTICLE_DEAD_HERO]) {
                            "30754-06.htm"
                        } else {
                            "30754-05.htm"
                        }
                        .into();
                    }
                    3 => htmltext = give_relic(ctx),
                    4 => htmltext = "30754-13.htm".into(),
                    5..=8 => {
                        let adena = i64::from(ctx.memo_state_ex(1)) * 50;
                        match memo_state {
                            5 => ctx.give_adena(adena + 1500, true),
                            6 => {
                                ctx.give_adena(adena, true);
                                ctx.give_items(4044, 1); // Thons
                            }
                            7 => {
                                ctx.give_adena(adena, true);
                                ctx.give_items(4043, 1); // Asofe
                            }
                            _ => {
                                ctx.give_adena(adena, true);
                                ctx.give_items(4042, 1); // Enria
                            }
                        }
                        ctx.set_memo_state_ex(1, 0);
                        ctx.set_memo_state(1);
                        htmltext = "30754-14.htm".into();
                    }
                    _ => {}
                },
                RODEMAI => htmltext = deliver_relic(ctx, OLD_KEY, 5),
                KAIEN => htmltext = deliver_relic(ctx, OLD_HILT, 6),
                GARVARENTZ => htmltext = deliver_relic(ctx, OLD_TOTEM, 7),
                ORVEN => htmltext = deliver_relic(ctx, CRUCIFIX, 8),
                _ => {}
            }
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        let memo_state = ctx.memo_state();
        if !(1..=2).contains(&memo_state) {
            return;
        }
        let npc_id = ctx.npc_id;
        let chance = CHANCES.iter().find(|c| c.0 == npc_id).map_or(0, |c| c.1);
        if ctx.roll(100) < chance {
            ctx.give_items(ARTICLE_DEAD_HERO, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            ctx.set_memo_state(2);
        }
    }
}
