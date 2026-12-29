//! Tests of the item data.

use super::kinds::{ActionType, CrystalType, EtcItemType, ItemHandler, ItemKind};
use super::template::{ItemTemplate, TradeFlags};
use super::*;

use crate::data::dist;

#[test]
fn loads_short_sword_and_adena() {
    let data = dist::items();
    let sword = data.get(1).expect("item 1 (Short Sword)");
    assert_eq!(sword.name, "Short Sword");
    assert_eq!(sword.kind, ItemKind::Weapon);
    assert_eq!(sword.body_part, SLOT_R_HAND);
    assert!(sword.is_equipable());
    // A weapon without a grade never gives a penalty.
    assert_eq!(sword.crystal_type, CrystalType::None);
    assert_eq!(sword.crystal_type.level(), 0);

    // Short Bow (13) uses MP and reaches 500. Wooden Arrow (17) fits it, because neither
    // has a grade.
    let bow = data.get(13).expect("Short Bow 13");
    assert_eq!(bow.mp_consume, 1, "a bow spends MP per shot");
    assert_eq!(bow.crystal_type, CrystalType::None);
    let arrow = data.get(17).expect("Wooden Arrow 17");
    assert_eq!(arrow.etc_item_type, EtcItemType::Arrow);
    assert_eq!(
        arrow.crystal_type,
        CrystalType::None,
        "matches the no-grade bow"
    );
    // A melee weapon spends nothing.
    assert_eq!(data.get(2).map(|t| t.mp_consume), Some(0));

    // A pole reaches further than a sword. Both hit within 120 degrees.
    let polearm = data.get(15).expect("polearm 15");
    assert_eq!((polearm.attack_radius, polearm.attack_angle), (66, 120));
    assert_eq!((sword.attack_radius, sword.attack_angle), (40, 120));

    // A Scroll of Escape is cast for 20 seconds, while a Healing Potion works at once. Both
    // are used up.
    let soe = data.get(736).expect("Scroll of Escape 736");
    assert!(!soe.immediate_effect, "SoE must take the cast branch");
    assert!(!soe.ex_immediate_effect);
    assert_eq!(soe.default_action, ActionType::SkillReduce);
    assert_eq!(soe.item_skills, vec![(2013, 1)]);
    let potion = data.get(1060).expect("Healing Potion 1060");
    assert!(potion.immediate_effect, "potions stay instant");
    assert_eq!(potion.default_action, ActionType::SkillReduce);
    // Packages open at once.
    let pack = data.get(5134).expect("soulshot package 5134");
    assert!(pack.immediate_effect);
    assert_eq!(pack.default_action, ActionType::Capsule);

    // A graded item parses its <set name="crystal_type"/>.
    let boots = data.get(40).expect("item 40 (Leather Boots)");
    assert_eq!(boots.crystal_type, CrystalType::D);
    assert_eq!(boots.crystal_type.level(), 1);

    let adena = data.get(ADENA_ID).expect("adena");
    assert!(adena.is_stackable);
    assert_eq!(adena.type2, TYPE2_MONEY);
    assert!(!adena.is_equipable());

    // The soulshot for grade D (1463) has a skill for its effect, and a weapon with a grade
    // says how many shots it uses.
    let soulshot = data.get(1463).expect("item 1463 (Soulshot D)");
    assert_eq!(soulshot.handler, ItemHandler::SoulShots);
    assert!(soulshot.item_skills.iter().any(|&(id, _)| id == 2150));
    assert_eq!(soulshot.crystal_type, CrystalType::D);
    // Some real weapon must declare soulshots/spiritshots.
    assert!(
        data.weapon_shots.values().any(|&(ss, _)| ss > 0),
        "a weapon declares a soulshot count"
    );
    assert!(
        data.weapon_shots.values().any(|&(_, sps)| sps > 0),
        "a weapon declares a spiritshot count"
    );

    assert!(data.by_id.len() > 5000);
}

#[test]
#[ignore = "pure-interlude"]
fn parses_extractable_pack_handler_and_capsules() {
    let data = dist::items();
    let pack = data
        .get(15195)
        .expect("item 15195 (Mage Class Equipment Set, 10-day)");
    assert_eq!(pack.handler, ItemHandler::ExtractableItems);
    assert_eq!(pack.extractable_count_min, 0);
    assert_eq!(pack.extractable_count_max, 0);
    assert_eq!(pack.capsuled_items.len(), 9);
    let robe = pack
        .capsuled_items
        .iter()
        .find(|c| c.item_id == 15230)
        .expect("Dark Crystal Robe pack entry");
    assert_eq!(robe.min, 1);
    assert_eq!(robe.max, 1);
    assert_eq!(robe.chance, 100_000); // chance="100" -> (100.0 * 1000) as i32

    let box_item = data
        .get(23762)
        .expect("item 23762 (High-grade Elixir Pack)");
    assert_eq!(box_item.extractable_count_min, 1);
    assert_eq!(box_item.extractable_count_max, 1);
}

/// A shadow item (8821) cannot be traded, dropped or sold and lasts 90 minutes. A normal
/// item allows everything.
#[test]
fn parses_bound_item_trade_flags() {
    let data = dist::items();
    let bound = data
        .get(8821)
        .expect("item 8821 (Shadow Item: Two Handed Sword)");
    assert!(!bound.is_dropable(), "is_dropable=false in the XML");
    assert!(!bound.is_tradable(), "is_tradable=false in the XML");
    assert!(!bound.is_sellable, "is_sellable=false in the XML");
    assert_eq!(bound.duration, 90, "duration=90 (minutes of mana)");
    assert!(!bound.is_time_limited(), "shadow items carry no `time`");
    // Storing and destroying stay available: a private warehouse takes
    // untradable items, and nothing marks the item undestroyable.
    assert!(bound.is_depositable(true), "a private warehouse takes it");
    assert!(!bound.is_depositable(false), "the clan warehouse does not");
    assert!(bound.is_destroyable(), "it can still be deleted");

    // The item has none of these tags, so everything is allowed.
    let sword = data.get(1).expect("item 1 (Short Sword)");
    assert!(sword.is_dropable());
    assert!(sword.is_tradable());
    assert!(sword.is_destroyable());
    assert!(sword.is_depositable(false));
    assert!(!sword.is_time_limited());

    // Quest items can never be put into a warehouse.
    let quest = data
        .all()
        .find(|t| t.is_quest_item)
        .expect("at least one quest item");
    assert!(
        !quest.is_depositable(true),
        "quest items stay out of the WH"
    );
}

#[test]
fn parses_item_icons_with_fallback() {
    let data = dist::items();
    // Adena carries an explicit `<set name="icon">`.
    assert_eq!(data.icon(57), "icon.etc_adena_i00");
    // An unknown item gets the question mark.
    assert_eq!(data.icon(-1), "icon.etc_question_mark_i00");
    assert!(
        data.all().any(|i| i.item_id == 57),
        "adena is in the catalog"
    );
}

#[test]
fn parses_weapon_and_armor_stats() {
    let data = dist::items();

    // Short Sword (item 1): pAtk/mAtk/rCrit/pAtkSpd + range/random-damage.
    let sword = data.item_stats(1).expect("item 1 <stats>");
    let get = |s: Stat| {
        sword
            .bonuses
            .iter()
            .find(|(st, _)| *st == s)
            .map(|(_, v)| *v)
    };
    assert_eq!(get(Stat::PhysicalAttack), Some(8.0));
    assert_eq!(get(Stat::MagicalAttack), Some(6.0));
    assert_eq!(get(Stat::CriticalRate), Some(8.0));
    assert_eq!(get(Stat::PhysicalAttackSpeed), Some(379.0));
    assert_eq!(sword.atk_range, Some(40)); // pAtkRange (not a Stat)
    assert_eq!(sword.random_damage, Some(10)); // randomDamage (not a Stat)

    // Leather Boots (item 40): a single pDef contribution.
    let boots = data.item_stats(40).expect("item 40 <stats>");
    assert_eq!(boots.bonuses, vec![(Stat::PhysicalDefence, 19.0)]);

    // Hoplon (628), a shield. Its defence and block rate have their own fields, and its
    // evasion is a normal bonus.
    let hoplon = data.item_stats(628).expect("item 628 <stats>");
    assert_eq!(hoplon.shield_def, Some(128));
    assert_eq!(hoplon.shield_rate, Some(20));
    assert_eq!(
        hoplon
            .bonuses
            .iter()
            .find(|(s, _)| *s == Stat::EvasionRate)
            .map(|(_, v)| *v),
        Some(-8.0)
    );

    // Stackable/etc items with no <stats> have no side-map entry.
    assert!(data.item_stats(ADENA_ID).is_none());
}

mod for_test_is_faithful {
    use super::*;

    /// The small test files leave these fields out. This checks that `for_test()` gives
    /// them the same values as the real files do.
    #[test]
    fn dropped_fields_match_the_base() {
        let t = ItemTemplate::for_test();
        assert_eq!(t.trade_flags, TradeFlags::default());
        assert_eq!(t.time, -1);
        assert_eq!(t.duration, -1);
        assert!(!t.immediate_effect);
        assert!(!t.ex_immediate_effect);
        assert_eq!(t.default_action, ActionType::Other);
        assert_eq!(t.weight, 0);
        assert!(!t.is_infinite);
        assert_eq!(t.type1, 0);
        assert_eq!(t.type2, 0);
        assert!(t.is_sellable);
        assert!(!t.is_freightable);
        assert_eq!(t.price, 0);
        assert_eq!(t.handler, ItemHandler::None);
        assert_eq!(t.crystal_type, CrystalType::None);
        assert_eq!(t.crystal_count, 0);
        assert_eq!(t.attack_radius, 40);
        assert_eq!(t.attack_angle, 0);
        assert_eq!(t.mp_consume, 0);
        assert_eq!(t.reduced_mp_consume, 0);
        assert_eq!(t.reduced_mp_consume_chance, 0);
        assert!(t.capsuled_items.is_empty());
        assert_eq!(t.extractable_count_min, 0);
        assert_eq!(t.extractable_count_max, 0);
        assert!(t.item_skills.is_empty());
        assert_eq!(t.etc_item_type, EtcItemType::Other);
        assert!(!t.enchant_enabled);
        assert!(!t.is_magic_weapon);
    }
}
