//! The limits in `Player.ini`. Each test uses a value other than the default, because a
//! default could also be a fixed number in the code.

use super::*;
use crate::config::character::CharacterConfig;
use crate::data::item_data::kinds::CrystalType;

/// The parse, against the shipped file.
#[test]
fn the_cap_keys_parse_to_the_shipped_values() {
    let c = CharacterConfig::load_from(crate::data::DIST_GAME);
    assert_eq!(c.max_run_speed_summon, f64::MAX, "no summon cap");
    assert_eq!(c.max_sp, 2_000_000_000, "MaxSp");
    assert_eq!(c.min_abnormal_state_success_rate, 0.0);
    assert_eq!(c.max_abnormal_state_success_rate, 95.0);
    assert_eq!(c.warehouse_slots_dwarf, 120);
    assert_eq!(c.warehouse_slots_no_dwarf, 100);
    assert_eq!(c.max_num_of_clans_in_ally, 3);
    assert_eq!(c.clan_members_for_war, 15);
    assert_eq!(
        c.max_equipable_item_grade,
        CrystalType::Event,
        "no grade filter"
    );
}

/// A negative `MaxSp` means no limit.
#[test]
fn a_negative_max_sp_means_unlimited_not_zero() {
    let mut c = CharacterConfig::default();
    assert_eq!(c.sp_ceiling(), 50_000_000_000);
    c.max_sp = -1;
    assert_eq!(c.sp_ceiling(), i64::MAX, "negative MaxSp lifts the ceiling");
    c.max_sp = 0;
    assert_eq!(c.sp_ceiling(), 0, "…but zero really is zero");
}

/// An unknown grade name means no filter. Otherwise a typing error would empty every shop.
#[test]
fn the_grade_name_parses_and_fails_open() {
    assert_eq!(CrystalType::from_config_name("S"), CrystalType::S);
    assert_eq!(CrystalType::from_config_name("  s  "), CrystalType::S);
    assert_eq!(CrystalType::from_config_name("EVENT"), CrystalType::Event);
    assert_eq!(CrystalType::from_config_name("NONE"), CrystalType::None);
    assert_eq!(
        CrystalType::from_config_name("nonsense"),
        CrystalType::Event,
        "an unreadable grade must not filter the whole catalogue away"
    );
}

/// The grade limit removes better items from the shops when the lists are loaded.
#[test]
fn the_grade_filter_follows_the_config_key() {
    use crate::data::BuyListData;
    let items = dist::items();
    let count_above = |lists: &BuyListData, limit: i32| {
        lists
            .lists()
            .flat_map(|l| l.products.iter())
            .filter(|p| {
                items
                    .get(p.item_id)
                    .is_some_and(|t| t.crystal_type.level() > limit)
            })
            .count()
    };
    let at_s = BuyListData::load_from(crate::data::DIST_GAME, items, CrystalType::S, true, true);
    let at_a = BuyListData::load_from(crate::data::DIST_GAME, items, CrystalType::A, true, true);

    // At S the catalogue carries S-grade lines…
    let s_lines = count_above(&at_s, CrystalType::A.level());
    assert!(s_lines > 0, "the dist sells S-grade goods at MaxGrade=S");
    // …and at A they are gone, while the A-and-below stock is untouched.
    assert_eq!(
        count_above(&at_a, CrystalType::A.level()),
        0,
        "MaxEquipableItemGrade=A must drop every S line"
    );
    let below = |l: &BuyListData| {
        l.lists()
            .flat_map(|x| x.products.iter())
            .filter(|p| {
                items
                    .get(p.item_id)
                    .is_some_and(|t| t.crystal_type.level() <= CrystalType::A.level())
            })
            .count()
    };
    assert_eq!(
        below(&at_a),
        below(&at_s),
        "lowering the grade must not disturb anything at or below it"
    );
}

/// The limits are 0 and 95 by default, as on the official C4 server.
#[test]
fn the_debuff_land_rate_clamp_follows_the_config_keys() {
    use crate::model::formulas::land_rate::{EffectSuccess, LandRateBounds, calc_effect_land_rate};
    // A wildly favourable matchup clamps down to the ceiling, a hopeless one
    // up to the floor.
    let rate = |b: LandRateBounds, target_level: i32| {
        calc_effect_land_rate(&EffectSuccess {
            magic_level: 35,
            activate_rate: 80,
            lvl_bonus_rate: 30,
            has_basic_property: true,
            target_level,
            target_base_stat: 0,
            element_mod: 1.0,
            trait_mod: 1.0,
            vuln: 0.0,
            m_atk_mod: 1.0,
            bounds: b,
        })
    };
    let shipped = LandRateBounds::default();
    assert_eq!(rate(shipped, 5), 95.0, "the dist ceiling");
    assert_eq!(rate(shipped, 80), 0.0, "the dist floor");

    let widened = LandRateBounds {
        min: 0.0,
        max: 100.0,
    };
    assert_eq!(rate(widened, 5), 100.0, "a raised ceiling is honoured");
    assert_eq!(rate(widened, 80), 0.0, "a lowered floor is honoured");

    // And the config feeds it.
    let mut cfg = CharacterConfig::default();
    cfg.min_abnormal_state_success_rate = 25.0;
    cfg.max_abnormal_state_success_rate = 75.0;
    let from_cfg = LandRateBounds::of(&cfg);
    assert_eq!((from_cfg.min, from_cfg.max), (25.0, 75.0));
    assert_eq!(rate(from_cfg, 5), 75.0);
}

/// `MaxRunSpeed` does not limit summons.
#[test]
fn the_summon_speed_cap_is_separate_from_the_players() {
    let c = CharacterConfig::load_from(crate::data::DIST_GAME);
    assert_eq!(c.max_run_speed, 250.0, "players");
    assert_eq!(c.max_run_speed_summon, f64::MAX, "summons");
    // The cap reaches the stat layer through `CombatCaps`.
    let caps = crate::data::CombatCaps::default();
    assert_eq!(caps.max_run_speed_summon, 350.0);
}

// ---------------------------------------------------------------------------
// Cluster 2 — the karma gates and the arrival/teleport protection window
// ---------------------------------------------------------------------------

#[test]
fn the_protection_and_karma_keys_parse_to_the_shipped_values() {
    let c = CharacterConfig::load_from(crate::data::DIST_GAME);
    assert_eq!(c.player_spawn_protection, 600, "PlayerSpawnProtection");
    assert!(c.offset_on_teleport_enabled);
    assert_eq!(c.max_offset_on_teleport, 50);
    assert!(!c.alt_karma_player_can_be_killed_in_peace_zone);
    assert!(c.alt_karma_player_can_trade, "criminals trade freely");
    assert_eq!(c.teleport_offset(), 50, "enabled → the radius");
}

/// `OffsetOnTeleportEnabled = False` must mean *exact*, not "radius 50".
#[test]
fn disabling_the_teleport_offset_lands_on_the_exact_point() {
    let mut c = CharacterConfig::default();
    assert_eq!(c.teleport_offset(), 50);
    c.offset_on_teleport_enabled = false;
    assert_eq!(c.teleport_offset(), 0, "disabled → no scatter at all");
    c.offset_on_teleport_enabled = true;
    c.max_offset_on_teleport = -5;
    assert_eq!(c.teleport_offset(), 0, "a negative radius is not a radius");
}

/// The protection starts when the player enters the world and ends with the first action.
/// Until then aggressive monsters do not notice the player.
#[test]
fn spawn_protection_hides_a_new_arrival_until_they_act() {
    use crate::game_loop::combat::spawn_protection;

    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let npc_oid = NPC_OID + 61;
    add_test_npc(&mut world, npc_oid, 40061, "Monster", 20, 60, 0, 0);

    // Not protected until armed — the monster notices normally.
    assert!(
        ai::perception::notices_target(&world, npc_oid, 3001),
        "an unprotected player is visible to a monster"
    );

    spawn_protection::arm(&mut world, 3001);
    assert!(spawn_protection::is_protected(&world, 3001));
    assert!(
        !ai::perception::notices_target(&world, npc_oid, 3001),
        "a spawn-protected player is ignored by aggressive monsters"
    );

    spawn_protection::on_action_request(&mut world, 1, 3001);
    assert!(!spawn_protection::is_protected(&world, 3001));
    assert!(ai::perception::notices_target(&world, npc_oid, 3001));
}

/// The window is a *ceiling*, not a duration: it also lapses on its own.
#[test]
fn spawn_protection_expires_on_its_own_clock() {
    use crate::game_loop::combat::spawn_protection;
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);

    world.cfg.character.player_spawn_protection = 3;
    spawn_protection::arm(&mut world, 3001);
    assert!(spawn_protection::is_protected(&world, 3001));
    world.tick += 3 * crate::game_loop::time::TICKS_PER_SECOND;
    assert!(
        !spawn_protection::is_protected(&world, 3001),
        "the window closes after PlayerSpawnProtection seconds"
    );
}

#[test]
fn a_zero_spawn_protection_never_arms() {
    use crate::game_loop::combat::spawn_protection;
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    world.cfg.character.player_spawn_protection = 0;
    spawn_protection::arm(&mut world, 3001);
    assert!(!spawn_protection::is_protected(&world, 3001));
}

// ---------------------------------------------------------------------------
// Cluster 3 — what may be enchanted, and what may be augmented
// ---------------------------------------------------------------------------

/// The parse, against the shipped file. The two blacklists are real lists here,
/// not the empty default.
#[test]
fn the_enchant_and_augment_keys_parse_to_the_shipped_values() {
    use crate::model::punishment::IllegalActionPunishment;
    let c = CharacterConfig::load_from(crate::data::DIST_GAME);
    assert!(c.disable_over_enchanting);
    assert!(c.over_enchant_protection);
    assert_eq!(c.over_enchant_punishment, IllegalActionPunishment::Jail);
    assert!(!c.alt_allow_augment_trade);
    assert!(
        c.enchant_black_list.len() >= 19,
        "EnchantBlackList ships a real list, got {}",
        c.enchant_black_list.len()
    );
    assert!(c.enchant_black_list.contains(&7816), "a listed id");
    // The jewels of the grand bosses, and item 8191.
    assert_eq!(
        c.augmentation_black_list,
        [6656, 6657, 6658, 6659, 6660, 6661, 6662, 8191]
    );
    // The lists are searched with a binary search, so they must be sorted.
    assert!(c.enchant_black_list.windows(2).all(|w| w[0] < w[1]));
    assert!(c.augmentation_black_list.windows(2).all(|w| w[0] < w[1]));
}

/// No item is a PvP item, so the attribute is not parsed.
#[test]
fn no_item_on_this_dist_is_pvp_flagged() {
    let dir = format!("{}data/stats/items", crate::data::DIST_GAME);
    let mut scanned = 0usize;
    let mut flagged = Vec::new();
    for entry in std::fs::read_dir(&dir).expect("the dist item directory") {
        let path = entry.expect("a readable entry").path();
        if path.extension().is_none_or(|e| e != "xml") {
            continue;
        }
        scanned += 1;
        let body = std::fs::read_to_string(&path).expect("a readable item file");
        if body.contains("is_pvp") {
            flagged.push(path);
        }
    }
    assert!(scanned > 0, "found no item XML to scan in {dir}");
    assert!(
        flagged.is_empty(),
        "AltAllowAugmentPvPItems is documented as unreachable, but these files \
         declare is_pvp: {flagged:?}"
    );
}

/// The blacklist feeding the enchant check's veto (`binarySearch(...) < 0 &&
/// _enchantable`); the veto itself is covered by `enchant_data`'s validity
/// test.
#[test]
fn the_enchant_blacklist_is_the_shipped_list() {
    let c = CharacterConfig::load_from(crate::data::DIST_GAME);
    assert!(c.enchant_black_list.binary_search(&7816).is_ok());
    assert!(c.enchant_black_list.binary_search(&57).is_err(), "adena");
}

/// The highest enchant level with a chance above zero is 15 in `EnchantItemGroups.xml`, and
/// one more is allowed. Accessories have no group of their own and use the limit of the
/// armor.
#[test]
fn the_over_enchant_ceilings_follow_java() {
    use crate::data::item_data::{TYPE2_ACCESSORY, TYPE2_SHIELD_ARMOR, TYPE2_WEAPON};
    let e = &dist::game_data().enchant;
    assert_eq!(e.max_weapon_enchant, 16, "WEAPON groups, + 1");
    assert_eq!(e.max_armor_enchant, 16, "ARMOR groups, + 1");
    assert_eq!(e.max_accessory_enchant, 16, "falls back to armour, + 1");

    assert_eq!(e.max_enchant_for_type2(TYPE2_WEAPON), Some(16));
    assert_eq!(e.max_enchant_for_type2(TYPE2_SHIELD_ARMOR), Some(16));
    assert_eq!(e.max_enchant_for_type2(TYPE2_ACCESSORY), Some(16));
}

// ---------------------------------------------------------------------------
// Cluster 4 — clan and alliance timers
// ---------------------------------------------------------------------------

#[test]
fn the_clan_and_ally_keys_parse_to_the_shipped_values() {
    let c = CharacterConfig::load_from(crate::data::DIST_GAME);
    assert_eq!(c.alt_clan_join_days, 1, "DaysBeforeJoinAClan");
    assert_eq!(c.alt_clan_create_days, 10, "DaysBeforeCreateAClan");
    assert_eq!(c.alt_clan_dissolve_days, 7, "DaysToPassToDissolveAClan");
    assert_eq!(c.alt_ally_join_days_when_leaved, 1);
    assert_eq!(c.alt_ally_join_days_when_dismissed, 1);
    assert_eq!(c.alt_accept_clan_days_when_dismissed, 1);
    assert_eq!(c.alt_create_ally_days_when_dissolved, 10);
    assert!(
        !c.alt_members_can_withdraw_from_clan_wh,
        "leader-only withdrawal"
    );
    assert!(!c.alt_clan_leader_instant_activation);
    assert!(!c.alt_command_channel_friends);
    assert!(c.life_crystal_needed);
}

#[test]
fn the_clan_dissolve_delay_follows_the_config_and_is_not_seven_days() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let day = crate::game_loop::time::MILLIS_PER_DAY;
    assert_eq!(
        crate::game_loop::clans::clan_dissolve_delay_ms(&world),
        day,
        "the shipped DaysToPassToDissolveAClan is 1, not 7"
    );
    world.cfg.character.alt_clan_dissolve_days = 3;
    assert_eq!(
        crate::game_loop::clans::clan_dissolve_delay_ms(&world),
        3 * day
    );
}

/// The other two clan day-keys, which were also constants.
#[test]
fn the_clan_join_and_create_penalties_follow_their_keys() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let day = crate::game_loop::time::MILLIS_PER_DAY;
    assert_eq!(crate::game_loop::clans::clan_join_penalty_ms(&world), day);
    assert_eq!(
        crate::game_loop::clans::clan_create_cooldown_ms(&world),
        10 * day,
        "DaysBeforeCreateAClan is the one that is not 1"
    );
    world.cfg.character.alt_clan_join_days = 4;
    world.cfg.character.alt_clan_create_days = 2;
    assert_eq!(
        crate::game_loop::clans::clan_join_penalty_ms(&world),
        4 * day
    );
    assert_eq!(
        crate::game_loop::clans::clan_create_cooldown_ms(&world),
        2 * day
    );
}

/// The four alliance penalties have four settings with the same default, so the test
/// changes each one separately.
#[test]
fn each_ally_penalty_type_reads_its_own_key() {
    use crate::game_loop::clans::alliance::ally_penalty_ms;
    use crate::model::clan::{
        ALLY_PENALTY_TYPE_CLAN_DISMISSED, ALLY_PENALTY_TYPE_CLAN_LEAVED,
        ALLY_PENALTY_TYPE_DISMISS_CLAN, ALLY_PENALTY_TYPE_DISSOLVE_ALLY,
    };
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let day = crate::game_loop::time::MILLIS_PER_DAY;

    // Shipped: all four are one day.
    for t in [
        ALLY_PENALTY_TYPE_CLAN_LEAVED,
        ALLY_PENALTY_TYPE_CLAN_DISMISSED,
        ALLY_PENALTY_TYPE_DISMISS_CLAN,
        ALLY_PENALTY_TYPE_DISSOLVE_ALLY,
    ] {
        assert_eq!(ally_penalty_ms(&world, t), day, "penalty type {t}");
    }

    // Move each key to a distinct value and check the fan-out is one-to-one.
    world.cfg.character.alt_ally_join_days_when_leaved = 2;
    world.cfg.character.alt_ally_join_days_when_dismissed = 3;
    world.cfg.character.alt_accept_clan_days_when_dismissed = 4;
    world.cfg.character.alt_create_ally_days_when_dissolved = 5;
    assert_eq!(
        ally_penalty_ms(&world, ALLY_PENALTY_TYPE_CLAN_LEAVED),
        2 * day,
        "DaysBeforeJoinAllyWhenLeaved"
    );
    assert_eq!(
        ally_penalty_ms(&world, ALLY_PENALTY_TYPE_CLAN_DISMISSED),
        3 * day,
        "DaysBeforeJoinAllyWhenDismissed"
    );
    assert_eq!(
        ally_penalty_ms(&world, ALLY_PENALTY_TYPE_DISMISS_CLAN),
        4 * day,
        "DaysBeforeAcceptNewClanWhenDismissed"
    );
    assert_eq!(
        ally_penalty_ms(&world, ALLY_PENALTY_TYPE_DISSOLVE_ALLY),
        5 * day,
        "DaysBeforeCreateNewAllyWhenDissolved"
    );
}

/// Only the item with too high an enchant level is destroyed, not another one with the same
/// id.
#[test]
fn the_over_enchant_sweep_destroys_only_the_offending_instance() {
    use crate::model::inventory::Inventory;

    let (mut world, _db_rx, _link_rx) = combat_test_world();
    world.data.item_data = dist::items_owned();
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);

    // The test data has no enchant groups, so the limit is set directly.
    const SWORD: i32 = 2; // Long Sword
    let ceiling = 29;
    world.data.enchant.max_weapon_enchant = ceiling;

    {
        let World { data, objects, .. } = &mut world;
        let inv = objects
            .get_component_mut::<Inventory>(&3001)
            .expect("inventory");
        inv.add_item(&data.item_data, 9_000_001, SWORD, 1);
        inv.add_item(&data.item_data, 9_000_002, SWORD, 1);
    }
    // Push exactly one of the two past the ceiling.
    world
        .objects
        .get_component_mut::<Inventory>(&3001)
        .expect("inventory")
        .set_enchant_level(9_000_001, ceiling + 1);

    crate::game_loop::items::enchant::over_enchant_sweep(&mut world, 3001);

    let inv = world
        .objects
        .get_component::<Inventory>(&3001)
        .expect("inventory");
    assert!(
        inv.by_object_id(9_000_001).is_none(),
        "the over-enchanted sword is destroyed"
    );
    assert!(
        inv.by_object_id(9_000_002).is_some(),
        "its plain duplicate — same item id — must survive"
    );
}

// ---------------------------------------------------------------------------
// Cluster 5 — interruption and fake death
// ---------------------------------------------------------------------------

/// `AltGameCancelByHit` is a text that names what a hit can interrupt.
#[test]
fn the_interruption_keys_parse_to_the_shipped_values() {
    let c = CharacterConfig::load_from(crate::data::DIST_GAME);
    assert!(c.alt_game_cancel_cast, "`cast` enables the cast branch");
    assert!(c.alt_game_stun_break, "always lets a hit break a stun");
    assert_eq!(c.effect_tick_ratio_ms, 666);
}

#[test]
fn a_cast_is_only_interruptible_while_the_cast_branch_is_on() {
    use crate::model::formulas::progression::calc_atk_break;
    // A roll of 0 breaks whenever the branch applies at all.
    assert!(
        calc_atk_break(100.0, 1.0, 0, 0.0, 1.0, true),
        "with the branch on, a low roll interrupts"
    );
    assert!(
        !calc_atk_break(100.0, 1.0, 0, 0.0, 1.0, false),
        "with it off, `init <= 0` refuses outright — even on a roll of 0"
    );
}

/// `EffectTickRatio` sets both the DoT cadence and the per-tick amount, so
/// halving it halves the interval and the damage together.
#[test]
fn the_effect_tick_ratio_drives_both_cadence_and_amount() {
    use crate::game_loop::skills::effects::{dot_interval_ticks, dot_tick_damage};
    // Curse Poison lvl 1: power 11, ticks 5 → every 5 × 666 ms for ~36.6.
    assert_eq!(
        dot_interval_ticks(5, 666),
        33,
        "3330 ms in 100 ms game ticks"
    );
    assert!((dot_tick_damage(11.0, 5, 666) - 36.63).abs() < 0.01);
    // Halved ratio → halved both.
    assert_eq!(dot_interval_ticks(5, 333), 16);
    assert!((dot_tick_damage(11.0, 5, 333) - 18.315).abs() < 0.01);
    // Guards.
    assert_eq!(dot_interval_ticks(0, 666), 0, "no ticks, no schedule");
    assert_eq!(dot_interval_ticks(5, 0), 0, "a zero ratio suppresses it");
}

// ---------------------------------------------------------------------------
// `World::roll` takes `&self`
// ---------------------------------------------------------------------------

/// A roll must be possible while something is borrowed from the world. What matters here is
/// that this compiles.
#[test]
fn a_roll_coexists_with_a_live_read_borrow_of_the_world() {
    // Note there is no `mut` here: the whole body rolls twice through a shared
    // reference, which would not have compiled before.
    let (world, _db_rx, _link_rx) = combat_test_world();
    world.force_rolls([3, 7]);

    // The borrowed slice stays in use through all the branches of the match.
    let picked = match world.npcs_with_id(40001) {
        [] => world.roll(10),
        live => live.len() as i32 + world.roll(10),
    };
    assert_eq!(picked, 3, "the forced roll came through the shared borrow");

    // The same for a nested read: `data` borrowed while rolling.
    let template = world.data.npc_data.get(40001);
    let bonus = if template.is_some() {
        world.roll(10)
    } else {
        0
    };
    assert_eq!(bonus, 7);
}

// ---------------------------------------------------------------------------
// Cluster 6 — cooldowns and what survives a session
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Cluster 7 — character creation, and what a kill drops in your lap
// ---------------------------------------------------------------------------

#[test]
fn the_creation_and_loot_keys_parse_to_the_shipped_values() {
    let c = CharacterConfig::load_from(crate::data::DIST_GAME);
    assert!(
        c.forbidden_names.contains(&"annou".to_string()),
        "the announcement lookalikes ship: {:?}",
        c.forbidden_names
    );
    assert!(!c.auto_loot_herbs, "herbs fall to the ground here");
    assert!(
        !c.auto_loot_item_ids.contains(&57),
        "the list ships as `0`, which is not an item id"
    );
}

/// `AutoLoot` does not apply to herbs. Only `AutoLootHerbs` picks them up.
#[test]
fn herbs_are_excluded_from_ordinary_auto_loot() {
    use crate::game_loop::combat::death::auto_loots_for_test as auto_loots;

    let (mut world, _db_rx, _link_rx) = combat_test_world();
    const HERB: i32 = 8_600;
    const PLAIN: i32 = 8_601;
    for (id, herb) in [(HERB, true), (PLAIN, false)] {
        let mut t = crate::data::item_data::template::ItemTemplate::default();
        t.item_id = id;
        t.ex_immediate_effect = herb;
        world.data.item_data.insert_for_test(t);
    }

    // The shipped pair: auto-loot on, herbs off.
    world.cfg.character.auto_loot = true;
    world.cfg.character.auto_loot_herbs = false;
    assert!(
        auto_loots(&world, PLAIN, false),
        "an ordinary drop is looted"
    );
    assert!(
        !auto_loots(&world, HERB, false),
        "a herb is not — AutoLoot does not reach it"
    );

    // Only its own key can.
    world.cfg.character.auto_loot_herbs = true;
    assert!(auto_loots(&world, HERB, false), "AutoLootHerbs picks it up");

    // …and with ordinary auto-loot off, the herb key still governs herbs.
    world.cfg.character.auto_loot = false;
    assert!(auto_loots(&world, HERB, false));
    assert!(!auto_loots(&world, PLAIN, false));
}

#[test]
fn the_auto_loot_id_list_overrides_every_other_flag() {
    use crate::game_loop::combat::death::auto_loots_for_test as auto_loots;
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    const HERB: i32 = 8_602;
    let mut t = crate::data::item_data::template::ItemTemplate::default();
    t.item_id = HERB;
    t.ex_immediate_effect = true;
    world.data.item_data.insert_for_test(t);

    world.cfg.character.auto_loot = false;
    world.cfg.character.auto_loot_raids = false;
    world.cfg.character.auto_loot_herbs = false;
    assert!(!auto_loots(&world, HERB, false), "everything off");
    world.cfg.character.auto_loot_item_ids.insert(HERB);
    assert!(
        auto_loots(&world, HERB, true),
        "the id list wins even for a herb on a raid"
    );
}

/// `ForbiddenNames` rejects a name *containing* a listed substring, not one
/// equal to it — the list is announcement lookalikes, so it is about what the
/// name reads as in chat.
#[test]
fn forbidden_names_are_matched_as_substrings() {
    let c = CharacterConfig::load_from(crate::data::DIST_GAME);
    let rejected = |name: &str| {
        let lowered = name.to_ascii_lowercase();
        c.forbidden_names
            .iter()
            .any(|b| lowered.contains(b.as_str()))
    };
    assert!(rejected("annou"), "the bare word");
    assert!(rejected("xxAnnouncexx"), "embedded, and case-insensitive");
    assert!(!rejected("Legolas"), "an ordinary name is fine");
    assert!(
        !rejected("anno"),
        "a prefix of a listed word is not a match"
    );
}

/// The refusal has reason 4, which means an incorrect name.
#[test]
fn character_create_refuses_a_forbidden_name() {
    use crate::game_loop::client::lobby::handle_character_create;
    use crate::network::server_packets::opcodes;

    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let (out_tx, mut out_rx) = tokio::sync::mpsc::unbounded_channel();
    let s = lobby_session(9, out_tx, "acct", vec![]);
    world.clients.insert(9, ClientSession::InLobby(s));
    world.cfg.character.forbidden_names = vec!["annou".to_string()];

    // `CharCreateFail` is the only thing this path can answer with.
    handle_character_create(&mut world, 9, &character_create_body("xxAnnouxx", 0));
    let refusal = drain(&mut out_rx);
    let fails: Vec<u8> = refusal
        .iter()
        .filter(|p| p[0] == opcodes::CHAR_CREATE_FAIL)
        .map(|p| p[1])
        .collect();
    assert_eq!(
        fails,
        vec![4],
        "a forbidden substring is REASON_INCORRECT_NAME, not a length error"
    );
}

// ---------------------------------------------------------------------------
// Cluster 8 — subclasses, and what may be learned
// ---------------------------------------------------------------------------

#[test]
fn the_subclass_keys_parse_to_the_shipped_values() {
    let c = CharacterConfig::load_from(crate::data::DIST_GAME);
    assert_eq!(c.base_subclass_level, 40);
    assert_eq!(c.max_subclass_level, 80);
    assert!(!c.alt_game_subclass_everywhere);
}

/// A subclass stops at `MaxSubclassLevel`. The limit is on the exp: one point less than
/// level 81 needs keeps the character at level 80.
#[test]
fn a_subclass_stops_at_its_own_ceiling_and_the_base_class_does_not() {
    let (mut world, _db_rx, _link_rx) = combat_test_world();
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    let table_max = world.data.experience.max_level as i32;
    assert!(table_max >= 5, "the fixture table needs room for both caps");

    // Cap the subclass two levels under the table so the two cases differ.
    let sub_cap = table_max - 3;
    world.cfg.character.max_subclass_level = sub_cap;

    let level_after_flood = |world: &mut World, class_index: i32| {
        {
            let p = world
                .objects
                .get_component_mut::<Player>(&3001)
                .expect("player");
            p.class_index = class_index;
            p.level = 1;
            p.exp = 0;
        }
        crate::game_loop::death::add_exp_and_sp(world, 3001, 1e18, 0.0);
        world
            .objects
            .get_component::<Player>(&3001)
            .expect("player")
            .level
    };

    assert_eq!(
        level_after_flood(&mut world, 1),
        sub_cap,
        "a subclass stops on MaxSubclassLevel — not one short of it"
    );
    assert_eq!(
        level_after_flood(&mut world, 0),
        table_max - 1,
        "the base class is unaffected and still reaches the table's own cap"
    );
}

// ---------------------------------------------------------------------------
// Cluster 9 — the last of Player.ini
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// `MaximumPlayerLevel` — the level cap (docs/SCOPE.md, "The level cap")
// ---------------------------------------------------------------------------

/// The level limit depends on the experience table, so the real one is loaded.
fn capped_world() -> (World, db::CmdRx, UnboundedReceiver<LoginLinkCommand>) {
    let (mut world, db, l) = combat_test_world();
    world.data.experience = crate::data::ExperienceData::load_from(crate::data::DIST_GAME);
    (world, db, l)
}

/// The field holds the first level that cannot be reached, so a setting of 80 is stored as
/// 81.
#[test]
fn maximum_player_level_is_stored_incremented_as_java_stores_it() {
    let c = CharacterConfig::load_from(crate::data::DIST_GAME);
    assert_eq!(
        c.maximum_player_level, 81,
        "`MaximumPlayerLevel = 80` in Player.ini, plus Java's `++`"
    );
}

/// The exp stops one point below what level 81 needs.
#[test]
fn a_character_stops_at_the_interlude_cap_of_80() {
    let (mut world, _db, _l) = capped_world();
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);

    crate::game_loop::death::add_exp_and_sp(&mut world, 3001, 1e18, 0.0);

    let p = world
        .objects
        .get_component::<Player>(&3001)
        .expect("player");
    assert_eq!(p.level, 80, "the chronicle's cap, not the table's 85");
    assert_eq!(
        p.exp,
        world.data.experience.exp_for_level(81) - 1,
        "`getExpForLevel(MAX_LEVEL) - 1` — one point short of the row above"
    );
}

/// `PlayerStat.setLevel` clamps at `MAX_LEVEL - 1` for everyone who sets a
/// level outright — the community board, the subclass swap, `//set_level`.
/// The exp cap cannot catch those: they never go through `addExp`.
#[test]
fn setting_a_level_outright_is_clamped_to_the_cap() {
    let (mut world, _db, _l) = capped_world();
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);

    crate::game_loop::death::set_level(&mut world, 3001, 99);
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&3001)
            .expect("player")
            .level,
        80
    );

    crate::game_loop::death::set_level(&mut world, 3001, -5);
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&3001)
            .expect("player")
            .level,
        1
    );
}

#[test]
fn the_subclass_ceiling_sits_under_the_main_cap() {
    let (mut world, _db, _l) = capped_world();
    let _rx = ingame_caster(&mut world, 1, 3001, 0, 0);
    assert_eq!(world.cfg.character.max_subclass_level, 80);
    // Lower it so the two answers differ at all: shipped, both are 80.
    world.cfg.character.max_subclass_level = 75;
    {
        let p = world
            .objects
            .get_component_mut::<Player>(&3001)
            .expect("player");
        p.class_index = 1;
    }

    crate::game_loop::death::add_exp_and_sp(&mut world, 3001, 1e18, 0.0);
    assert_eq!(
        world
            .objects
            .get_component::<Player>(&3001)
            .expect("player")
            .level,
        75
    );
}
