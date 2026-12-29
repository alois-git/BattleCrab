//! CT_0 `Quest` statics and the `Npc`/`Player` calls CT_0 quests make that
//! had no ctx counterpart yet: generic `addSpawn`, NPC movement/aggro,
//! broadcast social actions, `sendMessage`, class predicates.
//!
//! The mapping table for porters lives in `docs/pure-interlude/quest_port_brief.md`.

use super::QuestCtx;
use crate::game_loop::net::broadcast;
use crate::game_loop::space::position::pos_of;
use crate::network::server_packets;

impl<'w> QuestCtx<'w> {
    /// CT_0 `player.setTarget(null)`.
    pub fn clear_target_of(&mut self, player: i32) {
        if let Some(client) = crate::game_loop::helpers::client_for_player(self.world, player) {
            crate::game_loop::combat::target::set_target(self.world, client, player, None);
        }
    }

    /// CT_0 `Quest.addSpawn(npcId, x, y, z, heading, randomOffset,
    /// despawnDelay)` — a fresh, non-respawning NPC. `random_offset` moves x
    /// and y each by ±`Rnd.get(50, 100)`; `despawn_ms > 0` schedules its
    /// removal. `(0, 0)` coordinates are refused like Java. Returns the new
    /// NPC's object id.
    pub fn add_spawn(
        &mut self,
        npc_id: i32,
        x: i32,
        y: i32,
        z: i32,
        heading: i32,
        random_offset: bool,
        despawn_ms: u64,
    ) -> Option<i32> {
        self.add_spawn_inner(false, npc_id, (x, y, z), heading, random_offset, despawn_ms)
    }

    /// CT_0 `addSpawn(npcId, IPositionable pos, randomOffset, despawnDelay)` at
    /// an object's position (an NPC or a player; `npc.getLocation()` /
    /// `player.getLocation()`), heading kept from Java's `pos.getHeading()` as
    /// 0.
    pub fn add_spawn_at_object(
        &mut self,
        npc_id: i32,
        at_oid: i32,
        random_offset: bool,
        despawn_ms: u64,
    ) -> Option<i32> {
        let pos = pos_of(self.world, at_oid)?;
        self.add_spawn_inner(false, npc_id, pos, 0, random_offset, despawn_ms)
    }

    /// CT_0 `addSpawn(summoner = npc, npcId, x, y, z, …)` — as
    /// [`add_spawn`](Self::add_spawn) but recorded as summoned by the
    /// in-context NPC (`npc.getSummonedNpcCount()` counts it).
    pub fn add_spawn_summoned(
        &mut self,
        npc_id: i32,
        x: i32,
        y: i32,
        z: i32,
        heading: i32,
        random_offset: bool,
        despawn_ms: u64,
    ) -> Option<i32> {
        self.add_spawn_inner(true, npc_id, (x, y, z), heading, random_offset, despawn_ms)
    }

    fn add_spawn_inner(
        &mut self,
        summoned: bool,
        npc_id: i32,
        (mut x, mut y, z): (i32, i32, i32),
        heading: i32,
        random_offset: bool,
        despawn_ms: u64,
    ) -> Option<i32> {
        if self.simulated || (x == 0 && y == 0) {
            return None;
        }
        if random_offset {
            for axis in [&mut x, &mut y] {
                let mut offset = self.world.roll(51) + 50; // Rnd.get(50, 100)
                if self.world.roll(2) == 1 {
                    offset = -offset;
                }
                *axis += offset;
            }
        }
        let spawned = crate::game_loop::npc::spawn_npc_at(self.world, npc_id, x, y, z, heading)?;
        crate::game_loop::npc::introduce_npc(self.world, spawned);
        if summoned && self.npc != 0 {
            use crate::model::components::summons::SummonedNpcs;
            let npc = self.npc;
            match self.world.objects.get_component_mut::<SummonedNpcs>(&npc) {
                Some(list) => list.0.push(spawned),
                None => self
                    .world
                    .objects
                    .add_components(&npc, SummonedNpcs(vec![spawned])),
            }
        }
        if despawn_ms > 0 {
            self.schedule_despawn(spawned, despawn_ms);
        }
        Some(spawned)
    }

    /// `npc.deleteMe()` on any NPC (the in-context one is
    /// [`delete_npc`](Self::delete_npc)).
    pub fn delete_npc_oid(&mut self, npc_oid: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::despawn_npc_by_oid(self.world, npc_oid);
    }

    /// Takes the in-context NPC away. Its spawn line brings it back after its
    /// usual respawn time, as after a kill (aCis `npc.despawn()`).
    pub fn remove_npc_until_respawn(&mut self) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::remove_and_respawn(self.world, self.npc);
    }

    /// `npc.getAI().setIntentionMoveTo(new Location(x, y, z))`.
    pub fn npc_move_to(&mut self, npc_oid: i32, x: i32, y: i32, z: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::ai::set_move_to_intention(self.world, npc_oid, x, y, z);
    }

    /// `npc.setRunning()` — switch `npc_oid` to its run speed.
    pub fn npc_set_running(&mut self, npc_oid: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::ai::set_running(self.world, npc_oid);
    }

    /// `addAttackDesire(npc, target)` / `npc.getAI().setIntentionAttack(target)`
    /// / `npc.asAttackable().addDamageHate(target, 0, n)` — set `npc_oid` on
    /// `target_oid`.
    pub fn npc_attack(&mut self, npc_oid: i32, target_oid: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::ai::seed_attack(self.world, npc_oid, target_oid);
    }

    /// Removes a living NPC. Its spawn replaces it later, as after a kill.
    pub fn remove_and_respawn_npc(&mut self, npc_oid: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::remove_and_respawn(self.world, npc_oid);
    }

    /// `npc.getCurrentHp()` of any NPC (0 when gone).
    pub fn npc_current_hp(&self, npc_oid: i32) -> f64 {
        self.world
            .objects
            .get_component::<crate::model::components::stats::Vitals>(&npc_oid)
            .map_or(0.0, |v| v.cur_hp)
    }

    /// `npc.getMaxHp()` of any NPC (0 when gone).
    pub fn npc_max_hp(&self, npc_oid: i32) -> f64 {
        self.world
            .objects
            .get_component::<crate::model::components::stats::Vitals>(&npc_oid)
            .map_or(0.0, |v| f64::from(v.max_hp))
    }

    /// `creature.broadcastPacket(new SocialAction(objectId, action))` — seen by
    /// everyone around (the class-path quests' victory pose on the player).
    /// [`social_action`](Self::social_action) is Java's `sendPacket` variant.
    pub fn broadcast_social_action(&mut self, object_id: i32, action_id: i32) {
        if self.simulated {
            return;
        }
        let pkt = server_packets::social_action(object_id, action_id);
        broadcast::broadcast_from(self.world, object_id, &pkt);
    }

    /// `npc.broadcastPacket(new MagicSkillUse(npc, npc, skill, level,
    /// hitTime, 0))`: the NPC plays a cast animation on itself (Q651/Q653's
    /// escape scroll).
    pub fn broadcast_npc_self_cast(&mut self, npc_oid: i32, skill_id: i32, skill_level: i32, hit_time_ms: i32) {
        if self.simulated {
            return;
        }
        let Some((x, y, z)) = self.object_pos(npc_oid) else {
            return;
        };
        let pkt = server_packets::magic_skill_use_raw((npc_oid, x, y, z), (npc_oid, x, y, z), skill_id, skill_level, hit_time_ms);
        broadcast::broadcast_from(self.world, npc_oid, &pkt);
    }

    /// `player.sendMessage(text)` — also what `showResult` does with a result
    /// that is neither a file name nor `<html…>`.
    pub fn send_message(&self, text: &str) {
        if self.simulated {
            return;
        }
        crate::game_loop::helpers::send_message(self.world, self.client_id, text);
    }

    /// `player.isMageClass()` — `PlayerClass.isMage()`, i.e. the
    /// `MAGE_GROUP` category for every Interlude class id.
    pub fn is_mage_class(&self) -> bool {
        self.world
            .data
            .categories
            .contains("MAGE_GROUP", self.player_class_id())
    }

    /// `player.isNoble()`.
    pub fn is_noble(&self) -> bool {
        self.world
            .objects
            .get_component::<crate::model::Player>(&self.player)
            .is_some_and(|p| p.is_noble)
    }

    /// `player.getPkKills()`.
    pub fn pk_kills(&self) -> i32 {
        self.world
            .objects
            .get_component::<crate::model::Player>(&self.player)
            .map_or(0, |p| p.pk_kills)
    }

    /// `getRandom(min, max)` — `Rnd.get(min, max)`, both ends inclusive.
    /// Under a forced test roll the forced value is added to `min`.
    pub fn roll_range(&self, min: i32, max: i32) -> i32 {
        min + self.roll(max - min + 1)
    }

    /// `getRandomBoolean()`.
    pub fn roll_bool(&self) -> bool {
        self.roll(2) == 0
    }

    /// `Util.checkIfInRange(PlayerConfig.ALT_PARTY_RANGE, npc, oid, includeZ)`
    /// against `ctx.npc` — the range check CT_0 quests apply to party members.
    pub fn in_party_range(&self, oid: i32, include_z: bool) -> bool {
        let range = self.world.cfg.character.alt_party_range;
        self.in_range_of_npc(oid, range, include_z)
    }

    /// `player.isNewbie()` — CT_0: `AltNewCharAlwaysIsNewbie || _newbie`,
    /// `_newbie` being "first character created on the account" (the
    /// `characters.newbie` column).
    ///
    pub fn is_newbie(&self) -> bool {
        crate::game_loop::character::is_newbie(self.world, self.player)
    }

    /// `quest.getDescription()` — the `super(id, "…")` title.
    pub fn quest_description(&self) -> &'static str {
        self.script.description()
    }
}
