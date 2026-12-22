//! The Seven Signs cases of CT_0 `Npc.showChatWindow`: the landing pages of
//! the Mammon NPCs, the festival guides and witches, and the Rift's
//! Guardians of the Border.

use super::spawns::{MAMMON_BLACKSMITH, MAMMON_MARKETEER, MAMMON_MERCHANT};
use crate::game_loop::helpers;
use crate::model::seven_signs::{Cabal, Seal};
use crate::network::server_packets::sm_ids;
use crate::world::World;

const HTML_DIR: &str = "data/html/seven_signs/";
const DAWN_FESTIVAL_GUIDES: std::ops::RangeInclusive<i32> = 31127..=31131;
const DUSK_FESTIVAL_GUIDES: std::ops::RangeInclusive<i32> = 31137..=31141;
const GUARDIANS_OF_THE_BORDER: std::ops::RangeInclusive<i32> = 31865..=31918;

pub(crate) enum LandingPage {
    /// Not one of these NPCs.
    NotSevenSigns,
    /// The player was refused with a system message.
    Refused,
    /// A file under the datapack root.
    File(String),
}

pub(crate) fn landing_page(
    world: &World,
    client_id: u32,
    player: i32,
    npc_id: i32,
    value: i32,
) -> LandingPage {
    let page = |file: &str| LandingPage::File(format!("{HTML_DIR}{file}"));
    match npc_id {
        id if DAWN_FESTIVAL_GUIDES.contains(&id) => page("festival/dawn_guide.htm"),
        id if DUSK_FESTIVAL_GUIDES.contains(&id) => page("festival/dusk_guide.htm"),
        31132..=31136 | 31142..=31146 => page("festival/festival_witch.htm"),
        MAMMON_MARKETEER => page("blkmrkt_1.htm"),
        MAMMON_MERCHANT => match strict_refusal(world, player, Seal::Avarice) {
            Some(message) => refuse(world, client_id, message),
            None => page("mammmerch_1.htm"),
        },
        MAMMON_BLACKSMITH => match strict_refusal(world, player, Seal::Gnosis) {
            Some(message) => refuse(world, client_id, message),
            None => page("mammblack_1.htm"),
        },
        id if GUARDIANS_OF_THE_BORDER.contains(&id) => {
            if value == 0 {
                page("rift/GuardianOfBorder.htm")
            } else {
                page(&format!("rift/GuardianOfBorder-{value}.htm"))
            }
        }
        _ => LandingPage::NotSevenSigns,
    }
}

/// With `StrictSevenSigns`, a Mammon serves only members of the winning side
/// when that side holds `seal`.
fn strict_refusal(world: &World, player: i32, seal: Seal) -> Option<RefusalMessage> {
    if !world.cfg.feature.seven_signs_strict {
        return None;
    }
    let state = &world.seven_signs;
    let winner = state.leading_cabal();
    let player_cabal = state.player_cabal(player);
    let allowed = player_cabal == winner && player_cabal == state.seal_owner(seal);
    match winner {
        Cabal::Dawn if !allowed => Some(RefusalMessage::WithActionFailed(
            sm_ids::ONLY_A_LORD_OF_DAWN_MAY_USE_THIS,
        )),
        Cabal::Dusk if !allowed => Some(RefusalMessage::WithActionFailed(
            sm_ids::ONLY_A_REVOLUTIONARY_OF_DUSK_MAY_USE_THIS,
        )),
        // Java sends no ActionFailed with this one.
        Cabal::None => Some(RefusalMessage::Alone(sm_ids::THIS_IS_A_QUEST_EVENT_PERIOD)),
        _ => None,
    }
}

enum RefusalMessage {
    WithActionFailed(i16),
    Alone(i16),
}

fn refuse(world: &World, client_id: u32, message: RefusalMessage) -> LandingPage {
    let (id, action_failed) = match message {
        RefusalMessage::WithActionFailed(id) => (id, true),
        RefusalMessage::Alone(id) => (id, false),
    };
    helpers::send_to_client(
        world,
        client_id,
        crate::network::server_packets::system_message_with(id, &[]),
    );
    if action_failed {
        helpers::send_action_failed(world, client_id);
    }
    LandingPage::Refused
}

/// Java `SevenSignsFestival.getTimeToNextFestivalStr`, which every page of an
/// NPC with the default window fills into `%festivalMins%`.
pub(crate) fn time_to_next_festival(world: &World) -> String {
    if world.seven_signs.is_seal_validation() {
        return "<font color=\"FF0000\">This is the Seal Validation period. Festivals will resume next week.</font>"
            .into();
    }
    // TODO(festival): Java counts the minutes to the next festival; with no
    // festival running the count is 0.
    "<font color=\"FF0000\">The next festival will begin in 0 minute(s).</font>".into()
}
