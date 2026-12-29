//! A Grand Plan for Taming Wild Beasts (655) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00655_AGrandPlanForTamingWildBeasts/Q00655_AGrandPlanForTamingWildBeasts.java`.
//!
//! The Wild Beast Reserve (clan hall 63) registration quest.
//!
//! Gap: this server has no clan-hall sieges yet, so registration is never
//! open and a qualifying clan leader always gets `35627-07.htm` (see Q504).

use crate::game_loop::hall_siege::flag_war::registration_open;
use crate::game_loop::quests::{QuestCtx, QuestScript};
use crate::geo::distance;
use crate::model::hall_siege::BEAST_FARM;
use crate::model::quest::state;
use crate::world::World;

// NPC
const MESSENGER: i32 = 35627;
// Items
const STONE: i32 = 8084;
const TRAINER_LICENSE: i32 = 8293;
const MIN_CLAN_LEVEL: i32 = 4;

/// When a clan member tames a beast, their leader gets a stone if they are near.
pub(crate) fn on_beast_tamed(world: &mut World, tamer: i32) {
    let leader = world
        .objects
        .get_component::<crate::model::Player>(&tamer)
        .and_then(|player| world.clans.get(&player.clan_id))
        .filter(|clan| clan.level >= MIN_CLAN_LEVEL)
        .map(|clan| clan.leader_id);
    let Some(leader) = leader.filter(|&l| distance::within_3d_collision(world, l, tamer, 2000.0))
    else {
        return;
    };
    let quest = Q00655AGrandPlanForTamingWildBeasts.name();
    let Some(mut ctx) = QuestCtx::for_player(world, leader, quest) else {
        return;
    };
    if ctx.is_cond(1) && ctx.quest_items_count(STONE) < 10 {
        ctx.give_items(STONE, 1);
    }
}

pub struct Q00655AGrandPlanForTamingWildBeasts;

impl QuestScript for Q00655AGrandPlanForTamingWildBeasts {
    fn id(&self) -> i32 {
        655
    }

    fn name(&self) -> &'static str {
        "Q00655_AGrandPlanForTamingWildBeasts"
    }

    fn description(&self) -> &'static str {
        "A Grand Plan for Taming Wild Beasts"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00655_AGrandPlanForTamingWildBeasts"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MESSENGER]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MESSENGER]
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();
        match ctx.state() {
            state::CREATED => {
                if ctx.player_clan_id().is_none() || !ctx.is_clan_leader() {
                    htmltext = "35627-05.htm".into();
                } else if ctx.clan_level() < MIN_CLAN_LEVEL {
                    htmltext = "35627-06.htm".into();
                } else if ctx.clan_owns_hall() {
                    htmltext = "35627-04.htm".into();
                } else if !registration_open(ctx.world, BEAST_FARM) {
                    htmltext = "35627-07.htm".into();
                } else {
                    htmltext = "35627-01.htm".into();
                    ctx.start_quest();
                }
            }
            state::STARTED => {
                if !registration_open(ctx.world, BEAST_FARM) {
                    htmltext = "35627-07.htm".into();
                    ctx.exit_quest(true, false);
                } else if ctx.quest_items_count(STONE) < 10 {
                    htmltext = "35627-02.htm".into();
                } else {
                    ctx.take_items(STONE, 10);
                    ctx.give_items(TRAINER_LICENSE, 1);
                    ctx.exit_quest(true, true);
                    htmltext = "35627-03.htm".into();
                }
            }
            _ => {}
        }
        Some(htmltext)
    }
}
