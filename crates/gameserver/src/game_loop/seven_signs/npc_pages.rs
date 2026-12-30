//! The first page of the NPCs that depend on the Seven Signs: the Mammon NPCs, the festival
//! guides and witches, and the Guardians of the Border in the Rift.

use super::spawns::{MAMMON_BLACKSMITH, MAMMON_MARKETEER, MAMMON_MERCHANT};
use crate::model::seven_signs::{Cabal, Seal};
use crate::world::World;

const HTML_DIR: &str = "data/html/seven_signs/";
const DAWN_FESTIVAL_GUIDES: std::ops::RangeInclusive<i32> = 31127..=31131;
const DUSK_FESTIVAL_GUIDES: std::ops::RangeInclusive<i32> = 31137..=31141;
const GUARDIANS_OF_THE_BORDER: std::ops::RangeInclusive<i32> = 31865..=31918;

/// The file of the page, or `None` when the NPC is not one of these.
pub(crate) fn landing_page(world: &World, player: i32, npc_id: i32, value: i32) -> Option<String> {
    let page = |file: &str| Some(format!("{HTML_DIR}{file}"));
    match npc_id {
        id if DAWN_FESTIVAL_GUIDES.contains(&id) => page("festival/dawn_guide.htm"),
        id if DUSK_FESTIVAL_GUIDES.contains(&id) => page("festival/dusk_guide.htm"),
        31132..=31136 | 31142..=31146 => page("festival/festival_witch.htm"),
        MAMMON_MARKETEER => page("blkmrkt_1.htm"),
        MAMMON_MERCHANT if is_served_by_mammon(world, player, Seal::Avarice) => {
            page("mammmerch_1.htm")
        }
        MAMMON_MERCHANT => page("mammmerch_no.htm"),
        MAMMON_BLACKSMITH if is_served_by_mammon(world, player, Seal::Gnosis) => {
            page("mammblack_1.htm")
        }
        MAMMON_BLACKSMITH => page("mammblack_no.htm"),
        id if GUARDIANS_OF_THE_BORDER.contains(&id) => {
            if value == 0 {
                page("rift/GuardianOfBorder.htm")
            } else {
                page(&format!("rift/GuardianOfBorder-{value}.htm"))
            }
        }
        _ => None,
    }
}

/// The Mammon NPCs trade only with the side that owns their seal.
fn is_served_by_mammon(world: &World, player: i32, seal: Seal) -> bool {
    let player_cabal = world.seven_signs.player_cabal(player);
    player_cabal != Cabal::None && player_cabal == world.seven_signs.seal_owner(seal)
}

/// The Blacksmith of Mammon exchanges only in the seal validation and only for members of a
/// side, whatever page the player still has open.
pub(crate) fn blacksmith_refuses_exchange(world: &World, player: i32, npc_id: i32) -> bool {
    npc_id == MAMMON_BLACKSMITH
        && (!world.seven_signs.is_seal_validation()
            || world.seven_signs.player_cabal(player) == Cabal::None)
}
