//! What happens to the people, doors and headquarters of a castle siege besides the fight for
//! the castle itself.

use super::*;

use crate::data::castle_zone_data::CastleRespawnPoints;
use crate::data::door_data::{DoorOpenMethod, DoorTemplate};
use crate::data::zone_data::ZoneKind;
use crate::game_loop::servitor::{servitor_of, summon_servitor};
use crate::game_loop::siege::{self, capture, end_siege, engrave, place_siege_flag, start_siege};
use crate::model::door::Door;
use crate::model::seven_signs::{Cabal, Period, Seal};
use crate::model::siege::{Siege, SiegeClanType};
use crate::network::server_packets::sm_ids;

const CASTLE: i32 = 3;
const OTHER_CASTLE: i32 = 4;

const OWNERS: i32 = 500;
const OWNER_LEADER: i32 = 5001;
const DEFENDERS: i32 = 600;
const DEFENDER_LEADER: i32 = 6001;
const ATTACKERS: i32 = 700;
const ATTACKER_LEADER: i32 = 7001;
const RIVALS: i32 = 800;
const RIVAL_LEADER: i32 = 8001;

const SIEGE_GOLEM: i32 = 14737;
const SWOOP_CANNON: i32 = 14839;
const HEADQUARTERS: i32 = 35062;

const INSIDE_CASTLE: (i32, i32) = (100, 100);
/// Next to the castle, and headquarters may be built here.
const FIELD: (i32, i32) = (2000, 2000);

const CASTLE_RESTART: (i32, i32) = (500, 500);
const NEAREST_TOWN: (i32, i32) = (20_000, 20_000);
const CASTLE_VILLAGE: (i32, i32) = (50_000, 50_000);
const OUTSIDE_THE_CASTLE: (i32, i32) = (1_200, 1_200);

const TICKS_PER_SECOND: u64 = 10;
const TICKS_PER_MINUTE: u64 = 600;

struct Battle {
    world: World,
    receivers: std::collections::HashMap<i32, UnboundedReceiver<bytes::Bytes>>,
}

impl Battle {
    /// Before the siege. The leader of each clan is on the field.
    fn new() -> Self {
        let (mut world, _db, _l) = combat_test_world();
        world.id_pool = 0x6000_0000..0x6000_1000;
        world.castles = vec![
            castle_row(CASTLE, "Giran"),
            castle_row(OTHER_CASTLE, "Oren"),
        ];
        with_town_at(&mut world, 0, (NEAREST_TOWN.0, NEAREST_TOWN.1, 0));
        insert_siege_zone(&mut world, CASTLE, -5000, 5000, -5000, 5000);
        insert_castle_zone(&mut world, ZoneKind::Castle, CASTLE, (0, 1000), (0, 1000));
        insert_hq_zone(&mut world, CASTLE, 1500, 5000, 1500, 5000);
        world.data.castle_restart_points.insert(
            CASTLE,
            CastleRespawnPoints {
                spawn: vec![(CASTLE_RESTART.0, CASTLE_RESTART.1, 0)],
                other: vec![(CASTLE_VILLAGE.0, CASTLE_VILLAGE.1, 0)],
                banish: vec![(OUTSIDE_THE_CASTLE.0, OUTSIDE_THE_CASTLE.1, 0)],
                ..Default::default()
            },
        );
        for (npc_id, type_name) in [
            (SIEGE_GOLEM, "Servitor"),
            (SWOOP_CANNON, "Servitor"),
            (HEADQUARTERS, "Npc"),
        ] {
            let mut template = crate::data::npc_data::default_template(npc_id);
            template.type_name = type_name.into();
            template.base_hp_max = 1000.0;
            template.base_mp_max = 1000.0;
            if type_name == "Servitor" {
                template.race = Some(crate::enums::Race::SiegeWeapon as i32);
            }
            world.data.npc_data.insert_for_test(template);
        }

        let mut siege = Siege::new(CASTLE);
        let mut receivers = std::collections::HashMap::new();
        let clans = [
            (OWNERS, OWNER_LEADER, SiegeClanType::Owner),
            (DEFENDERS, DEFENDER_LEADER, SiegeClanType::Defender),
            (ATTACKERS, ATTACKER_LEADER, SiegeClanType::Attacker),
            (RIVALS, RIVAL_LEADER, SiegeClanType::Attacker),
        ];
        for (client, (clan_id, leader, side)) in (1..).zip(clans) {
            siege.add_clan(clan_id, side);
            world.clans.insert(
                clan_id,
                Clan {
                    castle_id: if clan_id == OWNERS { CASTLE } else { 0 },
                    members: vec![clan_leader(leader)],
                    ..test_clan(clan_id, leader)
                },
            );
            let rx = ingame_caster(&mut world, client, leader, FIELD.0, FIELD.1);
            receivers.insert(leader, rx);
            world
                .objects
                .get_component_mut::<Player>(&leader)
                .unwrap()
                .clan_id = clan_id;
        }
        world.sieges.insert(CASTLE, siege);
        world.sieges.insert(OTHER_CASTLE, Siege::new(OTHER_CASTLE));
        Self { world, receivers }
    }

    fn started() -> Self {
        let mut battle = Self::new();
        start_siege(&mut battle.world, CASTLE);
        battle.forget_messages();
        battle
    }

    fn put(&mut self, player: i32, (x, y): (i32, i32)) {
        let position = self
            .world
            .objects
            .get_component_mut::<Position>(&player)
            .unwrap();
        (position.x, position.y, position.z) = (x, y, 0);
    }

    fn place_of(&self, player: i32) -> (i32, i32) {
        let position = self
            .world
            .objects
            .get_component::<Position>(&player)
            .unwrap();
        (position.x, position.y)
    }

    fn messages(&mut self, player: i32) -> Vec<i16> {
        let packets = drain(self.receivers.get_mut(&player).unwrap());
        ids_after_opcode(&packets, server_packets::opcodes::SYSTEM_MESSAGE)
    }

    fn forget_messages(&mut self) {
        self.receivers.values_mut().for_each(|rx| {
            drain(rx);
        });
    }

    /// The death window's button, as the client sends it.
    fn restart(&mut self, player: i32, client: u32, restart_type: i32) -> (i32, i32) {
        self.world
            .objects
            .get_component_mut::<Vitals>(&player)
            .unwrap()
            .dead = true;
        self.world.force_roll(0);
        let body = restart_type.to_le_bytes();
        crate::game_loop::death::handle_request_restart_point(&mut self.world, client, &body);
        self.world.clear_forced_rolls();
        self.place_of(player)
    }

    fn hold_strife(&mut self, cabal: Cabal) {
        self.world.seven_signs.period = Period::SealValidation;
        self.world.seven_signs.seal_owners[Seal::Strife.index()] = cabal;
    }

    fn sides(&self, castle_id: i32) -> Vec<i32> {
        self.world.sieges[&castle_id]
            .clans
            .iter()
            .map(|c| c.clan_id)
            .collect()
    }

    fn door(&mut self, door_id: i32, changes: impl FnOnce(&mut DoorTemplate)) -> i32 {
        let mut template = test_door(door_id, DoorOpenMethod::None);
        changes(&mut template);
        self.world.data.door_data.doors.push(template.clone());
        crate::model::door::spawn_door_for_test(&mut self.world, template)
    }
}

/// People on the field stay there when the siege starts and when it ends.
#[test]
fn only_strangers_inside_the_castle_are_moved_out() {
    let mut battle = Battle::new();
    for at_start in [true, false] {
        for player in [OWNER_LEADER, DEFENDER_LEADER, ATTACKER_LEADER] {
            battle.put(player, INSIDE_CASTLE);
        }
        battle.put(RIVAL_LEADER, FIELD);
        if at_start {
            start_siege(&mut battle.world, CASTLE);
        } else {
            end_siege(&mut battle.world, CASTLE);
        }
        assert_eq!(battle.place_of(OWNER_LEADER), INSIDE_CASTLE);
        assert_eq!(battle.place_of(DEFENDER_LEADER), INSIDE_CASTLE);
        assert_eq!(battle.place_of(ATTACKER_LEADER), CASTLE_VILLAGE);
        assert_eq!(battle.place_of(RIVAL_LEADER), FIELD);
    }
}

/// Outside of a siege, the lord can send everyone else out of the castle.
#[test]
fn the_lord_sends_strangers_out_of_the_whole_castle() {
    let mut battle = Battle::new();
    for player in [OWNER_LEADER, DEFENDER_LEADER] {
        battle.put(player, INSIDE_CASTLE);
    }
    battle.put(RIVAL_LEADER, FIELD);
    crate::game_loop::siege::banish_foreigners(&mut battle.world, CASTLE);
    assert_eq!(battle.place_of(OWNER_LEADER), INSIDE_CASTLE);
    assert_eq!(battle.place_of(RIVAL_LEADER), FIELD);
    let (x, y) = battle.place_of(DEFENDER_LEADER);
    assert!((x - OUTSIDE_THE_CASTLE.0).abs() <= 20 && (y - OUTSIDE_THE_CASTLE.1).abs() <= 20);
}

/// While Dusk holds the Seal of Strife, only the owner's alliance helps to defend.
#[test]
fn dusk_cancels_the_defenders_outside_the_owners_alliance() {
    for (strife_owner, is_allied, still_defends) in [
        (Cabal::Dusk, false, false),
        (Cabal::Dusk, true, true),
        (Cabal::Dawn, false, true),
    ] {
        let mut battle = Battle::new();
        battle.hold_strife(strife_owner);
        if is_allied {
            for clan_id in [OWNERS, DEFENDERS] {
                battle.world.clans.get_mut(&clan_id).unwrap().ally_id = 9;
            }
        }
        battle.forget_messages();
        start_siege(&mut battle.world, CASTLE);
        assert_eq!(battle.sides(CASTLE).contains(&DEFENDERS), still_defends);
        assert!(battle.sides(CASTLE).contains(&OWNERS));
        let is_told = battle.messages(DEFENDER_LEADER).contains(
            &sm_ids::THE_INFLUENCE_OF_THE_SEAL_OF_STRIFE_HAS_CAUSED_ALL_DEFENSIVE_REGISTRATIONS_TO_BE_CANCELED_EXCEPT_FOR_AN_ALLIANCE_WITH_A_CASTLE_OWNING_CLAN,
        );
        assert_eq!(is_told, !still_defends);
    }
}

#[test]
fn the_new_lord_leaves_the_sieges_of_other_castles() {
    let mut battle = Battle::started();
    let other = battle.world.sieges.get_mut(&OTHER_CASTLE).unwrap();
    other.add_clan(ATTACKERS, SiegeClanType::Attacker);
    other.add_clan(RIVALS, SiegeClanType::Attacker);
    capture(&mut battle.world, CASTLE, ATTACKERS);
    end_siege(&mut battle.world, CASTLE);
    assert_eq!(battle.sides(OTHER_CASTLE), [RIVALS]);
}

/// The attackers fight together until the castle falls for the first time.
#[test]
fn the_attackers_hear_about_their_temporary_alliance() {
    const IN_EFFECT: i16 = sm_ids::THE_TEMPORARY_ALLIANCE_OF_THE_CASTLE_ATTACKER_TEAM_IS_IN_EFFECT_IT_WILL_BE_DISSOLVED_WHEN_THE_CASTLE_LORD_IS_REPLACED;
    const DISSOLVED: i16 =
        sm_ids::THE_TEMPORARY_ALLIANCE_OF_THE_CASTLE_ATTACKER_TEAM_HAS_BEEN_DISSOLVED;
    let mut battle = Battle::new();
    battle.forget_messages();
    start_siege(&mut battle.world, CASTLE);
    assert!(battle.messages(RIVAL_LEADER).contains(&IN_EFFECT));
    assert!(!battle.messages(OWNER_LEADER).contains(&IN_EFFECT));
    capture(&mut battle.world, CASTLE, ATTACKERS);
    assert!(battle.messages(RIVAL_LEADER).contains(&DISSOLVED));
    assert!(!battle.messages(OWNER_LEADER).contains(&DISSOLVED));
}

#[test]
fn both_sides_hear_how_much_time_is_left() {
    let mut battle = Battle::started();
    for (ticks, expected) in [
        (59 * TICKS_PER_MINUTE, None),
        (
            TICKS_PER_MINUTE,
            Some(sm_ids::S1_HOUR_S_UNTIL_CASTLE_SIEGE_CONCLUSION),
        ),
        (
            30 * TICKS_PER_MINUTE,
            Some(sm_ids::S1_MINUTE_S_UNTIL_CASTLE_SIEGE_CONCLUSION),
        ),
        (
            28 * TICKS_PER_MINUTE,
            Some(sm_ids::S1_MINUTE_S_UNTIL_CASTLE_SIEGE_CONCLUSION),
        ),
        (
            2 * TICKS_PER_MINUTE - 5 * TICKS_PER_SECOND,
            Some(sm_ids::CASTLE_SIEGE_S1_SECOND_S_LEFT),
        ),
        (
            5 * TICKS_PER_SECOND,
            Some(sm_ids::THE_SIEGE_OF_S1_HAS_FINISHED),
        ),
    ] {
        battle.forget_messages();
        advance_ticks(&mut battle.world, ticks);
        for player in [OWNER_LEADER, RIVAL_LEADER] {
            let messages = battle.messages(player);
            match expected {
                Some(message) => assert!(messages.contains(&message), "{messages:?}"),
                None => assert!(messages.is_empty(), "{messages:?}"),
            }
        }
    }
}

const ARTIFACT: i32 = NPC_OID + 20;

/// A cast can end after the siege did. And a castle changes hands at most once in five
/// minutes.
#[test]
fn an_engraving_counts_only_in_a_siege_and_every_five_minutes() {
    let mut battle = Battle::started();
    add_test_npc(
        &mut battle.world,
        ARTIFACT,
        35147,
        "Artefact",
        20,
        100,
        100,
        0,
    );
    let lord = |battle: &Battle| siege::owner_clan_id_opt(&battle.world, CASTLE);
    let engrave_by = |battle: &mut Battle, leader: i32| {
        battle.put(leader, INSIDE_CASTLE);
        engrave(&mut battle.world, leader, ARTIFACT);
    };

    engrave_by(&mut battle, DEFENDER_LEADER);
    assert_eq!(lord(&battle), Some(OWNERS), "a defender engraves nothing");
    engrave_by(&mut battle, ATTACKER_LEADER);
    assert_eq!(lord(&battle), Some(ATTACKERS));
    battle.world.tick += 5 * TICKS_PER_MINUTE - 1;
    engrave_by(&mut battle, RIVAL_LEADER);
    assert_eq!(lord(&battle), Some(ATTACKERS), "too soon");
    battle.world.tick += 1;
    engrave_by(&mut battle, RIVAL_LEADER);
    assert_eq!(lord(&battle), Some(RIVALS));

    battle.world.tick += 5 * TICKS_PER_MINUTE;
    let siege = battle.world.sieges.get_mut(&CASTLE).unwrap();
    siege.in_progress = false;
    engrave_by(&mut battle, ATTACKER_LEADER);
    assert_eq!(lord(&battle), Some(RIVALS), "the siege is over");
}

/// A lord always finds the way home. Someone else's defender restarts in the castle too, but
/// not a member of Dusk.
#[test]
fn who_restarts_in_the_castle() {
    const TO_CASTLE: i32 = 2;
    let mut battle = Battle::started();
    battle.put(OWNER_LEADER, (-90_000, -90_000));
    assert_eq!(battle.restart(OWNER_LEADER, 1, TO_CASTLE), CASTLE_RESTART);
    assert_eq!(
        battle.restart(DEFENDER_LEADER, 2, TO_CASTLE),
        CASTLE_RESTART
    );

    battle
        .world
        .seven_signs
        .sign_up(DEFENDER_LEADER, Cabal::Dusk, Seal::Strife);
    battle
        .world
        .seven_signs
        .sign_up(OWNER_LEADER, Cabal::Dusk, Seal::Strife);
    battle.put(DEFENDER_LEADER, FIELD);
    assert_eq!(battle.restart(DEFENDER_LEADER, 2, TO_CASTLE), NEAREST_TOWN);
    assert_eq!(battle.restart(OWNER_LEADER, 1, TO_CASTLE), CASTLE_RESTART);
}

/// While Dawn holds the Seal of Strife, the dead of a siege walk further.
#[test]
fn the_seal_of_strife_decides_which_village_the_dead_go_to() {
    const TO_VILLAGE: i32 = 0;
    for (strife_owner, village) in [
        (Cabal::None, NEAREST_TOWN),
        (Cabal::Dusk, NEAREST_TOWN),
        (Cabal::Dawn, CASTLE_VILLAGE),
    ] {
        let mut battle = Battle::started();
        battle.hold_strife(strife_owner);
        assert_eq!(battle.restart(ATTACKER_LEADER, 3, TO_VILLAGE), village);
        end_siege(&mut battle.world, CASTLE);
        battle.put(ATTACKER_LEADER, FIELD);
        assert_eq!(battle.restart(ATTACKER_LEADER, 3, TO_VILLAGE), NEAREST_TOWN);
    }
}

#[test]
fn a_capture_removes_the_siege_golems() {
    let mut battle = Battle::started();
    let (x, y) = FIELD;
    summon_servitor(&mut battle.world, RIVAL_LEADER, SIEGE_GOLEM, 1, 1200, 0, 0).unwrap();
    battle.put(RIVAL_LEADER, (x, y));
    assert!(servitor_of(&battle.world, RIVAL_LEADER).is_some());
    capture(&mut battle.world, CASTLE, ATTACKERS);
    assert!(servitor_of(&battle.world, RIVAL_LEADER).is_none());
}

/// Gates stand open in peace if their template says so, and every broken one is repaired.
#[test]
fn doors_return_to_their_usual_state_after_the_siege() {
    let mut battle = Battle::new();
    let gate = battle.door(24190001, |door| door.open_by_default = true);
    let wall = battle.door(24190002, |door| door.is_wall = true);
    for door in [gate, wall] {
        battle.put(door, FIELD);
    }
    let door_state = |battle: &Battle, door: i32| {
        let door = battle.world.objects.get_component::<Door>(&door).unwrap();
        (
            door.current_hp,
            battle.world.geo.doors.is_open(door.door_id),
        )
    };
    start_siege(&mut battle.world, CASTLE);
    assert_eq!(door_state(&battle, gate), (1000, false));

    let golem = summon_servitor(
        &mut battle.world,
        ATTACKER_LEADER,
        SIEGE_GOLEM,
        1,
        1200,
        0,
        0,
    )
    .unwrap();
    battle.forget_messages();
    assert!(siege::damage_door(&mut battle.world, golem, gate, 1000));
    let messages = battle.messages(DEFENDER_LEADER);
    assert!(messages.contains(&sm_ids::THE_CASTLE_GATE_HAS_BEEN_BROKEN_DOWN));
    assert!(siege::damage_door(&mut battle.world, golem, wall, 1000));
    let messages = battle.messages(DEFENDER_LEADER);
    assert!(
        messages.contains(
            &sm_ids::STONES_AND_MORTAR_TUMBLE_TO_THE_EARTH_THE_CASTLE_WALL_HAS_TAKEN_DAMAGE
        )
    );
    assert!(
        battle.messages(ATTACKER_LEADER).is_empty(),
        "only the defenders"
    );

    end_siege(&mut battle.world, CASTLE);
    assert_eq!(door_state(&battle, gate), (1000, true));
    assert_eq!(door_state(&battle, wall), (1000, false));
}

fn hit_npc(world: &mut World, npc: i32, attacker: i32) {
    crate::game_loop::combat::npc_receive_damage(world, npc, attacker, 10.0, true);
}

fn hp_of(world: &World, npc: i32) -> f64 {
    world.objects.get_component::<Vitals>(&npc).unwrap().cur_hp
}

/// The Swoop Cannon is a weapon against people.
#[test]
fn a_swoop_cannon_damages_neither_doors_nor_headquarters() {
    let mut battle = Battle::started();
    let gate = battle.door(24190001, |_| ());
    battle.put(gate, FIELD);
    assert!(place_siege_flag(&mut battle.world, RIVAL_LEADER, false));
    let flag = battle.world.sieges[&CASTLE].flag_of(RIVALS).unwrap();
    for (weapon, does_damage) in [(SWOOP_CANNON, false), (SIEGE_GOLEM, true)] {
        let summon =
            summon_servitor(&mut battle.world, ATTACKER_LEADER, weapon, 1, 1200, 0, 0).unwrap();
        assert_eq!(
            siege::can_damage_door(&battle.world, summon, gate),
            does_damage
        );
        let hp_before = hp_of(&battle.world, flag);
        hit_npc(&mut battle.world, flag, summon);
        assert_eq!(hp_of(&battle.world, flag) < hp_before, does_damage);
        crate::game_loop::servitor::unsummon_servitor(&mut battle.world, ATTACKER_LEADER);
    }
}

/// The clan is warned when its headquarters is hit, but not at every hit.
#[test]
fn a_clan_is_warned_of_attacks_on_its_headquarters() {
    let mut battle = Battle::started();
    assert!(place_siege_flag(&mut battle.world, RIVAL_LEADER, false));
    let flag = battle.world.sieges[&CASTLE].flag_of(RIVALS).unwrap();
    battle.forget_messages();
    let warnings_after_hits = |battle: &mut Battle| {
        for _ in 0..3 {
            hit_npc(&mut battle.world, flag, OWNER_LEADER);
        }
        assert!(
            !battle
                .messages(OWNER_LEADER)
                .contains(&sm_ids::YOUR_BASE_IS_BEING_ATTACKED)
        );
        battle
            .messages(RIVAL_LEADER)
            .into_iter()
            .filter(|id| *id == sm_ids::YOUR_BASE_IS_BEING_ATTACKED)
            .count()
    };
    assert_eq!(warnings_after_hits(&mut battle), 1);
    battle.world.tick += 29 * TICKS_PER_SECOND;
    assert_eq!(warnings_after_hits(&mut battle), 0);
    battle.world.tick += TICKS_PER_SECOND;
    assert_eq!(warnings_after_hits(&mut battle), 1);
}

#[test]
fn a_refused_headquarters_says_why() {
    let mut battle = Battle::started();
    let refusal = |battle: &mut Battle, player: i32, place: (i32, i32)| {
        battle.put(player, place);
        battle.forget_messages();
        let is_built = place_siege_flag(&mut battle.world, player, false);
        (is_built, battle.messages(player).first().copied())
    };
    assert_eq!(
        refusal(&mut battle, ATTACKER_LEADER, INSIDE_CASTLE),
        (false, Some(sm_ids::YOU_CANNOT_SET_UP_A_BASE_HERE))
    );
    assert_eq!(
        refusal(&mut battle, DEFENDER_LEADER, FIELD),
        (
            false,
            Some(sm_ids::BECAUSE_YOUR_CLAN_IS_NOT_CURRENTLY_ON_THE_OFFENSIVE_IN_A_CLAN_HALL_SIEGE_WAR_IT_CANNOT_SUMMON_ITS_BASE_CAMP)
        )
    );
    assert!(refusal(&mut battle, ATTACKER_LEADER, FIELD).0);
    assert_eq!(
        refusal(&mut battle, ATTACKER_LEADER, (4000, 4000)),
        (
            false,
            Some(sm_ids::YOU_CANNOT_BUILD_ANOTHER_HEADQUARTERS_SINCE_ONE_ALREADY_EXISTS)
        )
    );
    assert_eq!(
        refusal(&mut battle, RIVAL_LEADER, (FIELD.0 + 200, FIELD.1)),
        (
            false,
            Some(sm_ids::YOU_MAY_NOT_BUILD_YOUR_HEADQUARTERS_IN_CLOSE_PROXIMITY_TO_ANOTHER_HEADQUARTERS)
        )
    );
    assert!(refusal(&mut battle, RIVAL_LEADER, (FIELD.0 + 201, FIELD.1)).0);
}

/// A charm of the right grade saves the exp of one death on the battlefield. Dying anywhere
/// else costs exp, and the resurrection ends the charm.
#[test]
fn a_charm_of_courage_saves_the_exp_of_one_death_in_a_siege() {
    const CHARM_FOR_BEGINNERS: i32 = 8515;
    const CHARM_FROM_LEVEL_20: i32 = 8516;
    const FAR_AWAY: (i32, i32) = (-90_000, -90_000);
    let mut battle = Battle::started();
    battle.world.cfg.character.player_delevel = true;
    battle.world.data.experience = crate::data::ExperienceData::load_from(crate::data::DIST_GAME);
    let items = dist::items();
    for item_id in [CHARM_FOR_BEGINNERS, CHARM_FROM_LEVEL_20] {
        let charm = items.get(item_id).unwrap().clone();
        battle.world.data.item_data.insert_for_test(charm);
        crate::game_loop::character::inventory::add_inventory_item(
            &mut battle.world,
            RIVAL_LEADER,
            item_id,
            2,
        );
    }
    let first_exp_of_level_11 = battle.world.data.experience.exp_for_level(11);
    {
        let player = battle
            .world
            .objects
            .get_component_mut::<Player>(&RIVAL_LEADER)
            .unwrap();
        player.level = 10;
        player.exp = first_exp_of_level_11 - 1;
    }
    let use_charm = |battle: &mut Battle, item_id: i32| {
        let inventory = battle
            .world
            .objects
            .get_component::<Inventory>(&RIVAL_LEADER)
            .unwrap();
        let charm = inventory
            .items()
            .iter()
            .find(|i| i.item_id == item_id)
            .unwrap()
            .object_id;
        battle.world.tick += TICKS_PER_MINUTE;
        items::handle_use_item(&mut battle.world, 4, &use_item_body(charm));
        item_count(&battle.world, RIVAL_LEADER, item_id)
    };
    let shows_charm = |battle: &mut Battle| {
        drain(battle.receivers.get_mut(&RIVAL_LEADER).unwrap())
            .iter()
            .rfind(|p| p[0] == server_packets::opcodes::ETC_STATUS_UPDATE)
            .map(|p| i32::from_le_bytes(p[21..25].try_into().unwrap()) == 1)
    };
    let loses_exp_at = |battle: &mut Battle, place: (i32, i32)| {
        battle.put(RIVAL_LEADER, place);
        crate::game_loop::space::zones::refresh_siege_zone_for_all(&mut battle.world);
        let exp = |world: &World| {
            world
                .objects
                .get_component::<Player>(&RIVAL_LEADER)
                .unwrap()
                .exp
        };
        let exp_before = exp(&battle.world);
        crate::game_loop::death::player_do_die(&mut battle.world, RIVAL_LEADER, OWNER_LEADER);
        exp(&battle.world) < exp_before
    };
    let revive = |battle: &mut Battle| {
        crate::game_loop::death::do_revive(&mut battle.world, RIVAL_LEADER);
    };

    assert_eq!(
        use_charm(&mut battle, CHARM_FROM_LEVEL_20),
        2,
        "wrong grade"
    );
    assert!(loses_exp_at(&mut battle, FIELD));
    revive(&mut battle);

    assert_eq!(use_charm(&mut battle, CHARM_FOR_BEGINNERS), 1);
    assert_eq!(shows_charm(&mut battle), Some(true));
    assert!(!loses_exp_at(&mut battle, FIELD));
    assert_eq!(shows_charm(&mut battle), Some(false));
    revive(&mut battle);
    assert!(loses_exp_at(&mut battle, FIELD), "it saves one death");
    revive(&mut battle);

    assert_eq!(use_charm(&mut battle, CHARM_FOR_BEGINNERS), 0);
    assert!(loses_exp_at(&mut battle, FAR_AWAY));
    revive(&mut battle);
    assert_eq!(shows_charm(&mut battle), Some(false));
    assert!(loses_exp_at(&mut battle, FIELD));
}
