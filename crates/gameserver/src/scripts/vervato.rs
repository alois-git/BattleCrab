//! CT_0 `ai/areas/PrimevalIsle/Vervato`: for 200,000 adena Vervato brings
//! the bodies of the payer's dead party members in his map region to his
//! hut, one summoning at a time.

use crate::game_loop::quests::{QuestCtx, QuestScript};

const VERVATO: i32 = 32104;
const CORPSE_REVIVAL_SKILL: i32 = 5121;
const FEE_ADENA: i64 = 200_000;
const ADENA: i32 = 57;
const CORPSE_LOCATION: (i32, i32, i32) = (11320, -23504, -3640);
const DONE_PAGE_DELAY_MS: u64 = 3000;

pub struct Vervato;

impl QuestScript for Vervato {
    fn id(&self) -> i32 {
        -1
    }
    fn name(&self) -> &'static str {
        "Vervato"
    }
    fn html_dir(&self) -> &'static str {
        "ai/areas/PrimevalIsle/Vervato"
    }
    fn start_npcs(&self) -> &[i32] {
        &[VERVATO]
    }
    fn talk_npcs(&self) -> &[i32] {
        &[VERVATO]
    }
    fn first_talk_npcs(&self) -> &[i32] {
        &[VERVATO]
    }

    fn on_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        None
    }

    fn on_first_talk(&self, _ctx: &mut QuestCtx) -> Option<String> {
        Some(format!("{VERVATO}.html"))
    }

    fn on_event(&self, ctx: &mut QuestCtx, event: &str) -> Option<String> {
        if event != "SUMMON" || ctx.npc == 0 || ctx.player == 0 {
            return None;
        }
        let has_a_corpse =
            party_corpses(ctx, ctx.player).is_some_and(|corpses| !corpses.is_empty());
        if !has_a_corpse {
            return Some("32104-02.html".into());
        }
        // The script value holds the payer until the result page is shown.
        if ctx.npc_script_value() != 0 {
            return Some("32104-05.html".into());
        }
        if ctx.quest_items_count(ADENA) < FEE_ADENA {
            return Some("32104-03.html".into());
        }
        ctx.take_items(ADENA, FEE_ADENA);
        ctx.set_npc_script_value(ctx.player);
        ctx.npc_cast(ctx.npc, ctx.npc, CORPSE_REVIVAL_SKILL, 1);
        let hit_time_ms = ctx
            .world
            .data
            .skill_data
            .get(CORPSE_REVIVAL_SKILL, 1)
            .map_or(0, |skill| skill.hit_time);
        ctx.start_script_timer("CORPSES", hit_time_ms.max(0) as u64, ctx.npc, 0, false);
        None
    }

    fn on_timer(&self, ctx: &mut QuestCtx, name: &str) {
        let payer = ctx.online_player(ctx.npc_script_value());
        match name {
            "CORPSES" => {
                let corpses = payer
                    .and_then(|payer| party_corpses(ctx, payer))
                    .unwrap_or_default();
                let (x, y, z) = CORPSE_LOCATION;
                for corpse in corpses {
                    crate::game_loop::combat::death::teleport_player(ctx.world, corpse, x, y, z);
                }
                ctx.start_script_timer("DONE", DONE_PAGE_DELAY_MS, ctx.npc, 0, false);
            }
            "DONE" => {
                ctx.set_npc_script_value(0);
                if let Some(payer) = payer {
                    ctx.player = payer;
                    ctx.client_id =
                        crate::game_loop::helpers::client_for_player(ctx.world, payer).unwrap_or(0);
                    ctx.show_result("32104-04.html");
                }
            }
            _ => {}
        }
    }
}

/// The dead, online party members of `player` outside instances and in
/// Vervato's map region; `None` without a party.
fn party_corpses(ctx: &QuestCtx, player: i32) -> Option<Vec<i32>> {
    let members = ctx.party_members_of(player)?;
    let world = &*ctx.world;
    let map_region_of = |oid: i32| {
        world
            .objects
            .get_component::<crate::model::components::space::Position>(&oid)
            .and_then(|pos| world.data.map_region.region_at(pos.x, pos.y))
            .map(|region| region.name.as_str())
    };
    let vervato_region = map_region_of(ctx.npc);
    let corpses = members
        .into_iter()
        .filter(|&member| {
            crate::game_loop::helpers::is_dead(world, member)
                && crate::game_loop::helpers::client_for_player(world, member).is_some()
                && crate::game_loop::helpers::instance_of(world, member) == 0
                && map_region_of(member) == vervato_region
        })
        .collect();
    Some(corpses)
}
