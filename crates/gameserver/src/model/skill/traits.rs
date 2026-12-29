//! Traits link skills and resistances. A debuff has a trait, such as a stun, and a creature
//! can be resistant to it. Weapons and kinds of monsters are traits too.

/// The trait of a skill or a weapon. Its group decides how it works:
///
/// - 3: debuffs such as stun, sleep and poison. The target's resistance counts.
/// - 2: kinds of monsters. They count only if the attacker has a bonus against them.
/// - 1: weapon types. 0: no trait. These are not resisted as debuffs.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub enum TraitType {
    #[default]
    None,
    /// Group 3, the debuffs.
    Poison,
    Hold,
    Bleed,
    Sleep,
    Shock,
    Derangement,
    Paralyze,
    Death,
    Boss,
    CriticalPoison,
    RootPhysically,
    RootMagically,
    TurnStone,
    Gust,
    PhysicalBlockade,
    Target,
    PhysicalWeakness,
    MagicalWeakness,
    Knockback,
    Knockdown,
    Pull,
    Hate,
    Aggression,
    Airbind,
    Disarm,
    Deport,
    Changebody,
    Zone,
    Psychic,
    /// Group 2, the kinds of monsters.
    Weakness(WeaknessTrait),
    /// Group 1, the weapon types. Resistance to one type does not help against another:
    /// Deflect Arrow only protects against bows.
    Weapon(WeaponTrait),
    /// An unknown name. It is never resisted.
    Other,
}

/// The kinds of monsters. They all belong to group 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum WeaknessTrait {
    Bug,
    Animal,
    Plant,
    Beast,
    Dragon,
    Giant,
    Construct,
    Valakas,
    Anesthesia,
    Demonic,
    Divine,
    Elemental,
    Fairy,
    Human,
    Humanoid,
    Undead,
    Embryo,
    Spirit,
}

/// The weapon types that a creature can be resistant to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum WeaponTrait {
    Sword,
    Blunt,
    Dagger,
    Pole,
    Fist,
    Bow,
    Etc,
    Dual,
    DualFist,
    Rapier,
    Crossbow,
    AncientSword,
    DualDagger,
    DualBlunt,
    TwoHandCrossbow,
}

impl TraitType {
    /// All traits of group 2.
    pub const ALL_WEAKNESS: [TraitType; 18] = {
        use WeaknessTrait as W;
        [
            TraitType::Weakness(W::Bug),
            TraitType::Weakness(W::Animal),
            TraitType::Weakness(W::Plant),
            TraitType::Weakness(W::Beast),
            TraitType::Weakness(W::Dragon),
            TraitType::Weakness(W::Giant),
            TraitType::Weakness(W::Construct),
            TraitType::Weakness(W::Valakas),
            TraitType::Weakness(W::Anesthesia),
            TraitType::Weakness(W::Demonic),
            TraitType::Weakness(W::Divine),
            TraitType::Weakness(W::Elemental),
            TraitType::Weakness(W::Fairy),
            TraitType::Weakness(W::Human),
            TraitType::Weakness(W::Humanoid),
            TraitType::Weakness(W::Undead),
            TraitType::Weakness(W::Embryo),
            TraitType::Weakness(W::Spirit),
        ]
    };

    /// The trait of a weapon type. A fishing rod has none.
    pub fn of_weapon(weapon: crate::data::item_data::kinds::WeaponType) -> Self {
        use crate::data::item_data::kinds::WeaponType as W;
        use WeaponTrait as P;
        match weapon {
            W::Sword => Self::Weapon(P::Sword),
            W::Blunt => Self::Weapon(P::Blunt),
            W::Dagger => Self::Weapon(P::Dagger),
            W::Pole => Self::Weapon(P::Pole),
            W::DualFist => Self::Weapon(P::DualFist),
            W::Bow => Self::Weapon(P::Bow),
            W::Dual => Self::Weapon(P::Dual),
            W::DualBlunt => Self::Weapon(P::DualBlunt),
            W::Fist => Self::Weapon(P::Fist),
            W::Rapier => Self::Weapon(P::Rapier),
            W::Crossbow => Self::Weapon(P::Crossbow),
            W::AncientSword => Self::Weapon(P::AncientSword),
            W::DualDagger => Self::Weapon(P::DualDagger),
            W::TwoHandCrossbow => Self::Weapon(P::TwoHandCrossbow),
            // A creature without a weapon fights with its fists, but its weapon type is
            // still `None` here. Resistance to fists therefore does not work.
            W::None | W::FishingRod => Self::None,
        }
    }

    /// See the groups in [`TraitType`].
    pub fn group(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Weakness(_) => 2,
            Self::Weapon(_) | Self::Other => 1,
            _ => 3,
        }
    }

    /// Reads the name of a trait. An unknown name gives [`TraitType::Other`].
    pub fn from_xml(name: &str) -> Self {
        use WeaknessTrait as W;
        use WeaponTrait as P;
        match name {
            "NONE" => Self::None,
            "POISON" => Self::Poison,
            "HOLD" => Self::Hold,
            "BLEED" => Self::Bleed,
            "SLEEP" => Self::Sleep,
            "SHOCK" => Self::Shock,
            "DERANGEMENT" => Self::Derangement,
            "PARALYZE" => Self::Paralyze,
            "DEATH" => Self::Death,
            "BOSS" => Self::Boss,
            "CRITICAL_POISON" => Self::CriticalPoison,
            "ROOT_PHYSICALLY" => Self::RootPhysically,
            "ROOT_MAGICALLY" => Self::RootMagically,
            "TURN_STONE" => Self::TurnStone,
            "GUST" => Self::Gust,
            "PHYSICAL_BLOCKADE" => Self::PhysicalBlockade,
            "TARGET" => Self::Target,
            "PHYSICAL_WEAKNESS" => Self::PhysicalWeakness,
            "MAGICAL_WEAKNESS" => Self::MagicalWeakness,
            "KNOCKBACK" => Self::Knockback,
            "KNOCKDOWN" => Self::Knockdown,
            "PULL" => Self::Pull,
            "HATE" => Self::Hate,
            "AGGRESSION" => Self::Aggression,
            "AIRBIND" => Self::Airbind,
            "DISARM" => Self::Disarm,
            "DEPORT" => Self::Deport,
            "CHANGEBODY" => Self::Changebody,
            "ZONE" => Self::Zone,
            "PSYCHIC" => Self::Psychic,
            "BUG_WEAKNESS" => Self::Weakness(W::Bug),
            "ANIMAL_WEAKNESS" => Self::Weakness(W::Animal),
            "PLANT_WEAKNESS" => Self::Weakness(W::Plant),
            "BEAST_WEAKNESS" => Self::Weakness(W::Beast),
            "DRAGON_WEAKNESS" => Self::Weakness(W::Dragon),
            "GIANT_WEAKNESS" => Self::Weakness(W::Giant),
            "CONSTRUCT_WEAKNESS" => Self::Weakness(W::Construct),
            "VALAKAS" => Self::Weakness(W::Valakas),
            "ANESTHESIA" => Self::Weakness(W::Anesthesia),
            "DEMONIC_WEAKNESS" => Self::Weakness(W::Demonic),
            "DIVINE_WEAKNESS" => Self::Weakness(W::Divine),
            "ELEMENTAL_WEAKNESS" => Self::Weakness(W::Elemental),
            "FAIRY_WEAKNESS" => Self::Weakness(W::Fairy),
            "HUMAN_WEAKNESS" => Self::Weakness(W::Human),
            "HUMANOID_WEAKNESS" => Self::Weakness(W::Humanoid),
            "UNDEAD_WEAKNESS" => Self::Weakness(W::Undead),
            "EMBRYO_WEAKNESS" => Self::Weakness(W::Embryo),
            "SPIRIT_WEAKNESS" => Self::Weakness(W::Spirit),
            "SWORD" => Self::Weapon(P::Sword),
            "BLUNT" => Self::Weapon(P::Blunt),
            "DAGGER" => Self::Weapon(P::Dagger),
            "POLE" => Self::Weapon(P::Pole),
            "FIST" => Self::Weapon(P::Fist),
            "BOW" => Self::Weapon(P::Bow),
            "ETC" => Self::Weapon(P::Etc),
            "DUAL" => Self::Weapon(P::Dual),
            "DUALFIST" => Self::Weapon(P::DualFist),
            "RAPIER" => Self::Weapon(P::Rapier),
            "CROSSBOW" => Self::Weapon(P::Crossbow),
            "ANCIENTSWORD" => Self::Weapon(P::AncientSword),
            "DUALDAGGER" => Self::Weapon(P::DualDagger),
            "DUALBLUNT" => Self::Weapon(P::DualBlunt),
            "TWOHANDCROSSBOW" => Self::Weapon(P::TwoHandCrossbow),
            _ => Self::Other,
        }
    }
}
