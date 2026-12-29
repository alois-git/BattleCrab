//! Small enums that several parts of the server use.

use enum_ordinalize::Ordinalize;

/// The races of players and NPCs. The numbers are sent to the client and saved with the
/// player. 5 and 6 belong to the races of later chronicles.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, Ordinalize,
)]
#[repr(i32)]
#[ordinalize(ordinal(pub const fn ordinal, doc = "Java `ordinal()` — the wire value and the stored `Player.race` byte."))]
#[ordinalize(from_ordinal(pub const fn from_ordinal, doc = "Inverse of [`Race::ordinal`] — the stored `Player.race` byte back to the enum (`None` on an out-of-range value)."))]
pub enum Race {
    Human = 0,
    Elf = 1,
    DarkElf = 2,
    Orc = 3,
    Dwarf = 4,
    Animal = 7,
    Beast = 8,
    Bug = 9,
    CastleGuard = 10,
    Construct = 11,
    Demonic = 12,
    Divine = 13,
    Dragon = 14,
    Elemental = 15,
    Etc = 16,
    Fairy = 17,
    Giant = 18,
    Humanoid = 19,
    Mercenary = 20,
    None_ = 21,
    Plant = 22,
    SiegeWeapon = 23,
    Undead = 24,
    Friend = 25,
}

impl Race {
    /// From the name in the data files, for example `DARK_ELF` in `respawn.xml` and the NPC
    /// templates.
    pub fn from_name(name: &str) -> Option<Race> {
        Some(match name {
            "HUMAN" => Race::Human,
            "ELF" => Race::Elf,
            "DARK_ELF" => Race::DarkElf,
            "ORC" => Race::Orc,
            "DWARF" => Race::Dwarf,
            "ANIMAL" => Race::Animal,
            "BEAST" => Race::Beast,
            "BUG" => Race::Bug,
            "CASTLE_GUARD" => Race::CastleGuard,
            "CONSTRUCT" => Race::Construct,
            "DEMONIC" => Race::Demonic,
            "DIVINE" => Race::Divine,
            "DRAGON" => Race::Dragon,
            "ELEMENTAL" => Race::Elemental,
            "ETC" => Race::Etc,
            "FAIRY" => Race::Fairy,
            "GIANT" => Race::Giant,
            "HUMANOID" => Race::Humanoid,
            "MERCENARY" => Race::Mercenary,
            "NONE" => Race::None_,
            "PLANT" => Race::Plant,
            "SIEGE_WEAPON" => Race::SiegeWeapon,
            "UNDEAD" => Race::Undead,
            "FRIEND" => Race::Friend,
            _ => return None,
        })
    }
}

/// The channels of `Say2` and `CreatureSay`. The number is the id in the packet. Unknown
/// ids are ignored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ordinalize)]
#[repr(i32)]
#[ordinalize(ordinal(pub const fn client_id, doc = "The `Say2`/`CreatureSay` channel id."))]
#[ordinalize(from_ordinal(pub const fn from_client_id, doc = "Inverse of [`ChatType::client_id`] — `None` for a channel this port doesn't handle."))]
pub enum ChatType {
    General = 0,
    Shout = 1,
    Whisper = 2,
    Party = 3,
    Clan = 4,
    /// From the player to the game master during a petition.
    PetitionPlayer = 6,
    /// From the game master to the player during a petition.
    PetitionGm = 7,
    Trade = 8,
    /// Inside a party matching room.
    PartyMatchRoom = 14,
    /// Only the leader of a command channel can write here, and all its members read it.
    PartyroomCommander = 15,
    /// Only party leaders of a command channel can write here, and all its members read it.
    PartyroomAll = 16,
    Alliance = 9,
    /// The global chat of heroes, also used to tell game masters about petitions.
    HeroVoice = 17,
    /// Announcements to the whole server. Only the server sends them.
    Announcement = 10,
    /// Announcements of the boats. Only the server sends them.
    Boat = 11,
}

/// How a creature flies in `FlyToLocation`. The number is sent in the packet, so the order
/// must not change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(i32)]
pub enum FlyType {
    ThrowUp = 0,
    ThrowHorizontal = 1,
    /// Slides straight, without an animation.
    Dummy = 2,
    Charge = 3,
    PushHorizontal = 4,
    JumpEffected = 5,
    NotUsed = 6,
    PushDownHorizontal = 7,
    WarpBack = 8,
    WarpForward = 9,
}

impl FlyType {
    /// The name in the data files.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "THROW_UP" => Self::ThrowUp,
            "THROW_HORIZONTAL" => Self::ThrowHorizontal,
            "DUMMY" => Self::Dummy,
            "CHARGE" => Self::Charge,
            "PUSH_HORIZONTAL" => Self::PushHorizontal,
            "JUMP_EFFECTED" => Self::JumpEffected,
            "NOT_USED" => Self::NotUsed,
            "PUSH_DOWN_HORIZONTAL" => Self::PushDownHorizontal,
            "WARP_BACK" => Self::WarpBack,
            "WARP_FORWARD" => Self::WarpForward,
            _ => return None,
        })
    }
}

/// What a click on the ground does for a game master (`html/admin/move.htm`). It is not
/// saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AdminTeleportType {
    /// A click starts a normal walk.
    #[default]
    Normal,
    /// `//instant_move`: the next click teleports the game master there. Then it is
    /// [`Normal`](Self::Normal) again.
    Demonic,
    /// `//teleto sayune`: the next click moves the game master there without a loading
    /// screen. Then it is normal again.
    Sayune,
    /// `//teleto charge`: every click moves the game master there with the charge
    /// animation, until `//teleto end`.
    Charge,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The variants are not in the order of their ids.
    #[test]
    fn chat_type_ids_match_java_and_round_trip() {
        let expected = [
            (ChatType::General, 0),
            (ChatType::Shout, 1),
            (ChatType::Whisper, 2),
            (ChatType::Party, 3),
            (ChatType::Clan, 4),
            (ChatType::PetitionPlayer, 6),
            (ChatType::PetitionGm, 7),
            (ChatType::Trade, 8),
            (ChatType::Alliance, 9),
            (ChatType::Announcement, 10),
            (ChatType::Boat, 11),
            (ChatType::PartyMatchRoom, 14),
            (ChatType::PartyroomCommander, 15),
            (ChatType::PartyroomAll, 16),
            (ChatType::HeroVoice, 17),
        ];
        for (channel, id) in expected {
            assert_eq!(channel.client_id(), id, "{channel:?}");
            assert_eq!(ChatType::from_client_id(id), Some(channel));
        }
        // Unknown ids.
        for id in [i32::MIN, -1, 5, 12, 13, 18, 24, 25, 26, i32::MAX] {
            assert_eq!(ChatType::from_client_id(id), None, "{id}");
        }
    }

    /// The number of a race is sent to the client and saved with the player, so it must not
    /// change.
    #[test]
    fn race_ordinals_match_java() {
        let playable = [
            (Race::Human, 0),
            (Race::Elf, 1),
            (Race::DarkElf, 2),
            (Race::Orc, 3),
            (Race::Dwarf, 4),
        ];
        for (race, ordinal) in playable {
            assert_eq!(race.ordinal(), ordinal, "{race:?}");
            assert_eq!(Race::from_ordinal(ordinal), Some(race));
        }
        assert_eq!(Race::Friend.ordinal(), 25);
        assert_eq!(Race::from_ordinal(26), None);
        assert_eq!(Race::from_ordinal(-1), None);
    }
}
