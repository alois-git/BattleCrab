//! Skill enchanting — **not yet ported to CT_0** (task: port
//! `ExEnchantSkillList`/`ExEnchantSkillInfo`/`RequestExEnchantSkill`).
//!
//! The Classic route/sub-level flow that lived here used packets and costs
//! the Interlude client does not have. Until the CT_0 port lands, both client
//! requests are answered with a plain refusal so the client is never sent a
//! Classic layout.

use crate::game_loop::helpers::{send_action_failed, send_message};
use crate::world::World;

/// `RequestExEnchantSkillInfo` — pending the CT_0 port.
pub(crate) fn handle_request_enchant_skill_info(
    world: &mut World,
    client_id: u32,
    _ex_body: &[u8],
) {
    send_action_failed(world, client_id);
}

/// `RequestExEnchantSkill` — pending the CT_0 port.
pub(crate) fn handle_request_enchant_skill(world: &mut World, client_id: u32, _ex_body: &[u8]) {
    send_message(world, client_id, "Skill enchanting is not available yet.");
    send_action_failed(world, client_id);
}
