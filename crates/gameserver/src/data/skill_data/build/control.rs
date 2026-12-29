//! The action-gating abnormals: block/mute/root/fear/confuse, fake death,
//! silent move and transformation.

use super::super::FEAR_TICKS;
use super::effect::Cx;
use crate::model::skill;

pub(super) fn build(cx: &Cx<'_>) -> Option<Vec<skill::effects::SkillEffect>> {
    let &Cx { xml_name, .. } = cx;
    let param = |key: &str| cx.param(key);

    Some(match xml_name.as_str() {
        "Root" => vec![skill::effects::SkillEffect::Root],
        // The rest of the state-flag CC family (Seal of Silence,
        // Shield Slam, Mystic Immunity, Horror): no parameters, the
        // mechanic is entirely the flag.
        "Mute" => vec![skill::effects::SkillEffect::Mute],
        "PhysicalMute" => vec![skill::effects::SkillEffect::PhysicalMute],
        // Fear (65/405/450/1092/1169/1272/1381/1400): forced flight.
        // The element has no parameters.
        "Fear" => vec![skill::effects::SkillEffect::Fear { ticks: FEAR_TICKS }],
        // Without `chance` it always works, as for every Confuse skill. Only the two
        // `RandomizeHate` skills have one, 80.
        "Confuse" => vec![skill::effects::SkillEffect::Confuse {
            chance: cx.int_param("chance", 100),
        }],
        "Betray" => vec![skill::effects::SkillEffect::Betray],
        // Fake Death (60) also uses MP on every tick, like `ManaDamOverTime`.
        "FakeDeath" => vec![skill::effects::SkillEffect::FakeDeath {
            power: param("power").unwrap_or(0.0),
            ticks: cx.int_param("ticks", 0),
        }],
        "SilentMove" => vec![skill::effects::SkillEffect::SilentMove],
        "Bluff" => vec![skill::effects::SkillEffect::Bluff {
            chance: param("chance").unwrap_or(100.0) as i32,
        }],
        _ => return None,
    })
}
