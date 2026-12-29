//! Ivan (Q651), Tantan (Q652) and Suki (Q653): whoever is helped leaves and comes back
//! about an hour later at one of several places (the aCis spawn lines).

use crate::game_loop::quests::QuestCtx;

const LEAVES: &str = "runaway_leaves";
const RETURNS: &str = "runaway_returns";
const MINUTE_MS: i32 = 60_000;
const AWAY_MS: i32 = 60 * MINUTE_MS;

pub struct Runaway {
    pub npc_id: i32,
    /// How long the escape can be watched.
    pub escape_ms: u64,
    /// The hour away is this much longer or shorter.
    pub away_spread_minutes: i32,
    pub places: &'static [(i32, i32, i32)],
}

impl Runaway {
    pub fn appear(&self, ctx: &mut QuestCtx) {
        let (x, y, z) = self.places[ctx.roll(self.places.len() as i32) as usize];
        ctx.add_spawn(self.npc_id, x, y, z, 0, false, 0);
    }

    /// Somebody has helped already, a second helper would pay for nothing.
    pub fn is_leaving(&self, ctx: &QuestCtx) -> bool {
        ctx.has_script_timer(LEAVES, ctx.npc, 0)
    }

    pub fn leave(&self, ctx: &mut QuestCtx) {
        let npc = ctx.npc;
        ctx.start_script_timer(LEAVES, self.escape_ms, npc, 0, false);
    }

    pub fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        match name {
            LEAVES => {
                ctx.delete_npc();
                let spread = self.away_spread_minutes * MINUTE_MS;
                let away_ms = ctx.roll_range(AWAY_MS - spread, AWAY_MS + spread);
                ctx.start_script_timer(RETURNS, away_ms as u64, 0, 0, false);
            }
            RETURNS => self.appear(ctx),
            _ => {}
        }
    }
}
