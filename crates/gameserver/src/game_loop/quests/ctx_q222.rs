//! More `QuestCtx` helpers, first used by quests 222 to 263.

use super::QuestCtx;

impl QuestCtx<'_> {
    /// Spawns the NPC of a quest that has only one of it for all players, unless that one
    /// is still alive. Returns the object id of a new NPC.
    ///
    /// `spawned_npc` remembers the object id. The NPC may die to any player or despawn
    /// after its owner has logged out, so this checks the NPC itself.
    pub fn spawn_unless_alive(
        &mut self,
        spawned_npc: &std::sync::atomic::AtomicI32,
        npc_id: i32,
        (x, y, z): (i32, i32, i32),
        despawn_ms: u64,
    ) -> Option<i32> {
        use std::sync::atomic::Ordering;
        if !self.is_oid_dead(spawned_npc.load(Ordering::Relaxed)) {
            return None;
        }
        let npc = self.add_spawn(npc_id, x, y, z, 0, false, despawn_ms)?;
        spawned_npc.store(npc, Ordering::Relaxed);
        Some(npc)
    }

    /// How many NPCs with this id are in the regions around the player, corpses included.
    pub fn visible_npc_count(&self, npc_id: i32) -> usize {
        let Some(region) =
            crate::game_loop::space::position::region_cell_of(self.world, self.player)
        else {
            return 0;
        };
        self.world
            .npcs_visible_from(region)
            .into_iter()
            .filter(|oid| {
                self.world
                    .objects
                    .get_component::<crate::model::npc::Npc>(oid)
                    .is_some_and(|n| n.npc_id == npc_id)
            })
            .count()
    }

    /// Fixes a stat of the NPC at this value, whatever its base value and buffs are.
    pub fn set_fixed_stat(&mut self, oid: i32, stat: crate::model::stats::Stat, value: f64) {
        use crate::model::components::stats::StatModifiers;
        if self.simulated {
            return;
        }
        match self.world.objects.get_component_mut::<StatModifiers>(&oid) {
            Some(m) => {
                m.fixed.insert(stat, value);
            }
            None => {
                let mut m = StatModifiers::default();
                m.fixed.insert(stat, value);
                self.world.objects.add_components(&oid, m);
            }
        }
    }

    pub fn abort_attack_of(&mut self, oid: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::combat::abort_attack(self.world, oid);
    }

    /// Sets a variable of this quest for another player. Returns false and changes nothing
    /// if that player does not have the quest.
    pub fn set_var_of(&mut self, player_oid: i32, var: &str, value: impl Into<String>) -> bool {
        let name = self.script.name();
        match self
            .world
            .objects
            .get_component_mut::<crate::model::components::social::Quests>(&player_oid)
            .and_then(|q| q.0.get_mut(name))
        {
            Some(qs) => {
                qs.vars.insert(var.to_string(), value.into());
                true
            }
            None => false,
        }
    }

    /// Kills the NPC without giving any player the kill.
    pub fn npc_do_die_self(&mut self, oid: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::npc_do_die(self.world, oid, oid);
    }

    /// The position and heading of a creature.
    pub fn npc_location(&self, oid: i32) -> Option<(i32, i32, i32, i32)> {
        crate::game_loop::space::position::maybe_position(self.world, oid)
            .map(|p| (p.x, p.y, p.z, p.heading))
    }

    /// The members of the player's party, `None` without a party.
    pub fn party_members(&self) -> Option<Vec<i32>> {
        crate::game_loop::party::party_members(self.world, self.player).filter(|m| !m.is_empty())
    }

    /// The members of the player's party, or only the player.
    pub fn party_or_self(&self) -> Vec<i32> {
        self.party_members().unwrap_or_else(|| vec![self.player])
    }

    pub fn within_3d_of_npc(&self, member: i32, radius: i32) -> bool {
        crate::geo::distance::within_3d(self.world, member, self.npc, f64::from(radius))
    }

    /// Whether the member is within `AltPartyRange` of the NPC, measured in 3D from centre
    /// to centre.
    pub fn within_party_range_of_npc(&self, member: i32) -> bool {
        let range = f64::from(self.world.cfg.character.alt_party_range);
        crate::geo::distance::within_3d(self.world, member, self.npc, range)
    }

    /// Makes the player a noble or not, with the noble skills, and refreshes the client.
    pub fn set_noble(&mut self, noble: bool) {
        if self.simulated {
            return;
        }
        crate::game_loop::admin::hero::set_noble(self.world, self.player, noble);
    }

    /// `AltVillagesRepQuestReward`: if on, the repeatable quests of the starter villages
    /// give no extra adena for 10 or more items.
    pub fn alt_villages_rep_quest_reward(&self) -> bool {
        self.world.cfg.general.alt_villages_rep_quest_reward
    }

    /// Tells the client which event of the player it should report to the tutorial.
    pub fn tutorial_enable_client_event(&mut self, event_id: i32) {
        self.send(crate::network::server_packets::tutorial_enable_client_event(event_id));
    }
}
