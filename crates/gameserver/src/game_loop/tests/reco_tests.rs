//! Recommendations: once per day and target, `AltRecommend`, and the daily reset.

use super::*;

use crate::db::DbCommand;
use crate::game_loop::character::reco;
use crate::model::Player;
use crate::model::components::combat::TargetRef;
use crate::network::server_packets::opcodes;
use crate::network::server_packets::sm_ids;

const GIVER: i32 = 9101;
const TAKER: i32 = 9102;

fn evaluate(world: &mut World) {
    reco::handle_request_evaluate(world, 1, &TAKER.to_le_bytes());
}

fn counts(world: &World, oid: i32) -> (i32, i32) {
    let p = world.objects.get_component::<Player>(&oid).unwrap();
    (p.rec_have, p.rec_left)
}

/// What `two_players` keeps alive besides the world and the giver's packets.
struct Kept {
    _db_tx: db::CmdTx,
    _taker_rx: UnboundedReceiver<bytes::Bytes>,
    _link: UnboundedReceiver<LoginLinkCommand>,
}

/// A level-40 giver (client 1) targeting the taker; both start with today's
/// day (`dummy_char`).
fn two_players() -> (World, UnboundedReceiver<bytes::Bytes>, db::CmdRx, Kept) {
    let (mut world, db_tx, mut db_rx, link) = test_world();
    let giver_rx = ingame_player(&mut world, 1, GIVER, 0, 0, 0);
    let taker_rx = ingame_player(&mut world, 2, TAKER, 10, 0, 0);
    set_level(&mut world, GIVER, 40);
    world.objects.add_components(&GIVER, TargetRef(Some(TAKER)));
    drain_db(&mut db_rx);
    let kept = Kept {
        _db_tx: db_tx,
        _taker_rx: taker_rx,
        _link: link,
    };
    (world, giver_rx, db_rx, kept)
}

#[test]
fn the_same_character_is_recommended_once_a_day() {
    let (mut world, mut rx, mut db_rx, _kept) = two_players();
    drain(&mut rx);

    evaluate(&mut world);
    assert_eq!(counts(&world, TAKER).0, 1);
    assert_eq!(counts(&world, GIVER).1, 19);
    assert!(drain_db(&mut db_rx).iter().any(|c| matches!(
        c,
        DbCommand::AddRecommend {
            char_id: GIVER,
            target_id: TAKER
        }
    )));
    drain(&mut rx);

    evaluate(&mut world);
    assert_eq!(counts(&world, TAKER).0, 1, "no second recommendation");
    assert_eq!(counts(&world, GIVER).1, 19);
    assert!(
        ids_after_opcode(&drain(&mut rx), opcodes::SYSTEM_MESSAGE)
            .contains(&sm_ids::THAT_CHARACTER_HAS_ALREADY_BEEN_RECOMMENDED)
    );
}

#[test]
fn alt_recommend_allows_the_same_character_again_and_writes_nothing() {
    let (mut world, _rx, mut db_rx, _kept) = two_players();
    world.cfg.character.alt_recommend = true;

    evaluate(&mut world);
    evaluate(&mut world);
    assert_eq!(counts(&world, TAKER).0, 2);
    assert!(
        !drain_db(&mut db_rx)
            .iter()
            .any(|c| matches!(c, DbCommand::AddRecommend { .. }))
    );
}

#[test]
fn a_new_day_gives_by_level_and_takes_some_received_away() {
    let (mut world, _rx, mut db_rx, _kept) = two_players();
    for (level, left, have) in [(5, 0, 10), (15, 3, 9), (30, 6, 8), (60, 9, 7)] {
        set_level(&mut world, GIVER, level);
        {
            let p = world.objects.get_component_mut::<Player>(&GIVER).unwrap();
            p.rec_have = 10;
            p.recommended = vec![TAKER];
        }
        // 2026-12-23 09:15 UTC: before 13:00, so the day began yesterday.
        let now = 1_798_017_300_000;
        reco::restart(&mut world, GIVER, now);
        let p = world.objects.get_component::<Player>(&GIVER).unwrap();
        assert_eq!((p.rec_left, p.rec_have), (left, have), "level {level}");
        assert!(p.recommended.is_empty());
        // The reset is always at 13 o'clock but keeps the minutes of the current time, so
        // here it is yesterday at 13:15.
        assert_eq!(p.last_recom_date, now + 4 * 3_600_000 - 86_400_000);
    }
    assert!(
        drain_db(&mut db_rx)
            .iter()
            .any(|c| matches!(c, DbCommand::ClearRecommends { char_id: GIVER }))
    );
}

#[test]
fn a_login_after_a_full_day_restarts_it() {
    let (mut world, _rx, _db_rx, _kept) = two_players();
    let now = commons::util::now_millis();
    world
        .objects
        .get_component_mut::<Player>(&GIVER)
        .unwrap()
        .last_recom_date = now - 86_400_000 - 1;
    reco::check_on_enter_world(&mut world, GIVER);
    assert_eq!(counts(&world, GIVER).1, 9, "level 40 day");

    // A day not over yet is left alone.
    world
        .objects
        .get_component_mut::<Player>(&GIVER)
        .unwrap()
        .rec_left = 1;
    reco::check_on_enter_world(&mut world, GIVER);
    assert_eq!(counts(&world, GIVER).1, 1);
}
