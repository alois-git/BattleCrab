//! The states a creature can be in because of its buffs, one bit each. Every
//! [`super::active_buff::ActiveBuff`] holds the bits of its skill, and
//! [`crate::game_loop::abnormal::flags_of`] combines those of all active buffs.

/// Stunned, asleep or paralyzed: cannot attack, cast or move.
pub const BLOCK_ACTIONS: u32 = 1 << 0;
/// Cannot move, but can attack and cast.
pub const ROOTED: u32 = 1 << 1;
/// Cannot use magic.
pub const MUTED: u32 = 1 << 2;
/// Cannot use physical skills.
pub const PHYSICAL_MUTED: u32 = 1 << 3;
/// No debuff works (Mystic Immunity 1411).
pub const DEBUFF_BLOCK: u32 = 1 << 4;
/// Keeps all other buffs at death and loses only this one (Noblesse Blessing 1323).
pub const NOBLESS_BLESSING: u32 = 1 << 6;
/// Takes no damage to HP (Celestial Shield 1418). Poison and the HP cost of the creature's
/// own skills still work.
pub const HP_BLOCK: u32 = 1 << 7;
/// MP can neither be drained nor restored.
pub const MP_BLOCK: u32 = 1 << 8;
/// Runs away in fear. The player has no control over the character.
pub const FEAR: u32 = 1 << 9;
/// Aggressive monsters do not notice the player (Silent Move 221). Raid bosses do.
pub const SILENT_MOVE: u32 = 1 << 10;
/// The player lies on the ground (Fake Death 60). [`FOOLS_MONSTERS`] says whether monsters
/// believe it.
pub const FAKE_DEATH: u32 = 1 << 11;
/// Never active, because Confuse works at once and leaves no buff.
pub const CONFUSED: u32 = 1 << 12;
/// Cannot move, but can attack and cast (Ultimate Defense 110, Snipe 313).
pub const IMMOBILIZED: u32 = 1 << 13;
/// Receives no buffs, but debuffs still work.
pub const BUFF_BLOCK: u32 = 1 << 16;
/// An aggressive monster stops attacking on its own (Veil 106, Requiem 1049).
pub const PASSIVE: u32 = 1 << 18;
/// Keeps all other buffs at death and loses only this one, which then offers a
/// resurrection.
pub const RESURRECTION_SPECIAL: u32 = 1 << 24;
/// Monsters take the player for dead. The flag is removed if the fake death failed.
pub const FOOLS_MONSTERS: u32 = 1 << 26;
/// The servitor no longer obeys its owner and can be attacked by everyone (Betray 1380).
pub const BETRAYED: u32 = 1 << 23;
