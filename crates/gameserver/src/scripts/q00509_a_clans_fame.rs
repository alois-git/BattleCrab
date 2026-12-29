//! Quest 509: The Clan's Prestige.
//!
//! Valdis gives this quest to leaders of clans of level 6 or higher. The leader picks one
//! of six raid bosses (`raid` variable, 1 to 6). When a clan member kills that boss with
//! the leader nearby, the leader gets its trophy, which is worth clan reputation.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const VALDIS: i32 = 31331;
// Raid bosses
const DAIMON_THE_WHITE_EYED: i32 = 25290;
const HESTIA_GUARDIAN_DEITY: i32 = 25293;
const PLAGUE_GOLEM: i32 = 25523;
const DEMONS_AGENT_FALSTON: i32 = 25322;
const QUEEN_SHYEED: i32 = 25514;
const FLAMESTONE_GIANT: i32 = 25524;
// Items
const DAIMONS_EYES: i32 = 8489;
const HESTIAS_FAIRY_STONE: i32 = 8490;
const NUCLEUS_OF_LESSER_GOLEM: i32 = 8491;
const FALSTON_FANG: i32 = 8492;
const SHAIDS_TALON: i32 = 8493;
const NUCLEUS_OF_FLAMESTONE_GIANT: i32 = 8494;

/// One of the six choices: the raid boss, its trophy, the reputation it
/// gives, and the boss's location for the radar.
struct RaidChoice {
    boss: i32,
    trophy: i32,
    /// Lowest and highest, one at random.
    clan_points: (i32, i32),
    radar: (i32, i32, i32),
}

/// In the order of `31331-0c.htm`.
const RAIDS: [RaidChoice; 6] = [
    RaidChoice {
        boss: DAIMON_THE_WHITE_EYED,
        trophy: DAIMONS_EYES,
        clan_points: (180, 215),
        radar: (186320, -43904, -3175),
    },
    RaidChoice {
        boss: HESTIA_GUARDIAN_DEITY,
        trophy: HESTIAS_FAIRY_STONE,
        clan_points: (430, 465),
        radar: (134672, -115600, -1216),
    },
    RaidChoice {
        boss: PLAGUE_GOLEM,
        trophy: NUCLEUS_OF_LESSER_GOLEM,
        clan_points: (380, 415),
        radar: (170000, -59900, -3848),
    },
    RaidChoice {
        boss: DEMONS_AGENT_FALSTON,
        trophy: FALSTON_FANG,
        clan_points: (220, 255),
        radar: (93296, -75104, -1824),
    },
    RaidChoice {
        boss: QUEEN_SHYEED,
        trophy: SHAIDS_TALON,
        clan_points: (130, 165),
        radar: (79635, -55612, -5980),
    },
    RaidChoice {
        boss: FLAMESTONE_GIANT,
        trophy: NUCLEUS_OF_FLAMESTONE_GIANT,
        clan_points: (250, 250),
        radar: (144218, -5816, -4722),
    },
];

/// The boss chosen in the `raid` variable, which counts from 1.
fn chosen_raid(ctx: &QuestCtx) -> Option<&'static RaidChoice> {
    usize::try_from(ctx.get_int("raid") - 1)
        .ok()
        .and_then(|i| RAIDS.get(i))
}

pub struct Q00509AClansFame;

impl QuestScript for Q00509AClansFame {
    fn id(&self) -> i32 {
        509
    }

    fn name(&self) -> &'static str {
        "Q00509_AClansFame"
    }

    fn description(&self) -> &'static str {
        "The Clan's Prestige"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00509_AClansFame"
    }

    fn start_npcs(&self) -> &[i32] {
        &[VALDIS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[VALDIS]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            DAIMON_THE_WHITE_EYED,
            HESTIA_GUARDIAN_DEITY,
            PLAGUE_GOLEM,
            DEMONS_AGENT_FALSTON,
            QUEEN_SHYEED,
            FLAMESTONE_GIANT,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            DAIMONS_EYES,
            HESTIAS_FAIRY_STONE,
            NUCLEUS_OF_LESSER_GOLEM,
            FALSTON_FANG,
            SHAIDS_TALON,
            NUCLEUS_OF_FLAMESTONE_GIANT,
        ]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        let mut htmltext = event.to_string();
        if !ctx.has_qs() {
            return Some(htmltext);
        }

        let choice = event
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=RAIDS.len()).contains(n));
        if let Some(n) = choice
            && ctx.is_clan_leader()
            && ctx.clan_level() >= 6
        {
            ctx.set_var("raid", event);
            htmltext = format!("31331-{event}.htm");
            let (x, y, z) = RAIDS[n - 1].radar;
            if x + y + z > 0 {
                ctx.add_radar(x, y, z);
            }
            ctx.start_quest();
        } else if event == "31331-7.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(htmltext)
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                if !ctx.is_clan_leader() {
                    ctx.exit_quest(true, false);
                    htmltext = "31331-0a.htm".into();
                } else if ctx.clan_level() < 6 {
                    ctx.exit_quest(true, false);
                    htmltext = "31331-0b.htm".into();
                } else {
                    htmltext = "31331-0c.htm".into();
                }
            }
            state::STARTED => {
                let raid = ctx.get_int("raid");
                if ctx.is_cond(1)
                    && let Some(choice) = chosen_raid(ctx)
                {
                    let count = ctx.quest_items_count(choice.trophy);
                    if count == 0 {
                        htmltext = format!("31331-{raid}a.htm");
                    } else if count == 1 {
                        htmltext = format!("31331-{raid}b.htm");
                        ctx.take_items(choice.trophy, 1);
                        let (lowest, highest) = choice.clan_points;
                        let points = ctx.roll_range(lowest, highest);
                        ctx.add_clan_quest_reputation(points);
                    }
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        // The leader is already known to be within `AltPartyRange` of the boss.
        let Some(leader) = ctx.clan_leader_quest_holder() else {
            return;
        };
        let killer = ctx.retarget(leader);
        if ctx.has_qs()
            && ctx.is_started()
            && let Some(choice) = chosen_raid(ctx)
            && choice.boss == ctx.npc_id
            && !ctx.has_quest_items(&[choice.trophy])
        {
            ctx.give_items(choice.trophy, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
        }
        ctx.retarget(killer);
    }
}
