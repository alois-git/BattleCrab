//! What leaving the world stores: restart, logout and disconnect, and the
//! saved key mapping.

use super::*;

/// RequestRestart: the player is stored + removed, the client gets
/// `RestartResponse(true)`, drops back to `Authenticated`, and the reloaded
/// character list flows through the normal lobby path.
#[test]
fn restart_stores_player_and_returns_to_lobby() {
    let (mut world, _db_tx, mut db_rx, _link_rx) = test_world();
    let mut out_rx = ingame_player(&mut world, 1, 5001, 100, 200, 0);
    {
        let p = world.objects.get_component_mut::<Player>(&5001).unwrap();
        p.exp = 1234;
    }
    world
        .objects
        .get_component_mut::<Position>(&5001)
        .unwrap()
        .x = 777;

    handle_request_restart(&mut world, 1);

    // storeMe: the snapshot carries the live (not the loaded) state, and
    // is queued before the character-list reload.
    let save = expect_store_player(&mut db_rx);
    assert_eq!(
        (save.base.object_id, save.base.exp, save.base.x),
        (5001, 1234, 777)
    );
    match db_rx.try_recv() {
        Ok(db::DbCommand::LoadCharacters { client_id, account }) => {
            assert_eq!((client_id, account.as_str()), (1, "bob"));
        }
        _ => panic!("expected a LoadCharacters DB command after the store"),
    }

    // deleteMe + setConnectionState(AUTHENTICATED) + RestartResponse.TRUE.
    assert_eq!(world.objects.count::<Player>(), 0);
    assert!(matches!(
        world.clients.get(&1),
        Some(ClientSession::Authenticated(_))
    ));
    let pkt = out_rx.try_recv().unwrap();
    assert_eq!(pkt[0], server_packets::opcodes::RESTART_RESPONSE);
    assert_eq!(pkt[1], 1, "RestartResponse.TRUE");

    // The reload result lands like any character-list load: InLobby +
    // CharSelectionInfo.
    on_characters_loaded(
        &mut world,
        1,
        "bob".into(),
        vec![dummy_char(5001, "P5001")],
        true,
    );
    assert!(matches!(
        world.clients.get(&1),
        Some(ClientSession::InLobby(_))
    ));
    assert_eq!(
        out_rx.try_recv().unwrap()[0],
        server_packets::opcodes::CHAR_SELECT_INFO
    );
}

/// Logout: the player is stored + removed and the client gets `LeaveWorld`;
/// dropping the session is what closes the socket.
#[test]
fn logout_stores_player_and_sends_leave_world() {
    let (mut world, _db_tx, mut db_rx, _link_rx) = test_world();
    let mut out_rx = ingame_player(&mut world, 1, 5002, 100, 200, 0);

    handle_logout(&mut world, 1);

    assert_eq!(expect_store_player(&mut db_rx).base.object_id, 5002);
    assert_eq!(world.objects.count::<Player>(), 0);
    assert!(world.clients.is_empty(), "session dropped → socket closes");
    assert_eq!(
        out_rx.try_recv().unwrap()[0],
        server_packets::opcodes::LEAVE_WORLD
    );
}

/// An unexpected disconnect while in game persists the player too (Java
/// `GameClient.onDisconnection` → `Disconnection.storeMe().deleteMe()`).
#[test]
fn disconnect_stores_ingame_player() {
    let (mut world, _db_tx, mut db_rx, _link_rx) = test_world();
    let _out_rx = ingame_player(&mut world, 1, 5003, 100, 200, 0);

    on_disconnect(&mut world, 1);

    assert_eq!(expect_store_player(&mut db_rx).base.object_id, 5003);
    assert_eq!(world.objects.count::<Player>(), 0);
    assert!(world.clients.is_empty());
}

/// A disconnect on the loading screen (after CharacterSelect, before
/// EnterWorld) stores the character with its subclass skills, hennas and
/// shortcuts. `store_player` rewrites those tables from the save, so leaving
/// them out would wipe every subclass.
#[test]
fn a_loading_screen_disconnect_keeps_the_subclass_rows() {
    use crate::model::shortcut::{Shortcut, ShortcutType};
    let (mut world, _db_tx, mut db_rx, _link_rx) = test_world();
    let mut bundle = Player::from_char(&world.data, &dummy_char(5004, "P5004"));
    let shortcut = Shortcut {
        slot: 1,
        page: 0,
        kind: ShortcutType::Skill,
        id: 56,
        level: 1,
        character_type: 1,
        shared_reuse_group: -1,
    };
    // Playing subclass 1; the base class (0) is banked.
    bundle.player.class_index = 1;
    bundle.player.skills_by_index.insert(0, vec![(3, 2, 0)]);
    bundle.player.hennas_by_index.insert(0, vec![(1, 42)]);
    bundle.player.shortcuts_by_index.insert(0, vec![shortcut]);
    let (out_tx, _out_rx) = tokio::sync::mpsc::unbounded_channel();
    let s = get_test_session(1, out_tx, bundle);
    world
        .clients
        .insert(1, ClientSession::Entering(Box::new(s)));

    on_disconnect(&mut world, 1);

    let save = expect_store_player(&mut db_rx);
    assert_eq!(save.base.object_id, 5004);
    assert_eq!(save.class_index, 1, "the rows of the class being played");
    assert_eq!(save.skills_by_index.get(&0), Some(&vec![(3, 2, 0)]));
    assert_eq!(save.hennas_by_index.get(&0), Some(&vec![(1, 42)]));
    assert_eq!(save.shortcuts_by_index.get(&0), Some(&vec![shortcut]));
    assert!(world.clients.is_empty());
}
