//! Logs input that no handler knows, such as an unknown opcode or bypass command.
//!
//! Anyone who can connect can send such input, so it must not flood the log. Each
//! connection gets one line per different input, up to [`PROBE_LOG_CAP`] lines, and then
//! one last line. The line for an opcode also shows the first bytes of the packet, to help
//! find out what it was.
//!
//! The record belongs to the session, so going back to the character selection does not
//! reset it.

use std::collections::BTreeSet;

use tracing::warn;

/// How many different unknown inputs of one connection are logged.
pub const PROBE_LOG_CAP: usize = 32;

/// The longest part of a command that is logged. The client chooses this text, so it has to
/// be limited.
const MAX_ECHO: usize = 80;

/// How many bytes of an unknown packet are logged.
const MAX_PAYLOAD_PREVIEW: usize = 16;

/// The kind of unknown input. It keeps opcode `0x32` and extended opcode `0x0032` apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Probe<'a> {
    /// An unknown opcode and the rest of the packet.
    Opcode(u8, &'a [u8]),
    /// An unknown opcode after `0xD0` and the rest of the packet.
    ExOpcode(u16, &'a [u8]),
    /// A `bypass -h` command the router has no branch for. Deduped on the
    /// leading verb, so `Foo 1` and `Foo 2` are one entry; the first sighting
    /// logs the whole command.
    Bypass(&'a str),
}

impl Probe<'_> {
    /// The key to find input that was already logged. A bypass command is stored as a hash,
    /// because the client decides how long it is.
    fn key(&self) -> u64 {
        match *self {
            Probe::Opcode(op, _) => u64::from(op),
            Probe::ExOpcode(sub, _) => 1 << 32 | u64::from(sub),
            Probe::Bypass(cmd) => {
                let verb = cmd.split_whitespace().next().unwrap_or("");
                2 << 32 | u64::from(fnv1a32(verb))
            }
        }
    }
}

/// FNV-1a over the verb's bytes. A hash and not the string because the set is
/// the memory bound: a collision costs one missed log line, a stored key costs
/// whatever the client chose to send.
fn fnv1a32(s: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for b in s.as_bytes() {
        h ^= u32::from(*b);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// Render a client-supplied string for a log line: control characters escaped
/// so it cannot forge a line in the plain-text sink, and truncated so it cannot
/// flood one.
fn echo(s: &str) -> String {
    let mut out = String::with_capacity(s.len().min(MAX_ECHO) + 3);
    for c in s.chars().take(MAX_ECHO) {
        match c {
            '\n' | '\r' | '\t' => out.push_str(&c.escape_default().to_string()),
            c if c.is_control() => out.push('\u{fffd}'),
            c => out.push(c),
        }
    }
    if s.chars().nth(MAX_ECHO).is_some() {
        out.push('…');
    }
    out
}

/// The length of a packet and its first bytes in hex. A client cannot forge log lines with
/// hex.
fn payload(body: &[u8]) -> String {
    if body.is_empty() {
        return "empty".to_string();
    }
    let mut out = String::with_capacity(MAX_PAYLOAD_PREVIEW * 3 + 16);
    out.push_str(&format!("{} B [", body.len()));
    for (i, b) in body.iter().take(MAX_PAYLOAD_PREVIEW).enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(&format!("{b:02x}"));
    }
    if body.len() > MAX_PAYLOAD_PREVIEW {
        out.push_str(" …");
    }
    out.push(']');
    out
}

/// Which unknown inputs of a connection were already logged.
#[derive(Debug, Clone, Default)]
pub struct ProbeLog {
    seen: BTreeSet<u64>,
    /// Set once the cap is announced, so the closing line is logged once and
    /// not on every further probe.
    capped: bool,
}

impl ProbeLog {
    /// Logs the input if it is new for this connection. Returns whether it was logged.
    pub fn report(&mut self, client_id: u32, probe: Probe<'_>) -> bool {
        if self.capped {
            return false;
        }
        if !self.seen.insert(probe.key()) {
            return false;
        }
        if self.seen.len() > PROBE_LOG_CAP {
            self.capped = true;
            warn!(
                "GameLoop: client {client_id} has sent {PROBE_LOG_CAP} distinct unrecognised \
                 requests; not logging further ones for this connection."
            );
            return true;
        }
        match probe {
            Probe::Opcode(op, body) => warn!(
                "GameLoop: client {client_id} sent opcode 0x{op:02x}, unhandled (no dispatch \
                 arm). Payload {}.",
                payload(body)
            ),
            Probe::ExOpcode(sub, body) => warn!(
                "GameLoop: client {client_id} sent ex-opcode 0x{sub:04x}, unhandled (no dispatch \
                 arm). Payload {}.",
                payload(body)
            ),
            Probe::Bypass(cmd) => warn!(
                "Bypass: client {client_id} sent unhandled bypass [{}].",
                echo(cmd)
            ),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repeated_probe_is_logged_once() {
        let mut log = ProbeLog::default();
        assert!(log.report(1, Probe::Opcode(0xff, &[])));
        assert!(!log.report(1, Probe::Opcode(0xff, &[])));
        assert!(!log.report(1, Probe::Opcode(0xff, &[])));
    }

    #[test]
    fn distinct_probes_each_get_a_line() {
        let mut log = ProbeLog::default();
        assert!(log.report(1, Probe::Opcode(0xff, &[])));
        assert!(log.report(1, Probe::Opcode(0xfe, &[])));
        assert!(log.report(1, Probe::ExOpcode(0x0032, &[])));
    }

    /// Opcode `0x32` is `AttackRequest`; ex-opcode `0x0032` is unassigned in
    /// this chronicle. The keys are tagged so one cannot mask the other.
    #[test]
    fn an_opcode_and_an_ex_opcode_with_the_same_number_are_different_probes() {
        let mut log = ProbeLog::default();
        assert!(log.report(1, Probe::Opcode(0x32, &[])));
        assert!(log.report(1, Probe::ExOpcode(0x0032, &[])));
    }

    /// Bypasses dedupe on the verb, so a dialog looping `Foo 1`, `Foo 2`, …
    /// cannot spend the cap one argument at a time.
    #[test]
    fn a_bypass_dedupes_on_its_verb() {
        let mut log = ProbeLog::default();
        assert!(log.report(1, Probe::Bypass("item_auction_withdraw")));
        assert!(!log.report(1, Probe::Bypass("item_auction_withdraw")));
        assert!(log.report(1, Probe::Bypass("something_else 1")));
        assert!(!log.report(1, Probe::Bypass("something_else 2")));
    }

    #[test]
    fn the_cap_is_announced_once_and_then_the_connection_is_silent() {
        let mut log = ProbeLog::default();
        for op in 0..PROBE_LOG_CAP {
            assert!(
                log.report(1, Probe::ExOpcode(op as u16, &[])),
                "probe {op} is within the cap"
            );
        }
        // The one past the cap is the closing line…
        assert!(log.report(1, Probe::ExOpcode(PROBE_LOG_CAP as u16, &[])));
        // …and everything after it, new or repeated, is silent.
        assert!(!log.report(1, Probe::ExOpcode(PROBE_LOG_CAP as u16 + 1, &[])));
        assert!(!log.report(1, Probe::Opcode(0xff, &[])));
    }

    #[test]
    fn the_payload_is_rendered_with_its_length_and_bytes() {
        assert_eq!(payload(&[0x03, 0x00, 0x5c]), "3 B [03 00 5c]");
    }

    #[test]
    fn an_empty_payload_says_so() {
        assert_eq!(payload(&[]), "empty");
    }

    #[test]
    fn a_long_payload_is_truncated_but_still_reports_its_full_length() {
        let body = vec![0xabu8; 300];
        let shown = payload(&body);
        assert!(shown.starts_with("300 B ["), "{shown}");
        assert!(shown.ends_with(" …]"), "{shown}");
        assert_eq!(shown.matches("ab").count(), MAX_PAYLOAD_PREVIEW);
        // A body exactly at the limit is not marked as truncated.
        assert!(!payload(&[0xabu8; MAX_PAYLOAD_PREVIEW]).contains('…'));
    }

    #[test]
    fn the_payload_does_not_widen_the_dedupe_key() {
        let mut log = ProbeLog::default();
        assert!(log.report(1, Probe::Opcode(0xff, &[0x01])));
        assert!(!log.report(1, Probe::Opcode(0xff, &[0x02])));
        assert!(!log.report(1, Probe::Opcode(0xff, &[0x03, 0x04])));
    }

    /// The echoed command is client-controlled and reaches a plain-text sink,
    /// so a newline in it must not be able to forge a log line.
    #[test]
    fn a_newline_in_a_bypass_cannot_forge_a_log_line() {
        let forged = "x\nERROR fake line";
        assert_eq!(echo(forged), "x\\nERROR fake line");
        assert!(!echo(forged).contains('\n'));
        assert!(!echo("bell\u{7}").contains('\u{7}'));
    }

    /// …and a long one must not be able to flood it.
    #[test]
    fn a_long_bypass_is_truncated() {
        let long = "a".repeat(4096);
        let shown = echo(&long);
        assert!(shown.starts_with(&"a".repeat(MAX_ECHO)));
        assert!(shown.ends_with('…'));
        assert_eq!(shown.chars().count(), MAX_ECHO + 1);
        // A command exactly at the limit is not marked as truncated.
        assert!(!echo(&"a".repeat(MAX_ECHO)).ends_with('…'));
    }
}
