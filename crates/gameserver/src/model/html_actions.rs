//! The actions of the html pages the server sent, which are the only bypasses
//! and links a client may send back. Port of CT_0's html action cache
//! (`Player._htmlActionCaches`, `HtmlUtil.buildHtmlActionCache`,
//! `Player.validateHtmlAction`).

/// Which window a page went to. Each window keeps the actions of its last page
/// only, so a new npc dialog does not drop the links of an open tutorial page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HtmlActionScope {
    /// `NpcHtmlMessage` with no item id.
    NpcHtml,
    /// `NpcHtmlMessage` with an item id (admin pages, books).
    NpcItemHtml,
    TutorialHtml,
    CommunityBoard,
}

const SCOPE_COUNT: usize = 4;

/// Marks a bypass that takes a value typed by the player: everything from the
/// first `$` on is cut, and the rest must prefix the command sent back.
/// `bypass -h npc_5_Quest Q1 $answer` lets `npc_5_Quest Q1 7` through.
const VALUE_PARAMETER_START: char = '$';

#[derive(Default)]
struct ScopeActions {
    origin_object_id: i32,
    actions: Vec<String>,
}

#[derive(Default)]
pub struct HtmlActionCache {
    scopes: [ScopeActions; SCOPE_COUNT],
}

impl HtmlActionCache {
    /// Forget the actions of `scope` (a new page replaces the old one, or the
    /// window closed).
    pub fn clear(&mut self, scope: HtmlActionScope) {
        let entry = &mut self.scopes[scope as usize];
        entry.actions.clear();
        entry.origin_object_id = 0;
    }

    /// Replace the actions of `scope` with every `bypass` and `link` in `html`.
    /// `origin_object_id` is the object that showed the page, 0 for none.
    pub fn record(&mut self, scope: HtmlActionScope, origin_object_id: i32, html: &str) {
        let entry = &mut self.scopes[scope as usize];
        entry.origin_object_id = origin_object_id;
        entry.actions.clear();
        entry.actions.extend(bypass_actions(html));
        entry.actions.extend(link_actions(html));
    }

    pub fn actions(&self, scope: HtmlActionScope) -> &[String] {
        &self.scopes[scope as usize].actions
    }

    /// The origin object id of the page that offered `action`, or `None` when
    /// no open page offers it.
    pub fn validate(&self, action: &str) -> Option<i32> {
        self.scopes
            .iter()
            .find(|scope| {
                scope
                    .actions
                    .iter()
                    .any(|cached| action_matches(cached, action))
            })
            .map(|scope| scope.origin_object_id)
    }
}

fn action_matches(cached: &str, action: &str) -> bool {
    match cached.strip_suffix(VALUE_PARAMETER_START) {
        Some(prefix) => action.starts_with(prefix.trim()),
        None => cached == action,
    }
}

/// The quoted attribute values that start with `keyword` (matched without
/// regard to case), with the keyword cut off: `action="bypass -h X"` gives
/// ` -h X` for the keyword `="bypass `.
fn attribute_values<'h>(html: &'h str, keyword: &'static str) -> impl Iterator<Item = &'h str> {
    // Lower-casing ASCII keeps every byte offset, so offsets found in the
    // lower-case copy cut the original.
    let lower = html.to_ascii_lowercase();
    let mut search_from = 0;
    std::iter::from_fn(move || {
        let start = search_from + lower[search_from..].find(keyword)? + keyword.len();
        let end = start + lower[start..].find('"')?;
        search_from = end;
        Some(&html[start..end])
    })
}

fn bypass_actions(html: &str) -> impl Iterator<Item = String> + '_ {
    attribute_values(html, "=\"bypass ").map(|value| {
        let command = match value.to_ascii_lowercase().find("-h ") {
            Some(flag) => &value[flag + 3..],
            None => value,
        }
        .trim();
        match command.find(VALUE_PARAMETER_START) {
            Some(value_start) => command[..=value_start].to_string(),
            None => command.to_string(),
        }
    })
}

fn link_actions(html: &str) -> impl Iterator<Item = String> + '_ {
    attribute_values(html, "=\"link ")
        .map(str::trim)
        .filter(|path| !path.is_empty() && !path.contains(".."))
        .map(|path| format!("link {path}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cache_with(html: &str) -> HtmlActionCache {
        let mut cache = HtmlActionCache::default();
        cache.record(HtmlActionScope::NpcHtml, 42, html);
        cache
    }

    #[test]
    fn a_bypass_on_the_page_is_accepted_with_its_origin() {
        let cache = cache_with(r#"<a action="bypass -h npc_42_Chat 1">Next</a>"#);
        assert_eq!(cache.validate("npc_42_Chat 1"), Some(42));
        assert_eq!(cache.validate("npc_42_Chat 2"), None);
    }

    #[test]
    fn a_bypass_without_the_h_flag_and_in_any_case_is_recorded() {
        let cache = cache_with(r#"<BUTTON ACTION="BYPASS _bbshome">x</button>"#);
        assert_eq!(cache.validate("_bbshome"), Some(42));
    }

    #[test]
    fn a_dollar_bypass_matches_by_prefix() {
        let cache = cache_with(r#"<button action="bypass -h npc_42_Quest Q1 $answer" value=ok>"#);
        assert_eq!(cache.validate("npc_42_Quest Q1 7"), Some(42));
        assert_eq!(cache.validate("npc_42_Link x"), None);
    }

    #[test]
    fn links_are_recorded_with_their_keyword_and_traversal_is_dropped() {
        let cache =
            cache_with(r#"<a action="link default/1.htm">a</a><a action="link ../x">b</a>"#);
        assert_eq!(cache.validate("link default/1.htm"), Some(42));
        assert_eq!(cache.validate("link ../x"), None);
    }

    #[test]
    fn a_new_page_replaces_the_scope_but_not_the_others() {
        let mut cache = cache_with(r#"<a action="bypass -h old">"#);
        cache.record(
            HtmlActionScope::TutorialHtml,
            0,
            r#"<a action="bypass -h tutorial">"#,
        );
        cache.record(HtmlActionScope::NpcHtml, 7, r#"<a action="bypass -h new">"#);
        assert_eq!(cache.validate("old"), None);
        assert_eq!(cache.validate("new"), Some(7));
        assert_eq!(cache.validate("tutorial"), Some(0));
        cache.clear(HtmlActionScope::TutorialHtml);
        assert_eq!(cache.validate("tutorial"), None);
    }
}
