//! Sends mail over SMTP (Amazon SES in production): one to verify an address and one to
//! reset a password. Both contain a signed link from `auth::token`.
//!
//! Without SMTP settings the link is written to the log instead, which is enough for
//! development. `main` warns about it at boot.

use lettre::message::{Mailbox, MultiPart, SinglePart, header::ContentType};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use crate::config::DashboardConfig;

#[derive(Debug, thiserror::Error)]
pub enum MailError {
    #[error("invalid email address: {0}")]
    Address(String),
    #[error("could not build the message: {0}")]
    Build(String),
    #[error("SMTP delivery failed: {0}")]
    Send(String),
}

#[derive(Clone)]
pub struct Mailer {
    /// `None` without SMTP settings. Links are then logged instead of sent.
    transport: Option<AsyncSmtpTransport<Tokio1Executor>>,
    from: Option<Mailbox>,
    site_name: String,
}

impl Mailer {
    /// Builds a mailer. If the host, the username or the password is missing, it only logs
    /// the links.
    pub fn from_config(config: &DashboardConfig) -> Self {
        let configured = !config.smtp_host.is_empty()
            && !config.smtp_username.is_empty()
            && !config.smtp_password.is_empty();

        if !configured {
            return Self::disabled();
        }

        let from = match config.smtp_from.parse::<Mailbox>() {
            Ok(mailbox) => mailbox,
            Err(e) => {
                tracing::error!(
                    "SmtpFrom is not a valid address ({}): {e}. Email is disabled.",
                    config.smtp_from
                );
                return Self::disabled();
            }
        };

        // SES needs TLS on every port.
        let builder = if uses_implicit_tls(config.smtp_port) {
            AsyncSmtpTransport::<Tokio1Executor>::relay(&config.smtp_host)
        } else {
            AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&config.smtp_host)
        };

        let transport = match builder {
            Ok(builder) => builder
                .port(config.smtp_port)
                .credentials(Credentials::new(
                    config.smtp_username.clone(),
                    config.smtp_password.clone(),
                ))
                .build(),
            Err(e) => {
                tracing::error!("cannot build the SMTP transport: {e}. Email is disabled.");
                return Self::disabled();
            }
        };

        tracing::info!(
            "email enabled: {}:{} as {}",
            config.smtp_host,
            config.smtp_port,
            config.smtp_from
        );

        Self {
            transport: Some(transport),
            from: Some(from),
            site_name: site_name_from(&config.site_base_url),
        }
    }

    fn disabled() -> Self {
        Self {
            transport: None,
            from: None,
            site_name: "BattleCrab".to_string(),
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.transport.is_some()
    }

    /// Confirm a new address. The link is what actually writes
    /// `accounts.email`, so an address only becomes stored once it is proven.
    pub async fn send_email_verification(
        &self,
        to: &str,
        login: &str,
        link: &str,
    ) -> Result<(), MailError> {
        let subject = format!("Confirm your email for {}", self.site_name);
        let text = format!(
            "Hi {login},\n\n\
             Confirm this address so it can be used to reset your {site} password:\n\n\
             {link}\n\n\
             The link is valid for 24 hours. Until you use it, nothing changes on your account.\n\n\
             If you didn't ask for this, you can ignore this email.\n",
            site = self.site_name
        );
        self.send(to, &subject, text, link, "Confirm email address")
            .await
    }

    /// Reset a forgotten password. The link stops working the moment the
    /// password changes, so it is single-use by construction.
    pub async fn send_password_reset(
        &self,
        to: &str,
        login: &str,
        link: &str,
    ) -> Result<(), MailError> {
        let subject = format!("Reset your {} password", self.site_name);
        let text = format!(
            "Hi {login},\n\n\
             Someone asked to reset the password for your {site} account. Use this link:\n\n\
             {link}\n\n\
             The link is valid for 1 hour and can only be used once.\n\n\
             If this wasn't you, ignore this email — your password stays as it is.\n",
            site = self.site_name
        );
        self.send(to, &subject, text, link, "Reset password").await
    }

    async fn send(
        &self,
        to: &str,
        subject: &str,
        text: String,
        link: &str,
        button_label: &str,
    ) -> Result<(), MailError> {
        let (Some(transport), Some(from)) = (&self.transport, &self.from) else {
            // Without SMTP settings, the link is logged as a warning. This is the only way
            // to use it on a developer's machine.
            tracing::warn!("email disabled; {subject} link for {to}: {link}");
            return Ok(());
        };

        let message = build_message(
            from.clone(),
            to,
            subject,
            &text,
            &html_body(&self.site_name, &text, link, button_label),
        )?;

        transport
            .send(message)
            .await
            .map_err(|e| MailError::Send(format!("{e}")))?;

        Ok(())
    }
}

/// Ports 465 and 2465 expect TLS from the first byte; 25, 587 and 2587 start
/// plaintext and upgrade with STARTTLS. Choosing wrong either hangs the
/// connection or fails the handshake, so it is derived rather than configured.
fn uses_implicit_tls(port: u16) -> bool {
    matches!(port, 465 | 2465)
}

/// Builds the message as text and HTML, with the text first. Every mail program can show
/// text, and spam filters distrust mails with HTML only.
fn build_message(
    from: Mailbox,
    to: &str,
    subject: &str,
    text: &str,
    html: &str,
) -> Result<Message, MailError> {
    let to: Mailbox = to.parse().map_err(|e| MailError::Address(format!("{e}")))?;

    Message::builder()
        .from(from)
        .to(to)
        .subject(subject)
        .multipart(
            MultiPart::alternative()
                .singlepart(
                    SinglePart::builder()
                        .header(ContentType::TEXT_PLAIN)
                        .body(text.to_string()),
                )
                .singlepart(
                    SinglePart::builder()
                        .header(ContentType::TEXT_HTML)
                        .body(html.to_string()),
                ),
        )
        .map_err(|e| MailError::Build(format!("{e}")))
}

/// Simple HTML with the styles inside the tags, because mail programs remove `<style>` and
/// external CSS.
fn html_body(site: &str, text: &str, link: &str, button_label: &str) -> String {
    let intro = text
        .lines()
        .take_while(|line| !line.contains("http"))
        .map(|line| html_escape(line.trim()))
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("<br>");

    format!(
        r#"<!doctype html>
<html><body style="margin:0;padding:24px;background:#eef4fd;font-family:system-ui,-apple-system,'Segoe UI',Roboto,sans-serif;color:#0a1a30">
  <div style="max-width:480px;margin:0 auto;background:#fff;border-radius:16px;padding:28px">
    <p style="margin:0 0 18px;font-size:18px;font-weight:700">{site}</p>
    <p style="margin:0 0 22px;font-size:15px;line-height:1.55">{intro}</p>
    <p style="margin:0 0 22px">
      <a href="{link}" style="display:inline-block;background:#ffd700;color:#00122a;text-decoration:none;font-weight:700;font-size:15px;padding:12px 22px;border-radius:10px">{button_label}</a>
    </p>
    <p style="margin:0;font-size:12px;color:#4a5f7e;line-height:1.5">
      If the button doesn't work, copy this into your browser:<br>
      <span style="word-break:break-all">{link}</span>
    </p>
  </div>
</body></html>"#
    )
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// "https://battlecrab.com" -> "Battlecrab", for use in subjects and greetings.
fn site_name_from(site_base_url: &str) -> String {
    let host = site_base_url
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("");

    let label = host
        .strip_prefix("www.")
        .unwrap_or(host)
        .split('.')
        .next()
        .unwrap_or("");

    if label.is_empty() {
        return "BattleCrab".to_string();
    }
    let mut chars = label.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => "BattleCrab".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_name_is_derived_from_the_site_url() {
        assert_eq!(site_name_from("https://battlecrab.com"), "Battlecrab");
        assert_eq!(site_name_from("https://www.battlecrab.com"), "Battlecrab");
        assert_eq!(site_name_from("http://localhost:3000"), "Localhost");
        assert_eq!(site_name_from(""), "BattleCrab");
    }

    #[test]
    fn html_body_escapes_and_keeps_the_link_clickable() {
        let html = html_body(
            "Site",
            "Hi <script>\nuse http://x",
            "https://x/y?t=1&b=2",
            "Go",
        );
        assert!(
            html.contains("&lt;script&gt;"),
            "must escape injected markup"
        );
        assert!(
            html.contains("https://x/y?t=1&b=2"),
            "link must survive verbatim"
        );
        assert!(html.contains(">Go<"));
    }

    #[test]
    fn html_body_stops_the_intro_before_the_raw_link() {
        // The URL is rendered as a button and a copyable span, not inline prose.
        let html = html_body(
            "Site",
            "Line one\n\nhttps://example.com/tok\n\ntrailing",
            "https://example.com/tok",
            "Go",
        );
        let intro_end = html.find("<a href").unwrap();
        assert!(!html[..intro_end].contains("example.com"));
    }

    #[test]
    fn tls_mode_is_chosen_by_port() {
        // Ports 465 and 2465 use TLS from the start, and the others switch to it with
        // STARTTLS.
        assert!(uses_implicit_tls(465));
        assert!(uses_implicit_tls(2465));
        assert!(!uses_implicit_tls(587));
        assert!(!uses_implicit_tls(25));
        assert!(!uses_implicit_tls(2587));
    }

    #[test]
    fn message_carries_both_alternatives_and_the_link() {
        let from: Mailbox = "BattleCrab <no-reply@battlecrab.com>".parse().unwrap();
        let msg = build_message(
            from,
            "player@example.com",
            "Reset your password",
            "text version https://site/reset?token=abc",
            "<p>html version</p>",
        )
        .expect("message should build");

        let raw = String::from_utf8(msg.formatted()).unwrap();
        assert!(raw.contains("Subject: Reset your password"));
        assert!(raw.contains("To: player@example.com"));
        assert!(raw.contains("From: BattleCrab <no-reply@battlecrab.com>"));
        assert!(raw.contains("multipart/alternative"));
        assert!(raw.contains("text/plain"));
        assert!(raw.contains("text/html"));
        // The token must survive MIME encoding intact or the link is useless.
        assert!(raw.replace("=\r\n", "").contains("token=abc"));
    }

    #[test]
    fn an_invalid_recipient_is_rejected_before_sending() {
        let from: Mailbox = "a@b.c".parse().unwrap();
        let err = build_message(from, "not-an-address", "s", "t", "h").unwrap_err();
        assert!(matches!(err, MailError::Address(_)));
    }

    #[test]
    fn a_disabled_mailer_reports_itself_as_disabled() {
        let mailer = Mailer::disabled();
        assert!(!mailer.is_enabled());
    }

    #[tokio::test]
    async fn a_disabled_mailer_succeeds_without_sending() {
        // Local development must not fail just because SMTP is unconfigured.
        let mailer = Mailer::disabled();
        assert!(
            mailer
                .send_email_verification("a@b.c", "alice", "https://x/t")
                .await
                .is_ok()
        );
        assert!(
            mailer
                .send_password_reset("a@b.c", "alice", "https://x/t")
                .await
                .is_ok()
        );
    }
}
