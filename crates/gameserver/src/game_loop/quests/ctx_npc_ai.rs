//! `QuestCtx` helpers for scripts that control a monster themselves: switching off its AI,
//! calling other NPCs and sending it home.

use super::QuestCtx;
use crate::model::npc::{AggroList, Npc, NpcAi, NpcIntention};

impl QuestCtx<'_> {
    /// While disabled, the NPC does not look for targets, does not attack and does not turn
    /// on its attacker. Its hate still grows.
    pub fn disable_core_ai(&mut self, npc_oid: i32, disabled: bool) {
        if self.simulated {
            return;
        }
        if let Some(npc) = self.world.objects.get_component_mut::<Npc>(&npc_oid) {
            npc.core_ai_disabled = disabled;
        }
    }

    pub fn npc_is_attacking(&self, npc_oid: i32) -> bool {
        self.world
            .objects
            .get_component::<NpcAi>(&npc_oid)
            .is_some_and(|ai| ai.intention == NpcIntention::Attack)
    }

    /// The AI picks its target from the hate list, so call
    /// [`add_damage_hate`](Self::add_damage_hate) first.
    pub fn set_npc_attack_intention(&mut self, npc_oid: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::ai::set_attack_intention(self.world, npc_oid);
    }

    pub fn add_damage_hate(&mut self, npc_oid: i32, target_oid: i32, damage: f64, hate: f64) {
        if self.simulated {
            return;
        }
        if let Some(aggro) = self.world.objects.get_component_mut::<AggroList>(&npc_oid) {
            let entry = aggro.0.entry(target_oid).or_default();
            entry.damage += damage;
            entry.hate += hate;
        }
    }

    /// The NPC forgets everyone it hates and walks back to its spawn point.
    pub fn return_home(&mut self, npc_oid: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::ai::clear_aggro(self.world, npc_oid);
        let Some((x, y, z)) = self
            .world
            .objects
            .get_component::<Npc>(&npc_oid)
            .map(|n| n.spawn_loc)
        else {
            return;
        };
        crate::game_loop::npc::ai::set_move_to_intention(self.world, npc_oid, x, y, z);
    }

    /// Whether the NPC stands exactly on the x and y of its spawn point.
    pub fn stays_in_spawn_loc(&self, npc_oid: i32) -> bool {
        let Some(npc) = self.world.objects.get_component::<Npc>(&npc_oid) else {
            return false;
        };
        self.world
            .objects
            .get_component::<crate::model::components::space::Position>(&npc_oid)
            .is_some_and(|p| p.x == npc.spawn_loc.0 && p.y == npc.spawn_loc.1)
    }

    pub fn has_npc_var(&self, key: &str) -> bool {
        self.world
            .objects
            .get_component::<Npc>(&self.npc)
            .is_some_and(|n| n.vars.contains_key(key))
    }

    pub fn remove_npc_var(&mut self, key: &str) {
        if self.simulated {
            return;
        }
        if let Some(n) = self.world.objects.get_component_mut::<Npc>(&self.npc) {
            n.vars.remove(key);
        }
    }

    /// Sends an event to the NPCs within `radius` that listen for events
    /// (`event_received_npcs`). They get `on_event_received`. A `reference` of 0 means
    /// none.
    pub fn broadcast_event(&mut self, event: &str, radius: i32, reference: i32) {
        if self.simulated {
            return;
        }
        super::dispatch::broadcast_event(self.world, self.npc, event, radius, reference);
    }

    pub fn npc_has_param(&self, name: &str) -> bool {
        crate::game_loop::npc::npc_template(self.world, self.npc)
            .is_some_and(|t| t.ai_params.contains_key(name))
    }
}
