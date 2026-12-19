//! CT_0 `RequestActionUse` — the action-id switch: socials, run/walk,
//! sit/stand (queued sit, thrones), the manufacture windows. The summon
//! orders are covered in `servitor_tests`.

use super::*;
use crate::game_loop::client::actions;
use crate::game_loop::client::dispatch::on_packet;
use crate::model::components::stats::Speeds;
use crate::network::server_packets::opcodes;

const DIST: &str = crate::data::DIST_GAME;

/// CT_0 case 12 (Greeting) → `tryBroadcastSocial(player, 2)`.
const ACTION_HELLO: i32 = 12;
const SOCIAL_HELLO: i32 = 2;
const ACTION_RUN_WALK: i32 = actions::action::RUN_WALK;

fn press(world: &mut World, client_id: u32, action_id: i32) {
    on_packet(
        world,
        client_id,
        [vec![cop::REQUEST_ACTION_USE], action_use_body(action_id)].concat(),
    );
}

/// The social id a `SocialAction` packet carries, if that is what this is.
fn social_id_of(packet: &[u8]) -> Option<i32> {
    (packet[0] == opcodes::SOCIAL_ACTION).then(|| {
        let mut r = commons::network::PacketReader::new(&packet[1..]);
        let _object_id = r.read_i32().unwrap();
        r.read_i32().unwrap()
    })
}

// ---------------------------------------------------------------------------
// SocialAction
// ---------------------------------------------------------------------------

/// An emote reaches **both** the actor and the bystanders — Java's
/// `broadcastPacket(packet)` defaults to `includeSelf = true`, so a player who
/// bows sees themselves bow.
#[test]
fn an_emote_broadcasts_to_the_actor_and_the_bystanders() {
    let (mut world, ..) = test_world();
    let mut actor_rx = ingame_player(&mut world, 1, 7001, 0, 0, 0);
    let mut bystander_rx = ingame_player(&mut world, 2, 7002, 100, 0, 0);
    drain(&mut actor_rx);
    drain(&mut bystander_rx);

    press(&mut world, 1, ACTION_HELLO);

    assert_eq!(
        drain(&mut actor_rx).iter().find_map(|p| social_id_of(p)),
        Some(SOCIAL_HELLO),
        "the actor sees their own emote"
    );
    assert_eq!(
        drain(&mut bystander_rx)
            .iter()
            .find_map(|p| social_id_of(p)),
        Some(SOCIAL_HELLO),
        "and so does everyone nearby"
    );
}

/// `Player.canMakeSocialAction()`'s IDLE clause. A player who is walking is not
/// idle, and Java refuses the emote outright — silently, which is why this
/// asserts on the absence of the packet rather than on a refusal message.
#[test]
fn an_emote_is_refused_while_the_player_is_moving() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 7003, 0, 0, 0);
    world
        .objects
        .get_component_mut::<Speeds>(&7003)
        .unwrap()
        .run_spd = 100.0;
    world
        .objects
        .get_component_mut::<Speeds>(&7003)
        .unwrap()
        .running = true;
    handle_move_backward_to_location(&mut world, 1, &move_body((1000, 0, 0), (0, 0, 0), 1));
    assert!(
        world.objects.has_component::<Movement>(&7003),
        "the fixture has to actually be moving or the test proves nothing"
    );
    drain(&mut rx);

    press(&mut world, 1, ACTION_HELLO);

    assert!(
        drain(&mut rx).iter().all(|p| social_id_of(p).is_none()),
        "a moving player does not emote"
    );
}

/// A dead player is refused before the handler is even reached
/// (`RequestActionUse.runImpl`'s first guard), and gets `ActionFailed` for it —
/// the old dispatcher returned without that packet.
#[test]
fn a_dead_player_gets_action_failed_rather_than_silence() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 7004, 0, 0, 0);
    {
        let v = world.objects.get_component_mut::<Vitals>(&7004).unwrap();
        v.cur_hp = 0.0;
        v.dead = true;
    }
    drain(&mut rx);

    press(&mut world, 1, ACTION_HELLO);

    let packets = drain(&mut rx);
    assert!(
        packets.iter().any(|p| p[0] == opcodes::ACTION_FAIL),
        "Java answers the guard with ActionFailed"
    );
    assert!(
        packets.iter().all(|p| social_id_of(p).is_none()),
        "and no emote plays"
    );
}

// ---------------------------------------------------------------------------
// RunWalk
// ---------------------------------------------------------------------------

/// `RunWalk` toggles the gait, and `Creature.setRunning` broadcasts
/// `ChangeMoveType` so the client animates the change. Players spawn running,
/// so the first press walks them.
#[test]
fn run_walk_toggles_the_gait_and_broadcasts_it() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 7005, 0, 0, 0);
    world
        .objects
        .get_component_mut::<Speeds>(&7005)
        .unwrap()
        .run_spd = 120.0;
    let running = |w: &World| w.objects.get_component::<Speeds>(&7005).unwrap().running;
    assert!(
        running(&world),
        "players spawn running (Creature._isRunning)"
    );
    drain(&mut rx);

    press(&mut world, 1, ACTION_RUN_WALK);
    assert!(!running(&world), "the first press walks");
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == opcodes::CHANGE_MOVE_TYPE),
        "and the client is told"
    );

    press(&mut world, 1, ACTION_RUN_WALK);
    assert!(running(&world), "the second press runs again");
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| p[0] == opcodes::CHANGE_MOVE_TYPE),
        "and is told again"
    );
}

/// Walking has to actually reach the movement maths, or the toggle is a
/// cosmetic packet: `Speeds::move_speed` picks the walk figure off the same
/// flag, which is why no stat recalculation is needed.
#[test]
fn walking_slows_the_move_speed_the_movement_maths_reads() {
    let (mut world, ..) = test_world();
    let _rx = ingame_player(&mut world, 1, 7006, 0, 0, 0);
    {
        let s = world.objects.get_component_mut::<Speeds>(&7006).unwrap();
        s.run_spd = 120.0;
        s.walk_spd = 50.0;
    }
    let speed = |w: &World| {
        w.objects
            .get_component::<Speeds>(&7006)
            .unwrap()
            .move_speed()
    };
    assert_eq!(speed(&world), 120.0);

    press(&mut world, 1, ACTION_RUN_WALK);

    assert_eq!(speed(&world), 50.0, "the walk speed is what moves them now");
}

// ---------------------------------------------------------------------------
// The switch
// ---------------------------------------------------------------------------

/// Every CT_0 social case maps to its `SocialAction` id.
#[test]
fn every_ct0_social_case_plays_its_emote() {
    const SOCIALS: [(i32, i32); 14] = [
        (12, 2),
        (13, 3),
        (14, 4),
        (24, 6),
        (25, 5),
        (26, 7),
        (29, 8),
        (30, 9),
        (31, 10),
        (33, 11),
        (34, 12),
        (35, 13),
        (62, 14),
        (66, 15),
    ];
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 7010, 0, 0, 0);
    drain(&mut rx);
    for (action_id, social) in SOCIALS {
        press(&mut world, 1, action_id);
        assert_eq!(
            drain(&mut rx).iter().find_map(|p| social_id_of(p)),
            Some(social),
            "action {action_id}"
        );
    }
}

/// An id CT_0's switch does not name falls through silently — e.g. Classic's
/// package sale (61) and the post-Interlude tactical signs (78).
#[test]
fn an_id_outside_the_ct0_switch_does_nothing() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 7011, 0, 0, 0);
    drain(&mut rx);
    for id in [61, 78, 1099] {
        press(&mut world, 1, id);
    }
    assert!(drain(&mut rx).is_empty());
}

/// CT_0 case 0 while walking: `NextAction(ARRIVED, MOVE_TO, useSit)` — the
/// player sits once they arrive, not mid-stride.
#[test]
fn sit_pressed_while_walking_sits_on_arrival() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 7012, 0, 0, 0);
    {
        let s = world.objects.get_component_mut::<Speeds>(&7012).unwrap();
        s.run_spd = 200.0;
        s.running = true;
    }
    handle_move_backward_to_location(&mut world, 1, &move_body((200, 0, 0), (0, 0, 0), 1));
    assert!(world.objects.has_component::<Movement>(&7012));
    drain(&mut rx);

    press(&mut world, 1, actions::action::SIT_STAND);
    let seated = |w: &World| crate::game_loop::character::sit_stand::is_sitting(w, 7012);
    assert!(!seated(&world), "not mid-stride");

    advance_world(&mut world, 30);
    assert!(
        !world.objects.has_component::<Movement>(&7012),
        "the walk ended"
    );
    assert!(seated(&world), "and the queued sit ran on arrival");
}

/// A new move request drops the queued sit (the next action is removed by
/// the MOVE_TO intention).
#[test]
fn a_new_move_cancels_the_queued_sit() {
    let (mut world, ..) = test_world();
    let _rx = ingame_player(&mut world, 1, 7013, 0, 0, 0);
    {
        let s = world.objects.get_component_mut::<Speeds>(&7013).unwrap();
        s.run_spd = 200.0;
        s.running = true;
    }
    handle_move_backward_to_location(&mut world, 1, &move_body((200, 0, 0), (0, 0, 0), 1));
    press(&mut world, 1, actions::action::SIT_STAND);
    handle_move_backward_to_location(&mut world, 1, &move_body((0, 200, 0), (0, 0, 0), 1));

    advance_world(&mut world, 30);
    assert!(!crate::game_loop::character::sit_stand::is_sitting(&world, 7013));
}

/// The Gludio throne (`StaticObjects.xml` 19210010, type 1) for a world
/// carrying CT_0's zones and static objects. Returns its object id.
fn gludio_throne(world: &mut World) -> i32 {
    world.data.zone_data = crate::data::zone_data::ZoneData::load_from(DIST);
    world.data.static_object_data = crate::data::StaticObjectData::load_from(DIST);
    crate::model::static_object::spawn_static_objects(world);
    *world
        .static_regions
        .values()
        .flatten()
        .find(|oid| {
            world
                .objects
                .get_component::<crate::model::static_object::StaticObj>(oid)
                .is_some_and(|s| s.static_id == 19210010)
        })
        .expect("the Gludio throne spawns")
}

/// CT_0 `useSit`'s throne branch: a member of the owning clan who targets
/// the castle's throne sits on it (`ChairSit` to self and others); anyone
/// else just sits.
#[test]
fn the_castle_owner_sits_on_the_throne() {
    let (mut world, ..) = test_world();
    let throne = gludio_throne(&mut world);
    let (x, y, z) = (-18112, 108761 - 50, -2492);
    let mut rx = ingame_player(&mut world, 1, 7014, x, y, z);
    let mut other_rx = ingame_player(&mut world, 2, 7015, x + 30, y, z);
    world.clans.insert(77, test_clan(77, 7014));
    world.clans.get_mut(&77).unwrap().castle_id = 1; // Gludio
    world
        .objects
        .get_component_mut::<Player>(&7014)
        .unwrap()
        .clan_id = 77;
    for oid in [7014, 7015] {
        world.objects.add_components(&oid, TargetRef(Some(throne)));
    }
    drain(&mut rx);
    drain(&mut other_rx);

    press(&mut world, 1, actions::action::SIT_STAND);
    assert!(crate::game_loop::character::sit_stand::is_sitting(&world, 7014));
    assert!(
        drain(&mut rx).iter().any(|p| p[0] == opcodes::CHAIR_SIT),
        "the owner is seated on the throne"
    );
    assert!(
        drain(&mut other_rx)
            .iter()
            .any(|p| p[0] == opcodes::CHAIR_SIT),
        "and bystanders see it"
    );

    // A non-owner pressing sit beside it just sits.
    press(&mut world, 2, actions::action::SIT_STAND);
    assert!(crate::game_loop::character::sit_stand::is_sitting(&world, 7015));
    assert!(
        !drain(&mut other_rx).iter().any(|p| p[0] == opcodes::CHAIR_SIT
            && i32::from_le_bytes([p[1], p[2], p[3], p[4]]) == 7015),
        "no throne for a non-owner"
    );
}

/// CT_0 37 sends `RecipeShopManageList(player, true)` and 51 sends it with
/// `false`; the packet carries `!isDwarven`.
#[test]
fn the_manufacture_actions_open_their_book() {
    let (mut world, ..) = test_world();
    let mut rx = ingame_player(&mut world, 1, 7016, 0, 0, 0);
    drain(&mut rx);
    let flag = |pkts: Vec<Vec<u8>>| {
        pkts.into_iter()
            .find(|p| p[0] == opcodes::RECIPE_SHOP_MANAGE_LIST)
            .map(|p| i32::from_le_bytes([p[9], p[10], p[11], p[12]]))
    };

    press(&mut world, 1, actions::action::DWARVEN_MANUFACTURE);
    assert_eq!(flag(drain(&mut rx)), Some(0), "dwarven book");
    press(&mut world, 1, actions::action::GENERAL_MANUFACTURE);
    assert_eq!(flag(drain(&mut rx)), Some(1), "common book");
}
