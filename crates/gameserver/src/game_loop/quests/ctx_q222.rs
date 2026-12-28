//! Quest helpers added by the CT_0 quest re-port Q222–Q263: CT_0 calls those
//! quests make that had no `QuestCtx` method yet. Each names the CT_0 method
//! it stands for. Tested in `game_loop/tests/quests_tests/ct0_q222_q263.rs`.

use super::QuestCtx;

impl QuestCtx<'_> {
    /// Spawns the NPC of a quest that has only one of it for all players, unless
    /// that one is still alive. Returns the object id of a new NPC.
    ///
    /// `spawned_npc` remembers the object id. The NPC may die to any player or
    /// despawn after its owner has logged out, so this checks the NPC itself.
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

    /// CT_0 `World.getVisibleObjects(player, Npc.class)` filtered on
    /// `getId() == npc_id`, counted: the NPCs with that template in the ctx
    /// player's region neighbourhood, corpses included (Q226 `checkSpawn`).
    pub fn visible_npc_count(&self, npc_id: i32) -> usize {
        let Some(region) = crate::game_loop::space::position::region_cell_of(self.world, self.player)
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

    /// CT_0 `npc.getStat().addFixedValue(stat, value)` — the stat reads
    /// `value` whatever the base and buffs (Q227's Crimson Werewolf).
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

    /// CT_0 `npc.abortAttack()` on any creature (Q227).
    pub fn abort_attack_of(&mut self, oid: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::combat::abort_attack(self.world, oid);
    }

    /// CT_0 `otherPlayer.getQuestState(getName()).set(var, value)` — a var on
    /// this quest's state of *another* player (Q230's foul, charged to the
    /// duel's owner). `false`, and nothing written, when that player has no
    /// state for this quest (Java's `st != null`).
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

    /// CT_0 `npc.doDie(npc)` — an NPC killed by itself, so no player gets
    /// the kill (Q230's foul).
    pub fn npc_do_die_self(&mut self, oid: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::npc_do_die(self.world, oid, oid);
    }

    /// CT_0 `npc.getX()`, `getY()`, `getZ()`, `getHeading()` of any creature
    /// (Q234's boss chest, spawned where and as the boss fell).
    pub fn npc_location(&self, oid: i32) -> Option<(i32, i32, i32, i32)> {
        crate::game_loop::space::position::maybe_position(self.world, oid).map(|p| (p.x, p.y, p.z, p.heading))
    }

    /// CT_0 `player.getParty().getMembers()` for the ctx player: `None` when
    /// solo or the party is empty (Q246's Barakiel kill).
    pub fn party_members(&self) -> Option<Vec<i32>> {
        crate::game_loop::party::party_members(self.world, self.player).filter(|m| !m.is_empty())
    }

    /// `player.isInParty() ? party.getMembers() : List.of(player)` for the
    /// ctx player (Q637, Q638).
    pub fn party_or_self(&self) -> Vec<i32> {
        self.party_members().unwrap_or_else(|| vec![self.player])
    }

    /// `member.isInsideRadius3D(npc, radius)` against the in-context NPC.
    pub fn within_3d_of_npc(&self, member: i32, radius: i32) -> bool {
        crate::geo::distance::within_3d(self.world, member, self.npc, f64::from(radius))
    }

    /// CT_0 `member.calculateDistance3D(npc) <= PlayerConfig.ALT_PARTY_RANGE`
    /// against the in-context NPC, centre to centre.
    pub fn within_party_range_of_npc(&self, member: i32) -> bool {
        let range = f64::from(self.world.cfg.character.alt_party_range);
        crate::geo::distance::within_3d(self.world, member, self.npc, range)
    }

    /// CT_0 `player.setNoble(noble)`: the flag, the noble skills, the
    /// refreshed skill list and UserInfo (Q247).
    pub fn set_noble(&mut self, noble: bool) {
        if self.simulated {
            return;
        }
        crate::game_loop::admin::hero::set_noble(self.world, self.player, noble);
    }

    /// CT_0 `GeneralConfig.ALT_VILLAGES_REPEATABLE_QUEST_REWARD`
    /// (`AltVillagesRepQuestReward`): no extra adena for 10+ items at the
    /// starter villages' repeatable quests.
    pub fn alt_villages_rep_quest_reward(&self) -> bool {
        self.world.cfg.general.alt_villages_rep_quest_reward
    }

    /// CT_0 `QuestState.onTutorialClientEvent(number)` —
    /// `TutorialEnableClientEvent`.
    pub fn tutorial_enable_client_event(&mut self, event_id: i32) {
        self.send(crate::network::server_packets::tutorial_enable_client_event(event_id));
    }
}
