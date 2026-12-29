//! Quest 508: A Clan's Reputation.
//!
//! The leader of a clan of level 5 or higher picks one of eight raid bosses from Sir Eric
//! Rodemai (`raid` variable, 1 to 8). When a clan member kills that boss with the leader
//! nearby, the leader gets its trophy, which is worth clan reputation.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const SIR_ERIC_RODEMAI: i32 = 30868;
// Raid bosses
const FLAMESTONE_GIANT: i32 = 25524;
const PALIBATI_QUEEN_THEMIS: i32 = 25252;
const HEKATON_PRIME: i32 = 25140;
const GARGOYLE_LORD_TIPHON: i32 = 25255;
const LAST_LESSER_GIANT_GLAKI: i32 = 25245;
const RAHHA: i32 = 25051;
const KERNONS_FAITHFUL_SERVANT_KELONE: i32 = 25263;
const PALATANOS_OF_HORRIFIC_POWER: i32 = 25249;
// Items
const NUCLEUS_OF_FLAMESTONE_GIANT: i32 = 8494;
const THEMIS_SCALE: i32 = 8277;
const NUCLEUS_OF_HEKATON_PRIME: i32 = 8279;
const TIPHON_SHARD: i32 = 8280;
const GLAKIS_NUCLEUS: i32 = 8281;
const RAHHAS_FANG: i32 = 8282;
const SEKINAS_SCALE: i32 = 8276;
const VERMILION_SHARD: i32 = 8278;

/// One of the eight choices: the raid boss, its trophy, the reputation it
/// gives, and the boss's location for the radar.
struct RaidChoice {
    boss: i32,
    trophy: i32,
    /// Lowest and highest, one at random.
    clan_points: (i32, i32),
    radar: (i32, i32, i32),
}

/// In the order of `30868-0c.htm`.
const RAIDS: [RaidChoice; 8] = [
    RaidChoice {
        boss: PALIBATI_QUEEN_THEMIS,
        trophy: THEMIS_SCALE,
        clan_points: (65, 100),
        radar: (192346, 21528, -3648),
    },
    RaidChoice {
        boss: HEKATON_PRIME,
        trophy: NUCLEUS_OF_HEKATON_PRIME,
        clan_points: (40, 75),
        radar: (191979, 54902, -7658),
    },
    RaidChoice {
        boss: GARGOYLE_LORD_TIPHON,
        trophy: TIPHON_SHARD,
        clan_points: (30, 65),
        radar: (170038, -26236, -3824),
    },
    RaidChoice {
        boss: LAST_LESSER_GIANT_GLAKI,
        trophy: GLAKIS_NUCLEUS,
        clan_points: (105, 140),
        radar: (171762, 55028, -5992),
    },
    RaidChoice {
        boss: RAHHA,
        trophy: RAHHAS_FANG,
        clan_points: (40, 75),
        radar: (117232, -9476, -3320),
    },
    RaidChoice {
        boss: FLAMESTONE_GIANT,
        trophy: NUCLEUS_OF_FLAMESTONE_GIANT,
        clan_points: (60, 95),
        radar: (144218, -5816, -4722),
    },
    RaidChoice {
        boss: KERNONS_FAITHFUL_SERVANT_KELONE,
        trophy: SEKINAS_SCALE,
        clan_points: (200, 200),
        radar: (144400, -28192, -1920),
    },
    RaidChoice {
        boss: PALATANOS_OF_HORRIFIC_POWER,
        trophy: VERMILION_SHARD,
        clan_points: (250, 250),
        radar: (147104, -20560, -3377),
    },
];

/// The boss chosen in the `raid` variable, which counts from 1.
fn chosen_raid(ctx: &QuestCtx) -> Option<&'static RaidChoice> {
    usize::try_from(ctx.get_int("raid") - 1)
        .ok()
        .and_then(|i| RAIDS.get(i))
}

pub struct Q00508AClansReputation;

impl QuestScript for Q00508AClansReputation {
    fn id(&self) -> i32 {
        508
    }

    fn name(&self) -> &'static str {
        "Q00508_AClansReputation"
    }

    fn description(&self) -> &'static str {
        "A Clan's Reputation"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00508_AClansReputation"
    }

    fn start_npcs(&self) -> &[i32] {
        &[SIR_ERIC_RODEMAI]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[SIR_ERIC_RODEMAI]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[
            FLAMESTONE_GIANT,
            PALIBATI_QUEEN_THEMIS,
            HEKATON_PRIME,
            GARGOYLE_LORD_TIPHON,
            LAST_LESSER_GIANT_GLAKI,
            RAHHA,
            KERNONS_FAITHFUL_SERVANT_KELONE,
            PALATANOS_OF_HORRIFIC_POWER,
        ]
    }

    fn quest_items(&self) -> &[i32] {
        &[
            THEMIS_SCALE,
            NUCLEUS_OF_HEKATON_PRIME,
            TIPHON_SHARD,
            GLAKIS_NUCLEUS,
            RAHHAS_FANG,
            NUCLEUS_OF_FLAMESTONE_GIANT,
            SEKINAS_SCALE,
            VERMILION_SHARD,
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
            && ctx.clan_level() >= 5
        {
            ctx.set_var("raid", event);
            htmltext = format!("30868-{event}.htm");
            let (x, y, z) = RAIDS[n - 1].radar;
            if x + y + z > 0 {
                ctx.add_radar(x, y, z);
            }
            ctx.start_quest();
        } else if event == "30868-9.htm" && ctx.is_started() {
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
                    htmltext = "30868-0a.htm".into();
                } else if ctx.clan_level() < 5 {
                    ctx.exit_quest(true, false);
                    htmltext = "30868-0b.htm".into();
                } else {
                    htmltext = "30868-0c.htm".into();
                }
            }
            state::STARTED => {
                let raid = ctx.get_int("raid");
                if ctx.is_cond(1)
                    && let Some(choice) = chosen_raid(ctx)
                {
                    let count = ctx.quest_items_count(choice.trophy);
                    if count == 0 {
                        htmltext = format!("30868-{raid}a.htm");
                    } else if count == 1 {
                        htmltext = format!("30868-{raid}b.htm");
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
