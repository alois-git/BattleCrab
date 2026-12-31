//! `QuestCtx` NPC manipulation: spawn/despawn, casts, soul-crystal
//! absorbing, retargeting, NPC variables/say and quest timers.

use super::QuestCtx;
use super::load_quest_html;
use crate::game_loop::helpers::client_for_player;
use crate::game_loop::helpers::hp_fraction;
use crate::game_loop::net::broadcast;
use crate::game_loop::npc::cast;
use crate::game_loop::space::position::maybe_position;
use crate::game_loop::space::position::pos_of;
use crate::model::components::social::QuestTimerSeqs;
use crate::model::components::social::Quests;
use crate::model::inventory::Inventory;
use crate::model::quest::state;
use crate::network::server_packets;
use crate::scheduler::ScheduledTask;
use crate::scheduler::ms_to_ticks;
use crate::world::World;

impl<'w> QuestCtx<'w> {
    /// Whether the NPC was spoiled. Quest 417 only pays for spoiled monsters.
    pub fn npc_is_spoiled(&self) -> bool {
        self.world
            .objects
            .get_component::<crate::model::npc::Npc>(&self.npc)
            .is_some_and(|n| n.spoiler_object_id != 0)
    }

    pub fn npc_spoiler_object_id(&self) -> i32 {
        self.world
            .objects
            .get_component::<crate::model::npc::Npc>(&self.npc)
            .map(|n| n.spoiler_object_id)
            .unwrap_or(0)
    }

    pub fn delete_npc(&mut self) {
        if self.simulated {
            return;
        }
        let Some(region) = self
            .world
            .objects
            .get_component::<crate::model::components::space::RegionCell>(&self.npc)
            .map(|r| r.0)
        else {
            return;
        };
        crate::game_loop::npc::despawn_npc(self.world, self.npc, region);
    }

    /// Spawns an NPC beside the current one and makes it attack the player.
    ///
    /// `random_offset` moves x and y each by 50 to 100 in a random direction, so that
    /// several attackers do not stand on one spot.
    pub fn spawn_attacker(&mut self, npc_id: i32, random_offset: bool) -> Option<i32> {
        let target = self.player;
        self.spawn_attacker_on(npc_id, random_offset, target)
    }

    /// Like [`spawn_attacker`](Self::spawn_attacker), but the NPC attacks `target`, which
    /// can be a summon.
    pub fn spawn_attacker_on(
        &mut self,
        npc_id: i32,
        random_offset: bool,
        target_oid: i32,
    ) -> Option<i32> {
        let spawned = self.spawn_near_npc(npc_id, random_offset)?;
        crate::game_loop::ai::seed_attack(self.world, spawned, target_oid);
        Some(spawned)
    }

    /// The player's servitor, if one is out.
    pub fn owner_servitor(&self) -> Option<i32> {
        crate::game_loop::servitor::servitor_of(self.world, self.player)
    }

    /// The object id of the item that summoned the player's pet, for example a collar or a
    /// Dragonflute. `None` if no pet is out. A servitor is not a pet.
    pub fn pet_control_object_id(&self) -> Option<i32> {
        let pet = crate::game_loop::servitor::pet_of(self.world, self.player)?;
        self.world
            .objects
            .get_component::<crate::model::components::summons::PetOf>(&pet)
            .map(|p| p.collar_object_id)
    }

    /// The creature that landed the kill: the player, or their summon or pet. If the summon
    /// is already gone, it is the player.
    pub fn killing_playable(&self) -> i32 {
        if !self.attack_is_summon {
            return self.player;
        }
        crate::game_loop::servitor::servitor_of(self.world, self.player)
            .or_else(|| crate::game_loop::servitor::pet_of(self.world, self.player))
            .unwrap_or(self.player)
    }

    /// Whether a pet or a servitor is out.
    pub fn has_summon(&self) -> bool {
        crate::game_loop::servitor::pet_of(self.world, self.player).is_some()
            || crate::game_loop::servitor::servitor_of(self.world, self.player).is_some()
    }

    /// The object id of the first item of this kind in the inventory.
    pub fn item_object_id(&self, item_id: i32) -> Option<i32> {
        self.world
            .objects
            .get_component::<Inventory>(&self.player)
            .and_then(|inv| inv.first_of_item(item_id).map(|i| i.object_id))
    }

    /// The enchant level of the first such item, `None` if the player has none. A
    /// Dragonflute's enchant level is the level of its hatchling.
    pub fn item_enchant_level(&self, item_id: i32) -> Option<i32> {
        self.world
            .objects
            .get_component::<Inventory>(&self.player)
            .and_then(|inv| inv.first_of_item(item_id).map(|i| i.enchant_level))
    }

    /// Whether the other object is within `range` of the NPC, measured from centre to
    /// centre. The height only counts with `include_z`.
    pub fn in_range_of_npc(&self, other_oid: i32, range: i32, include_z: bool) -> bool {
        let pos = |oid: i32| {
            self.world
                .objects
                .get_component::<crate::model::components::space::Position>(&oid)
                .map(|p| (p.x as f64, p.y as f64, p.z as f64))
        };
        let (Some(a), Some(b)) = (pos(self.npc), pos(other_oid)) else {
            // A dead or removed creature is never in range, so it gets no reward.
            return false;
        };
        let (dx, dy) = (a.0 - b.0, a.1 - b.1);
        let d2 = dx * dx + dy * dy + if include_z { (a.2 - b.2).powi(2) } else { 0.0 };
        d2 <= (range as f64).powi(2)
    }

    pub fn schedule_despawn(&mut self, npc_oid: i32, delay_ms: u64) {
        if self.simulated {
            return;
        }
        let fire_at = self.world.tick + ms_to_ticks(delay_ms);
        self.world
            .scheduler
            .schedule(fire_at, ScheduledTask::DespawnNpc { npc_oid });
    }

    /// Makes the current NPC attack the target. [`spawn_attacker`](Self::spawn_attacker)
    /// does this with a new NPC.
    pub fn make_npc_attack(&mut self, target_oid: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::ai::seed_attack(self.world, self.npc, target_oid);
    }

    /// Remembers that the player cast the Soul Crystal skill on the NPC, and how much HP
    /// the NPC had. A second cast replaces the first.
    pub fn add_absorber(&mut self) {
        if self.simulated {
            return;
        }
        let Some(hp) = self
            .world
            .objects
            .get_component::<crate::model::components::stats::Vitals>(&self.npc)
            .map(|v| v.cur_hp)
        else {
            return;
        };
        let player = self.player;
        if let Some(a) = self
            .world
            .objects
            .get_component_mut::<crate::model::npc::Absorbers>(&self.npc)
        {
            a.0.insert(player, hp);
        } else {
            let mut a = crate::model::npc::Absorbers::default();
            a.0.insert(player, hp);
            self.world.objects.add_components(&self.npc, a);
        }
    }

    /// Whether the player cast the Soul Crystal skill on the NPC while it had at most half
    /// its HP.
    pub fn killer_absorbed_below_half(&self) -> bool {
        let Some(max_hp) = self
            .world
            .objects
            .get_component::<crate::model::components::stats::Vitals>(&self.npc)
            .map(|v| v.max_hp)
        else {
            return false;
        };
        self.world
            .objects
            .get_component::<crate::model::npc::Absorbers>(&self.npc)
            .and_then(|a| a.0.get(&self.player).copied())
            .is_some_and(|hp| hp <= max_hp as f64 / 2.0)
    }

    /// Whether someone has cast the Soul Crystal skill on the NPC.
    pub fn npc_is_absorbed(&self) -> bool {
        self.world
            .objects
            .get_component::<crate::model::npc::Absorbers>(&self.npc)
            .is_some_and(|a| !a.0.is_empty())
    }

    pub fn reset_absorbers(&mut self) {
        if self.simulated {
            return;
        }
        if let Some(a) = self
            .world
            .objects
            .get_component_mut::<crate::model::npc::Absorbers>(&self.npc)
        {
            a.0.clear();
        }
    }

    pub fn npc_name(&self) -> String {
        crate::game_loop::npc::npc_template_name(self.world, self.npc_id)
    }

    /// Whether the member is near enough to the player to share in a kill (`AltPartyRange`,
    /// with the height).
    pub fn within_party_range_of_player(&self, member: i32) -> bool {
        let range = f64::from(self.world.cfg.character.alt_party_range);
        crate::geo::distance::within_3d(self.world, member, self.player, range)
    }

    pub fn soul_crystal_data(&self) -> &crate::data::SoulCrystalData {
        &self.world.data.soul_crystal_data
    }

    /// The item id of the player's only soul crystal. `None` if they have none or several,
    /// because then none of them grows.
    pub fn single_soul_crystal(&self) -> Option<i32> {
        let inv = self
            .world
            .objects
            .get_component::<Inventory>(&self.player)?;
        let scd = &self.world.data.soul_crystal_data;
        let mut found = None;
        for item in inv.items() {
            if scd.crystal(item.item_id).is_some() {
                if found.is_some() {
                    return None;
                }
                found = Some(item.item_id);
            }
        }
        found
    }

    /// The NPC says a text in the chat nearby.
    pub fn npc_say_text(&self, text: &str) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::say::npc_say_text(self.world, self.npc, text);
    }

    /// Like the other text bubble, but from any NPC and not only the one of this event.
    pub fn broadcast_npc_text(&self, npc_oid: i32, text: &str) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::say::npc_say_text(self.world, npc_oid, text);
    }

    /// Seed aggro from an arbitrary npc onto a target (npc-vs-npc), for the Saga
    /// finale where the companion and boss duel each other.
    pub fn seed_npc_attack(&mut self, npc_oid: i32, target_oid: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::ai::seed_attack(self.world, npc_oid, target_oid);
    }

    /// The NPC's HP as a share from 0 to 1. A missing NPC counts as full, so that "below X
    /// %" checks fail.
    pub fn npc_hp_ratio(&self) -> f64 {
        hp_fraction(self.world, self.npc).unwrap_or(1.0)
    }

    /// Makes an NPC cast a skill with its effects. [`cast_visual_at`](Self::cast_visual_at)
    /// only shows the animation.
    ///
    /// Returns whether the cast started. It does not start for an unknown skill or if the
    /// NPC may not cast now.
    pub fn npc_cast(
        &mut self,
        caster_oid: i32,
        target_oid: i32,
        skill_id: i32,
        level: i32,
    ) -> bool {
        !self.simulated && cast::cast_skill(self.world, caster_oid, target_oid, skill_id, level)
    }

    /// Shows a cast from one creature at another, without any effect, to everyone nearby.
    /// Pass the same id twice for a cast on oneself.
    ///
    /// [`cast_visual`](Self::cast_visual) shows the player and the NPC each casting on
    /// themselves.
    pub fn cast_visual_at(
        &self,
        caster_oid: i32,
        target_oid: i32,
        skill_id: i32,
        level: i32,
        hit_time: i32,
    ) {
        if self.simulated {
            return;
        }
        let at = |oid: i32| {
            self.world
                .objects
                .get_component::<crate::model::components::space::Position>(&oid)
                .map(|p| (oid, p.x, p.y, p.z))
        };
        let (Some(caster), Some(target)) = (at(caster_oid), at(target_oid)) else {
            return;
        };
        let Some(region) = self
            .world
            .objects
            .get_component::<crate::model::components::space::RegionCell>(&caster_oid)
            .map(|r| r.0)
        else {
            return;
        };
        let pkt = server_packets::magic_skill_use_raw(caster, target, skill_id, level, hit_time);
        broadcast::broadcast_near_region(self.world, region, &pkt);
    }

    /// Shows the NPC and the player each casting the skill on themselves, without any
    /// effect.
    pub fn cast_visual(&self, skill_id: i32, level: i32) {
        if self.simulated {
            return;
        }
        for oid in [self.player, self.npc] {
            let pos = maybe_position(self.world, oid);
            let region = self
                .world
                .objects
                .get_component::<crate::model::components::space::RegionCell>(&oid)
                .map(|r| r.0);
            if let (Some(pos), Some(region)) = (pos, region) {
                let pkt = server_packets::magic_skill_use_raw(
                    (oid, pos.x, pos.y, pos.z),
                    (oid, pos.x, pos.y, pos.z),
                    skill_id,
                    level,
                    6000,
                );
                broadcast::broadcast_near_region(self.world, region, &pkt);
            }
        }
    }

    /// Whether the object `oid` is dead (or gone). Used by the arcana-duel
    /// `KILLED_ATTACKER` timer to tell whether the challenger's servitor fell.
    pub fn is_oid_dead(&self, oid: i32) -> bool {
        self.world
            .objects
            .get_component::<crate::model::components::stats::Vitals>(&oid)
            .is_none_or(|v| v.dead)
    }

    /// Spawns an NPC at a fixed place and makes it attack the player.
    pub fn spawn_attacker_at(&mut self, npc_id: i32, x: i32, y: i32, z: i32) -> Option<i32> {
        if self.simulated {
            return None;
        }
        let spawned = crate::game_loop::npc::spawn_unseen_npc_at(self.world, npc_id, x, y, z, -1)?;
        crate::game_loop::npc::introduce_npc(self.world, spawned);
        self.link_summoned(spawned);
        crate::game_loop::ai::seed_attack(self.world, spawned, self.player);
        Some(spawned)
    }

    /// Spawns an NPC beside the current one. Unlike
    /// [`spawn_attacker`](Self::spawn_attacker), it does not attack the player.
    pub fn spawn_near_npc(&mut self, npc_id: i32, random_offset: bool) -> Option<i32> {
        if self.simulated {
            return None;
        }
        let (mut x, mut y, z) = pos_of(self.world, self.npc)?;
        if random_offset {
            for axis in [&mut x, &mut y] {
                let offset = self.world.roll(51) + 50; // Rnd.get(50, 100)
                let sign = if self.world.roll(2) == 0 { -1 } else { 1 };
                *axis += offset * sign;
            }
        }
        let spawned = crate::game_loop::npc::spawn_unseen_npc_at(self.world, npc_id, x, y, z, -1)?;
        crate::game_loop::npc::introduce_npc(self.world, spawned);
        self.link_summoned(spawned);
        Some(spawned)
    }

    /// Makes a random party member with this quest the acting player. Returns whether there
    /// was one.
    ///
    /// With `condition` -1 the quest only has to be started, otherwise it must be at that
    /// condition. The killer counts `player_chance` times, so their chance is higher. The
    /// chosen player must be within `AltPartyRange` of the NPC. A player without a party is
    /// the only candidate.
    pub fn retarget_random_party_member(&mut self, condition: i32, player_chance: i32) -> bool {
        let name = self.script.name();
        let qualifies = |world: &World, oid: i32| {
            world
                .objects
                .get_component::<Quests>(&oid)
                .and_then(|q| q.0.get(name))
                .is_some_and(|qs| {
                    if condition == -1 {
                        qs.state == state::STARTED
                    } else {
                        qs.state == state::STARTED && qs.cond() == condition
                    }
                })
        };
        let killer = self.player;
        let members: Vec<i32> =
            crate::game_loop::party::party_members(self.world, killer).unwrap_or_default();
        let in_range = |world: &World, oid: i32, npc: i32| {
            if npc == 0 {
                return true;
            }
            crate::geo::distance::within_3d(
                world,
                oid,
                npc,
                f64::from(world.cfg.character.alt_party_range),
            )
        };
        if members.is_empty() {
            // The range also counts for a player without a party.
            return qualifies(self.world, killer) && in_range(self.world, killer, self.npc);
        }
        let mut candidates: Vec<i32> = Vec::new();
        if qualifies(self.world, killer) {
            for _ in 0..player_chance.max(1) {
                candidates.push(killer);
            }
        }
        for &m in &members {
            if m != killer && qualifies(self.world, m) {
                candidates.push(m);
            }
        }
        if candidates.is_empty() {
            return false;
        }
        let pick = candidates[self.world.roll(candidates.len() as i32) as usize];
        // Must be within `AltPartyRange` of the NPC, with the height.
        if !in_range(self.world, pick, self.npc) {
            return false;
        }
        self.player = pick;
        self.client_id = client_for_player(self.world, pick).unwrap_or(0);
        true
    }

    /// Spawns an NPC at a fixed place. It attacks nobody.
    pub fn spawn_bystander_at(&mut self, npc_id: i32, x: i32, y: i32, z: i32) -> Option<i32> {
        if self.simulated {
            return None;
        }
        let spawned = crate::game_loop::npc::spawn_unseen_npc_at(self.world, npc_id, x, y, z, 0)?;
        crate::game_loop::npc::introduce_npc(self.world, spawned);
        self.link_summoned(spawned);
        Some(spawned)
    }

    /// Remembers that the current NPC summoned this one, for
    /// [`summoned_npc_count`](Self::summoned_npc_count).
    fn link_summoned(&mut self, spawned: i32) {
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

    /// How many of the NPCs that this one summoned are still in the world. Scripts use it
    /// to limit the spawns of a dialog that is clicked again and again. Corpses count until
    /// they disappear.
    pub fn summoned_npc_count(&self) -> usize {
        use crate::model::components::summons::SummonedNpcs;
        self.world
            .objects
            .get_component::<SummonedNpcs>(&self.npc)
            .map(|l| {
                l.0.iter()
                    .filter(|oid| {
                        self.world
                            .objects
                            .has_component::<crate::model::npc::Npc>(oid)
                    })
                    .count()
            })
            .unwrap_or(0)
    }

    /// An NPC variable, 0 if it is not set.
    pub fn npc_var_int(&self, key: &str) -> i32 {
        self.world
            .objects
            .get_component::<crate::model::npc::Npc>(&self.npc)
            .and_then(|n| n.vars.get(key).copied())
            .unwrap_or(0)
    }

    pub fn set_npc_var_int(&mut self, key: &str, value: i32) {
        if self.simulated {
            return;
        }
        if let Some(n) = self
            .world
            .objects
            .get_component_mut::<crate::model::npc::Npc>(&self.npc)
        {
            n.vars.insert(key.to_string(), value);
        }
    }

    /// 0 without a weapon.
    pub fn equipped_weapon_id(&self) -> i32 {
        self.world
            .objects
            .get_component::<Inventory>(&self.player)
            .map(|inv| inv.paperdoll_item_id(crate::model::inventory::PaperdollSlot::RHand))
            .unwrap_or(0)
    }

    /// Whether the player fights with bare hands or a fist weapon.
    pub fn is_bare_or_fist_handed(&self) -> bool {
        let weapon = self.equipped_weapon_id();
        if weapon == 0 {
            return true;
        }
        matches!(
            self.world.data.item_data.weapon_type(weapon),
            crate::data::item_data::kinds::WeaponType::Fist
                | crate::data::item_data::kinds::WeaponType::DualFist
        )
    }

    pub fn npc_say(&mut self, npc_string_id: i32) {
        if self.simulated {
            return;
        }
        crate::game_loop::npc::say::npc_say(self.world, self.npc, npc_string_id);
    }

    /// Like [`Self::npc_say`], but only the player of this event sees it.
    pub fn npc_say_to_player(&mut self, npc_string_id: i32) {
        let Some(npc) = self
            .world
            .objects
            .get_component::<crate::model::npc::Npc>(&self.npc)
        else {
            return;
        };
        let Some(pkt) = crate::game_loop::npc::say::npc_string_packet(
            self.npc,
            npc.npc_id,
            server_packets::CHAT_NPC_GENERAL,
            npc_string_id,
            None,
        ) else {
            return;
        };
        self.send(pkt);
    }

    pub fn already_completed_html(&self) -> String {
        crate::data::htm_cache::read_htm_for(
            self.world,
            self.player,
            format!("{}data/html/alreadycompleted.htm", self.world.data.root),
        )
        .unwrap_or_else(|| {
            "<html><body>This quest has already been completed.</body></html>".to_string()
        })
    }

    /// The content of one of the script's pages, for scripts that fill in placeholders.
    /// Returning the content as a result shows it. Empty if the file is missing. A name
    /// that starts with `data/` is read from the data folder.
    pub fn get_htm(&self, filename: &str) -> String {
        if filename.starts_with("data/") && !filename.contains("..") {
            let path = format!("{}{filename}", self.world.data.root);
            return crate::data::htm_cache::read_htm_for(self.world, self.player, path)
                .unwrap_or_default();
        }
        load_quest_html(self.world, self.player, &self.script, filename).unwrap_or_default()
    }

    pub fn npc_template_param_i32(&self, name: &str, default: i32) -> i32 {
        crate::game_loop::npc::npc_template(self.world, self.npc)
            .map_or(default, |t| t.ai_param_i32(name, default))
    }

    /// Empty if the id is unknown.
    pub fn item_name(&self, item_id: i32) -> String {
        self.world
            .data
            .item_data
            .get(item_id)
            .map(|t| t.name.clone())
            .unwrap_or_default()
    }

    /// Starts a timer that fires once. A running timer with the same key is replaced.
    pub fn start_quest_timer(&mut self, name: &str, delay_ms: u64) {
        if self.simulated {
            return;
        }
        let seq = self.world.next_request_seq();
        let quest = self.script.name();
        {
            let timers = self
                .world
                .objects
                .get_component_mut::<QuestTimerSeqs>(&self.player);
            match timers {
                Some(t) => {
                    t.0.insert((quest, name.to_string()), seq);
                }
                None => {
                    let mut map = QuestTimerSeqs::default();
                    map.0.insert((quest, name.to_string()), seq);
                    self.world.objects.add_components(&self.player, map);
                }
            }
        }
        let fire_at = self.world.tick + ms_to_ticks(delay_ms);
        self.world.scheduler.schedule(
            fire_at,
            ScheduledTask::QuestTimer {
                quest,
                name: name.to_string(),
                player: self.player,
                npc: self.npc,
                seq,
            },
        );
    }

    /// The timer still fires, but its old number makes it do nothing.
    pub fn cancel_quest_timer(&mut self, name: &str) {
        let seq = self.world.next_request_seq();
        if let Some(t) = self
            .world
            .objects
            .get_component_mut::<QuestTimerSeqs>(&self.player)
        {
            t.0.insert((self.script.name(), name.to_string()), seq);
        }
    }
}
