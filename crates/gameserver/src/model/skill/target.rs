//! How a cast finds its target and everyone else it hits.

/// How a skill is used. `Other` cannot be cast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum OperateType {
    /// `A1`/`A2`: an active, targeted or self-cast skill with a cast bar.
    Active,
    /// A passive skill, which cannot be cast.
    Passive,
    /// A skill that is switched on and off.
    Toggle,
    /// An active skill that works at every tick while the cast bar runs (Volcano 1419).
    /// Casting speed does not change its cast time.
    Channeling,
    Other,
}

/// What a skill can be cast on. `resolve_cast_target` finds the target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TargetType {
    /// `SELF`: always the caster.
    Self_,
    /// `TARGET`: the current target, friendly or not (self allowed).
    Target,
    /// A target that can be attacked. For a player who is not flagged, the caster must
    /// force the attack.
    Enemy,
    /// Like `Enemy`.
    EnemyOnly,
    /// The caster. Unlike `Self_`, it also works in a peace zone. Toggles use it.
    None_,
    /// A dead player.
    PcBody,
    /// A dead NPC.
    NpcBody,
    /// A point on the ground, which the client sends with `RequestExMagicSkillUseGround`
    /// (0xD0:0x2F). The caster counts as the target, and the area lies around the point.
    /// Only players can use it.
    Ground,
    /// Anyone but the caster.
    Others,
    /// A door or a chest. No other check is made, because a closed door cannot be attacked
    /// but a chest can.
    DoorTreasure,
    /// The caster's servitor. A pet does not count.
    Summon,
    /// The owner of the servitor that casts, no matter what the owner has selected.
    OwnerPet,
    /// The Holy Artifact of a castle.
    HolyThing,
    /// A door of a castle or clan hall under siege.
    Artillery,
    /// An item. A player cannot select one, so this finds nothing. Enchant scrolls carry
    /// this type but do not work through a cast.
    Item,
    /// Finds nothing.
    WyvernTarget,
    /// An unknown name.
    Other,
}

impl TargetType {
    /// These types find no target and give the player no message.
    pub fn resolves_to_nothing(self) -> bool {
        matches!(self, Self::Item | Self::Other)
    }

    /// The skill is used on the dead: Sweeper, Resurrection.
    pub fn is_corpse(self) -> bool {
        matches!(self, Self::NpcBody | Self::PcBody)
    }
}

/// Who is hit besides the target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AffectScope {
    /// `SINGLE` (and the `NONE`/absent default): only the primary target.
    Single,
    /// Everyone near the target.
    Range,
    /// Everyone near the caster.
    PointBlank,
    /// `PARTY`: the target's party (or the target alone when unpartied).
    Party,
    /// `FAN`: an arc of `fan_range[3]` degrees in front of the caster, opening
    /// towards the main target (rotated by `fan_range[1]`), radius
    /// `fan_range[2]`. The main target is always hit.
    Fan,
    /// `SQUARE`: a `fan_range[2]` × `fan_range[3]` rectangle extending from
    /// the caster towards the main target.
    Square,
    /// `SQUARE_PB`: SQUARE, but the main target is only hit if it stands inside.
    SquarePointBlank,
    /// The dead members of the target's clan in reach. Mass
    /// resurrections use it.
    DeadPledge,
    /// The clan and the alliance of the target.
    Alliance,
    /// The clan, the party and the alliance of the target.
    PartyPledgeAlly,
    /// `BALAKAS_SCOPE` (Valakas Meteor Storm 4690): ten meteors around the caster.
    Balakas,
    /// `WYVERN_SCOPE` (Wyvern Breath 4289): the target and the players and summons near it.
    Wyvern,
    /// An unknown name. It counts as [`AffectScope::Single`].
    Other,
}

/// Which of the creatures in reach are hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AffectObject {
    /// `ALL`: no filtering.
    All,
    /// Everyone except the caster, the party and the clan. Most attacks on an area use it.
    NotFriend,
    /// `FRIEND` (463) / `FRIEND_PC`: only the caster's own side.
    Friend,
    /// `CLAN`: the caster and its clan. Monsters have clans too, which are groups of monsters.
    Clan,
    /// Undead monsters that the caster can attack (Holy Aura 107).
    UndeadRealEnemy,
    /// Dead monsters.
    DeadNpcBody,
    /// Hostile players and their summons.
    WyvernObject,
    /// An unknown name. It hits everyone.
    Other,
}
