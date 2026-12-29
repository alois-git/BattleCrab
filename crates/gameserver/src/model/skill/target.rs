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

/// Where a skill moves its caster when the cast is launched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SkillFly {
    /// To the target, or `cast_range` straight ahead if the skill targets the caster.
    ToTarget,
    /// `DA3`: `castRange` straight back from where the caster stands,
    /// whatever the target.
    Back,
    /// `DA4`: to the target's left flank, the two collision radii away.
    TargetLeft,
    /// To the right side of the target.
    TargetRight,
}

/// What a skill can be cast on. `resolve_cast_target` finds the target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TargetType {
    /// `SELF`: always the caster.
    Self_,
    /// `MY_PARTY`: the selection when it is another player in the caster's
    /// party, otherwise the caster.
    MyParty,
    /// `TARGET`: the current target, friendly or not (self allowed).
    Target,
    /// A target that can be attacked. For a player who is not flagged, the caster must
    /// force the attack.
    Enemy,
    /// Like `Enemy`.
    EnemyOnly,
    /// A target that cannot be attacked, or the caster. The dead are allowed too, because
    /// some heals prepare a resurrection. Forcing it does not help.
    EnemyNot,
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
    /// An outpost (NPC 36590). It belongs to the territory wars, which this game version
    /// does not have.
    AdvanceBase,
    /// The flagpole of a fortress. There are no fortresses in this game version.
    FortressFlagpole,
    /// An item. A player cannot select one, so this finds nothing. Enchant scrolls carry
    /// this type but do not work through a cast.
    Item,
    /// A mentor. There are none in this game version.
    MyMentor,
    /// Finds nothing.
    WyvernTarget,
    /// An unknown name.
    Other,
}

impl TargetType {
    /// These types find no target and give the player no message.
    pub fn resolves_to_nothing(self) -> bool {
        matches!(
            self,
            Self::Item | Self::MyMentor | Self::WyvernTarget | Self::Other
        )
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
    /// `PLEDGE`: the target's clan mates in range.
    Pledge,
    /// `FAN`: an arc of `fan_range[3]` degrees in front of the caster, opening
    /// towards the main target (rotated by `fan_range[1]`), radius
    /// `fan_range[2]`. The main target is always hit.
    Fan,
    /// `FAN_PB`: FAN minus the corpse-target exemption and the primary
    /// target's affect-object bypass ("without taking target into account").
    FanPointBlank,
    /// `SQUARE`: a `fan_range[2]` × `fan_range[3]` rectangle extending from
    /// the caster towards the main target.
    Square,
    /// `SQUARE_PB`: SQUARE, related as FAN_PB is to FAN.
    SquarePointBlank,
    /// Everyone in a ring around the target. The target itself and those closer than
    /// `fan_range[2]` are not hit.
    RingRange,
    /// The dead members of the target's clan, party or alliance in reach. Mass
    /// resurrections use it.
    DeadPledge,
    DeadParty,
    DeadUnion,
    /// The clan and the party of the target.
    PartyPledge,
    /// The clan, the party and the alliance of the target.
    PartyPledgeAlly,
    /// `DEAD_PARTY_PLEDGE` (Party Resurrection 11785): `DEAD_PARTY` widened
    /// to clan mates' corpses.
    DeadPartyPledge,
    /// `RANGE_SORT_BY_HP` (Chain Heal 1553): a `RANGE` sweep ordered from the
    /// lowest HP percent up.
    RangeSortByHp,
    /// `SUMMON_EXCEPT_MASTER` (the Mass Servitor buffs, 11303+): the target's
    /// owner's servitors, never the owner.
    SummonExceptMaster,
    /// `STATIC_OBJECT_SCOPE` (Nornil's Power 2353): doors in range.
    StaticObject,
    /// `BALAKAS_SCOPE` (Valakas Meteor Storm 4690): ten meteors around the caster.
    Balakas,
    /// Nobody.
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
    /// `CLAN`: clan mates only.
    Clan,
    /// Undead monsters that the caster can attack (Holy Aura 107).
    UndeadRealEnemy,
    /// Invisible creatures only, such as traps.
    Invisible,
    /// Dead monsters.
    DeadNpcBody,
    /// Nobody.
    HiddenPlace,
    /// NPCs in the category `WYVERN_GROUP`.
    WyvernObject,
    /// An unknown name. It hits everyone.
    Other,
}
