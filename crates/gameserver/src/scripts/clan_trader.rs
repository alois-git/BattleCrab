//! Clan Trader AI — CT_0 port of
//! `dist/game/data/scripts/ai/others/ClanTrader/ClanTrader.java`.
//!
//! Mulia (32024) and Ilia (32025) turn Blood Alliances, Blood Oaths and
//! Knight's Epaulettes into clan reputation for a level 5+ clan. CT_0 ships
//! none of those three items, so the exchanges always refuse.

use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::network::server_packets::sm_ids;

const CLAN_TRADER: [i32; 2] = [32024, 32025];
const BLOOD_ALLIANCE: i32 = 9911;
const BLOOD_ALLIANCE_COUNT: i64 = 1;
const BLOOD_OATH: i32 = 9910;
const BLOOD_OATH_COUNT: i64 = 10;
const KNIGHTS_EPAULETTE: i32 = 9912;
const KNIGHTS_EPAULETTE_COUNT: i64 = 100;
/// `ClanAccess.MEMBER_FAME.getMask()`.
const MEMBER_FAME: i32 = 1 << 9;

pub struct ClanTrader;

fn give_reputation(ctx: &mut QuestCtx, points: i32, item: i32, count: i64) -> String {
    let npc_id = ctx.npc_id;
    if ctx.quest_items_count(item) >= count {
        ctx.take_items(item, count);
        if let Some(clan_id) = ctx.player_clan_id() {
            crate::game_loop::clans::add_clan_reputation(ctx.world, clan_id, points);
        }
        ctx.send_sm_int(sm_ids::YOUR_CLAN_HAS_ADDED_1S_POINTS_TO_ITS_CLAN_REPUTATION_SCORE, points);
        return format!("{npc_id}-04.html");
    }
    format!("{npc_id}-03.html")
}

impl QuestScript for ClanTrader {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "ClanTrader"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/ClanTrader"
    }
    fn start_npcs(&self) -> &[i32] {
        &CLAN_TRADER
    }
    fn talk_npcs(&self) -> &[i32] {
        &CLAN_TRADER
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &CLAN_TRADER
    }
    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        // Java dereferences `getClan()`; a clanless player's link just fails.
        ctx.player_clan_id()?;
        let feature = &ctx.world.cfg.feature;
        let (ba, bo, ke) = (feature.blood_alliance_points, feature.blood_oath_points, feature.knights_epaulette_points);
        match event {
            "32024.html" | "32024-02.html" | "32025.html" | "32025-02.html" => Some(event.to_string()),
            "repinfo" => {
                let suffix = if ctx.clan_level() > 4 { "-02.html" } else { "-05.html" };
                Some(format!("{}{suffix}", ctx.npc_id))
            }
            "exchange-ba" => Some(give_reputation(ctx, ba, BLOOD_ALLIANCE, BLOOD_ALLIANCE_COUNT)),
            "exchange-bo" => Some(give_reputation(ctx, bo, BLOOD_OATH, BLOOD_OATH_COUNT)),
            "exchange-ke" => Some(give_reputation(ctx, ke, KNIGHTS_EPAULETTE, KNIGHTS_EPAULETTE_COUNT)),
            _ => None,
        }
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        if ctx.is_clan_leader() || ctx.has_clan_privilege(MEMBER_FAME) {
            Some(format!("{}.html", ctx.npc_id))
        } else {
            Some(format!("{}-01.html", ctx.npc_id))
        }
    }
}
