//! Command channels: several parties under one leader.

/// The parties are ids in `World.parties`, in the order in which they joined.
#[derive(Debug, Clone)]
pub struct CommandChannel {
    /// The object id of the leader. It stays the same even if the leader disconnects.
    pub leader: i32,
    pub parties: Vec<u32>,
    /// The highest level in the channel. It is updated when a party joins or leaves.
    pub level: i32,
}

impl CommandChannel {
    pub fn new(leader: i32, founding_party: u32, level: i32) -> Self {
        Self {
            leader,
            parties: vec![founding_party],
            level,
        }
    }

    pub fn contains_party(&self, party_id: u32) -> bool {
        self.parties.contains(&party_id)
    }

    pub fn is_leader(&self, object_id: i32) -> bool {
        self.leader == object_id
    }
}
