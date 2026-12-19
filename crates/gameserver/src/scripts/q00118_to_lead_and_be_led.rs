//! To Lead and Be Led (118) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00118_ToLeadAndBeLed/Q00118_ToLeadAndBeLed.java`.
//!
//! An academy quest: the apprentice collects, the sponsor pays the crystals
//! (the `sponsor` link the quest chooser adds when the apprentice is online).

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::model::quest::state;

// NPC
const BLACKSMITH_PINTER: i32 = 30298;
// Items
const CRYSTAL_D: i32 = 1458;
const BLOOD_OF_MAILLE_LIZARDMAN: i32 = 8062;
const LEG_OF_KING_ARANEID: i32 = 8063;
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
// Monster
const MAILLE_LIZARDMAN: i32 = 20919;
const MAILLE_LIZARDMAN_SCOUT: i32 = 20920;
const MAILLE_LIZARDMAN_GUARD: i32 = 20921;
const KING_OF_THE_ARANEID: i32 = 20927;
// Misc
const MIN_LEVEL: i32 = 19;
const CRYSTAL_COUNT_1: i64 = 922;
const CRYSTAL_COUNT_2: i64 = 771;
/// `Q00123_TheLeaderAndTheFollower.class.getSimpleName()`.
const Q123: &str = "Q00123_TheLeaderAndTheFollower";

pub struct Q00118ToLeadAndBeLed;

impl QuestScript for Q00118ToLeadAndBeLed {
    fn id(&self) -> i32 {
        118
    }
    fn name(&self) -> &'static str {
        "Q00118_ToLeadAndBeLed"
    }
    fn description(&self) -> &'static str {
        "To Lead and Be Led"
    }
    fn html_dir(&self) -> &'static str {
        "quests/Q00118_ToLeadAndBeLed"
    }
    fn start_npcs(&self) -> &[i32] {
        &[BLACKSMITH_PINTER]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[BLACKSMITH_PINTER]
    }
    fn kill_npcs(&self) -> &[i32] {
        &[
            MAILLE_LIZARDMAN,
            MAILLE_LIZARDMAN_SCOUT,
            MAILLE_LIZARDMAN_GUARD,
            KING_OF_THE_ARANEID,
        ]
    }
    fn quest_items(&self) -> &[i32] {
        &[LEG_OF_KING_ARANEID, BLOOD_OF_MAILLE_LIZARDMAN]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext: Option<String> = None;
        // Manage Sponsor's quest events.
        if ctx.apprentice() > 0 {
            let apprentice_id = ctx.apprentice();
            let Some(apprentice) = ctx.online_player(apprentice_id) else {
                return htmltext;
            };
            // The apprentice's QuestState (q118).
            let me = ctx.retarget(apprentice);
            let q118 = ctx.has_qs();
            let memo = ctx.memo_state();
            let memo_ex = ctx.memo_state_ex(1);
            ctx.retarget(me);
            let in_range = ctx.in_party_range(apprentice, true);
            match event {
                "sponsor" => {
                    htmltext = Some(
                        if !in_range {
                            "30298-09.html"
                        } else if !q118 || (memo != 2 && memo != 3) {
                            "30298-14.html"
                        } else if memo == 2 {
                            "30298-08.html"
                        } else {
                            "30298-12.html"
                        }
                        .into(),
                    );
                }
                "30298-10.html" => {
                    if in_range && q118 && memo == 2 {
                        let (count, short) = match memo_ex {
                            1 => (CRYSTAL_COUNT_1, "30298-11.html"),
                            2 | 3 => (CRYSTAL_COUNT_2, "30298-11a.html"),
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
            "30298-03.htm" => {
                if ctx.is_created() {
                    ctx.start_quest();
                    ctx.set_memo_state(1);
                    htmltext = Some(event.to_string());
                }
            }
            "30298-05a.html" | "30298-05b.html" | "30298-05c.html" | "30298-05g.html" => {
                htmltext = Some(event.to_string());
            }
            "30298-05d.html" | "30298-05e.html" | "30298-05f.html" => {
                if ctx.is_memo_state(1) && ctx.quest_items_count(BLOOD_OF_MAILLE_LIZARDMAN) >= 10 {
                    let (ex, cond) = match event {
                        "30298-05d.html" => (1, 3),
                        "30298-05e.html" => (2, 4),
                        _ => (3, 5),
                    };
                    ctx.take_items(BLOOD_OF_MAILLE_LIZARDMAN, -1);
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
        let q123 = ctx.other_quest_state(Q123);
        let mut htmltext = ctx.no_quest_html();
        match ctx.state() {
            state::CREATED => {
                htmltext = if q123 == Some(state::STARTED) {
                    "30298-02b.html"
                } else if q123 == Some(state::COMPLETED) {
                    "30298-02a.htm"
                } else if ctx.player_level() >= MIN_LEVEL
                    && ctx.pledge_type() == -1
                    && ctx.sponsor() > 0
                {
                    "30298-01.htm"
                } else {
                    "30298-02.htm"
                }
                .into();
            }
            state::STARTED => {
                if ctx.is_memo_state(1) {
                    htmltext = if ctx.quest_items_count(BLOOD_OF_MAILLE_LIZARDMAN) < 10 {
                        "30298-04.html"
                    } else {
                        "30298-05.html"
                    }
                    .into();
                } else if ctx.is_memo_state(2) {
                    let ex = ctx.memo_state_ex(1);
                    if ctx.sponsor() == 0 {
                        if ex == 1 {
                            htmltext = "30298-06a.html".into();
                        } else if ex == 2 {
                            htmltext = "30298-06b.html".into();
                        } else if ex == 3 {
                            htmltext = "30298-06c.html".into();
                        }
                    } else {
                        let sponsor = ctx.sponsor();
                        if ctx.online_player(sponsor).is_some() && ctx.in_party_range(sponsor, true)
                        {
                            htmltext = "30298-07.html".into();
                        } else if ex == 1 {
                            htmltext = "30298-06.html".into();
                        } else if ex == 2 {
                            htmltext = "30298-06d.html".into();
                        } else if ex == 3 {
                            htmltext = "30298-06e.html".into();
                        }
                    }
                } else if ctx.is_memo_state(3) {
                    ctx.set_memo_state(4);
                    ctx.set_cond(7, true);
                    htmltext = "30298-15.html".into();
                } else if ctx.is_memo_state(4) {
                    if ctx.quest_items_count(LEG_OF_KING_ARANEID) < 8 {
                        htmltext = "30298-16.html".into();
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
                            ctx.take_items(LEG_OF_KING_ARANEID, -1);
                        }
                        ctx.exit_quest(false, true);
                        htmltext = "30298-17.html".into();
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
            MAILLE_LIZARDMAN | MAILLE_LIZARDMAN_SCOUT | MAILLE_LIZARDMAN_GUARD => {
                if ctx.is_memo_state(1)
                    && ctx.give_item_randomly(BLOOD_OF_MAILLE_LIZARDMAN, 1, 10, 0.4, true)
                {
                    ctx.set_cond(2, false);
                }
            }
            KING_OF_THE_ARANEID => {
                if ctx.is_memo_state(4) && !ctx.is_in_party() && ctx.sponsor() > 0 {
                    let sponsor = ctx.sponsor();
                    if ctx.online_player(sponsor).is_some()
                        && ctx.in_party_range(sponsor, true)
                        && ctx.give_item_randomly(LEG_OF_KING_ARANEID, 1, 8, 1.0, true)
                    {
                        ctx.set_cond(8, false);
                    }
                }
            }
            _ => {}
        }
    }
}
