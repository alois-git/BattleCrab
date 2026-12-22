//! CT_0 `ai/others/CastleCourtMagician`: the court magician of each castle.
//! For the owning clan he trades ten Knight's Epaulettes for a talisman and
//! sends members to their leader while the leader holds a Clan Gate. CT_0's
//! datapack has neither the epaulettes nor the talismans, so the trade never
//! happens.

use crate::game_loop::quests::{QuestCtx, QuestScript};

const COURT_MAGICIANS: [i32; 9] = [
    35648, 35649, 35650, 35651, 35652, 35653, 35654, 35655, 35656,
];

const CLAN_GATE: i32 = 3632;
const DISPLAY_CLAN_GATE: i32 = 5109;

const EPAULETTE: i32 = 9912;
const EPAULETTES_PER_TALISMAN: i64 = 10;

/// Five percent: one of four.
const RAREST_TALISMANS: [(i32, i32); 4] = [(25, 9931), (50, 9932), (75, 10416), (i32::MAX, 10417)];
/// Ten percent: one of five.
const RARE_TALISMANS: [(i32, i32); 5] = [
    (20, 9917),
    (40, 9918),
    (60, 9928),
    (80, 9929),
    (i32::MAX, 9920),
];
/// Fifteen percent: one of eight.
const UNCOMMON_TALISMANS: [(i32, i32); 8] = [
    (12, 9916),
    (25, 9923),
    (37, 9924),
    (50, 9925),
    (62, 9926),
    (75, 9927),
    (87, 10518),
    (i32::MAX, 10424),
];
const COMMON_TALISMANS: [i32; 43] = [
    9914, 9915, 9920, 9921, 9922, 9933, 9934, 9935, 9936, 9937, 9938, 9939, 9940, 9941, 9942, 9943,
    9944, 9945, 9946, 9947, 9948, 9949, 9950, 9952, 9953, 9954, 9955, 9956, 9957, 9958, 9959, 9960,
    9961, 9962, 9963, 9964, 9965, 10418, 10420, 10519, 10422, 10423, 10419,
];
const WHITE_FIRE: i32 = 10421;

pub struct CastleCourtMagician;

impl QuestScript for CastleCourtMagician {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "CastleCourtMagician"
    }
    fn html_dir(&self) -> &'static str {
        "ai/others/CastleCourtMagician"
    }
    fn start_npcs(&self) -> &[i32] {
        &COURT_MAGICIANS
    }
    fn talk_npcs(&self) -> &[i32] {
        &COURT_MAGICIANS
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &COURT_MAGICIANS
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        Some(
            if is_owning_clan(ctx) {
                "courtmagician.html"
            } else {
                "courtmagician-01.html"
            }
            .into(),
        )
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if !is_owning_clan(ctx) {
            return Some("courtmagician-01.html".into());
        }
        match event {
            "courtmagician.html" | "courtmagician-03.html" => Some(event.into()),
            "giveTalisman" => give_talisman(ctx).map(String::from),
            // CT_0 leaves the squad skill list commented out.
            "squadSkill" => Some("courtmagician-05.html".into()),
            "clanTeleport" => clan_teleport(ctx).map(String::from),
            _ => None,
        }
    }
}

fn is_owning_clan(ctx: &QuestCtx) -> bool {
    let Some(clan_id) = ctx.player_clan_id() else {
        return false;
    };
    let Some((x, y, z)) = ctx.npc_xyz(ctx.npc) else {
        return false;
    };
    ctx.world
        .data
        .zone_data
        .nearest_castle_at(x, y, z)
        .and_then(|castle_id| crate::game_loop::siege::owner_clan_id_opt(ctx.world, castle_id))
        == Some(clan_id)
}

fn give_talisman(ctx: &mut QuestCtx) -> Option<&'static str> {
    if ctx.quest_items_count(EPAULETTE) < EPAULETTES_PER_TALISMAN {
        return Some("courtmagician-06.html");
    }
    let item_count = ctx
        .world
        .objects
        .get_component::<crate::model::inventory::Inventory>(&ctx.player)
        .map_or(0, |inventory| inventory.items().len());
    if item_count as i32 == crate::game_loop::stats::weight::inventory_limit(ctx.world, ctx.player)
    {
        ctx.send_sm(crate::network::server_packets::sm_ids::YOUR_INVENTORY_IS_FULL);
        return None;
    }
    let talisman = draw_talisman(ctx);
    ctx.take_items(EPAULETTE, EPAULETTES_PER_TALISMAN);
    ctx.give_items(talisman, 1);
    Some("courtmagician-04.html")
}

fn draw_talisman(ctx: &QuestCtx) -> i32 {
    let pick = |table: &[(i32, i32)], roll: i32| {
        table
            .iter()
            .find(|&&(up_to, _)| roll <= up_to)
            .map_or(0, |&(_, id)| id)
    };
    let category = ctx.roll(100);
    if category <= 5 {
        pick(&RAREST_TALISMANS, ctx.roll(100))
    } else if category <= 15 {
        pick(&RARE_TALISMANS, ctx.roll(100))
    } else if category <= 30 {
        pick(&UNCOMMON_TALISMANS, ctx.roll(100))
    } else {
        let index = ctx.roll(46) as usize;
        COMMON_TALISMANS.get(index).copied().unwrap_or(WHITE_FIRE)
    }
}

fn clan_teleport(ctx: &mut QuestCtx) -> Option<&'static str> {
    let leader = ctx
        .player_clan_id()
        .and_then(|clan_id| ctx.world.clans.get(&clan_id))
        .map(|clan| clan.leader_id)
        .filter(|&leader| {
            crate::game_loop::helpers::client_for_player(ctx.world, leader).is_some()
        });
    let Some(leader) = leader.filter(|&leader| ctx.is_affected_by_skill(leader, CLAN_GATE)) else {
        return Some("courtmagician-02.html");
    };
    if leader == ctx.player {
        return None;
    }
    if let Some((message, params)) =
        crate::game_loop::skills::effects::summoning::check_summon_target_status(
            ctx.world, ctx.player, leader,
        )
    {
        if let Some(leader_client) = crate::game_loop::helpers::client_for_player(ctx.world, leader)
        {
            crate::game_loop::helpers::send_sm_to_client(
                ctx.world,
                leader_client,
                message,
                &params,
            );
        }
        return None;
    }
    ctx.npc_cast(ctx.npc, ctx.player, DISPLAY_CLAN_GATE, 1);
    if let Some((x, y, z)) = ctx.npc_xyz(leader) {
        let offset = ctx.world.cfg.character.max_offset_on_teleport;
        crate::game_loop::combat::death::teleport_player_within(
            ctx.world,
            ctx.player,
            (x, y, z),
            offset,
        );
    }
    None
}
