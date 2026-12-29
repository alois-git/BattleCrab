//! The tickets with which a castle's owner posts mercenaries
//! (`data/MercenaryTickets.xml`).

use std::collections::HashMap;

use quick_xml::events::Event;

use crate::data::xml;
use crate::data::xml::{attr_i32, attr_str};
use crate::model::seven_signs::Cabal;

const TICKETS_FILE: &str = "data/MercenaryTickets.xml";

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MercenaryTicket {
    pub castle_id: i32,
    pub item_id: i32,
    pub npc_id: i32,
    /// How many of this ticket can be posted at once.
    pub max_posted: i32,
    /// How far away from this ticket the next one must be.
    pub spacing: i32,
    pub strife_owner: StrifeOwner,
}

/// Who must hold the Seal of Strife before the ticket can be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum StrifeOwner {
    Any,
    NoneOrDawn,
    Dawn,
    Dusk,
}

impl StrifeOwner {
    fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "ANY" => Self::Any,
            "NONE_OR_DAWN" => Self::NoneOrDawn,
            "DAWN" => Self::Dawn,
            "DUSK" => Self::Dusk,
            _ => return None,
        })
    }

    pub fn allows(self, owner: Cabal) -> bool {
        match self {
            Self::Any => true,
            Self::NoneOrDawn => owner != Cabal::Dusk,
            Self::Dawn => owner == Cabal::Dawn,
            Self::Dusk => owner == Cabal::Dusk,
        }
    }
}

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct MercenaryTickets {
    by_item_id: HashMap<i32, MercenaryTicket>,
}

impl MercenaryTickets {
    pub fn load_from(file_path: &str) -> Self {
        let mut tickets = Self::default();
        let Ok(content) = std::fs::read_to_string(format!("{file_path}{TICKETS_FILE}")) else {
            tracing::warn!("MercenaryTickets: {TICKETS_FILE} is missing.");
            return tickets;
        };
        let mut castle_id = 0;
        for event in xml::events_trimmed(&content) {
            let (Event::Start(e) | Event::Empty(e)) = event else {
                continue;
            };
            match e.name().as_ref() {
                "castle" => castle_id = attr_i32(&e, "id").unwrap_or(0),
                "ticket" => {
                    let ticket = (|| {
                        Some(MercenaryTicket {
                            castle_id,
                            item_id: attr_i32(&e, "itemId")?,
                            npc_id: attr_i32(&e, "npcId")?,
                            max_posted: attr_i32(&e, "maxPosted")?,
                            spacing: attr_i32(&e, "spacing")?,
                            strife_owner: StrifeOwner::from_name(&attr_str(&e, "strifeOwner")?)?,
                        })
                    })();
                    match ticket {
                        Some(ticket) => tickets.insert(ticket),
                        None => tracing::warn!(
                            "MercenaryTickets: a ticket of castle {castle_id} is incomplete."
                        ),
                    }
                }
                _ => {}
            }
        }
        tickets
    }

    pub fn insert(&mut self, ticket: MercenaryTicket) {
        self.by_item_id.insert(ticket.item_id, ticket);
    }

    /// The ticket, if it belongs to this castle.
    pub fn of_castle(&self, castle_id: i32, item_id: i32) -> Option<&MercenaryTicket> {
        self.by_item_id
            .get(&item_id)
            .filter(|t| t.castle_id == castle_id)
    }

    /// Each castle has one ticket per mercenary.
    pub fn posting_npc(&self, castle_id: i32, npc_id: i32) -> Option<&MercenaryTicket> {
        self.by_item_id
            .values()
            .find(|t| t.castle_id == castle_id && t.npc_id == npc_id)
    }

    pub fn spacing_of(&self, item_id: i32) -> i32 {
        self.by_item_id.get(&item_id).map_or(0, |t| t.spacing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::DIST_GAME;

    #[test]
    fn every_castle_has_its_tickets() {
        let tickets = MercenaryTickets::load_from(DIST_GAME);
        assert_eq!(tickets.by_item_id.len(), 499);
        let of_castle = |castle_id: i32| {
            tickets
                .by_item_id
                .values()
                .filter(move |t| t.castle_id == castle_id)
        };
        for castle_id in 1..=9 {
            let mut npc_ids: Vec<i32> = of_castle(castle_id).map(|t| t.npc_id).collect();
            let count = npc_ids.len();
            npc_ids.sort_unstable();
            npc_ids.dedup();
            assert_eq!(npc_ids.len(), count, "one ticket per mercenary");
            // Aden and Rune have more teleporters than the others.
            let teleporters = if matches!(castle_id, 5 | 8) { 5 } else { 3 };
            assert_eq!(count, 52 + teleporters, "castle {castle_id}");
        }
        let first = tickets.of_castle(1, 3960).unwrap();
        assert_eq!(
            (first.npc_id, first.max_posted, first.spacing),
            (35010, 5, 50)
        );
        let teleporter = tickets.of_castle(1, 3970).unwrap();
        assert_eq!((teleporter.npc_id, teleporter.max_posted), (35092, 1));
        assert_eq!(teleporter.spacing, 100);
        assert!(tickets.of_castle(2, 3960).is_none());
        assert_eq!(tickets.posting_npc(5, 35010).unwrap().item_id, 4012);
    }

    /// Every ticket item of the datapack can be used, and posts a real NPC.
    #[test]
    fn tickets_match_the_items_and_npcs() {
        let tickets = MercenaryTickets::load_from(DIST_GAME);
        let items = crate::data::ItemData::load_from(DIST_GAME);
        let npcs = crate::data::NpcData::load_from(DIST_GAME);
        for ticket in tickets.by_item_id.values() {
            assert!(items.get(ticket.item_id).is_some(), "{ticket:?}");
            assert!(npcs.get(ticket.npc_id).is_some(), "{ticket:?}");
        }
    }

    #[test]
    fn the_seal_of_strife_chooses_the_tickets() {
        let owners = [Cabal::None, Cabal::Dawn, Cabal::Dusk];
        let allowed = |strife_owner: StrifeOwner| owners.map(|owner| strife_owner.allows(owner));
        assert_eq!(allowed(StrifeOwner::Any), [true, true, true]);
        assert_eq!(allowed(StrifeOwner::NoneOrDawn), [true, true, false]);
        assert_eq!(allowed(StrifeOwner::Dawn), [false, true, false]);
        assert_eq!(allowed(StrifeOwner::Dusk), [false, false, true]);
    }
}
