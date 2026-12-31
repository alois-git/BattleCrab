//! Reads the single values of a skill from the parsed files.

use super::super::{LeveledValues, value_at};
use super::SkillSource;
use crate::model::skill::NextAction;
use crate::model::skill::abnormal::abnormal_visual_index;
use crate::model::skill::target::{AffectObject, AffectScope, OperateType, TargetType};

/// The values of a skill, read at one of its levels.
#[derive(Clone, Copy)]
pub(super) struct SkillFields<'a> {
    pub values: &'a LeveledValues,
    pub level: i32,
}

pub(super) fn is_true_trimmed(value: &str) -> bool {
    value.trim().eq_ignore_ascii_case("true")
}

impl<'a> SkillFields<'a> {
    pub(super) fn text(&self, field: &str) -> Option<&'a str> {
        value_at(self.values, field, self.level)
    }

    /// Values of enchanted skills can have a fraction, such as 10.5. It is cut off.
    pub(super) fn int(&self, field: &str, default: i32) -> i32 {
        self.text(field)
            .and_then(|v| {
                v.parse::<i32>()
                    .ok()
                    .or_else(|| v.parse::<f64>().ok().map(|f| f as i32))
            })
            .unwrap_or(default)
    }

    pub(super) fn float(&self, field: &str, default: f64) -> f64 {
        self.text(field)
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }

    /// The files write both `true` and `True`.
    pub(super) fn is_true(&self, field: &str) -> bool {
        self.text(field)
            .is_some_and(|v| v.eq_ignore_ascii_case("true"))
    }

    pub(super) fn operate_type(&self, source: &SkillSource<'_>) -> OperateType {
        match self.text("operateType") {
            // All skills that a player or NPC casts. The types A2 and A3 stay active for
            // some time, which `Skill::is_continuous` holds.
            //
            // An unknown type becomes `Other`, and such a skill cannot be cast.
            Some("A1" | "A2" | "A3") => OperateType::Active,
            Some("P") => OperateType::Passive,
            Some("T") => OperateType::Toggle,
            Some("CA1" | "CA5") => OperateType::Channeling,
            other => {
                if let Some(raw) = other {
                    source.record_gap(raw, |gaps| &mut gaps.operate_types);
                }
                OperateType::Other
            }
        }
    }

    pub(super) fn target_type(&self, source: &SkillSource<'_>) -> TargetType {
        match self.text("targetType") {
            Some("SELF") => TargetType::Self_,
            Some("TARGET") => TargetType::Target,
            Some("ENEMY") => TargetType::Enemy,
            Some("ENEMY_ONLY") => TargetType::EnemyOnly,
            Some("NPC_BODY") => TargetType::NpcBody,
            Some("DOOR_TREASURE") => TargetType::DoorTreasure,
            Some("OTHERS") => TargetType::Others,
            Some("SUMMON") => TargetType::Summon,
            Some("OWNER_PET") => TargetType::OwnerPet,
            Some("HOLYTHING") => TargetType::HolyThing,
            Some("ARTILLERY") => TargetType::Artillery,
            Some("ITEM") => TargetType::Item,
            Some("WYVERN_TARGET") => TargetType::WyvernTarget,
            Some("PC_BODY") => TargetType::PcBody,
            Some("GROUND") => TargetType::Ground,
            Some("NONE") => TargetType::None_,
            other => {
                if let Some(raw) = other {
                    source.record_gap(raw, |gaps| &mut gaps.target_types);
                }
                TargetType::Other
            }
        }
    }

    /// Without `affectScope` the skill affects one target.
    pub(super) fn affect_scope(&self, source: &SkillSource<'_>) -> AffectScope {
        match self.text("affectScope") {
            Some("RANGE") => AffectScope::Range,
            Some("POINT_BLANK") => AffectScope::PointBlank,
            Some("PARTY") => AffectScope::Party,
            Some("DEAD_PLEDGE") => AffectScope::DeadPledge,
            Some("FAN") => AffectScope::Fan,
            Some("SQUARE") => AffectScope::Square,
            Some("SQUARE_PB") => AffectScope::SquarePointBlank,
            Some("ALLIANCE") => AffectScope::Alliance,
            Some("PARTY_PLEDGE_ALLY") => AffectScope::PartyPledgeAlly,
            Some("BALAKAS_SCOPE") => AffectScope::Balakas,
            Some("WYVERN_SCOPE") => AffectScope::Wyvern,
            Some("SINGLE") | Some("NONE") | None => AffectScope::Single,
            other => {
                if let Some(raw) = other {
                    source.record_gap(raw, |gaps| &mut gaps.affect_scopes);
                }
                AffectScope::Other
            }
        }
    }

    /// Without `affectObject` the skill affects everyone. The `_PC` names should only affect
    /// players, but are treated like the names without it.
    pub(super) fn affect_object(&self, source: &SkillSource<'_>) -> AffectObject {
        match self.text("affectObject") {
            Some("NOT_FRIEND") | Some("NOT_FRIEND_PC") => AffectObject::NotFriend,
            Some("FRIEND") | Some("FRIEND_PC") => AffectObject::Friend,
            Some("CLAN") => AffectObject::Clan,
            Some("UNDEAD_REAL_ENEMY") => AffectObject::UndeadRealEnemy,
            Some("OBJECT_DEAD_NPC_BODY") => AffectObject::DeadNpcBody,
            Some("WYVERN_OBJECT") => AffectObject::WyvernObject,
            Some("ALL") | None => AffectObject::All,
            other => {
                if let Some(raw) = other {
                    source.record_gap(raw, |gaps| &mut gaps.affect_objects);
                }
                AffectObject::Other
            }
        }
    }

    /// `<usableOnMounts>STRIDER;WYVERN</usableOnMounts>`
    pub(super) fn usable_on_mounts(&self) -> Vec<crate::model::skill::MountKind> {
        self.text("usableOnMounts")
            .unwrap_or("")
            .split(';')
            .filter_map(|name| match name.trim() {
                "STRIDER" => Some(crate::model::skill::MountKind::Strider),
                "WYVERN" => Some(crate::model::skill::MountKind::Wyvern),
                _ => None,
            })
            .collect()
    }

    /// `<affectLimit>min-max</affectLimit>`; a bare value sets min only.
    pub(super) fn affect_limit(&self) -> (i32, i32) {
        let mut parts = self
            .text("affectLimit")
            .unwrap_or("")
            .split('-')
            .map(|p| p.trim().parse::<i32>().unwrap_or(0));
        (parts.next().unwrap_or(0), parts.next().unwrap_or(0))
    }

    /// `<fanRange>` has four numbers: `unknown;startDegree;fanAffectRange;fanAffectAngle`.
    pub(super) fn fan_range(&self) -> [i32; 4] {
        let mut out = [0; 4];
        let parts = self.text("fanRange").unwrap_or("").split(';');
        for (slot, part) in out.iter_mut().zip(parts) {
            *slot = part.trim().parse().unwrap_or(0);
        }
        out
    }

    /// `<abnormalVisualEffect>` is a `;`-separated list of enum names.
    pub(super) fn abnormal_visuals(&self) -> Vec<i16> {
        self.text("abnormalVisualEffect")
            .unwrap_or("")
            .split(';')
            .filter_map(|n| abnormal_visual_index(n.trim()))
            .collect()
    }

    /// Names with `;` between them. They are compared as text, as `abnormal_type` is.
    pub(super) fn abnormal_resists(&self) -> Vec<String> {
        self.text("abnormalResists")
            .unwrap_or("")
            .split(';')
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
            .collect()
    }

    pub(super) fn next_action(&self) -> NextAction {
        match self.text("nextAction") {
            Some("ATTACK") => NextAction::Attack,
            Some("CAST") => NextAction::Cast,
            _ if self.text("nextActionAttack").is_some_and(is_true_trimmed) => NextAction::Attack,
            _ => NextAction::None,
        }
    }
}
