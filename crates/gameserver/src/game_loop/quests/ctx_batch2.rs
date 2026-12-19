//! Quest helpers added by the CT_0 quest re-port, batch 2 (Q115–Q227):
//! the academy sponsor/apprentice reads of Q118/Q123 and
//! the online-player lookup (`World.getPlayer`), the sweep read of Q216,
//! the class tier of the testimonies (Q217–Q221).
//! Tested in
//! `game_loop/tests/quests_tests/ct0_batch2.rs`.

use super::QuestCtx;
use crate::game_loop::helpers;
use crate::model::Player;
use crate::model::components::social::Quests;

impl<'w> QuestCtx<'w> {
    fn player_component(&self) -> Option<&Player> {
        self.world.objects.get_component::<Player>(&self.player)
    }

    /// CT_0 `player.getApprentice()` — the object id of the academy member
    /// this player sponsors, 0 when none.
    pub fn apprentice(&self) -> i32 {
        self.player_component().map_or(0, |p| p.apprentice)
    }

    /// CT_0 `player.getSponsor()` — the object id of this academy member's
    /// sponsor, 0 when none.
    pub fn sponsor(&self) -> i32 {
        self.player_component().map_or(0, |p| p.sponsor)
    }

    /// CT_0 `player.getPledgeType()` (`-1` = academy).
    pub fn pledge_type(&self) -> i32 {
        self.player_component().map_or(0, |p| p.pledge_type)
    }

    /// CT_0 `World.getPlayer(objectId) != null` — the player is online.
    pub fn online_player(&self, oid: i32) -> Option<i32> {
        (oid > 0 && helpers::client_for_player(self.world, oid).is_some()).then_some(oid)
    }

    /// CT_0 `player.getQuestState(name)` of another quest, as its state
    /// (`State.CREATED/STARTED/COMPLETED`); `None` when the player has none.
    pub fn other_quest_state(&self, quest_name: &str) -> Option<u8> {
        self.world
            .objects
            .get_component::<Quests>(&self.player)
            .and_then(|q| q.0.get(quest_name))
            .map(|qs| qs.state)
    }

    /// CT_0 `player.getPlayerClass().level()` — 0 for a base class, 1 after
    /// the first transfer, 2 after the second, 3 after the third.
    pub fn player_class_level(&self) -> i32 {
        helpers::class_level(self.world, self.player_class_id())
    }

    /// CT_0 `Attackable.isSweepActive()` of the involved NPC — a spoiled
    /// corpse whose sweep items were rolled at death (Q216).
    pub fn npc_is_sweep_active(&self) -> bool {
        self.world
            .objects
            .get_component::<crate::model::npc::Npc>(&self.npc)
            .is_some_and(|n| n.sweep_items.is_some())
    }

    /// CT_0 `player.sendPacket(ExShowSlideshowKamael.STATIC_PACKET)` (Q127):
    /// `FE 5B 00`, no body.
    pub fn send_slideshow_kamael(&self) {
        use crate::network::server_packets::opcodes;
        let mut w = commons::network::PacketWriter::new();
        w.write_u8(opcodes::EX);
        w.write_i16(opcodes::EX_SHOW_SLIDESHOW_KAMAEL);
        self.send(w.into_bytes());
    }

    /// CT_0 `removeRadar(player, x, y, z)` → `Radar.removeMarker`:
    /// `RadarControl(1, 1, x, y, z)` (Q220).
    pub fn remove_radar(&mut self, x: i32, y: i32, z: i32) {
        let pkt = crate::network::server_packets::radar_control(1, 1, x, y, z);
        self.send(pkt);
    }
}
