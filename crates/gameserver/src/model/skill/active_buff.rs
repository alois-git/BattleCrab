use super::BuffSlot;
use super::effects::StatModifierEffect;

/// A buff or debuff that is active on a creature. The scheduler ends it when its time is
/// over.
#[derive(Debug, Clone)]
pub struct ActiveBuff {
    pub skill_id: i32,
    pub skill_level: i32,
    pub abnormal_type_client_id: i32,
    /// Buffs of the same type replace each other. `NONE` for a buff without a type.
    pub abnormal_type: String,
    /// Decides between two buffs of the same type: a lower level cannot replace a higher
    /// one.
    pub abnormal_level: i32,
    /// Whether it takes one of the `MaxBuffAmount` places.
    pub slot: BuffSlot,
    /// Absolute tick the buff expires at (for `AbnormalStatusUpdate`'s
    /// remaining-time field).
    pub expires_at_tick: u64,
    /// Whether the creature sees the icon. Skills that also have an effect on the caster,
    /// such as Blinding Blow (321), only show it to the caster.
    pub displayed: bool,
    /// This stands for a passive skill, such as the grade penalty. It changes stats like a
    /// buff, but has no icon and never ends.
    pub passive: bool,
    /// The states this buff puts on the creature, see [`super::effect_flag`].
    pub effect_flags: u32,
    /// How the buff looks on the creature, as positions in the table of looks.
    pub abnormal_visuals: Vec<i16>,
    pub effects: Vec<StatModifierEffect>,
    /// A new number each time a buff is applied. Repeated ticks, such as poison, carry the
    /// number of their buff and stop when that buff is gone or replaced. 0 for passive
    /// skills, which have no ticks.
    pub instance_id: u64,
    pub landed_at_tick: u64,
}

impl ActiveBuff {
    /// Whether the buff was applied at least `ticks` ago.
    pub fn is_older_than(&self, ticks: u64, now: u64) -> bool {
        now >= self.landed_at_tick + ticks
    }

    /// Whether it counts towards `MaxBuffAmount`.
    pub fn takes_a_place(&self) -> bool {
        self.slot != BuffSlot::Uncapped && !self.passive
    }

    /// A buff that stands for a passive skill or a penalty. It only changes stats, takes no
    /// buff place and never ends.
    pub fn passive_pump(skill_id: i32, skill_level: i32, effects: Vec<StatModifierEffect>) -> Self {
        Self {
            displayed: true,
            skill_id,
            skill_level,
            abnormal_type_client_id: -1,
            abnormal_type: "NONE".to_string(),
            abnormal_level: 0,
            slot: BuffSlot::Uncapped,
            expires_at_tick: u64::MAX,
            passive: true,
            effect_flags: 0,
            abnormal_visuals: Vec::new(),
            effects,
            instance_id: 0,
            landed_at_tick: 0,
        }
    }
}
