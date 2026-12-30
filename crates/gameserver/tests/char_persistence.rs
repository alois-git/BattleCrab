//! Creates, loads, deletes and restores a character through the real database thread, with
//! a temporary database (SQLite, or PostgreSQL if `L2R_TEST_DATABASE_URL` is set).

use std::time::Duration;

use gameserver::db::{self, CreateResult, DbCommand, DbEvent, NewCharacter};

/// Builds the full schema in the temp database at `url`, the way production
/// gets it: the migrations.
async fn migrate(url: &str) {
    use migration::MigratorTrait;
    let db = commons::db::connect(url, 1).await.unwrap();
    migration::Migrator::up(&db, None).await.unwrap();
    db.close().await.unwrap();
}

fn new_char(name: &str) -> NewCharacter {
    NewCharacter {
        account: "acc".into(),
        name: name.into(),
        race: 0,
        class_id: 0,
        sex: 0,
        face: 1,
        hair_style: 2,
        hair_color: 3,
        x: -71338,
        y: 258271,
        z: -3104,
        max_hp: 80,
        max_mp: 30,
        skills: vec![(1177, 1)],
        items: vec![],
        shortcuts: vec![],
        macros: vec![],
        started_quests: vec![],
    }
}

/// The full save data of a loaded character, like that of the game thread. Tests change it
/// and send it as one `StorePlayer`.
fn save_from(c: &gameserver::db::CharData) -> db::PlayerSaveData {
    db::PlayerSaveData {
        store_items: true,
        base: db::PlayerSnapshot {
            object_id: c.object_id,
            level: c.base_level,
            max_hp: c.max_hp,
            cur_hp: c.cur_hp,
            // `CharData` carries no max CP (it is recomputed from the template
            // at spawn); current CP round-trips, so feed it back through.
            max_cp: 0,
            cur_cp: c.cur_cp,
            max_mp: c.max_mp,
            cur_mp: c.cur_mp,
            face: c.face,
            hair_style: c.hair_style,
            hair_color: c.hair_color,
            sex: c.sex,
            heading: 0,
            x: c.x,
            y: c.y,
            z: c.z,
            exp_before_death: 0,
            exp: c.base_exp,
            sp: c.base_sp,
            karma: c.karma,
            pvp_kills: c.pvp_kills,
            pk_kills: c.pk_kills,
            rec_have: c.rec_have,
            rec_left: c.rec_left,
            last_recom_date: c.last_recom_date,
            online_seconds: c.online_seconds,
            race: c.race,
            class_id: c.class_id,
            base_class_id: c.base_class_id,
            pccafe_points: c.pccafe_points,
            noble: false,
            in_seven_signs_dungeon: c.in_seven_signs_dungeon,
            subclasses: c.subclasses.clone(),
        },
        items: c.items.clone(),
        skills: c.skills.clone(),
        skills_by_index: Default::default(),
        hennas_by_index: Default::default(),
        shortcuts_by_index: Default::default(),
        class_index: 0,
        hennas: c.hennas.clone(),
        recipe_book: c.recipe_book.iter().map(|&id| (id, true)).collect(),
        variables: c.variables.clone(),
        pets: c.pets.clone(),
        summons: c.summons.clone(),
        shortcuts: c.shortcuts.clone(),
        macros: c.macros.clone(),
        quests: c.quests.clone(),
        skill_reuses: c.skill_reuses.clone(),
        skill_buffs: c.skill_buffs.clone(),
    }
}

fn recv(rx: &std::sync::mpsc::Receiver<gameserver::events::GameEvent>) -> DbEvent {
    loop {
        let gameserver::events::GameEvent::Db(event) =
            rx.recv_timeout(Duration::from_secs(5)).expect("db event")
        else {
            unreachable!("the DB thread only sends DB events");
        };
        match event {
            // Boot-time pushes (id reservation, premium/grand-boss/cursed-weapon/
            // clan tables), not part of any exchange.
            DbEvent::IdBlock { .. }
            | DbEvent::GlobalVariablesLoaded { .. }
            | DbEvent::ClansLoaded { .. }
            | DbEvent::PremiumLoaded { .. }
            | DbEvent::LotteryLoaded { .. }
            | DbEvent::FishingChampionshipLoaded { .. }
            | DbEvent::MdtLoaded { .. }
            | DbEvent::CharNamesLoaded { .. }
            | DbEvent::GroundItemsLoaded { .. }
            | DbEvent::PunishmentsLoaded { .. }
            | DbEvent::FavoritesLoaded { .. }
            | DbEvent::GrandBossesLoaded { .. }
            | DbEvent::CursedWeaponsLoaded { .. }
            | DbEvent::CastlesLoaded { .. }
            | DbEvent::CastleFunctionsLoaded { .. }
            | DbEvent::SiegesLoaded { .. }
            | DbEvent::ManorLoaded { .. }
            | DbEvent::ClanHallsLoaded { .. }
            | DbEvent::HallSiegesLoaded { .. }
            | DbEvent::ClanHallAuctionsLoaded { .. }
            | DbEvent::ResidenceFunctionsLoaded { .. }
            | DbEvent::MercenariesLoaded { .. }
            | DbEvent::BuyListStockLoaded { .. }
            | DbEvent::OlympiadLoaded { .. }
            | DbEvent::SevenSignsLoaded { .. }
            | DbEvent::AutoSpawnsLoaded { .. }
            | DbEvent::DimensionalRiftLoaded { .. }
            | DbEvent::HeroesLoaded { .. }
            | DbEvent::NpcRespawnsLoaded { .. }
            | DbEvent::RaidPointsLoaded { .. }
            | DbEvent::OfflineTradersLoaded { .. } => continue,
            other => return other,
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn create_persist_delete_restore() {
    // Temp database with the migrated schema.
    let test_db = commons::db::testing::TestDb::new("g3").await;
    let url = test_db.url.clone();

    migrate(&url).await;

    // Run the DB thread against it.
    let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    let handle = db::spawn(
        url.clone(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        cmd_rx,
        db::EventTx(event_tx),
    );

    // Create a character.
    cmd_tx
        .send(DbCommand::CreateCharacter {
            client_id: 1,
            data: new_char("Hero"),
        })
        .unwrap();
    // The new character list comes before `CharCreateOk`.
    let char_id = match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            assert_eq!(chars.len(), 1);
            assert_eq!(chars[0].name, "Hero");
            assert_eq!(chars[0].x, -71338);
            assert_eq!(chars[0].max_hp, 80);
            assert!(chars[0].object_id >= 0x10000000);
            chars[0].object_id
        }
        _ => panic!("expected CharactersLoaded"),
    };
    match recv(&event_rx) {
        DbEvent::CharacterCreated { result, .. } => assert_eq!(result, CreateResult::Ok),
        _ => panic!("expected CharacterCreated"),
    }

    // Duplicate name is rejected.
    cmd_tx
        .send(DbCommand::CreateCharacter {
            client_id: 1,
            data: new_char("Hero"),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharacterCreated { result, .. } => assert_eq!(result, CreateResult::NameExists),
        _ => panic!("expected CharacterCreated(NameExists)"),
    }

    // It persists: a fresh load still finds it.
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => assert_eq!(chars.len(), 1),
        _ => panic!("expected CharactersLoaded"),
    }

    // A character marked for deletion stays in the list and shows the time.
    let delete_time = commons::util::now_millis() + 3 * 86_400_000;
    cmd_tx
        .send(DbCommand::MarkDelete {
            client_id: 1,
            account: "acc".into(),
            char_id,
            delete_time,
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            assert_eq!(chars.len(), 1);
            assert_eq!(chars[0].delete_time, delete_time);
        }
        _ => panic!("expected CharactersLoaded"),
    }

    cmd_tx
        .send(DbCommand::RestoreCharacter {
            client_id: 1,
            account: "acc".into(),
            char_id,
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            assert_eq!(chars.len(), 1);
            assert_eq!(chars[0].delete_time, 0);
        }
        _ => panic!("expected CharactersLoaded"),
    }

    // Char count for the login server's ReplyCharacters.
    cmd_tx
        .send(DbCommand::CountCharacters {
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharCount {
            count, del_times, ..
        } => {
            assert_eq!(count, 1);
            assert!(del_times.is_empty());
        }
        _ => panic!("expected CharCount"),
    }

    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();
    test_db.remove().await;
}

/// The character count on the server list must match the character selection. A character
/// whose deletion time has passed is removed and not counted. One still waiting for its
/// deletion counts.
#[tokio::test]
async fn login_char_count_excludes_expired_deletions() {
    let test_db = commons::db::testing::TestDb::new("charcount").await;
    let url = test_db.url.clone();

    migrate(&url).await;

    let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    let handle = db::spawn(
        url.clone(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        cmd_rx,
        db::EventTx(event_tx),
    );

    // Three characters on the account.
    for name in ["Alive", "Pending", "Doomed"] {
        cmd_tx
            .send(DbCommand::CreateCharacter {
                client_id: 1,
                data: new_char(name),
            })
            .unwrap();
        recv(&event_rx); // CharacterCreated
        recv(&event_rx); // CharactersLoaded
    }
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    let chars = match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => chars,
        _ => panic!("expected CharactersLoaded"),
    };
    let id_of = |n: &str| chars.iter().find(|c| c.name == n).unwrap().object_id;
    let now = commons::util::now_millis();

    // "Pending" will be deleted later. The time of "Doomed" is already over, and it is
    // written directly so that nothing removes the character before the count.
    cmd_tx
        .send(DbCommand::MarkDelete {
            client_id: 1,
            account: "acc".into(),
            char_id: id_of("Pending"),
            delete_time: now + 3 * 86_400_000,
        })
        .unwrap();
    recv(&event_rx); // CharactersLoaded (Pending kept — still counting down)
    {
        use models::entity::characters::{Column, Entity};
        use models::sea_orm::sea_query::Expr;
        use models::sea_orm::{ColumnTrait, EntityTrait, QueryFilter};
        let db = commons::db::connect(&url, 1).await.unwrap();
        Entity::update_many()
            .col_expr(Column::Deletetime, Expr::value(1_i64))
            .filter(Column::CharId.eq(id_of("Doomed")))
            .exec(&db)
            .await
            .unwrap();
        db.close().await.unwrap();
    }

    // "Doomed" was deleted, so two of three characters are left, and one of them is marked
    // for deletion.
    cmd_tx
        .send(DbCommand::CountCharacters {
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharCount {
            count, del_times, ..
        } => {
            assert_eq!(count, 2, "expired deletion excluded from the login count");
            assert_eq!(
                del_times.len(),
                1,
                "only the still-counting-down deletion is reported"
            );
        }
        _ => panic!("expected CharCount"),
    }

    // …and the expired row is actually purged, so the char-select list agrees.
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            assert_eq!(chars.len(), 2, "two characters remain");
            assert!(
                !chars.iter().any(|c| c.name == "Doomed"),
                "expired char purged"
            );
        }
        _ => panic!("expected CharactersLoaded"),
    }

    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();
    test_db.remove().await;
}

/// The first shortcuts and macros are saved when the character is created. Shortcuts to
/// items use the object ids of the new items, and those to missing items are dropped. Macro
/// commands are stored as `type,d1,d2[,cmd];`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn shortcuts_and_macros_persist() {
    use gameserver::model::shortcut::{Macro, MacroCmd, MacroType, ShortcutType};

    let test_db = commons::db::testing::TestDb::new("g96").await;
    let url = test_db.url.clone();

    migrate(&url).await;

    let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    let handle = db::spawn(
        url.clone(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        cmd_rx,
        db::EventTx(event_tx),
    );

    let sc = |slot: i32, kind: ShortcutType, id: i32, level: i32| db::NewShortcut {
        slot,
        page: 0,
        kind,
        id,
        level,
    };
    let preset = Macro {
        id: 10000,
        icon: 1,
        name: "preset".into(),
        descr: "d".into(),
        acronym: "p".into(),
        commands: vec![
            MacroCmd {
                entry: 0,
                kind: MacroType::Skill,
                d1: 1177,
                d2: 1,
                cmd: String::new(),
            },
            MacroCmd {
                entry: 1,
                kind: MacroType::Text,
                d1: 0,
                d2: 0,
                cmd: "/loc".into(),
            },
        ],
    };
    let mut data = new_char("Shorty");
    data.items = vec![db::NewItem {
        item_id: 2369,
        count: 1,
        paperdoll_index: Some(5),
    }];
    data.shortcuts = vec![
        sc(0, ShortcutType::Action, 2, 0),
        sc(1, ShortcutType::Item, 2369, 0),
        sc(2, ShortcutType::Item, 999, 0), // item the class didn't get — dropped
        sc(3, ShortcutType::Skill, 1177, 1),
        sc(4, ShortcutType::Macro, 10000, 0),
    ];
    data.macros = vec![preset.clone()];

    cmd_tx
        .send(DbCommand::CreateCharacter { client_id: 1, data })
        .unwrap();
    // The new character list comes before `CharCreateOk`.
    let loaded = match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            let c = &chars[0];
            assert_eq!(c.items.len(), 1);
            let item_oid = c.items[0].object_id;
            assert_eq!(c.shortcuts.len(), 4, "missing-item shortcut dropped");
            let item_sc = c
                .shortcuts
                .iter()
                .find(|s| s.kind == ShortcutType::Item)
                .unwrap();
            assert_eq!(
                item_sc.id, item_oid,
                "ITEM shortcut resolved to the created object id"
            );
            assert!(
                c.shortcuts
                    .iter()
                    .any(|s| s.kind == ShortcutType::Skill && s.id == 1177 && s.level == 1)
            );
            assert!(
                c.shortcuts
                    .iter()
                    .any(|s| s.kind == ShortcutType::Macro && s.id == 10000)
            );
            assert_eq!(c.macros.len(), 1);
            assert_eq!(
                c.macros[0].commands, preset.commands,
                "commands column round-trips"
            );
            c.clone()
        }
        _ => panic!("expected CharactersLoaded"),
    };
    match recv(&event_rx) {
        DbEvent::CharacterCreated { result, .. } => assert_eq!(result, CreateResult::Ok),
        _ => panic!("expected CharacterCreated"),
    }

    // Overwrites slot 0, deletes slot 3 and replaces the macro, all in one `StorePlayer`.
    // The rows that did not change must stay.
    let mut save = save_from(&loaded);
    // A base `characters` column (pccafe_points) round-trips through the flush.
    save.base.pccafe_points = 4200;
    save.base.in_seven_signs_dungeon = true;
    for sc in save
        .shortcuts
        .iter_mut()
        .filter(|s| s.slot == 0 && s.page == 0)
    {
        sc.kind = ShortcutType::Skill;
        sc.id = 1177;
        sc.level = 2;
    }
    save.shortcuts.retain(|s| !(s.slot == 3 && s.page == 0));
    save.macros = vec![Macro {
        id: 1000,
        icon: 0,
        name: "mine".into(),
        descr: String::new(),
        acronym: String::new(),
        commands: vec![],
    }];
    cmd_tx
        .send(DbCommand::StorePlayer {
            save: Box::new(save),
        })
        .unwrap();
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            let c = &chars[0];
            assert_eq!(c.shortcuts.len(), 3);
            let slot0 = c
                .shortcuts
                .iter()
                .find(|s| s.slot == 0 && s.page == 0)
                .unwrap();
            assert_eq!(
                (slot0.kind, slot0.id, slot0.level),
                (ShortcutType::Skill, 1177, 2),
                "slot overwritten in place"
            );
            assert!(
                !c.shortcuts.iter().any(|s| s.slot == 3),
                "deleted slot gone"
            );
            assert_eq!(c.macros.len(), 1);
            assert_eq!(c.macros[0].id, 1000, "preset deleted, user macro kept");
            // Untouched child rows survive the reconcile.
            assert_eq!(c.items.len(), 1, "item preserved");
            assert!(
                c.skills.iter().any(|&(id, lvl, _)| id == 1177 && lvl == 1),
                "skill preserved"
            );
            assert_eq!(c.pccafe_points, 4200, "pccafe points persisted");
            assert!(
                c.in_seven_signs_dungeon,
                "the Seven Signs dungeon flag persisted"
            );
        }
        _ => panic!("expected CharactersLoaded"),
    }

    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();
    test_db.remove().await;
}

/// Adding a friend writes a row for both characters, and removing one deletes both. The
/// list also has the friend's name, level and class.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn friendships_persist() {
    let test_db = commons::db::testing::TestDb::new("g10").await;
    let url = test_db.url.clone();

    migrate(&url).await;

    let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    let handle = db::spawn(
        url.clone(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        cmd_rx,
        db::EventTx(event_tx),
    );

    // Two characters on separate accounts.
    cmd_tx
        .send(DbCommand::CreateCharacter {
            client_id: 1,
            data: new_char("Aria"),
        })
        .unwrap();
    let aria = match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => chars[0].object_id,
        _ => panic!("expected CharactersLoaded"),
    };
    recv(&event_rx); // CharacterCreated
    let mut second = new_char("Boro");
    second.account = "acc2".into();
    cmd_tx
        .send(DbCommand::CreateCharacter {
            client_id: 2,
            data: second,
        })
        .unwrap();
    let boro = match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => chars[0].object_id,
        _ => panic!("expected CharactersLoaded"),
    };
    recv(&event_rx); // CharacterCreated

    // Befriend + reload: both sides see each other with joined columns.
    cmd_tx
        .send(DbCommand::InsertFriendPair { a: aria, b: boro })
        .unwrap();
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            assert_eq!(chars[0].friends.len(), 1);
            let f = &chars[0].friends[0];
            assert_eq!((f.char_id, f.name.as_str(), f.level), (boro, "Boro", 1));
        }
        _ => panic!("expected CharactersLoaded"),
    }
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 2,
            account: "acc2".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            assert_eq!(chars[0].friends.len(), 1);
            assert_eq!(chars[0].friends[0].char_id, aria);
        }
        _ => panic!("expected CharactersLoaded"),
    }

    // Unfriend removes both rows.
    cmd_tx
        .send(DbCommand::DeleteFriendPair { a: boro, b: aria })
        .unwrap();
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => assert!(chars[0].friends.is_empty()),
        _ => panic!("expected CharactersLoaded"),
    }

    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();
    test_db.remove().await;
}

/// Variables of a quest without a `<state>` row are not loaded.
#[tokio::test]
async fn quest_states_persist() {
    use gameserver::model::quest::{QuestState, state};

    let test_db = commons::db::testing::TestDb::new("g11").await;
    let url = test_db.url.clone();

    migrate(&url).await;

    let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    let handle = db::spawn(
        url.clone(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        cmd_rx,
        db::EventTx(event_tx),
    );

    cmd_tx
        .send(DbCommand::CreateCharacter {
            client_id: 1,
            data: new_char("Ques"),
        })
        .unwrap();
    let loaded = match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => chars[0].clone(),
        _ => panic!("expected CharactersLoaded"),
    };
    recv(&event_rx); // CharacterCreated

    let quest = "Q00258_BringWolfPelts";
    // Flush the quest STARTED at cond 2 as one memory-first `StorePlayer`. The DB
    // thread writes one `<state>` row + a `cond` row inside the reconcile
    // transaction; the load path rebuilds the `QuestState`.
    {
        let mut save = save_from(&loaded);
        let mut qs = QuestState {
            state: state::STARTED,
            ..Default::default()
        };
        qs.vars.insert("cond".into(), "2".into());
        save.quests.insert(quest.into(), qs);
        cmd_tx
            .send(DbCommand::StorePlayer {
                save: Box::new(save),
            })
            .unwrap();
    }
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            let quests = &chars[0].quests;
            assert_eq!(quests.len(), 1);
            let qs = &quests[quest];
            assert_eq!(qs.state, state::STARTED);
            assert_eq!(qs.cond(), 2);
        }
        _ => panic!("expected CharactersLoaded"),
    }

    // A completed quest keeps only its `<state>` row.
    {
        let mut save = save_from(&loaded);
        save.quests.insert(
            quest.into(),
            QuestState {
                state: state::COMPLETED,
                ..Default::default()
            },
        );
        cmd_tx
            .send(DbCommand::StorePlayer {
                save: Box::new(save),
            })
            .unwrap();
    }
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            let qs = &chars[0].quests[quest];
            assert_eq!(qs.state, state::COMPLETED);
            assert!(qs.vars.is_empty(), "COMPLETED keeps only <state>");
        }
        _ => panic!("expected CharactersLoaded"),
    }

    // Repeatable exit (quest forgotten): flushing with no quest at all makes the
    // reconcile delete every row for it.
    cmd_tx
        .send(DbCommand::StorePlayer {
            save: Box::new(save_from(&loaded)),
        })
        .unwrap();
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => assert!(chars[0].quests.is_empty()),
        _ => panic!("expected CharactersLoaded"),
    }

    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();
    test_db.remove().await;
}

/// A new character has no recommendations to give. The list of characters recommended today
/// is stored and can be cleared.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn recommendations_persist() {
    let test_db = commons::db::testing::TestDb::new("reco").await;
    let url = test_db.url.clone();

    migrate(&url).await;

    let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    let handle = db::spawn(
        url.clone(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        cmd_rx,
        db::EventTx(event_tx),
    );

    // A new character has no recommendations to give until the next 13:00.
    cmd_tx
        .send(DbCommand::CreateCharacter {
            client_id: 1,
            data: new_char("Recruit"),
        })
        .unwrap();
    // The new character list comes before `CharCreateOk`.
    let loaded = match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            assert_eq!(
                (chars[0].rec_have, chars[0].rec_left),
                (0, 0),
                "new character"
            );
            assert!(chars[0].last_recom_date > 0, "stamped at creation");
            chars[0].clone()
        }
        _ => panic!("expected CharactersLoaded"),
    };
    assert!(matches!(
        recv(&event_rx),
        DbEvent::CharacterCreated {
            result: CreateResult::Ok,
            ..
        }
    ));

    // Flush updated counts (recommended a few players, received one).
    let mut save = save_from(&loaded);
    save.base.rec_have = 7;
    save.base.rec_left = 13;
    save.base.last_recom_date = 1234;
    save.base.online_seconds = 5678;
    cmd_tx
        .send(DbCommand::StorePlayer {
            save: Box::new(save),
        })
        .unwrap();

    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            assert_eq!(
                (
                    chars[0].rec_have,
                    chars[0].rec_left,
                    chars[0].last_recom_date,
                    chars[0].online_seconds
                ),
                (7, 13, 1234, 5678),
                "flushed counts persist"
            );
        }
        _ => panic!("expected CharactersLoaded"),
    }

    // The day's list: two recommendations come back at load, a new day
    // clears them.
    let char_id = loaded.object_id;
    for target_id in [500, 501] {
        cmd_tx
            .send(DbCommand::AddRecommend { char_id, target_id })
            .unwrap();
    }
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            let mut recommended = chars[0].recommended.clone();
            recommended.sort_unstable();
            assert_eq!(recommended, vec![500, 501], "the day's list");
        }
        _ => panic!("expected CharactersLoaded"),
    }
    cmd_tx.send(DbCommand::ClearRecommends { char_id }).unwrap();
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            assert!(chars[0].recommended.is_empty(), "a new day");
        }
        _ => panic!("expected CharactersLoaded"),
    }

    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();
    test_db.remove().await;
}

/// A skill's cooldown is stored with the time it ends. One that has ended while the player
/// was offline is not loaded. Saving without cooldowns clears the table.
#[tokio::test]
async fn skill_reuse_cooldowns_persist() {
    let test_db = commons::db::testing::TestDb::new("g139").await;
    let url = test_db.url.clone();

    migrate(&url).await;

    let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    let handle = db::spawn(
        url.clone(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        cmd_rx,
        db::EventTx(event_tx),
    );

    cmd_tx
        .send(DbCommand::CreateCharacter {
            client_id: 1,
            data: new_char("Cooldown"),
        })
        .unwrap();
    let loaded = match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => chars[0].clone(),
        _ => panic!("expected CharactersLoaded"),
    };
    recv(&event_rx); // CharacterCreated

    let now = commons::util::now_millis();
    let mut save = save_from(&loaded);
    save.skill_reuses = vec![
        db::SkillReuseRow {
            reuse_key: 1177,
            skill_level: 3,
            reuse_delay: 300_000,
            systime_ms: now + 120_000,
        },
        db::SkillReuseRow {
            reuse_key: 1178,
            skill_level: 1,
            reuse_delay: 10_000,
            systime_ms: now - 5_000,
        },
    ];
    cmd_tx
        .send(DbCommand::StorePlayer {
            save: Box::new(save),
        })
        .unwrap();
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            let r = &chars[0].skill_reuses;
            assert_eq!(
                r.len(),
                1,
                "the already-elapsed cooldown is filtered on load"
            );
            assert_eq!(
                (r[0].reuse_key, r[0].skill_level, r[0].reuse_delay),
                (1177, 3, 300_000)
            );
            assert!(
                r[0].systime_ms >= now + 120_000 - 5_000,
                "future systime preserved"
            );
        }
        _ => panic!("expected CharactersLoaded"),
    }

    // A flush with no live cooldowns clears the table (the reconcile always deletes).
    cmd_tx
        .send(DbCommand::StorePlayer {
            save: Box::new(save_from(&loaded)),
        })
        .unwrap();
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => assert!(chars[0].skill_reuses.is_empty()),
        _ => panic!("expected CharactersLoaded"),
    }

    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();
    test_db.remove().await;
}

/// Buffs do not run out while the player is offline, so their remaining time comes back
/// unchanged. Buffs and cooldowns share the table `character_skills_save` and must not mix.
#[tokio::test]
async fn active_buffs_persist_with_frozen_countdown() {
    let test_db = commons::db::testing::TestDb::new("buffsave").await;
    let url = test_db.url.clone();

    migrate(&url).await;

    let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    let handle = db::spawn(
        url.clone(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        cmd_rx,
        db::EventTx(event_tx),
    );

    cmd_tx
        .send(DbCommand::CreateCharacter {
            client_id: 1,
            data: new_char("Buffed"),
        })
        .unwrap();
    let loaded = match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => chars[0].clone(),
        _ => panic!("expected CharactersLoaded"),
    };
    recv(&event_rx); // CharacterCreated

    let now = commons::util::now_millis();
    let mut save = save_from(&loaded);
    // Wind Walk with 20 min left, Might with 5 s left, and an already-dead row.
    save.skill_buffs = vec![
        db::SkillBuffRow {
            skill_id: 1204,
            skill_level: 2,
            remaining_time_secs: 1200,
        },
        db::SkillBuffRow {
            skill_id: 1068,
            skill_level: 3,
            remaining_time_secs: 5,
        },
        db::SkillBuffRow {
            skill_id: 1085,
            skill_level: 1,
            remaining_time_secs: 0,
        },
    ];
    // Cooldowns share the table; they must not come back as buffs. Might has a running buff
    // and a running cooldown, which once made the whole save fail.
    save.skill_reuses = vec![
        db::SkillReuseRow {
            reuse_key: 1177,
            skill_level: 3,
            reuse_delay: 300_000,
            systime_ms: now + 120_000,
        },
        db::SkillReuseRow {
            reuse_key: 1068,
            skill_level: 3,
            reuse_delay: 60_000,
            systime_ms: now + 50_000,
        },
    ];
    save.base.exp += 1234;
    cmd_tx
        .send(DbCommand::StorePlayer {
            save: Box::new(save),
        })
        .unwrap();
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            let b = &chars[0].skill_buffs;
            assert_eq!(b.len(), 2, "the zero-remaining buff is filtered on load");
            // `buff_index` order is preserved, so the bar comes back as stored.
            assert_eq!(
                (b[0].skill_id, b[0].skill_level, b[0].remaining_time_secs),
                (1204, 2, 1200)
            );
            assert_eq!(
                (b[1].skill_id, b[1].skill_level, b[1].remaining_time_secs),
                (1068, 3, 5)
            );
            let mut cooldowns: Vec<_> = chars[0]
                .skill_reuses
                .iter()
                .map(|r| (r.reuse_key, r.skill_level, r.reuse_delay, r.systime_ms))
                .collect();
            cooldowns.sort();
            assert_eq!(
                cooldowns,
                [
                    (1068, 3, 60_000, now + 50_000),
                    (1177, 3, 300_000, now + 120_000)
                ]
            );
            assert_eq!(chars[0].exp, loaded.exp + 1234);
        }
        _ => panic!("expected CharactersLoaded"),
    }

    // A flush with no live buffs clears them (the reconcile always deletes).
    cmd_tx
        .send(DbCommand::StorePlayer {
            save: Box::new(save_from(&loaded)),
        })
        .unwrap();
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => assert!(chars[0].skill_buffs.is_empty()),
        _ => panic!("expected CharactersLoaded"),
    }

    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();
    test_db.remove().await;
}

/// A pet's row in `pets` is saved with the character and belongs to the object id of its
/// collar.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pets_persist() {
    let test_db = commons::db::testing::TestDb::new("g29pets").await;
    let url = test_db.url.clone();

    migrate(&url).await;

    let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    let handle = db::spawn(
        url.clone(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        cmd_rx,
        db::EventTx(event_tx),
    );

    let mut data = new_char("Beastmaster");
    // The Wolf Collar this pet is bound to.
    data.items = vec![db::NewItem {
        item_id: 2375,
        count: 1,
        paperdoll_index: None,
    }];
    cmd_tx
        .send(DbCommand::CreateCharacter { client_id: 1, data })
        .unwrap();
    // The new character list comes before `CharCreateOk`.
    let loaded = match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            assert!(chars[0].pets.is_empty(), "a new character owns no pets");
            chars[0].clone()
        }
        _ => panic!("expected CharactersLoaded"),
    };
    match recv(&event_rx) {
        DbEvent::CharacterCreated { result, .. } => assert_eq!(result, CreateResult::Ok),
        _ => panic!("expected CharacterCreated"),
    }
    let collar_oid = loaded.items[0].object_id;

    // Summon + wound the pet, then flush the character.
    let mut save = save_from(&loaded);
    save.pets = vec![db::PetRow {
        collar_object_id: collar_oid,
        name: "Wolf".into(),
        level: 5,
        cur_hp: 91.5,
        cur_mp: 20.0,
        exp: 12_345,
        sp: 67,
        fed: 140,
        // Tells whether the pet was out at logout. It is then summoned again at login.
        restore: true,
    }];
    // A servitor has no collar as pets have. It is made again from its summoning skill at
    // the next login.
    save.summons = vec![db::SummonRow {
        summon_skill_id: 1111,
        cur_hp: 320,
        cur_mp: 45,
        remaining_secs: 900,
        buffs: vec![db::SkillBuffRow {
            skill_id: 1144,
            skill_level: 1,
            remaining_time_secs: 480,
        }],
    }];
    cmd_tx
        .send(DbCommand::StorePlayer {
            save: Box::new(save),
        })
        .unwrap();
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    let reloaded = match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            let c = &chars[0];
            assert_eq!(c.pets.len(), 1, "the pet row came back");
            let p = &c.pets[0];
            assert_eq!(
                p.collar_object_id, collar_oid,
                "keyed by the collar's object id"
            );
            assert_eq!(p.level, 5);
            assert_eq!(p.exp, 12_345);
            assert_eq!(p.sp, 67);
            assert_eq!(p.fed, 140);
            assert_eq!(p.cur_hp, 91.5, "fractional HP survives the column type");
            assert!(
                p.restore,
                "the 'was out at logout' flag round-trips as a string column"
            );
            assert_eq!(c.summons.len(), 1, "the servitor row came back");
            assert_eq!(c.summons[0].summon_skill_id, 1111);
            assert_eq!(
                c.summons[0].remaining_secs, 900,
                "its lifetime is not reset by a relog"
            );
            assert_eq!(c.summons[0].buffs.len(), 1, "and its own buffs came back");
            assert_eq!(c.summons[0].buffs[0].skill_id, 1144);
            assert_eq!(
                c.summons[0].buffs[0].remaining_time_secs, 480,
                "with their remaining time"
            );
            assert_eq!(c.items.len(), 1, "the collar itself is untouched");
            c.clone()
        }
        _ => panic!("expected CharactersLoaded"),
    };

    // The second save must change the row and not add another. This runs on every save, so
    // the table would grow forever.
    let mut save = save_from(&reloaded);
    save.pets[0].fed = 30;
    save.pets[0].level = 6;
    save.pets[0].restore = false;
    cmd_tx
        .send(DbCommand::StorePlayer {
            save: Box::new(save),
        })
        .unwrap();
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            assert_eq!(
                chars[0].pets.len(),
                1,
                "re-saving updates in place, no duplicate row"
            );
            assert_eq!(chars[0].pets[0].fed, 30);
            assert_eq!(chars[0].pets[0].level, 6);
            assert!(!chars[0].pets[0].restore, "and it can be cleared again");
        }
        _ => panic!("expected CharactersLoaded"),
    }

    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();
    test_db.remove().await;
}

/// The current CP is stored in `characters.curCp`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn current_cp_persists() {
    let test_db = commons::db::testing::TestDb::new("cp").await;
    let url = test_db.url.clone();

    migrate(&url).await;

    let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    let handle = db::spawn(
        url.clone(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        cmd_rx,
        db::EventTx(event_tx),
    );

    cmd_tx
        .send(DbCommand::CreateCharacter {
            client_id: 1,
            data: new_char("Cepe"),
        })
        .unwrap();
    // The new character list comes before `CharCreateOk`.
    let loaded = match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            assert_eq!(chars[0].cur_cp, 0.0, "new character starts at 0 CP");
            chars[0].clone()
        }
        _ => panic!("expected CharactersLoaded"),
    };
    assert!(matches!(
        recv(&event_rx),
        DbEvent::CharacterCreated {
            result: CreateResult::Ok,
            ..
        }
    ));

    // Log out with a partly-drained CP bar.
    let mut save = save_from(&loaded);
    save.base.max_cp = 210;
    save.base.cur_cp = 137.5;
    cmd_tx
        .send(DbCommand::StorePlayer {
            save: Box::new(save),
        })
        .unwrap();

    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            assert_eq!(chars[0].cur_cp, 137.5, "flushed CP survives the reload");
        }
        _ => panic!("expected CharactersLoaded"),
    }

    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();
    test_db.remove().await;
}

/// A player who logs out while dead can still be resurrected after the next login and get
/// back a share of the lost XP (`characters.expBeforeDeath`).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn restorable_exp_survives_a_relog() {
    let test_db = commons::db::testing::TestDb::new("rexp").await;
    let url = test_db.url.clone();

    migrate(&url).await;

    let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    let handle = db::spawn(
        url.clone(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        cmd_rx,
        db::EventTx(event_tx),
    );

    cmd_tx
        .send(DbCommand::CreateCharacter {
            client_id: 1,
            data: new_char("Cepe"),
        })
        .unwrap();
    // The new character list comes before `CharCreateOk`.
    let loaded = match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            assert_eq!(
                chars[0].lost_exp_on_death, 0,
                "a fresh character has nothing to restore"
            );
            chars[0].clone()
        }
        _ => panic!("expected CharactersLoaded"),
    };
    assert!(matches!(
        recv(&event_rx),
        DbEvent::CharacterCreated {
            result: CreateResult::Ok,
            ..
        }
    ));

    // The column holds the XP from before the death.
    let mut save = save_from(&loaded);
    save.base.exp = 1_000_000;
    save.base.exp_before_death = 1_240_000;
    cmd_tx
        .send(DbCommand::StorePlayer {
            save: Box::new(save),
        })
        .unwrap();

    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            assert_eq!(
                chars[0].lost_exp_on_death, 240_000,
                "the resurrection still has 240k of lost exp to hand back"
            );
        }
        _ => panic!("expected CharactersLoaded"),
    }

    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();
    test_db.remove().await;
}

/// Starts the database thread and returns it with its first block of ids, which it sends
/// without being asked.
fn boot_db_thread(
    url: &str,
) -> (
    tokio::sync::mpsc::UnboundedSender<DbCommand>,
    std::sync::mpsc::Receiver<gameserver::events::GameEvent>,
    std::thread::JoinHandle<()>,
    i64,
) {
    let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    let handle = db::spawn(
        url.to_string(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        cmd_rx,
        db::EventTx(event_tx),
    );
    let start = loop {
        let gameserver::events::GameEvent::Db(event) = event_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("db event")
        else {
            unreachable!("the DB thread only sends DB events");
        };
        if let DbEvent::IdBlock { start, .. } = event {
            break start;
        }
    };
    (cmd_tx, event_rx, handle, start)
}

/// New object ids must be higher than every stored one, or they would clash with existing
/// characters and items.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ids_resume_above_the_stored_ones_after_a_restart() {
    let test_db = commons::db::testing::TestDb::new("nextid").await;
    let url = test_db.url.clone();
    migrate(&url).await;

    let (cmd_tx, event_rx, handle, _) = boot_db_thread(&url);
    let mut hero = new_char("Hero");
    hero.items = vec![db::NewItem {
        item_id: 57,
        count: 100,
        paperdoll_index: None,
    }];
    cmd_tx
        .send(DbCommand::CreateCharacter {
            client_id: 1,
            data: hero,
        })
        .unwrap();
    // The new character list comes before `CharCreateOk`.
    let char_id = match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => chars[0].object_id,
        _ => panic!("expected CharactersLoaded"),
    };
    assert!(matches!(
        recv(&event_rx),
        DbEvent::CharacterCreated {
            result: CreateResult::Ok,
            ..
        }
    ));
    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();

    let (cmd_tx, _event_rx, handle, start) = boot_db_thread(&url);
    assert!(
        start > i64::from(char_id) + 1,
        "ids restart at {start}, but character {char_id} and its item already hold ids"
    );
    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();
    test_db.remove().await;
}

/// Only the first character of an account is a newbie.
#[tokio::test]
async fn only_the_first_character_of_an_account_is_a_newbie() {
    let test_db = commons::db::testing::TestDb::new("newbie").await;
    let url = test_db.url.clone();
    migrate(&url).await;
    let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    let handle = db::spawn(
        url.clone(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        cmd_rx,
        db::EventTx(event_tx),
    );
    for name in ["First", "Second"] {
        cmd_tx
            .send(DbCommand::CreateCharacter {
                client_id: 1,
                data: new_char(name),
            })
            .unwrap();
        assert!(matches!(recv(&event_rx), DbEvent::CharactersLoaded { .. }));
        match recv(&event_rx) {
            DbEvent::CharacterCreated { result, .. } => assert_eq!(result, CreateResult::Ok),
            _ => panic!("expected CharacterCreated"),
        }
    }
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            let flag = |n: &str| chars.iter().find(|c| c.name == n).unwrap().newbie;
            assert!(flag("First"), "first character of the account");
            assert!(!flag("Second"), "a second character is not a newbie");
        }
        _ => panic!("expected CharactersLoaded"),
    }
    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();
}

/// The tutorial starts when the character is created.
#[tokio::test]
async fn quests_started_at_creation_load_back_started() {
    let test_db = commons::db::testing::TestDb::new("created_quests").await;
    let url = test_db.url.clone();
    migrate(&url).await;
    let (cmd_tx, cmd_rx) = tokio::sync::mpsc::unbounded_channel();
    let (event_tx, event_rx) = std::sync::mpsc::channel();
    let handle = db::spawn(
        url.clone(),
        1,
        7,
        false,
        db::GroundItemBootConfig {
            save_dropped_item: false,
            clear_dropped_item_table: false,
            empty_dropped_item_table_after_load: false,
        },
        cmd_rx,
        db::EventTx(event_tx),
    );
    let mut data = new_char("Newbie");
    data.started_quests = vec!["Q00255_Tutorial"];
    cmd_tx
        .send(DbCommand::CreateCharacter { client_id: 1, data })
        .unwrap();
    assert!(matches!(recv(&event_rx), DbEvent::CharactersLoaded { .. }));
    match recv(&event_rx) {
        DbEvent::CharacterCreated { result, .. } => assert_eq!(result, CreateResult::Ok),
        _ => panic!("expected CharacterCreated"),
    }
    cmd_tx
        .send(DbCommand::LoadCharacters {
            client_id: 1,
            account: "acc".into(),
        })
        .unwrap();
    match recv(&event_rx) {
        DbEvent::CharactersLoaded { chars, .. } => {
            let qs = &chars[0].quests["Q00255_Tutorial"];
            assert_eq!(qs.state, gameserver::model::quest::state::STARTED);
            assert!(qs.vars.is_empty(), "only the state row");
        }
        _ => panic!("expected CharactersLoaded"),
    }
    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn castle_tax_and_functions_survive_a_restart() {
    let test_db = commons::db::testing::TestDb::new("castlefuncs").await;
    let url = test_db.url.clone();
    migrate(&url).await;
    let function = |level| gameserver::model::castle::CastleFunc {
        level,
        lease: 12_000,
        rate_ms: 604_800_000,
        end_time: 1_800_000_000_000,
    };
    let save = |func_type, level| DbCommand::SaveCastleFunction {
        castle_id: 1,
        func_type,
        function: function(level),
    };

    let (cmd_tx, _event_rx, handle, _) = boot_db_thread(&url);
    for command in [
        save(2, 300),
        save(2, 400),
        save(3, 40),
        DbCommand::RemoveCastleFunction {
            castle_id: 1,
            func_type: 3,
        },
        DbCommand::UpdateCastleTaxPercent {
            castle_id: 1,
            tax_percent: 7,
        },
        DbCommand::Shutdown,
    ] {
        cmd_tx.send(command).unwrap();
    }
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();

    let (cmd_tx, event_rx, handle, _) = boot_db_thread(&url);
    let (mut tax, mut functions) = (None, None);
    while tax.is_none() || functions.is_none() {
        let gameserver::events::GameEvent::Db(event) = event_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("the boot events")
        else {
            unreachable!("the DB thread only sends DB events");
        };
        match event {
            DbEvent::CastlesLoaded { castles } => {
                tax = castles.iter().find(|c| c.id == 1).map(|c| c.tax_percent);
            }
            DbEvent::CastleFunctionsLoaded { functions: rows } => functions = Some(rows),
            _ => {}
        }
    }
    assert_eq!(tax, Some(7));
    let functions = functions.unwrap();
    assert_eq!(functions.len(), 1, "the removed one is gone");
    let (castle_id, func_type, loaded) = functions[0];
    assert_eq!((castle_id, func_type, loaded.level), (1, 2, 400));
    assert_eq!(loaded.end_time, 1_800_000_000_000);

    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();
    test_db.remove().await;
}

/// The periodic save must not bring back the row of a deleted character, or it would count
/// as a member of its side again after a restart.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_seven_signs_save_never_recreates_a_deleted_row() {
    use models::entity::seven_signs;
    use models::sea_orm::EntityTrait;
    let test_db = commons::db::testing::TestDb::new("ssqsave").await;
    let url = test_db.url.clone();
    migrate(&url).await;

    let row = |char_id: i32, contribution_score: i64| seven_signs::Model {
        char_id,
        cabal: "dawn".into(),
        seal: 1,
        dawn_red_stones: 0,
        dawn_green_stones: 0,
        dawn_blue_stones: 0,
        dusk_red_stones: 0,
        dusk_green_stones: 0,
        dusk_blue_stones: 0,
        contribution_score,
        free_dawn_cycle: 0,
    };
    let (cmd_tx, _event_rx, handle, _) = boot_db_thread(&url);
    cmd_tx
        .send(DbCommand::InsertSevenSignsPlayer { player: row(1, 0) })
        .unwrap();
    // Character 2 signed up once, but its row was deleted with it.
    cmd_tx
        .send(DbCommand::SaveSevenSignsPlayers {
            players: vec![row(1, 50), row(2, 70)],
        })
        .unwrap();
    cmd_tx.send(DbCommand::Shutdown).unwrap();
    tokio::task::spawn_blocking(move || handle.join())
        .await
        .unwrap()
        .unwrap();

    let db = commons::db::connect(&url, 1).await.unwrap();
    let rows = seven_signs::Entity::find().all(&db).await.unwrap();
    db.close().await.unwrap();
    assert_eq!(
        rows,
        vec![row(1, 50)],
        "the live row is updated, no row for 2"
    );
    test_db.remove().await;
}
