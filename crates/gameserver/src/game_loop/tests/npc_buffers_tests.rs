//! CT_0 `ai/others/NpcBuffers`.

use super::*;

use crate::game_loop::skills::effect_point::{spawn_effect_point, spawn_plain_summon};
use crate::model::components::combat::PvpState;
use crate::scripts::npc_buffers::{BufferObject, BufferScope, NPC_BUFFERS};

const MAXIMUM_DEFENSE_TOTEM: i32 = 13018;
const MAXIMUM_DEFENSE: i32 = 5123;
const DAY_OF_DOOM_TOTEM: i32 = 13025;
const DAY_OF_DOOM: i32 = 5145;
const CHRISTMAS_TREE: i32 = 13007;
const TREE_RECOVERY_BONUS: i32 = 2139;
const MONSTER: i32 = 20_001;
const SUMMONER: i32 = 3001;
const PARTY_MATE: i32 = 3002;
const STRANGER: i32 = 3003;
const FAR_MATE: i32 = 3004;
const SPOT: (i32, i32, i32) = (-80_000, 150_000, -3000);
/// Giran, inside the town's peace zone.
const GIRAN: (i32, i32, i32) = (83_400, 147_943, -3404);

struct Buffers {
    world: World,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    _rx: Vec<UnboundedReceiver<bytes::Bytes>>,
}

fn buffers_at(at: (i32, i32, i32)) -> Buffers {
    let (mut world, _db, _link) = quest_test_world();
    world.data.skill_data = dist::skills_owned();
    for (npc_id, type_name) in [
        (MAXIMUM_DEFENSE_TOTEM, "EffectPoint"),
        (DAY_OF_DOOM_TOTEM, "EffectPoint"),
        (CHRISTMAS_TREE, "Folk"),
        (MONSTER, "Monster"),
    ] {
        let mut template = crate::data::npc_data::default_template(npc_id);
        template.type_name = type_name.into();
        template.base_hp_max = 1000.0;
        world.data.npc_data.insert_for_test(template);
    }
    let (x, y, z) = at;
    let _rx = vec![
        ingame_player(&mut world, 1, SUMMONER, x, y, z),
        ingame_player(&mut world, 2, PARTY_MATE, x + 100, y, z),
        ingame_player(&mut world, 3, STRANGER, x, y + 100, z),
        ingame_player(&mut world, 4, FAR_MATE, x + 400, y, z),
    ];
    make_party(
        &mut world,
        &[SUMMONER, PARTY_MATE, FAR_MATE],
        LootRule::FindersKeepers,
    );
    Buffers {
        world,
        _db,
        _link,
        _rx,
    }
}

fn totem(buffers: &mut Buffers, npc_id: i32) -> i32 {
    let (x, y, z) = SPOT;
    spawn_effect_point(&mut buffers.world, SUMMONER, npc_id, x, y, z, 0);
    find_npc_object_id(&mut buffers.world, npc_id).expect("spawned")
}

fn has_buff(buffers: &Buffers, oid: i32, skill_id: i32) -> bool {
    live_buffs(&buffers.world, oid).contains(&skill_id)
}

fn clear_buffs(buffers: &mut Buffers, oid: i32) {
    if let Some(b) = buffers.world.objects.get_component_mut::<Buffs>(&oid) {
        b.0.clear();
    }
}

#[test]
fn the_table_matches_the_dist_xml() {
    let path = format!(
        "{}data/scripts/ai/others/NpcBuffers/NpcBuffersData.xml",
        crate::data::DIST_GAME
    );
    let xml = std::fs::read_to_string(path).expect("NpcBuffersData.xml");
    let attr = |tag: &str, name: &str| -> Option<String> {
        let start = tag.find(&format!(" {name}=\""))? + name.len() + 3;
        Some(tag[start..].split('"').next()?.to_string())
    };
    let mut parsed: Vec<(i32, Vec<(i32, i32, u64, u64, String, String)>)> = Vec::new();
    for line in xml.lines().map(str::trim) {
        if line.starts_with("<npc ") {
            parsed.push((attr(line, "id").unwrap().parse().unwrap(), Vec::new()));
        } else if line.starts_with("<skill ") {
            let int = |name: &str| attr(line, name).map_or(0, |v| v.parse::<i64>().unwrap());
            parsed.last_mut().unwrap().1.push((
                int("id") as i32,
                int("level") as i32,
                // Java reads `skillInitDelay`, which the file never sets.
                int("skillInitDelay") as u64,
                int("delay") as u64,
                attr(line, "affectScope").unwrap(),
                attr(line, "affectObject").unwrap(),
            ));
        }
    }
    let table: Vec<(i32, Vec<(i32, i32, u64, u64, String, String)>)> = NPC_BUFFERS
        .iter()
        .map(|(npc_id, skills)| {
            let skills = skills
                .iter()
                .map(|s| {
                    let scope = match s.scope {
                        BufferScope::Party => "PARTY",
                        BufferScope::Range => "RANGE",
                    };
                    let object = match s.object {
                        BufferObject::Friend => "FRIEND",
                        BufferObject::NotFriend => "NOT_FRIEND",
                    };
                    (
                        s.skill_id,
                        s.level,
                        s.initial_delay_secs,
                        s.delay_secs,
                        scope.to_string(),
                        object.to_string(),
                    )
                })
                .collect();
            (*npc_id, skills)
        })
        .collect();
    assert_eq!(table, parsed);
}

#[test]
fn a_friendly_totem_buffs_its_summoner_and_party_in_range_again_and_again() {
    let mut buffers = buffers_at(SPOT);
    totem(&mut buffers, MAXIMUM_DEFENSE_TOTEM);
    advance_ticks(&mut buffers.world, 1);
    assert!(has_buff(&buffers, SUMMONER, MAXIMUM_DEFENSE));
    assert!(has_buff(&buffers, PARTY_MATE, MAXIMUM_DEFENSE));
    assert!(
        !has_buff(&buffers, STRANGER, MAXIMUM_DEFENSE),
        "not a friend"
    );
    assert!(
        !has_buff(&buffers, FAR_MATE, MAXIMUM_DEFENSE),
        "out of the 200 range"
    );

    clear_buffs(&mut buffers, SUMMONER);
    advance_ticks(&mut buffers.world, 49);
    assert!(!has_buff(&buffers, SUMMONER, MAXIMUM_DEFENSE));
    advance_ticks(&mut buffers.world, 1);
    assert!(
        has_buff(&buffers, SUMMONER, MAXIMUM_DEFENSE),
        "every 5 seconds"
    );
}

#[test]
fn a_hostile_totem_curses_monsters_and_flagged_players_and_flags_its_summoner() {
    let mut buffers = buffers_at(SPOT);
    let (x, y, z) = SPOT;
    let monster =
        crate::game_loop::npc::spawn_npc_at(&mut buffers.world, MONSTER, x - 100, y, z, 0).unwrap();
    buffers
        .world
        .objects
        .add_components(&STRANGER, PvpState::default());
    buffers
        .world
        .objects
        .get_component_mut::<PvpState>(&STRANGER)
        .unwrap()
        .flag = 1;
    totem(&mut buffers, DAY_OF_DOOM_TOTEM);
    advance_ticks(&mut buffers.world, 1);
    assert!(has_buff(&buffers, monster, DAY_OF_DOOM));
    assert!(
        has_buff(&buffers, STRANGER, DAY_OF_DOOM),
        "a flagged player"
    );
    assert!(!has_buff(&buffers, SUMMONER, DAY_OF_DOOM));
    assert!(!has_buff(&buffers, PARTY_MATE, DAY_OF_DOOM));
    let summoner_flag = buffers
        .world
        .objects
        .get_component::<PvpState>(&SUMMONER)
        .map_or(0, |s| s.flag);
    assert_ne!(summoner_flag, 0, "updatePvPStatus(target)");
}

#[test]
fn a_totem_without_a_player_summoner_does_nothing_and_stops() {
    let mut buffers = buffers_at(SPOT);
    let (x, y, z) = SPOT;
    let npc =
        crate::game_loop::npc::spawn_npc_at(&mut buffers.world, MAXIMUM_DEFENSE_TOTEM, x, y, z, 0)
            .unwrap();
    advance_ticks(&mut buffers.world, 1);
    assert!(!has_buff(&buffers, SUMMONER, MAXIMUM_DEFENSE));
    let live_timer = buffers
        .world
        .script_timers
        .keys()
        .any(|(script, _, timer_npc, _)| *script == "NpcBuffers" && *timer_npc == npc);
    assert!(!live_timer);
}

#[test]
fn the_christmas_tree_rests_in_a_peace_zone() {
    let mut buffers = buffers_at(GIRAN);
    buffers.world.data.zone_data =
        crate::data::zone_data::ZoneData::load_from(crate::data::DIST_GAME);
    let (x, y, z) = GIRAN;
    spawn_plain_summon(&mut buffers.world, SUMMONER, CHRISTMAS_TREE, x, y, z, 0);
    let tree = find_npc_object_id(&mut buffers.world, CHRISTMAS_TREE).unwrap();
    assert!(zones::in_zone(
        &buffers.world,
        tree,
        crate::data::zone_data::ZoneKind::Peace
    ));
    advance_ticks(&mut buffers.world, 1);
    assert!(!has_buff(&buffers, SUMMONER, TREE_RECOVERY_BONUS));
    assert!(
        buffers
            .world
            .script_timers
            .keys()
            .any(|(script, _, _, _)| *script == "NpcBuffers"),
        "it keeps checking"
    );

    let mut buffers = buffers_at(SPOT);
    let (x, y, z) = SPOT;
    spawn_plain_summon(&mut buffers.world, SUMMONER, CHRISTMAS_TREE, x, y, z, 0);
    advance_ticks(&mut buffers.world, 1);
    assert!(has_buff(&buffers, SUMMONER, TREE_RECOVERY_BONUS));
    assert!(has_buff(&buffers, PARTY_MATE, TREE_RECOVERY_BONUS));
}
