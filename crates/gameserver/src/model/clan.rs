//! Clans with their members, ranks, sub-units, alliances and crests.

/// A member of a clan, online or not. Whether the member is online is not stored here.
#[derive(Debug, Clone)]
pub struct ClanMember {
    pub char_id: i32,
    pub name: String,
    pub level: i32,
    pub class_id: i32,
    pub sex: i32,
    pub race: i32,
    /// The member's rank: 1 for the leader, see [`default_rank_of_unit`] for the others. The rank
    /// decides the privileges.
    pub power_grade: i32,
    /// The title, shown in the member's details.
    pub title: String,
    /// The unit of the member: 0 is the main clan, -1 the academy, 100 and 200 the royal
    /// guards, 1001, 1002, 2001 and 2002 the orders of knights.
    pub pledge_type: i32,
    /// The partner in the academy: the apprentice of a sponsor, or the sponsor of an
    /// apprentice.
    pub apprentice: i32,
    pub sponsor: i32,
}

#[derive(Debug, Clone)]
pub struct Clan {
    pub id: i32,
    pub name: String,
    pub leader_id: i32,
    pub level: i32,
    /// Always within ±[`MAX_REPUTATION`].
    pub reputation_score: i32,
    /// The id of the clan's castle, 0 for none. This is the only place that stores who owns
    /// a castle.
    pub castle_id: i32,
    pub members: Vec<ClanMember>,
    /// The level of each clan skill by skill id. Each member gets the skills that their
    /// rank allows.
    pub skills: std::collections::HashMap<i32, i32>,
    /// The clan warehouse. Its items are saved with the clan id as the owner.
    pub warehouse: crate::model::inventory::Warehouse,
    /// After dismissing a member, the clan cannot invite anyone until this time.
    pub char_penalty_expiry_time: i64,
    /// When a clan that its leader has dissolved disappears, or 0.
    pub dissolving_expiry_time: i64,
    /// The privileges of each rank, as a bitmask. A rank without an entry has none.
    pub rank_privs: std::collections::HashMap<i32, i32>,
    /// The next clan leader, who takes over in the daily task, or 0.
    pub new_leader_id: i32,
    /// The academy, up to two royal guards and up to four orders of knights, by unit id.
    pub sub_pledges: std::collections::HashMap<i32, SubPledge>,
    /// The alliance of the clan, 0 for none. It has the id of the leading clan.
    pub ally_id: i32,
    pub ally_name: String,
    /// What the clan may not do because of a recent change in its alliance, and until when.
    /// See [`ALLY_PENALTY_TYPE_CLAN_LEAVED`].
    pub ally_penalty_expiry_time: i64,
    pub ally_penalty_type: i32,
    /// Ids in [`crate::world::World::crests`], 0 for none.
    pub crest_id: i32,
    pub crest_large_id: i32,
    pub ally_crest_id: i32,
}

impl Clan {
    pub fn leader_name(&self) -> &str {
        self.members
            .iter()
            .find(|m| m.char_id == self.leader_id)
            .map(|m| m.name.as_str())
            .unwrap_or("")
    }

    pub fn member(&self, char_id: i32) -> Option<&ClanMember> {
        self.members.iter().find(|m| m.char_id == char_id)
    }

    /// Finds a member by name, in upper or lower case, because players type the name.
    pub fn member_by_name(&self, name: &str) -> Option<&ClanMember> {
        self.members
            .iter()
            .find(|m| m.name.eq_ignore_ascii_case(name))
    }

    /// The member with this name, if they can become the captain of a sub-unit. They must
    /// be in the main clan and must not already be the captain of one.
    pub fn eligible_subunit_captain(&self, name: &str) -> Option<&ClanMember> {
        self.member_by_name(name)
            .filter(|m| m.pledge_type == 0)
            .filter(|m| self.leader_sub_pledge_of(m.char_id) == 0)
    }

    /// The sub-unit holding `name`, matched case-insensitively like
    /// [`member_by_name`](Self::member_by_name).
    pub fn sub_pledge_by_name(&self, name: &str) -> Option<&SubPledge> {
        self.sub_pledges
            .values()
            .find(|sp| sp.name.eq_ignore_ascii_case(name))
    }

    /// The pledge class of a member, which decides the crown above the character's head. It
    /// depends on the clan level, the member's unit and whether they lead one. Below clan
    /// level 4 it is 0 for everyone.
    pub fn pledge_class_of(&self, char_id: i32) -> u8 {
        let is_leader = char_id == self.leader_id;
        let pledge_type = self.member(char_id).map(|m| m.pledge_type).unwrap_or(0);
        let level = self.level;
        if level < 4 {
            return 0;
        }
        if level == 4 {
            return if is_leader { 3 } else { 0 };
        }
        if level == 5 {
            return if is_leader { 4 } else { 2 };
        }
        // For level 6 and higher. A clan of level 6 has no orders of knights yet, so its
        // leader and captains get one less.
        let leader_val: i32 = if level == 6 { 5 } else { level };
        let default_member: i32 = level - 3; // 6→3, 7→4, …, 11→8
        let royal_member: i32 = level - 4; // 6→2, …, 11→7
        let knight_member: i32 = level - 5; // only reachable level 7..=11: 7→2 … 11→6
        let class: i32 = match pledge_type {
            SUBUNIT_ACADEMY => 1,
            SUBUNIT_ROYAL1 | SUBUNIT_ROYAL2 => royal_member,
            SUBUNIT_KNIGHT1 | SUBUNIT_KNIGHT2 | SUBUNIT_KNIGHT3 | SUBUNIT_KNIGHT4 => knight_member,
            _ if is_leader => leader_val,
            _ => match self.leader_sub_pledge_of(char_id) {
                SUBUNIT_ROYAL1 | SUBUNIT_ROYAL2 => default_member + if level == 6 { 1 } else { 2 },
                SUBUNIT_KNIGHT1 | SUBUNIT_KNIGHT2 | SUBUNIT_KNIGHT3 | SUBUNIT_KNIGHT4 => {
                    default_member + 1
                }
                _ => default_member,
            },
        };
        class as u8
    }
}

pub const MAX_REPUTATION: i32 = 100_000_000;

impl Clan {
    /// Adds to the reputation, which can be negative, and returns the new value. The caller
    /// updates the clan skills and tells the members.
    pub fn add_reputation_score(&mut self, value: i32) -> i32 {
        self.reputation_score = self
            .reputation_score
            .saturating_add(value)
            .clamp(-MAX_REPUTATION, MAX_REPUTATION);
        self.reputation_score
    }
}

/// All 24 privileges, which the leader has.
pub const ALL_CLAN_PRIVILEGES: i32 = (1 << 24) - 1;

/// A sub-unit of a clan.
#[derive(Debug, Clone)]
pub struct SubPledge {
    pub id: i32,
    pub name: String,
    /// 0 when the unit has no captain. The academy never has one.
    pub leader_id: i32,
}

pub const SUBUNIT_ROYAL1: i32 = 100;
pub const SUBUNIT_ROYAL2: i32 = 200;
pub const SUBUNIT_KNIGHT1: i32 = 1001;
pub const SUBUNIT_KNIGHT2: i32 = 1002;
pub const SUBUNIT_KNIGHT3: i32 = 2001;
pub const SUBUNIT_KNIGHT4: i32 = 2002;

impl Clan {
    /// The id of the unit that this character leads, or 0.
    pub fn leader_sub_pledge_of(&self, leader_id: i32) -> i32 {
        self.sub_pledges
            .values()
            .find(|sp| sp.leader_id != 0 && sp.leader_id == leader_id)
            .map(|sp| sp.id)
            .unwrap_or(0)
    }

    /// The next free unit of the requested kind, or 0 if all are taken.
    pub fn available_pledge_type(&self, requested: i32) -> i32 {
        if !self.sub_pledges.contains_key(&requested) {
            return requested;
        }
        match requested {
            SUBUNIT_ROYAL1 => self.available_pledge_type(SUBUNIT_ROYAL2),
            SUBUNIT_KNIGHT1 => self.available_pledge_type(SUBUNIT_KNIGHT2),
            SUBUNIT_KNIGHT2 => self.available_pledge_type(SUBUNIT_KNIGHT3),
            SUBUNIT_KNIGHT3 => self.available_pledge_type(SUBUNIT_KNIGHT4),
            _ => 0, // SUBUNIT_ACADEMY, SUBUNIT_ROYAL2, SUBUNIT_KNIGHT4: no fallback
        }
    }
}

// The Interlude client sends and draws these bits. Later chronicles have one more
// clan right before the clan hall rights, which moves all the following ones.

/// May invite players into the clan.
pub const CL_JOIN_CLAN: i32 = 1 << 1;
/// May give titles to members (`RequestGiveNickName`).
pub const CL_GIVE_TITLE: i32 = 1 << 2;

/// May take items out of the clan warehouse.
pub const CL_VIEW_WAREHOUSE: i32 = 1 << 3;

/// May dismiss members.
pub const CL_DISMISS: i32 = 1 << 6;

pub const SUBUNIT_ACADEMY: i32 = -1;

/// May change the ranks of members.
pub const CL_MANAGE_RANKS: i32 = 1 << 4;

/// May declare and end clan wars.
pub const CL_PLEDGE_WAR: i32 = 1 << 5;

/// May give an academy member a sponsor (`RequestPledgeSetAcademyMaster`).
pub const CL_APPRENTICE: i32 = 1 << 8;

/// May set and delete the clan crests.
pub const CL_REGISTER_CREST: i32 = 1 << 7;

/// May manage the manor of the castle.
pub const CS_MANOR_ADMIN: i32 = 1 << 16;

/// May register the clan for a castle siege.
pub const CS_MANAGE_SIEGE: i32 = 1 << 17;

/// May open and close the castle gates, and use the teleports of the doormen.
pub const CS_OPEN_DOOR: i32 = 1 << 15;

/// May use the rented functions of the castle.
pub const CS_USE_FUNCTIONS: i32 = 1 << 18;

/// May banish strangers from the castle.
pub const CS_DISMISS: i32 = 1 << 19;

/// May buy functions, doors and traps for the castle.
pub const CS_SET_FUNCTIONS: i32 = 1 << 22;

/// May use the vault of the castle.
pub const CS_TAXES: i32 = 1 << 20;

/// May buy mercenary tickets.
pub const CS_MERCENARIES: i32 = 1 << 21;

/// May open and close the doors of the clan hall.
pub const CH_OPEN_DOOR: i32 = 1 << 10;
/// May use the functions of the clan hall.
pub const CH_OTHER_RIGHTS: i32 = 1 << 11;
/// May banish strangers from the clan hall.
pub const CH_DISMISS: i32 = 1 << 13;
/// May buy functions for the clan hall.
pub const CH_SET_FUNCTIONS: i32 = 1 << 14;

/// Bid in clan hall auctions and put the clan's own hall up for sale.
pub const CH_AUCTION: i32 = 1 << 12;

/// The values of `crests.type`.
pub const CREST_TYPE_PLEDGE: i32 = 1;
pub const CREST_TYPE_PLEDGE_LARGE: i32 = 2;
pub const CREST_TYPE_ALLY: i32 = 3;

/// The image of a crest.
#[derive(Debug, Clone)]
pub struct Crest {
    pub id: i32,
    pub data: Vec<u8>,
    pub kind: i32,
}

/// Why the clan is limited after a change in its alliance.
pub const ALLY_PENALTY_TYPE_CLAN_LEAVED: i32 = 1;
pub const ALLY_PENALTY_TYPE_CLAN_DISMISSED: i32 = 2;
pub const ALLY_PENALTY_TYPE_DISMISS_CLAN: i32 = 3;
pub const ALLY_PENALTY_TYPE_DISSOLVE_ALLY: i32 = 4;

/// The only privileges that the academy (rank 9) can have.
pub const RANK9_PRIVS_MASK: i32 = CL_VIEW_WAREHOUSE | CH_OPEN_DOOR | CS_OPEN_DOOR;

pub const LEADER_RANK: i32 = 1;

/// The rank that a member gets on entering a unit.
pub fn default_rank_of_unit(pledge_type: i32) -> i32 {
    match pledge_type {
        SUBUNIT_ACADEMY => 9,
        SUBUNIT_ROYAL1 | SUBUNIT_ROYAL2 => 7,
        SUBUNIT_KNIGHT1 | SUBUNIT_KNIGHT2 | SUBUNIT_KNIGHT3 | SUBUNIT_KNIGHT4 => 8,
        _ => 6,
    }
}

impl Clan {
    pub fn rank_privs_of(&self, rank: i32) -> i32 {
        self.rank_privs.get(&rank).copied().unwrap_or(0)
    }
}

impl Clan {
    /// How many members a unit can have at this clan level.
    pub fn max_members_of(&self, pledge_type: i32) -> usize {
        match pledge_type {
            0 => match self.level {
                0 => 10,
                1 => 15,
                2 => 20,
                3 => 30,
                _ => 40,
            },
            -1 => 20,
            100 | 200 => {
                if self.level == 11 {
                    30
                } else {
                    20
                }
            }
            1001 | 1002 | 2001 | 2002 => {
                if self.level >= 9 {
                    25
                } else {
                    10
                }
            }
            _ => 0,
        }
    }

    pub fn sub_pledge_members_count(&self, pledge_type: i32) -> usize {
        self.members
            .iter()
            .filter(|m| m.pledge_type == pledge_type)
            .count()
    }
}

impl Clan {
    /// Whether the character has the privilege. The leader has all of them.
    pub fn has_privilege(&self, char_id: i32, member_privs: i32, privilege: i32) -> bool {
        char_id == self.leader_id || (member_privs & privilege) != 0
    }
}

/// One clan has declared war on another. Both clans can only fight freely if the other one
/// has declared war as well.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClanWarDeclaration {
    pub declarer_id: i32,
    pub target_id: i32,
}

/// A row of the table `clan_wars`. The row of a stopped war stays until the clan can
/// declare war on the same clan again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoredClanWar {
    pub declaration: ClanWarDeclaration,
    /// `None` while the war goes on.
    pub can_declare_again_at_millis: Option<i64>,
}

#[cfg(test)]
mod pledge_class_tests {
    use super::*;

    fn clan_at(level: i32, leader: i32, members: Vec<(i32, i32)>) -> Clan {
        Clan {
            id: 1,
            name: "T".into(),
            leader_id: leader,
            level,
            reputation_score: 0,
            castle_id: 0,
            members: members
                .iter()
                .map(|&(id, pt)| ClanMember {
                    char_id: id,
                    name: format!("P{id}"),
                    level: 1,
                    class_id: 0,
                    sex: 0,
                    race: 0,
                    power_grade: 5,
                    title: String::new(),
                    pledge_type: pt,
                    apprentice: 0,
                    sponsor: 0,
                })
                .collect(),
            skills: Default::default(),
            warehouse: Default::default(),
            char_penalty_expiry_time: 0,
            dissolving_expiry_time: 0,
            rank_privs: Default::default(),
            new_leader_id: 0,
            sub_pledges: Default::default(),
            ally_id: 0,
            ally_name: String::new(),
            ally_penalty_expiry_time: 0,
            ally_penalty_type: 0,
            crest_id: 0,
            crest_large_id: 0,
            ally_crest_id: 0,
        }
    }

    /// Every rank for the clan levels 4 to 11, as `(level, leader, member, academy, royal
    /// guard member, knight order member, royal guard captain, knight order captain)`.
    #[test]
    fn matches_java_calculate_pledge_class_table() {
        // level 4: leader 3, member 0 (no sub-units possible).
        {
            let c = clan_at(4, 1, vec![(1, 0), (2, 0)]);
            assert_eq!(c.pledge_class_of(1), 3);
            assert_eq!(c.pledge_class_of(2), 0);
        }
        // level 5: leader 4, member 2 (still no per-pledge-type split).
        {
            let c = clan_at(5, 1, vec![(1, 0), (2, 0), (2, -1)]);
            assert_eq!(c.pledge_class_of(1), 4);
            assert_eq!(c.pledge_class_of(2), 2);
        }
        // (leader, default_member, academy, royal_member, royal_captain,
        //  knight_member, knight_captain) per level 6..=11.
        let table: &[(i32, u8, u8, u8, u8, u8, Option<u8>, Option<u8>)] = &[
            (6, 5, 3, 1, 2, 4, None, None),
            (7, 7, 4, 1, 3, 6, Some(2), Some(5)),
            (8, 8, 5, 1, 4, 7, Some(3), Some(6)),
            (9, 9, 6, 1, 5, 8, Some(4), Some(7)),
            (10, 10, 7, 1, 6, 9, Some(5), Some(8)),
            (11, 11, 8, 1, 7, 10, Some(6), Some(9)),
        ];
        for &(
            level,
            leader,
            default_member,
            academy,
            royal_member,
            royal_captain,
            knight_member,
            knight_captain,
        ) in table
        {
            let mut members = vec![
                (1, 0),   // leader, main pledge
                (2, 0),   // plain main-pledge member
                (3, -1),  // academy member
                (4, 100), // royal-unit member
                (5, 0),   // the royal captain: main-pledge member who leads unit 100
            ];
            let mut c = clan_at(level, 1, members.clone());
            c.sub_pledges.insert(
                100,
                SubPledge {
                    id: 100,
                    name: "Royal".into(),
                    leader_id: 5,
                },
            );
            assert_eq!(c.pledge_class_of(1), leader, "level {level} leader");
            assert_eq!(
                c.pledge_class_of(2),
                default_member,
                "level {level} plain member"
            );
            assert_eq!(c.pledge_class_of(3), academy, "level {level} academy");
            assert_eq!(
                c.pledge_class_of(4),
                royal_member,
                "level {level} royal member"
            );
            assert_eq!(
                c.pledge_class_of(5),
                royal_captain,
                "level {level} royal captain"
            );

            if let (Some(km), Some(kc)) = (knight_member, knight_captain) {
                members.push((6, 1001)); // knight-unit member
                members.push((7, 0)); // the knight captain
                c = clan_at(level, 1, members.clone());
                c.sub_pledges.insert(
                    100,
                    SubPledge {
                        id: 100,
                        name: "Royal".into(),
                        leader_id: 5,
                    },
                );
                c.sub_pledges.insert(
                    1001,
                    SubPledge {
                        id: 1001,
                        name: "Knights".into(),
                        leader_id: 7,
                    },
                );
                assert_eq!(c.pledge_class_of(6), km, "level {level} knight member");
                assert_eq!(c.pledge_class_of(7), kc, "level {level} knight captain");
            }
        }
    }
}
