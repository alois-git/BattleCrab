//! Quest helpers added by the CT_0 quest re-port Q222–Q263: CT_0 calls those
//! quests make that had no `QuestCtx` method yet. Each names the CT_0 method
//! it stands for. Tested in `game_loop/tests/quests_tests/ct0_q222_q263.rs`.

use super::QuestCtx;

impl QuestCtx<'_> {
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
}
