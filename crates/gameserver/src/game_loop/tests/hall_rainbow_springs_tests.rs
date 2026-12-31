//! Rainbow Springs Château: registration with War Decrees, the selection of
//! the clans, the arena game (letters, words, Hot Spring items, gourds), and
//! the `//chsiege_*` admin commands.

use super::*;
use std::collections::HashMap;

use crate::db::DbCommand;
use crate::game_loop::hall_siege::{self, rainbow_springs as rs};
use crate::game_loop::npc::spawn_npc_at;
use crate::game_loop::quests;
use crate::model::clan::Clan;
use crate::model::components::stats::Vitals;
use crate::model::hall_siege::{
    DEVASTATED_CASTLE, HallSiegeStatus, HallSiegeStep, RAINBOW_SPRINGS,
};
use crate::network::server_packets::sm_ids;
use crate::scheduler::{RainbowSpringsEvent, ScheduledTask};
use models::entity::siegable_clanhall;

const OWNER_LEADER: i32 = 100;
const OWNER_CLAN: i32 = 10;
const RED_LEADER: i32 = 200;
const RED_CLAN: i32 = 20;
const RED_MEMBERS: [i32; 4] = [201, 202, 203, 204];
const BLUE_LEADER: i32 = 300;
const BLUE_CLAN: i32 = 30;
const GREEN_LEADER: i32 = 400;
const GREEN_CLAN: i32 = 40;
const GRAY_LEADER: i32 = 500;
const GRAY_CLAN: i32 = 50;
const GM: i32 = 900;

const WAR_DECREES: i32 = 8034;
const NECTAR: i32 = 8030;
const LETTER_I: i32 = 8043;
const LETTER_N: i32 = 8047;
const LETTER_O: i32 = 8048;
const LETTER_R: i32 = 8050;
const LETTER_T: i32 = 8052;

const MESSENGER_AT: (i32, i32, i32) = (143944, -119196, -2133);
const CARETAKER_AT: (i32, i32, i32) = (152924, -126604, -2304);
const FIRST_YETI_AT: (i32, i32, i32) = (151562, -127080, -2214);
const SECOND_YETI_AT: (i32, i32, i32) = (153129, -125337, -2221);

fn hall_row(id: i32, owner: i32, next_siege: i64) -> siegable_clanhall::Model {
    siegable_clanhall::Model {
        clan_hall_id: id,
        name: None,
        owner_id: Some(owner),
        desc: None,
        location: None,
        next_siege: Some(next_siege),
        siege_length: Some(3_600_000),
        schedule_config: Some("14;0;0;12;00".into()),
    }
}

/// A level-5 clan of five.
fn clan(id: i32, leader: i32) -> Clan {
    let mut members = vec![clan_leader(leader)];
    members.extend((1..5).map(|i| clan_member_p(leader + i)));
    Clan {
        members,
        level: 5,
        ..test_clan(id, leader)
    }
}

struct Springs {
    world: World,
    db: db::CmdRx,
    rxs: HashMap<i32, UnboundedReceiver<bytes::Bytes>>,
    messenger: i32,
    caretaker: i32,
}

impl Springs {
    /// Rainbow Springs a week before its game, owned by `owner` (0 for
    /// none), its messenger and coordinator standing, and every clan's
    /// leader at the messenger.
    fn new(owner: i32) -> Self {
        let (mut world, db, _link) = quest_test_world();
        world.data.npc_data = dist::npcs_owned();
        world.data.item_data = dist::items_owned();
        world.data.zone_data = crate::data::zone_data::ZoneData::load_from(crate::data::DIST_GAME);
        world.data.map_region = crate::data::MapRegionData::load_from(crate::data::DIST_GAME);
        world.data.admin = crate::data::AdminData::load_from(crate::data::DIST_GAME);
        world.clan_halls = crate::data::clan_hall_data::load_clan_halls(crate::data::DIST_GAME);
        for (id, leader) in [
            (OWNER_CLAN, OWNER_LEADER),
            (RED_CLAN, RED_LEADER),
            (BLUE_CLAN, BLUE_LEADER),
            (GREEN_CLAN, GREEN_LEADER),
            (GRAY_CLAN, GRAY_LEADER),
        ] {
            world.clans.insert(id, clan(id, leader));
        }
        let week = commons::util::now_millis() + 7 * 86_400_000;
        hall_siege::apply_loaded(
            &mut world,
            vec![
                hall_row(RAINBOW_SPRINGS, owner, week),
                hall_row(DEVASTATED_CASTLE, 0, week),
            ],
            Vec::new(),
            Vec::new(),
        );
        rs::apply_loaded(&mut world, Vec::new());
        let (mx, my, mz) = MESSENGER_AT;
        let messenger = spawn_npc_at(&mut world, rs::MESSENGER, mx, my, mz, 0).unwrap();
        let (cx, cy, cz) = CARETAKER_AT;
        let caretaker = spawn_npc_at(&mut world, rs::CARETAKER, cx, cy, cz, 0).unwrap();
        let mut springs = Springs {
            world,
            db,
            rxs: HashMap::new(),
            messenger,
            caretaker,
        };
        for (oid, clan_id) in [
            (OWNER_LEADER, OWNER_CLAN),
            (RED_LEADER, RED_CLAN),
            (BLUE_LEADER, BLUE_CLAN),
            (GREEN_LEADER, GREEN_CLAN),
            (GRAY_LEADER, GRAY_CLAN),
        ] {
            springs.spawn(oid, clan_id, true, MESSENGER_AT);
        }
        for oid in RED_MEMBERS {
            springs.spawn(oid, RED_CLAN, false, MESSENGER_AT);
        }
        drain_db(&mut springs.db);
        springs
    }

    fn spawn(&mut self, oid: i32, clan_id: i32, leader: bool, (x, y, z): (i32, i32, i32)) {
        let rx = ingame_player(&mut self.world, oid as u32, oid, x, y, z);
        if let Some(p) = self.world.objects.get_component_mut::<Player>(&oid) {
            p.clan_id = clan_id;
            p.clan_leader = leader;
        }
        self.rxs.insert(oid, rx);
    }

    fn out(&mut self, oid: i32) -> Vec<Vec<u8>> {
        drain(self.rxs.get_mut(&oid).unwrap())
    }

    fn move_to(&mut self, oid: i32, (x, y, z): (i32, i32, i32)) {
        set_position(&mut self.world, oid, (x, y, z));
    }

    /// The page the script answers `event` with, asked of `npc`.
    fn ask(&mut self, player: i32, npc: i32, event: &str) -> String {
        self.out(player);
        let link = format!("npc_{npc}_Script RainbowSpringsChateau {event}");
        bypass_from_open_page(&mut self.world, player as u32, &link);
        served_html(self.rxs.get_mut(&player).unwrap()).unwrap_or_default()
    }

    fn first_talk(&mut self, player: i32, npc: i32) -> String {
        self.out(player);
        let npc_id = crate::game_loop::npc::npc_id_of(&self.world, npc).unwrap();
        quests::notify_first_talk(&mut self.world, player as u32, player, npc, npc_id);
        served_html(self.rxs.get_mut(&player).unwrap()).unwrap_or_default()
    }

    fn rainbow(&self) -> &crate::model::hall_siege::RainbowSprings {
        &self.world.hall_sieges[&RAINBOW_SPRINGS].rainbow
    }

    fn status(&self) -> HallSiegeStatus {
        self.world.hall_sieges[&RAINBOW_SPRINGS].status
    }

    fn count(&self, oid: i32, item_id: i32) -> i64 {
        inventory::count_of(&self.world, oid, item_id)
    }

    /// Registers `clan_id`'s leader with `decrees` War Decrees.
    fn register(&mut self, leader: i32, decrees: i64) {
        give_item(&mut self.world, leader, leader * 10, WAR_DECREES, decrees);
        let messenger = self.messenger;
        self.ask(leader, messenger, "Register");
    }

    fn pending_step(&self) -> Option<HallSiegeStep> {
        let generation = self.world.hall_sieges[&RAINBOW_SPRINGS].timer_generation;
        self.world
            .scheduler
            .pending_tasks_for_test()
            .into_iter()
            .find_map(|task| match task {
                ScheduledTask::HallSiege {
                    hall_id: RAINBOW_SPRINGS,
                    step,
                    generation: g,
                } if g == generation => Some(step),
                _ => None,
            })
    }

    /// Registration closes, and the game starts when its timer fires;
    /// returns the timer's generation.
    fn start_game(&mut self) -> u64 {
        hall_siege::prepare_owner(&mut self.world, RAINBOW_SPRINGS);
        assert_eq!(self.pending_step(), Some(HallSiegeStep::Start));
        let generation = self.world.hall_sieges[&RAINBOW_SPRINGS].timer_generation;
        hall_siege::handle_timer(
            &mut self.world,
            RAINBOW_SPRINGS,
            HallSiegeStep::Start,
            generation,
        );
        generation
    }

    fn run_start(&mut self) {
        let step = run_next_hall_step(&mut self.world, RAINBOW_SPRINGS).0;
        assert_eq!(step, HallSiegeStep::Start);
    }

    fn event(&mut self, event: RainbowSpringsEvent) {
        let generation = self.rainbow().game_generation;
        rs::handle_event(&mut self.world, event, generation);
    }

    fn use_item(&mut self, player: i32, arena: usize, skill_id: i32) {
        let yeti = self.yeti(arena);
        quests::notify_skill_see(
            &mut self.world,
            player,
            yeti,
            rs::YETIS[arena],
            skill_id,
            true,
        );
    }

    fn gourd_hp(&self, arena: usize) -> f64 {
        hp_of(&self.world, self.gourd(arena))
    }

    fn set_gourd_hp(&mut self, arena: usize, hp: f64) {
        let gourd = self.gourd(arena);
        let vitals = self.world.objects.get_component_mut::<Vitals>(&gourd);
        vitals.unwrap().cur_hp = hp;
    }

    fn move_to_npc(&mut self, npc: i32, (x, y, z): (i32, i32, i32)) {
        let place = self
            .world
            .objects
            .get_component_mut::<Position>(&npc)
            .unwrap();
        (place.x, place.y, place.z) = (x, y, z);
    }

    fn gourd(&self, arena: usize) -> i32 {
        self.rainbow().gourds[arena].expect("the arena's gourd")
    }

    fn yeti(&self, arena: usize) -> i32 {
        self.rainbow().yetis[arena].expect("the arena's yeti")
    }

    fn admin(&mut self, command: &str) -> Vec<Vec<u8>> {
        self.out(GM);
        crate::game_loop::admin::use_admin_command(&mut self.world, GM as u32, command, false);
        self.out(GM)
    }
}

fn position(world: &World, oid: i32) -> (i32, i32) {
    let p = world.objects.get_component::<Position>(&oid).unwrap();
    (p.x, p.y)
}

/// A leader hands in all their decrees once. Whoever cancels gets half of them back
/// and is off the list for good.
#[test]
fn war_decrees_register_a_clan_once_and_half_come_back() {
    let mut s = Springs::new(0);
    s.register(RED_LEADER, 7);
    assert_eq!(s.count(RED_LEADER, WAR_DECREES), 0, "every decree is taken");
    assert_eq!(s.rainbow().war_decrees.get(&RED_CLAN), Some(&7));
    assert!(drain_db(&mut s.db).iter().any(|c| matches!(
        c,
        DbCommand::SaveRainbowSpringsAttacker {
            clan_id: RED_CLAN,
            war_decrees: 7
        }
    )));
    let messenger = s.messenger;
    let mut answers = |player, event, text: &str| {
        let page = s.ask(player, messenger, event);
        assert!(page.contains(text), "{event}: {page}");
    };
    answers(RED_LEADER, "Register", "already registered");
    answers(RED_MEMBERS[0], "Register", "Clan Leader has to come");
    answers(BLUE_LEADER, "Register", "Clan Hall War Decrees, and you");

    answers(RED_LEADER, "Cancel", "here is your application");
    answers(RED_LEADER, "Cancel", "can't find your name");
    answers(RED_LEADER, "Unregister", "can't find your name");
    assert_eq!(s.count(RED_LEADER, WAR_DECREES), 3);
    assert!(!rs::has_decrees(&s.world, RED_CLAN));
    assert!(!s.world.hall_sieges[&RAINBOW_SPRINGS].is_attacker(RED_CLAN));
    assert!(drain_db(&mut s.db).iter().any(|c| matches!(
        c,
        DbCommand::RemoveRainbowSpringsAttacker { clan_id: RED_CLAN }
    )));
}

/// A clan of four and a clan that owns a hall are turned away.
#[test]
fn a_small_clan_or_a_hall_owner_cannot_register() {
    let mut s = Springs::new(OWNER_CLAN);
    s.world.clans.get_mut(&BLUE_CLAN).unwrap().members.pop();
    s.register(BLUE_LEADER, 5);
    assert_eq!(s.count(BLUE_LEADER, WAR_DECREES), 5);
    let messenger = s.messenger;
    assert!(
        s.ask(BLUE_LEADER, messenger, "Register")
            .contains("more than five members")
    );
    s.register(OWNER_LEADER, 5);
    assert_eq!(s.count(OWNER_LEADER, WAR_DECREES), 5);
    assert!(
        s.ask(OWNER_LEADER, messenger, "Register")
            .contains("already own a Clan Hall")
    );
    let page = s.first_talk(RED_LEADER, messenger);
    assert!(page.contains("Clan10"), "the owner's name: {page}");
}

/// Registration closes: the owner and the three clans with the most decrees
/// play; a clan being dissolved loses its decrees, and the others are told.
#[test]
fn registration_closes_with_the_owner_and_the_most_decrees() {
    let mut s = Springs::new(OWNER_CLAN);
    const WHITE_LEADER: i32 = 600;
    const WHITE_CLAN: i32 = 60;
    s.world
        .clans
        .insert(WHITE_CLAN, clan(WHITE_CLAN, WHITE_LEADER));
    s.spawn(WHITE_LEADER, WHITE_CLAN, true, MESSENGER_AT);
    s.register(WHITE_LEADER, 2);
    s.register(RED_LEADER, 7);
    s.register(BLUE_LEADER, 3);
    s.register(GREEN_LEADER, 9);
    s.register(GRAY_LEADER, 12);
    s.world
        .clans
        .get_mut(&GRAY_CLAN)
        .unwrap()
        .dissolving_expiry_time = commons::util::now_millis() + 86_400_000;
    drain_db(&mut s.db);
    s.out(RED_LEADER);
    s.out(WHITE_LEADER);

    hall_siege::prepare_owner(&mut s.world, RAINBOW_SPRINGS);
    assert!(has_sm(
        &s.out(WHITE_LEADER),
        sm_ids::YOU_HAVE_FAILED_IN_YOUR_ATTEMPT_TO_REGISTER_FOR_THE_CLAN_HALL_WAR_PLEASE_TRY_AGAIN
    ));
    assert!(!s.world.hall_sieges[&RAINBOW_SPRINGS].is_attacker(WHITE_CLAN));
    assert_eq!(
        s.rainbow().accepted,
        vec![OWNER_CLAN, GREEN_CLAN, RED_CLAN, BLUE_CLAN]
    );
    assert!(!rs::has_decrees(&s.world, GRAY_CLAN));
    assert_eq!(s.status(), HallSiegeStatus::WaitingBattle);
    assert_eq!(s.pending_step(), Some(HallSiegeStep::Start));
    assert_eq!(hall_siege::owner_of(&s.world, RAINBOW_SPRINGS), OWNER_CLAN);
    assert!(drain_db(&mut s.db).iter().any(|c| matches!(
        c,
        DbCommand::SaveRainbowSpringsAttacker {
            clan_id: OWNER_CLAN,
            war_decrees: 0
        }
    )));
    let out = s.out(RED_LEADER);
    assert!(has_sm(
        &out,
        sm_ids::YOU_HAVE_BEEN_REGISTERED_FOR_A_CLAN_HALL_WAR_PLEASE_MOVE_TO_THE_LEFT_SIDE_OF_THE_CLAN_HALL_S_ARENA_AND_GET_READY
    ));
    let messenger = s.messenger;
    assert!(
        s.ask(BLUE_LEADER, messenger, "Register")
            .contains("Registration for the Clan Hall war game is finished")
    );
}

/// With a single clan the game is cancelled. The clan keeps its decrees for the
/// next game, which is held without a restart.
#[test]
fn a_game_with_one_clan_is_cancelled_and_the_next_one_planned() {
    let mut s = Springs::new(0);
    s.register(RED_LEADER, 7);
    drain_db(&mut s.db);
    s.out(BLUE_LEADER);
    s.start_game();
    assert!(has_sm(
        &s.out(BLUE_LEADER),
        sm_ids::THE_SIEGE_OF_S1_HAS_BEEN_CANCELED_DUE_TO_LACK_OF_INTEREST
    ));
    assert!(s.rainbow().accepted.is_empty());
    assert_eq!(s.status(), HallSiegeStatus::Registering);
    assert!(
        !drain_db(&mut s.db)
            .iter()
            .any(|c| matches!(c, DbCommand::ClearRainbowSpringsAttackers)),
        "the saved decrees stay"
    );
    assert_eq!(npc_count(&mut s.world, rs::GOURDS[0]), 0);

    s.register(BLUE_LEADER, 3);
    let (step, _) = run_next_hall_step(&mut s.world, RAINBOW_SPRINGS);
    assert_eq!(step, HallSiegeStep::PrepareOwner);
    run_next_hall_step(&mut s.world, RAINBOW_SPRINGS);
    assert_eq!(s.rainbow().accepted, vec![RED_CLAN, BLUE_CLAN]);
    assert_eq!(s.pending_step(), Some(HallSiegeStep::FinishGame));
}

/// All four arenas are set up, even for two clans.
#[test]
fn the_game_sets_up_gourds_yetis_and_chests() {
    let mut s = Springs::new(0);
    s.register(RED_LEADER, 7);
    s.register(BLUE_LEADER, 3);
    s.start_game();
    assert_eq!(s.rainbow().accepted, vec![RED_CLAN, BLUE_CLAN]);
    for npc_id in rs::GOURDS.into_iter().chain(rs::YETIS) {
        assert_eq!(npc_count(&mut s.world, npc_id), 1, "{npc_id}");
    }
    let fourth_yeti = s.yeti(3);
    assert_eq!(position(&s.world, fourth_yeti), (155657, -125752));
    assert_eq!(s.pending_step(), Some(HallSiegeStep::FinishGame));
    assert_eq!(s.status(), HallSiegeStatus::Running);
    let gourd = s.gourd(0);
    assert!(
        s.world
            .objects
            .has_component::<crate::model::components::combat::Immobilized>(&gourd)
    );

    s.event(RainbowSpringsEvent::RefillChests);
    s.event(RainbowSpringsEvent::RefillChests);
    assert_eq!(npc_count(&mut s.world, rs::TREASURE_BOX), 40);
    assert_eq!(npc_count(&mut s.world, rs::PHYSICAL_MIMIC), 4);
    assert_eq!(npc_count(&mut s.world, rs::MAGICAL_MIMIC), 4);
    let page = s.first_talk(RED_LEADER, s.caretaker);
    assert!(page.contains("The arena is closed"), "{page}");
}

/// The coordinator sends a party of five clan members led by the clan leader
/// into the clan's arena, without their buffs and servitors.
#[test]
fn the_coordinator_sends_a_full_clan_party_into_its_arena() {
    let mut s = Springs::new(0);
    s.register(RED_LEADER, 7);
    s.register(BLUE_LEADER, 9);
    hall_siege::prepare_owner(&mut s.world, RAINBOW_SPRINGS);
    let page = s.first_talk(RED_LEADER, s.caretaker);
    assert!(page.contains("Enter the arena"), "{page}");
    for oid in [
        RED_LEADER,
        RED_MEMBERS[0],
        RED_MEMBERS[1],
        RED_MEMBERS[2],
        RED_MEMBERS[3],
    ] {
        s.move_to(oid, CARETAKER_AT);
    }
    s.move_to(BLUE_LEADER, CARETAKER_AT);
    let caretaker = s.caretaker;
    assert!(
        s.ask(RED_LEADER, caretaker, "GoToArena")
            .contains("more members")
    );
    let party = make_party(
        &mut s.world,
        &[RED_LEADER, RED_MEMBERS[0], RED_MEMBERS[1], BLUE_LEADER],
        LootRule::FindersKeepers,
    );
    assert!(
        s.ask(RED_LEADER, caretaker, "GoToArena")
            .contains("non-clan member")
    );
    s.world.parties.get_mut(&party).unwrap().members = vec![
        RED_LEADER,
        RED_MEMBERS[0],
        RED_MEMBERS[1],
        RED_MEMBERS[2],
        RED_MEMBERS[3],
    ];
    s.world.objects.remove_component::<PartyRef>(&BLUE_LEADER);
    for oid in [RED_MEMBERS[2], RED_MEMBERS[3]] {
        s.world.objects.add_components(&oid, PartyRef(party));
    }
    assert!(
        s.ask(RED_MEMBERS[0], caretaker, "GoToArena")
            .contains("Clan Leader must be the one")
    );
    s.ask(RED_LEADER, caretaker, "GoToArena");
    let (x, y) = position(&s.world, RED_MEMBERS[3]);
    assert!(
        (x - 153141).abs() < 500 && (y + 125335).abs() < 500,
        "the second arena: {x},{y}"
    );

    // Two minutes after the game, the arena empties.
    s.run_start();
    hall_siege::end_siege(&mut s.world, RAINBOW_SPRINGS);
    assert_eq!(position(&s.world, RED_MEMBERS[3]), (x, y));
    rs::send_players_home(&mut s.world);
    let (x, _) = position(&s.world, RED_MEMBERS[3]);
    assert!((x - 153141).abs() > 500, "back to town");
}

/// All yetis call the same word; its letters earn a Hot Spring item.
#[test]
fn a_spelled_word_earns_a_hot_spring_item() {
    let mut s = Springs::new(0);
    s.register(BLUE_LEADER, 9);
    s.register(RED_LEADER, 7);
    s.start_game();
    s.move_to(RED_LEADER, SECOND_YETI_AT);
    s.move_to(BLUE_LEADER, FIRST_YETI_AT);
    let yeti = s.yeti(1);
    assert!(
        s.first_talk(RED_LEADER, yeti)
            .contains("I brought the word")
    );
    assert!(s.ask(RED_LEADER, yeti, "seeItem").contains("Undecided"));
    s.ask(RED_LEADER, yeti, "getItem");
    assert_eq!(
        s.count(RED_LEADER, NECTAR),
        0,
        "nothing before the first word"
    );

    s.out(RED_LEADER);
    s.out(BLUE_LEADER);
    s.world.force_roll(5);
    s.event(RainbowSpringsEvent::CallWord);
    for player in [RED_LEADER, BLUE_LEADER] {
        assert!(
            find_ex_opcode(
                s.rxs.get_mut(&player).unwrap(),
                server_packets::opcodes::EX_SHOW_SCREEN_MESSAGE
            )
            .is_some(),
            "every arena sees the word"
        );
    }
    assert!(s.ask(RED_LEADER, yeti, "seeItem").contains("TRITON"));
    for (n, (item, count)) in [(LETTER_T, 2), (LETTER_R, 1), (LETTER_I, 1), (LETTER_N, 1)]
        .into_iter()
        .enumerate()
    {
        give_item(&mut s.world, RED_LEADER, 7000 + n as i32, item, count);
    }
    assert!(
        s.ask(RED_LEADER, yeti, "getItem")
            .contains("enough characters")
    );
    give_item(&mut s.world, RED_LEADER, 7010, LETTER_O, 1);
    s.world.force_roll(0);
    assert!(
        s.ask(RED_LEADER, yeti, "getItem")
            .contains("native to our Clan Hall")
    );
    assert_eq!(s.count(RED_LEADER, NECTAR), 1);
    for letter in [LETTER_T, LETTER_R, LETTER_I, LETTER_O, LETTER_N] {
        assert_eq!(s.count(RED_LEADER, letter), 0, "{letter}");
    }
}

/// Every word can be spelled with the letters that the treasure boxes drop.
#[test]
fn the_boxes_hold_the_letters_of_every_word() {
    for word in &rs::WORDS {
        for (letter, _) in word.letters {
            assert!(rs::CHEST_LETTERS.contains(letter), "{}", word.name);
        }
        let count: i64 = word.letters.iter().map(|(_, count)| count).sum();
        assert_eq!(count, word.name.len() as i64, "{}", word.name);
    }
}

/// The clan's own yeti takes the Nectar and hurts the clan's gourd. The clan that
/// breaks its gourd gets the hall, which its owner lost when the game began.
#[test]
fn breaking_the_own_gourd_wins_the_hall() {
    let mut s = Springs::new(OWNER_CLAN);
    s.register(RED_LEADER, 7);
    s.start_game();
    assert_eq!(hall_siege::owner_of(&s.world, RAINBOW_SPRINGS), 0);
    s.set_gourd_hp(1, 150_000.0);

    s.world.force_roll(95);
    s.use_item(RED_LEADER, 1, 2240);
    assert_eq!(s.gourd_hp(1), 150_000.0);
    assert_eq!(
        npc_count(&mut s.world, rs::ENRAGED_YETI),
        1,
        "an angry yeti"
    );

    s.world.force_roll(50);
    s.use_item(RED_LEADER, 0, 2240);
    assert_eq!(s.gourd_hp(1), 150_000.0, "not the clan's yeti");

    for _ in 0..2 {
        s.world.force_roll(50);
        s.use_item(RED_LEADER, 1, 2240);
    }
    assert_eq!(hall_siege::owner_of(&s.world, RAINBOW_SPRINGS), RED_CLAN);
    assert_eq!(s.world.clans[&RED_CLAN].reputation_score, 300);
    assert_eq!(s.world.clans[&OWNER_CLAN].reputation_score, -300);
    assert_eq!(s.status(), HallSiegeStatus::Registering);
    assert_eq!(s.pending_step(), Some(HallSiegeStep::PrepareOwner));
    for npc_id in rs::YETIS.into_iter().chain([rs::ENRAGED_YETI]) {
        assert_eq!(npc_count(&mut s.world, npc_id), 0, "{npc_id}");
    }
    assert!(
        s.world
            .scheduler
            .pending_tasks_for_test()
            .iter()
            .any(|t| matches!(t, ScheduledTask::RainbowSpringsArenaExit))
    );
}

/// The owner that breaks its gourd gets its hall back and loses no reputation.
#[test]
fn the_owner_can_win_its_hall_back() {
    let mut s = Springs::new(OWNER_CLAN);
    s.register(RED_LEADER, 7);
    s.start_game();
    s.set_gourd_hp(0, 1000.0);
    s.world.force_roll(0);
    s.use_item(OWNER_LEADER, 0, 2240);
    assert_eq!(hall_siege::owner_of(&s.world, RAINBOW_SPRINGS), OWNER_CLAN);
    assert_eq!(s.world.clans[&OWNER_CLAN].reputation_score, 0);
}

/// After 58 minutes without a broken gourd nobody has the hall, and every decree is
/// used up.
#[test]
fn the_game_ends_in_a_draw_and_the_owner_loses_the_hall() {
    let mut s = Springs::new(OWNER_CLAN);
    s.register(RED_LEADER, 7);
    s.start_game();
    s.out(BLUE_LEADER);
    drain_db(&mut s.db);
    let (step, waited_ms) = run_next_hall_step(&mut s.world, RAINBOW_SPRINGS);
    assert_eq!((step, waited_ms), (HallSiegeStep::FinishGame, 58 * 60_000));
    assert!(has_sm(
        &s.out(BLUE_LEADER),
        sm_ids::THE_SIEGE_OF_S1_HAS_ENDED_IN_A_DRAW
    ));
    assert_eq!(hall_siege::owner_of(&s.world, RAINBOW_SPRINGS), 0);
    assert_eq!(s.world.clans[&OWNER_CLAN].reputation_score, -300);
    assert_eq!(s.status(), HallSiegeStatus::Registering);
    assert!(!rs::has_decrees(&s.world, RED_CLAN));
    assert!(s.rainbow().accepted.is_empty());
    assert!(
        drain_db(&mut s.db)
            .iter()
            .any(|c| matches!(c, DbCommand::ClearRainbowSpringsAttackers))
    );
}

/// Mineral Water heals the three other gourds, and Water exchanges the HP of two.
#[test]
fn mineral_water_and_water_change_the_gourds() {
    let mut s = Springs::new(0);
    s.register(GREEN_LEADER, 9);
    s.register(RED_LEADER, 7);
    s.start_game();
    for (arena, hp) in [1000.0, 2000.0, 3000.0, 4000.0].into_iter().enumerate() {
        s.set_gourd_hp(arena, hp);
    }
    s.use_item(RED_LEADER, 1, 2241);
    let hp = |s: &Springs| [0, 1, 2, 3].map(|arena| s.gourd_hp(arena));
    assert_eq!(hp(&s), [41_000.0, 2000.0, 43_000.0, 44_000.0]);

    s.world.force_roll(1);
    s.use_item(RED_LEADER, 1, 2242);
    assert_eq!(hp(&s), [41_000.0, 43_000.0, 2000.0, 44_000.0]);
}

/// Sulfur slows down the players in the other arenas for a minute.
#[test]
fn sulfur_slows_down_the_other_arenas() {
    let mut s = Springs::new(0);
    s.world.data.skill_data = dist::skills_owned();
    s.register(BLUE_LEADER, 9);
    s.register(RED_LEADER, 7);
    s.start_game();
    s.move_to(BLUE_LEADER, FIRST_YETI_AT);
    s.use_item(RED_LEADER, 1, 2243);
    let is_slow = |s: &Springs, player: i32| {
        let buffs = s
            .world
            .objects
            .get_component::<crate::model::components::skills::Buffs>(&player);
        buffs.is_some_and(|b| b.0.iter().any(|buff| buff.skill_id == 4991))
    };
    assert!(is_slow(&s, BLUE_LEADER));
    assert!(!is_slow(&s, RED_LEADER));
    let pulses = s
        .world
        .scheduler
        .pending_tasks_for_test()
        .into_iter()
        .filter(|t| {
            matches!(
                t,
                ScheduledTask::RainbowSprings {
                    event: RainbowSpringsEvent::SulfurPulse {
                        pulses_left: 11,
                        ..
                    },
                    ..
                }
            )
        })
        .count();
    assert_eq!(pulses, 3, "one for each other arena");
}

/// The treasure boxes never fight. The magical mimic only casts its shock, and is gone after
/// it.
#[test]
fn a_magical_mimic_casts_its_shock_and_disappears() {
    let mut s = Springs::new(0);
    s.register(RED_LEADER, 7);
    s.register(BLUE_LEADER, 3);
    s.start_game();
    s.event(RainbowSpringsEvent::RefillChests);
    let chest = |s: &Springs, npc_id: i32| {
        let chests = &s.rainbow().chests;
        chests.iter().find(|c| c.npc_id == npc_id).unwrap().oid
    };
    let is_passive = |s: &Springs, oid: i32| {
        let npc = s
            .world
            .objects
            .get_component::<crate::model::npc::Npc>(&oid);
        npc.unwrap().core_ai_disabled
    };
    let mimic = chest(&s, rs::MAGICAL_MIMIC);
    assert!(is_passive(&s, mimic));
    assert!(is_passive(&s, chest(&s, rs::TREASURE_BOX)));
    assert!(!is_passive(&s, chest(&s, rs::PHYSICAL_MIMIC)));

    quests::notify_spell_finished(&mut s.world, mimic, rs::MAGICAL_MIMIC, 4992, 0);
    assert!(s.rainbow().chests.iter().all(|c| c.oid != mimic));
    assert!(crate::game_loop::npc::npc_id_of(&s.world, mimic).is_none());
}

/// A box drops one or two letters, whoever broke it. After the game the sweepers
/// pick up what lies around.
#[test]
fn treasure_boxes_drop_letters_and_the_sweepers_clean_up() {
    let mut s = Springs::new(0);
    s.register(RED_LEADER, 7);
    s.register(BLUE_LEADER, 3);
    s.start_game();
    s.event(RainbowSpringsEvent::RefillChests);
    let boxes: Vec<i32> = s
        .rainbow()
        .chests
        .iter()
        .filter(|c| c.npc_id == rs::TREASURE_BOX && c.arena == 0)
        .map(|c| c.oid)
        .collect();
    let letters = |s: &Springs| s.world.ground_item_regions.values().flatten().count();
    s.move_to_npc(boxes[0], FIRST_YETI_AT);
    s.move_to_npc(boxes[1], FIRST_YETI_AT);
    s.world.force_rolls([1, 3, 19]);
    quests::notify_kill(&mut s.world, RED_LEADER, boxes[0], rs::TREASURE_BOX, false);
    assert_eq!(letters(&s), 2);
    s.world.force_rolls([0, 3]);
    quests::notify_kill(&mut s.world, GRAY_LEADER, boxes[1], rs::TREASURE_BOX, false);
    assert_eq!(letters(&s), 3);
    let listed = |s: &Springs, oid| s.rainbow().chests.iter().any(|c| c.oid == oid);
    assert!(
        !listed(&s, boxes[0]) && !listed(&s, boxes[1]),
        "both come back"
    );

    assert_eq!(npc_count(&mut s.world, rs::SWEEPER), 0);
    hall_siege::end_siege(&mut s.world, RAINBOW_SPRINGS);
    assert_eq!(npc_count(&mut s.world, rs::SWEEPER), 4);
    assert_eq!(letters(&s), 0);
    rs::sweep(&mut s.world, 0);
    assert_eq!(npc_count(&mut s.world, rs::SWEEPER), 0);
}

#[test]
fn chsiege_commands_drive_a_hall_siege() {
    let mut s = Springs::new(OWNER_CLAN);
    let rx = ingame_player_access(&mut s.world, GM as u32, GM, 100);
    s.rxs.insert(GM, rx);

    let out = s.admin("admin_chsiege_siegablehall 62");
    let page = out
        .iter()
        .find_map(|p| decode_npc_html(p))
        .expect("the hall page");
    assert!(page.contains("Clan10"), "{page}");
    assert!(page.contains("admin_chsiege_startSiege 62"));

    let year = commons::util::civil_from_millis(commons::util::now_millis()).0 + 1;
    let out = s.admin(&format!("admin_chsiege_setSiegeDate 62 10-13-{year};20:30"));
    assert!(sm_texts(&out).contains(&"Wrong day/month/year gave!".to_string()));
    s.admin(&format!("admin_chsiege_setSiegeDate 62 10-01-{year};20:30"));
    let expected = crate::game_loop::olympiad::days_from_civil(year, 1, 10) * 86_400_000
        + (20 * 60 + 30) * 60_000;
    let next = s.world.hall_sieges[&RAINBOW_SPRINGS].next_siege_ms;
    assert_eq!(next - next.rem_euclid(1000), expected);

    s.admin("admin_chsiege_addAttacker 34 Clan20");
    assert!(s.world.hall_sieges[&DEVASTATED_CASTLE].is_attacker(RED_CLAN));
    let out = s.admin("admin_chsiege_addAttacker 34 Clan20");
    assert!(sm_texts(&out).contains(&"The given clan is alredy participating!".to_string()));
    s.admin("admin_chsiege_removeAttacker 34 Clan20");
    assert!(!s.world.hall_sieges[&DEVASTATED_CASTLE].is_attacker(RED_CLAN));

    let out = s.admin("admin_chsiege_endsSiege 62");
    assert!(sm_texts(&out).contains(&"The requested clan hall is not in siege!".to_string()));
    s.admin("admin_chsiege_forwardSiege 62");
    assert_eq!(s.status(), HallSiegeStatus::WaitingBattle);
    assert_eq!(s.rainbow().accepted, vec![OWNER_CLAN]);

    let out = s.admin("admin_chsiege_startSiege 99");
    assert!(sm_texts(&out).contains(&"Could not find the clan hall.".to_string()));
}

fn sm_texts(out: &[Vec<u8>]) -> Vec<String> {
    out.iter().filter_map(|p| sysmsg_text(p)).collect()
}
