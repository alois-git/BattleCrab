//! The conditions of skills, tested with the real skills.

use super::*;
use crate::game_loop::skills::cast::handle_request_magic_skill_use;
use crate::game_loop::space::position::set_position;
use crate::model::components::skills::SkillBook;
use crate::model::components::stats::Vitals;
use crate::model::inventory::Inventory;
use crate::network::server_packets::sm_ids;

const CID: u32 = 1;
const CASTER: i32 = 5901;

/// A sword and a dagger, which the `EquipWeapon` conditions treat differently.
const LONG_SWORD: i32 = 2;
const BONE_DAGGER: i32 = 11;

/// Sonic Focus: `EquipWeapon` DUAL/DUALBLUNT/SWORD/BLUNT + `OpEnergyMax`.
const SONIC_FOCUS: i32 = 8;
/// Revival works only when the caster has less than 10 % HP.
const REVIVAL: i32 = 181;

fn dist_world() -> (World, impl Sized, impl Sized, impl Sized) {
    let (mut world, a, b, c) = test_world();
    world.data = dist::game_data_owned();
    (world, a, b, c)
}

fn teach(world: &mut World, skill_id: i32) {
    world
        .objects
        .get_component_mut::<SkillBook>(&CASTER)
        .unwrap()
        .0
        .insert(skill_id, 1);
}

/// Put `item_id` in the right hand. The object id is derived from the item id
/// so two calls in one test don't collide in the container — swapping weapons
/// mid-test is the point of the `EquipWeapon` case.
fn arm(world: &mut World, item_id: i32) {
    let mut inv = world
        .objects
        .get_component::<Inventory>(&CASTER)
        .expect("inventory")
        .clone();
    let oid = inv.add_item(&world.data.item_data, 0x5900_0000 + item_id, item_id, 1);
    inv.equip_item(&world.data.item_data, oid);
    world.objects.add_components(&CASTER, inv);
}

fn cast(world: &mut World, skill_id: i32) {
    handle_request_magic_skill_use(world, CID, &magic_skill_use_body(skill_id, false));
    advance_world(world, 30);
}

/// Sonic Focus needs a sword, a blunt weapon or dual swords.
#[test]
fn equip_weapon_refuses_the_wrong_weapon_and_bare_hands() {
    let (mut world, _a, _b, _c) = dist_world();
    let mut rx = ingame_player_access(&mut world, CID, CASTER, 0);
    teach(&mut world, SONIC_FOCUS);

    // Bare-handed: refused, and told why.
    drain(&mut rx);
    cast(&mut world, SONIC_FOCUS);
    let refused = drain(&mut rx);
    assert!(
        has_system_message(&refused, sm_ids::S1_CANNOT_BE_USED_DUE_TO_UNSUITABLE_TERMS),
        "bare-handed Sonic Focus is refused with the generic condition message"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&CASTER)
            .unwrap()
            .charges,
        0,
        "…and builds no Force"
    );

    // A dagger is a weapon, but not one of DUAL/DUALBLUNT/SWORD/BLUNT.
    arm(&mut world, BONE_DAGGER);
    drain(&mut rx);
    cast(&mut world, SONIC_FOCUS);
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&CASTER)
            .unwrap()
            .charges,
        0,
        "a dagger does not satisfy a SWORD/BLUNT/DUAL condition"
    );

    // The listed type does.
    arm(&mut world, LONG_SWORD);
    drain(&mut rx);
    cast(&mut world, SONIC_FOCUS);
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&CASTER)
            .unwrap()
            .charges,
        1,
        "with a sword equipped the skill lands (level-1 cap is 1 charge)"
    );
}

/// The caster gets a message about the maximum force first, and then the general refusal.
#[test]
fn op_energy_max_refuses_at_the_cap_with_its_own_message() {
    let (mut world, _a, _b, _c) = dist_world();
    let mut rx = ingame_player_access(&mut world, CID, CASTER, 0);
    teach(&mut world, SONIC_FOCUS);
    arm(&mut world, LONG_SWORD);
    world
        .objects
        .get_component_mut::<Player>(&CASTER)
        .unwrap()
        .charges = 1; // the level-1 cap

    drain(&mut rx);
    cast(&mut world, SONIC_FOCUS);
    let refused = drain(&mut rx);
    assert!(
        has_system_message(&refused, sm_ids::YOUR_FORCE_HAS_REACHED_MAXIMUM_CAPACITY),
        "the condition's own message"
    );
    assert!(
        has_system_message(&refused, sm_ids::S1_CANNOT_BE_USED_DUE_TO_UNSUITABLE_TERMS),
        "…then the generic one"
    );
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&CASTER)
            .unwrap()
            .charges,
        1,
        "no further Force gained"
    );
}

/// Revival heals fully, so it is allowed only below 10 % HP.
#[test]
fn remain_hp_per_gates_revival_on_the_casters_own_hp() {
    let (mut world, _a, _b, _c) = dist_world();
    let mut rx = ingame_player_access(&mut world, CID, CASTER, 0);
    teach(&mut world, REVIVAL);
    let max_hp = pvit(&world, CASTER).max_hp as f64;

    world
        .objects
        .get_component_mut::<Vitals>(&CASTER)
        .unwrap()
        .cur_hp = max_hp * 0.2;
    drain(&mut rx);
    cast(&mut world, REVIVAL);
    assert!(
        (pvit(&world, CASTER).cur_hp - max_hp * 0.2).abs() < 1.0,
        "above 10 % the cast is refused, HP unchanged: {}",
        pvit(&world, CASTER).cur_hp
    );

    // 5 % — inside the band, the heal lands.
    world
        .objects
        .get_component_mut::<Vitals>(&CASTER)
        .unwrap()
        .cur_hp = max_hp * 0.05;
    drain(&mut rx);
    cast(&mut world, REVIVAL);
    assert!(
        pvit(&world, CASTER).cur_hp > max_hp * 0.5,
        "at 5 % the emergency heal is allowed: {}",
        pvit(&world, CASTER).cur_hp
    );
}

#[test]
fn a_gm_skips_every_skill_condition() {
    let (mut world, _a, _b, _c) = dist_world();
    let mut rx = ingame_player_access(&mut world, CID, CASTER, 100);
    teach(&mut world, SONIC_FOCUS);

    drain(&mut rx);
    cast(&mut world, SONIC_FOCUS);
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&CASTER)
            .unwrap()
            .charges,
        1,
        "a GM builds Force with no weapon equipped"
    );
}

// ---------------------------------------------------------------------------
// `CallPc.checkSummonTargetStatus` — the recall gate
// ---------------------------------------------------------------------------

/// The order of the checks decides which message the player sees. A rooted player in an
/// Olympiad match, for example, gets the message about combat.
///
/// Two different messages have the same text about a blocked area: 1895 for the zone and
/// 1908 for an observer.
#[test]
fn the_recall_gate_refuses_each_state_with_javas_message_and_order() {
    use crate::game_loop::skills::effects::summoning::check_summon_target_status;
    use crate::model::skill::active_buff::ActiveBuff;
    use crate::model::skill::{BuffSlot, effect_flag};
    use commons::system_messages::SmParam;

    const MEMBER: i32 = 5921;

    fn world_with_member() -> World {
        let (mut world, _a, _b, _c) = test_world();
        ingame_player_access(&mut world, 2, MEMBER, 0);
        world
    }

    fn flag(world: &mut World, flags: u32) {
        let mut buffs = Buffs::default();
        buffs.0.push(ActiveBuff {
            skill_id: 1,
            slot: BuffSlot::Uncapped,
            effect_flags: flags,
            ..test_buff()
        });
        world.objects.add_components(&MEMBER, buffs);
    }

    // A healthy party member passes — the zero case, without which every
    // assertion below would hold for a gate that refused unconditionally.
    let mut world = world_with_member();
    assert!(check_summon_target_status(&world, MEMBER, CASTER).is_none());

    // Dead.
    world
        .objects
        .get_component_mut::<Vitals>(&MEMBER)
        .unwrap()
        .dead = true;
    assert_eq!(
        check_summon_target_status(&world, MEMBER, CASTER).map(|(id, _)| id),
        Some(sm_ids::S1_IS_DEAD_AT_THE_MOMENT_AND_CANNOT_BE_SUMMONED)
    );

    // A player who feigns death counts as dead.
    let mut world = world_with_member();
    flag(&mut world, effect_flag::FAKE_DEATH);
    assert_eq!(
        check_summon_target_status(&world, MEMBER, CASTER).map(|(id, _)| id),
        Some(sm_ids::S1_IS_DEAD_AT_THE_MOMENT_AND_CANNOT_BE_SUMMONED),
        "fake death blocks the recall too"
    );

    // Rooted reads the *combat* line, and does so even mid-olympiad: the root
    // branch sits above the olympiad one.
    let mut world = world_with_member();
    flag(&mut world, effect_flag::ROOTED);
    start_olympiad_match(&mut world, MEMBER, 999);
    assert_eq!(
        check_summon_target_status(&world, MEMBER, CASTER).map(|(id, _)| id),
        Some(sm_ids::S1_IS_ENGAGED_IN_COMBAT_AND_CANNOT_BE_SUMMONED),
        "root wins over the olympiad"
    );

    // In a match, unrooted: now the olympiad line, and with no parameters.
    let mut world = world_with_member();
    start_olympiad_match(&mut world, MEMBER, 999);
    let (id, params) = check_summon_target_status(&world, MEMBER, CASTER).expect("refused");
    assert_eq!(
        id,
        sm_ids::YOU_CANNOT_SUMMON_PLAYERS_WHO_ARE_CURRENTLY_PARTICIPATING_IN_THE_GRAND_OLYMPIAD
    );
    assert!(params.is_empty(), "Java sends this one with no name");

    // Merely *registered* is a different message from being in a match.
    let mut world = world_with_member();
    world.olympiad.non_class_registers.push(MEMBER);
    let (id, params) = check_summon_target_status(&world, MEMBER, CASTER).expect("refused");
    assert_eq!(id, sm_ids::S1_IS_IN_A_STATE_WHICH_PREVENTS_SUMMONING);
    assert!(
        matches!(params.first(), Some(SmParam::Text(_))),
        "addString, not addPcName — a real wire difference: {params:?}"
    );

    // Jailed stands in for the JAIL zone, and takes the *other* id of the pair.
    let mut world = world_with_member();
    world
        .objects
        .get_component_mut::<Player>(&MEMBER)
        .unwrap()
        .jailed = true;
    let (id, params) = check_summon_target_status(&world, MEMBER, CASTER).expect("refused");
    assert_eq!(
        id,
        sm_ids::S1_IS_IN_AN_AREA_WHICH_BLOCKS_SUMMONING,
        "1895, not the 1908 the observer branch uses"
    );
    assert!(matches!(params.first(), Some(SmParam::Text(_))));

    // On a wyvern: the area line, no name.
    let mut world = world_with_member();
    world
        .objects
        .get_component_mut::<Player>(&MEMBER)
        .unwrap()
        .mount_type = 2;
    let (id, params) = check_summon_target_status(&world, MEMBER, CASTER).expect("refused");
    assert_eq!(id, sm_ids::YOUR_TARGET_IS_IN_AN_AREA_WHICH_BLOCKS_SUMMONING);
    assert!(params.is_empty());

    // …but a strider is not flying, so it does not block.
    let mut world = world_with_member();
    world
        .objects
        .get_component_mut::<Player>(&MEMBER)
        .unwrap()
        .mount_type = 1;
    assert!(
        check_summon_target_status(&world, MEMBER, CASTER).is_none(),
        "only the wyvern is `isFlyingMounted()`"
    );
}

// ---------------------------------------------------------------------------
// Summon Friend (`CallPc`, the player half)
// ---------------------------------------------------------------------------

/// Summon Friend (1403) takes a Summoning Crystal from the target before the question
/// appears, so refusing costs the crystal too.
#[test]
fn summon_friend_charges_the_target_prompts_them_and_teleports_on_accept() {
    use crate::game_loop::skills::effects::summoning::{accept_summon_request, call_pc_player};
    use crate::model::components::space::Position;
    use crate::model::inventory::Inventory;
    use crate::network::server_packets::opcodes;

    const TARGET: i32 = 5931;
    const TCID: u32 = 2;
    /// Summoning Crystal, the toll Summon Friend declares.
    const CRYSTAL: i32 = 8615;

    let build = |crystals: i64| {
        let (mut world, _a, _b, _c) = dist_world();
        let crx = ingame_player_access(&mut world, CID, CASTER, 0);
        let trx = ingame_player_access(&mut world, TCID, TARGET, 0);
        if crystals > 0 {
            let mut inv = world
                .objects
                .get_component::<Inventory>(&TARGET)
                .expect("inventory")
                .clone();
            inv.add_item(&world.data.item_data, 0x7700_0000, CRYSTAL, crystals);
            world.objects.add_components(&TARGET, inv);
        }
        // Somewhere distinct, so a teleport is visible.
        set_position(&mut world, CASTER, (15_000, 15_000, -2_000));
        (world, crx, trx)
    };
    let at_caster = |w: &World| {
        let p = w.objects.get_component::<Position>(&TARGET).unwrap();
        (p.x, p.y) == (15_000, 15_000)
    };
    let prompted = |packets: &[Vec<u8>]| packets.iter().any(|p| p[0] == opcodes::CONFIRM_DLG);

    // No crystal: refused, told so, and no prompt.
    let (mut world, _crx, mut trx) = build(0);
    drain(&mut trx);
    call_pc_player(&mut world, CASTER, TARGET, CRYSTAL, 1);
    let out = drain(&mut trx);
    assert!(
        has_system_message(&out, sm_ids::S1_IS_REQUIRED_FOR_SUMMONING),
        "the *target* is told they are short, not the summoner"
    );
    assert!(!prompted(&out), "and nothing is asked of them");

    // With the crystal: charged up front, then prompted.
    let (mut world, _crx, mut trx) = build(1);
    drain(&mut trx);
    call_pc_player(&mut world, CASTER, TARGET, CRYSTAL, 1);
    let out = drain(&mut trx);
    assert!(prompted(&out), "the target is asked");
    assert_eq!(
        world
            .objects
            .get_component::<Inventory>(&TARGET)
            .unwrap()
            .count_of(CRYSTAL),
        0,
        "and paid before answering — declining does not refund"
    );
    assert!(!at_caster(&world), "nobody has moved yet");

    // Answering someone else's prompt does nothing…
    assert!(accept_summon_request(&mut world, TARGET, CASTER + 99, true));
    assert!(
        !at_caster(&world),
        "the echoed requester id has to match the stashed summoner"
    );

    // …and the request is consumed either way, so the right answer now finds
    // nothing — a stale prompt cannot be replayed.
    assert!(!accept_summon_request(&mut world, TARGET, CASTER, true));
    assert!(!at_caster(&world));

    // The accepting path.
    let (mut world, _crx, _trx) = build(1);
    call_pc_player(&mut world, CASTER, TARGET, CRYSTAL, 1);
    assert!(accept_summon_request(&mut world, TARGET, CASTER, true));
    assert!(at_caster(&world), "yes teleports them to the cast site");

    // Declining consumes the request and moves nobody.
    let (mut world, _crx, _trx) = build(1);
    call_pc_player(&mut world, CASTER, TARGET, CRYSTAL, 1);
    assert!(accept_summon_request(&mut world, TARGET, CASTER, false));
    assert!(!at_caster(&world), "no means no");
}

// ---------------------------------------------------------------------------
// Row 18: the live tail's five conditions
// ---------------------------------------------------------------------------

use crate::game_loop::skills::conditions::check_for_test;
use crate::model::skill::condition::SkillCondition;

/// A player who has just entered the world is protected for `PlayerSpawnProtection`
/// seconds. No summon can be cast during that time, until the player does something.
#[test]
fn can_summon_is_refused_while_spawn_protected() {
    let (mut world, ..) = dist_world();
    let _rx = ingame_caster(&mut world, CID, CASTER, 0, 0);
    let conds = [SkillCondition::CanSummon];

    assert!(
        check_for_test(&world, CASTER, CASTER, &conds),
        "unprotected, the summon is allowed"
    );

    crate::game_loop::combat::spawn_protection::arm(&mut world, CASTER);
    assert!(
        crate::game_loop::combat::spawn_protection::is_protected(&world, CASTER),
        "the fixture's config has to actually arm the window"
    );
    assert!(
        !check_for_test(&world, CASTER, CASTER, &conds),
        "spawn-protected"
    );

    // Any action of the player ends the protection.
    if let Some(p) = world.objects.get_component_mut::<Player>(&CASTER) {
        p.spawn_protect_end_tick = 0;
    }
    assert!(check_for_test(&world, CASTER, CASTER, &conds));
}
