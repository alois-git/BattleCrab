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
}
