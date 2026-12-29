//! Instances: private copies of a part of the world. Objects only interact with others in
//! the same instance. The normal world is instance 0.

use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct Instance {
    /// The `InstanceTemplate` id, or 0 for a bare instance (an Olympiad arena).
    pub template_id: i32,
    /// Object ids of the NPCs spawned into this instance, torn down with it.
    pub npcs: Vec<i32>,
    /// The object ids of the doors that belong only to this instance.
    pub doors: Vec<i32>,
    /// Members currently inside, and where each is returned to on an ORIGIN exit.
    pub members: HashMap<i32, (i32, i32, i32)>,
    /// The game tick at which the instance emptied, for the empty-destroy timer.
    pub empty_since: Option<u64>,
    /// How far the instance has progressed. Its script decides what the numbers mean.
    pub status: i32,
    /// Numbers that the script of the instance stores, such as kill counts and object ids.
    pub vars: HashMap<String, i64>,
}

/// Creates and finds the instances.
#[derive(Debug, Default)]
pub struct InstanceManager {
    next_id: i32,
    live: HashMap<i32, Instance>,
}

impl InstanceManager {
    /// Creates an instance and returns its id. Ids start at 1, because 0 is the normal
    /// world.
    pub fn create(&mut self, template_id: i32) -> i32 {
        self.next_id += 1;
        let id = self.next_id;
        self.live.insert(
            id,
            Instance {
                template_id,
                ..Default::default()
            },
        );
        id
    }

    pub fn destroy(&mut self, id: i32) {
        self.live.remove(&id);
    }

    pub fn get(&self, id: i32) -> Option<&Instance> {
        self.live.get(&id)
    }

    /// Record an NPC spawned into the instance (for teardown).
    pub fn record_npc(&mut self, id: i32, npc_oid: i32) {
        if let Some(inst) = self.live.get_mut(&id) {
            inst.npcs.push(npc_oid);
        }
    }

    /// Record a private door copy spawned into the instance (for teardown).
    pub fn record_door(&mut self, id: i32, door_oid: i32) {
        if let Some(inst) = self.live.get_mut(&id) {
            inst.doors.push(door_oid);
        }
    }

    /// Add a member, remembering where to return them on an ORIGIN exit.
    pub fn add_member(&mut self, id: i32, player: i32, return_to: (i32, i32, i32)) {
        if let Some(inst) = self.live.get_mut(&id) {
            inst.members.insert(player, return_to);
            inst.empty_since = None;
        }
    }

    /// Removes a member and returns the place to send them back to. If nobody is left, the
    /// time is remembered.
    pub fn remove_member(
        &mut self,
        id: i32,
        player: i32,
        now_tick: u64,
    ) -> Option<(i32, i32, i32)> {
        let inst = self.live.get_mut(&id)?;
        let ret = inst.members.remove(&player);
        if inst.members.is_empty() {
            inst.empty_since = Some(now_tick);
        }
        ret
    }

    pub fn member_count(&self, id: i32) -> usize {
        self.live.get(&id).map_or(0, |i| i.members.len())
    }

    pub fn status(&self, id: i32) -> i32 {
        self.live.get(&id).map_or(0, |i| i.status)
    }

    pub fn set_status(&mut self, id: i32, value: i32) {
        if let Some(inst) = self.live.get_mut(&id) {
            inst.status = value;
        }
    }

    /// A number stored by the script, 0 if it was never set.
    pub fn get_var(&self, id: i32, key: &str) -> i64 {
        self.live
            .get(&id)
            .and_then(|i| i.vars.get(key))
            .copied()
            .unwrap_or(0)
    }

    pub fn set_var(&mut self, id: i32, key: &str, value: i64) {
        if let Some(inst) = self.live.get_mut(&id) {
            inst.vars.insert(key.to_string(), value);
        }
    }

    /// Every instance with its id, for the GM panel.
    pub fn iter(&self) -> impl Iterator<Item = (i32, &Instance)> {
        self.live.iter().map(|(id, inst)| (*id, inst))
    }

    /// How many instances of this template exist.
    pub fn world_count(&self, template_id: i32) -> usize {
        self.live
            .values()
            .filter(|i| i.template_id == template_id)
            .count()
    }

    pub fn contains(&self, id: i32) -> bool {
        self.live.contains_key(&id)
    }

    pub fn len(&self) -> usize {
        self.live.len()
    }

    pub fn is_empty(&self) -> bool {
        self.live.is_empty()
    }
}
