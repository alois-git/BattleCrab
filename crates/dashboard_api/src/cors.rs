//! Decides which websites may call this API with a login cookie: `battlecrab.com` and its
//! subdomains.
//!
//! A simple `ends_with("battlecrab.com")` would also accept `evilbattlecrab.com`, which
//! anyone can register. An accepted website can use a logged-in user's account, so the
//! scheme, the port and every part of the name are checked.

/// One entry from `AllowedOrigins`.
#[derive(Debug, Clone, PartialEq)]
pub enum OriginRule {
    /// A full origin, matched exactly (`http://localhost:3000`).
    Exact(String),
    /// A registrable domain: matches the domain itself and any subdomain,
    /// over HTTPS only (`battlecrab.com`).
    Domain(String),
}

#[derive(Debug, Clone, Default)]
pub struct OriginPolicy {
    rules: Vec<OriginRule>,
}

impl OriginPolicy {
    /// Parses a list separated by commas. An entry with `://` is an exact origin. Anything
    /// else is a domain, with or without `*.` in front.
    pub fn parse(raw: &str) -> Self {
        let rules = raw
            .split(',')
            .map(str::trim)
            .filter(|entry| !entry.is_empty())
            .map(|entry| {
                let entry = entry.trim_end_matches('/').to_ascii_lowercase();
                if entry.contains("://") {
                    OriginRule::Exact(entry)
                } else {
                    OriginRule::Domain(entry.trim_start_matches("*.").to_string())
                }
            })
            .collect();
        Self { rules }
    }

    /// Adds one exact origin. It does not include subdomains or other ports.
    pub fn push_exact(&mut self, origin: &str) {
        self.rules.push(OriginRule::Exact(
            origin.trim_end_matches('/').to_ascii_lowercase(),
        ));
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    pub fn rules(&self) -> &[OriginRule] {
        &self.rules
    }

    /// Whether an `Origin` header value is allowed.
    pub fn allows(&self, origin: &str) -> bool {
        let origin = origin.trim();
        // "null" is what a sandboxed iframe or a file:// page sends. Never trust it.
        if origin.is_empty() || origin.eq_ignore_ascii_case("null") {
            return false;
        }
        let origin = origin.to_ascii_lowercase();

        self.rules.iter().any(|rule| match rule {
            OriginRule::Exact(allowed) => *allowed == origin,
            OriginRule::Domain(domain) => matches_domain(&origin, domain),
        })
    }
}

/// Whether the origin is `https://<domain>` or a subdomain of it, with an optional port.
/// Plain HTTP is refused, because an attacker on the network could pretend to be that site.
fn matches_domain(origin: &str, domain: &str) -> bool {
    let Some(host_port) = origin.strip_prefix("https://") else {
        return false;
    };

    // An origin is only a scheme, a host and a port. Refuse anything else.
    if host_port.is_empty()
        || host_port.contains('/')
        || host_port.contains('?')
        || host_port.contains('#')
        || host_port.contains('@')
    {
        return false;
    }

    // Remove the port if there is one. An address in brackets is IPv6 and never matches a
    // domain.
    if host_port.contains('[') || host_port.contains(']') {
        return false;
    }
    let host = match host_port.rsplit_once(':') {
        Some((host, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => host,
        Some(_) => return false, // a colon that isn't a valid port
        None => host_port,
    };

    // No part of the name may be empty. This refuses a leading dot, a trailing dot and
    // double dots.
    if host.is_empty() || host.split('.').any(|label| label.is_empty()) {
        return false;
    }

    if host == domain {
        return true;
    }

    // The dot in front matters: `evilbattlecrab.com` ends with `battlecrab.com`, but not
    // with `.battlecrab.com`.
    host.ends_with(&format!(".{domain}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> OriginPolicy {
        OriginPolicy::parse("battlecrab.com")
    }

    #[test]
    fn allows_the_apex_domain_and_subdomains() {
        let p = policy();
        assert!(p.allows("https://battlecrab.com"));
        assert!(p.allows("https://www.battlecrab.com"));
        assert!(p.allows("https://api.battlecrab.com"));
        assert!(p.allows("https://static.battlecrab.com"));
        assert!(p.allows("https://deep.nested.battlecrab.com"));
    }

    #[test]
    fn rejects_lookalike_domains() {
        let p = policy();
        // The whole point: a plain ends_with() would accept these.
        assert!(!p.allows("https://evilbattlecrab.com"));
        assert!(!p.allows("https://notbattlecrab.com"));
        assert!(!p.allows("https://xbattlecrab.com"));
    }

    #[test]
    fn rejects_the_domain_as_a_prefix_of_someone_elses() {
        let p = policy();
        assert!(!p.allows("https://battlecrab.com.evil.example"));
        assert!(!p.allows("https://battlecrab.company"));
    }

    #[test]
    fn rejects_plain_http_for_the_domain_rule() {
        let p = policy();
        assert!(!p.allows("http://battlecrab.com"));
        assert!(!p.allows("http://www.battlecrab.com"));
    }

    #[test]
    fn rejects_other_schemes_and_junk() {
        let p = policy();
        assert!(!p.allows("null"));
        assert!(!p.allows(""));
        assert!(!p.allows("   "));
        assert!(!p.allows("battlecrab.com"));
        assert!(!p.allows("file://battlecrab.com"));
        assert!(!p.allows("ftp://battlecrab.com"));
        assert!(!p.allows("https://"));
    }

    #[test]
    fn rejects_origins_carrying_more_than_scheme_host_port() {
        let p = policy();
        assert!(!p.allows("https://evil.example/https://battlecrab.com"));
        assert!(!p.allows("https://battlecrab.com/path"));
        assert!(!p.allows("https://battlecrab.com?x=1"));
        assert!(!p.allows("https://battlecrab.com#f"));
        assert!(!p.allows("https://user@battlecrab.com"));
        assert!(!p.allows("https://evil.example@battlecrab.com"));
    }

    #[test]
    fn rejects_empty_labels_and_trailing_dots() {
        let p = policy();
        assert!(!p.allows("https://.battlecrab.com"));
        assert!(!p.allows("https://battlecrab.com."));
        assert!(!p.allows("https://..battlecrab.com"));
    }

    #[test]
    fn allows_an_explicit_port_on_the_domain() {
        let p = policy();
        assert!(p.allows("https://battlecrab.com:8443"));
        assert!(p.allows("https://api.battlecrab.com:8443"));
        assert!(!p.allows("https://battlecrab.com:notaport"));
        assert!(!p.allows("https://battlecrab.com:"));
    }

    #[test]
    fn rejects_ipv6_literals() {
        let p = policy();
        assert!(!p.allows("https://[::1]"));
        assert!(!p.allows("https://[::1]:8443"));
    }

    #[test]
    fn matching_is_case_insensitive() {
        let p = policy();
        assert!(p.allows("HTTPS://API.BattleCrab.COM"));
    }

    #[test]
    fn exact_entries_match_only_themselves() {
        let p = OriginPolicy::parse("http://localhost:3000");
        assert!(p.allows("http://localhost:3000"));
        assert!(!p.allows("http://localhost:3001"));
        assert!(!p.allows("https://localhost:3000"));
        assert!(!p.allows("http://evil.example"));
    }

    #[test]
    fn parses_mixed_entries_and_wildcard_syntax() {
        let p = OriginPolicy::parse(" *.battlecrab.com , http://localhost:3000/ ,, ");
        assert_eq!(
            p.rules(),
            &[
                OriginRule::Domain("battlecrab.com".into()),
                OriginRule::Exact("http://localhost:3000".into()),
            ]
        );
        assert!(p.allows("https://api.battlecrab.com"));
        assert!(p.allows("http://localhost:3000"));
        assert!(!p.allows("https://evil.example"));
    }

    #[test]
    fn push_exact_adds_only_that_origin() {
        let mut p = policy();
        p.push_exact("http://localhost:3000/");
        assert!(p.allows("http://localhost:3000"));
        assert!(p.allows("HTTP://LOCALHOST:3000"));
        assert!(!p.allows("http://localhost:3001"));
        assert!(!p.allows("https://localhost:3000"));
        assert!(!p.allows("http://localhost.evil.example:3000"));
        // And the configured rules are untouched.
        assert!(p.allows("https://battlecrab.com"));
        assert!(!p.allows("https://evilbattlecrab.com"));
    }

    #[test]
    fn an_empty_policy_allows_nothing() {
        let p = OriginPolicy::parse("");
        assert!(p.is_empty());
        assert!(!p.allows("https://battlecrab.com"));
    }
}
