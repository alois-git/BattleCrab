//! Access levels and GM commands.
//!
//! `config/AccessLevels.xml` defines the levels, from -1 (banned) to 100 (master).
//! `config/AdminCommands.xml` says which level each command needs and whether it asks for
//! confirmation. A level can also use the commands of its `childAccess` levels
//! ([`AdminData::has_child_access`]).

use std::collections::HashMap;

use crate::data::xml;
use crate::data::xml::attr_str;
use quick_xml::events::Event;
use tracing::info;

pub const ACCESS_LEVELS_FILE: &str = "config/AccessLevels.xml";
pub const ADMIN_COMMANDS_FILE: &str = "config/AdminCommands.xml";

/// White, when the file gives no `nameColor` or `titleColor`.
const DEFAULT_COLOR: i32 = 0xFF_FFFF;

/// One access level.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AccessLevel {
    pub level: i32,
    pub name: String,
    /// The name colour, with blue in the highest byte, as the client expects.
    pub name_color: i32,
    pub title_color: i32,
    /// The next lower level, whose commands this level can use too. 0 if there is none. See
    /// [`AdminData::has_child_access`].
    pub child: i32,
    pub is_gm: bool,
    pub allow_peace_attack: bool,
    pub allow_fixed_res: bool,
    pub allow_transaction: bool,
    pub allow_alt_g: bool,
    pub give_damage: bool,
    pub take_aggro: bool,
    pub gain_exp: bool,
}

impl Default for AccessLevel {
    fn default() -> Self {
        Self::user_default()
    }
}

impl AccessLevel {
    /// The level 0 "User", for a stored access level that does not exist.
    pub fn user_default() -> Self {
        Self {
            level: 0,
            name: "User".to_string(),
            name_color: DEFAULT_COLOR,
            title_color: DEFAULT_COLOR,
            child: 0,
            is_gm: false,
            allow_peace_attack: false,
            allow_fixed_res: false,
            allow_transaction: true,
            allow_alt_g: false,
            give_damage: true,
            take_aggro: true,
            gain_exp: true,
        }
    }
}

/// What a GM command needs.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AdminCommandAccessRight {
    pub command: String,
    /// The access level that the command needs, 7 if the file does not say.
    pub access_level: i32,
    pub require_confirm: bool,
    pub description: String,
}

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct AdminData {
    access_levels: HashMap<i32, AccessLevel>,
    command_rights: HashMap<String, AdminCommandAccessRight>,
    highest_level: i32,
    /// Returned by [`AdminData::access_level`] for an unknown level.
    user_default: AccessLevel,
}

impl AdminData {
    pub fn load() -> Self {
        Self::load_from("")
    }

    pub fn load_from(file_path: &str) -> Self {
        let mut data = Self {
            user_default: AccessLevel::user_default(),
            ..Default::default()
        };
        data.parse_access_levels(file_path);
        data.parse_admin_commands(file_path);
        info!(
            "AdminData: Loaded {} access levels, {} access commands.",
            data.access_levels.len(),
            data.command_rights.len()
        );
        data
    }

    fn parse_access_levels(&mut self, file_path: &str) {
        let Ok(content) = std::fs::read_to_string(format!("{file_path}{ACCESS_LEVELS_FILE}"))
        else {
            return;
        };
        for event in xml::events(&content) {
            let e = match event {
                Event::Start(e) | Event::Empty(e) => e,
                _ => continue,
            };
            if e.name().as_ref() != "access" {
                continue;
            }
            let attr = |key: &str| attr_str(&e, key);
            let get_i32 = |key: &str, default: i32| {
                attr(key)
                    .and_then(|v| v.parse::<i32>().ok())
                    .unwrap_or(default)
            };
            let get_bool = |key: &str, default: bool| {
                attr(key)
                    .map(|v| v.eq_ignore_ascii_case("true"))
                    .unwrap_or(default)
            };
            let get_color = |key: &str| {
                attr(key)
                    .and_then(|v| i32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    .unwrap_or(DEFAULT_COLOR)
            };
            let Some(level) = attr("level").and_then(|v| v.parse::<i32>().ok()) else {
                continue;
            };
            let access = AccessLevel {
                level,
                name: attr("name").unwrap_or_default(),
                name_color: get_color("nameColor"),
                title_color: get_color("titleColor"),
                child: get_i32("childAccess", 0),
                is_gm: get_bool("isGM", false),
                allow_peace_attack: get_bool("allowPeaceAttack", false),
                allow_fixed_res: get_bool("allowFixedRes", false),
                allow_transaction: get_bool("allowTransaction", true),
                allow_alt_g: get_bool("allowAltg", false),
                give_damage: get_bool("giveDamage", true),
                take_aggro: get_bool("takeAggro", true),
                gain_exp: get_bool("gainExp", true),
            };
            if level > self.highest_level {
                self.highest_level = level;
            }
            self.access_levels.insert(level, access);
        }
    }

    fn parse_admin_commands(&mut self, file_path: &str) {
        let Ok(content) = std::fs::read_to_string(format!("{file_path}{ADMIN_COMMANDS_FILE}"))
        else {
            return;
        };
        for event in xml::events(&content) {
            let e = match event {
                Event::Start(e) | Event::Empty(e) => e,
                _ => continue,
            };
            if e.name().as_ref() != "admin" {
                continue;
            }
            let attr = |key: &str| attr_str(&e, key);
            // The file names the command without `admin_`.
            let Some(command) = attr("command").map(|name| format!("admin_{name}")) else {
                continue;
            };
            let access_level = attr("accessLevel")
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(100);
            let require_confirm = attr("confirmDlg")
                .map(|v| v.eq_ignore_ascii_case("true"))
                .unwrap_or(false);
            // Store the command in lowercase, because some names in the file have capitals
            // and players may type any case. The lookups expect lowercase.
            self.command_rights.insert(
                command.to_ascii_lowercase(),
                AdminCommandAccessRight {
                    command,
                    access_level,
                    require_confirm,
                    description: attr("description").unwrap_or_default(),
                },
            );
        }
    }

    /// The commands that this access level may use, by name.
    pub fn commands_for(&self, access_level: i32) -> Vec<&AdminCommandAccessRight> {
        let mut commands: Vec<_> = self
            .command_rights
            .iter()
            .filter(|(name, _)| self.has_access(name, access_level))
            .map(|(_, command)| command)
            .collect();
        commands.sort_by(|a, b| a.command.cmp(&b.command));
        commands
    }

    /// The access level with this number. Every negative number means banned, and an
    /// unknown one means "User".
    pub fn access_level(&self, level: i32) -> &AccessLevel {
        let key = if level < 0 { -1 } else { level };
        self.access_levels.get(&key).unwrap_or(&self.user_default)
    }

    /// `true` if this level number resolves to a defined GM tier.
    pub fn is_gm(&self, level: i32) -> bool {
        self.access_level(level).is_gm
    }

    /// The access level after applying `DefaultAccessLevel`: characters of level 0 get that
    /// level instead. An undefined `DefaultAccessLevel` counts as 0.
    pub fn effective_access_level(&self, level: i32, default_level: i32) -> i32 {
        if self.access_level(level).level != 0 || default_level <= 0 {
            return level;
        }
        if self.access_levels.contains_key(&default_level) {
            default_level
        } else {
            0
        }
    }

    pub fn highest_level(&self) -> i32 {
        self.highest_level
    }

    /// Whether the command is known.
    pub fn has_command(&self, command: &str) -> bool {
        self.command_rights.contains_key(command)
    }

    /// Whether the command asks for confirmation. Unknown commands do not.
    pub fn require_confirm(&self, command: &str) -> bool {
        self.command_rights
            .get(command)
            .is_some_and(|r| r.require_confirm)
    }

    /// Whether the level may use the command. Only the highest level may use a command that
    /// the file does not list.
    pub fn has_access(&self, command: &str, char_level: i32) -> bool {
        match self.command_rights.get(command) {
            Some(right) => self.right_has_access(right, char_level),
            None => char_level > 0 && char_level == self.highest_level,
        }
    }

    fn right_has_access(&self, right: &AdminCommandAccessRight, char_level: i32) -> bool {
        // If the command needs a level that does not exist, nobody may use it.
        let Some(required) = self.access_levels.get(&right.access_level) else {
            return false;
        };
        required.level == char_level || self.has_child_access(char_level, required.level)
    }

    /// Whether the `childAccess` chain of `char_level` reaches `target_level`. The number
    /// of steps is limited, in case the file contains a circle.
    pub fn has_child_access(&self, char_level: i32, target_level: i32) -> bool {
        let mut current = self.access_levels.get(&char_level);
        for _ in 0..self.access_levels.len().max(1) {
            let Some(level) = current else { return false };
            if level.child <= 0 {
                return false;
            }
            match self.access_levels.get(&level.child) {
                Some(child) if child.level == target_level => return true,
                Some(child) => current = Some(child),
                None => return false,
            }
        }
        false
    }

    #[doc(hidden)]
    pub fn empty() -> Self {
        Self {
            user_default: AccessLevel::user_default(),
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn real() -> AdminData {
        AdminData::load_from(crate::data::DIST_GAME)
    }

    #[test]
    fn loads_real_dist_files() {
        let data = real();
        // AccessLevels.xml: Banned(-1), User(0), 10,20,30,40,50,60,70,100.
        assert_eq!(data.access_levels.len(), 10);
        assert_eq!(data.highest_level(), 100);
        // AdminCommands.xml command count (verified against the raw file).
        assert_eq!(data.command_rights.len(), 446);
    }

    #[test]
    fn access_level_lookup_and_negatives() {
        let data = real();
        assert_eq!(data.access_level(100).name, "Master");
        assert!(data.access_level(100).is_gm);
        assert!(!data.access_level(0).is_gm);
        // Negatives collapse to Banned(-1).
        assert_eq!(data.access_level(-5).level, -1);
        assert_eq!(data.access_level(-1).name, "Banned");
        // A miss hands back the level-0 User fallback.
        assert_eq!(data.access_level(999).level, 0);
    }

    #[test]
    fn master_passes_defined_and_undefined_commands() {
        let data = real();
        // Defined command at level 100.
        assert!(data.has_access("admin_heal", 100));
        // Undefined command: auto-granted to the highest (master) level only.
        assert!(data.has_access("admin_totally_made_up", 100));
        assert!(!data.has_access("admin_totally_made_up", 70));
        assert!(!data.has_access("admin_totally_made_up", 0));
    }

    #[test]
    fn non_gm_and_child_chain_gating() {
        let data = real();
        // admin_heal requires level 100; a plain user is denied.
        assert!(!data.has_access("admin_heal", 0));
        // Level 100 has the rights of all lower levels, because each level names the next
        // lower one.
        assert!(data.has_child_access(100, 70));
        assert!(data.has_child_access(100, 10));
        // The chain only descends: level 20 cannot reach master(100).
        assert!(!data.has_child_access(20, 100));
        // Exact-match still passes regardless of chain direction.
        assert!(data.has_access("admin_heal", 100));
    }

    #[test]
    fn require_confirm_reads_flag() {
        let data = real();
        // admin_givehero has confirmDlg="true"; admin_heal does not.
        assert!(data.require_confirm("admin_givehero"));
        assert!(!data.require_confirm("admin_heal"));
        assert!(!data.require_confirm("admin_undefined"));
    }

    #[test]
    fn camelcase_commands_resolve_case_insensitively() {
        let data = real();
        // The file writes this command with capitals (`admin_deleteNpcByObjectId`), but it
        // is used in lowercase.
        assert!(data.has_command("admin_deletenpcbyobjectid"));
        assert!(data.has_access("admin_deletenpcbyobjectid", 100));
        assert!(data.require_confirm("admin_deletenpcbyobjectid"));
    }
}
