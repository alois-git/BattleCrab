//! Effects with a world-side action rather than a stat or an abnormal:
//! teleports, doors, recipe books, appearance changes, clan messages.

use super::super::value_at;
use super::effect::Cx;
use crate::model::skill;

pub(super) fn build(cx: &Cx<'_>) -> Option<Vec<skill::effects::SkillEffect>> {
    let &Cx {
        xml_name,
        params,
        level,
        ..
    } = cx;
    let param = |key: &str| cx.param(key);

    Some(match xml_name.as_str() {
        // There are no fortresses, so `FORTRESS` is left out and reported as a gap.
        "Escape"
            if matches!(
                value_at(params, "escapeType", level),
                Some("TOWN" | "CLANHALL" | "CASTLE")
            ) =>
        {
            vec![skill::effects::SkillEffect::Escape {
                dest: match value_at(params, "escapeType", level) {
                    Some("CLANHALL") => skill::effects::EscapeDest::ClanHall,
                    Some("CASTLE") => skill::effects::EscapeDest::Castle,
                    _ => skill::effects::EscapeDest::Town,
                },
            }]
        }
        // The Scrolls of Escape. The level of the skill decides the place. Skill 2213 has
        // 22 towns, for example.
        "Teleport" => vec![skill::effects::SkillEffect::Teleport {
            x: param("x").unwrap_or(0.0) as i32,
            y: param("y").unwrap_or(0.0) as i32,
            z: param("z").unwrap_or(0.0) as i32,
        }],
        "TeleportToTarget" => vec![skill::effects::SkillEffect::TeleportToTarget],
        "Fishing" => vec![skill::effects::SkillEffect::FishingCast],
        "Pumping" => vec![skill::effects::SkillEffect::Pumping {
            power: param("power").unwrap_or(0.0),
        }],
        "Reeling" => vec![skill::effects::SkillEffect::Reeling {
            power: param("power").unwrap_or(0.0),
        }],
        "GiveSp" => vec![skill::effects::SkillEffect::GiveSp {
            sp: param("sp").unwrap_or(0.0) as i64,
        }],
        // The potions that change a character's face, hair style and hair color.
        "ChangeFace" => vec![skill::effects::SkillEffect::ChangeAppearance {
            part: skill::effects::AppearancePart::Face,
            value: param("value").unwrap_or(0.0) as i32,
        }],
        "ChangeHairStyle" => vec![skill::effects::SkillEffect::ChangeAppearance {
            part: skill::effects::AppearancePart::HairStyle,
            value: param("value").unwrap_or(0.0) as i32,
        }],
        "ChangeHairColor" => vec![skill::effects::SkillEffect::ChangeAppearance {
            part: skill::effects::AppearancePart::HairColor,
            value: param("value").unwrap_or(0.0) as i32,
        }],
        // Without `chance` the skill never opens a door.
        "OpenDoor" => vec![skill::effects::SkillEffect::OpenDoor {
            chance: param("chance").unwrap_or(0.0) as i32,
            is_item: value_at(params, "isItem", level) == Some("true"),
        }],
        "OpenChest" => vec![skill::effects::SkillEffect::OpenChest],
        // Common Craft (1322) and Dwarven Craft (1321) open the recipe book.
        "OpenCommonRecipeBook" => {
            vec![skill::effects::SkillEffect::OpenRecipeBook { dwarven: false }]
        }
        "OpenDwarfRecipeBook" => {
            vec![skill::effects::SkillEffect::OpenRecipeBook { dwarven: true }]
        }
        // Both the basic (247) and advanced (326) HQ skills
        // carry this; only 326 sets `<isAdvanced>true</…>`,
        // which halves the flag's incoming damage.
        "HeadquarterCreate" => {
            vec![skill::effects::SkillEffect::CreateHeadquarter {
                advanced: value_at(params, "isAdvanced", level)
                    .is_some_and(|v| v.eq_ignore_ascii_case("true")),
            }]
        }
        "TakeCastle" => vec![skill::effects::SkillEffect::TakeCastle],
        "Flag" => vec![skill::effects::SkillEffect::PvpFlag],
        // Casts another skill. The level is 1 if none is given.
        "CallSkill" => match param("skillId") {
            Some(sid) if sid > 0.0 => {
                vec![skill::effects::SkillEffect::CallSkill {
                    skill_id: sid as i32,
                    skill_level: param("skillLevel").unwrap_or(1.0).max(1.0) as i32,
                    chance: param("chance").unwrap_or(100.0) as i32,
                }]
            }
            _ => Vec::new(),
        },
        _ => return None,
    })
}
