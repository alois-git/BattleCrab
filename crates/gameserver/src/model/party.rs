//! The state of a party and how it shares XP. The packets are in `game_loop/party.rs`.

use enum_ordinalize::Ordinalize;

/// How the party shares loot. The number is what the client sends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Ordinalize)]
#[repr(i32)]
#[ordinalize(ordinal(pub const fn id, doc = "Java `getId()` — the client id, which is the ordinal."))]
#[ordinalize(from_ordinal(pub const fn from_id, doc = "Inverse of [`LootRule::id`] — `None` for an id no rule has."))]
pub enum LootRule {
    FindersKeepers = 0,
    Random = 1,
    RandomIncludingSpoil = 2,
    ByTurn = 3,
    ByTurnIncludingSpoil = 4,
}

impl LootRule {
    /// The client's text for this rule, used in the messages about loot changes.
    pub fn sys_string_id(self) -> i32 {
        match self {
            Self::FindersKeepers => 487,
            Self::Random => 488,
            Self::RandomIncludingSpoil => 798,
            Self::ByTurn => 799,
            Self::ByTurnIncludingSpoil => 800,
        }
    }

    /// Random/by-turn looter selection; the `*_INCLUDING_SPOIL` variants share
    /// the same selection for normal drops and additionally spread spoil loot
    /// (see `includes_spoil`).
    pub fn is_random(self) -> bool {
        matches!(self, Self::Random | Self::RandomIncludingSpoil)
    }
    pub fn is_by_turn(self) -> bool {
        matches!(self, Self::ByTurn | Self::ByTurnIncludingSpoil)
    }

    /// Whether the party also shares spoil. Otherwise it goes to the player who used
    /// Sweeper.
    pub fn includes_spoil(self) -> bool {
        matches!(
            self,
            Self::RandomIncludingSpoil | Self::ByTurnIncludingSpoil
        )
    }
}

/// A party. The members are object ids, and the first one is the leader.
#[derive(Debug, Clone)]
pub struct Party {
    pub members: Vec<i32>,
    pub distribution: LootRule,
    /// An invitation is still open. It ends after 15 seconds without an answer.
    pub pending_invitation: bool,
    pub pending_invite_expiry_tick: u64,
    /// Whose turn it is to get the next item.
    pub item_last_loot: usize,
    /// Generation counter for this party's scheduled tasks (position
    /// broadcast, loot-change timeout): a task with a stale seq no-ops, and
    /// bumping it on disband kills every outstanding task.
    pub seq: u64,
}

impl Party {
    pub fn new(leader: i32, distribution: LootRule, seq: u64) -> Self {
        Self {
            members: vec![leader],
            distribution,
            pending_invitation: false,
            pending_invite_expiry_tick: 0,
            item_last_loot: 0,
            seq,
        }
    }

    pub fn leader(&self) -> i32 {
        self.members[0]
    }

    pub fn is_leader(&self, object_id: i32) -> bool {
        self.leader() == object_id
    }

    pub fn contains(&self, object_id: i32) -> bool {
        self.members.contains(&object_id)
    }
}

/// The XP and SP bonus for 1 to 8 members. A party of 9 gets the bonus for 8. The official
/// C4 server has the same values, but 1.72 for 9 members.
pub const BONUS_EXP_SP: [f64; 8] = [1.0, 1.30, 1.39, 1.50, 1.54, 1.58, 1.63, 1.67];

pub fn base_exp_sp_bonus(members_count: usize) -> f64 {
    if members_count < 2 {
        return 1.0;
    }
    BONUS_EXP_SP[(members_count - 1).min(BONUS_EXP_SP.len() - 1)]
}

/// The party bonus times the party rate. A single player gets no party rate.
pub fn exp_sp_bonus(members_count: usize, party_rate: f64) -> f64 {
    if members_count < 2 {
        base_exp_sp_bonus(members_count)
    } else {
        base_exp_sp_bonus(members_count) * party_rate
    }
}

/// How much of the reward a member keeps, in percent. It depends on how many levels the
/// member is below the highest one. A gap outside all ranges gives nothing.
pub fn highfive_cutoff_percent(
    level_diff: i32,
    gaps: &[(i32, i32)],
    percents: &[i32],
) -> Option<i32> {
    gaps.iter()
        .zip(percents)
        .find(|((from, to), _)| level_diff >= *from && level_diff <= *to)
        .map(|(_, &p)| p)
}

/// The members whose level is high enough to share the XP, by `PartyXpCutoffMethod`. Takes
/// `(object_id, level)` pairs and returns object ids.
pub fn valid_members(
    members: &[(i32, i32)],
    top_level: i32,
    method: &str,
    cutoff_level: i32,
    cutoff_percent: f64,
) -> Vec<i32> {
    match method {
        "level" => members
            .iter()
            .filter(|(_, lvl)| top_level - lvl <= cutoff_level)
            .map(|&(id, _)| id)
            .collect(),
        "percentage" => {
            let sq_sum: i64 = members.iter().map(|&(_, l)| (l as i64) * (l as i64)).sum();
            members
                .iter()
                .filter(|&&(_, l)| (l as i64) * (l as i64) * 100 >= sq_sum * cutoff_percent as i64)
                .map(|&(id, _)| id)
                .collect()
        }
        "auto" => {
            let n = members.len() as i64;
            if n < 2 {
                return members.iter().map(|&(id, _)| id).collect();
            }
            let sq_sum: i64 = members.iter().map(|&(_, l)| (l as i64) * (l as i64)).sum();
            members
                .iter()
                .filter(|&&(_, l)| (l as i64) * (l as i64) >= sq_sum / (n * n))
                .map(|&(id, _)| id)
                .collect()
        }
        // "highfive" and "none" keep everyone (the highfive gap table is
        // applied per member afterwards).
        _ => members.iter().map(|&(id, _)| id).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The client sends these numbers, so they must not change.
    #[test]
    fn loot_rule_ids_match_java_and_round_trip() {
        let expected = [
            (LootRule::FindersKeepers, 0),
            (LootRule::Random, 1),
            (LootRule::RandomIncludingSpoil, 2),
            (LootRule::ByTurn, 3),
            (LootRule::ByTurnIncludingSpoil, 4),
        ];
        for (rule, id) in expected {
            assert_eq!(rule.id(), id, "{rule:?}");
            assert_eq!(LootRule::from_id(id), Some(rule));
        }
        for id in [i32::MIN, -1, 5, i32::MAX] {
            assert_eq!(LootRule::from_id(id), None, "{id}");
        }
    }

    #[test]
    fn bonus_ladder_matches_java() {
        assert_eq!(base_exp_sp_bonus(1), 1.0);
        assert_eq!(base_exp_sp_bonus(2), 1.3);
        assert_eq!(base_exp_sp_bonus(3), 1.39);
        assert_eq!(base_exp_sp_bonus(8), 1.67);
        assert_eq!(base_exp_sp_bonus(9), 1.67, "capped at the table end");
        assert_eq!(exp_sp_bonus(1, 70.0), 1.0, "solo never gets the party rate");
        assert_eq!(exp_sp_bonus(2, 70.0), 1.3 * 70.0);
    }

    #[test]
    fn highfive_gaps_match_dist_config() {
        let gaps = [(0, 9), (10, 14), (15, 99)];
        let pct = [100, 30, 0];
        assert_eq!(highfive_cutoff_percent(0, &gaps, &pct), Some(100));
        assert_eq!(highfive_cutoff_percent(9, &gaps, &pct), Some(100));
        assert_eq!(highfive_cutoff_percent(10, &gaps, &pct), Some(30));
        assert_eq!(highfive_cutoff_percent(14, &gaps, &pct), Some(30));
        assert_eq!(highfive_cutoff_percent(15, &gaps, &pct), Some(0));
        assert_eq!(
            highfive_cutoff_percent(-1, &gaps, &pct),
            None,
            "below every range"
        );
    }

    #[test]
    fn valid_members_level_method() {
        let members = [(1, 20), (2, 10), (3, 4)];
        assert_eq!(valid_members(&members, 20, "level", 15, 3.0), vec![1, 2]);
        assert_eq!(
            valid_members(&members, 20, "highfive", 15, 3.0),
            vec![1, 2, 3]
        );
        assert_eq!(valid_members(&members, 20, "none", 15, 3.0), vec![1, 2, 3]);
    }
}
