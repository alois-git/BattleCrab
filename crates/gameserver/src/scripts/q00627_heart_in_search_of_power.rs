//! Heart in Search of Power (627) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00627_HeartInSearchOfPower/Q00627_HeartInSearchOfPower.java`.
//!
//! Kept CT_0 quirk: choosing a reward without the Gem of Saints serves
//! `31518-7.htm`, a file CT_0 does not ship (as in Java). The gem is a quest
//! item given at cond 4, so only a player who lost it meets that page.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPCs
const NECROMANCER: i32 = 31518;
const ENFEUX: i32 = 31519;
// Items
const SEAL_OF_LIGHT: i32 = 7170;
const BEAD_OF_OBEDIENCE: i32 = 7171;
const GEM_OF_SAINTS: i32 = 7172;
const MIN_LEVEL: i32 = 60;
/// Reward bypass, item (0 = none), count, adena.
const REWARDS: [(&str, i32, i64, i64); 5] = [
    ("adena", 0, 0, 100000),
    ("asofe", 4043, 13, 6400),
    ("thon", 4044, 13, 6400),
    ("enria", 4042, 6, 13600),
    ("mold", 4041, 3, 17200),
];
/// Monster and its drop chance of 1,000,000.
const CHANCES: [(i32, i32); 14] = [
    (21520, 550000),
    (21523, 584000),
    (21524, 621000),
    (21525, 621000),
    (21526, 606000),
    (21529, 625000),
    (21530, 578000),
    (21531, 690000),
    (21532, 671000),
    (21535, 693000),
    (21536, 615000),
    (21539, 762000),
    (21540, 762000),
    (21658, 690000),
];
const KILL_NPCS: [i32; 14] = {
    let mut ids = [0; 14];
    let mut i = 0;
    while i < ids.len() {
        ids[i] = CHANCES[i].0;
        i += 1;
    }
    ids
};

fn chance_of(npc_id: i32) -> i32 {
    CHANCES.iter().find(|c| c.0 == npc_id).map_or(0, |c| c.1)
}

pub struct Q00627HeartInSearchOfPower;

impl QuestScript for Q00627HeartInSearchOfPower {
    fn id(&self) -> i32 {
        627
    }

    fn name(&self) -> &'static str {
        "Q00627_HeartInSearchOfPower"
    }

    fn description(&self) -> &'static str {
        "Heart in Search of Power"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00627_HeartInSearchOfPower"
    }

    fn start_npcs(&self) -> &[i32] {
        &[NECROMANCER]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[NECROMANCER, ENFEUX]
    }

    fn kill_npcs(&self) -> &[i32] {
        &KILL_NPCS
    }

    fn quest_items(&self) -> &[i32] {
        &[BEAD_OF_OBEDIENCE]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }
        let reward = REWARDS.iter().find(|r| r.0 == event).copied();
        if event == "31518-01.htm" && ctx.is_created() && ctx.player_level() >= MIN_LEVEL {
            ctx.start_quest();
        } else if event == "31518-03.htm" {
            if !ctx.is_cond(2) {
                return None;
            }
            if ctx.quest_items_count(BEAD_OF_OBEDIENCE) >= 300 {
                ctx.set_cond(3, true);
                ctx.take_items(BEAD_OF_OBEDIENCE, -1);
                ctx.give_items(SEAL_OF_LIGHT, 1);
            } else {
                ctx.set_cond(1, false);
                ctx.take_items(BEAD_OF_OBEDIENCE, -1);
                htmltext = "31518-03a.htm".into();
            }
        } else if event == "31519-01.htm" {
            if ctx.quest_items_count(SEAL_OF_LIGHT) >= 1 {
                ctx.set_cond(4, true);
                ctx.take_items(SEAL_OF_LIGHT, -1);
                ctx.give_items(GEM_OF_SAINTS, 1);
            }
        } else if let Some((_, item, count, adena)) = reward
            && ctx.is_cond(4)
        {
            if ctx.quest_items_count(GEM_OF_SAINTS) >= 1 {
                htmltext = "31518-07.htm".into();
                ctx.take_items(GEM_OF_SAINTS, -1);
                if item > 0 {
                    ctx.give_items(item, count);
                }
                ctx.give_adena(adena, true);
                ctx.exit_quest(true, true);
            } else {
                htmltext = "31518-7.htm".into();
            }
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => htmltext = if ctx.player_level() < MIN_LEVEL { "31518-00a.htm" } else { "31518-00.htm" }.into(),
            state::STARTED => {
                let cond = ctx.cond();
                match (ctx.npc_id, cond) {
                    (NECROMANCER, 1) => htmltext = "31518-01a.htm".into(),
                    (NECROMANCER, 2) => htmltext = "31518-02.htm".into(),
                    (NECROMANCER, 3) => htmltext = "31518-04.htm".into(),
                    (NECROMANCER, 4) => htmltext = "31518-05.htm".into(),
                    (ENFEUX, 3) => htmltext = "31519-00.htm".into(),
                    (ENFEUX, 4) => htmltext = "31519-02.htm".into(),
                    _ => {}
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        let Some(member) = ctx.random_party_member_where(|ctx| ctx.is_cond(1)) else {
            return;
        };
        ctx.retarget(member);
        if ctx.roll(1_000_000) < chance_of(ctx.npc_id) {
            ctx.give_items(BEAD_OF_OBEDIENCE, 1);
            if ctx.quest_items_count(BEAD_OF_OBEDIENCE) < 300 {
                ctx.play_sound(QuestSound::ITEMSOUND_QUEST_ITEMGET);
            } else {
                ctx.set_cond(2, true);
            }
        }
    }
}
