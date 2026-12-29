//! Copies the names and titles of NPCs between the server's data and the client's
//! `NpcName*.dat`.
//!
//! `NpcInfo` only carries a name or title when the template has `usingServerSideName` or
//! `usingServerSideTitle`. Otherwise the client looks them up in its own table.
//!
//! - [`sync_to_client`] rewrites the client's table and adds the NPCs it lacks.
//! - [`sync_to_datapack`] corrects the server's data. It never adds an NPC, because the
//!   client does not know its level, stats or drops.
//!
//! A name or title that is missing in the source does not delete the one in the target. It
//! is reported instead ([`Report::kept`]).
//!
//! The last column is the colour of the title. The server does not know it, so a row keeps
//! its colour, and a new row gets the most common one.
//!
//! The client finds a row by the template's `displayId`, not by its id. When two templates
//! with the same `displayId` have different names, neither is copied, and both are
//! reported.
//!
//! The packed file is read again and compared before anything is written.

use crate::dat_schema::{Layout, SchemaSet};
use crate::dat_text::bracket;
use crate::{client_dat, dat_pack, dat_text};
use gameserver::data::npc_data::{NpcData, NpcTemplate};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;

/// The columns of a line: `npc_begin id [name] [title] colour npc_end`. Only these three
/// are used, and any others stay as they are.
const ID: usize = 1;
const NAME: usize = 2;
const TITLE: usize = 3;
/// Only the tests use the colour, because the sync never writes it.
#[cfg(test)]
const COLOUR: usize = 4;
/// Shortest row that still has all four fields plus both labels.
const MIN_FIELDS: usize = 6;

/// Stages each direction announces through its progress callback, so a caller
/// can size a bar before starting. A dry run stops after the comparison.
pub const STAGES_TO_CLIENT_DRY: usize = 3;
pub const STAGES_TO_DATAPACK_DRY: usize = 4;
/// Both directions end in three more stages, and both write last.
pub const STAGES_WRITE: usize = 6;

pub struct Options {
    /// Report what would change without writing anything.
    pub dry_run: bool,
    /// Add rows for templates the client has no row for at all.
    pub append: bool,
}

/// One field of one row, before and after.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldChange {
    pub field: &'static str,
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowChange {
    pub id: i32,
    pub fields: Vec<FieldChange>,
}

/// An NPC one side has and the other does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: i32,
    pub name: String,
    pub title: String,
}

/// A field that the server's data leaves out but the client has. The client's value stays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub id: i32,
    pub field: &'static str,
    pub value: String,
}

pub struct Report {
    pub file: String,
    /// Rows in the client's table.
    pub total_rows: usize,
    /// Templates in the server's data, without those whose `displayId` is disputed.
    pub templates: usize,
    pub changed: Vec<RowChange>,
    /// NPCs without a row in the client. They are always listed. Whether they were added
    /// depends on `append`, see [`Report::written`].
    pub missing: Vec<Entry>,
    /// Client rows no template claims: NPCs of other chronicles, mostly.
    pub orphans: Vec<Entry>,
    pub kept: Vec<Kept>,
    /// NPCs without a name and title that the client does not have either. No row is added
    /// for them.
    pub skipped_blank: usize,
    /// Display ids claimed by two templates that disagree; left alone.
    pub conflicts: Vec<i32>,
    /// Of the rows touched, how many belong to templates whose strings the
    /// server sends anyway, making the client row cosmetic.
    pub server_side_name: usize,
    pub server_side_title: usize,
    /// Edited XML files. Only filled when copying from the client to the server. The other
    /// direction writes one table, [`Report::file`].
    pub files_written: Vec<String>,
    pub written: bool,
}

impl Report {
    /// An empty report for a run over `file`, with the number of templates and the disputed
    /// display ids.
    fn new(file: &str, templates: usize, conflicts: Vec<i32>) -> Self {
        Self {
            file: file.to_string(),
            total_rows: 0,
            templates,
            changed: Vec::new(),
            missing: Vec::new(),
            orphans: Vec::new(),
            kept: Vec::new(),
            skipped_blank: 0,
            conflicts,
            server_side_name: 0,
            server_side_title: 0,
            files_written: Vec::new(),
            written: false,
        }
    }
}

/// The client's table, decrypted and rendered as the reader's text.
struct Table {
    path: std::path::PathBuf,
    version: String,
    layout: Layout,
    enums: HashMap<String, HashMap<i64, String>>,
    lines: Vec<String>,
}

/// Decrypts the file `name` and turns it into text with the first layout that fits exactly.
fn read_table(
    set: &mut SchemaSet,
    system_dir: &Path,
    name: &str,
    progress: &mut dyn FnMut(&str),
) -> Result<Table, String> {
    let u = dat_text::unpack(set, system_dir, name, progress)?;
    Ok(Table {
        path: u.path,
        version: u.version,
        layout: u.layout,
        enums: u.enums,
        lines: u.text.lines().map(str::to_owned).collect(),
    })
}

/// One row of the client's table, as the two strings this tool cares about.
fn row_strings(line: &str) -> Option<(i32, String, String)> {
    let fields: Vec<&str> = line.split('\t').collect();
    if fields.first() != Some(&"npc_begin") || fields.len() < MIN_FIELDS {
        return None;
    }
    let id = fields[ID].parse().ok()?;
    Some((
        id,
        field_text(fields[NAME]).unwrap_or_default(),
        field_text(fields[TITLE]).unwrap_or_default(),
    ))
}

/// Rewrite `name`'s NPC strings from `npcs`, appending templates it lacks.
pub fn sync_to_client(
    set: &mut SchemaSet,
    system_dir: &Path,
    name: &str,
    npcs: &NpcData,
    opts: &Options,
    progress: &mut dyn FnMut(&str),
) -> Result<Report, String> {
    let Table {
        path,
        version,
        layout,
        enums,
        mut lines,
    } = read_table(set, system_dir, name, progress)?;

    progress("comparing");
    let defaults = modal_fields(&lines)?;
    let (wanted, conflicts) = by_display_id(npcs);

    let mut report = Report::new(name, wanted.len(), conflicts);
    let mut seen: HashSet<i32> = HashSet::new();

    for line in &mut lines {
        let mut fields: Vec<String> = line.split('\t').map(str::to_owned).collect();
        if !is_row(&fields) {
            continue;
        }
        report.total_rows += 1;
        let Ok(id) = fields[ID].parse::<i32>() else {
            continue;
        };
        seen.insert(id);
        let Some(t) = wanted.get(&id) else {
            report.orphans.push(Entry {
                id,
                name: field_text(&fields[NAME]).unwrap_or_default(),
                title: field_text(&fields[TITLE]).unwrap_or_default(),
            });
            continue;
        };

        let mut change = RowChange {
            id,
            fields: Vec::new(),
        };
        for (index, label, want, server_side) in [
            (NAME, "name", t.name.as_str(), t.server_side_name),
            (TITLE, "title", t.title.as_str(), t.server_side_title),
        ] {
            let have = field_text(&fields[index]);
            match decide(have.as_deref(), want) {
                Verdict::Same | Verdict::Unreadable => {}
                Verdict::KeepBlank => report.kept.push(Kept {
                    id,
                    field: label,
                    value: have.unwrap_or_default(),
                }),
                Verdict::Set(to) => {
                    change.fields.push(FieldChange {
                        field: label,
                        from: have.unwrap_or_default(),
                        to: to.clone(),
                    });
                    fields[index] = bracket(&to);
                    if server_side {
                        match label {
                            "name" => report.server_side_name += 1,
                            _ => report.server_side_title += 1,
                        }
                    }
                }
            }
        }
        if !change.fields.is_empty() {
            *line = fields.join("\t");
            report.changed.push(change);
        }
    }

    let mut additions: Vec<(i32, String)> = Vec::new();
    let mut missing: Vec<i32> = wanted
        .keys()
        .copied()
        .filter(|k| !seen.contains(k))
        .collect();
    missing.sort_unstable();
    for id in missing {
        let t = wanted[&id];
        if t.name.is_empty() && t.title.is_empty() {
            // Nothing to say, so nothing to add: a blank row would only make
            // the next run report a difference it cannot resolve.
            report.skipped_blank += 1;
            continue;
        }
        report.missing.push(Entry {
            id,
            name: t.name.clone(),
            title: t.title.clone(),
        });
        if opts.append {
            additions.push((id, new_row(id, t, &defaults)));
        }
    }

    if !opts.dry_run && (!report.changed.is_empty() || !additions.is_empty()) {
        let rebuilt = merge(lines, additions);
        progress("packing");
        let bytes = dat_pack::pack(&rebuilt, &layout)?;
        verify(&bytes, &layout, &rebuilt, &enums)?;
        progress("encrypting");
        let encrypted = client_dat::encrypt(&bytes, &version)?;
        progress("writing");
        std::fs::write(&path, &encrypted).map_err(|e| format!("{}: {e}", path.display()))?;
        report.written = true;
    }

    Ok(report)
}

/// Rewrites `name=` and `title=` in the server's data from the client's table. NPCs that
/// only the client has are reported and skipped.
pub fn sync_to_datapack(
    set: &mut SchemaSet,
    system_dir: &Path,
    name: &str,
    npcs: &NpcData,
    game_dir: &Path,
    opts: &Options,
    progress: &mut dyn FnMut(&str),
) -> Result<Report, String> {
    let table = read_table(set, system_dir, name, progress)?;

    progress("scanning datapack");
    // Derived, never taken as a flag of its own: the verification pass at the
    // end reloads `game_dir` through the server's own parser, and a directory
    // that could point somewhere else would make that pass prove nothing.
    let npcs_dir = game_dir.join(gameserver::data::npc_data::NPCS_DIR);
    let mut files = crate::npc_xml::load(&npcs_dir)?;
    // In which line of which file each id is. If an id appears twice, the last one counts,
    // as in the server, which reads the files in the same order.
    let mut sites: HashMap<i32, (usize, usize)> = HashMap::new();
    for (f, file) in files.iter().enumerate() {
        for (l, line) in file.lines.iter().enumerate() {
            if let Some(id) = crate::npc_xml::template_id(line) {
                sites.insert(id, (f, l));
            }
        }
    }

    progress("comparing");
    // Keyed the way the client keys it: the row that governs template X is the
    // one for X's display id, so that is the row X's strings come from.
    let (wanted, conflicts) = by_display_id(npcs);
    let mut report = Report::new(name, sites.len(), conflicts);

    let mut seen: HashSet<i32> = HashSet::new();
    for line in &table.lines {
        let Some((display_id, client_name, client_title)) = row_strings(line) else {
            continue;
        };
        report.total_rows += 1;
        // From the client's display id back to the template that wears it.
        let Some(t) = wanted.get(&display_id) else {
            // The client knows this NPC and the server's data does not.
            report.orphans.push(Entry {
                id: display_id,
                name: client_name,
                title: client_title,
            });
            continue;
        };
        let Some(&(f, l)) = sites.get(&t.id) else {
            // The NPC was loaded but is in none of the lines that we can change. This only
            // happens if the loader reads a file that is not searched here.
            continue;
        };
        seen.insert(t.id);

        let mut change = RowChange {
            id: t.id,
            fields: Vec::new(),
        };
        let mut edited = files[f].lines[l].clone();
        for (key, want, anchors) in [
            ("name", client_name.as_str(), &["type", "level", "id"][..]),
            ("title", client_title.as_str(), &["name", "type", "level"]),
        ] {
            // A missing attribute counts as empty. Many NPCs have no `title`.
            let have = crate::npc_xml::attribute(&edited, key).unwrap_or_default();
            match decide(Some(have.as_str()), want) {
                Verdict::Same | Verdict::Unreadable => {}
                Verdict::KeepBlank => report.kept.push(Kept {
                    id: t.id,
                    field: key,
                    value: have,
                }),
                Verdict::Set(to) => {
                    let Some(next) = crate::npc_xml::set_attribute(&edited, key, &to, anchors)
                    else {
                        continue;
                    };
                    change.fields.push(FieldChange {
                        field: key,
                        from: have,
                        to,
                    });
                    edited = next;
                }
            }
        }
        if change.fields.is_empty() {
            continue;
        }
        // Reads each change again before it is saved. If the result is not what was meant,
        // there is a bug and nothing is written.
        for edit in &change.fields {
            let back = crate::npc_xml::attribute(&edited, edit.field).unwrap_or_default();
            if back != edit.to {
                return Err(format!(
                    "{}: rewriting npc {} {} produced a line that reads back as {back:?}, \
                     not {:?} — nothing written",
                    files[f].name(),
                    change.id,
                    edit.field,
                    edit.to
                ));
            }
        }
        files[f].lines[l] = edited;
        files[f].dirty = true;
        report.changed.push(change);
    }

    // The client has no row for these templates, so they keep their names.
    let mut absent: Vec<&NpcTemplate> = wanted
        .values()
        .copied()
        .filter(|t| sites.contains_key(&t.id) && !seen.contains(&t.id))
        .collect();
    absent.sort_unstable_by_key(|t| t.id);
    report.missing.extend(absent.into_iter().map(|t| Entry {
        id: t.id,
        name: t.name.clone(),
        title: t.title.clone(),
    }));

    if !opts.dry_run && !report.changed.is_empty() {
        progress("writing");
        for file in files.iter().filter(|f| f.dirty) {
            file.save()?;
            report.files_written.push(file.name());
        }
        report.written = true;
        // The real parser, over the real files, having the last word: a line
        // that reads back attribute-wise could still have broken the document.
        progress("verifying");
        verify_datapack(game_dir, &report.changed)?;
    }

    Ok(report)
}

/// Loads the NPC files as the server does and checks every edit. A broken tag would make
/// the server drop a whole file.
fn verify_datapack(game_dir: &Path, changed: &[RowChange]) -> Result<(), String> {
    let reloaded = NpcData::load_from(&format!("{}/", game_dir.display()));
    if reloaded.is_empty() {
        return Err(format!(
            "the datapack at {} no longer loads — check `git diff` before running again",
            game_dir.display()
        ));
    }
    for change in changed {
        let Some(t) = reloaded.get(change.id) else {
            return Err(format!(
                "npc {} vanished from the datapack after the edit — check `git diff`",
                change.id
            ));
        };
        for f in &change.fields {
            let got = if f.field == "name" { &t.name } else { &t.title };
            if got != &f.to {
                return Err(format!(
                    "npc {} {} reloaded as {got:?}, not {:?} — check `git diff`",
                    change.id, f.field, f.to
                ));
            }
        }
    }
    Ok(())
}

/// Splice `additions` (sorted by id) into `lines`, each before the first row
/// with a higher id. The file ships sorted; keeping it that way means a diff of
/// two runs reads as the edit it was rather than as a reshuffle.
fn merge(lines: Vec<String>, additions: Vec<(i32, String)>) -> String {
    let mut pending = additions.into_iter().peekable();
    let mut out: Vec<String> = Vec::with_capacity(lines.len() + pending.len());
    for line in lines {
        if let Some(id) = row_id(&line) {
            while pending.peek().is_some_and(|&(new_id, _)| new_id < id) {
                out.push(pending.next().expect("peeked").1);
            }
        }
        out.push(line);
    }
    out.extend(pending.map(|(_, row)| row));
    out.join("\r\n")
}

/// What the sync should do with one field of one row.
#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    Same,
    Set(String),
    /// The server's data has no value but the client does, so keep the client's.
    KeepBlank,
    /// The field is not a bracketed string; leave it entirely alone.
    Unreadable,
}

fn decide(current: Option<&str>, want: &str) -> Verdict {
    match current {
        None => Verdict::Unreadable,
        Some(have) if have == want => Verdict::Same,
        Some(have) if want.is_empty() => {
            if have.is_empty() {
                Verdict::Same
            } else {
                Verdict::KeepBlank
            }
        }
        Some(_) => Verdict::Set(want.to_string()),
    }
}

/// Indexes the templates by `displayId`. Ids that two templates use with different names
/// are left out and returned.
fn by_display_id(npcs: &NpcData) -> (HashMap<i32, &NpcTemplate>, Vec<i32>) {
    let mut map: HashMap<i32, &NpcTemplate> = HashMap::new();
    let mut conflicts: BTreeSet<i32> = BTreeSet::new();
    for t in npcs.all() {
        if let Some(other) = map.insert(t.display_id, t)
            && (other.name != t.name || other.title != t.title)
        {
            conflicts.insert(t.display_id);
        }
    }
    for id in &conflicts {
        map.remove(id);
    }
    (map, conflicts.into_iter().collect())
}

fn is_row(fields: &[String]) -> bool {
    fields.first().map(String::as_str) == Some("npc_begin") && fields.len() >= MIN_FIELDS
}

fn row_id(line: &str) -> Option<i32> {
    let fields: Vec<&str> = line.split('\t').collect();
    (fields.first() == Some(&"npc_begin") && fields.len() >= MIN_FIELDS)
        .then(|| fields[ID].parse().ok())
        .flatten()
}

/// The text inside a `[...]` field, without its escapes and its mark (`w`, `n` or `z`).
/// `None` if there are no brackets. Comparing the text avoids rewriting a name just because
/// it is stored in another way.
fn field_text(field: &str) -> Option<String> {
    let body = match field.strip_prefix(['w', 'n', 'z']) {
        Some(rest) if rest.starts_with('[') => rest,
        _ => field,
    };
    let inner = body.strip_prefix('[')?.strip_suffix(']')?;
    Some(dat_text::unescape_string(inner))
}

/// A new row for an NPC that the client does not have. Columns we do not know get the most
/// common value in the file.
fn new_row(id: i32, t: &NpcTemplate, defaults: &[String]) -> String {
    let mut fields = defaults.to_vec();
    fields[ID] = id.to_string();
    fields[NAME] = bracket(&t.name);
    fields[TITLE] = bracket(&t.title);
    fields.join("\t")
}

/// [`dat_text::modal_fields`] for this table's rows.
fn modal_fields(lines: &[String]) -> Result<Vec<String>, String> {
    dat_text::modal_fields(lines, "npc_begin", MIN_FIELDS)
}

fn verify(
    bytes: &[u8],
    layout: &Layout,
    expect: &str,
    enums: &HashMap<String, HashMap<i64, String>>,
) -> Result<(), String> {
    let back = dat_text::read(bytes, layout, enums, false);
    if !back.exact() {
        return Err(format!(
            "packed table did not re-read cleanly ({}) — nothing written",
            back.summary()
        ));
    }
    if let Some(diff) = dat_pack::diff_text(&back.text, expect) {
        return Err(format!(
            "packed table did not re-read as itself: {diff} — nothing written"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: i32, name: &str, title: &str, colour: &str) -> String {
        format!("npc_begin\t{id}\t[{name}]\t[{title}]\t{colour}\tnpc_end")
    }

    #[test]
    fn defaults_come_from_what_the_file_mostly_does() {
        let lines = vec![
            row(1, "a", "", "9CE8A9FF"),
            row(2, "b", "", "9CE8A9FF"),
            row(3, "c", "", "3F8BFEFF"),
        ];
        let d = modal_fields(&lines).unwrap();
        assert_eq!(d[COLOUR], "9CE8A9FF", "modal colour, not the outlier");
        assert_eq!(d[0], "npc_begin");
        assert_eq!(d[MIN_FIELDS - 1], "npc_end");
    }

    #[test]
    fn a_file_with_no_rows_is_an_error() {
        assert!(modal_fields(&["nonsense".to_string()]).is_err());
    }

    /// The bug this guards: truncating a wider chronicle's row to six columns
    /// would silently drop whatever the extra column held.
    #[test]
    fn a_wider_table_keeps_its_extra_columns() {
        let wide = format!("{}\textra", row(1, "a", "", "9CE8A9FF"));
        let d = modal_fields(&[wide.clone(), wide]).unwrap();
        assert_eq!(d.len(), 7);
        assert_eq!(d[6], "extra");
    }

    #[test]
    fn a_field_reads_back_through_its_marker_and_escapes() {
        assert_eq!(field_text("[Dreco]").as_deref(), Some("Dreco"));
        assert_eq!(field_text("[]").as_deref(), Some(""));
        assert_eq!(
            field_text("w[Deadman\u{2019}s Lamp]").as_deref(),
            Some("Deadman\u{2019}s Lamp")
        );
        assert_eq!(field_text("[a\\]b]").as_deref(), Some("a]b"));
        assert_eq!(field_text("9CE8A9FF"), None, "a colour is not a string");
    }

    /// The bug this guards: comparing the rendered token instead of the text
    /// makes every wide-stored ASCII name look changed, and rewrites it narrow
    /// on a run that should have been a no-op.
    #[test]
    fn a_wide_marker_alone_is_not_a_difference() {
        assert_eq!(
            decide(field_text("w[Dreco]").as_deref(), "Dreco"),
            Verdict::Same
        );
    }

    /// A missing `name=` does not mean that the name is empty, so the client's name must
    /// stay.
    #[test]
    fn silence_in_the_datapack_never_blanks_the_client() {
        assert_eq!(decide(Some("Gremlin"), ""), Verdict::KeepBlank);
        assert_eq!(decide(Some(""), ""), Verdict::Same);
        assert_eq!(
            decide(Some("Gremlin"), "Goblin"),
            Verdict::Set("Goblin".into())
        );
    }

    #[test]
    fn an_unreadable_field_is_left_alone() {
        assert_eq!(decide(None, "Goblin"), Verdict::Unreadable);
    }

    #[test]
    fn wide_text_is_bracketed_the_way_it_will_read_back() {
        assert_eq!(bracket("plain"), "[plain]");
        assert_eq!(bracket("Deadman\u{2019}s"), "w[Deadman\u{2019}s]");
        assert_eq!(bracket("a]b"), "[a\\]b]");
    }

    /// A round trip through the two halves must be the identity, or a name
    /// that survives one run is mangled by the next.
    #[test]
    fn bracketing_and_reading_back_are_inverses() {
        for text in ["Dreco", "", "a]b", "Deadman\u{2019}s Lamp", "a\\b"] {
            assert_eq!(field_text(&bracket(text)).as_deref(), Some(text));
        }
    }

    #[test]
    fn an_appended_row_keeps_the_shape_of_a_real_one() {
        let defaults = modal_fields(&[row(1, "a", "", "9CE8A9FF")]).unwrap();
        let mut t = gameserver::data::npc_data::default_template(9000);
        t.name = "Dreco".into();
        t.title = "Earth Guardian".into();
        let built = new_row(9000, &t, &defaults);
        let fields: Vec<&str> = built.split('\t').collect();
        assert_eq!(fields.len(), MIN_FIELDS);
        assert_eq!(fields[ID], "9000");
        assert_eq!(fields[NAME], "[Dreco]");
        assert_eq!(fields[TITLE], "[Earth Guardian]");
        // The colour stays as it was in the file.
        assert_eq!(fields[COLOUR], "9CE8A9FF");
        assert_eq!(fields[MIN_FIELDS - 1], "npc_end");
    }

    /// The bug this guards: appending at the end leaves the table unsorted, so
    /// the next diff of the decrypted text reads as a reshuffle.
    #[test]
    fn additions_land_in_id_order() {
        let lines = vec![row(10, "a", "", "9CE8A9FF"), row(30, "c", "", "9CE8A9FF")];
        let merged = merge(
            lines,
            vec![
                (20, row(20, "b", "", "9CE8A9FF")),
                (40, row(40, "d", "", "9CE8A9FF")),
            ],
        );
        let ids: Vec<i32> = merged.lines().filter_map(row_id).collect();
        assert_eq!(ids, vec![10, 20, 30, 40]);
    }

    /// A line the reader emitted that is not a record must survive untouched,
    /// and must not be treated as an insertion point.
    #[test]
    fn non_record_lines_pass_through() {
        let lines = vec!["header".to_string(), row(10, "a", "", "9CE8A9FF")];
        let merged = merge(lines, vec![(5, row(5, "z", "", "9CE8A9FF"))]);
        let first: Vec<&str> = merged.lines().collect();
        assert_eq!(first[0], "header");
        assert_eq!(row_id(first[1]), Some(5));
    }
}
