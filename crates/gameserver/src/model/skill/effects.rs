//! What a skill does: every effect that the game data can name in `<effect>`.

use crate::model::stats::{Stat, StatModifierType};

use super::traits::TraitType;

/// How often a summoned cubic acts, in percent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct CubicChances {
    /// Of an attack cubic, at each attack of its owner.
    pub attack: i32,
    /// Of a Life Cubic at each check, when the HP to restore is at or below
    /// 90 %, 60 % and 30 %.
    pub heal: [i32; 3],
}

/// A change to one stat. Many skills need nothing else.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StatModifierEffect {
    pub stat: Stat,
    pub mode: StatModifierType,
    pub amount: f64,
    /// The armor types that must be worn, as bits. 0 means any. Only passive skills use it,
    /// such as Spellcraft (163).
    pub armor_condition: u8,
    /// The weapon types that must be equipped, as bits. 0 means any.
    pub weapon_condition: u32,
    /// Counts only while the creature moves in a certain way (Vital Force 148) or when the
    /// attacker stands at a certain side (Focus Death 355). `None` always counts.
    pub qualifier: Option<crate::model::stats::StatQualifier>,
    /// Counts only while the weapon is held in both hands. The weapon type is checked
    /// separately.
    pub two_handed: bool,
    /// Counts only while the HP is at or below this percentage. 0 means always. Final
    /// Frenzy (290) and Final Fortress (291) use 30.
    pub hp_percent: i32,
}

impl Default for StatModifierEffect {
    /// A change that always counts.
    fn default() -> Self {
        Self {
            stat: Stat::PhysicalAttack,
            mode: StatModifierType::Diff,
            amount: 0.0,
            armor_condition: 0,
            weapon_condition: 0,
            qualifier: None,
            two_handed: false,
            hp_percent: 0,
        }
    }
}

/// An item that a reward box can give. If `max_enchant` is above 0, the enchant level is
/// rolled between the two limits.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RestorationItem {
    pub item_id: i32,
    pub count: i64,
    pub min_enchant: i32,
    pub max_enchant: i32,
}

/// Where an escape skill leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum EscapeDest {
    /// The town that belongs to this part of the map.
    Town,
    /// The clan hall of the player's clan.
    ClanHall,
    /// The castle of the player's clan. A player with karma arrives at another place.
    Castle,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RestorationGroup {
    pub chance: f64,
    pub items: Vec<RestorationItem>,
}

/// Which `PlayerAppearance` field an appearance potion writes
/// ([`SkillEffect::ChangeAppearance`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AppearancePart {
    Face,
    HairStyle,
    HairColor,
}

/// Something that a skill does. Effects with unknown names are left out when the game data
/// is loaded.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum SkillEffect {
    /// Continuous stat pump (goes into an `ActiveBuff` for `abnormal_time`).
    StatModifier(StatModifierEffect),
    /// Stuns, puts to sleep or paralyzes: the target cannot act or move. `conditional`
    /// means that the game data still allows a few skills, but this makes no difference
    /// here.
    BlockActions {
        conditional: bool,
    },
    /// Throws the target up to `radius` away from the caster.
    FlyAway {
        radius: i32,
    },
    /// The caster charges `radius` far. The direction is chosen when the cast starts.
    FlySelf {
        radius: i32,
    },
    /// Flags the player for PvP while the effect lasts, so everyone may attack.
    PvpFlag,
    /// The target cannot use magic, and its current cast is interrupted. Raid bosses are
    /// immune.
    Mute,
    /// The target cannot use physical skills.
    PhysicalMute,
    /// Tries to open a door, with a chance in percent. It only works on doors that can be
    /// opened by a skill, unless an item was used.
    OpenDoor {
        chance: i32,
        is_item: bool,
    },
    /// Opens a chest if the player's level is within 6 of the chest's, or within 5 above
    /// level 77. The chest then drops its loot but gives no XP. Otherwise it attacks the
    /// player.
    OpenChest,
    /// Turns the target away from the caster, so the caster stands behind it. Raid bosses
    /// and their minions are immune.
    Bluff {
        chance: i32,
    },
    /// Sends away the target's servitor. The servitor itself must be the target.
    Unsummon {
        chance: i32,
    },
    /// Magic damage that grows as the caster loses HP: `power × (2 − 2 × HP / max HP)`. At
    /// full HP it does nothing.
    DeathLink {
        power: f64,
    },
    /// Heals the caster, not the target. Life Scavenge (46) drains a corpse this way.
    HpByLevel {
        power: f64,
    },
    /// Lucky (194) does nothing itself. A beginner who has it loses no experience at death.
    Lucky,
    /// A chance in percent to dodge skills of one kind. Ultimate Evasion (111) only helps
    /// against physical skills.
    SkillEvasion {
        magic_type: i32,
        amount: f64,
    },
    /// May interrupt the target's cast. It never works on the caster or on raid bosses.
    SkillTurning {
        chance: i32,
        static_chance: bool,
    },
    /// Forces a player or servitor to target the caster and keeps it that way while the
    /// effect lasts (Aggression 28). `TargetMeProbability` works at once, with a chance and
    /// without keeping the target.
    TargetMe,
    TargetMeProbability {
        chance: i32,
    },
    /// These effects only set a bit, see [`super::effect_flag`].
    BuffBlock,
    Passive,
    /// Debuffs do not work on the target while this is active.
    DebuffBlock,
    /// May make the target lose its own target and stop its attack and cast.
    TargetCancel {
        chance: i32,
    },
    /// Restores MP. The effects differ in the amount:
    ///
    /// - `ManaHeal`: `power`, plus Higher Mana Gain of the target.
    /// - `ManaHealByLevel`: the same, but less if the target's level is too high.
    /// - `ManaHealPercent`: `power` percent of the maximum MP.
    /// - `MpRestore`: a fixed amount or a percentage of the maximum MP.
    ManaHeal {
        power: f64,
    },
    ManaHealByLevel {
        power: f64,
    },
    ManaHealPercent {
        power: f64,
    },

    /// Feeds a pet or a mount. `normal` is for a pet, `ride` for a ridden pet and `wyvern`
    /// for a wyvern.
    Feed {
        normal: i32,
        ride: i32,
        wyvern: i32,
    },

    /// Gives the caster a cubic, see `game_loop/cubic`.
    SummonCubic {
        cubic_id: i32,
        cubic_level: i32,
        chances: CubicChances,
    },
    MpRestore {
        amount: f64,
        percent: bool,
    },
    /// Magic damage to the target's MP instead of its HP (Mana Burn 1398).
    MagicalAttackMp {
        power: f64,
        critical: bool,
        critical_limit: f64,
    },
    /// May cast a skill when the creature is hit. Mirage (445) casts back at the attacker
    /// with a chance of 80 %. Damage over time does not count.
    TriggerSkillByDamage {
        min_damage: i32,
        chance: i32,
        skill_id: i32,
        skill_level: i32,
        /// Works only while the creature's HP is at or below this percentage.
        hp_percent: i32,
        /// Works only if a player or servitor attacks.
        attacker_playable_only: bool,
        /// Casts on the attacker, otherwise on the creature itself.
        on_attacker: bool,
    },
    /// Offers a resurrection, which the dead player can accept. `power` is the percentage
    /// of the lost XP that comes back. The other values are the HP, MP and CP after it, in
    /// percent.
    Resurrection {
        power: i32,
        hp_percent: i32,
        mp_percent: i32,
        cp_percent: i32,
    },
    /// Summons a servitor. `life_time` is in seconds, and 0 or less means that it stays
    /// forever.
    Summon {
        npc_id: i32,
        life_time: i32,
        consume_item_id: i32,
        consume_item_count: i64,
        /// `expMultiplier`: the share of the exp and SP left to the owner
        /// while the servitor is out (0.7 = 70 %).
        owner_exp_share: f64,
    },
    /// Summons the pet of the collar that was just used, see `Player::pending_pet_collar`.
    SummonPet,
    /// The creature cannot move, but it can attack and cast (Ultimate Defense 110).
    BlockMove,
    /// The target may attack a random creature nearby (Curse Discord 1163).
    Confuse {
        chance: i32,
    },
    /// The buff of a Fisherman's Potion. It decides which level of fish bites.
    ChangeFishingMastery,
    /// A debuff that only shows its icon and its look.
    Debuff,
    /// Tells the clan members who are online that the gate is open.
    ClanGate,
    /// Always takes exactly `power` HP.
    StaticDamage {
        power: f64,
    },
    /// Curse Discord (1163): a monster turns on another random monster within
    /// 1100 for some seconds and then goes back to its own AI. As on C4 it has
    /// its own roll against the level and the INT of the monster.
    Distrust {
        chance: i32,
        seconds: i32,
    },
    /// Gives a seed of this element (1285 to 1287). Other skills need such seeds.
    ElementSeed {
        element: crate::model::stats::Element,
    },
    /// Takes this percentage of the target's current CP.
    CpDamPercent {
        power: f64,
    },
    /// Restores MP of the caster, not the target.
    MpByLevel {
        power: f64,
    },
    /// A monster runs away from the caster for some seconds (the Banish and
    /// Turn Undead line, Mass Fear, and next to the debuff of the fear skills).
    /// It has its own roll against the level and the INT of the monster.
    RunAway {
        chance: i32,
        seconds: i32,
    },
    /// May turn a monster on somebody else it already hates (Confusion 2, Switch 12).
    RandomizeHate {
        chance: i32,
    },
    /// Aggressive monsters do not notice the player.
    SilentMove,
    /// The player pretends to be dead. It costs MP at every tick.
    FakeDeath {
        power: f64,
        ticks: i32,
    },
    /// The target runs away from the caster, once at the start and again after every
    /// `ticks`.
    Fear {
        ticks: i32,
    },
    /// The monster attacks the caster (Aggression 28).
    GetAgro,
    /// Adds hate for the caster without damage (Charm 15, Lure 51). A negative value lowers
    /// it.
    AddHate {
        power: f64,
    },
    /// May make a monster forget everyone it hates and stop fighting (Peace 1075).
    DeleteHate {
        chance: i32,
    },
    /// May make a monster forget the caster and stop fighting. If it still hates somebody
    /// else, it attacks again on its next tick.
    DeleteHateOfMe {
        chance: i32,
    },
    /// The target cannot move, but it can still attack and cast.
    Root,
    /// Magic damage.
    MagicalAttack {
        power: f64,
    },
    /// Magic damage that is up to 70 % lower at the edge of the area.
    MagicalAttackByDistance {
        power: f64,
    },
    /// Places a symbol on the ground. It casts its skill every `skill_delay` seconds until
    /// `despawn_time`. `despawn_delay` counts if the NPC has no such time.
    SummonNpc {
        npc_id: i32,
        npc_count: i32,
        despawn_delay: i32,
    },
    /// Physical damage, see [`crate::model::formulas::physical_skill`]. Dagger blows use
    /// [`SkillEffect::Blow`] instead.
    ///
    /// With `ignore_shield_defence` the target cannot block the skill.
    PhysicalAttack {
        power: f64,
        p_atk_mod: f64,
        p_def_mod: f64,
        critical_chance: f64,
        ignore_shield_defence: bool,
    },
    /// Like [`SkillEffect::PhysicalAttack`], but the damage grows as the caster loses HP:
    /// `× (2 − 2 × HP / max HP)`. At full HP it does nothing. Fatal Counter (314) uses it.
    /// A shield can always block it.
    PhysicalAttackHpLink {
        power: f64,
        p_atk_mod: f64,
        p_def_mod: f64,
        critical_chance: f64,
        ignore_shield_defence: bool,
    },
    /// A polearm hits only one target (Focus Attack 317).
    PolearmSingleTarget,
    /// A player turns somebody else's servitor against its owner. It stops obeying and can
    /// be attacked.
    Betray,
    /// The servitor cannot move (Servitor Empowerment 1299). It only works if the owner or
    /// the servitor itself casts it.
    ImmobilePetBuff,
    /// Brings all other party members to the caster. Unlike with Summon Friend, they are
    /// not asked.
    CallParty,
    /// Offers a resurrection when the player dies with this buff (Salvation 1410). `power`
    /// is the percentage of the lost XP that comes back.
    ResurrectionSpecial {
        power: i32,
        hp_percent: i32,
        mp_percent: i32,
        cp_percent: i32,
    },
    /// Changes a stat only at night (Shadow Sense 294). `game_loop::stats::night_stats`
    /// updates the buff when day and night change.
    NightStatModify {
        stat: Stat,
        amount: f64,
        mode: StatModifierType,
    },
    /// Teleports to a fixed place. Scrolls of Escape to a certain town use it.
    Teleport {
        x: i32,
        y: i32,
        z: i32,
    },
    /// Changes HP by a fixed amount or by a percentage of the maximum HP. Healing bonuses
    /// do not count.
    Hp {
        amount: f64,
        percent: bool,
    },
    /// Casts another skill at once and without cost.
    CallSkill {
        skill_id: i32,
        skill_level: i32,
        chance: i32,
    },
    /// Heals the target.
    Heal {
        power: f64,
    },
    /// Heals a percentage of the target's maximum HP. Healing bonuses of the target do not
    /// count. A negative value does damage instead.
    HealPercent {
        power: f64,
    },
    /// Adds Force or Sonic charges, up to `max_charges` but never more than 8.
    FocusMomentum {
        amount: i32,
        max_charges: i32,
    },
    /// Physical damage that grows with the charges of the caster, see
    /// [`crate::model::formulas::physical_skill::charges_multiplier`]. The cast uses up the
    /// charges at the end.
    EnergyAttack {
        power: f64,
        critical_chance: f64,
        p_def_mod: f64,
        ignore_shield_defence: bool,
    },
    /// A dagger blow, which can miss, see
    /// [`crate::model::formulas::physical_skill::BlowChance`].
    Blow {
        power: f64,
        chance_bonus: f64,
        critical_chance: Option<f64>,
        backstab: bool,
    },
    /// May kill the target almost at once. The values are chances in percent. A full strike
    /// leaves 1 HP, and a player also 1 CP. A half strike sets a player's CP to 1 or halves
    /// a monster's HP.
    ///
    /// Raid bosses, doors and headquarters are immune, and so are targets more than 6
    /// levels above the skill.
    Lethal {
        full_lethal: f64,
        half_lethal: f64,
    },
    /// Magic damage that heals the caster by a part of the HP it takes (Vampiric Touch).
    HpDrain {
        power: f64,
        percentage: f64,
    },
    /// Damage at regular intervals, such as poison and bleeding. Unless `can_kill` is set,
    /// it leaves the target with 1 HP.
    DamOverTime {
        power: f64,
        ticks: i32,
        can_kill: bool,
    },
    /// Changes CP by a fixed amount or by a percentage of the maximum CP.
    Cp {
        amount: f64,
        percent: bool,
    },
    /// Changes HP at regular intervals. A negative `power` takes HP, which is the cost of
    /// some toggle skills.
    HealOverTime {
        power: f64,
        ticks: i32,
    },
    /// Takes MP at regular intervals. A toggle skill ends when there is not enough MP left.
    ManaDamOverTime {
        power: f64,
        ticks: i32,
    },
    /// The player sits down and pays MP at regular intervals (Relax 226). It ends when the
    /// player stands up, has full HP or runs out of MP.
    Relax {
        power: f64,
        ticks: i32,
    },
    /// Like [`SkillEffect::Relax`], but aggressive monsters do not notice the player, and
    /// it does not end at full HP (Chameleon Rest 296).
    ChameleonRest {
        power: f64,
        ticks: i32,
    },
    /// Restores MP at regular intervals. A negative `power` takes MP instead, but always
    /// leaves 1 MP.
    ManaHealOverTime {
        power: f64,
        ticks: i32,
    },
    /// Gives all party members in range the same percentage of HP, which is the average of
    /// the party. Pets and servitors are included (Balance Life 1043).
    RebalanceHp,
    /// Takes MP at regular intervals, as the cost of a toggle skill such as Accuracy (256).
    MpConsumePerLevel {
        power: f64,
        ticks: i32,
    },
    /// Gives an item. Boxes with a fixed content use it.
    GiveItem {
        item_id: i32,
        item_count: i64,
        item_enchant_level: i32,
    },
    /// Gives one of several groups of items, chosen at random.
    GiveItemRandom {
        groups: Vec<RestorationGroup>,
    },
    /// Teleports to a town, a clan hall or a castle, see [`EscapeDest`]. A player without a
    /// clan hall or castle arrives in the town.
    Escape {
        dest: EscapeDest,
    },
    /// May remove every buff and debuff. The chance for each one depends on its level and
    /// on the level of the skill. Raid bosses use it (Cancellation 4177).
    DispelAll,
    /// The NPC becomes larger while the buff lasts. This also counts for its reach.
    Grow,
    /// Changes the face, the hair style or the hair color of a player.
    ChangeAppearance {
        part: AppearancePart,
        value: i32,
    },
    /// Lowers the player's death penalty by one level (Scroll: Recovery 2286).
    Recovery,
    /// Gives SP to the caster. It only works if both are players and the target is alive.
    GiveSp {
        sp: i64,
    },
    /// The caster jumps to a point 25 units behind the target.
    TeleportToTarget,
    /// Casts the fishing line, or stops fishing.
    FishingCast,
    /// Takes HP from a fish that rests.
    Pumping {
        power: f64,
    },
    /// Takes HP from a fish that fights.
    Reeling {
        power: f64,
    },
    /// Brings the target to the caster. A player asks first (Summon Friend), and the target
    /// pays the item. A monster simply pulls the player over (Porta 20213).
    CallPc {
        item_id: i32,
        item_count: i64,
    },
    /// Places the headquarters of an attacking clan in a siege. The advanced one takes half
    /// damage.
    CreateHeadquarter {
        advanced: bool,
    },
    /// Captures the castle by casting on its Holy Artifact.
    TakeCastle,
    /// Opens the dwarven or the common recipe book. It does not work while the player has a
    /// private store open.
    OpenRecipeBook {
        dwarven: bool,
    },
    /// Marks a monster as spoiled, so it leaves extra loot for Sweeper. It also makes the
    /// monster attack.
    Spoil,
    /// Collects the loot of a spoiled monster.
    Sweeper,
    /// Removes the corpse at once.
    ConsumeBody,
    /// Sows the seed that the player used on a living monster. If it works, the corpse can
    /// be harvested.
    Sow,
    /// Harvests the crop from the corpse of a monster that the player sowed.
    Harvesting,
    /// Removes buffs of these types up to the given level. A negative level removes all of
    /// them.
    DispelBySlot {
        dispel: Vec<(String, i32)>,
    },
    /// Like [`SkillEffect::DispelBySlot`], but without a level limit and with a chance of
    /// `rate` percent for each buff.
    DispelBySlotProbability {
        dispel: Vec<String>,
        rate: i32,
    },
    /// Removes up to `max` buffs or debuffs, newest first. Each one is removed with a
    /// chance that starts at `rate`. Buffs of a higher level than the skill are harder to
    /// remove.
    DispelByCategory {
        slot: DispelSlot,
        rate: i32,
        max: i32,
    },
    /// Protects a new player from player killers who are 10 or more levels higher. Both
    /// cannot attack each other. `pvp::protection_blessing_blocks` checks this.
    ProtectionBlessing,
    /// The player keeps all other buffs at death (Noblesse Blessing 1323).
    NoblesseBless,
    /// Raises the resistance to certain kinds of debuffs and weapons, see
    /// [`DefenceTraits`](crate::model::components::stats::DefenceTraits).
    DefenceTrait {
        /// 0.30 means 30 %. From 1.0 on the creature is immune.
        traits: Vec<(TraitType, f64)>,
    },
    /// Raises the damage against certain kinds of monsters (Detect Beast Weakness 87).
    AttackTrait {
        traits: Vec<(TraitType, f64)>,
    },
    /// Protects the HP or the MP of the target.
    DamageBlock {
        block_hp: bool,
        block_mp: bool,
    },
    /// Changes the MP cost of one kind of skill, in percent. `magic_type` names the kind
    /// that gets cheaper: 0 physical, 1 magic, 3 dances and songs.
    MagicMpCost {
        magic_type: i32,
        amount: f64,
    },
    /// Changes the cooldown of one kind of skill, in percent. Skills with
    /// [`super::Skill::static_reuse`] are not affected.
    Reuse {
        magic_type: i32,
        amount: f64,
    },
    /// Sends this percentage of the damage back to the attacker.
    DamageShield {
        amount: f64,
    },
}

/// What [`SkillEffect::DispelByCategory`] removes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DispelSlot {
    Buff,
    Debuff,
    /// No skill uses this.
    All,
}
