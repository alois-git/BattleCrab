//! Competition for the Bandit Stronghold (504) — CT_0 port of
//! `dist/game/data/scripts/quests/Q00504_CompetitionForTheBanditStronghold/Q00504_CompetitionForTheBanditStronghold.java`.
//!
//! The tryouts for the Bandit Stronghold clan-hall battle: in the hour before
//! the battle, a clan leader (level-4+ clan, no hall or castle) brings the
//! messenger 30 Tarlk amulets for a Trophy of Alliance.

use crate::game_loop::quests::{QuestCtx, QuestScript, QuestSound};
use crate::model::quest::state;

const MESSENGER: i32 = 35437;
const TARLK_AMULET: i32 = 4332;
const TROPHY_OF_ALLIANCE: i32 = 5009;
const CLAN_MIN_LEVEL: i32 = 4;
const MOBS: [i32; 5] = [20570, 20571, 20572, 20573, 20574];

/// What the quest reads from the Bandit Stronghold (siegable hall 35).
mod bandit_stronghold {
    use crate::game_loop::hall_siege::flag_war;
    use crate::model::hall_siege::BANDIT_STRONGHOLD;
    use crate::world::World;

    /// `isWaitingBattle()`: the hour before the battle.
    pub fn is_waiting_battle(world: &World) -> bool {
        world
            .hall_sieges
            .get(&BANDIT_STRONGHOLD)
            .is_some_and(|s| s.is_waiting_battle())
    }

    /// `getSiegeDate().getTime().toString()`.
    pub fn siege_date(world: &World) -> String {
        flag_war::java_date(next_siege_time(world))
    }

    /// `getNextSiegeTime()`.
    pub fn next_siege_time(world: &World) -> i64 {
        world
            .hall_sieges
            .get(&BANDIT_STRONGHOLD)
            .map_or(0, |s| s.next_siege_ms)
    }

    /// `getChallengerCount()`: the clans registered for the battle, other
    /// than the owner.
    pub fn challenger_count(world: &World) -> usize {
        flag_war::challengers(world, BANDIT_STRONGHOLD)
    }
}

pub struct Q00504CompetitionForTheBanditStronghold;

impl QuestScript for Q00504CompetitionForTheBanditStronghold {
    fn id(&self) -> i32 {
        504
    }

    fn name(&self) -> &'static str {
        "Q00504_CompetitionForTheBanditStronghold"
    }

    fn description(&self) -> &'static str {
        "Competition for the Bandit Stronghold"
    }

    fn html_dir(&self) -> &'static str {
        "quests/Q00504_CompetitionForTheBanditStronghold"
    }

    fn start_npcs(&self) -> &[i32] {
        &[MESSENGER]
    }

    fn talk_npcs(&self) -> &[i32] {
        &[MESSENGER]
    }

    fn kill_npcs(&self) -> &[i32] {
        &MOBS
    }

    fn on_talk(&self, ctx: &mut QuestCtx) -> Option<String> {
        let mut htmltext = ctx.no_quest_html();
        ctx.ensure_qs();

        match ctx.state() {
            state::CREATED => {
                if !ctx.has_clan() || !ctx.is_clan_leader() {
                    htmltext = "35437-05.htm".into();
                } else if ctx.clan_level() < CLAN_MIN_LEVEL {
                    htmltext = "35437-04.htm".into();
                } else if ctx.clan_owns_hall_or_castle() {
                    htmltext = "35437-10.htm".into();
                } else if !bandit_stronghold::is_waiting_battle(ctx.world) {
                    // The tryouts only run in the hour before the battle.
                    htmltext = ctx
                        .get_htm("35437-06.htm")
                        .replace("%nextSiege%", &bandit_stronghold::siege_date(ctx.world));
                } else if bandit_stronghold::challenger_count(ctx.world) >= 5 {
                    htmltext = "35437-00.htm".into();
                } else {
                    htmltext = "35437-01.htm".into();
                    ctx.start_quest();
                    ctx.set_var("siege", bandit_stronghold::next_siege_time(ctx.world).to_string());
                }
            }
            state::STARTED => {
                // The quest only counts for the battle it was taken for, a
                // stale one starts over.
                if ctx.get_var("siege").as_deref() != Some(bandit_stronghold::next_siege_time(ctx.world).to_string().as_str()) {
                    ctx.take_items(TARLK_AMULET, -1);
                    ctx.take_items(TROPHY_OF_ALLIANCE, -1);
                    ctx.exit_quest(true, false);
                    return self.on_talk(ctx);
                }
                if ctx.has_quest_items(&[TROPHY_OF_ALLIANCE]) {
                    htmltext = "35437-03.htm".into();
                } else if ctx.quest_items_count(TARLK_AMULET) < 30 {
                    htmltext = "35437-02.htm".into();
                } else {
                    ctx.take_items(TARLK_AMULET, 30);
                    ctx.reward_items(TROPHY_OF_ALLIANCE, 1);
                    htmltext = "35437-03.htm".into();
                }
            }
            _ => {}
        }
        Some(htmltext)
    }

    fn on_kill(&self, ctx: &mut QuestCtx) {
        // Clan quest items only drop for the character's own killing blow,
        // not a pet's or servitor's.
        if ctx.attack_is_summon() {
            return;
        }
        if !ctx.has_qs()
            || !ctx.is_started()
            || ctx.has_quest_items(&[TROPHY_OF_ALLIANCE])
            || ctx.roll(10) >= 6
        {
            return;
        }
        let amulets = ctx.quest_items_count(TARLK_AMULET);
        if amulets < 30 {
            ctx.give_items(TARLK_AMULET, 1);
            ctx.play_sound(if amulets == 29 {
                QuestSound::ITEMSOUND_QUEST_MIDDLE
            } else {
                QuestSound::ITEMSOUND_QUEST_ITEMGET
            });
        }
    }
}
