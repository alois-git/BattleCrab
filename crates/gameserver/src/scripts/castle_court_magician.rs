//! The court magician of each castle. He sends members of the owning clan to their leader
//! while the leader holds a Clan Gate.

use crate::game_loop::quests::{QuestCtx, QuestScript};

const COURT_MAGICIANS: [i32; 9] = [
    35648, 35649, 35650, 35651, 35652, 35653, 35654, 35655, 35656,
];

const CLAN_GATE: i32 = 3632;
const DISPLAY_CLAN_GATE: i32 = 5109;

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
            "courtmagician.html" => Some(event.into()),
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
