//! Rooms for players who look for a party. A leader opens a room with a level range and a
//! member limit, and other players browse the rooms and join. Rooms for command channels
//! use the same list and the same id counter.

use std::collections::HashMap;

/// Which kind of group the room is for. Each has its own packets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomKind {
    Party,
    CommandChannel,
}

/// What a member of the room is to the leader. The number is what the packet sends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchingMemberType {
    /// In the room but not (yet) in the leader's party.
    WaitingPlayer = 0,
    PartyLeader = 1,
    /// In the room *and* in the leader's party.
    PartyMember = 2,
}

impl MatchingMemberType {
    pub fn id(self) -> i32 {
        self as i32
    }
}

/// The filter of the room list (`RequestPartyMatchConfig`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomLevelFilter {
    /// Only rooms whose level band contains the requester.
    MyLevelRange,
    All,
}

impl RoomLevelFilter {
    pub fn from_wire(v: i32) -> Self {
        if v == 0 {
            Self::MyLevelRange
        } else {
            Self::All
        }
    }
}

/// A room. The leader is not part of `members`.
#[derive(Debug, Clone)]
pub struct MatchingRoom {
    pub id: i32,
    pub kind: RoomKind,
    pub title: String,
    /// The loot rule shown for the room. It is only displayed and does not change the
    /// party.
    pub loot: i32,
    pub min_level: i32,
    pub max_level: i32,
    pub max_members: i32,
    pub leader: i32,
    /// Every member except the leader, in join order.
    pub members: Vec<i32>,
}

impl MatchingRoom {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: i32,
        kind: RoomKind,
        title: String,
        loot: i32,
        min_level: i32,
        max_level: i32,
        max_members: i32,
        leader: i32,
    ) -> Self {
        Self {
            id,
            kind,
            title,
            loot,
            min_level,
            max_level,
            max_members,
            leader,
            members: Vec::new(),
        }
    }

    /// The leader first, then the others. The packets use this order.
    pub fn all_members(&self) -> Vec<i32> {
        let mut v = Vec::with_capacity(self.members.len() + 1);
        v.push(self.leader);
        v.extend_from_slice(&self.members);
        v
    }

    /// Includes the leader.
    pub fn member_count(&self) -> i32 {
        self.members.len() as i32 + 1
    }

    pub fn contains(&self, object_id: i32) -> bool {
        self.leader == object_id || self.members.contains(&object_id)
    }

    pub fn is_leader(&self, object_id: i32) -> bool {
        self.leader == object_id
    }

    /// Whether a player of this level can join: in the level range, and the room is not
    /// full.
    pub fn accepts(&self, level: i32) -> bool {
        level >= self.min_level && level <= self.max_level && self.member_count() < self.max_members
    }
}

/// All rooms, and the players who look for a party without a room.
#[derive(Debug, Default)]
pub struct MatchingRoomManager {
    pub rooms: HashMap<i32, MatchingRoom>,
    /// Ids are never reused. The first room is 1.
    next_id: i32,
    /// Object ids in the order the players joined, so the pages of the list stay stable.
    waiting: Vec<i32>,
}

impl MatchingRoomManager {
    #[allow(clippy::too_many_arguments)]
    pub fn create_room(
        &mut self,
        kind: RoomKind,
        title: String,
        loot: i32,
        min_level: i32,
        max_level: i32,
        max_members: i32,
        leader: i32,
    ) -> i32 {
        self.next_id += 1;
        let id = self.next_id;
        self.rooms.insert(
            id,
            MatchingRoom::new(
                id,
                kind,
                title,
                loot,
                min_level,
                max_level,
                max_members,
                leader,
            ),
        );
        id
    }

    pub fn get(&self, room_id: i32) -> Option<&MatchingRoom> {
        self.rooms.get(&room_id)
    }

    pub fn get_mut(&mut self, room_id: i32) -> Option<&mut MatchingRoom> {
        self.rooms.get_mut(&room_id)
    }

    pub fn room_of(&self, object_id: i32) -> Option<&MatchingRoom> {
        self.rooms.values().find(|r| r.contains(object_id))
    }

    pub fn room_id_of(&self, object_id: i32) -> Option<i32> {
        self.room_of(object_id).map(|r| r.id)
    }

    /// Removes a member. If the leader leaves, the next member becomes the leader. An empty
    /// room is deleted.
    ///
    /// Returns `(leader_changed, room_deleted)`, or `None` if the player was not in this
    /// room.
    pub fn remove_member(&mut self, room_id: i32, object_id: i32) -> Option<(bool, bool)> {
        let room = self.rooms.get_mut(&room_id)?;
        let mut leader_changed = false;
        if room.leader == object_id {
            if room.members.is_empty() {
                self.rooms.remove(&room_id);
                return Some((false, true));
            }
            room.leader = room.members.remove(0);
            leader_changed = true;
        } else {
            let idx = room.members.iter().position(|&m| m == object_id)?;
            room.members.remove(idx);
        }
        Some((leader_changed, false))
    }

    pub fn remove_room(&mut self, room_id: i32) -> Option<MatchingRoom> {
        self.rooms.remove(&room_id)
    }

    // -- waiting list --------------------------------------------------------

    /// Does nothing if the player is already on the list.
    pub fn add_to_waiting_list(&mut self, object_id: i32) {
        if !self.waiting.contains(&object_id) {
            self.waiting.push(object_id);
        }
    }

    pub fn remove_from_waiting_list(&mut self, object_id: i32) {
        self.waiting.retain(|&o| o != object_id);
    }

    pub fn is_waiting(&self, object_id: i32) -> bool {
        self.waiting.contains(&object_id)
    }

    pub fn waiting_list(&self) -> &[i32] {
        &self.waiting
    }

    /// The ids of the rooms that match the filter, in order.
    pub fn find_rooms(
        &self,
        location: i32,
        filter: RoomLevelFilter,
        level: i32,
        location_of: impl Fn(i32) -> i32,
    ) -> Vec<i32> {
        let mut ids: Vec<i32> = self
            .rooms
            .values()
            .filter(|r| r.kind == RoomKind::Party)
            .filter(|r| location < 0 || location_of(r.leader) == location)
            .filter(|r| match filter {
                RoomLevelFilter::All => true,
                RoomLevelFilter::MyLevelRange => r.min_level <= level && r.max_level >= level,
            })
            .map(|r| r.id)
            .collect();
        ids.sort_unstable();
        ids
    }

    /// The first room at this location for this level. Used when the client joins without
    /// naming a room.
    pub fn find_room_at(
        &self,
        location: i32,
        level: i32,
        location_of: impl Fn(i32) -> i32,
    ) -> Option<i32> {
        self.find_rooms(location, RoomLevelFilter::MyLevelRange, level, location_of)
            .first()
            .copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room_with(mgr: &mut MatchingRoomManager, min: i32, max: i32, cap: i32) -> i32 {
        mgr.create_room(RoomKind::Party, "r".into(), 0, min, max, cap, 100)
    }

    #[test]
    fn room_ids_start_at_one_and_never_repeat() {
        let mut mgr = MatchingRoomManager::default();
        let a = room_with(&mut mgr, 1, 80, 9);
        let b = room_with(&mut mgr, 1, 80, 9);
        assert_eq!((a, b), (1, 2));
        mgr.remove_room(a);
        assert_eq!(room_with(&mut mgr, 1, 80, 9), 3, "ids are not reused");
    }

    #[test]
    fn solo_room_is_deleted_when_the_leader_leaves() {
        let mut mgr = MatchingRoomManager::default();
        let id = room_with(&mut mgr, 1, 80, 9);
        assert_eq!(mgr.remove_member(id, 100), Some((false, true)));
        assert!(mgr.rooms.is_empty(), "solo room must not leak");
    }

    #[test]
    fn leader_leaving_promotes_the_first_joiner_who_stays_a_member() {
        let mut mgr = MatchingRoomManager::default();
        let id = room_with(&mut mgr, 1, 80, 9);
        mgr.get_mut(id).unwrap().members.push(200);
        mgr.get_mut(id).unwrap().members.push(300);

        assert_eq!(mgr.remove_member(id, 100), Some((true, false)));
        let room = mgr.get(id).unwrap();
        assert_eq!(room.leader, 200);
        assert_eq!(room.all_members(), vec![200, 300]);
        assert_eq!(room.member_count(), 2);
    }

    #[test]
    fn my_level_range_matches_a_containing_band_not_an_exact_one() {
        // A room counts when the level lies in its range, not only when the range is
        // exactly that level.
        let mut mgr = MatchingRoomManager::default();
        let wide = room_with(&mut mgr, 20, 60, 9);
        let exact = room_with(&mut mgr, 40, 40, 9);
        let above = room_with(&mut mgr, 55, 70, 9);

        let found = mgr.find_rooms(-1, RoomLevelFilter::MyLevelRange, 40, |_| 0);
        assert_eq!(found, vec![wide, exact]);
        assert!(!found.contains(&above));

        let all = mgr.find_rooms(-1, RoomLevelFilter::All, 40, |_| 0);
        assert_eq!(all.len(), 3, "ALL ignores the level band");
    }

    #[test]
    fn location_filter_uses_the_leaders_region_and_negative_means_any() {
        let mut mgr = MatchingRoomManager::default();
        let a = mgr.create_room(RoomKind::Party, "a".into(), 0, 1, 80, 9, 100);
        let b = mgr.create_room(RoomKind::Party, "b".into(), 0, 1, 80, 9, 200);
        let loc = |leader: i32| if leader == 100 { 7 } else { 9 };

        assert_eq!(mgr.find_rooms(7, RoomLevelFilter::All, 40, loc), vec![a]);
        assert_eq!(mgr.find_rooms(9, RoomLevelFilter::All, 40, loc), vec![b]);
        assert_eq!(
            mgr.find_rooms(-1, RoomLevelFilter::All, 40, loc),
            vec![a, b]
        );
    }

    #[test]
    fn accepts_enforces_band_and_capacity() {
        let mut mgr = MatchingRoomManager::default();
        let id = room_with(&mut mgr, 20, 40, 2);
        let room = mgr.get(id).unwrap();
        assert!(room.accepts(20) && room.accepts(40));
        assert!(!room.accepts(19) && !room.accepts(41));

        mgr.get_mut(id).unwrap().members.push(200);
        assert!(!mgr.get(id).unwrap().accepts(30), "room is full (2/2)");
    }

    #[test]
    fn waiting_list_is_a_set_and_survives_removal_of_absentees() {
        let mut mgr = MatchingRoomManager::default();
        mgr.add_to_waiting_list(1);
        mgr.add_to_waiting_list(1);
        mgr.add_to_waiting_list(2);
        assert_eq!(mgr.waiting_list(), &[1, 2]);
        mgr.remove_from_waiting_list(3);
        mgr.remove_from_waiting_list(1);
        assert_eq!(mgr.waiting_list(), &[2]);
        assert!(!mgr.is_waiting(1) && mgr.is_waiting(2));
    }
}
