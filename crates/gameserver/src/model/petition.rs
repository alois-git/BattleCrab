//! Petitions from players to the GMs. They exist only in memory and are lost at a restart.
//! Only the feedback is saved, in `petition_feedback`. The messages are sent by
//! `game_loop::moderation::petition`.

use std::collections::HashMap;

use enum_ordinalize::Ordinalize;

/// The subject the player chose. It is only displayed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Ordinalize)]
#[repr(i32)]
#[ordinalize(from_ordinal(const fn from_ordinal, doc = "`values()[ordinal]` — note the wire value is this **plus one**."))]
pub enum PetitionType {
    Immobility = 0,
    RecoveryRelated = 1,
    BugReport = 2,
    QuestRelated = 3,
    BadUser = 4,
    Suggestions = 5,
    GameTip = 6,
    OperationRelated = 7,
    Other = 8,
}

impl PetitionType {
    /// The client counts from 1.
    pub fn from_wire(type_id: i32) -> Option<Self> {
        Self::from_ordinal(type_id.checked_sub(1)?)
    }

    /// The name shown in the list of the GMs.
    pub fn as_label(self) -> &'static str {
        match self {
            PetitionType::Immobility => "IMMOBILITY",
            PetitionType::RecoveryRelated => "RECOVERY RELATED",
            PetitionType::BugReport => "BUG REPORT",
            PetitionType::QuestRelated => "QUEST RELATED",
            PetitionType::BadUser => "BAD USER",
            PetitionType::Suggestions => "SUGGESTIONS",
            PetitionType::GameTip => "GAME TIP",
            PetitionType::OperationRelated => "OPERATION RELATED",
            PetitionType::Other => "OTHER",
        }
    }
}

/// Where a petition stands. `Pending` and `InProcess` are open, all others are closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PetitionState {
    Pending,
    ResponderCancel,
    ResponderMissing,
    ResponderReject,
    PetitionerCancel,
    Completed,
    InProcess,
}

/// A petition. It keeps the names, so they are known even after a logout.
pub struct Petition {
    pub id: i32,
    pub ptype: PetitionType,
    pub state: PetitionState,
    pub content: String,
    pub petitioner: i32,
    pub petitioner_name: String,
    pub responder: Option<i32>,
    pub responder_name: Option<String>,
    pub submit_time: i64,
    /// The chat of the consultation as finished packets. It is sent again to a player who
    /// logs back in.
    pub log: Vec<Vec<u8>>,
    /// The petition is over and the player has not rated the help yet.
    pub awaits_feedback: bool,
}

impl Petition {
    /// Whether `object_id` is a live participant (petitioner or responder).
    pub fn involves(&self, object_id: i32) -> bool {
        self.petitioner == object_id || self.responder == Some(object_id)
    }
}

/// All open and closed petitions.
#[derive(Default)]
pub struct PetitionManager {
    pub pending: HashMap<i32, Petition>,
    pub completed: HashMap<i32, Petition>,
    next_id: i32,
}

impl PetitionManager {
    fn alloc_id(&mut self) -> i32 {
        self.next_id += 1;
        self.next_id
    }

    /// Adds a petition and returns its id.
    pub fn submit(
        &mut self,
        petitioner: i32,
        petitioner_name: String,
        content: String,
        ptype: PetitionType,
    ) -> i32 {
        let id = self.alloc_id();
        self.pending.insert(
            id,
            Petition {
                id,
                ptype,
                state: PetitionState::Pending,
                content,
                petitioner,
                petitioner_name,
                responder: None,
                responder_name: None,
                submit_time: commons::util::now_millis(),
                awaits_feedback: false,
                log: Vec::new(),
            },
        );
        id
    }

    /// Counts open and closed petitions. The daily limit applies to both.
    pub fn player_total_petition_count(&self, petitioner: i32) -> usize {
        self.pending
            .values()
            .chain(self.completed.values())
            .filter(|p| p.petitioner == petitioner)
            .count()
    }

    pub fn is_player_petition_pending(&self, petitioner: i32) -> bool {
        self.pending.values().any(|p| p.petitioner == petitioner)
    }

    /// The pending petition this player filed, if any (its id).
    pub fn pending_id_of(&self, petitioner: i32) -> Option<i32> {
        self.pending
            .values()
            .find(|p| p.petitioner == petitioner)
            .map(|p| p.id)
    }

    /// Whether the player takes part in a running consultation.
    pub fn is_player_in_consultation(&self, object_id: i32) -> bool {
        self.pending
            .values()
            .any(|p| p.state == PetitionState::InProcess && p.involves(object_id))
    }

    /// The active (IN_PROCESS) petition this player participates in, if any.
    pub fn active_id_of(&self, object_id: i32) -> Option<i32> {
        self.pending
            .values()
            .find(|p| p.state == PetitionState::InProcess && p.involves(object_id))
            .map(|p| p.id)
    }

    /// The open petition this player takes part in, as `(id, is_petitioner)`. `false` means
    /// that the player is the GM who answers.
    pub fn participation_of(&self, object_id: i32) -> Option<(i32, bool)> {
        self.pending.values().find_map(|p| {
            if p.petitioner == object_id {
                Some((p.id, true))
            } else if p.responder == Some(object_id) {
                Some((p.id, false))
            } else {
                None
            }
        })
    }

    pub fn any_in_process(&self) -> bool {
        self.pending
            .values()
            .any(|p| p.state == PetitionState::InProcess)
    }

    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    /// Move a petition out of the pending queue (its consultation ended). The
    /// caller records it as completed.
    pub fn take_pending(&mut self, id: i32) -> Option<Petition> {
        self.pending.remove(&id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn petition_type_wire_values_are_one_indexed() {
        let expected = [
            (PetitionType::Immobility, 1),
            (PetitionType::RecoveryRelated, 2),
            (PetitionType::BugReport, 3),
            (PetitionType::QuestRelated, 4),
            (PetitionType::BadUser, 5),
            (PetitionType::Suggestions, 6),
            (PetitionType::GameTip, 7),
            (PetitionType::OperationRelated, 8),
            (PetitionType::Other, 9),
        ];
        for (kind, wire) in expected {
            assert_eq!(PetitionType::from_wire(wire), Some(kind), "{kind:?}");
        }
        for wire in [i32::MIN, -1, 0, 10, i32::MAX] {
            assert_eq!(PetitionType::from_wire(wire), None, "{wire}");
        }
    }
}
