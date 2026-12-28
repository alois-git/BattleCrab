//! Naming a pet: the checks of `RequestChangePetName`, and the name's life in
//! the database.

use super::*;
use crate::game_loop::servitor::given_name;
use server_packets::{opcodes, sm_ids};

fn change_pet_name_packet(name: &str) -> Vec<u8> {
    let mut w = PacketWriter::new();
    w.write_u8(cop::REQUEST_CHANGE_PET_NAME);
    w.write_string(name);
    w.into_bytes()
}

fn world_with_wolf() -> (World, db::CmdRx, UnboundedReceiver<bytes::Bytes>, i32) {
    let (mut world, mut db_rx, _link) = servitor_world();
    let mut rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    let collar = give_collar(&mut world);
    park_collar(&mut world, collar);
    let wolf = summon_pet(&mut world, OWNER).unwrap();
    drain(&mut rx);
    drain_db(&mut db_rx);
    (world, db_rx, rx, wolf)
}

#[test]
fn a_bad_pet_name_is_refused_with_its_own_message() {
    let (mut world, mut db_rx, mut rx, wolf) = world_with_wolf();
    world.cfg.server.pet_name_template = "[A-Z].*".into();
    for (name, refusal) in [
        (
            "",
            sm_ids::YOUR_PET_S_NAME_CAN_BE_UP_TO_8_CHARACTERS_IN_LENGTH,
        ),
        (
            "Ninechars",
            sm_ids::YOUR_PET_S_NAME_CAN_BE_UP_TO_8_CHARACTERS_IN_LENGTH,
        ),
        ("My Rex", sm_ids::THERE_IS_A_SPACE_IN_THE_NAME),
        (
            "Rex!",
            sm_ids::AN_INVALID_CHARACTER_IS_INCLUDED_IN_THE_PET_S_NAME,
        ),
        // Not allowed by PetNameTemplate.
        (
            "rex",
            sm_ids::AN_INVALID_CHARACTER_IS_INCLUDED_IN_THE_PET_S_NAME,
        ),
    ] {
        on_packet(&mut world, CID, change_pet_name_packet(name));
        assert_eq!(
            ids_after_opcode(&drain(&mut rx), opcodes::SYSTEM_MESSAGE),
            [refusal],
            "{name:?}"
        );
    }
    assert!(drain_db(&mut db_rx).is_empty());
    assert_eq!(given_name(&world, wolf), None);
}

#[test]
fn a_servitor_cannot_be_named() {
    let (mut world, mut db_rx, _link) = servitor_world();
    let mut rx = ingame_caster(&mut world, CID, OWNER, 0, 0);
    on_packet(&mut world, CID, change_pet_name_packet("Rex"));
    assert!(drain(&mut rx).is_empty(), "no summon, no answer");

    summon_servitor(&mut world, OWNER, PANTHER, 283, 0, 0, 0).unwrap();
    drain(&mut rx);
    drain_db(&mut db_rx);
    on_packet(&mut world, CID, change_pet_name_packet("Rex"));
    assert!(
        drain(&mut rx)
            .iter()
            .any(|p| contains_utf16(p, "You do not have a pet."))
    );
    assert!(drain_db(&mut db_rx).is_empty());
}

#[test]
fn a_named_pet_shows_its_name_and_cannot_be_named_again() {
    let (mut world, _db_rx, mut rx, wolf) = world_with_wolf();
    let mut onlooker_rx = ingame_caster(&mut world, 2, 9902, 50, 0);
    drain(&mut onlooker_rx);
    let collar = world
        .objects
        .get_component::<PetOf>(&wolf)
        .unwrap()
        .collar_object_id;
    crate::game_loop::servitor::on_pet_name_checked(&mut world, CID, collar, "Rex".into(), false);

    let owner_packets = drain(&mut rx);
    let pet_info = owner_packets.iter().find(|p| p[0] == opcodes::PET_INFO);
    assert!(contains_utf16(pet_info.expect("PetInfo"), "Rex"));
    assert!(
        drain(&mut onlooker_rx)
            .iter()
            .any(|p| contains_utf16(p, "Rex")),
        "others see the name too"
    );
    let inventory = world.objects.get_component::<Inventory>(&OWNER).unwrap();
    assert_eq!(inventory.by_object_id(collar).unwrap().custom_type2, 1);

    on_packet(&mut world, CID, change_pet_name_packet("Max"));
    assert_eq!(
        ids_after_opcode(&drain(&mut rx), opcodes::SYSTEM_MESSAGE),
        [sm_ids::YOU_CANNOT_SET_THE_NAME_OF_THE_PET]
    );
}

/// The game world talking to a real database: SQLite, or PostgreSQL under
/// `L2R_TEST_DATABASE_URL`.
struct GameWithDatabase {
    world: World,
    events: std::sync::mpsc::Receiver<crate::events::GameEvent>,
}

impl GameWithDatabase {
    fn next_event(&self, waiting_for: &str) -> db::DbEvent {
        loop {
            let event = self
                .events
                .recv_timeout(std::time::Duration::from_secs(60))
                .unwrap_or_else(|_| panic!("the database never answered: {waiting_for}"));
            if let crate::events::GameEvent::Db(event) = event {
                return event;
            }
        }
    }

    fn create_character_with_wolf_collar(&mut self, account: &str) {
        let data = db::NewCharacter {
            account: account.into(),
            name: account.into(),
            race: 0,
            class_id: 0,
            sex: 0,
            face: 0,
            hair_style: 0,
            hair_color: 0,
            x: 0,
            y: 0,
            z: 0,
            max_hp: 100,
            max_mp: 50,
            skills: vec![],
            items: vec![db::NewItem {
                item_id: WOLF_COLLAR,
                count: 1,
                paperdoll_index: None,
            }],
            shortcuts: vec![],
            macros: vec![],
            vitality_points: 0,
            started_quests: vec![],
        };
        let create = db::DbCommand::CreateCharacter { client_id: 0, data };
        assert!(self.world.db.send(create).is_ok());
        while !matches!(
            self.next_event(account),
            db::DbEvent::CharacterCreated { .. }
        ) {}
    }

    /// Loads the character from the database and enters the world with it.
    fn log_in(&mut self, client_id: u32, account: &str) -> (i32, UnboundedReceiver<bytes::Bytes>) {
        let load = db::DbCommand::LoadCharacters {
            client_id,
            account: account.into(),
        };
        assert!(self.world.db.send(load).is_ok());
        loop {
            if let db::DbEvent::CharactersLoaded { chars, .. } = self.next_event(account) {
                let player = Player::from_char(&self.world.data, &chars[0]);
                let rx = ingame_bundle(&mut self.world, client_id, vec![], player);
                return (chars[0].object_id, rx);
            }
        }
    }

    fn log_out(&mut self, client_id: u32, player: i32) {
        crate::game_loop::net::store_and_remove_player(&mut self.world, player);
        self.world.clients.remove(&client_id);
    }

    fn summon_wolf(&mut self, player: i32) -> i32 {
        let collar = self
            .world
            .objects
            .get_component::<Inventory>(&player)
            .unwrap()
            .first_of_item(WOLF_COLLAR)
            .unwrap()
            .object_id;
        self.world
            .objects
            .get_component_mut::<Player>(&player)
            .unwrap()
            .pending_pet_collar = Some(collar);
        summon_pet(&mut self.world, player).unwrap()
    }

    fn ask_for_pet_name(&mut self, client_id: u32, name: &str) {
        on_packet(&mut self.world, client_id, change_pet_name_packet(name));
        loop {
            let event = self.next_event(name);
            let is_answer = matches!(event, db::DbEvent::PetNameChecked { .. });
            crate::game_loop::net::handle_db_event(&mut self.world, event);
            if is_answer {
                return;
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pet_name_survives_unsummoning_and_logging_out() {
    let test_db = migrated_db("pet_name").await;
    let (db_tx, db_cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, events) = std::sync::mpsc::channel();
    let handle = db::spawn(
        test_db.url.clone(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        db_cmd_rx,
        db::EventTx(event_tx),
    );
    let (mut world, _unused_db, _link) = servitor_world();
    world.data.item_data = dist::items_owned();
    world.data.npc_data = dist::npcs_owned();
    world.data.pet_data = dist::pets_owned();
    world.cfg.server.pet_name_template = ".*".into();
    world.db = db_tx;
    let mut game = GameWithDatabase { world, events };
    game.create_character_with_wolf_collar("Alice");
    game.create_character_with_wolf_collar("Bob");

    let (alice, _alice_rx) = game.log_in(1, "Alice");
    let wolf = game.summon_wolf(alice);
    game.ask_for_pet_name(1, "Rex");
    assert_eq!(given_name(&game.world, wolf), Some("Rex"));

    unsummon_servitor(&mut game.world, alice);
    let wolf = game.summon_wolf(alice);
    assert_eq!(given_name(&game.world, wolf), Some("Rex"), "summoned again");

    game.log_out(1, alice);
    let (alice, _alice_rx) = game.log_in(1, "Alice");
    let wolf = game.summon_wolf(alice);
    assert_eq!(
        given_name(&game.world, wolf),
        Some("Rex"),
        "logged in again"
    );

    // Bob's wolf cannot have the same name, in any mix of upper and lower case.
    let (bob, mut bob_rx) = game.log_in(2, "Bob");
    let wolf = game.summon_wolf(bob);
    drain(&mut bob_rx);
    game.ask_for_pet_name(2, "rEX");
    assert_eq!(
        ids_after_opcode(&drain(&mut bob_rx), opcodes::SYSTEM_MESSAGE),
        [sm_ids::THIS_IS_ALREADY_IN_USE_BY_ANOTHER_PET]
    );
    assert_eq!(given_name(&game.world, wolf), None);

    // An unnamed pet is still unnamed after a logout, so it can be named.
    game.log_out(2, bob);
    let (bob, _bob_rx) = game.log_in(2, "Bob");
    let wolf = game.summon_wolf(bob);
    game.ask_for_pet_name(2, "Max");
    assert_eq!(given_name(&game.world, wolf), Some("Max"));

    drop(game);
    tokio::task::spawn_blocking(move || handle.join().unwrap())
        .await
        .unwrap();
    test_db.remove().await;
}
