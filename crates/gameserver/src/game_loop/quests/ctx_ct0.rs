//! `QuestCtx` helpers for spawning, moving and steering NPCs, for social actions and
//! messages, and for questions about the player's class.

use super::QuestCtx;
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::pos_of;
use crate::network::server_packets;

impl<'w> QuestCtx<'w> {
    pub fn clear_target_of(&mut self, player: i32) {
        if let Some(client) = crate::game_loop::helpers::client_for_player(self.world, player) {
            crate::game_loop::combat::target::set_target(self.world, client, player, None);
        }
    }

    /// Spawns an NPC that does not respawn and returns its object id.
    ///
    /// `random_offset` moves x and y each by 50 to 100 in a random direction. If
    /// `despawn_ms` is above 0, the NPC disappears after that time. Nothing spawns at (0,
    /// 0).
    pub fn add_spawn(
        &mut self,
        npc_id: i32,
        x: i32,
        y: i32,
        z: i32,
        heading: i32,
        random_offset: bool,
        despawn_ms: u64,
    ) -> Option<i32> {
        self.add_spawn_inner(false, npc_id, (x, y, z), heading, random_offset, despawn_ms)
    }

    /// Like [`add_spawn`](Self::add_spawn), at the position of an object, with heading 0.
    pub fn add_spawn_at_object(
        &mut self,
        npc_id: i32,
        at_oid: i32,
        random_offset: bool,
        despawn_ms: u64,
    ) -> Option<i32> {
        let pos = pos_of(self.world, at_oid)?;
        self.add_spawn_inner(false, npc_id, pos, 0, random_offset, despawn_ms)
    }

    /// Like [`add_spawn`](Self::add_spawn), but the NPC counts as summoned by this script's
    /// NPC (see [`summoned_npc_count`](Self::summoned_npc_count)).
    pub fn add_spawn_summoned(
        &mut self,
        npc_id: i32,
        x: i32,
        y: i32,
        z: i32,
        heading: i32,
        random_offset: bool,
        despawn_ms: u64,
    ) -> Option<i32> {
        self.add_spawn_inner(true, npc_id, (x, y, z), heading, random_offset, despawn_ms)
    }

    fn add_spawn_inner(
        &mut self,
        summoned: bool,
        npc_id: i32,
        (mut x, mut y, z): (i32, i32, i32),
        heading: i32,
        random_offset: bool,
        despawn_ms: u64,
    ) -> Option<i32> {
        if self.simulated || (x == 0 && y == 0) {
            return None;
        }
        if random_offset {
            for axis in [&mut x, &mut y] {
                let mut offset = self.world.roll(51) + 50; // Rnd.get(50, 100)
                if self.world.roll(2) == 1 {
                    offset = -offset;
                }
                *axis += offset;
            }
        }
        let spawned =
            crate::game_loop::npc::spawn_unseen_npc_at(self.world, npc_id, x, y, z, heading)?;
        crate::game_loop::npc::introduce_npc(self.world, spawned);
        if summoned && self.npc != 0 {
            use crate::model::components::summons::SummonedNpcs;
            let npc = self.npc;
            match self.world.objects.get_component_mut::<SummonedNpcs>(&npc) {
                Some(list) => list.0.push(spawned),
                None => self
                    .world
                    .objects
                    .add_components(&npc, SummonedNpcs(vec![spawned])),
            }
        }
        if despawn_ms > 0 {
            self.schedule_despawn(spawned, despawn_ms);
        }
        Some(spawned)
    }

    /// Removes any NPC. See [`delete_npc`](Self::delete_npc) for the one of this event.
    pub fn delete_npc_oid(&mut self, npc_oid: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::despawn_npc_by_oid(self.world, npc_oid);
    }

    /// Removes the NPC. It comes back after its usual respawn time, as after a kill.
    pub fn remove_npc_until_respawn(&mut self) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::remove_and_respawn(self.world, self.npc);
    }

    pub fn npc_move_to(&mut self, npc_oid: i32, x: i32, y: i32, z: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::ai::set_move_to_intention(self.world, npc_oid, x, y, z);
    }

    pub fn npc_set_running(&mut self, npc_oid: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::ai::set_running(self.world, npc_oid);
    }

    /// Makes the NPC attack the target.
    pub fn npc_attack(&mut self, npc_oid: i32, target_oid: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::ai::seed_attack(self.world, npc_oid, target_oid);
    }

    /// 0 if the NPC is gone.
    pub fn npc_current_hp(&self, npc_oid: i32) -> f64 {
        self.world
            .objects
            .get_component::<crate::model::components::stats::Vitals>(&npc_oid)
            .map_or(0.0, |v| v.cur_hp)
    }

    /// 0 if the NPC is gone.
    pub fn npc_max_hp(&self, npc_oid: i32) -> f64 {
        self.world
            .objects
            .get_component::<crate::model::components::stats::Vitals>(&npc_oid)
            .map_or(0.0, |v| f64::from(v.max_hp))
    }

    /// Shows a social action to everyone around. [`social_action`](Self::social_action)
    /// shows it only to the player.
    pub fn broadcast_social_action(&mut self, object_id: i32, action_id: i32) {
        if self.simulated {
            return;
        }
        let pkt = server_packets::social_action(object_id, action_id);
        broadcast::broadcast_from(self.world, object_id, &pkt);
    }

    /// The NPC plays a cast animation on itself, for example the escape scroll in Q651 and
    /// Q653.
    pub fn broadcast_npc_self_cast(
        &mut self,
        npc_oid: i32,
        skill_id: i32,
        skill_level: i32,
        hit_time_ms: i32,
    ) {
        if self.simulated {
            return;
        }
        let Some((x, y, z)) = self.object_pos(npc_oid) else {
            return;
        };
        let pkt = server_packets::magic_skill_use_raw(
            (npc_oid, x, y, z),
            (npc_oid, x, y, z),
            skill_id,
            skill_level,
            hit_time_ms,
        );
        broadcast::broadcast_from(self.world, npc_oid, &pkt);
    }

    /// Also used for a script result that is neither a file name nor HTML.
    pub fn send_message(&self, text: &str) {
        if self.simulated {
            return;
        }
        crate::game_loop::helpers::send_message(self.world, self.client_id, text);
    }

    pub fn is_mage_class(&self) -> bool {
        self.world
            .data
            .categories
            .contains("MAGE_GROUP", self.player_class_id())
    }

    pub fn is_noble(&self) -> bool {
        self.world
            .objects
            .get_component::<crate::model::Player>(&self.player)
            .is_some_and(|p| p.is_noble)
    }

    pub fn pk_kills(&self) -> i32 {
        self.world
            .objects
            .get_component::<crate::model::Player>(&self.player)
            .map_or(0, |p| p.pk_kills)
    }

    /// A random number from `min` to `max`, both included. A forced roll in a test is added
    /// to `min`.
    pub fn roll_range(&self, min: i32, max: i32) -> i32 {
        min + self.roll(max - min + 1)
    }

    pub fn roll_bool(&self) -> bool {
        self.roll(2) == 0
    }

    /// Whether the object is within `AltPartyRange` of the NPC.
    pub fn in_party_range(&self, oid: i32, include_z: bool) -> bool {
        let range = self.world.cfg.character.alt_party_range;
        self.in_range_of_npc(oid, range, include_z)
    }

    pub fn quest_description(&self) -> &'static str {
        self.script.description()
    }
}
