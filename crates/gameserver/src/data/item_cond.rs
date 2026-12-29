//! The conditions for using or equipping an item, from `data/stats/items/*.xml`.
//!
//! An item can have several condition blocks, and all must be true. Each has its own
//! message for the player, so they are kept apart. Inside a block, `<and>`, `<or>` and
//! `<not>` combine conditions on the player or the target.
//!
//! An unknown attribute is ignored. A block in which nothing is known is ignored as well,
//! so the item can then be used.
//!
//! Skills have conditions of their own
//! ([`crate::model::skill::condition::SkillCondition`]).
//! [`crate::game_loop::items::conditions`] checks the ones here.

use serde::{Deserialize, Serialize};

use crate::enums::Race;

/// One `<cond>` block: the tree, plus the message its failure sends.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemCondition {
    pub node: Cond,
    pub message: CondMessage,
}

/// What the player is told when a condition fails: a text or a system message. `msg` wins
/// when both are given.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum CondMessage {
    /// No `msg`/`msgId` on the block: the refusal is silent.
    #[default]
    Silent,
    /// `msg="…"`: a plain text.
    Text(String),
    /// `msgId="…"`: a system message, with the name of the item if `addName="1"`.
    Sm { id: i16, add_name: bool },
}

/// One condition, or several combined. A `<player>` with several attributes becomes an
/// [`Cond::And`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Cond {
    And(Vec<Cond>),
    Or(Vec<Cond>),
    Not(Box<Cond>),

    /// `races="HUMAN,ELF"`. Never true for a pet.
    Race(Vec<Race>),
    /// `level="80"`: the lowest level. For a pet's item it is the pet's level.
    Level(i32),
    IsHero(bool),
    IsNoble(bool),
    IsPvpFlagged(bool),
    /// `academy="true"`: a member of a clan academy. An item that is already worn stays on
    /// when its wearer leaves the academy.
    Academy,
    /// `pkCount="0"`: the highest PK count allowed.
    PkCount(i32),
    /// `pledgeClass="4"`: the lowest rank in the clan. A clan leader always passes, and -1
    /// means only leaders.
    PledgeClass(i32),
    /// `clanHall="36, 37"`. -1 means any hall, and 0 means a player without a clan.
    HasClanHall(Vec<i32>),
    /// `castle="-1"`. -1 means any castle.
    HasCastle(i32),
    /// `sex="1"`. 1 is female.
    Sex(i32),
    /// `categoryType="STRIDER"`: a group in `CategoryData.xml`. It is checked with a
    /// player's class id or a pet's NPC id.
    CategoryType(Vec<String>),
}

/// The message of a condition block. `msg` wins over `msgId`, and `addName` only counts
/// together with a positive `msgId`.
pub(crate) fn message_from(
    msg: Option<String>,
    msg_id: Option<&str>,
    add_name: Option<&str>,
) -> CondMessage {
    if let Some(text) = msg {
        return CondMessage::Text(text);
    }
    let Some(id) = msg_id.and_then(decode_i32) else {
        return CondMessage::Silent;
    };
    CondMessage::Sm {
        id: id as i16,
        add_name: add_name.is_some() && id > 0,
    }
}

/// The conditions of a `<player>` element. Returns `None` if no attribute is known.
pub(crate) fn player_condition(attrs: &[(String, String)]) -> Option<Cond> {
    let mut out: Vec<Cond> = Vec::new();
    for (name, value) in attrs {
        // Attribute names are compared in lowercase. An attribute with an invalid number is
        // ignored.
        let leaf = match name.to_ascii_lowercase().as_str() {
            "races" => Some(Cond::Race(
                value
                    .split(',')
                    .filter_map(|r| Race::from_name(r.trim()))
                    .collect(),
            )),
            "level" => decode_i32(value).map(Cond::Level),
            "ishero" => Some(Cond::IsHero(parse_bool(value))),
            "isnoble" => Some(Cond::IsNoble(parse_bool(value))),
            "ispvpflagged" => Some(Cond::IsPvpFlagged(parse_bool(value))),
            "academy" => Some(Cond::Academy),
            "pkcount" => decode_i32(value).map(Cond::PkCount),
            "pledgeclass" => decode_i32(value).map(Cond::PledgeClass),
            "clanhall" => Some(Cond::HasClanHall(int_list(value))),
            "castle" => decode_i32(value).map(Cond::HasCastle),
            "sex" => decode_i32(value).map(Cond::Sex),
            "categorytype" => Some(Cond::CategoryType(
                value
                    .split(',')
                    .map(|c| c.trim().to_string())
                    .filter(|c| !c.is_empty())
                    .collect(),
            )),
            // Ignore an unknown attribute.
            _ => continue,
        };
        if let Some(leaf) = leaf {
            out.push(leaf);
        }
    }
    join_and(out)
}

/// One condition stays as it is, several become an [`Cond::And`], and none gives `None`.
fn join_and(mut conds: Vec<Cond>) -> Option<Cond> {
    match conds.len() {
        0 => None,
        1 => conds.pop(),
        _ => Some(Cond::And(conds)),
    }
}

/// Parses a number, with or without a minus sign.
fn decode_i32(value: &str) -> Option<i32> {
    value.trim().parse().ok()
}

/// Parses a list of numbers with commas between them.
fn int_list(value: &str) -> Vec<i32> {
    value.split(',').filter_map(decode_i32).collect()
}

/// Only "true" is true, in any case.
fn parse_bool(value: &str) -> bool {
    value.trim().eq_ignore_ascii_case("true")
}

impl Cond {
    /// All single conditions in this tree, for the tests.
    #[cfg(test)]
    pub(crate) fn leaves(&self) -> Vec<&Cond> {
        match self {
            Cond::And(cs) | Cond::Or(cs) => cs.iter().flat_map(Cond::leaves).collect(),
            Cond::Not(c) => c.leaves(),
            leaf => vec![leaf],
        }
    }
}

/// Builds the tree of a condition block while the file is read from top to bottom. Outside
/// a block it is empty.
///
/// A block and a `<not>` only take their first element, and any others are ignored. `<and>`
/// and `<or>` take all of them.
#[derive(Debug, Default)]
pub(crate) struct CondBuilder {
    stack: Vec<Frame>,
    message: CondMessage,
}

#[derive(Debug)]
struct Frame {
    kind: Group,
    children: Vec<Cond>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Group {
    /// The `<cond>` element itself: keeps its first child.
    Root,
    And,
    Or,
    /// `<not>`: keeps its first child, negated.
    Not,
}

impl CondBuilder {
    /// Starts a block. Its message is an attribute of the block and not of the conditions
    /// in it.
    pub(crate) fn begin(&mut self, message: CondMessage) {
        self.stack.clear();
        self.message = message;
        self.stack.push(Frame {
            kind: Group::Root,
            children: Vec::new(),
        });
    }

    /// Are we inside a `<cond>` block? The loop uses this to route `<player>`
    /// and the logic elements, which are otherwise ordinary element names.
    pub(crate) fn is_open(&self) -> bool {
        !self.stack.is_empty()
    }

    /// Opens a group (`<and>`, `<or>` or `<not>`). Other names are ignored.
    pub(crate) fn open_group(&mut self, name: &str) {
        let kind = match name {
            "and" => Group::And,
            "or" => Group::Or,
            "not" => Group::Not,
            _ => return,
        };
        self.stack.push(Frame {
            kind,
            children: Vec::new(),
        });
    }

    /// The end tag: the group becomes one condition of the group around it.
    pub(crate) fn close_group(&mut self, name: &str) {
        if !matches!(name, "and" | "or" | "not") || self.stack.len() < 2 {
            return;
        }
        let frame = self.stack.pop().expect("checked len");
        if let Some(node) = frame.fold() {
            self.push(node);
        }
    }

    /// Adds the conditions of a `<player>` or `<target>`. `None` is ignored.
    pub(crate) fn push_leaf(&mut self, leaf: Option<Cond>) {
        if let Some(leaf) = leaf {
            self.push(leaf);
        }
    }

    fn push(&mut self, node: Cond) {
        if let Some(frame) = self.stack.last_mut() {
            frame.children.push(node);
        }
    }

    /// Ends the block. Returns `None` if nothing in it was known.
    pub(crate) fn finish(&mut self) -> Option<ItemCondition> {
        let root = self.stack.drain(..).next()?;
        // Anything still open is a malformed block; its frames go with the
        // drain above, so the next `<cond>` starts clean either way.
        self.stack.clear();
        Some(ItemCondition {
            node: root.fold()?,
            message: std::mem::take(&mut self.message),
        })
    }
}

impl Frame {
    fn fold(mut self) -> Option<Cond> {
        match self.kind {
            // Only the first element counts.
            Group::Root => self.children.drain(..).next(),
            Group::Not => self
                .children
                .drain(..)
                .next()
                .map(|c| Cond::Not(Box::new(c))),
            Group::And | Group::Or => {
                if self.children.is_empty() {
                    // An empty `<and>` is true and an empty `<or>` is false.
                    return Some(match self.kind {
                        Group::Or => Cond::Or(Vec::new()),
                        _ => Cond::And(Vec::new()),
                    });
                }
                Some(match self.kind {
                    Group::Or => Cond::Or(self.children),
                    _ => Cond::And(self.children),
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::dist;

    fn attrs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect()
    }

    #[test]
    fn one_attribute_stays_bare_and_several_join_into_an_and() {
        assert_eq!(
            player_condition(&attrs(&[("sex", "1")])),
            Some(Cond::Sex(1)),
            "joinAnd leaves a single condition alone"
        );
        assert_eq!(
            player_condition(&attrs(&[("sex", "1"), ("level", "40")])),
            Some(Cond::And(vec![Cond::Sex(1), Cond::Level(40)])),
            "two attributes become ConditionLogicAnd, in document order"
        );
    }

    #[test]
    fn an_unknown_attribute_is_dropped_but_its_siblings_still_build() {
        // The unknown attribute is ignored, and `races` still counts.
        assert_eq!(
            player_condition(&attrs(&[("hairColour", "3"), ("races", "ORC")])),
            Some(Cond::Race(vec![Race::Orc]))
        );
        // Without any known attribute there is no condition.
        assert_eq!(player_condition(&attrs(&[("hairColour", "3")])), None);
    }

    #[test]
    fn message_reads_msg_first_then_msg_id_with_add_name() {
        assert_eq!(
            message_from(Some("nope".into()), Some("113"), Some("1")),
            CondMessage::Text("nope".into()),
            "`msg` wins"
        );
        assert_eq!(
            message_from(None, Some("113"), Some("1")),
            CondMessage::Sm {
                id: 113,
                add_name: true
            }
        );
        assert_eq!(
            message_from(None, Some("113"), None),
            CondMessage::Sm {
                id: 113,
                add_name: false
            }
        );
        assert_eq!(message_from(None, None, Some("1")), CondMessage::Silent);
    }

    /// Counts the conditions of all items by attribute. The numbers were counted in the
    /// files, so a condition that the parser loses shows up here.
    #[test]
    fn the_dist_parses_to_the_blocks_the_datapack_declares() {
        let data = dist::items();
        let mut blocks = 0usize;
        let mut tally: std::collections::BTreeMap<&'static str, usize> = Default::default();
        for t in data.all() {
            for c in &t.pre_conditions {
                blocks += 1;
                for leaf in c.node.leaves() {
                    *tally.entry(leaf_name(leaf)).or_default() += 1;
                }
            }
        }
        assert_eq!(blocks, 501, "<conditions> blocks across stats/items");
        let expected: &[(&str, usize)] = &[
            ("races", 321),
            ("categoryType", 74),
            ("level", 41),
            ("pledgeClass", 21),
            ("pkCount", 16),
            ("sex", 13),
            ("isHero", 12),
            ("castle", 11),
            ("academy", 10),
            ("clanHall", 1),
            ("isNoble", 1),
            ("isPvpFlagged", 1),
        ];
        for (name, count) in expected {
            assert_eq!(tally.get(name), Some(count), "{name} conditions");
        }
        assert_eq!(
            tally.len(),
            expected.len(),
            "no condition kind outside the expected set: {tally:?}"
        );
    }

    /// Three items in full, because the counts above do not show how conditions are
    /// combined.
    #[test]
    fn nesting_and_messages_survive_the_parse() {
        let data = dist::items();
        // 8723, "Life Stone: level 46": a minimum level and a message with the item's name.
        let stone = data.get(8723).expect("item 8723");
        assert_eq!(stone.pre_conditions.len(), 1);
        assert_eq!(stone.pre_conditions[0].node, Cond::Level(46));
        assert_eq!(
            stone.pre_conditions[0].message,
            CondMessage::Sm {
                id: 113,
                add_name: true
            }
        );
        // 6902, "Pledge Shield": an `<and>` of two `<player>` elements, which is one block
        // and not two.
        let shield = data.get(6902).expect("item 6902");
        assert_eq!(
            shield.pre_conditions.len(),
            1,
            "one block holding an <and>, not two blocks"
        );
        assert_eq!(
            shield.pre_conditions[0].node,
            Cond::And(vec![
                Cond::Race(vec![
                    Race::Human,
                    Race::Elf,
                    Race::DarkElf,
                    Race::Orc,
                    Race::Dwarf
                ]),
                Cond::HasClanHall(vec![-1]),
            ])
        );
    }

    fn leaf_name(leaf: &Cond) -> &'static str {
        match leaf {
            Cond::Race(_) => "races",
            Cond::Level(_) => "level",
            Cond::IsHero(_) => "isHero",
            Cond::IsNoble(_) => "isNoble",
            Cond::IsPvpFlagged(_) => "isPvpFlagged",
            Cond::Academy => "academy",
            Cond::PkCount(_) => "pkCount",
            Cond::PledgeClass(_) => "pledgeClass",
            Cond::HasClanHall(_) => "clanHall",
            Cond::HasCastle(_) => "castle",
            Cond::Sex(_) => "sex",
            Cond::CategoryType(_) => "categoryType",
            Cond::And(_) | Cond::Or(_) | Cond::Not(_) => "logic",
        }
    }
}
