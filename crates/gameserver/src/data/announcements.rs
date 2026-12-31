//! The announcements of the server (`data/Announcements.xml`).

use quick_xml::events::Event;

use crate::data::xml::{self, attr_str};

const ANNOUNCEMENTS_FILE: &str = "data/Announcements.xml";

#[derive(Debug, Clone, PartialEq)]
pub struct Announcement {
    pub message: String,
    pub is_critical: bool,
    /// Only for the automatic ones. The others are shown at login.
    pub repeat: Option<Repeat>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Repeat {
    pub initial_delay_seconds: i64,
    pub delay_seconds: i64,
    /// 0 = forever.
    pub times: u32,
}

#[derive(Debug, Default)]
pub struct Announcements {
    pub list: Vec<Announcement>,
    /// Raised when the list changes, so that timers from before are ignored.
    pub generation: u32,
}

/// A missing file means that there are no announcements.
pub fn load(root: &str) -> Vec<Announcement> {
    let content = std::fs::read_to_string(format!("{root}{ANNOUNCEMENTS_FILE}"));
    let mut list = Vec::new();
    for event in xml::events_trimmed(&content.unwrap_or_default()) {
        let (Event::Start(e) | Event::Empty(e)) = event else {
            continue;
        };
        if e.name().as_ref() != "announcement" {
            continue;
        }
        let written = attr_str(&e, "message").unwrap_or_default();
        let message = match quick_xml::escape::unescape(&written) {
            Ok(message) => message.into_owned(),
            Err(_) => written,
        };
        if message.is_empty() {
            tracing::warn!("Announcements: an announcement has no message.");
            continue;
        }
        let is = |key: &str| attr_str(&e, key).as_deref() == Some("true");
        let number = |key: &str| attr_str(&e, key).and_then(|v| v.parse::<u32>().ok());
        let repeat = is("auto").then(|| Repeat {
            initial_delay_seconds: number("initial_delay").unwrap_or(0).into(),
            delay_seconds: number("delay").unwrap_or(0).max(1).into(),
            times: number("limit").unwrap_or(0),
        });
        list.push(Announcement {
            message,
            is_critical: is("critical"),
            repeat,
        });
    }
    list
}

pub fn save(root: &str, list: &[Announcement]) -> std::io::Result<()> {
    let mut content = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<list>\n");
    for announcement in list {
        let message = quick_xml::escape::escape(&announcement.message);
        let critical = announcement.is_critical;
        content += &format!("\t<announcement message=\"{message}\" critical=\"{critical}\"");
        if let Some(repeat) = &announcement.repeat {
            content += &format!(
                " auto=\"true\" initial_delay=\"{}\" delay=\"{}\" limit=\"{}\"",
                repeat.initial_delay_seconds, repeat.delay_seconds, repeat.times
            );
        }
        content += " />\n";
    }
    content += "</list>\n";
    std::fs::write(format!("{root}{ANNOUNCEMENTS_FILE}"), content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_announcements_are_read_again() {
        let folder = std::env::temp_dir().join(format!("announcements-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("data")).unwrap();
        let root = format!("{}/", folder.display());
        let list = vec![
            Announcement {
                message: "Welcome & \"enjoy\" <it>".into(),
                is_critical: false,
                repeat: None,
            },
            Announcement {
                message: "Vote!".into(),
                is_critical: true,
                repeat: Some(Repeat {
                    initial_delay_seconds: 5,
                    delay_seconds: 60,
                    times: 3,
                }),
            },
        ];
        save(&root, &list).unwrap();
        let read = load(&root);
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(read, list);
    }
}
