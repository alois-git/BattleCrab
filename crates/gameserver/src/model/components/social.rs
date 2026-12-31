//! Party, matching room, transaction requests, friends, duels and quests.

use bevy_ecs::component::Component;
use std::collections::HashMap;

/// The party of a player, as a key of `World.parties`. The party itself holds the list of
/// its members.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartyRef(pub u32);

/// What a `PendingRequest` is asking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestKind {
    /// An `AskJoinParty` is on the target's screen; answering joins this party.
    PartyInvite { party_id: u32 },
    /// A `FriendAddRequest` is on the target's screen.
    FriendInvite,
    /// The target is asked to join the clan in this unit.
    ClanInvite { clan_id: i32, pledge_type: i32 },
    /// An `AskJoinAlly` is on the target clan leader's screen; accepting puts
    /// their whole clan into `ally_id`'s alliance.
    AllyInvite { ally_id: i32 },
    /// The target is asked to join the inviter's party room.
    PartyRoomInvite { room_id: i32 },
    /// The target's party is asked to join the command channel of the inviter. If there is
    /// none yet, it is created on accept, and uses up the Strategy Guide of the inviter if
    /// that was used for the invitation.
    CommandChannelInvite { uses_guide: bool },
}

/// Marks a player who is in a party room, for the packets that show the player. The rooms
/// themselves are in `World.matching_rooms`.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct InMatchingRoom;

/// A request that waits for an answer, on both sides. A player can only have one at a time,
/// whatever its kind. It ends with the answer, after a timeout or when one side leaves.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingRequest {
    pub kind: RequestKind,
    /// The other side (target for the requestor, requestor for the target).
    pub other: i32,
    /// True on the side that must answer (got the Ask/FriendAddRequest).
    pub answerer: bool,
    pub seq: u64,
}

/// The friends as they were when the character was loaded. It does not say who is online.
#[derive(Component, Debug, Clone, Default)]
pub struct Friends(pub Vec<crate::db::FriendInfo>);

/// The duel this player is in, from the countdown until the end.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct DuelRef(pub u32);

/// An outstanding duel challenge awaiting this player's answer
/// (`ExDuelAskStart` sent, `RequestDuelAnswerStart` pending).
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct PendingDuel {
    pub challenger: i32,
    /// A party-duel challenge (the answerer is the target party's leader).
    pub party: bool,
}

/// The quests of a player by name. Only the quest engine changes them.
#[derive(Component, Debug, Clone, Default)]
pub struct Quests(pub HashMap<String, crate::model::quest::QuestState>);

/// The number of each running quest timer. Starting or cancelling a timer raises it, and a
/// timer with an older number does nothing. Timers are not saved.
#[derive(Component, Debug, Clone, Default)]
pub struct QuestTimerSeqs(pub HashMap<(&'static str, String), u64>);
