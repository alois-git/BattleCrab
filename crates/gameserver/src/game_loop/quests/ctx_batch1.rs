use super::QuestCtx;

impl QuestCtx<'_> {
    pub fn player_name(&self) -> String {
        crate::game_loop::helpers::player_name_or_empty(self.world, self.player)
    }

    /// Shows the NPC's default chat window (`data/html/default/<id>.htm`). An
    /// `on_first_talk` that calls this must return `None`.
    pub fn show_npc_chat_window(&mut self) {
        if self.simulated {
            return;
        }
        crate::game_loop::combat::target::show_chat_window(self.world, self.client_id, self.npc, 0);
    }

    /// Shows the page `<id>-<value>.htm` of the NPC. 0 is its first page.
    pub fn show_npc_chat_page(&mut self, value: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::combat::target::show_chat_window(
            self.world,
            self.client_id,
            self.npc,
            value,
        );
    }

    pub fn is_in_party(&self) -> bool {
        crate::game_loop::party::party_members(self.world, self.player).is_some()
    }

    /// Empty if the player has no party.
    pub fn party_member_oids(&self) -> Vec<i32> {
        crate::game_loop::party::party_members(self.world, self.player).unwrap_or_default()
    }

    pub fn object_pos(&self, oid: i32) -> Option<(i32, i32, i32)> {
        crate::game_loop::space::position::pos_of(self.world, oid)
    }

    /// False if one of them has left the world.
    pub fn inside_radius_2d(&self, a: i32, b: i32, radius: i32) -> bool {
        match (self.object_pos(a), self.object_pos(b)) {
            (Some((ax, ay, _)), Some((bx, by, _))) => {
                let (dx, dy) = ((ax - bx) as i64, (ay - by) as i64);
                dx * dx + dy * dy <= (radius as i64) * (radius as i64)
            }
            _ => false,
        }
    }

    pub fn player_online(&self, oid: i32) -> bool {
        self.world
            .objects
            .get_component::<crate::model::Player>(&oid)
            .is_some()
    }

    /// Whether `target` is a living creature in the regions around `origin`.
    pub fn is_visible_from(&mut self, origin: i32, target: i32) -> bool {
        crate::game_loop::space::visibility::visible_creatures(self.world, origin).contains(&target)
    }

    /// 0 if the NPC is gone.
    pub fn script_value_of(&self, npc_oid: i32) -> i32 {
        self.world
            .objects
            .get_component::<crate::model::npc::Npc>(&npc_oid)
            .map_or(0, |npc| npc.script_value)
    }

    /// For any NPC. See [`set_npc_script_value`](Self::set_npc_script_value) for the one of
    /// this event.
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

    /// Shows a result outside a reply to the player, for example from a timer. A name
    /// ending in `.htm` shows that page, text starting with `<html` is shown as a page, and
    /// any other text is a chat message.
    pub fn show_result(&mut self, res: &str) {
        if self.simulated {
            return;
        }
        let script = self.script.clone();
        super::show_result(
            self.world,
            self.client_id,
            self.npc,
            &script,
            Some(res.to_string()),
        );
    }
}
