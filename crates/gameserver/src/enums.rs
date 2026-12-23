//! Small ports of `gameserver/enums` needed so far.

use enum_ordinalize::Ordinalize;

/// Port of `enums/Race` (ordinals matter — sent on the wire). The six
/// playable races (plus Ertheia, unused by this dist's char-creation but
/// present in the shared Java enum) were the only ones this port needed
/// until G19's `AttackTrait` — Java's `Race` is one enum shared by players
/// *and* the creature-category values every NPC's `<race>` also carries
/// (`Npc.getRace()`/`TraitType`'s `*_WEAKNESS` family checks `target.
/// getRace() == Race.X`) — so the monster-flavor variants join here rather
/// than in a separate type, matching Java's actual design.
///
/// `#[repr(i32)]` fixes the ordinal type the wire and the stored `Player.race`
/// byte use; `Ordinalize` derives both directions from the declaration, so a
/// variant's number lives in exactly one place.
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
    Kamael = 5,
    Ertheia = 6,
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
    /// The XML/`Race.valueOf` name (`"DARK_ELF"`, …) → enum, as used by the
    /// `<race name=…>` attributes in `respawn.xml` and every NPC template's
    /// `<race>` (`data/npc_data.rs`'s `parse_race`).
    pub fn from_name(name: &str) -> Option<Race> {
        Some(match name {
            "HUMAN" => Race::Human,
            "ELF" => Race::Elf,
            "DARK_ELF" => Race::DarkElf,
            "ORC" => Race::Orc,
            "DWARF" => Race::Dwarf,
            "KAMAEL" => Race::Kamael,
            "ERTHEIA" => Race::Ertheia,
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

/// Port of `enums/ChatType` — the `Say2` channel ids the client sends and
/// `CreatureSay` echoes back. Only the channels the chat slice handles are
/// listed; unknown ids are dropped by the handler (Java disconnects — see the
/// G10 plan's deviations).
///
/// The variants are declared out of numeric order (they are grouped by the
/// slice that introduced them), so the discriminants carry the ids and
/// `Ordinalize` derives the lookup from them — a hand-written inverse would
/// have to be re-sorted by hand every time a channel joins the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ordinalize)]
#[repr(i32)]
#[ordinalize(ordinal(pub const fn client_id, doc = "The `Say2`/`CreatureSay` channel id (Java `ChatType.getClientId()`, which on this chronicle is the ordinal)."))]
#[ordinalize(from_ordinal(pub const fn from_client_id, doc = "Inverse of [`ChatType::client_id`] — `None` for a channel this port doesn't handle."))]
pub enum ChatType {
    General = 0,
    Shout = 1,
    Whisper = 2,
    Party = 3,
    Clan = 4,
    /// Petitioner→GM line during a petition consultation (G31).
    PetitionPlayer = 6,
    /// GM→petitioner line during a petition consultation (G31).
    PetitionGm = 7,
    Trade = 8,
    /// `ChatType.PARTYMATCH_ROOM` — chat inside a party matching room (G30).
    PartyMatchRoom = 14,
    /// `ChatType.PARTYROOM_COMMANDER` — the "Command Channel" chat line only
    /// the CC leader may speak on; every channel member hears it.
    PartyroomCommander = 15,
    /// `ChatType.PARTYROOM_ALL` — the CC chat line any party leader in the
    /// channel may speak on; every channel member hears it.
    PartyroomAll = 16,
    Alliance = 9,
    /// `ChatType.HERO_VOICE` — used server-side for the "Petition System"
    /// broadcast to GMs (G31); also hero global chat.
    HeroVoice = 17,
    /// Server-wide announcements (`Broadcast.toAllOnlinePlayers(String)` →
    /// `CreatureSay(ChatType.ANNOUNCEMENT, ...)`) — server-sent only (G28).
    Announcement = 10,
    /// Ferry announcements (`CreatureSay(ChatType.BOAT, ...)`) — server-sent only.
    Boat = 11,
}

/// Port of `enums/FlyType`, written into `FlyToLocation` as its ordinal. Every
/// variant is named because the ordinal *is* the wire value and a gap would
/// silently shift the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(i32)]
pub enum FlyType {
    ThrowUp = 0,
    ThrowHorizontal = 1,
    /// "No effect" — a straight slide with no animation.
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
    /// Java `StatSet.getEnum(…, FlyType.class, …)` — the datapack spelling.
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

/// Port of `enums/AdminTeleportType` — the GM "Additional Movement Options"
/// click-to-move modes (`html/admin/move.htm`). The mode is a *latch* on the
/// GM: once armed, the next `MoveBackwardToLocation` click is consumed by the
/// matching branch instead of starting an ordinary walk. Never persisted
/// (Java: a plain `Player` field defaulting to `NORMAL`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AdminTeleportType {
    /// Ordinary movement — the click starts a walk.
    #[default]
    Normal,
    /// `//instant_move` ("Demonic mode") — the click teleports the GM there.
    /// One-shot: the latch falls back to [`Normal`](Self::Normal) after it fires.
    Demonic,
    /// `//teleto sayune` ("Sayune mode") — the click slides the GM there
    /// without a loading screen. One-shot, like `Demonic`.
    Sayune,
    /// `//teleto charge` ("Charge mode") — the click slides the GM there with
    /// the charge animation. **Sticky**: Java never resets this one, so every
    /// subsequent click charges until `//teleto end`.
    Charge,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `ChatType`'s discriminants are the `Say2`/`CreatureSay` channel ids and
    /// the variants are *not* declared in numeric order, so the ids are pinned
    /// against Java here rather than left to be read off the declaration.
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
        // The gaps Java fills with channels this port drops, plus either end.
        for id in [i32::MIN, -1, 5, 12, 13, 18, 24, 25, 26, i32::MAX] {
            assert_eq!(ChatType::from_client_id(id), None, "{id}");
        }
    }

    /// `Race`'s ordinal is the wire value and the stored `Player.race` byte;
    /// the monster-flavor variants share the enum, so the playable six must
    /// keep the low slots (see the type's doc comment).
    #[test]
    fn race_ordinals_match_java() {
        let playable = [
            (Race::Human, 0),
            (Race::Elf, 1),
            (Race::DarkElf, 2),
            (Race::Orc, 3),
            (Race::Dwarf, 4),
            (Race::Kamael, 5),
            (Race::Ertheia, 6),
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
