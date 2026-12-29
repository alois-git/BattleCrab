//! The shortcut bar and the macros of a player. The client runs the macros itself. The
//! server only stores them and sends them back.

use std::collections::BTreeMap;

use enum_ordinalize::Ordinalize;

use super::components::player::{Macros, Shortcuts};

/// The number of slots on a page. The client sends `slot + page × 12`.
pub const MAX_SHORTCUTS_PER_BAR: i32 = 12;

/// The id of the first macro.
pub const FIRST_MACRO_ID: i32 = 1000;

/// What a shortcut starts. The packets and the database use the number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Ordinalize)]
#[repr(i32)]
#[ordinalize(ordinal(pub const fn ordinal, doc = "Java `ordinal()` — the client wire value and the stored `type` column."))]
#[ordinalize(from_ordinal(const fn checked_from_ordinal, doc = "`values()[ordinal]`, `None` for an ordinal no variant has."))]
pub enum ShortcutType {
    None = 0,
    Item = 1,
    Skill = 2,
    Action = 3,
    Macro = 4,
    Recipe = 5,
    Bookmark = 6,
}

impl ShortcutType {
    /// An unknown number gives `None`.
    pub fn from_ordinal(v: i32) -> Self {
        Self::checked_from_ordinal(v).unwrap_or(Self::None)
    }
}

/// What a line of a macro does. The packets and the database use the number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Ordinalize)]
#[repr(i32)]
#[ordinalize(ordinal(pub const fn ordinal, doc = "Java `ordinal()` — the wire value and the `commands` encoding."))]
#[ordinalize(from_ordinal(const fn checked_from_ordinal, doc = "`values()[ordinal]`, `None` for an ordinal no variant has."))]
pub enum MacroType {
    None = 0,
    Skill = 1,
    Action = 2,
    Text = 3,
    Shortcut = 4,
    Item = 5,
    Delay = 6,
}

impl MacroType {
    /// `values()[ordinal]`, out-of-range → `None` (`RequestMakeMacro`'s
    /// `(type < 1) || (type > 6) ? 0 : type` clamp).
    pub fn from_ordinal(v: i32) -> Self {
        Self::checked_from_ordinal(v).unwrap_or(Self::None)
    }
}

/// One slot of the shortcut bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shortcut {
    /// Slot 0-11 within the page.
    pub slot: i32,
    /// The client shows pages 0 to 9. Pages up to 19 are accepted.
    pub page: i32,
    pub kind: ShortcutType,
    /// The object id of an item, or the id of a skill, action or macro.
    pub id: i32,
    /// Skill level (SKILL type only).
    pub level: i32,
    /// 1 for the player, 2 for a servitor. It is stored but not used.
    pub character_type: i32,
    /// Items with the same number share their cooldown. -1 means none.
    pub shared_reuse_group: i32,
}

impl Shortcut {
    /// The client wire encoding and the `Shortcuts` map key.
    pub fn client_slot(&self) -> i32 {
        self.slot + self.page * MAX_SHORTCUTS_PER_BAR
    }
}

/// One line of a macro.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MacroCmd {
    /// The position in the macro. Only the database uses it.
    pub entry: i32,
    pub kind: MacroType,
    /// Skill id / action id / page (SHORTCUT) / item id / delay seconds.
    pub d1: i32,
    /// Skill level / slot (SHORTCUT).
    pub d2: i32,
    /// The typed command (TEXT), empty otherwise.
    pub cmd: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Macro {
    pub id: i32,
    pub icon: i32,
    pub name: String,
    pub descr: String,
    pub acronym: String,
    pub commands: Vec<MacroCmd>,
}

/// What happened to the macro, for `SendMacroList`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacroUpdateType {
    Add,
    List,
    Modify,
    Delete,
}

impl MacroUpdateType {
    pub const fn id(self) -> u8 {
        match self {
            Self::Add | Self::List => 1,
            Self::Modify => 2,
            Self::Delete => 0,
        }
    }
}

impl Shortcuts {
    pub fn get(&self, slot: i32, page: i32) -> Option<&Shortcut> {
        self.0.get(&(slot + page * MAX_SHORTCUTS_PER_BAR))
    }

    /// Sets a shortcut and returns the one it replaces.
    pub fn put(&mut self, sc: Shortcut) -> Option<Shortcut> {
        self.0.insert(sc.client_slot(), sc)
    }

    pub fn remove(&mut self, slot: i32, page: i32) -> Option<Shortcut> {
        self.0.remove(&(slot + page * MAX_SHORTCUTS_PER_BAR))
    }

    pub fn iter(&self) -> impl Iterator<Item = &Shortcut> {
        self.0.values()
    }

    /// The slots that hold this macro, so they can be cleared when it is deleted.
    pub fn slots_of_macro(&self, macro_id: i32) -> Vec<(i32, i32)> {
        self.0
            .values()
            .filter(|sc| sc.kind == ShortcutType::Macro && sc.id == macro_id)
            .map(|sc| (sc.slot, sc.page))
            .collect()
    }

    pub fn from_list(list: Vec<Shortcut>) -> Self {
        Self(BTreeMap::from_iter(
            list.into_iter().map(|sc| (sc.client_slot(), sc)),
        ))
    }
}

/// The first macro list after login has revision 2.
pub const ENTER_WORLD_MACRO_REVISION: i32 = 2;

impl Default for Macros {
    fn default() -> Self {
        Self {
            next_id: FIRST_MACRO_ID,
            revision: ENTER_WORLD_MACRO_REVISION,
            entries: Vec::new(),
        }
    }
}

impl Macros {
    pub fn get(&self, id: i32) -> Option<&Macro> {
        self.entries.iter().find(|m| m.id == id)
    }

    /// Adds or changes a macro. The id 0 stands for a new one, which gets the next free id.
    pub fn register(&mut self, mut macro_: Macro) -> (i32, MacroUpdateType) {
        if macro_.id == 0 {
            while self.entries.iter().any(|m| m.id == self.next_id) {
                self.next_id += 1;
            }
            macro_.id = self.next_id;
            self.next_id += 1;
            let id = macro_.id;
            self.entries.push(macro_);
            (id, MacroUpdateType::Add)
        } else {
            let id = macro_.id;
            match self.entries.iter_mut().find(|m| m.id == id) {
                Some(slot) => *slot = macro_,
                // An unknown id is added too, and the client still gets `Modify`.
                None => self.entries.push(macro_),
            }
            (id, MacroUpdateType::Modify)
        }
    }

    /// Removes a macro. The caller removes its shortcuts.
    pub fn delete(&mut self, id: i32) -> Option<Macro> {
        let idx = self.entries.iter().position(|m| m.id == id)?;
        Some(self.entries.remove(idx))
    }

    /// Builds the list from the database and keeps the order.
    pub fn from_list(entries: Vec<Macro>) -> Self {
        Self {
            next_id: FIRST_MACRO_ID,
            revision: ENTER_WORLD_MACRO_REVISION,
            entries,
        }
    }
}

/// Writes the lines as `type,d1,d2[,text];`. The result is cut off after 255 characters.
pub fn encode_commands(commands: &[MacroCmd]) -> String {
    let mut s = String::with_capacity(300);
    for cmd in commands {
        s.push_str(&format!("{},{},{}", cmd.kind.ordinal(), cmd.d1, cmd.d2));
        if !cmd.cmd.is_empty() {
            s.push(',');
            s.push_str(&cmd.cmd);
        }
        s.push(';');
    }
    if s.len() > 255 {
        s.truncate(255);
    }
    s
}

/// Reads the text back. Lines with fewer than three fields are skipped. A comma inside the
/// text of a line cuts it off there.
pub fn decode_commands(s: &str) -> Vec<MacroCmd> {
    let mut out = Vec::new();
    for part in s.split(';') {
        let tokens: Vec<&str> = part.split(',').collect();
        if tokens.len() < 3 || tokens[..3].iter().any(|t| t.trim().is_empty()) {
            continue;
        }
        let (Ok(kind), Ok(d1), Ok(d2)) = (
            tokens[0].parse::<i32>(),
            tokens[1].parse::<i32>(),
            tokens[2].parse::<i32>(),
        ) else {
            continue;
        };
        let cmd = tokens.get(3).copied().unwrap_or("").to_string();
        out.push(MacroCmd {
            entry: out.len() as i32,
            kind: MacroType::from_ordinal(kind),
            d1,
            d2,
            cmd,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cmd(kind: MacroType, d1: i32, d2: i32, cmd: &str) -> MacroCmd {
        MacroCmd {
            entry: 0,
            kind,
            d1,
            d2,
            cmd: cmd.to_string(),
        }
    }

    /// These numbers are saved in the database, so they must not change.
    #[test]
    fn ordinals_match_java_and_round_trip() {
        let shortcuts = [
            (ShortcutType::None, 0),
            (ShortcutType::Item, 1),
            (ShortcutType::Skill, 2),
            (ShortcutType::Action, 3),
            (ShortcutType::Macro, 4),
            (ShortcutType::Recipe, 5),
            (ShortcutType::Bookmark, 6),
        ];
        for (kind, ordinal) in shortcuts {
            assert_eq!(kind.ordinal(), ordinal, "{kind:?}");
            assert_eq!(ShortcutType::from_ordinal(ordinal), kind);
        }
        let macros = [
            (MacroType::None, 0),
            (MacroType::Skill, 1),
            (MacroType::Action, 2),
            (MacroType::Text, 3),
            (MacroType::Shortcut, 4),
            (MacroType::Item, 5),
            (MacroType::Delay, 6),
        ];
        for (kind, ordinal) in macros {
            assert_eq!(kind.ordinal(), ordinal, "{kind:?}");
            assert_eq!(MacroType::from_ordinal(ordinal), kind);
        }
        // Unknown numbers count as `None`.
        for v in [i32::MIN, -1, 7, 100, i32::MAX] {
            assert_eq!(ShortcutType::from_ordinal(v), ShortcutType::None, "{v}");
            assert_eq!(MacroType::from_ordinal(v), MacroType::None, "{v}");
        }
    }

    #[test]
    fn commands_round_trip() {
        let cmds = vec![
            cmd(MacroType::Skill, 1177, 1, ""),
            cmd(MacroType::Delay, 5, 0, ""),
            cmd(MacroType::Text, 0, 0, "/loc"),
        ];
        let encoded = encode_commands(&cmds);
        assert_eq!(encoded, "1,1177,1;6,5,0;3,0,0,/loc;");
        let decoded = decode_commands(&encoded);
        assert_eq!(decoded.len(), 3);
        assert_eq!(decoded[0].kind, MacroType::Skill);
        assert_eq!(decoded[0].d1, 1177);
        assert_eq!(decoded[2].cmd, "/loc");
        assert_eq!(decoded[2].entry, 2);
    }

    #[test]
    fn decode_skips_malformed_entries() {
        // Missing fields and junk are skipped, valid entries survive.
        let decoded = decode_commands("1,10;;garbage;2,20,0;");
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].kind, MacroType::Action);
        assert_eq!(decoded[0].d1, 20);
    }

    #[test]
    fn macro_ids_allocate_from_1000_skipping_taken() {
        let mut macros = Macros::from_list(vec![Macro {
            id: 1000,
            icon: 0,
            name: "taken".into(),
            descr: String::new(),
            acronym: String::new(),
            commands: vec![],
        }]);
        let m = Macro {
            id: 0,
            icon: 1,
            name: "new".into(),
            descr: String::new(),
            acronym: String::new(),
            commands: vec![],
        };
        let (id, update) = macros.register(m.clone());
        assert_eq!(id, 1001);
        assert_eq!(update, MacroUpdateType::Add);
        // Re-registering with the real id modifies in place.
        let (id2, update2) = macros.register(Macro {
            id: 1001,
            name: "edited".into(),
            ..m
        });
        assert_eq!(id2, 1001);
        assert_eq!(update2, MacroUpdateType::Modify);
        assert_eq!(macros.entries.len(), 2);
        assert_eq!(macros.get(1001).unwrap().name, "edited");
    }

    #[test]
    fn shortcut_slot_key_and_macro_cascade_scan() {
        let mut shortcuts = Shortcuts::default();
        let sc = Shortcut {
            slot: 3,
            page: 2,
            kind: ShortcutType::Macro,
            id: 1000,
            level: 0,
            character_type: 1,
            shared_reuse_group: -1,
        };
        shortcuts.put(sc);
        assert_eq!(sc.client_slot(), 27);
        assert!(shortcuts.get(3, 2).is_some());
        assert_eq!(shortcuts.slots_of_macro(1000), vec![(3, 2)]);
        assert_eq!(shortcuts.remove(3, 2), Some(sc));
        assert!(shortcuts.get(3, 2).is_none());
    }
}
