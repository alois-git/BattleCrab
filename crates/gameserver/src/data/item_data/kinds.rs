//! The kinds of items: armor, weapon and other types, the grade, and what using an item
//! does.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum ItemKind {
    Weapon,
    Armor,
    /// The default: most items are `EtcItem`, and it is the harmless choice for
    /// a template built field-by-field in a test.
    #[default]
    Etc,
}

/// The type of an armor (`armor_type`). Some passive skills only work with certain types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum ArmorType {
    #[default]
    None,
    Light,
    Heavy,
    Magic,
    Sigil,
    Shield,
}

impl ArmorType {
    /// One bit per type, so that a condition can list several.
    pub const fn mask_bit(self) -> u8 {
        match self {
            ArmorType::None => 1,
            ArmorType::Light => 2,
            ArmorType::Heavy => 4,
            ArmorType::Magic => 8,
            ArmorType::Sigil => 16,
            ArmorType::Shield => 32,
        }
    }

    /// Reads the type from its name. Unknown names give `None`.
    pub fn from_name(name: &str) -> Self {
        match name.to_ascii_uppercase().as_str() {
            "LIGHT" => ArmorType::Light,
            "HEAVY" => ArmorType::Heavy,
            "MAGIC" => ArmorType::Magic,
            "SIGIL" => ArmorType::Sigil,
            "SHIELD" => ArmorType::Shield,
            _ => ArmorType::None,
        }
    }
}

/// The type of a weapon (`weapon_type`). Some skill effects only work with certain weapons,
/// such as Weapon Mastery (249), which slows casting with a bow or a pole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum WeaponType {
    /// No weapon, or a kind that no `<weaponType>` condition means. Bare hands count as
    /// this.
    #[default]
    None,
    Sword,
    Blunt,
    Dagger,
    Bow,
    Crossbow,
    Pole,
    Fist,
    Dual,
    DualBlunt,
    DualDagger,
    DualFist,
    Rapier,
    AncientSword,
    TwoHandCrossbow,
    FishingRod,
}

impl WeaponType {
    /// The single-type mask bit; `None` is 0 so it never intersects any
    /// `<weaponType>` condition mask (a bare hand can't satisfy "BOW or POLE").
    pub const fn mask_bit(self) -> u32 {
        match self {
            WeaponType::None => 0,
            WeaponType::Sword => 1 << 0,
            WeaponType::Blunt => 1 << 1,
            WeaponType::Dagger => 1 << 2,
            WeaponType::Bow => 1 << 3,
            WeaponType::Crossbow => 1 << 4,
            WeaponType::Pole => 1 << 5,
            WeaponType::Fist => 1 << 6,
            WeaponType::Dual => 1 << 7,
            WeaponType::DualBlunt => 1 << 8,
            WeaponType::DualDagger => 1 << 9,
            WeaponType::DualFist => 1 << 10,
            WeaponType::Rapier => 1 << 11,
            WeaponType::AncientSword => 1 << 12,
            WeaponType::TwoHandCrossbow => 1 << 13,
            WeaponType::FishingRod => 1 << 14,
        }
    }

    /// Reads the type from its name. Unknown names give `None`.
    pub fn from_name(name: &str) -> Self {
        match name.to_ascii_uppercase().as_str() {
            "SWORD" => WeaponType::Sword,
            "BLUNT" => WeaponType::Blunt,
            "DAGGER" => WeaponType::Dagger,
            "BOW" => WeaponType::Bow,
            "CROSSBOW" => WeaponType::Crossbow,
            "POLE" => WeaponType::Pole,
            "FIST" => WeaponType::Fist,
            "DUAL" => WeaponType::Dual,
            "DUALBLUNT" => WeaponType::DualBlunt,
            "DUALDAGGER" => WeaponType::DualDagger,
            "DUALFIST" => WeaponType::DualFist,
            "RAPIER" => WeaponType::Rapier,
            "ANCIENTSWORD" => WeaponType::AncientSword,
            "TWOHANDCROSSBOW" => WeaponType::TwoHandCrossbow,
            "FISHINGROD" => WeaponType::FishingRod,
            _ => WeaponType::None,
        }
    }
}

/// The grade of an item (`crystal_type`). `level()` is compared with the character's
/// expertise to find the grade penalty.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]

pub enum CrystalType {
    #[default]
    None,
    D,
    C,
    B,
    A,
    S,
    S80,
    S84,
    R,
    R95,
    R99,
    Event,
}

impl CrystalType {
    /// Counts S80 and S84 as S, and R95 and R99 as R, so that shots fit all weapons of a
    /// grade. Nothing changes up to grade S.
    pub fn plus(self) -> CrystalType {
        match self {
            CrystalType::S80 | CrystalType::S84 => CrystalType::S,
            CrystalType::R95 | CrystalType::R99 => CrystalType::R,
            other => other,
        }
    }

    /// The number of the grade: 0 for none, 1 for D, up to 5 for S.
    pub fn level(self) -> i32 {
        match self {
            CrystalType::None => 0,
            CrystalType::D => 1,
            CrystalType::C => 2,
            CrystalType::B => 3,
            CrystalType::A => 4,
            CrystalType::S => 5,
            CrystalType::S80 => 6,
            CrystalType::S84 => 7,
            CrystalType::R => 8,
            CrystalType::R95 => 9,
            CrystalType::R99 => 10,
            CrystalType::Event => 11,
        }
    }

    /// The crystals that each enchant level adds to an armor or accessory.
    pub fn crystal_enchant_bonus_armor(self) -> i32 {
        match self {
            CrystalType::D => 11,
            CrystalType::C => 6,
            CrystalType::B => 11,
            CrystalType::A => 20,
            CrystalType::S => 25,
            _ => 0,
        }
    }

    /// The crystals that each enchant level adds to a weapon. 0 above grade S.
    pub fn crystal_enchant_bonus_weapon(self) -> i32 {
        match self {
            CrystalType::D => 90,
            CrystalType::C => 45,
            CrystalType::B => 67,
            CrystalType::A => 145,
            CrystalType::S => 250,
            _ => 0,
        }
    }

    /// The crystal item that breaking an item of this grade gives, from 1458 (D) to 1462
    /// (S). `None` if there is none.
    pub fn crystal_item_id(self) -> Option<i32> {
        Some(match self {
            CrystalType::D => 1458,
            CrystalType::C => 1459,
            CrystalType::B => 1460,
            CrystalType::A => 1461,
            CrystalType::S | CrystalType::S80 | CrystalType::S84 => 1462,
            _ => return None,
        })
    }

    /// The level of the skill Crystallize (248) needed to break an item of this grade: 1
    /// for D up to 5 for S.
    pub fn required_crystallize_level(self) -> i32 {
        self.plus().level().min(5)
    }

    /// Reads the setting `MaxEquipableItemGrade`. Unlike in [`Self::from_name`], an unknown
    /// name gives the highest grade, because "no grade" would empty all shops.
    pub fn from_config_name(name: &str) -> Self {
        match name.trim().to_ascii_uppercase().as_str() {
            "NONE" => CrystalType::None,
            "D" => CrystalType::D,
            "C" => CrystalType::C,
            "B" => CrystalType::B,
            "A" => CrystalType::A,
            "S" => CrystalType::S,
            "S80" => CrystalType::S80,
            "S84" => CrystalType::S84,
            "R" => CrystalType::R,
            "R95" => CrystalType::R95,
            "R99" => CrystalType::R99,
            "EVENT" => CrystalType::Event,
            other => {
                tracing::warn!(
                    "MaxEquipableItemGrade: unknown crystal type {other:?}; using EVENT (no filter)"
                );
                CrystalType::Event
            }
        }
    }

    pub(crate) fn from_name(name: Option<&str>) -> Self {
        match name.map(|s| s.to_ascii_uppercase()).as_deref() {
            Some("D") => CrystalType::D,
            Some("C") => CrystalType::C,
            Some("B") => CrystalType::B,
            Some("A") => CrystalType::A,
            Some("S") => CrystalType::S,
            Some("S80") => CrystalType::S80,
            Some("S84") => CrystalType::S84,
            Some("R") => CrystalType::R,
            Some("R95") => CrystalType::R95,
            Some("R99") => CrystalType::R99,
            Some("EVENT") => CrystalType::Event,
            _ => CrystalType::None,
        }
    }
}

/// What using the item does (`handler`). `game_loop::items::use_etc_item` has the code for
/// each. Using an item with an unknown handler does nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum ItemHandler {
    #[default]
    None,
    ExtractableItems,
    /// Casts the skills of the item, such as a potion or a scroll.
    ItemSkills,
    /// Sows a manor seed on a monster.
    Seed,
    /// Charges the weapon for normal attacks.
    SoulShots,
    /// Charges the weapon for magic. The damage is doubled.
    SpiritShot,
    /// Charges the weapon for magic. The damage is four times as high.
    BlessedSpiritShot,
    /// Opens the enchant window for the scroll.
    EnchantScrolls,
    /// Adds the recipe to the player's recipe book.
    Recipes,
    /// The shots of a pet or servitor, used by hand or automatically when it attacks or
    /// casts (`servitor::use_beast_shot`).
    BeastSoulShot,
    BeastSpiritShot,
    /// Charges the fishing rod during fishing, which makes catching the fish more likely.
    FishShots,
    /// A pet collar. Checks that a pet may be summoned, remembers the item, then casts its
    /// skills.
    SummonItems,
    CharmOfCourage,
    /// Opens a book (`data/html/help/<itemId>.htm`). It is not used up.
    Book,
    /// Rolls a die (4625 to 4628).
    RollingDice,
    /// Posts a mercenary. The player must stand in the grounds of their own castle and is
    /// asked first. The mercenary then guards exactly this place.
    MercTicket,
    /// Food from the player's own inventory, for the animal they are riding. A pet that
    /// eats from its own inventory uses `RequestPetUseItem`.
    PetFood,
    /// Opens the record of the Seven Signs (5707).
    SevenSignsRecord,
    /// Harvests the crop from the corpse of a sown monster (5125).
    Harvester,
    /// Feeds a beast of the Beast Farm with Golden Spice (6643) or Crystal Spice (6644).
    BeastSpice,
}

impl ItemHandler {
    /// Whether the item is a soulshot.
    pub fn is_soulshot(self) -> bool {
        matches!(self, ItemHandler::SoulShots | ItemHandler::BeastSoulShot)
    }

    /// Whether the item is a spiritshot, blessed or not.
    pub fn is_spiritshot(self) -> bool {
        matches!(
            self,
            ItemHandler::SpiritShot | ItemHandler::BlessedSpiritShot | ItemHandler::BeastSpiritShot
        )
    }

    /// Whether the item is a fishing shot.
    pub fn is_fishshot(self) -> bool {
        matches!(self, ItemHandler::FishShots)
    }
}

/// The item's `default_action`, as far as something depends on it. Everything else is
/// [`ActionType::Other`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum ActionType {
    #[default]
    Other,
    Capsule,
    SkillReduce,
    /// Shots of a pet or servitor, taken from the owner's inventory before it attacks.
    SummonSoulshot,
    SummonSpiritshot,
}

impl ActionType {
    pub fn from_name(name: Option<&str>) -> Self {
        match name {
            Some("CAPSULE") => ActionType::Capsule,
            Some("SKILL_REDUCE") => ActionType::SkillReduce,
            Some("SUMMON_SOULSHOT") => ActionType::SummonSoulshot,
            Some("SUMMON_SPIRITSHOT") => ActionType::SummonSpiritshot,
            _ => ActionType::Other,
        }
    }
}

/// The item's `etcitem_type`, as far as something depends on it: enchant scrolls,
/// ammunition, bait, and the types with their own quest reward rate. Everything else is
/// [`EtcItemType::Other`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum EtcItemType {
    #[default]
    Other,
    /// Arrows and bolts. They must have the grade of the weapon and are put into the left
    /// hand automatically.
    Arrow,
    Bolt,
    /// Bait for fishing, held in the left hand with a fishing rod.
    Lure,
    /// A ticket for posting a mercenary. Its price is multiplied by `RateSiegeGuardsPrice`.
    CastleGuard,
    ScrlEnchantWp,
    ScrlEnchantAm,
    BlessScrlEnchantWp,
    BlessScrlEnchantAm,
    /// No item has this type.
    ScrlIncEnchantPropWp,
    ScrlIncEnchantPropAm,
    /// A safe enchant scroll. No item has this type.
    AncientCrystalEnchantWp,
    AncientCrystalEnchantAm,
    /// These kinds only matter for the rates of quest rewards
    /// (`UseQuestRewardMultipliers`).
    Potion,
    Scroll,
    Recipe,
    Material,
}

impl EtcItemType {
    pub(super) fn from_name(name: Option<&str>) -> Self {
        match name {
            Some("ARROW") => EtcItemType::Arrow,
            Some("BOLT") => EtcItemType::Bolt,
            Some("LURE") => EtcItemType::Lure,
            Some("CASTLE_GUARD") => EtcItemType::CastleGuard,
            Some("SCRL_ENCHANT_WP") => EtcItemType::ScrlEnchantWp,
            Some("SCRL_ENCHANT_AM") => EtcItemType::ScrlEnchantAm,
            Some("BLESS_SCRL_ENCHANT_WP") => EtcItemType::BlessScrlEnchantWp,
            Some("BLESS_SCRL_ENCHANT_AM") => EtcItemType::BlessScrlEnchantAm,
            Some("SCRL_INC_ENCHANT_PROP_WP") => EtcItemType::ScrlIncEnchantPropWp,
            Some("SCRL_INC_ENCHANT_PROP_AM") => EtcItemType::ScrlIncEnchantPropAm,
            Some("ANCIENT_CRYSTAL_ENCHANT_WP") => EtcItemType::AncientCrystalEnchantWp,
            Some("ANCIENT_CRYSTAL_ENCHANT_AM") => EtcItemType::AncientCrystalEnchantAm,
            Some("POTION") => EtcItemType::Potion,
            Some("SCROLL") => EtcItemType::Scroll,
            Some("RECIPE") => EtcItemType::Recipe,
            Some("MATERIAL") => EtcItemType::Material,
            _ => EtcItemType::Other,
        }
    }

    /// The kinds that a row of `EnchantItemData.xml` can name.
    pub fn is_enchant_scroll(self) -> bool {
        matches!(
            self,
            EtcItemType::ScrlEnchantWp
                | EtcItemType::ScrlEnchantAm
                | EtcItemType::BlessScrlEnchantWp
                | EtcItemType::BlessScrlEnchantAm
                | EtcItemType::ScrlIncEnchantPropWp
                | EtcItemType::ScrlIncEnchantPropAm
                | EtcItemType::AncientCrystalEnchantWp
                | EtcItemType::AncientCrystalEnchantAm
        )
    }

    /// Whether the scroll is for weapons.
    pub fn is_enchant_weapon(self) -> bool {
        matches!(
            self,
            EtcItemType::AncientCrystalEnchantWp
                | EtcItemType::BlessScrlEnchantWp
                | EtcItemType::ScrlEnchantWp
        )
    }

    /// If the enchant fails, the item is kept but goes back to +0.
    pub fn is_blessed(self) -> bool {
        matches!(
            self,
            EtcItemType::BlessScrlEnchantWp | EtcItemType::BlessScrlEnchantAm
        )
    }

    /// If the enchant fails, the item keeps its enchant level.
    pub fn is_safe(self) -> bool {
        matches!(
            self,
            EtcItemType::AncientCrystalEnchantWp | EtcItemType::AncientCrystalEnchantAm
        )
    }
}
