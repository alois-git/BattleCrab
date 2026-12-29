//! Quest 327: Recover the Farmland.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const LEIKAN: i32 = 30382;
const PIOTUR: i32 = 30597;
const IRIS: i32 = 30034;
const ASHA: i32 = 30313;
const NESTLE: i32 = 30314;
// Monsters
const TUREK_ORC_WARLORD: i32 = 20495;
const TUREK_ORC_ARCHER: i32 = 20496;
const TUREK_ORC_SKIRMISHER: i32 = 20497;
const TUREK_ORC_SUPPLIER: i32 = 20498;
const TUREK_ORC_FOOTMAN: i32 = 20499;
const TUREK_ORC_SENTINEL: i32 = 20500;
const TUREK_ORC_SHAMAN: i32 = 20501;
// Items
const LEIKAN_LETTER: i32 = 5012;
const TUREK_DOGTAG: i32 = 1846;
const TUREK_MEDALLION: i32 = 1847;
const CLAY_URN_FRAGMENT: i32 = 1848;
const BRASS_TRINKET_PIECE: i32 = 1849;
const BRONZE_MIRROR_PIECE: i32 = 1850;
const JADE_NECKLACE_BEAD: i32 = 1851;
const ANCIENT_CLAY_URN: i32 = 1852;
const ANCIENT_BRASS_TIARA: i32 = 1853;
const ANCIENT_BRONZE_MIRROR: i32 = 1854;
const ANCIENT_JADE_NECKLACE: i32 = 1855;
// Rewards
const ADENA: i32 = 57;
const SOULSHOT_D: i32 = 1463;
const SPIRITSHOT_D: i32 = 2510;
const HEALING_POTION: i32 = 1061;
const HASTE_POTION: i32 = 734;
const POTION_OF_ALACRITY: i32 = 735;
const SCROLL_OF_ESCAPE: i32 = 736;
const SCROLL_OF_RESURRECTION: i32 = 737;
const MIN_LEVEL: i32 = 25;
/// Chances: monster, chance (of 1,000,000) of an extra relic piece, its tag.
const DROPLIST: [(i32, i32, i32); 7] = [
    (TUREK_ORC_ARCHER, 140_000, TUREK_DOGTAG),
    (TUREK_ORC_SKIRMISHER, 70_000, TUREK_DOGTAG),
    (TUREK_ORC_SUPPLIER, 120_000, TUREK_DOGTAG),
    (TUREK_ORC_FOOTMAN, 100_000, TUREK_DOGTAG),
    (TUREK_ORC_SENTINEL, 80_000, TUREK_DOGTAG),
    (TUREK_ORC_SHAMAN, 90_000, TUREK_MEDALLION),
    (TUREK_ORC_WARLORD, 180_000, TUREK_MEDALLION),
];
/// Iris's experience per ancient relic.
const EXP_REWARD: [(i32, i64); 4] = [
    (ANCIENT_CLAY_URN, 2766),
    (ANCIENT_BRASS_TIARA, 3227),
    (ANCIENT_BRONZE_MIRROR, 3227),
    (ANCIENT_JADE_NECKLACE, 3919),
];

pub struct Q00327RecoverTheFarmland;

/// Asha restores a relic from 5 pieces, `odds` in `out_of`; otherwise it breaks.
fn asha_restores(
    ctx: &mut QuestCtx,
    pieces: i32,
    relic: i32,
    odds: i32,
    out_of: i32,
    done: &str,
) -> Option<String> {
    if ctx.quest_items_count(pieces) < 5 {
        return None;
    }
    ctx.take_items(pieces, 5);
    if ctx.roll(out_of) < odds {
        ctx.reward_items(relic, 1);
        Some(done.into())
    } else {
        Some("30313-10.htm".into())
    }
}

/// Iris buys every piece of one kind for experience.
fn iris_studies(ctx: &mut QuestCtx, pieces: i32, exp_each: i64) -> Option<String> {
    let n = ctx.quest_items_count(pieces);
    if n == 0 {
        return Some("30034-02.htm".into());
    }
    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
    ctx.take_items(pieces, n);
    ctx.add_exp_and_sp(n * exp_each, 0);
    None
}

impl QuestScript for Q00327RecoverTheFarmland {
    fn id(&self) -> i32 {
        327
    }

    fn name(&self) -> &'static str {
        "Q00327_RecoverTheFarmland"
    }

    fn description(&self) -> &'static str {
        "Recover the Farmland"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00327_RecoverTheFarmland"
    }

    fn start_npcs(&self) -> &[i32] {
        &[LEIKAN, PIOTUR]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[LEIKAN, PIOTUR, IRIS, ASHA, NESTLE]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            TUREK_ORC_WARLORD,
            TUREK_ORC_ARCHER,
            TUREK_ORC_SKIRMISHER,
            TUREK_ORC_SUPPLIER,
            TUREK_ORC_FOOTMAN,
            TUREK_ORC_SENTINEL,
            TUREK_ORC_SHAMAN,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[LEIKAN_LETTER]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let page = match event {
            "30597-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL && ctx.cond() < 1 {
                    ctx.start_quest();
                }
                None
            }
            "30597-06.htm" => {
                if ctx.is_started() {
                    ctx.exit_quest(true, true);
                }
                None
            }
            "30382-03.htm" => {
                if ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
                    ctx.start_quest();
                    ctx.set_cond(2, false);
                    ctx.give_items(LEIKAN_LETTER, 1);
                }
                None
            }
            "30313-02.htm" => asha_restores(
                ctx,
                CLAY_URN_FRAGMENT,
                ANCIENT_CLAY_URN,
                5,
                6,
                "30313-03.htm",
            ),
            "30313-04.htm" => asha_restores(
                ctx,
                BRASS_TRINKET_PIECE,
                ANCIENT_BRASS_TIARA,
                6,
                7,
                "30313-05.htm",
            ),
            "30313-06.htm" => asha_restores(
                ctx,
                BRONZE_MIRROR_PIECE,
                ANCIENT_BRONZE_MIRROR,
                6,
                7,
                "30313-07.htm",
            ),
            "30313-08.htm" => asha_restores(
                ctx,
                JADE_NECKLACE_BEAD,
                ANCIENT_JADE_NECKLACE,
                7,
                8,
                "30313-09.htm",
            ),
            "30034-03.htm" => iris_studies(ctx, CLAY_URN_FRAGMENT, 307),
            "30034-04.htm" => iris_studies(ctx, BRASS_TRINKET_PIECE, 368),
            "30034-05.htm" => iris_studies(ctx, BRONZE_MIRROR_PIECE, 368),
            "30034-06.htm" => iris_studies(ctx, JADE_NECKLACE_BEAD, 430),
            "30034-07.htm" => {
                let mut is_rewarded = false;
                for (relic, exp) in EXP_REWARD {
                    let n = ctx.quest_items_count(relic);
                    if n > 0 {
                        ctx.take_items(relic, n);
                        ctx.add_exp_and_sp(n * exp, 0);
                        is_rewarded = true;
                    }
                }
                if !is_rewarded {
                    Some("30034-02.htm".into())
                } else {
                    ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                    None
                }
            }
            "30314-03.htm" => {
                if !ctx.has_quest_items(&[ANCIENT_CLAY_URN]) {
                    Some("30314-07.htm".into())
                } else {
                    ctx.take_items(ANCIENT_CLAY_URN, 1);
                    let count = 70 + ctx.roll(41);
                    ctx.reward_items(SOULSHOT_D, i64::from(count));
                    None
                }
            }
            "30314-04.htm" => {
                if !ctx.has_quest_items(&[ANCIENT_BRASS_TIARA]) {
                    Some("30314-07.htm".into())
                } else {
                    ctx.take_items(ANCIENT_BRASS_TIARA, 1);
                    let rnd = ctx.roll(100);
                    let potion = if rnd < 40 {
                        HEALING_POTION
                    } else if rnd < 84 {
                        HASTE_POTION
                    } else {
                        POTION_OF_ALACRITY
                    };
                    ctx.reward_items(potion, 1);
                    None
                }
            }
            "30314-05.htm" => {
                if !ctx.has_quest_items(&[ANCIENT_BRONZE_MIRROR]) {
                    Some("30314-07.htm".into())
                } else {
                    ctx.take_items(ANCIENT_BRONZE_MIRROR, 1);
                    let scroll = if ctx.roll(100) < 59 {
                        SCROLL_OF_ESCAPE
                    } else {
                        SCROLL_OF_RESURRECTION
                    };
                    ctx.reward_items(scroll, 1);
                    None
                }
            }
            "30314-06.htm" => {
                if !ctx.has_quest_items(&[ANCIENT_JADE_NECKLACE]) {
                    Some("30314-07.htm".into())
                } else {
                    ctx.take_items(ANCIENT_JADE_NECKLACE, 1);
                    let count = 50 + ctx.roll(41);
                    ctx.reward_items(SPIRITSHOT_D, i64::from(count));
                    None
                }
            }
            _ => None,
        };
        Some(page.unwrap_or(htmltext))
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                let suffix = if ctx.player_level() < MIN_LEVEL {
                    "-01.htm"
                } else {
                    "-02.htm"
                };
                htmltext = format!("{}{suffix}", ctx.npc_id);
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    PIOTUR => {
                        if ctx.has_quest_items(&[LEIKAN_LETTER]) {
                            htmltext = "30597-03a.htm".into();
                            ctx.set_cond(3, true);
                            ctx.take_items(LEIKAN_LETTER, -1);
                        } else if ctx.has_at_least_one_quest_item(&[TUREK_DOGTAG, TUREK_MEDALLION])
                        {
                            htmltext = "30597-05.htm".into();
                            if cond < 4 {
                                ctx.set_cond(4, true);
                            }
                            let dogtag = ctx.quest_items_count(TUREK_DOGTAG);
                            let medallion = ctx.quest_items_count(TUREK_MEDALLION);
                            ctx.take_items(TUREK_DOGTAG, -1);
                            ctx.take_items(TUREK_MEDALLION, -1);
                            let bonus = if dogtag + medallion >= 10 { 619 } else { 0 };
                            ctx.reward_items(ADENA, dogtag * 40 + medallion * 50 + bonus);
                        } else {
                            htmltext = "30597-04.htm".into();
                        }
                    }
                    LEIKAN => match cond {
                        2 => htmltext = "30382-04.htm".into(),
                        3 | 4 => {
                            htmltext = "30382-05.htm".into();
                            ctx.set_cond(5, true);
                        }
                        5 => htmltext = "30382-05.htm".into(),
                        _ => {}
                    },
                    npc_id => htmltext = format!("{npc_id}-01.htm"),
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        if let Some(&(_, chance, tag)) = DROPLIST.iter().find(|d| d.0 == ctx.npc_id) {
            ctx.give_items(tag, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            if ctx.roll(1_000_000) < chance {
                let piece = ctx.roll_range(CLAY_URN_FRAGMENT, JADE_NECKLACE_BEAD);
                ctx.give_items(piece, 1);
            }
        }
    }
}
