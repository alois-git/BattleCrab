//! Groups of monsters that a GM spawns and controls with `//mobgroup_*`. The members are
//! normal NPCs with the [`Controllable`] component, and
//! `game_loop::npc_ai::controllable_think` moves them.

use bevy_ecs::component::Component;

/// Marks an NPC as a member of a group in [`crate::world::World::mob_groups`].
#[derive(Component, Debug, Clone, Copy)]
pub struct Controllable {
    pub group_id: i32,
}

/// What the group does. The numbers are object ids: the target of an attack, or the GM to
/// follow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobGroupState {
    /// Stands still and attacks nobody.
    Idle,
    /// Does not move.
    NoMove,
    /// Attacks players nearby.
    Random,
    /// Every member attacks this creature.
    Attack(i32),
    /// Attacks the members of another group.
    AttackGroup(i32),
    /// Follows the GM.
    Follow(i32),
    /// Walks back to the GM.
    Return(i32),
    /// Meant for casting on the target. It currently attacks it instead.
    Cast(i32),
}

/// A group: its id, the NPC it consists of, the wanted size, the living members, what it
/// does, and whether it is invulnerable (`//mobgroup_invul`).
#[derive(Debug, Clone)]
pub struct MobGroup {
    pub id: i32,
    pub npc_id: i32,
    pub max_count: i32,
    pub members: Vec<i32>,
    pub state: MobGroupState,
    pub invul: bool,
}

impl MobGroup {
    pub fn new(id: i32, npc_id: i32, max_count: i32) -> Self {
        Self {
            id,
            npc_id,
            max_count,
            members: Vec::new(),
            state: MobGroupState::Idle,
            invul: false,
        }
    }

    pub fn alive_count(&self) -> usize {
        self.members.len()
    }
}
