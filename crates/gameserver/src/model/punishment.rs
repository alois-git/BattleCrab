//! Punishments: bans, chat bans, party bans and jail. Each one applies to a character, an
//! account, an IP address or a hardware id.

/// What the player may no longer do. The database stores the name, such as `JAIL`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PunishmentType {
    Ban,
    ChatBan,
    PartyBan,
    Jail,
}

impl PunishmentType {
    /// The name stored in the database.
    pub fn as_str(self) -> &'static str {
        match self {
            PunishmentType::Ban => "BAN",
            PunishmentType::ChatBan => "CHAT_BAN",
            PunishmentType::PartyBan => "PARTY_BAN",
            PunishmentType::Jail => "JAIL",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "BAN" => PunishmentType::Ban,
            "CHAT_BAN" => PunishmentType::ChatBan,
            "PARTY_BAN" => PunishmentType::PartyBan,
            "JAIL" => PunishmentType::Jail,
            _ => return None,
        })
    }
}

/// What happens to a player who sends an illegal packet. `None` still writes it to the log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IllegalActionPunishment {
    None,
    Broadcast,
    #[default]
    Kick,
    KickBan,
    Jail,
}

impl IllegalActionPunishment {
    pub fn as_str(self) -> &'static str {
        match self {
            IllegalActionPunishment::None => "NONE",
            IllegalActionPunishment::Broadcast => "BROADCAST",
            IllegalActionPunishment::Kick => "KICK",
            IllegalActionPunishment::KickBan => "KICKBAN",
            IllegalActionPunishment::Jail => "JAIL",
        }
    }

    /// Ignores upper and lower case. An unknown name gives `None`.
    pub fn find_by_name(name: &str) -> Self {
        match name.to_ascii_uppercase().as_str() {
            "BROADCAST" => IllegalActionPunishment::Broadcast,
            "KICK" => IllegalActionPunishment::Kick,
            "KICKBAN" => IllegalActionPunishment::KickBan,
            "JAIL" => IllegalActionPunishment::Jail,
            _ => IllegalActionPunishment::None,
        }
    }
}

/// What the punishment applies to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PunishmentAffect {
    Account,
    Character,
    Ip,
    Hwid,
}

impl PunishmentAffect {
    pub fn as_str(self) -> &'static str {
        match self {
            PunishmentAffect::Account => "ACCOUNT",
            PunishmentAffect::Character => "CHARACTER",
            PunishmentAffect::Ip => "IP",
            PunishmentAffect::Hwid => "HWID",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "ACCOUNT" => PunishmentAffect::Account,
            "CHARACTER" => PunishmentAffect::Character,
            "IP" => PunishmentAffect::Ip,
            "HWID" => PunishmentAffect::Hwid,
            _ => return None,
        })
    }
}

/// An active punishment. It ends at `expiration`, in Unix milliseconds. 0 means it never
/// ends.
#[derive(Debug, Clone)]
pub struct Punishment {
    /// The id of the database row.
    pub id: i32,
    /// The affected value: char object id as a string, account name, IP or HWID.
    pub key: String,
    pub affect: PunishmentAffect,
    pub ptype: PunishmentType,
    /// Absolute unix millis, or `0` for "forever".
    pub expiration: i64,
    pub reason: String,
    pub punished_by: String,
}

impl Punishment {
    pub fn is_expired(&self, now: i64) -> bool {
        self.expiration > 0 && now > self.expiration
    }
}

/// All active punishments.
#[derive(Default)]
pub struct PunishmentManager {
    tasks: Vec<Punishment>,
    /// The id for the next punishment.
    pub next_id: i32,
}

impl PunishmentManager {
    /// Continues after the highest id in the database.
    pub fn seed_next_id(&mut self, loaded: &[Punishment]) {
        self.next_id = loaded.iter().map(|p| p.id).max().unwrap_or(0) + 1;
    }

    /// Allocate the next punishment id.
    pub fn alloc_id(&mut self) -> i32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// Insert an already-built punishment (used by both the boot load and
    /// `//jail`; the id must already be set).
    pub fn add(&mut self, task: Punishment) {
        self.tasks.push(task);
    }

    pub fn has_punishment(
        &self,
        key: &str,
        affect: PunishmentAffect,
        ptype: PunishmentType,
    ) -> bool {
        self.get(key, affect, ptype).is_some()
    }

    /// The matching active punishment, if any.
    pub fn get(
        &self,
        key: &str,
        affect: PunishmentAffect,
        ptype: PunishmentType,
    ) -> Option<&Punishment> {
        self.tasks
            .iter()
            .find(|p| p.key == key && p.affect == affect && p.ptype == ptype)
    }

    /// Removes the punishment and returns it.
    pub fn remove(
        &mut self,
        key: &str,
        affect: PunishmentAffect,
        ptype: PunishmentType,
    ) -> Option<Punishment> {
        let idx = self
            .tasks
            .iter()
            .position(|p| p.key == key && p.affect == affect && p.ptype == ptype)?;
        Some(self.tasks.swap_remove(idx))
    }

    /// Removes a punishment by its id. A timer uses this, so it cannot end a newer
    /// punishment of the same player.
    pub fn remove_by_id(&mut self, id: i32) -> Option<Punishment> {
        let idx = self.tasks.iter().position(|p| p.id == id)?;
        Some(self.tasks.swap_remove(idx))
    }

    /// All active punishments, for the GM list.
    pub fn iter(&self) -> impl Iterator<Item = &Punishment> {
        self.tasks.iter()
    }

    /// Whether the punishment applies to the player in any of the four ways. `hwid` is
    /// `None` if the hardware id is not known.
    pub fn player_has(
        &self,
        ptype: PunishmentType,
        char_id: i32,
        account: &str,
        ip: &str,
        hwid: Option<&str>,
    ) -> bool {
        self.has_punishment(&char_id.to_string(), PunishmentAffect::Character, ptype)
            || self.has_punishment(account, PunishmentAffect::Account, ptype)
            || self.has_punishment(ip, PunishmentAffect::Ip, ptype)
            || hwid.is_some_and(|h| self.has_punishment(h, PunishmentAffect::Hwid, ptype))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_and_affect_names_round_trip() {
        for t in [
            PunishmentType::Ban,
            PunishmentType::ChatBan,
            PunishmentType::PartyBan,
            PunishmentType::Jail,
        ] {
            assert_eq!(PunishmentType::from_name(t.as_str()), Some(t));
        }
        for a in [
            PunishmentAffect::Account,
            PunishmentAffect::Character,
            PunishmentAffect::Ip,
            PunishmentAffect::Hwid,
        ] {
            assert_eq!(PunishmentAffect::from_name(a.as_str()), Some(a));
        }
        assert_eq!(PunishmentType::from_name("NOPE"), None);
        assert_eq!(PunishmentAffect::from_name("NOPE"), None);
    }

    #[test]
    fn is_expired_only_for_a_past_timed_stamp() {
        let base = |exp| Punishment {
            id: 1,
            key: "1".into(),
            affect: PunishmentAffect::Character,
            ptype: PunishmentType::Jail,
            expiration: exp,
            reason: String::new(),
            punished_by: String::new(),
        };
        assert!(!base(0).is_expired(1_000)); // permanent never expires
        assert!(!base(2_000).is_expired(1_000)); // future
        assert!(base(500).is_expired(1_000)); // past
    }

    #[test]
    fn add_has_remove_and_seed() {
        let mut m = PunishmentManager::default();
        m.seed_next_id(&[]);
        assert_eq!(m.next_id, 1);
        let id = m.alloc_id();
        assert_eq!(id, 1);
        m.add(Punishment {
            id,
            key: "42".into(),
            affect: PunishmentAffect::Character,
            ptype: PunishmentType::Jail,
            expiration: 0,
            reason: String::new(),
            punished_by: String::new(),
        });
        assert!(m.has_punishment("42", PunishmentAffect::Character, PunishmentType::Jail));
        // player_has checks the character affect key.
        assert!(m.player_has(PunishmentType::Jail, 42, "acc", "1.2.3.4", None));
        assert!(!m.player_has(PunishmentType::Jail, 99, "acc", "1.2.3.4", None));
        // Wrong type / affect doesn't match.
        assert!(!m.has_punishment("42", PunishmentAffect::Account, PunishmentType::Jail));
        assert!(!m.has_punishment("42", PunishmentAffect::Character, PunishmentType::Ban));

        assert!(
            m.remove("42", PunishmentAffect::Character, PunishmentType::Jail)
                .is_some()
        );
        assert!(!m.has_punishment("42", PunishmentAffect::Character, PunishmentType::Jail));
    }

    #[test]
    fn seed_next_id_clears_the_highest_loaded_id() {
        let mut m = PunishmentManager::default();
        let rows = vec![Punishment {
            id: 12,
            key: "1".into(),
            affect: PunishmentAffect::Ip,
            ptype: PunishmentType::Ban,
            expiration: 0,
            reason: String::new(),
            punished_by: String::new(),
        }];
        m.seed_next_id(&rows);
        assert_eq!(m.next_id, 13);
    }
}
