//! `ai/bosses/Frintezza`.

use super::grand_boss_fixtures::*;
use super::*;

use crate::game_loop::death::teleport_player;
use crate::game_loop::grand_boss;
use crate::game_loop::npc::spawn_npc_at;
use crate::game_loop::party::command_channel::{add_party_to_channel, create_channel};
use crate::game_loop::quests;
use crate::model::components::player::AdminFlags;
use crate::model::party::LootRule;
use crate::scripts::frintezza::{FRINTEZZA, TOMB_ZONE, status};

const WEAK_SCARLET: i32 = 29046;
const STRONG_SCARLET: i32 = 29047;
const EVIL_SPIRIT: i32 = 29048;
const BREATH_OF_HALISHA: i32 = 29050;
const GUIDE: i32 = 32011;
const TELEPORT_CUBE: i32 = 29061;
const HALL_ALARM_DEVICE: i32 = 18328;
const DARK_CHOIR_PLAYER: i32 = 18339;
const DARK_CHOIR_CAPTAIN: i32 = 18334;
const SCROLL: i32 = 8073;

const LEADER: i32 = 9992;
const MEMBERS: [i32; 3] = [9993, 9994, 9995];
const LOW_LEVEL: i32 = 9996;
const FAR_AWAY: i32 = 9997;
const GM: i32 = 9998;
const CID: u32 = 1;

const GUIDE_PLACE: (i32, i32, i32) = (181376, -81008, -2728);
const HALL_CENTER: (i32, i32, i32) = (174232, -88020, -5116);

const TICKS_PER_SECOND: u64 = 10;
const TICKS_PER_MINUTE: u64 = 600;
/// From the end of the second room until the fight begins: 3 minutes, 30
/// seconds and the scene.
const UNTIL_FIGHT_TICKS: u64 = 3 * TICKS_PER_MINUTE + 300 + 700;

struct Tomb {
    world: World,
    guide: i32,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    rx: UnboundedReceiver<bytes::Bytes>,
}

fn tomb() -> Tomb {
    let (mut world, _db, _link) = world_booted_with(boss_record(FRINTEZZA, HALL_CENTER));
    add_quest_items(
        &mut world,
        &[(
            SCROLL,
            "Frintezza's Magic Force Field Removal Scroll",
            false,
        )],
    );
    world.data.map_region = crate::data::MapRegionData::load_from(crate::data::DIST_GAME);
    let (x, y, z) = GUIDE_PLACE;
    let guide = spawn_npc_at(&mut world, GUIDE, x, y, z, 0).unwrap();
    let rx = ingame_player(&mut world, CID, LEADER, x, y, z);
    set_level(&mut world, LEADER, 80);
    Tomb {
        world,
        guide,
        _db,
        _link,
        rx,
    }
}

/// A command channel of four parties led by [`LEADER`], who holds a scroll.
/// [`LOW_LEVEL`] and [`FAR_AWAY`] are in it too.
fn tomb_with_channel() -> Tomb {
    let mut tomb = tomb();
    let world = &mut tomb.world;
    let (x, y, z) = GUIDE_PLACE;
    for (n, oid) in MEMBERS.into_iter().chain([LOW_LEVEL, FAR_AWAY]).enumerate() {
        let _rx = ingame_player(world, CID + 1 + n as u32, oid, x, y, z);
        set_level(world, oid, if oid == LOW_LEVEL { 70 } else { 80 });
    }
    teleport_player(world, FAR_AWAY, x + 2000, y, z);
    let leader_party = make_party(world, &[LEADER, LOW_LEVEL], LootRule::FindersKeepers);
    let channel = create_channel(world, LEADER, leader_party);
    let others = [
        vec![MEMBERS[0], FAR_AWAY],
        vec![MEMBERS[1]],
        vec![MEMBERS[2]],
    ];
    for members in others {
        let party = make_party(world, &members, LootRule::FindersKeepers);
        add_party_to_channel(world, channel, party);
    }
    give_item(world, LEADER, 7001, SCROLL, 1);
    tomb
}

fn talk(tomb: &mut Tomb) -> String {
    drain(&mut tomb.rx);
    let link = format!("npc_{}_Script Frintezza", tomb.guide);
    bypass_from_open_page(&mut tomb.world, CID, &link);
    served_html(&mut tomb.rx).unwrap_or_default()
}

/// Everyone who entered goes on to Frintezza's hall.
fn walk_to_the_hall(world: &mut World) {
    let (x, y, z) = HALL_CENTER;
    for player in MEMBERS.into_iter().chain([LEADER, LOW_LEVEL]) {
        teleport_player(world, player, x, y, z);
    }
}

fn status_of(world: &World) -> i32 {
    world.grand_bosses[&FRINTEZZA].status
}

fn is_in_tomb(world: &World, oid: i32) -> bool {
    crate::game_loop::npc::bosses::common::in_boss_zone_strict(world, TOMB_ZONE, oid)
}

fn kill_all(world: &mut World, npc_id: i32, killer: i32) {
    for npc in npcs_of(world, npc_id) {
        kill(world, npc, killer);
    }
}

fn living(world: &mut World, npc_id: i32) -> Vec<i32> {
    let npcs = npcs_of(world, npc_id);
    npcs.into_iter()
        .filter(|&oid| !crate::game_loop::helpers::is_dead(world, oid))
        .collect()
}

fn hit(world: &mut World, npc: i32, damage: f64) {
    let npc_id = crate::game_loop::npc::npc_id_of(world, npc).unwrap();
    quests::notify_attack_with_damage(world, LEADER, npc, npc_id, None, false, damage);
}

fn is_invul(world: &World, oid: i32) -> bool {
    world
        .objects
        .get_component::<AdminFlags>(&oid)
        .is_some_and(|f| f.invul)
}

/// The command channel is in, and the first room is full of monsters.
fn rooms_world() -> Tomb {
    let mut tomb = tomb_with_channel();
    talk(&mut tomb);
    advance_ticks(&mut tomb.world, 5 * TICKS_PER_SECOND + 1);
    tomb
}

/// Both rooms are cleared and the fight has begun.
fn fight_world() -> Tomb {
    let mut tomb = rooms_world();
    let world = &mut tomb.world;
    kill_all(world, HALL_ALARM_DEVICE, LEADER);
    advance_ticks(world, 2);
    walk_to_the_hall(world);
    kill_all(world, DARK_CHOIR_PLAYER, LEADER);
    advance_ticks(world, UNTIL_FIGHT_TICKS);
    tomb
}

fn scarlet(world: &mut World, npc_id: i32) -> i32 {
    living(world, npc_id)
        .first()
        .copied()
        .expect("Scarlet is there")
}

/// Scarlet has changed twice and stands in her last form.
fn last_form_world() -> Tomb {
    let mut tomb = fight_world();
    let world = &mut tomb.world;
    let scarlet_1 = scarlet(world, WEAK_SCARLET);
    set_hp_ratio(world, scarlet_1, 0.59);
    hit(world, scarlet_1, 10.0);
    advance_ticks(world, 200);
    set_hp_ratio(world, scarlet_1, 0.2);
    hit(world, scarlet_1, 10.0);
    advance_ticks(world, 600);
    tomb
}

#[test]
fn the_guide_lets_in_only_a_command_channel_leader_with_the_scroll() {
    let mut tomb = tomb();
    assert!(talk(&mut tomb).contains("Command Channel Leader"));

    let mut tomb = tomb_with_channel();
    let world = &mut tomb.world;
    let last_party = *world
        .command_channels
        .values()
        .next()
        .unwrap()
        .parties
        .last()
        .unwrap();
    let channel = *world.command_channels.keys().next().unwrap();
    crate::game_loop::party::command_channel::remove_party_from_channel(world, channel, last_party);
    assert!(talk(&mut tomb).contains("at least 4 parties"));

    let mut tomb = tomb_with_channel();
    let scroll = tomb
        .world
        .objects
        .get_component_mut::<model::inventory::Inventory>(&LEADER);
    scroll.unwrap().remove_item(SCROLL, 1);
    assert!(talk(&mut tomb).contains("inpenetrable"));

    for (status, answer) in [
        (status::WAITING, "Someone else"),
        (status::DEAD, "nothing beyond"),
    ] {
        let mut tomb = tomb_with_channel();
        grand_boss::set_status(&mut tomb.world, FRINTEZZA, status);
        assert!(talk(&mut tomb).contains(answer));
        assert_eq!(count_of_item(&tomb.world, LEADER, SCROLL), 1);
    }
}

#[test]
fn the_channel_enters_and_the_first_room_fills() {
    let mut tomb = tomb_with_channel();
    assert_eq!(talk(&mut tomb), "");
    let world = &mut tomb.world;

    assert_eq!(count_of_item(world, LEADER, SCROLL), 0);
    assert_eq!(status_of(world), status::WAITING);
    for player in MEMBERS.into_iter().chain([LEADER]) {
        assert!(is_in_tomb(world, player), "{player} entered");
    }
    assert!(is_in_tomb(world, LOW_LEVEL), "no level is asked");
    assert!(!is_in_tomb(world, FAR_AWAY));

    assert!(npcs_of(world, HALL_ALARM_DEVICE).is_empty());
    advance_ticks(world, 5 * TICKS_PER_SECOND + 1);
    assert_eq!(npcs_of(world, HALL_ALARM_DEVICE).len(), 4);
}

#[test]
fn a_gm_alone_enters_without_a_scroll() {
    let mut tomb = tomb();
    tomb.world.data.admin = crate::data::AdminData::load_from(crate::data::DIST_GAME);
    let (x, y, z) = GUIDE_PLACE;
    let mut gm_rx = ingame_player_access(&mut tomb.world, 2, GM, 100);
    teleport_player(&mut tomb.world, GM, x, y, z);
    drain(&mut gm_rx);
    let link = format!("npc_{}_Script Frintezza", tomb.guide);
    bypass_from_open_page(&mut tomb.world, 2, &link);

    assert!(is_in_tomb(&tomb.world, GM));
    assert_eq!(status_of(&tomb.world), status::WAITING);
}

#[test]
fn the_alarm_devices_open_the_way_to_the_second_room() {
    let mut tomb = rooms_world();
    let world = &mut tomb.world;
    let room1 = npcs_of(world, 18332);
    assert!(!room1.is_empty());

    kill_all(world, HALL_ALARM_DEVICE, LEADER);
    advance_ticks(world, 2);

    assert!(npcs_of(world, 18332).is_empty(), "the first room is gone");
    assert_eq!(npcs_of(world, DARK_CHOIR_PLAYER).len(), 4);
}

#[test]
fn the_scene_follows_when_everyone_has_reached_the_hall() {
    let mut tomb = rooms_world();
    let world = &mut tomb.world;
    kill_all(world, HALL_ALARM_DEVICE, LEADER);
    advance_ticks(world, 2);
    walk_to_the_hall(world);
    let choir = npcs_of(world, DARK_CHOIR_PLAYER);
    kill(world, choir[0], LEADER);
    kill(world, choir[1], LEADER);
    advance_ticks(world, 2);

    assert!(
        npcs_of(world, DARK_CHOIR_PLAYER).is_empty(),
        "the second room is gone"
    );
    assert_eq!(status_of(world), status::WAITING);
    advance_ticks(world, 3 * TICKS_PER_MINUTE + 300 + 30);
    assert_eq!(status_of(world), status::FIGHTING);
    let frintezza = living(world, FRINTEZZA)[0];
    assert!(is_invul(world, frintezza));
}

#[test]
fn players_still_on_the_way_face_the_choir_captains() {
    let mut tomb = rooms_world();
    let world = &mut tomb.world;
    kill_all(world, HALL_ALARM_DEVICE, LEADER);
    advance_ticks(world, 2);
    let choir = npcs_of(world, DARK_CHOIR_PLAYER);
    kill(world, choir[0], LEADER);
    kill(world, choir[1], LEADER);
    advance_ticks(world, 2 * TICKS_PER_SECOND);

    let captains = npcs_of(world, DARK_CHOIR_CAPTAIN);
    assert_eq!(captains.len(), 8);
    for captain in captains {
        kill(world, captain, LEADER);
    }
    advance_ticks(world, 2);
    assert!(npcs_of(world, 18336).is_empty(), "the second room is gone");
    advance_ticks(world, 3 * TICKS_PER_MINUTE + 300);
    assert_eq!(status_of(world), status::FIGHTING);
}

#[test]
fn after_35_minutes_in_the_rooms_everyone_is_sent_out_and_the_tomb_opens_again() {
    let mut tomb = rooms_world();
    let world = &mut tomb.world;
    // An attack now and then, or the 15 minutes without one end it first.
    for _ in 0..6 {
        advance_ticks(world, 5 * TICKS_PER_MINUTE);
        let alarm = npcs_of(world, HALL_ALARM_DEVICE)[0];
        hit(world, alarm, 1.0);
    }
    advance_ticks(world, 5 * TICKS_PER_MINUTE);

    assert_eq!(status_of(world), status::DORMANT);
    assert!(!is_in_tomb(world, LEADER));
    assert!(npcs_of(world, HALL_ALARM_DEVICE).is_empty());
    // Five more minutes with an empty hall must not start the scene.
    advance_ticks(world, 5 * TICKS_PER_MINUTE);
    assert_eq!(status_of(world), status::DORMANT);
    assert!(npcs_of(world, FRINTEZZA).is_empty());
}

#[test]
fn fifteen_minutes_without_an_attack_end_the_attempt() {
    let mut tomb = fight_world();
    let world = &mut tomb.world;
    assert_eq!(status_of(world), status::FIGHTING);
    advance_ticks(world, 15 * TICKS_PER_MINUTE);

    assert_eq!(status_of(world), status::DORMANT);
    assert!(!is_in_tomb(world, LEADER));
    assert!(npcs_of(world, FRINTEZZA).is_empty());
    assert!(npcs_of(world, WEAK_SCARLET).is_empty());
}

#[test]
fn after_the_scene_scarlet_fights_and_the_evil_spirits_call_breaths() {
    let mut tomb = fight_world();
    let world = &mut tomb.world;
    let scarlet_1 = scarlet(world, WEAK_SCARLET);
    let frintezza = living(world, FRINTEZZA)[0];

    assert!(!is_invul(world, scarlet_1));
    assert!(is_invul(world, frintezza));
    for oid in [scarlet_1, LEADER] {
        assert!(
            !world
                .objects
                .has_component::<model::components::combat::Immobilized>(&oid)
        );
    }
    assert!(
        world
            .objects
            .has_component::<model::components::combat::Immobilized>(&frintezza)
    );
    assert_eq!(living(world, EVIL_SPIRIT).len(), 2);
}

#[test]
fn each_evil_spirit_has_at_most_four_or_two_breaths_and_replaces_the_dead() {
    const OTHER_BREATH_OF_HALISHA: i32 = 29051;
    let mut tomb = fight_world();
    let world = &mut tomb.world;
    let breaths = |world: &mut World| {
        [BREATH_OF_HALISHA, OTHER_BREATH_OF_HALISHA].map(|id| living(world, id).len())
    };
    let hit_scarlet = |world: &mut World| {
        let scarlet_1 = scarlet(world, WEAK_SCARLET);
        hit(world, scarlet_1, 1.0);
    };
    advance_ticks(world, 35 * TICKS_PER_SECOND);
    assert_eq!(breaths(world), [2, 2], "those of the scene");
    advance_ticks(world, 15 * TICKS_PER_SECOND);
    assert_eq!(breaths(world), [4, 4]);
    hit_scarlet(world);
    advance_ticks(world, 5 * TICKS_PER_MINUTE);
    assert_eq!(breaths(world), [8, 4]);

    let killed = living(world, BREATH_OF_HALISHA)[0];
    kill(world, killed, LEADER);
    advance_ticks(world, 19 * TICKS_PER_SECOND);
    assert_eq!(breaths(world), [7, 4]);
    advance_ticks(world, 2 * TICKS_PER_SECOND);
    assert_eq!(breaths(world), [8, 4]);
}

#[test]
fn an_alarm_device_opens_the_way_or_calls_helpers() {
    let mut tomb = rooms_world();
    let world = &mut tomb.world;
    let alarms = npcs_of(world, HALL_ALARM_DEVICE);
    for (alarm, too_high, helper) in [(0, 10, 18329), (1, 20, 18333)] {
        world.force_rolls([too_high]);
        kill(world, alarms[alarm], LEADER);
        world.clear_forced_rolls();
        assert_eq!(npcs_of(world, helper).len(), 10);
    }
    advance_ticks(world, 2);
    assert!(npcs_of(world, DARK_CHOIR_PLAYER).is_empty());

    world.force_rolls([29]);
    kill(world, alarms[2], LEADER);
    world.clear_forced_rolls();
    advance_ticks(world, 2);
    assert_eq!(npcs_of(world, DARK_CHOIR_PLAYER).len(), 4);
    assert!(npcs_of(world, HALL_ALARM_DEVICE).is_empty());
}

#[test]
fn the_channel_reads_how_much_time_is_left() {
    let mut tomb = tomb_with_channel();
    talk(&mut tomb);
    let mut shown = |ticks: u64, minutes: &str| {
        drain(&mut tomb.rx);
        advance_ticks(&mut tomb.world, ticks);
        let text = format!("{minutes} minute(s) are remaining.");
        let bytes: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let mut packets = drain(&mut tomb.rx).into_iter();
        packets.any(|packet| packet.windows(bytes.len()).any(|part| part == bytes))
    };
    assert!(shown(1, "35"));
    assert!(shown(5 * TICKS_PER_MINUTE, "30"));
}

#[test]
fn items_of_an_earlier_attempt_are_taken_away() {
    const DEWDROP_OF_DESTRUCTION: i32 = 8556;
    let mut tomb = tomb_with_channel();
    add_quest_items(
        &mut tomb.world,
        &[(DEWDROP_OF_DESTRUCTION, "Dewdrop of Destruction", false)],
    );
    give_item(&mut tomb.world, MEMBERS[0], 7002, DEWDROP_OF_DESTRUCTION, 3);
    talk(&mut tomb);
    let left = count_of_item(&tomb.world, MEMBERS[0], DEWDROP_OF_DESTRUCTION);
    assert_eq!(left, 0);
}

#[test]
fn scarlet_uses_one_skill_after_the_other() {
    const CHARGE: i32 = 5015;
    const SWING: i32 = 5014;
    let mut tomb = fight_world();
    let world = &mut tomb.world;
    let scarlet_1 = scarlet(world, WEAK_SCARLET);
    let (x, y, z) = place_of(world, scarlet_1);
    teleport_player(world, LEADER, x + 60, y, z);
    advance_world(world, 1);
    let mut missing = vec![CHARGE, SWING];
    // Every skill is chosen at random, so the test waits until it has seen both.
    for _ in 0..5 * TICKS_PER_MINUTE {
        if missing.is_empty() {
            break;
        }
        crate::game_loop::npc::minions::add_hate(world, scarlet_1, LEADER, 1.0);
        world
            .objects
            .get_component_mut::<Vitals>(&LEADER)
            .unwrap()
            .cur_hp = 1.0e9;
        advance_world(world, 1);
        if let Some((cast_skill, _)) = cast_of(world, scarlet_1) {
            missing.retain(|&skill| skill != cast_skill);
        }
    }
    assert!(missing.is_empty(), "never cast: {missing:?}");
}

#[test]
fn before_her_first_change_frintezza_heals_or_strengthens_or_only_plays() {
    let mut tomb = fight_world();
    let world = &mut tomb.world;
    let frintezza = living(world, FRINTEZZA)[0];
    let mut song_after = |rolls: [i32; 5]| {
        drain(&mut tomb.rx);
        world.force_rolls(rolls);
        let script = world.quests.by_name("Frintezza").unwrap();
        let mut ctx = quests::QuestCtx::for_npc(world, frintezza, "Frintezza").unwrap();
        script.on_timer(&mut ctx, "songs_play");
        world.clear_forced_rolls();
        let packets = drain(&mut tomb.rx);
        let names = ["Healing Rhapsody", "Power Concerto", "Rondo of Solitude"];
        names.into_iter().find(|name| {
            let bytes: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
            let mut packets = packets.iter();
            packets.any(|packet| packet.windows(bytes.len()).any(|part| part == bytes))
        })
    };
    assert_eq!(song_after([1999, 0, 0, 0, 0]), Some("Healing Rhapsody"));
    assert_eq!(song_after([2000, 1999, 0, 0, 0]), Some("Power Concerto"));
    assert_eq!(song_after([2000, 2000, 0, 0, 0]), Some("Rondo of Solitude"));
}

#[test]
fn frintezza_cannot_be_hurt() {
    let mut tomb = fight_world();
    let world = &mut tomb.world;
    let frintezza = living(world, FRINTEZZA)[0];
    crate::game_loop::combat::npc_receive_damage(world, frintezza, LEADER, 5000.0, true);
    hit(world, frintezza, 5000.0);
    let vitals = nvit(world, frintezza);
    assert_eq!(vitals.cur_hp, f64::from(vitals.max_hp));
    assert_eq!(vitals.cur_mp, 0.0);
}

#[test]
fn scarlet_changes_form_at_sixty_and_twenty_percent_of_her_health() {
    let mut tomb = fight_world();
    let world = &mut tomb.world;
    let scarlet_1 = scarlet(world, WEAK_SCARLET);
    set_hp_ratio(world, scarlet_1, 0.59);
    hit(world, scarlet_1, 10.0);
    advance_ticks(world, 200);
    set_hp_ratio(world, scarlet_1, 0.21);
    hit(world, scarlet_1, 10.0);
    advance_ticks(world, 600);
    assert!(living(world, STRONG_SCARLET).is_empty());

    let looks = world
        .objects
        .get_component::<model::npc::Npc>(&scarlet_1)
        .unwrap()
        .looks;
    assert_eq!(looks.weapon_id, Some(7903));
    assert_eq!(looks.collision_radius, Some(54.0));

    set_hp_ratio(world, scarlet_1, 0.2);
    hit(world, scarlet_1, 10.0);
    advance_ticks(world, 600);
    assert!(living(world, WEAK_SCARLET).is_empty());
    let scarlet_2 = scarlet(world, STRONG_SCARLET);
    assert!(!is_invul(world, scarlet_2));
    let looter =
        crate::game_loop::party::command_channel::leader_with_loot_rights(world, scarlet_2);
    assert_eq!(looter, Some(LEADER));
}

#[test]
fn scarlets_death_ends_the_fight_and_the_tomb_is_cleaned() {
    let mut tomb = last_form_world();
    let world = &mut tomb.world;
    let scarlet_2 = scarlet(world, STRONG_SCARLET);
    let hp = nvit(world, scarlet_2).cur_hp;
    world
        .objects
        .get_component_mut::<Vitals>(&scarlet_2)
        .unwrap()
        .cur_hp = 0.0;
    hit(world, scarlet_2, hp);
    kill(world, scarlet_2, LEADER);

    assert_eq!(status_of(world), status::DEAD);
    assert!(world.grand_bosses[&FRINTEZZA].respawn_time > 0);
    advance_ticks(world, 30 * TICKS_PER_SECOND);
    assert!(
        living(world, FRINTEZZA).is_empty(),
        "Frintezza dies in the scene"
    );
    assert_eq!(npcs_of(world, TELEPORT_CUBE).len(), 1);

    advance_ticks(world, 40 * TICKS_PER_SECOND);
    assert!(
        npcs_of(world, EVIL_SPIRIT).is_empty(),
        "the hall is cleaned"
    );
    assert!(is_in_tomb(world, LEADER));
    advance_ticks(world, 15 * TICKS_PER_MINUTE);
    assert!(!is_in_tomb(world, LEADER));
}

#[test]
fn a_disrupting_arrow_stops_the_song() {
    let mut tomb = fight_world();
    let world = &mut tomb.world;
    let frintezza = living(world, FRINTEZZA)[0];
    world.force_roll(0);
    let script = world.quests.by_name("Frintezza").unwrap();
    let mut ctx = quests::QuestCtx::for_npc(world, frintezza, "Frintezza").unwrap();
    script.on_timer(&mut ctx, "songs_play");
    let has_timer = |world: &World, name: &str| {
        let mut timers = world.script_timers.keys();
        timers.any(|(script, timer, ..)| *script == "Frintezza" && timer == name)
    };
    assert!(has_timer(world, "songs_effect"));

    quests::notify_skill_see(world, LEADER, frintezza, FRINTEZZA, 2234, true);
    assert!(!has_timer(world, "songs_effect"));
    assert!(has_timer(world, "songs_play"));
}

#[test]
fn the_cube_sends_players_out() {
    let mut tomb = tomb();
    let (x, y, z) = HALL_CENTER;
    let cube = spawn_npc_at(&mut tomb.world, TELEPORT_CUBE, x, y, z, 0).unwrap();
    teleport_player(&mut tomb.world, LEADER, x, y, z);
    let link = format!("npc_{cube}_Script Frintezza EXIT");
    bypass_from_open_page(&mut tomb.world, CID, &link);
    let (px, py, _) = place_of(&tomb.world, LEADER);
    assert!((150037..=150537).contains(&px) && (-57720..=-57220).contains(&py));
}

#[test]
fn a_restart_opens_the_tomb_unless_frintezza_is_dead() {
    let mut record = boss_record(FRINTEZZA, HALL_CENTER);
    record.status = status::FIGHTING;
    let (world, _db, _link) = world_booted_with(record);
    assert_eq!(status_of(&world), status::DORMANT);
    assert!(world.npcs_with_id(FRINTEZZA).is_empty());

    let mut record = boss_record(FRINTEZZA, HALL_CENTER);
    record.status = status::DEAD;
    record.respawn_time = commons::util::now_millis() + 3_600_000;
    let (world, _db, _link) = world_booted_with(record);
    assert_eq!(status_of(&world), status::DEAD);

    let mut record = boss_record(FRINTEZZA, HALL_CENTER);
    record.status = status::DEAD;
    record.respawn_time = commons::util::now_millis() - 1000;
    let (world, _db, _link) = world_booted_with(record);
    assert_eq!(status_of(&world), status::DORMANT);
    assert!(world.npcs_with_id(FRINTEZZA).is_empty());
}

#[test]
fn an_invulnerable_monster_takes_hate_but_no_damage() {
    let (mut world, _db, _link) = quest_test_world();
    world.data.npc_data = dist::npcs_owned();
    let _rx = ingame_player(&mut world, CID, LEADER, 0, 0, 0);
    let mob = spawn_npc_at(&mut world, HALL_ALARM_DEVICE, 0, 0, 0, 0).unwrap();
    crate::game_loop::helpers::update_admin_flags(&mut world, mob, |f| f.invul = true);
    let full = nvit(&world, mob).cur_hp;
    crate::game_loop::combat::npc_receive_damage(&mut world, mob, LEADER, 100.0, true);
    assert_eq!(nvit(&world, mob).cur_hp, full);
    assert!(hate_of(&world, mob, LEADER) > 0.0);
}

#[test]
fn the_first_doors_cannot_be_selected() {
    let (mut world, _db, _link) = quest_test_world();
    world.data.door_data = crate::data::DoorData::load_from(crate::data::DIST_GAME);
    crate::model::door::spawn_doors(&mut world);
    quests::notify_load(&mut world);
    let door = crate::game_loop::npc::doors::find_shared_door(&world, 25150051).unwrap();
    assert!(
        world
            .objects
            .get_component::<AdminFlags>(&door)
            .unwrap()
            .untargetable
    );
    let other = crate::game_loop::npc::doors::find_shared_door(&world, 25150061).unwrap();
    assert!(
        world
            .objects
            .get_component::<AdminFlags>(&other)
            .is_none_or(|f| !f.untargetable)
    );
}

#[test]
fn the_players_are_held_during_the_scene() {
    let mut tomb = rooms_world();
    let world = &mut tomb.world;
    kill_all(world, HALL_ALARM_DEVICE, LEADER);
    advance_ticks(world, 2);
    walk_to_the_hall(world);
    kill_all(world, DARK_CHOIR_PLAYER, LEADER);
    let is_held = |world: &World| {
        world
            .objects
            .has_component::<model::components::combat::Immobilized>(&LEADER)
    };
    advance_ticks(world, 3 * TICKS_PER_MINUTE + 300 + 2);
    assert!(is_held(world));
    advance_ticks(world, 700);
    assert!(!is_held(world));
}

#[test]
fn two_minutes_of_fighting_keep_scarlet_in_the_hall() {
    let mut tomb = fight_world();
    let world = &mut tomb.world;
    let scarlet_1 = scarlet(world, WEAK_SCARLET);
    let (x, y, z) = place_of(world, scarlet_1);
    teleport_player(world, LEADER, x + 100, y, z);
    advance_world(world, 2 * TICKS_PER_MINUTE);

    assert_eq!(status_of(world), status::FIGHTING);
    let (x, y, _) = place_of(world, scarlet_1);
    assert!((171932..=176532).contains(&x) && (-90320..=-85720).contains(&y));
}
