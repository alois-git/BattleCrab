//! `//siege` and `//clanhall`: the pages of castles and clan halls and their buttons.

use super::*;

use crate::data::clan_hall_data::load_clan_halls;
use crate::game_loop::combat::target;
use crate::game_loop::siege;
use crate::model::siege::{Siege, SiegeClanType};

const GLUDIO: i32 = 1;
const DION: i32 = 2;
const ONYX_HALL: i32 = 27;
const RAINBOW_SPRINGS: i32 = 62;

const GM: i32 = 6400;
const LEADER: i32 = 6401;
const CLAN: i32 = 640;
const OTHER_CLAN: i32 = 650;

const GLUDIO_GUARD: i32 = 35085;

struct Residences {
    world: World,
    gm: UnboundedReceiver<bytes::Bytes>,
    _leader: UnboundedReceiver<bytes::Bytes>,
    _db: db::CmdRx,
}

impl Residences {
    /// The game master has the leader of a clan as target.
    fn new() -> Self {
        let (mut world, _tx, _db, _link) = admin_world();
        world.data.root = crate::data::DIST_GAME.to_string();
        for (id, name) in [(GLUDIO, "Gludio"), (DION, "Dion")] {
            world.castles.push(castle_row(id, name));
            world.sieges.insert(id, Siege::new(id));
        }
        world.clan_halls = load_clan_halls(crate::data::DIST_GAME);
        let gm = ingame_player_access(&mut world, 1, GM, 100);
        let _leader = ingame_player_access(&mut world, 2, LEADER, 0);
        for id in [CLAN, OTHER_CLAN] {
            world.clans.insert(id, test_clan(id, LEADER));
        }
        world
            .objects
            .get_component_mut::<Player>(&LEADER)
            .unwrap()
            .clan_id = CLAN;
        target::set_ref(&mut world, GM, Some(LEADER));
        Residences {
            world,
            gm,
            _leader,
            _db,
        }
    }

    fn run(&mut self, command: &str) -> Vec<Vec<u8>> {
        drain(&mut self.gm);
        admin::use_admin_command(&mut self.world, 1, &format!("admin_{command}"), false);
        drain(&mut self.gm)
    }

    fn page(&mut self, command: &str) -> String {
        last_admin_html(&self.run(command)).expect("a page")
    }

    fn texts(&mut self, command: &str) -> Vec<String> {
        let packets = self.run(command);
        packets.iter().filter_map(|p| sysmsg_text(p)).collect()
    }

    fn side_of(&self, clan_id: i32) -> Option<SiegeClanType> {
        let clans = &self.world.sieges[&GLUDIO].clans;
        clans.iter().find(|c| c.clan_id == clan_id).map(|c| c.kind)
    }

    fn castle_of(&self, clan_id: i32) -> i32 {
        self.world.clans[&clan_id].castle_id
    }
}

#[test]
fn the_list_links_every_castle_and_clan_hall() {
    let mut r = Residences::new();
    r.world.clan_halls.get_mut(&ONYX_HALL).unwrap().owner_id = CLAN;
    let page = r.page("siege");
    assert!(page.contains("admin_siege Gludio"), "{page}");
    assert!(page.contains("admin_chsiege_siegablehall 62"));
    assert!(!page.contains('%'), "every part is filled in");
    let (owned, free) = page.split_once("Free Clan Halls").unwrap();
    assert!(owned.contains("admin_clanhall 27\"") && !free.contains("admin_clanhall 27\""));
    assert!(free.contains("admin_clanhall 22\""));
    assert!(page.len() < 8192, "the client cannot show {}", page.len());

    assert!(r.page("siege gludio").contains("admin_startsiege Gludio"));
    let texts = r.texts("siege Atlantis");
    assert!(texts.contains(&"Castle Atlantis does not exist.".to_string()));
}

#[test]
fn a_clan_is_registered_and_the_list_is_cleared() {
    let mut r = Residences::new();
    r.run("add_defender Gludio");
    assert_eq!(r.side_of(CLAN), None, "nobody owns the castle");

    r.world.clans.get_mut(&OTHER_CLAN).unwrap().castle_id = GLUDIO;
    r.run("add_defender Gludio");
    assert_eq!(r.side_of(CLAN), Some(SiegeClanType::DefenderPending));
    r.run("move_defenders Gludio");
    assert_eq!(r.side_of(CLAN), Some(SiegeClanType::Defender));

    r.run("clear_siege_list Gludio");
    assert_eq!(r.side_of(CLAN), None);
    r.run("add_attacker Gludio");
    assert_eq!(r.side_of(CLAN), Some(SiegeClanType::Attacker));

    r.run("startsiege Gludio");
    assert!(r.world.sieges[&GLUDIO].in_progress);
    let texts = r.texts("clear_siege_list Gludio");
    assert!(texts[0].contains("cannot be cleared"), "{texts:?}");
    r.run("endsiege Gludio");
    assert!(!r.world.sieges[&GLUDIO].in_progress);
}

#[test]
fn a_castle_is_given_and_taken_away() {
    let mut r = Residences::new();
    r.world.clans.get_mut(&OTHER_CLAN).unwrap().castle_id = GLUDIO;
    siege::register_by_game_master(&mut r.world, DION, CLAN, true);

    r.run("setcastle Gludio");
    assert_eq!((r.castle_of(CLAN), r.castle_of(OTHER_CLAN)), (GLUDIO, 0));
    assert!(
        !r.world.sieges[&DION].is_registered(CLAN),
        "a lord attacks no other castle"
    );
    let texts = r.texts("setcastle Dion");
    assert!(texts[0].contains("already owns a castle"), "{texts:?}");

    r.run("removecastle Gludio");
    assert_eq!(r.castle_of(CLAN), 0);
    let texts = r.texts("removecastle Gludio");
    assert_eq!(texts, ["This castle does not have an owner."]);
}

#[test]
fn the_buttons_move_the_date_of_the_siege() {
    let mut r = Residences::new();
    const DAY_MS: i64 = 86_400_000;
    let next_year = commons::util::civil_from_millis(commons::util::now_millis()).0 + 1;
    let day = |month, day| game_loop::olympiad::days_from_civil(next_year, month, day) * DAY_MS;
    r.world.castles[0].siege_date = day(5, 31);

    r.run("setsiegetime Gludio month 1");
    r.run("setsiegetime Gludio day 7");
    r.run("setsiegetime Gludio hour 20");
    let page = r.page("setsiegetime Gludio min 30");
    let expected = day(6, 7) + (20 * 60 + 30) * 60_000;
    assert_eq!(r.world.castles[0].siege_date, expected);
    assert!(page.contains(&format!("07.06.{next_year} 20:30")), "{page}");

    let texts = r.texts("setsiegetime Gludio day 31");
    assert_eq!(texts, ["31 is not a valid value for day."]);
    r.run("setsiegetime Gludio month -12");
    let texts = r.texts("setsiegetime Gludio month -12");
    assert_eq!(texts, ["The given time is in the past!"]);
}

#[test]
fn a_new_guard_is_saved_for_the_next_siege() {
    let mut r = Residences::new();
    r.world.data.zone_data = crate::data::zone_data::ZoneData::load_from(crate::data::DIST_GAME);
    let texts = r.texts("add_guard Gludio 20001");
    assert_eq!(texts, ["The NPC 20001 is not a siege guard."]);
    let command = format!("add_guard Gludio {GLUDIO_GUARD}");
    let texts = r.texts(&command);
    assert!(texts[0].contains("battlefield"), "{texts:?}");

    let dir = std::env::temp_dir().join(format!("l2r_guard_{}", std::process::id()));
    std::fs::create_dir_all(dir.join("data")).unwrap();
    let file = "data/CastleGarrisons.xml";
    let original = std::fs::read_to_string(format!("{}{file}", crate::data::DIST_GAME)).unwrap();
    std::fs::write(dir.join(file), &original).unwrap();
    r.world.data.root = format!("{}/", dir.display());
    set_position(&mut r.world, GM, (-18460, 113107, -2759));

    r.run(&command);
    let saved = crate::data::castle_garrisons::load_garrisons(&r.world.data.root);
    let guards = |garrison: &crate::data::castle_garrisons::Garrison| {
        (garrison.without_owner.len(), garrison.with_owner.len())
    };
    assert_eq!(guards(&saved[&GLUDIO]), (361, 24));
    assert_eq!(guards(&saved[&DION]), (360, 24));
    let guard = saved[&GLUDIO].without_owner.last().unwrap();
    assert_eq!(
        (guard.npc_id, guard.x, guard.y),
        (GLUDIO_GUARD, -18460, 113107)
    );
    assert_eq!(r.world.data.garrisons[&GLUDIO].without_owner, [*guard]);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_clan_hall_is_given_and_taken_away() {
    let mut r = Residences::new();
    assert!(r.page("clanhall 27").contains("Owner: None"));
    let page = r.page("clanhallset 27");
    assert!(page.contains("Owner: Clan640"), "{page}");
    let texts = r.texts("clanhallset 28");
    assert_eq!(texts, ["This clan already has a Clan Hall!"]);
    let texts = r.texts("clanhallset 27");
    assert_eq!(texts, ["This Clan Hall is not free!"]);

    assert!(r.page("clanhalldel 27").contains("Owner: None"));
    let texts = r.texts("clanhalldel 27");
    assert_eq!(texts, ["This Clan Hall is already free!"]);

    r.run(&format!("clanhallset {RAINBOW_SPRINGS}"));
    assert_eq!(r.world.clan_halls[&RAINBOW_SPRINGS].owner_id, CLAN);
}

#[test]
fn the_game_master_goes_to_a_clan_hall() {
    let mut r = Residences::new();
    for hall in r.world.clan_halls.values() {
        assert_ne!(hall.owner_restart, (0, 0, 0), "{}", hall.name);
    }
    r.run("clanhallteleportself 27");
    let position = r.world.objects.get_component::<Position>(&GM).unwrap();
    assert_eq!((position.x, position.y), (-84171, 153385));
}
