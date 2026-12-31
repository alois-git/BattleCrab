//! The chat settings of `General.ini` and the word list in `config/chatfilter.txt`.
//!
//! The filter replaces listed words in chat lines. `BanChatChannels` only decides in which
//! channels a chat-banned player is told about the ban. The ban itself covers all channels.

use std::collections::HashSet;

use commons::config::PropertiesParser;
use regex::Regex;

use crate::enums::ChatType;

pub const CHAT_FILTER_FILE: &str = "config/chatfilter.txt";

#[derive(Debug, Clone, Default)]
pub struct ChatFilterConfig {
    pub use_say_filter: bool,
    /// `ChatFilterChars` — what a matched word is replaced with (`^_^` here).
    pub filter_chars: String,
    /// The patterns of `chatfilter.txt` in file order. A malformed one is skipped with a
    /// warning.
    pub patterns: Vec<Regex>,
    /// `BanChatChannels`.
    pub ban_chat_channels: HashSet<ChatType>,
}

impl ChatFilterConfig {
    pub fn load_from(root: &str) -> Self {
        let p = PropertiesParser::load_rel(root, super::general::GENERAL_CONFIG_FILE);
        let words =
            std::fs::read_to_string(format!("{root}{CHAT_FILTER_FILE}")).unwrap_or_else(|e| {
                tracing::warn!("Error while loading chat filter words: {e}");
                String::new()
            });
        Self::from_parts(&p, &words)
    }

    pub fn from_parts(p: &PropertiesParser, filter_file: &str) -> Self {
        let patterns = compile_patterns(filter_file);
        if !patterns.is_empty() {
            tracing::info!("Loaded {} Filter Words.", patterns.len());
        }
        Self {
            use_say_filter: p.get_bool("UseChatFilter", false),
            filter_chars: p.get_string("ChatFilterChars", "^_^"),
            patterns,
            ban_chat_channels: parse_ban_channels(
                &p.get_string("BanChatChannels", "GENERAL;SHOUT;TRADE;HERO_VOICE;WHISPER"),
            ),
        }
    }

    /// Replaces every match, whatever its case. Returns `None` if nothing changed.
    pub fn filter(&self, text: &str) -> Option<String> {
        if !self.use_say_filter || self.patterns.is_empty() {
            return None;
        }
        let mut out = std::borrow::Cow::Borrowed(text);
        for pattern in &self.patterns {
            if let std::borrow::Cow::Owned(replaced) =
                pattern.replace_all(&out, self.filter_chars.as_str())
            {
                out = std::borrow::Cow::Owned(replaced);
            }
        }
        match out {
            std::borrow::Cow::Owned(s) => Some(s),
            std::borrow::Cow::Borrowed(_) => None,
        }
    }
}

/// One pattern per line. Empty lines and lines with `#` are skipped.
fn compile_patterns(body: &str) -> Vec<Regex> {
    body.lines()
        .map(str::trim)
        // A UTF-8 BOM on the first line would otherwise make it a non-comment.
        .map(|l| l.trim_start_matches('\u{feff}'))
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|word| match Regex::new(&format!("(?i){word}")) {
            Ok(re) => Some(re),
            Err(e) => {
                tracing::warn!("chatfilter.txt: skipping invalid pattern '{word}': {e}");
                None
            }
        })
        .collect()
}

/// Reads channel names separated by `;`. Unknown names are skipped with a warning.
fn parse_ban_channels(raw: &str) -> HashSet<ChatType> {
    raw.split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .filter_map(|name| match chat_type_by_java_name(name) {
            Some(t) => Some(t),
            None => {
                tracing::warn!("BanChatChannels: no such chat channel '{name}' — ignored.");
                None
            }
        })
        .collect()
}

/// The names of the channels as the ini file spells them. A name that is missing here is
/// dropped from the ban list.
fn chat_type_by_java_name(name: &str) -> Option<ChatType> {
    Some(match name {
        "GENERAL" => ChatType::General,
        "SHOUT" => ChatType::Shout,
        "WHISPER" | "TELL" => ChatType::Whisper,
        "PARTY" => ChatType::Party,
        "CLAN" => ChatType::Clan,
        "PETITION_PLAYER" => ChatType::PetitionPlayer,
        "PETITION_GM" => ChatType::PetitionGm,
        "TRADE" => ChatType::Trade,
        "ALLIANCE" => ChatType::Alliance,
        "ANNOUNCEMENT" => ChatType::Announcement,
        "BOAT" => ChatType::Boat,
        "CRITICAL_ANNOUNCE" => ChatType::CriticalAnnouncement,
        "PARTYMATCH_ROOM" => ChatType::PartyMatchRoom,
        "PARTYROOM_COMMANDER" => ChatType::PartyroomCommander,
        "PARTYROOM_ALL" => ChatType::PartyroomAll,
        "HERO_VOICE" => ChatType::HeroVoice,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(ini: &str, words: &str) -> ChatFilterConfig {
        ChatFilterConfig::from_parts(&PropertiesParser::from_content("General.ini", ini), words)
    }

    #[test]
    fn matched_words_are_replaced_case_insensitively() {
        let c = cfg(
            "UseChatFilter = True\nChatFilterChars = ^_^\n",
            "# comment\nsuck\nfuck\n",
        );
        assert_eq!(c.filter("you suck").as_deref(), Some("you ^_^"));
        assert_eq!(
            c.filter("SUCK and FuCk").as_deref(),
            Some("^_^ and ^_^"),
            "Java prefixes every pattern with (?i)"
        );
        assert_eq!(c.filter("perfectly fine"), None, "no match → no allocation");
    }

    /// A pattern also matches inside a longer word.
    #[test]
    fn a_pattern_matches_inside_a_longer_word() {
        let c = cfg("UseChatFilter = True\n", "ass\n");
        assert_eq!(c.filter("classic").as_deref(), Some("cl^_^ic"));
    }

    #[test]
    fn the_filter_is_inert_while_disabled() {
        let c = cfg("UseChatFilter = False\n", "suck\n");
        assert!(!c.use_say_filter);
        assert_eq!(c.filter("you suck"), None);
    }

    /// Comment and blank lines are not patterns; a BOM must not turn the first
    /// comment into one.
    #[test]
    fn comments_blanks_and_a_bom_are_skipped() {
        let c = cfg("UseChatFilter = True\n", "\u{feff}# header\n\n  \nreal\n");
        assert_eq!(c.patterns.len(), 1);
        assert_eq!(c.filter("a real word").as_deref(), Some("a ^_^ word"));
    }

    /// One bad pattern must not take the rest of the list with it.
    #[test]
    fn an_invalid_pattern_is_skipped_not_fatal() {
        let c = cfg("UseChatFilter = True\n", "good\n[unclosed\nalso_good\n");
        assert_eq!(c.patterns.len(), 2);
        assert_eq!(c.filter("good").as_deref(), Some("^_^"));
    }

    #[test]
    fn every_shipped_ban_channel_resolves() {
        let c = cfg(
            "BanChatChannels = GENERAL;SHOUT;TRADE;HERO_VOICE;WHISPER\n",
            "",
        );
        for ty in [
            ChatType::General,
            ChatType::Shout,
            ChatType::Trade,
            ChatType::HeroVoice,
            ChatType::Whisper,
        ] {
            assert!(c.ban_chat_channels.contains(&ty), "missing {ty:?}");
        }
        assert_eq!(c.ban_chat_channels.len(), 5, "and nothing was dropped");
        assert!(!c.ban_chat_channels.contains(&ChatType::Party));
    }

    #[test]
    fn an_unknown_channel_name_is_skipped_not_fatal() {
        let c = cfg("BanChatChannels = GENERAL;NOT_A_CHANNEL;TRADE\n", "");
        assert_eq!(c.ban_chat_channels.len(), 2);
        assert!(c.ban_chat_channels.contains(&ChatType::General));
        assert!(c.ban_chat_channels.contains(&ChatType::Trade));
    }
}
