//! Limits how often a client may do something.
//!
//! Each kind of action has its own counter and settings. Tables map the opcodes to these
//! actions, and [`crate::game_loop::client::dispatch::on_packet`] checks them before the
//! handler runs. Several opcodes can share an action, such as all kinds of trade.
//!
//! A client that sends too much is ignored, and can be punished by the settings.

use crate::config::flood_protector::{
    FloodAction, FloodProtectorConfig, FloodProtectorsConfig, FloodPunishment,
};
use crate::game_loop::helpers::kick_client;
use crate::model::Player;
use crate::model::punishment::{PunishmentAffect, PunishmentType};
use crate::network::client_packets::{ex_opcodes as exop, opcodes as cop};
use crate::world::World;

/// The limits are counted in game ticks and not in real time. A server that falls behind
/// therefore does not refuse more requests.
const MILLIS_IN_TICK: i64 = 100;

/// What to do with a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FloodOutcome {
    Allow,
    /// Flooded, under the punishment limit: drop the packet silently.
    Reject,
    /// Flooded and at/over `PunishmentLimit`: drop the packet *and* apply this.
    RejectAndPunish(FloodPunishment),
}

impl FloodOutcome {
    pub fn is_allowed(self) -> bool {
        matches!(self, FloodOutcome::Allow)
    }
}

/// The state of one action for one client.
#[derive(Debug, Clone, Copy, Default)]
struct ProtectorState {
    /// The first tick at which the action is allowed again.
    next_tick: i64,
    /// How many requests were refused in the current interval.
    count: i32,
    /// Only the first refusal of an interval is logged.
    logged: bool,
}

/// The limits of one client. They belong to the session, so going back to the character
/// selection does not reset them.
#[derive(Debug, Clone)]
pub struct FloodProtectors {
    slots: [ProtectorState; FloodAction::COUNT],
}

impl Default for FloodProtectors {
    fn default() -> Self {
        Self::new()
    }
}

impl FloodProtectors {
    pub fn new() -> Self {
        Self {
            slots: [ProtectorState::default(); FloodAction::COUNT],
        }
    }

    /// Counts a request and says what to do with it. The caller handles game masters and
    /// the punishment.
    pub fn can_perform(
        &mut self,
        action: FloodAction,
        cfg: &FloodProtectorConfig,
        now_tick: i64,
        client: u32,
    ) -> FloodOutcome {
        // An interval of 0 switches the limit off.
        if !cfg.is_enabled() {
            return FloodOutcome::Allow;
        }

        let slot = &mut self.slots[action.index()];
        if now_tick < slot.next_tick {
            if cfg.log_flooding && !slot.logged {
                let early = (cfg.interval as i64 - (slot.next_tick - now_tick)) * MILLIS_IN_TICK;
                tracing::warn!(
                    "{}: client {client} called command ~{early} ms after previous command",
                    action.type_name()
                );
                slot.logged = true;
            }
            slot.count += 1;

            // The counter keeps running, so every further refused request punishes again.
            // That does no harm to a client that is already punished.
            if cfg.punishment_limit > 0
                && slot.count >= cfg.punishment_limit
                && cfg.punishment_type != FloodPunishment::None
            {
                return FloodOutcome::RejectAndPunish(cfg.punishment_type);
            }
            return FloodOutcome::Reject;
        }

        if slot.count > 0 && cfg.log_flooding {
            tracing::warn!(
                "{}: client {client} issued {} extra requests within ~{} ms",
                action.type_name(),
                slot.count,
                cfg.interval as i64 * MILLIS_IN_TICK
            );
        }
        slot.next_tick = now_tick + cfg.interval as i64;
        slot.logged = false;
        slot.count = 0;
        FloodOutcome::Allow
    }

    /// The normal entry point: same check, with the slot's config looked up.
    pub fn check(
        &mut self,
        action: FloodAction,
        cfg: &FloodProtectorsConfig,
        now_tick: i64,
        client: u32,
    ) -> FloodOutcome {
        self.can_perform(action, cfg.get(action), now_tick, client)
    }
}

/// The action that limits this opcode, or `None` if it is not limited.
pub fn action_for_opcode(opcode: u8) -> Option<FloodAction> {
    Some(match opcode {
        cop::REQUEST_BUY_ITEM
        | cop::REQUEST_BUY_SEED
        | cop::REQUEST_CRYSTALLIZE_ITEM
        | cop::REQUEST_DESTROY_ITEM
        | cop::REQUEST_GET_ITEM_FROM_PET
        | cop::REQUEST_GIVE_ITEM_TO_PET
        | cop::REQUEST_HENNA_EQUIP
        | cop::REQUEST_HENNA_REMOVE
        | cop::REQUEST_PACKAGE_SEND
        | cop::REQUEST_PREVIEW_ITEM
        | cop::REQUEST_PRIVATE_STORE_BUY
        | cop::REQUEST_PRIVATE_STORE_SELL
        | cop::REQUEST_RECIPE_BOOK_DESTROY
        | cop::REQUEST_SELL_ITEM
        | cop::SEND_WARE_HOUSE_DEPOSIT_LIST
        | cop::SEND_WARE_HOUSE_WITH_DRAW_LIST
        | cop::TRADE_DONE => FloodAction::Transaction,

        cop::ACTION | cop::ATTACK_REQUEST => FloodAction::PlayerAction,

        cop::CHARACTER_DELETE | cop::CHARACTER_RESTORE | cop::CHARACTER_SELECT => {
            FloodAction::CharacterSelect
        }

        cop::USE_ITEM | cop::REQUEST_PET_USE_ITEM => FloodAction::UseItem,

        cop::REQUEST_RECIPE_ITEM_MAKE_SELF | cop::REQUEST_RECIPE_SHOP_MAKE_ITEM => {
            FloodAction::Manufacture
        }

        cop::REQUEST_DROP_ITEM => FloodAction::DropItem,
        cop::REQUEST_BYPASS_TO_SERVER => FloodAction::ServerBypass,
        cop::MULTI_SELL_CHOOSE => FloodAction::MultiSell,

        _ => return None,
    })
}

/// The protector slot guarding a `0xD0` extended sub-opcode.
pub fn action_for_ex_opcode(sub: u16) -> Option<FloodAction> {
    Some(match sub {
        exop::REQUEST_EX_ENCHANT_SKILL => FloodAction::PlayerAction,

        _ => return None,
    })
}

/// Returns true if the handler may run. Game masters have no limits.
pub(crate) fn gate(world: &mut World, client_id: u32, action: FloodAction) -> bool {
    let gm = world
        .player_oid(client_id)
        .and_then(|oid| world.objects.get_component::<Player>(&oid))
        .is_some_and(|p| p.is_gm(&world.data));
    if gm {
        return true;
    }

    let now_tick = world.tick as i64;
    let outcome = match world.clients.get_mut(&client_id) {
        // `world.clients` and `world.cfg` are distinct fields, so the mutable
        // session borrow and the shared config borrow do not overlap.
        Some(session) => {
            session
                .flood_mut()
                .check(action, &world.cfg.flood_protector, now_tick, client_id)
        }
        // No session (already disconnected): nothing to rate-limit.
        None => return true,
    };

    match outcome {
        FloodOutcome::Allow => true,
        FloodOutcome::Reject => false,
        FloodOutcome::RejectAndPunish(punishment) => {
            apply_punishment(world, client_id, action, punishment);
            false
        }
    }
}

fn apply_punishment(
    world: &mut World,
    client_id: u32,
    action: FloodAction,
    punishment: FloodPunishment,
) {
    let type_name = action.type_name();
    let time_millis = world.cfg.flood_protector.get(action).punishment_time_millis;
    // The setting is a duration. The punishment needs the time of its end, where 0 means
    // forever.
    let expiration = if time_millis > 0 {
        commons::util::now_millis() + time_millis
    } else {
        0
    };
    let forever_or = |suffix: &str| {
        if time_millis <= 0 {
            "forever".to_string()
        } else {
            format!("for {} mins{suffix}", time_millis / 60_000)
        }
    };

    match punishment {
        FloodPunishment::Kick => {
            tracing::warn!("{type_name}: client {client_id} kicked for flooding");
            kick_client(world, client_id);
        }
        FloodPunishment::Ban => {
            let Some(account) = world.clients.get(&client_id).and_then(|s| s.account()) else {
                tracing::warn!(
                    "{type_name}: client {client_id} flooded past the punishment limit \
                     but has no account to ban"
                );
                return;
            };
            let account = account.to_string();
            tracing::warn!(
                "{type_name}: account {account} banned for flooding {}",
                forever_or("")
            );
            crate::game_loop::moderation::punishment::start_punishment(
                world,
                account,
                PunishmentAffect::Account,
                PunishmentType::Ban,
                expiration,
                String::new(),
                type_name.to_string(),
            );
        }
        FloodPunishment::Jail => {
            // Only a character can be sent to jail.
            let Some(char_id) = world.player_oid(client_id).filter(|id| *id > 0) else {
                return;
            };
            tracing::warn!(
                "{type_name}: character {char_id} jailed for flooding {}",
                forever_or("")
            );
            crate::game_loop::moderation::punishment::start_punishment(
                world,
                char_id.to_string(),
                PunishmentAffect::Character,
                PunishmentType::Jail,
                expiration,
                String::new(),
                type_name.to_string(),
            );
        }
        FloodPunishment::None => {}
    }
}

/// The actions that no opcode uses, with the reason.
#[cfg(test)]
const UNMAPPED_ACTIONS: [FloodAction; 7] = [
    // These two are checked in the handlers of their items.
    FloodAction::RollDice,
    FloodAction::ItemPetSummon,
    // Only needed if `GlobalChatAllowed` is `global`.
    FloodAction::GlobalChat,
    // These are checked in their handlers.
    FloodAction::Subclass,
    FloodAction::HeroVoice,
    // Interlude has no mail and no item auctions.
    FloodAction::SendMail,
    FloodAction::ItemAuction,
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::flood_protector::ALL_FLOOD_ACTIONS;

    fn cfg(interval: i32) -> FloodProtectorConfig {
        FloodProtectorConfig {
            interval,
            ..Default::default()
        }
    }

    /// The core contract: one request per interval, the rest refused until the
    /// window rolls over.
    #[test]
    fn one_request_per_interval() {
        let mut fp = FloodProtectors::new();
        let c = cfg(10);
        let a = FloodAction::Transaction;

        assert_eq!(fp.can_perform(a, &c, 1000, 1), FloodOutcome::Allow);
        assert_eq!(
            fp.can_perform(a, &c, 1000, 1),
            FloodOutcome::Reject,
            "same tick"
        );
        assert_eq!(
            fp.can_perform(a, &c, 1009, 1),
            FloodOutcome::Reject,
            "one tick short of the window"
        );
        assert_eq!(
            fp.can_perform(a, &c, 1010, 1),
            FloodOutcome::Allow,
            "the window opens exactly at start + interval"
        );
    }

    #[test]
    fn interval_zero_never_refuses() {
        let mut fp = FloodProtectors::new();
        let c = cfg(0);
        for _ in 0..100 {
            assert_eq!(
                fp.can_perform(FloodAction::UseItem, &c, 500, 1),
                FloodOutcome::Allow
            );
        }
    }

    #[test]
    fn slots_do_not_share_state() {
        let mut fp = FloodProtectors::new();
        let c = cfg(10);
        assert!(
            fp.can_perform(FloodAction::Transaction, &c, 100, 1)
                .is_allowed()
        );
        assert!(
            !fp.can_perform(FloodAction::Transaction, &c, 100, 1)
                .is_allowed()
        );
        assert!(
            fp.can_perform(FloodAction::DropItem, &c, 100, 1)
                .is_allowed(),
            "a different protector has its own window"
        );
    }

    /// Only the refused requests count.
    #[test]
    fn punishment_fires_at_the_limit_of_refusals() {
        let mut fp = FloodProtectors::new();
        let c = FloodProtectorConfig {
            interval: 10,
            punishment_limit: 3,
            punishment_type: FloodPunishment::Kick,
            ..Default::default()
        };
        let a = FloodAction::Transaction;

        assert_eq!(fp.can_perform(a, &c, 100, 1), FloodOutcome::Allow);
        assert_eq!(fp.can_perform(a, &c, 100, 1), FloodOutcome::Reject); // count 1
        assert_eq!(fp.can_perform(a, &c, 100, 1), FloodOutcome::Reject); // count 2
        assert_eq!(
            fp.can_perform(a, &c, 100, 1),
            FloodOutcome::RejectAndPunish(FloodPunishment::Kick),
            "third refusal reaches the limit"
        );
    }

    /// `PunishmentLimit = 0` (what every slot ships as) means never punish, no
    /// matter how hard the client floods.
    #[test]
    fn punishment_limit_zero_never_punishes() {
        let mut fp = FloodProtectors::new();
        let c = FloodProtectorConfig {
            interval: 10,
            punishment_limit: 0,
            punishment_type: FloodPunishment::Ban,
            ..Default::default()
        };
        let a = FloodAction::Transaction;
        assert!(fp.can_perform(a, &c, 100, 1).is_allowed());
        for _ in 0..50 {
            assert_eq!(fp.can_perform(a, &c, 100, 1), FloodOutcome::Reject);
        }
    }

    #[test]
    fn punishment_type_none_never_punishes() {
        let mut fp = FloodProtectors::new();
        let c = FloodProtectorConfig {
            interval: 10,
            punishment_limit: 1,
            punishment_type: FloodPunishment::None,
            ..Default::default()
        };
        let a = FloodAction::Transaction;
        assert!(fp.can_perform(a, &c, 100, 1).is_allowed());
        assert_eq!(fp.can_perform(a, &c, 100, 1), FloodOutcome::Reject);
    }

    /// The refusal counter resets when the window rolls over, so a client that
    /// floods a little, waits, then floods a little again is never punished.
    #[test]
    fn the_refusal_count_resets_with_the_window() {
        let mut fp = FloodProtectors::new();
        let c = FloodProtectorConfig {
            interval: 10,
            punishment_limit: 3,
            punishment_type: FloodPunishment::Kick,
            ..Default::default()
        };
        let a = FloodAction::Transaction;

        assert!(fp.can_perform(a, &c, 100, 1).is_allowed());
        assert_eq!(fp.can_perform(a, &c, 100, 1), FloodOutcome::Reject);
        assert_eq!(fp.can_perform(a, &c, 100, 1), FloodOutcome::Reject); // count 2

        assert!(fp.can_perform(a, &c, 110, 1).is_allowed(), "window rolls");
        assert_eq!(
            fp.can_perform(a, &c, 110, 1),
            FloodOutcome::Reject,
            "count restarted at 1, well under the limit of 3"
        );
    }

    #[test]
    fn every_slot_is_mapped_or_explicitly_unmapped() {
        let mapped: std::collections::HashSet<FloodAction> = (0u8..=255)
            .filter_map(action_for_opcode)
            .chain((0u16..=0x200).filter_map(action_for_ex_opcode))
            .collect();
        for action in ALL_FLOOD_ACTIONS {
            let is_unmapped = UNMAPPED_ACTIONS.contains(&action);
            assert_eq!(
                mapped.contains(&action),
                !is_unmapped,
                "{} is in neither the opcode table nor the documented-unmapped list",
                action.type_name()
            );
        }
    }

    #[test]
    fn opcodes_map_to_the_java_call_sites() {
        assert_eq!(
            action_for_opcode(cop::TRADE_DONE),
            Some(FloodAction::Transaction)
        );
        assert_eq!(
            action_for_opcode(cop::MULTI_SELL_CHOOSE),
            Some(FloodAction::MultiSell)
        );
        assert_eq!(
            action_for_opcode(cop::REQUEST_BYPASS_TO_SERVER),
            Some(FloodAction::ServerBypass)
        );
        assert_eq!(
            action_for_ex_opcode(exop::REQUEST_EX_ENCHANT_SKILL),
            Some(FloodAction::PlayerAction)
        );
        // Otherwise such a packet would count twice, for 0xD0 and for its second opcode.
        assert_eq!(action_for_opcode(cop::EX_PACKET), None);
        assert_eq!(action_for_opcode(cop::SAY2), None);
    }
}
