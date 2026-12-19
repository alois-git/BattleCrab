//! The Leader and the Follower (123) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00123_TheLeaderAndTheFollower/Q00123_TheLeaderAndTheFollower.java`.
//!
//! An academy quest: the apprentice collects, the sponsor pays the crystals
//! (the `sponsor` link the quest chooser adds when the apprentice is online).

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPC
const HEAD_BLACKSMITH_NEWYEAR: i32 = 31961;
// Items
const CRYSTAL_D: i32 = 1458;
const BRUIN_LIZARDMAN_BLOOD: i32 = 8549;
const PICOT_ARANEIDS_LEG: i32 = 8550;
// Reward
const CLAN_OATH_HELM: i32 = 7850;
const CLAN_OATH_ARMOR: i32 = 7851;
const CLAN_OATH_GAUNTLETS_HEAVY_ARMOR: i32 = 7852;
const CLAN_OATH_SABATON_HEAVY_ARMOR: i32 = 7853;
const CLAN_OATH_BRIGANDINE: i32 = 7854;
const CLAN_OATH_LEATHER_GLOVES_LIGHT_ARMOR: i32 = 7855;
const CLAN_OATH_BOOTS_LIGHT_ARMOR: i32 = 7856;
const CLAN_OATH_AKETON: i32 = 7857;
const CLAN_OATH_PADDED_GLOVES_ROBE: i32 = 7858;
const CLAN_OATH_SANDALS_ROBE: i32 = 7859;
// Quest Monster
const BRUIN_LIZARDMAN: i32 = 27321;
const PICOT_ARANEID: i32 = 27322;
// Misc
const MIN_LEVEL: i32 = 19;
const CRYSTAL_COUNT_1: i64 = 922;
const CRYSTAL_COUNT_2: i64 = 771;
/// `Q00118_ToLeadAndBeLed.class.getSimpleName()`.
const Q118: &str = "Q00118_ToLeadAndBeLed";

pub struct Q00123TheLeaderAndTheFollower;

impl QuestScript for Q00123TheLeaderAndTheFollower {
    fn id(&self) -> i32 {
        123
    }
    fn name(&self) -> &'static str {
        "Q00123_TheLeaderAndTheFollower"
    }
    fn description(&self) -> &'static str {
        "The Leader and the Follower"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00123_TheLeaderAndTheFollower"
    }
    fn start_npcs(&self) -> &[i32] {
        &[HEAD_BLACKSMITH_NEWYEAR]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[HEAD_BLACKSMITH_NEWYEAR]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[BRUIN_LIZARDMAN, PICOT_ARANEID]
    }
    fn quest_items(&self) -> &[i32] {
        &[PICOT_ARANEIDS_LEG, BRUIN_LIZARDMAN_BLOOD]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext: Option<String> = None;
        // Manage Sponsor's quest events.
        if ctx.apprentice() > 0 {
            let apprentice_id = ctx.apprentice();
            let Some(apprentice) = ctx.online_player(apprentice_id) else {
                return htmltext;
            };
            // The apprentice's QuestState (q123).
            let me = ctx.retarget(apprentice);
            let q123 = ctx.has_qs();
            let memo = ctx.memo_state();
            let memo_ex = ctx.memo_state_ex(1);
            ctx.retarget(me);
            let in_range = ctx.in_party_range(apprentice, true);
            match event {
                "sponsor" => {
                    htmltext = Some(
                        if !in_range {
                            "31961-09.html"
                        } else if !q123 || (memo != 2 && memo != 3) {
                            "31961-14.html"
                        } else if memo == 2 {
                            "31961-08.html"
                        } else {
                            "31961-12.html"
                        }
                        .into(),
                    );
                }
                "31961-10.html" => {
                    if in_range && q123 && memo == 2 {
                        let (count, short) = match memo_ex {
                            1 => (CRYSTAL_COUNT_1, "31961-11.html"),
                            2 | 3 => (CRYSTAL_COUNT_2, "31961-11a.html"),
                            _ => return htmltext,
                        };
                        if ctx.quest_items_count(CRYSTAL_D) >= count {
                            ctx.take_items(CRYSTAL_D, count);
                            ctx.retarget(apprentice);
                            ctx.set_memo_state(3);
                            ctx.set_cond(6, true);
                            ctx.retarget(me);
                            htmltext = Some(event.to_string());
                        } else {
                            htmltext = Some(short.into());
                        }
                    }
                }
                _ => {}
            }
            return htmltext;
        }

        if !ctx.has_qs() {
            return None;
        }
        match event {
            "31961-03.htm" => {
                if ctx.is_created() {
                    ctx.start_quest();
                    ctx.set_memo_state(1);
                    htmltext = Some(event.to_string());
                }
            }
            "31961-05a.html" | "31961-05b.html" | "31961-05c.html" | "31961-05g.html" => {
                htmltext = Some(event.to_string());
            }
            "31961-05d.html" | "31961-05e.html" | "31961-05f.html" => {
                if ctx.is_memo_state(1) && ctx.quest_items_count(BRUIN_LIZARDMAN_BLOOD) >= 10 {
                    let (ex, cond) = match event {
                        "31961-05d.html" => (1, 3),
                        "31961-05e.html" => (2, 4),
                        _ => (3, 5),
                    };
                    ctx.take_items(BRUIN_LIZARDMAN_BLOOD, -1);
                    ctx.set_memo_state(2);
                    ctx.set_memo_state_ex(1, ex);
                    ctx.set_cond(cond, true);
                    htmltext = Some(event.to_string());
                }
            }
            _ => {}
        }
        htmltext
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        ctx.ensure_qs();
        let q118 = ctx.other_quest_state(Q118);
        let mut htmltext = ctx.no_quest_html();
        match ctx.state() {
            state::CREATED => {
                htmltext = if q118 == Some(state::STARTED) {
                    "31961-02b.htm"
                } else if q118 == Some(state::COMPLETED) {
                    "31961-02a.html"
                } else if ctx.player_level() >= MIN_LEVEL
                    && ctx.pledge_type() == -1
                    && ctx.sponsor() > 0
                {
                    "31961-01.htm"
                } else {
                    "31961-02.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.is_memo_state(1) {
                    htmltext = if ctx.quest_items_count(BRUIN_LIZARDMAN_BLOOD) < 10 {
                        "31961-04.html"
                    } else {
                        "31961-05.html"
                    }
                    .into();
                } else if ctx.is_memo_state(2) {
                    let ex = ctx.memo_state_ex(1);
                    if ctx.sponsor() == 0 {
                        if ex == 1 {
                            htmltext = "31961-06a.html".into();
                        } else if ex == 2 {
                            htmltext = "31961-06b.html".into();
                        } else if ex == 3 {
                            htmltext = "31961-06c.html".into();
                        }
                    } else {
                        let sponsor = ctx.sponsor();
                        if ctx.online_player(sponsor).is_some() && ctx.in_party_range(sponsor, true)
                        {
                            htmltext = "31961-07.html".into();
                        } else if ex == 1 {
                            htmltext = "31961-06.html".into();
                        } else if ex == 2 {
                            htmltext = "31961-06d.html".into();
                        } else if ex == 3 {
                            htmltext = "31961-06e.html".into();
                        }
                    }
                } else if ctx.is_memo_state(3) {
                    ctx.set_memo_state(4);
                    ctx.set_cond(7, true);
                    htmltext = "31961-15.html".into();
                } else if ctx.is_memo_state(4) {
                    if ctx.quest_items_count(PICOT_ARANEIDS_LEG) < 8 {
                        htmltext = "31961-16.html".into();
                    } else {
                        let set: Option<[i32; 3]> = match ctx.memo_state_ex(1) {
                            1 => Some([
                                CLAN_OATH_ARMOR,
                                CLAN_OATH_GAUNTLETS_HEAVY_ARMOR,
                                CLAN_OATH_SABATON_HEAVY_ARMOR,
                            ]),
                            2 => Some([
                                CLAN_OATH_BRIGANDINE,
                                CLAN_OATH_LEATHER_GLOVES_LIGHT_ARMOR,
                                CLAN_OATH_BOOTS_LIGHT_ARMOR,
                            ]),
                            3 => Some([
                                CLAN_OATH_AKETON,
                                CLAN_OATH_PADDED_GLOVES_ROBE,
                                CLAN_OATH_SANDALS_ROBE,
                            ]),
                            _ => None,
                        };
                        if let Some(set) = set {
                            ctx.give_items(CLAN_OATH_HELM, 1);
                            for item in set {
                                ctx.give_items(item, 1);
                            }
                            ctx.take_items(PICOT_ARANEIDS_LEG, -1);
                        }
                        ctx.exit_quest(false, true);
                        htmltext = "31961-17.html".into();
                    }
                }
            }
            state::COMPLETED => htmltext = ctx.already_completed_html(),
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        if !ctx.has_qs() || !ctx.is_started() {
            return;
        }
        match ctx.npc_id {
            BRUIN_LIZARDMAN => {
                if ctx.is_memo_state(1)
                    && ctx.give_item_randomly(BRUIN_LIZARDMAN_BLOOD, 1, 10, 0.7, true)
                {
                    ctx.set_cond(2, false);
                }
            }
            PICOT_ARANEID => {
                if ctx.is_memo_state(4) && ctx.sponsor() > 0 {
                    let sponsor = ctx.sponsor();
                    if ctx.online_player(sponsor).is_some()
                        && ctx.in_party_range(sponsor, true)
                        && ctx.give_item_randomly(PICOT_ARANEIDS_LEG, 1, 8, 0.7, true)
                    {
                        ctx.set_cond(8, false);
                    }
                }
            }
            _ => {}
        }
    }
}
