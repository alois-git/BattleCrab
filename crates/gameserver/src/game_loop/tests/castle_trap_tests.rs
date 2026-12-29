//! The traps, life towers and headquarters of Gludio, with the real datapack.

use super::*;
use crate::data::DIST_GAME;
use crate::game_loop::npc::npc_do_die;
use crate::game_loop::siege::treasury::set_trap_upgrade;
use crate::game_loop::siege::{attackable_siege_tower, capture, end_siege, start_siege};
use crate::game_loop::space::effect_zones::{SWEEP_PERIOD, active_swamp_at, damage_zone_tick};
use crate::model::clan::Clan;
use crate::model::components::stats::Vitals;
use crate::model::siege::{Siege, SiegeClanType};
use crate::network::server_packets::sm_ids;

const GLUDIO: i32 = 1;
const OWNER_CLAN: i32 = 500;
const ATTACKING_CLAN: i32 = 700;
const DEFENDER: i32 = 9201;
const ATTACKER: i32 = 9202;

const LIFE_TOWER: i32 = 13002;
const FLAME_TOWER: i32 = 13004;
const HEADQUARTERS: i32 = 35062;

/// The first flame tower keeps a slowing and a damaging trap working here.
const FIRST_TRAP: (i32, i32, i32) = (-18100, 110_900, -2500);
const SECOND_TRAP: (i32, i32, i32) = (-19000, 107_300, -2500);
const BOUGHT: i32 = 1;

struct Gludio {
    world: World,
    defender_rx: UnboundedReceiver<bytes::Bytes>,
    _attacker_rx: UnboundedReceiver<bytes::Bytes>,
    _channels: Box<dyn std::any::Any>,
}

impl Gludio {
    /// A defender and an attacker stand in the first trap.
    fn with_trap_levels(levels: [i32; 2]) -> Self {
        let (mut world, db, links) = quest_test_world();
        world.data.npc_data = dist::npcs_owned();
        world.data.zone_data = crate::data::zone_data::ZoneData::load_from(DIST_GAME);
        world.data.map_region = crate::data::MapRegionData::load_from(DIST_GAME);
        world.data.stat_bonus = crate::data::StatBonus::load_from(DIST_GAME);
        world.data.siege_towers = crate::data::siege_data::load_siege_towers(DIST_GAME);
        world.data.flame_towers = crate::data::siege_data::load_flame_towers(DIST_GAME);
        world.castles = vec![castle_row(GLUDIO, "Gludio")];
        for (clan_id, leader, castle_id) in [
            (OWNER_CLAN, DEFENDER, GLUDIO),
            (ATTACKING_CLAN, ATTACKER, 0),
        ] {
            let clan = Clan {
                castle_id,
                members: vec![clan_leader(leader)],
                ..test_clan(clan_id, leader)
            };
            world.clans.insert(clan_id, clan);
        }
        let mut siege = Siege::new(GLUDIO);
        siege.add_clan(ATTACKING_CLAN, SiegeClanType::Attacker);
        world.sieges.insert(GLUDIO, siege);
        for (tower_index, level) in levels.into_iter().enumerate() {
            set_trap_upgrade(&mut world, GLUDIO, tower_index as i32, level);
        }
        let defender_rx = log_in(&mut world, DEFENDER, OWNER_CLAN);
        let attacker_rx = log_in(&mut world, ATTACKER, ATTACKING_CLAN);
        Self {
            world,
            defender_rx,
            _attacker_rx: attacker_rx,
            _channels: Box::new((db, links)),
        }
    }

    fn start_siege(&mut self) {
        start_siege(&mut self.world, GLUDIO);
        assert!(self.world.sieges[&GLUDIO].in_progress);
        self.put_everybody_at(FIRST_TRAP);
    }

    /// Starting a siege sends some people away.
    fn put_everybody_at(&mut self, (x, y, z): (i32, i32, i32)) {
        for oid in [DEFENDER, ATTACKER] {
            let pos = self.world.objects.get_component_mut::<Position>(&oid);
            let pos = pos.unwrap();
            (pos.x, pos.y, pos.z) = (x, y, z);
            crate::game_loop::space::zones::revalidate_zone(&mut self.world, oid, true);
        }
    }

    fn slows_down(&self, oid: i32) -> bool {
        active_swamp_at(&self.world, oid).is_some()
    }

    /// The HP that the player loses in 30 seconds.
    fn trap_damage(&mut self, oid: i32) -> f64 {
        let vitals = self
            .world
            .objects
            .get_component_mut::<Vitals>(&oid)
            .unwrap();
        vitals.max_hp = 100_000;
        vitals.cur_hp = 100_000.0;
        for _ in 0..300 / SWEEP_PERIOD {
            self.world.tick += SWEEP_PERIOD;
            damage_zone_tick(&mut self.world);
        }
        let vitals = self.world.objects.get_component::<Vitals>(&oid).unwrap();
        100_000.0 - vitals.cur_hp
    }

    fn tower(&self, npc_id: i32) -> i32 {
        let npcs = &self.world.sieges[&GLUDIO].battlefield_npcs;
        let tower = npcs.iter().find(|npc| npc.spawn.npc_id == npc_id).unwrap();
        tower.npc_oid.unwrap()
    }

    fn defender_was_told(&mut self, message_id: i16) -> bool {
        has_system_message(&drain(&mut self.defender_rx), message_id)
    }

    fn assert_no_trap_works(&mut self) {
        assert!(!self.slows_down(ATTACKER));
        assert_eq!(self.trap_damage(ATTACKER), 0.0);
    }
}

fn log_in(world: &mut World, oid: i32, clan_id: i32) -> UnboundedReceiver<bytes::Bytes> {
    let (x, y, z) = FIRST_TRAP;
    let rx = ingame_player(world, oid as u32, oid, x, y, z);
    let player = world.objects.get_component_mut::<Player>(&oid).unwrap();
    player.clan_id = clan_id;
    rx
}

#[test]
fn traps_stop_the_attackers_and_spare_the_defenders() {
    let mut gludio = Gludio::with_trap_levels([BOUGHT, BOUGHT]);
    gludio.assert_no_trap_works();

    gludio.start_siege();

    assert!(gludio.defender_was_told(sm_ids::A_TRAP_DEVICE_HAS_BEEN_TRIPPED));
    assert!(gludio.slows_down(ATTACKER));
    assert!(!gludio.slows_down(DEFENDER));
    assert!(gludio.trap_damage(ATTACKER) > 0.0);
    assert_eq!(gludio.trap_damage(DEFENDER), 0.0);
}

#[test]
fn only_the_traps_that_were_bought_work() {
    let mut gludio = Gludio::with_trap_levels([0, 0]);
    gludio.start_siege();
    gludio.assert_no_trap_works();

    let mut gludio = Gludio::with_trap_levels([BOUGHT, 0]);
    gludio.start_siege();
    assert!(gludio.slows_down(ATTACKER));
    assert!(gludio.trap_damage(ATTACKER) > 0.0);
    gludio.put_everybody_at(SECOND_TRAP);
    gludio.assert_no_trap_works();
}

#[test]
fn a_fallen_flame_tower_stops_its_own_traps() {
    let mut gludio = Gludio::with_trap_levels([BOUGHT, BOUGHT]);
    gludio.start_siege();
    let first_tower = gludio.tower(FLAME_TOWER);
    let _ = gludio.defender_was_told(0);

    npc_do_die(&mut gludio.world, first_tower, ATTACKER);

    assert!(gludio.defender_was_told(sm_ids::THE_TRAP_DEVICE_HAS_BEEN_STOPPED));
    gludio.put_everybody_at(FIRST_TRAP);
    gludio.assert_no_trap_works();
    gludio.put_everybody_at(SECOND_TRAP);
    assert!(gludio.slows_down(ATTACKER));
}

#[test]
fn traps_stop_when_the_castle_is_captured() {
    let mut gludio = Gludio::with_trap_levels([BOUGHT, BOUGHT]);
    gludio.start_siege();

    capture(&mut gludio.world, GLUDIO, ATTACKING_CLAN);

    for trap in [FIRST_TRAP, SECOND_TRAP] {
        gludio.put_everybody_at(trap);
        assert!(!gludio.slows_down(ATTACKER) && !gludio.slows_down(DEFENDER));
    }
    assert_eq!(npc_count(&mut gludio.world, FLAME_TOWER), 0);
    assert_eq!(npc_count(&mut gludio.world, LIFE_TOWER), 3);
}

#[test]
fn traps_stop_when_the_siege_ends() {
    let mut gludio = Gludio::with_trap_levels([BOUGHT, BOUGHT]);
    gludio.start_siege();

    end_siege(&mut gludio.world, GLUDIO);

    gludio.put_everybody_at(FIRST_TRAP);
    gludio.assert_no_trap_works();
}

#[test]
fn only_the_attackers_can_attack_the_towers() {
    let mut gludio = Gludio::with_trap_levels([0, 0]);
    gludio.start_siege();
    for npc_id in [LIFE_TOWER, FLAME_TOWER] {
        let tower = gludio.tower(npc_id);
        assert!(attackable_siege_tower(&gludio.world, tower, ATTACKER));
        assert!(!attackable_siege_tower(&gludio.world, tower, DEFENDER));
    }
}

/// The values the NPCs really have in the game, after every bonus.
#[test]
fn towers_and_headquarters_have_the_official_strength() {
    let mut gludio = Gludio::with_trap_levels([0, 0]);
    let mut strength = |npc_id: i32| {
        let world = &mut gludio.world;
        let oid = crate::game_loop::npc::spawn_npc_at(world, npc_id, -18000, 110_000, -2500, 0)
            .expect("spawned");
        let max_hp = world.objects.get_component::<Vitals>(&oid).unwrap().max_hp;
        let stats = world.objects.get_component::<CombatStats>(&oid).unwrap();
        (max_hp, stats.p_def as i32, stats.m_def as i32)
    };
    assert_eq!(strength(LIFE_TOWER), (10_000, 837, 674));
    assert_eq!(strength(FLAME_TOWER), (10_000, 837, 674));
    assert_eq!(strength(HEADQUARTERS), (50_000, 476, 383));
}
