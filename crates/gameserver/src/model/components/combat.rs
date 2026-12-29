//! What a creature does at the moment: attacking, casting and targeting.

use bevy_ecs::component::Component;

/// When the current swing ends, and until when the player holds the weapon ready. The
/// latter stays 0 for NPCs.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct AttackState {
    /// Busy-swinging until this tick; the next swing may start once past.
    pub attack_end_tick: u64,
    /// The creature is in its combat stance until this tick, 15 seconds after the last hit.
    /// 0 means it is not.
    pub stance_until_tick: u64,
    /// Counts the swings that were aborted. Scheduled hits cannot be cancelled, so each hit
    /// remembers this number. If the number has changed when the hit is due, its swing was
    /// aborted and the hit does nothing.
    pub swing_seq: u64,
    /// The attack was charged with a soulshot that is not used up yet. The first hit uses
    /// it up, so an interrupted attack keeps it.
    pub has_soulshot_to_spend: bool,
}

/// The PvP flag of a player: 0 is off, 1 is purple and 2 blinks during the last seconds. It
/// is not saved.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct PvpState {
    pub flag: u8,
    pub expires_tick: u64,
    /// The player attacked somebody who was not flagged: his flag stays a long
    /// one until it ends.
    pub attacked_an_unflagged_player: bool,
}

/// Set by a taunt (Aggression). The player or summon cannot select any other NPC until it
/// ends. Monsters are taunted through their hate instead.
#[derive(Component, Debug, Clone, Copy)]
pub struct LockedTarget(pub i32);

/// Where the caster of the last fear stood. The victim keeps running away from
/// that point, wherever the caster goes.
#[derive(Component, Debug, Clone, Copy)]
pub struct FearSource {
    pub x: i32,
    pub y: i32,
}

/// The target a player has selected. Monsters choose theirs from the aggro list.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TargetRef(pub Option<i32>);

/// The cast in progress. Only present during a cast. The cast counter is on the player,
/// because it must survive from one cast to the next.
#[derive(Component, Debug, Clone)]
pub struct Casting(pub crate::model::CastState);

/// What the player keeps doing, such as attacking. Only present while there is something to
/// do.
#[derive(Component, Debug, Clone, Copy)]
pub struct Intent(pub crate::model::PlayerIntent);

/// What the player clicked during a cast or a swing. It happens as soon as the player is
/// free. Only the last click is kept, and death or a teleport drops it.
#[derive(Component, Debug, Clone, Copy)]
pub enum QueuedAction {
    /// A move that was clicked while busy, or one that a helpful skill interrupted.
    Move {
        x: i32,
        y: i32,
        z: i32,
    },
    /// Without a target, because the target is chosen when the skill is cast. The player
    /// can therefore select another one in the meantime.
    Skill {
        skill_id: i32,
        ctrl: bool,
        shift: bool,
    },
    UseItem {
        item_object_id: i32,
    },
}

/// The surplus damage of a killing blow with an over-hit skill. The attacker gets extra
/// experience for it. A blow that does not kill clears it.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Overhit {
    pub damage: f64,
    pub attacker: i32,
}

/// When a bow can shoot again. Only present after a shot.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct RangedReload {
    pub ready_at_tick: u64,
}

/// The charged shots of a summon. Those of a player are in `Player`.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct ChargedShots {
    pub soulshot: bool,
    pub spiritshot: bool,
    pub blessed_spiritshot: bool,
}

/// How many of its shots a monster has loaded since it spawned.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct ShotsUsedInLife {
    pub soulshots: i32,
    pub spiritshots: i32,
}

/// This NPC cannot be killed by a lethal blow. Raid bosses do not need the marker. It is
/// for others, such as the headquarters of a siege.
#[derive(Component, Debug, Clone, Copy)]
pub struct NotLethalable;

/// The creature cannot move, but it can still attack and use skills. Bosses that stay in
/// place, such as Core, have it.
#[derive(Component, Debug, Clone, Copy)]
pub struct Immobilized;

/// The creature cannot use skills, but it can still walk and attack.
#[derive(Component, Debug, Clone, Copy)]
pub struct SkillsDisabled;

/// The player is sitting down, which takes 2.5 seconds, and cannot do anything else.
#[derive(Component, Debug, Clone, Copy)]
pub struct SitBlock;
