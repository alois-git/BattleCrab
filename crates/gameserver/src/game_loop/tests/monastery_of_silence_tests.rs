//! CT_0 `ai/areas/MonasteryOfSilence`.

use super::*;

use crate::game_loop::quests;
use model::components::combat::Casting;
use model::npc::AggroList;

const SOLINA_BROTHER: i32 = 22124;
const SOLINA_LAY_BROTHER: i32 = 22125;
const SILENT_BROTHER: i32 = 22127;
const WARRIOR_MONK: i32 = 22129;
const GUARDIAN_OF_THE_HOLY_LAND: i32 = 22134;
const DECREASE_SPEED: i32 = 4589;
const AGGRESSION: i32 = 28;
const PLAYER: i32 = 3001;
const SWORD: i32 = 900_001;
const MONASTERY: (i32, i32, i32) = (118821, -75971, -3402);

struct Monastery {
    world: World,
    _db: db::CmdRx,
    _link: UnboundedReceiver<LoginLinkCommand>,
    _rx: UnboundedReceiver<bytes::Bytes>,
}

fn monastery() -> Monastery {
    let (mut world, _db, _link) = quest_test_world();
    world.data.skill_data = dist::skills_owned();
    for npc_id in [
        SOLINA_BROTHER,
        SOLINA_LAY_BROTHER,
        SILENT_BROTHER,
        WARRIOR_MONK,
        GUARDIAN_OF_THE_HOLY_LAND,
    ] {
        let mut template = crate::data::npc_data::default_template(npc_id);
        template.type_name = "Monster".into();
        template.aggro_range = 400;
        template.base_hp_max = 1000.0;
        template.base_mp_max = 1000.0;
        world.data.npc_data.insert_for_test(template);
    }
    shot_weapon(
        &mut world,
        SWORD,
        crate::data::item_data::kinds::CrystalType::None,
        1,
        1,
    );
    let (x, y, z) = MONASTERY;
    let _rx = ingame_player(&mut world, 1, PLAYER, x + 100, y, z);
    Monastery {
        world,
        _db,
        _link,
        _rx,
    }
}

fn arm(monastery: &mut Monastery) {
    grant_and_equip(&mut monastery.world, PLAYER, 1, SWORD);
}

fn spawn(monastery: &mut Monastery, npc_id: i32) -> i32 {
    let (x, y, z) = MONASTERY;
    crate::game_loop::npc::spawn_npc_at(&mut monastery.world, npc_id, x, y, z, 0).unwrap()
}

fn hate_of(monastery: &Monastery, monk: i32) -> Option<f64> {
    monastery
        .world
        .objects
        .get_component::<AggroList>(&monk)
        .and_then(|list| list.0.get(&PLAYER))
        .map(|e| e.hate)
}

fn casting(monastery: &Monastery, monk: i32) -> Option<i32> {
    monastery
        .world
        .objects
        .get_component::<Casting>(&monk)
        .map(|cast| cast.0.skill_id)
}

#[test]
fn the_monks_hate_only_the_armed() {
    let mut monastery = monastery();
    monastery
        .world
        .objects
        .get_component_mut::<model::components::space::Position>(&PLAYER)
        .unwrap()
        .x += 5000;
    let monk = spawn(&mut monastery, WARRIOR_MONK);
    assert!(!quests::npc_hate_allows(
        &mut monastery.world,
        monk,
        WARRIOR_MONK,
        PLAYER
    ));
    arm(&mut monastery);
    assert!(quests::npc_hate_allows(
        &mut monastery.world,
        monk,
        WARRIOR_MONK,
        PLAYER
    ));
}

#[test]
fn a_brother_attacks_an_armed_visitor_and_some_slow_him_first() {
    let mut monastery = monastery();
    monastery
        .world
        .objects
        .get_component_mut::<model::components::space::Position>(&PLAYER)
        .unwrap()
        .x += 5000;
    let monk = spawn(&mut monastery, WARRIOR_MONK);
    let slower = spawn(&mut monastery, SOLINA_BROTHER);
    quests::notify_aggro_range_enter(&mut monastery.world, monk, WARRIOR_MONK, PLAYER);
    assert_eq!(hate_of(&monastery, monk), None, "unarmed");

    arm(&mut monastery);
    quests::notify_aggro_range_enter(&mut monastery.world, monk, WARRIOR_MONK, PLAYER);
    assert_eq!(hate_of(&monastery, monk), Some(999.0));

    quests::notify_aggro_range_enter(&mut monastery.world, slower, SOLINA_BROTHER, PLAYER);
    assert_eq!(casting(&monastery, slower), Some(DECREASE_SPEED));
    assert_eq!(hate_of(&monastery, slower), None);
    quests::notify_spell_finished(
        &mut monastery.world,
        slower,
        SOLINA_BROTHER,
        DECREASE_SPEED,
        PLAYER,
    );
    assert_eq!(hate_of(&monastery, slower), Some(999.0));
}

#[test]
fn a_brother_spawning_next_to_an_armed_visitor_goes_for_him() {
    let mut monastery = monastery();
    arm(&mut monastery);
    let monk = spawn(&mut monastery, SOLINA_LAY_BROTHER);
    assert_eq!(hate_of(&monastery, monk), Some(999.0));
    // The Silent Brother slows first only here.
    let slower = spawn(&mut monastery, SILENT_BROTHER);
    assert_eq!(casting(&monastery, slower), Some(DECREASE_SPEED));
}

#[test]
fn a_guardian_answers_a_provocation() {
    let mut monastery = monastery();
    let guardian = spawn(&mut monastery, GUARDIAN_OF_THE_HOLY_LAND);
    quests::notify_skill_see(
        &mut monastery.world,
        PLAYER,
        guardian,
        GUARDIAN_OF_THE_HOLY_LAND,
        AGGRESSION,
        false,
    );
    assert_eq!(hate_of(&monastery, guardian), None, "not aimed at him");
    quests::notify_skill_see(
        &mut monastery.world,
        PLAYER,
        guardian,
        GUARDIAN_OF_THE_HOLY_LAND,
        1177,
        true,
    );
    assert_eq!(hate_of(&monastery, guardian), None, "not a provocation");
    quests::notify_skill_see(
        &mut monastery.world,
        PLAYER,
        guardian,
        GUARDIAN_OF_THE_HOLY_LAND,
        AGGRESSION,
        true,
    );
    assert_eq!(hate_of(&monastery, guardian), Some(999.0));
}
