//! A Clan's Reputation (510) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00510_AClansPrestige/Q00510_AClansPrestige.java`.
//!
//! A clan leader of a level-5+ clan collects claws from the Imperial Tomb
//! monsters (any clan member's kill counts while the leader is near) and
//! trades them with Valdis for 100 reputation each.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

// NPC
const VALDIS: i32 = 31331;
// Quest Item
const CLAW: i32 = 8767;
/// Reputation per claw.
const CLAN_POINTS_REWARD: i32 = 100;

pub struct Q00510AClansPrestige;

impl QuestScript for Q00510AClansPrestige {
    fn id(&self) -> i32 {
        510
    }

    fn name(&self) -> &'static str {
        "Q00510_AClansPrestige"
    }

    fn description(&self) -> &'static str {
        "A Clan's Reputation"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00510_AClansPrestige"
    }

    fn start_npcs(&self) -> &[i32] {
        &[VALDIS]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[VALDIS]
    }

    fn kill_npcs(&self) -> &[i32] {
        &[22215, 22216, 22217]
    }

    fn quest_items(&self) -> &[i32] {
        &[CLAW]
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !ctx.has_qs() {
            return Some(event.to_string());
        }
        if event == "31331-3.htm" && ctx.is_created() && ctx.is_clan_leader() && ctx.clan_level() >= 5 {
            ctx.start_quest();
        } else if event == "31331-6.htm" && ctx.is_started() {
            ctx.exit_quest(true, true);
        }
        Some(event.to_string())
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                if !ctx.is_clan_leader() || ctx.clan_level() < 5 {
                    ctx.exit_quest(true, false);
                    htmltext = "31331-0.htm".into();
                } else {
                    htmltext = "31331-1.htm".into();
                }
            }
            state::STARTED => {
                if ctx.is_cond(1) {
                    let count = ctx.quest_items_count(CLAW);
                    if count > 0 {
                        let reward = CLAN_POINTS_REWARD.saturating_mul(i32::try_from(count).unwrap_or(i32::MAX));
                        ctx.take_items(CLAW, -1);
                        ctx.add_clan_quest_reputation(reward);
                        htmltext = "31331-7.htm".into();
                    } else {
                        htmltext = "31331-4.htm".into();
                    }
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        // `getClanLeaderQuestState` already requires the leader within
        // `AltPartyRange` of the monster, which is Java's second check too.
        let Some(leader) = ctx.clan_leader_quest_holder() else {
            return;
        };
        let killer = ctx.retarget(leader);
        if ctx.has_qs() && ctx.is_started() {
            ctx.give_items(CLAW, 1);
            ctx.play_sound(QuestSound::ITEMSOUND_QUEST_MIDDLE);
        }
        ctx.retarget(killer);
    }
}
