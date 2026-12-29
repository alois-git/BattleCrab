//! Quest batch 1 (Q00002–Q00114) helpers: CT_0 calls the batch-1 quests make
//! that had no `QuestCtx` method yet. Each names the CT_0 method it stands for.

use super::QuestCtx;

impl QuestCtx<'_> {
    /// `player.getName()` of the ctx player (empty when gone).
    pub fn player_name(&self) -> String {
        crate::game_loop::helpers::player_name_or_empty(self.world, self.player)
    }

    /// `npc.showChatWindow(player)` — the ctx NPC's default chat window
    /// (`data/html/default/<id>.htm`), for `onFirstTalk` scripts that fall
    /// back to it (Java returns `""` after calling it; return `None` here).
    pub fn show_npc_chat_window(&mut self) {
        if self.simulated {
            return;
        }
        crate::game_loop::combat::target::show_chat_window(self.world, self.client_id, self.npc, 0);
    }

    /// `npc.showChatWindow(player, value)`: the NPC's `<id>-<value>.htm`
    /// page (0 is its landing page).
    pub fn show_npc_chat_page(&mut self, value: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::combat::target::show_chat_window(self.world, self.client_id, self.npc, value);
    }

    /// `player.isInParty()`.
    pub fn is_in_party(&self) -> bool {
        crate::game_loop::party::party_members(self.world, self.player).is_some()
    }

    /// `player.getParty().getMembers()` — empty when the player has no party.
    pub fn party_member_oids(&self) -> Vec<i32> {
        crate::game_loop::party::party_members(self.world, self.player).unwrap_or_default()
    }

    /// `obj.getX()/getY()/getZ()` of any object in the world.
    pub fn object_pos(&self, oid: i32) -> Option<(i32, i32, i32)> {
        crate::game_loop::space::position::pos_of(self.world, oid)
    }

    /// `a.isInsideRadius2D(b, radius)` between any two objects (false when
    /// either is gone).
    pub fn inside_radius_2d(&self, a: i32, b: i32, radius: i32) -> bool {
        match (self.object_pos(a), self.object_pos(b)) {
            (Some((ax, ay, _)), Some((bx, by, _))) => {
                let (dx, dy) = ((ax - bx) as i64, (ay - by) as i64);
                dx * dx + dy * dy <= (radius as i64) * (radius as i64)
            }
            _ => false,
        }
    }

    /// `World.getPlayer(oid) != null` — the player is in the world.
    pub fn player_online(&self, oid: i32) -> bool {
        self.world
            .objects
            .get_component::<crate::model::Player>(&oid)
            .is_some()
    }

    /// `World.getFirstVisibleObject(origin, Creature.class, it -> it == target)
    /// != null` — `target` is a living creature in `origin`'s region
    /// neighbourhood (Java's "visible").
    pub fn is_visible_from(&mut self, origin: i32, target: i32) -> bool {
        crate::game_loop::space::visibility::visible_creatures(self.world, origin).contains(&target)
    }

    /// `npc.getScriptValue()` of any NPC, 0 when it is gone.
    pub fn script_value_of(&self, npc_oid: i32) -> i32 {
        self.world
            .objects
            .get_component::<crate::model::npc::Npc>(&npc_oid)
            .map_or(0, |npc| npc.script_value)
    }

    /// `npc.setScriptValue(value)` on any NPC (a spawned one, not the ctx
    /// NPC — that is [`set_npc_script_value`](Self::set_npc_script_value)).
    pub fn set_script_value_of(&mut self, npc_oid: i32, value: i32) {
        if self.simulated {
            return;
        }
        if let Some(n) = self
            .world
            .objects
            .get_component_mut::<crate::model::npc::Npc>(&npc_oid)
        {
            n.script_value = value;
        }
    }

    /// `Quest.showResult(player, res, npc)` outside a talk/event reply —
    /// e.g. from `onTimerEvent`: `.htm` → the quest's page, `<html…>` →
    /// inline, other text → `sendMessage`. Sent to the ctx player, the page
    /// bound to the ctx NPC (0 when Java passes a null npc).
    pub fn show_result(&mut self, res: &str) {
        if self.simulated {
            return;
        }
        let script = self.script.clone();
        super::show_result(self.world, self.client_id, self.npc, &script, Some(res.to_string()));
    }
}
