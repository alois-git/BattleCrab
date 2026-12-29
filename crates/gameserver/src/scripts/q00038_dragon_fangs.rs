//! Dragon Fangs (38) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00038_DragonFangs/Q00038_DragonFangs.java`.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const LUIS: i32 = 30386;
const IRIS: i32 = 30034;
const ROHMER: i32 = 30344;

// Items
const FEATHER_ORNAMENT: i32 = 7173;
const TOOTH_OF_TOTEM: i32 = 7174;
const TOOTH_OF_DRAGON: i32 = 7175;
const LETTER_OF_IRIS: i32 = 7176;
const LETTER_OF_ROHMER: i32 = 7177;

/// Reward { item, adena }
const REWARD: [[i32; 2]; 4] = [[45, 5200], [627, 1500], [1123, 3200], [605, 3200]];

/// Droplist: npc → { cond, item, amount, chance (of 1,000,000) }.
const DROPLIST: [(i32, [i32; 4]); 4] = [
    (21100, [1, FEATHER_ORNAMENT, 100, 1_000_000]),
    (20357, [1, FEATHER_ORNAMENT, 100, 1_000_000]),
    (21101, [6, TOOTH_OF_DRAGON, 50, 500_000]),
    (20356, [6, TOOTH_OF_DRAGON, 50, 500_000]),
];
const MONSTERS: [i32; 4] = [21100, 20357, 21101, 20356];

pub struct Q00038DragonFangs;

impl QuestScript for Q00038DragonFangs {
    fn id(&self) -> i32 {
        38
    }

    fn name(&self) -> &'static str {
        "Q00038_DragonFangs"
    }

    fn description(&self) -> &'static str {
        "Dragon Fangs"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00038_DragonFangs"
    }

    fn start_npcs(&self) -> &[i32] {
        &[LUIS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[LUIS, IRIS, ROHMER]
    }

    fn kill_npcs(&self) -> &[i32] {
        &MONSTERS
    }

    fn quest_items(&self) -> &[i32] {
        &[
            FEATHER_ORNAMENT,
            TOOTH_OF_TOTEM,
            TOOTH_OF_DRAGON,
            LETTER_OF_IRIS,
            LETTER_OF_ROHMER,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        match event {
            "30386-02.htm" => {
                if ctx.is_created() && ctx.player_level() >= 19 {
                    ctx.start_quest();
                }
            }
            "30386-04.htm" => {
                if ctx.is_cond(2) && ctx.quest_items_count(FEATHER_ORNAMENT) >= 100 {
                    ctx.set_cond(3, true);
                    ctx.take_items(FEATHER_ORNAMENT, 100);
                    ctx.give_items(TOOTH_OF_TOTEM, 1);
                }
            }
            "30034-02a.htm" => {
                if ctx.is_cond(3) && ctx.has_quest_items(&[TOOTH_OF_TOTEM]) {
                    htmltext = "30034-02.htm".into();
                    ctx.set_cond(4, true);
                    ctx.take_items(TOOTH_OF_TOTEM, -1);
                    ctx.give_items(LETTER_OF_IRIS, 1);
                }
            }
            "30344-02a.htm" => {
                if ctx.is_cond(4) && ctx.has_quest_items(&[LETTER_OF_IRIS]) {
                    htmltext = "30344-02.htm".into();
                    ctx.set_cond(5, true);
                    ctx.take_items(LETTER_OF_IRIS, -1);
                    ctx.give_items(LETTER_OF_ROHMER, 1);
                }
            }
            "30034-04a.htm" => {
                if ctx.is_cond(5) && ctx.has_quest_items(&[LETTER_OF_ROHMER]) {
                    htmltext = "30034-04.htm".into();
                    ctx.set_cond(6, true);
                    ctx.take_items(LETTER_OF_ROHMER, -1);
                }
            }
            "30034-06a.htm" => {
                if ctx.is_cond(7) && ctx.quest_items_count(TOOTH_OF_DRAGON) >= 50 {
                    let position = ctx.roll(REWARD.len() as i32) as usize;
                    htmltext = "30034-06.htm".into();
                    ctx.take_items(TOOTH_OF_DRAGON, 50);
                    ctx.give_items(REWARD[position][0], 1);
                    ctx.give_adena(i64::from(REWARD[position][1]), true);
                    ctx.exit_quest(false, true);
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
                htmltext = if ctx.player_level() < 19 {
                    "30386-01a.htm"
                } else {
                    "30386-01.htm"
                }
                .into();
            }
            state::STARTED => {
                let cond = ctx.cond();
                match ctx.npc_id {
                    LUIS => {
                        if cond == 1 {
                            htmltext = "30386-02a.htm".into();
                        } else if cond == 2 {
                            htmltext = "30386-03.htm".into();
                        } else if cond > 2 {
                            htmltext = "30386-03a.htm".into();
                        }
                    }
                    IRIS => {
                        if cond == 3 {
                            htmltext = "30034-01.htm".into();
                        } else if cond == 4 {
                            htmltext = "30034-02b.htm".into();
                        } else if cond == 5 {
                            htmltext = "30034-03.htm".into();
                        } else if cond == 6 {
                            htmltext = "30034-05a.htm".into();
                        } else if cond == 7 {
                            htmltext = "30034-05.htm".into();
                        }
                    }
                    ROHMER => {
                        if cond == 4 {
                            htmltext = "30344-01.htm".into();
                        } else if cond > 4 {
                            htmltext = "30344-03.htm".into();
                        }
                    }
                    _ => {}
                }
            }
            state::COMPLETED => {
                htmltext = ctx.already_completed_html();
            }
            _ => {}
        }

        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let npc_id = ctx.npc_id;
        let Some(&(_, droplist)) = DROPLIST.iter().find(|(id, _)| *id == npc_id) else {
            return;
        };
        if let Some(member) = ctx.random_party_member_where(|ctx| ctx.is_cond(droplist[0])) {
            ctx.retarget(member);
            let item_id = droplist[1];
            let amount = i64::from(droplist[2]);
            let chance = droplist[3];
            if ctx.roll(1_000_000) < chance {
                ctx.give_items(item_id, 1);
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
                if ctx.quest_items_count(item_id) >= amount {
                    ctx.set_cond(droplist[0] + 1, true);
                }
            }
        }
    }
}
