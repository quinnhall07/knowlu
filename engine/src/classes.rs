//! A class note and the course map across terms (v0.4.6, spec
//! `docs/specs/2026-12-01-new-semester-core-design.md`): D2.2, D2.4 and D2.6 (a new class
//! note's fields and bytes), D3.1 to D3.3 (its slug), D5.1, D5.3 and D5.4 (adding this term's
//! classes and the effective course map) and D5.5 (the current classes `judge` offers). Built in
//! C2a, C2b and C21 of the plan `docs/plans/2026-12-02-v046-new-semester-core-plan.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use jiff::civil::Date;
use jiff::Timestamp;

use crate::commitments::{self, Codes};
use crate::journal::Journal;
use crate::term::{self, ClassNote};
use crate::write::{WriteContext, WriteOpts};
use crate::yamlemit::{safe_dump_block, Node};

/// The longest slug, `ingest::slugify`'s cap (D3.2).
const SLUG_MAX: usize = 60;

/// One class from the school's list or typed by the student (D5.1). `ends` is the school
/// system's raw timestamp, turned into a date by [`ends_date`]; `label` is the human code the
/// capture read, when the school's id is not one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewClass {
    pub code: String,
    pub name: String,
    pub label: Option<String>,
    pub ends: Option<String>,
}

/// Whether some class note has `slug` (D3.1): a file `courses/<slug>.md`, or a note whose
/// `slug:` is `slug`.
fn taken(vault: &Path, slug: &str) -> bool {
    vault.join("courses").join(format!("{slug}.md")).exists()
        || crate::term::classes(vault).iter().any(|c| c.slug == slug)
}

/// A new class's slug (D3.1 to D3.3 row 2). `base` is the code, else the name, and goes through
/// `ingest::slugify`. A free base is the slug; a taken one becomes `<base>-<term>`, then
/// `<base>-<term>-2`, `-3`, the first free one (the rule of `write::free_slot`, which is private).
/// The base is cut, and a trailing dash trimmed, so the whole slug fits 60 characters; the suffix
/// is never cut.
pub fn slug_for(vault: &Path, base: &str, term: &str) -> String {
    let base = crate::ingest::slugify(base);
    if !taken(vault, &base) {
        return base;
    }
    let with = |suffix: &str| {
        let room = SLUG_MAX.saturating_sub(suffix.chars().count());
        let cut: String = base.chars().take(room).collect();
        format!("{}{suffix}", cut.trim_end_matches('-'))
    };
    let mut slug = with(&format!("-{term}"));
    let mut n = 2;
    while taken(vault, &slug) {
        slug = with(&format!("-{term}-{n}"));
        n += 1;
    }
    slug
}

/// The slug of the current class a code or label already means (D3.3 row 1), compared in compact
/// form, never as raw text: a current class the text names (`commitments::course_key`, which
/// reads an exact slug as that class first), else the current class the code table maps the text
/// to. The second lookup is the code table's alone, so after a retake the ended class's slug typed
/// as a code (`qx-101`) still reaches the current retake.
pub fn current_with_code(vault: &Path, code_or_label: &str) -> Option<String> {
    let code = commitments::compact(code_or_label);
    if code.is_empty() {
        return None;
    }
    let (codes, _) = Codes::load(vault);
    let key = commitments::course_key(code_or_label, &codes);
    let table_key = codes.table.get(&code).map(|s| commitments::compact(s));
    let current: Vec<_> = crate::term::classes(vault).into_iter().filter(|c| c.is_current()).collect();
    let find = |key: &str| current.iter().find(|c| commitments::compact(&c.slug) == key).map(|c| c.slug.clone());
    find(&key).or_else(|| table_key.as_deref().and_then(find))
}

/// The school's end timestamp as a vault-local date, in the zone `cli::vault_zone` gives (D2.4),
/// as `grades::apply` reads a due. `None` when it is not a timestamp.
pub fn ends_date(vault: &Path, raw: &str) -> Option<Date> {
    let instant: Timestamp = raw.trim().parse().ok()?;
    Some(instant.to_zoned(crate::cli::vault_zone(vault)).date())
}

/// A new class note's exact text (D2.6): `title`, `name`, `slug`, `code`, `status: active`,
/// `term`, then `ends` only when known, through `yamlemit::safe_dump_block` (`term` as text,
/// `ends` as a date node, so neither is quoted), then the wizard's body.
pub fn note_text(title: &str, name: &str, slug: &str, code: &str, term: &str, ends: Option<Date>) -> String {
    let mut fields = vec![
        ("title", Node::text(title)),
        ("name", Node::text(name)),
        ("slug", Node::text(slug)),
        ("code", Node::text(code)),
        ("status", Node::text("active")),
        ("term", Node::text(term)),
    ];
    if let Some(ends) = ends {
        fields.push(("ends", Node::Date(ends)));
    }
    format!(
        "---\n{}---\n\n## Grade weights\n\nFill this in from your syllabus — Knowlu uses it to decide what matters.\n",
        safe_dump_block(&Node::map(fields))
    )
}

/// D5.3's effective course map: `config/ingest.yaml`'s `course_map` lines with an ended class's
/// line given to the current class that claims its key, then each current class's own fragments
/// (steps 1 to 3), and the end bound of each ended class a line still names (step 4).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EffectiveMap {
    lines: Vec<(String, String)>,
    bounds: BTreeMap<String, Date>,
}

impl EffectiveMap {
    /// Every line, fragment to slug, in match order (steps 1 to 3).
    pub fn lines(&self) -> &[(String, String)] {
        &self.lines
    }

    /// Step 4, for one item: the lines without those naming an ended class whose end bound is
    /// before `due`. An item with no due keeps every line.
    pub fn lines_for(&self, due: Option<Date>) -> Vec<(String, String)> {
        self.lines
            .iter()
            .filter(|(_, slug)| !matches!((due, self.bounds.get(slug)), (Some(due), Some(bound)) if due > *bound))
            .cloned()
            .collect()
    }
}

/// `config/ingest.yaml`'s `course_map` lines, in file order, read as `ingest` reads them.
fn raw_lines(vault: &Path) -> Vec<(String, String)> {
    crate::pystr::read_text(&vault.join("config").join("ingest.yaml"))
        .ok()
        .and_then(|t| serde_yaml_ng::from_str::<serde_yaml_ng::Value>(&t).ok())
        .and_then(|v| v.get("course_map").and_then(|m| m.as_mapping()).cloned())
        .map(|m| m.iter().filter_map(|(k, v)| Some((k.as_str()?.to_string(), v.as_str()?.to_string()))).collect())
        .unwrap_or_default()
}

/// A class's own fragments (D5.3 step 3): its `code:`, then its title when the title is itself a
/// course code (the engine's twin of `course_code_in_name`).
fn fragments(code: Option<&str>, title: &str) -> Vec<String> {
    let mut out: Vec<String> = code.map(str::trim).filter(|c| !c.is_empty()).map(str::to_string).into_iter().collect();
    let title = title.trim();
    let is_code = commitments::d4_fallback(title).is_some_and(|c| commitments::compact(&c) == commitments::compact(title));
    if is_code && !out.iter().any(|f| f == title) {
        out.push(title.to_string());
    }
    out
}

/// D5.3: the effective course map, worked out when read. Reads `courses/`, the confirmed
/// commitments and the journal (for an ended class's end bound); writes nothing.
pub fn course_map(vault: &Path) -> EffectiveMap {
    let all = term::classes(vault);
    let current: Vec<&ClassNote> = all.iter().filter(|c| c.is_current()).collect();
    let ended = |slug: &str| -> Option<&ClassNote> {
        if current.iter().any(|c| c.slug == slug) {
            return None;
        }
        all.iter().find(|c| c.slug == slug && c.is_ended())
    };
    let exempt: BTreeSet<String> = all.iter().filter_map(|c| c.code.as_deref()).map(commitments::compact).collect();
    let mut lines: Vec<(String, String)> = Vec::new();
    for (key, slug) in raw_lines(vault) {
        let claimed = commitments::to_code_exempt(&key, &exempt);
        let claimants: Vec<&&ClassNote> = match (&claimed, ended(&slug)) {
            (Some(code), Some(_)) => current.iter().filter(|c| c.claims.contains(code)).collect(),
            _ => Vec::new(),
        };
        match claimants.as_slice() {
            [only] => lines.push((key, only.slug.clone())),
            _ => lines.push((key, slug)),
        }
    }
    for class in &current {
        for fragment in fragments(class.code.as_deref(), &class.title) {
            if !lines.iter().any(|(k, _)| *k == fragment) {
                lines.push((fragment, class.slug.clone()));
            }
        }
    }
    let set = commitments::load(vault);
    let (codes, _) = Codes::load(vault);
    let mut journal = Journal::new(vault);
    let mut bounds = BTreeMap::new();
    for (_, slug) in &lines {
        if bounds.contains_key(slug) {
            continue;
        }
        if let Some(class) = ended(slug) {
            if let Some(bound) = term::end_bound(vault, class, &all, &set, &codes, &mut journal) {
                bounds.insert(slug.clone(), bound);
            }
        }
    }
    EffectiveMap { lines, bounds }
}

/// D5.5: the slugs of the current classes, the only ones `judge` offers.
pub fn current_slugs(vault: &Path) -> BTreeSet<String> {
    term::classes(vault).into_iter().filter(|c| c.is_current()).map(|c| c.slug).collect()
}

/// D5.1 step 2: the ids of the current classes whose code the school's list still carries, each
/// side compared in compact form (a class's `code:` and the codes it claims; an entry's code and
/// label).
pub fn still_listed(vault: &Path, captured: &[NewClass]) -> BTreeSet<String> {
    let listed: BTreeSet<String> = captured
        .iter()
        .flat_map(|n| std::iter::once(n.code.as_str()).chain(n.label.as_deref()))
        .map(commitments::compact)
        .filter(|c| !c.is_empty())
        .collect();
    term::classes(vault)
        .into_iter()
        .filter(|c| c.is_current() && !c.id.is_empty())
        .filter(|c| {
            c.code.as_deref().map(commitments::compact).is_some_and(|code| listed.contains(&code))
                || c.claims.iter().any(|code| listed.contains(code))
        })
        .map(|c| c.id)
        .collect()
}

/// What [`add`] did: the slugs it made a note for, the slug of the current class each other entry
/// already means (D3.3 rows 1 and 3), the ids of the tasks D5.4 attached, and warnings.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Added {
    pub created: Vec<String>,
    pub already_current: Vec<String>,
    pub attached: Vec<String>,
    pub warnings: Vec<String>,
}

/// An entry's human code: its label, else its code when that reads as a course code.
fn human_code(class: &NewClass) -> Option<&str> {
    let label = class.label.as_deref().map(str::trim).filter(|l| !l.is_empty());
    label.or_else(|| {
        let code = class.code.trim();
        commitments::to_code_exempt(code, &BTreeSet::new()).is_some().then_some(code)
    })
}

/// The current class an entry already means (D3.3 row 1): through its label or code, or a current
/// class whose `code:` is the same LMS id.
fn already_there(vault: &Path, class: &NewClass) -> Option<String> {
    let texts = class.label.iter().map(String::as_str).chain(std::iter::once(class.code.as_str()));
    texts.filter_map(|t| current_with_code(vault, t)).next().or_else(|| {
        let id = commitments::compact(&class.code);
        (!id.is_empty())
            .then(|| term::classes(vault))?
            .into_iter()
            .find(|c| c.is_current() && c.code.as_deref().map(commitments::compact).as_deref() == Some(id.as_str()))
            .map(|c| c.slug)
    })
}

/// D5.1 step 4: add this term's classes. In order: refuse an empty `new`; end the meetings of the
/// `ended` class ids as [`term::ACTOR`] (D4.6), before any note exists; make each new class's note
/// as the student with `write::create` (D3, D2.2), the batch first deduplicated by base slug (D3.3
/// row 3, first wins, as setup does); then attach the tasks that arrived before their class, as
/// [`term::ACTOR`] (D5.4). `student_ctx` is the console's context; the agent writes keep its `via`.
/// When a note cannot be made, the notes made before it are attached before the error is returned.
pub fn add(
    vault: &Path,
    ended: &[String],
    new: &[NewClass],
    today: Date,
    student_ctx: &WriteContext,
    journal: &mut Journal,
) -> Result<Added, String> {
    add_with(vault, ended, new, today, student_ctx, journal, crate::write::create)
}

/// What makes a note for [`add_with`]: `write::create`'s own signature.
type Create = fn(
    &Path,
    &str,
    &str,
    &WriteContext,
    &mut Journal,
    Option<&serde_json::Value>,
) -> Result<std::path::PathBuf, crate::write::WriteError>;

/// [`add`], with the function that makes each note: `write::create`, or in a test one that fails
/// part-way through a batch, as a disk error would.
fn add_with(
    vault: &Path,
    ended: &[String],
    new: &[NewClass],
    today: Date,
    student_ctx: &WriteContext,
    journal: &mut Journal,
    create: Create,
) -> Result<Added, String> {
    if new.is_empty() {
        return Err("no classes to add".to_string());
    }
    let mut out = Added::default();
    let term_ctx = student_ctx.with_actor(term::ACTOR);
    let (codes, _) = Codes::load(vault);
    out.warnings.extend(term::end_meetings(vault, &commitments::load(vault), &codes, today, Some(ended), &term_ctx, journal));

    let set = commitments::load(vault);
    let mut by_base: BTreeMap<String, String> = BTreeMap::new();
    let mut made: Vec<(String, Vec<String>)> = Vec::new();
    for class in new {
        let human = human_code(class);
        let name = class.name.trim();
        let base = human.or(Some(name).filter(|n| !n.is_empty())).unwrap_or(class.code.trim());
        let base = crate::ingest::slugify(base);
        if let Some(slug) = by_base.get(&base) {
            out.already_current.push(slug.clone());
            continue;
        }
        if let Some(slug) = already_there(vault, class) {
            by_base.insert(base, slug.clone());
            out.already_current.push(slug);
            continue;
        }
        let ends = class.ends.as_deref().and_then(|raw| ends_date(vault, raw));
        let label = term::label_for_new(vault, &set, &codes, today, ends);
        let slug = slug_for(vault, &base, &label);
        let title = human.or(Some(name).filter(|n| !n.is_empty())).unwrap_or(class.code.trim());
        let name = if name.is_empty() { title } else { name };
        let text = note_text(title, name, &slug, class.code.trim(), &label, ends);
        if let Err(e) = create(vault, &format!("courses/{slug}.md"), &text, student_ctx, journal, None) {
            // The notes already made get D5.4's attachment now: a retry reads them as already
            // current, so it would never attach them.
            attach(vault, &made, &term_ctx, journal, &mut out);
            return Err(format!("courses/{slug}.md: not made ({e})"));
        }
        made.push((slug.clone(), fragments(Some(&class.code), title)));
        by_base.insert(base, slug.clone());
        out.created.push(slug);
    }
    attach(vault, &made, &term_ctx, journal, &mut out);
    Ok(out)
}

/// D5.4: give each active task the class just added that its uid or title matches, when the
/// student never set its course and its course is empty or names an ended class it is due after
/// the end bound of. One `course:` line per task, as `ctx` (the term agent).
fn attach(vault: &Path, made: &[(String, Vec<String>)], ctx: &WriteContext, journal: &mut Journal, out: &mut Added) {
    let lines: Vec<(String, String)> =
        made.iter().flat_map(|(slug, frags)| frags.iter().map(move |f| (f.clone(), slug.clone()))).collect();
    if lines.is_empty() {
        return;
    }
    let all = term::classes(vault);
    let set = commitments::load(vault);
    let (codes, _) = Codes::load(vault);
    for (task, meta) in crate::models::load_task_notes(&vault.join("tasks"), None) {
        let Some(id) = commitments::field_text(&meta, "id").filter(|id| !id.is_empty()) else { continue };
        let eligible = match task.course.as_deref().map(str::trim).filter(|c| !c.is_empty()) {
            None => true,
            Some(course) => {
                let ended = all.iter().find(|c| c.slug == course && c.is_ended());
                let bound = ended.and_then(|c| term::end_bound(vault, c, &all, &set, &codes, journal));
                matches!((task.due.map(|d| d.date()), bound), (Some(due), Some(bound)) if due > bound)
            }
        };
        if !eligible || journal.human_set(&id, "course").is_some() {
            continue;
        }
        let uid = commitments::field_text(&meta, "source_uid").unwrap_or_default();
        let Some(slug) = crate::ingest::match_course_fields(&uid, &task.title, &lines) else { continue };
        let literal = [("course".to_string(), crate::write::to_literal(&serde_yaml_ng::Value::String(slug)))];
        let rel = format!("tasks/{}.md", task.slug);
        match crate::write::write_literals(vault, &rel, &literal, ctx, journal, &WriteOpts::default()) {
            Ok(done) if !done.records.is_empty() => out.attached.push(id),
            Ok(_) => {}
            Err(e) => out.warnings.push(format!("{rel}: course not written ({e})")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;
    use std::path::{Path, PathBuf};

    struct Scratch(PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    impl std::ops::Deref for Scratch {
        type Target = Path;
        fn deref(&self) -> &Path {
            &self.0
        }
    }

    /// A made-up vault in the Chicago zone, whose human is `journal::HUMAN_ACTOR`, with the folders
    /// `add` reads.
    fn vault(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("knowlu-classes-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for folder in ["courses", "config", "commitments", "tasks"] {
            std::fs::create_dir_all(dir.join(folder)).unwrap();
        }
        std::fs::write(dir.join("config").join("ingest.yaml"), "timezone: America/Chicago\n").unwrap();
        crate::journal::create_actor_file(&dir, crate::journal::HUMAN_ACTOR).unwrap();
        Scratch(dir)
    }

    fn course(v: &Path, file: &str, front: &str) {
        let text = format!("---\n{front}---\n\nInvented for a test.\n");
        std::fs::write(v.join("courses").join(file), text).unwrap();
    }

    // Test group 3: the slug (D3.1 to D3.3).

    #[test]
    fn a_free_base_is_the_slug() {
        let v = vault("free");
        course(&v, "zz-200.md", "title: ZZ 200\nstatus: active\n");
        assert_eq!(slug_for(&v, "QX 101", "2027-01"), "qx-101");
    }

    #[test]
    fn a_taken_base_takes_the_term_suffix() {
        let v = vault("taken");
        course(&v, "qx-101.md", "title: QX 101\nstatus: archived\n");
        assert_eq!(slug_for(&v, "qx-101", "2027-01"), "qx-101-2027-01");
    }

    #[test]
    fn a_base_held_only_by_a_slug_field_is_taken() {
        let v = vault("slug-field");
        course(&v, "something-else.md", "title: QX 101\nslug: qx-101\nstatus: archived\n");
        assert_eq!(slug_for(&v, "QX 101", "2027-01"), "qx-101-2027-01");
    }

    #[test]
    fn both_taken_gives_the_first_free_number() {
        let v = vault("both");
        course(&v, "qx-101.md", "title: QX 101\nstatus: archived\n");
        course(&v, "qx-101-2027-01.md", "title: QX 101\nstatus: archived\n");
        assert_eq!(slug_for(&v, "qx-101", "2027-01"), "qx-101-2027-01-2");
        course(&v, "qx-101-2027-01-2.md", "title: QX 101\nstatus: archived\n");
        assert_eq!(slug_for(&v, "qx-101", "2027-01"), "qx-101-2027-01-3");
    }

    #[test]
    fn a_sixty_character_base_keeps_its_whole_suffix() {
        let v = vault("long");
        // 59 characters, with a dash where the cut falls, so the trailing dash is trimmed too.
        let base = format!("{}-{}", "a".repeat(51), "b".repeat(7));
        assert_eq!(base.len(), 59);
        course(&v, &format!("{base}.md"), "title: Invented long class\nstatus: archived\n");
        let slug = slug_for(&v, &base, "2027-01");
        assert_eq!(slug, format!("{}-2027-01", "a".repeat(51)));
        assert!(slug.len() <= 60);

        let full = "c".repeat(60);
        course(&v, &format!("{full}.md"), "title: Invented full class\nstatus: archived\n");
        let slug = slug_for(&v, &full, "2027-01");
        assert_eq!(slug, format!("{}-2027-01", "c".repeat(52)));
        assert_eq!(slug.len(), 60);

        course(&v, &format!("{slug}.md"), "title: Invented full class\nstatus: archived\n");
        let next = slug_for(&v, &full, "2027-01");
        assert_eq!(next, format!("{}-2027-01-2", "c".repeat(50)));
        assert_eq!(next.len(), 60);
    }

    #[test]
    fn a_current_class_with_the_same_code_is_already_there() {
        let v = vault("current");
        // A wizard note: the human code in `title:`, the LMS's own id in `code:`.
        course(&v, "qx-101.md", "title: QX 101\nname: Invented Studies\nslug: qx-101\ncode: _55501_1\nstatus: active\n");
        course(&v, "zz-200.md", "title: ZZ 200\nstatus: archived\n");
        assert_eq!(current_with_code(&v, "QX 101").as_deref(), Some("qx-101"));
        assert_eq!(current_with_code(&v, "qx101").as_deref(), Some("qx-101"));
        // An ended class is not "already there", and an unknown code matches nothing.
        assert_eq!(current_with_code(&v, "ZZ 200"), None);
        assert_eq!(current_with_code(&v, "WY 300"), None);
        assert_eq!(current_with_code(&v, "  "), None);
    }

    #[test]
    fn after_a_retake_an_ended_slug_typed_as_a_code_means_the_current_class() {
        let v = vault("retake");
        course(&v, "qx-101.md", "title: QX 101\nslug: qx-101\ncode: \"QX 101\"\nstatus: archived\n");
        course(&v, "qx-101-2027-01.md", "title: QX 101\nslug: qx-101-2027-01\ncode: \"QX 101\"\nstatus: active\n");
        assert_eq!(current_with_code(&v, "qx-101").as_deref(), Some("qx-101-2027-01"));
        assert_eq!(current_with_code(&v, "QX 101").as_deref(), Some("qx-101-2027-01"));
        // The current class's own slug still means it.
        assert_eq!(current_with_code(&v, "qx-101-2027-01").as_deref(), Some("qx-101-2027-01"));
    }

    // Test group 4, the `note_text` half (D2.4, D2.6).

    const BODY: &str = "## Grade weights\n\nFill this in from your syllabus — Knowlu uses it to decide what matters.\n";

    #[test]
    fn note_text_pins_the_bytes_and_the_field_order() {
        let text = note_text("QX 101", "Invented Studies", "qx-101-2027-01", "_55501_1", "2027-01", Some(date(2027, 5, 14)));
        let want = format!(
            "---\ntitle: QX 101\nname: Invented Studies\nslug: qx-101-2027-01\ncode: _55501_1\nstatus: active\nterm: 2027-01\nends: 2027-05-14\n---\n\n{BODY}"
        );
        assert_eq!(text, want);
    }

    #[test]
    fn note_text_with_no_end_date_has_no_ends_line() {
        let text = note_text("QX 101", "Invented Studies", "qx-101", "QX 101", "2027-01", None);
        let want = format!(
            "---\ntitle: QX 101\nname: Invented Studies\nslug: qx-101\ncode: QX 101\nstatus: active\nterm: 2027-01\n---\n\n{BODY}"
        );
        assert_eq!(text, want);
    }

    #[test]
    fn ends_date_is_the_vault_local_day_of_the_schools_timestamp() {
        let v = vault("ends");
        // 04:59 UTC on the 15th is 23:59 on the 14th in Chicago.
        assert_eq!(ends_date(&v, "2027-05-15T04:59:00.000Z"), Some(date(2027, 5, 14)));
        assert_eq!(ends_date(&v, "2027-05-15T05:00:00Z"), Some(date(2027, 5, 15)));
        assert_eq!(ends_date(&v, "not a time"), None);
    }

    #[test]
    fn new_class_holds_the_schools_raw_end() {
        let c = NewClass {
            code: "QX 101".into(),
            name: "Invented Studies".into(),
            label: None,
            ends: Some("2027-05-15T04:59:00.000Z".into()),
        };
        assert_eq!(c.clone(), c);
    }

    // ---- C2b: the effective course map, and `add` ----

    fn today() -> Date {
        date(2027, 1, 12)
    }

    fn student() -> WriteContext {
        WriteContext::new(crate::journal::HUMAN_ACTOR, "dashboard")
    }

    fn typed(code: &str) -> NewClass {
        NewClass { code: code.into(), name: "Invented Studies".into(), label: None, ends: None }
    }

    fn config(v: &Path, course_map: &str) {
        std::fs::write(
            v.join("config").join("ingest.yaml"),
            format!("timezone: America/Chicago\ncourse_map:\n{course_map}"),
        )
        .unwrap();
    }

    fn meeting(v: &Path, file: &str, title: &str) {
        let text = format!(
            "---\ntype: commitment\nkind: class\ntitle: \"{title}\"\nmeets: [{{days: [mon], start: \"09:00\", end: \"09:50\"}}]\nsource_uid: \"test:{file}\"\nstatus: confirmed\n---\n\nInvented.\n"
        );
        std::fs::write(v.join("commitments").join(format!("{file}.md")), text).unwrap();
    }

    fn task(v: &Path, file: &str, id: &str, title: &str, course: &str, due: &str) {
        let text = format!(
            "---\nid: {id}\ntitle: \"{title}\"\nstatus: active\ncourse: {course}\ndue: {due}\neffort_hours: 1.0\nsource_uid: \"test:{id}\"\n---\n"
        );
        std::fs::write(v.join("tasks").join(format!("{file}.md")), text).unwrap();
    }

    fn read(v: &Path, rel: &str) -> String {
        crate::pystr::read_text(&v.join(rel)).unwrap()
    }

    fn pairs(lines: &[(&str, &str)]) -> Vec<(String, String)> {
        lines.iter().map(|(k, s)| (k.to_string(), s.to_string())).collect()
    }

    fn records(journal: &mut Journal) -> Vec<crate::ledger::Record> {
        journal.read(None, None)
    }

    fn text_of<'a>(r: &'a crate::ledger::Record, key: &str) -> &'a str {
        r.get(key).and_then(|v| v.as_str()).unwrap_or_default()
    }

    #[test]
    fn add_refuses_an_empty_list() {
        let v = vault("add-empty");
        let mut journal = Journal::new(v.to_path_buf());
        assert!(add(&v, &[], &[], today(), &student(), &mut journal).is_err());
        assert!(records(&mut journal).is_empty());
    }

    #[test]
    fn a_lecture_and_its_lab_with_one_label_give_one_note() {
        // D3.3 row 3: two school entries, two LMS ids, one label: one note, the first.
        let v = vault("add-lab");
        let mut journal = Journal::new(v.to_path_buf());
        let lecture = NewClass { code: "_55501_1".into(), name: "Invented Studies".into(), label: Some("QX 101".into()), ends: None };
        let lab = NewClass { code: "_55502_1".into(), name: "Invented Studies Lab".into(), label: Some("QX 101".into()), ends: None };
        let added = add(&v, &[], &[lecture, lab], today(), &student(), &mut journal).unwrap();
        assert_eq!(added.created, ["qx-101"]);
        assert_eq!(added.already_current, ["qx-101"], "the lab is reported, not made");
        let names: Vec<String> = std::fs::read_dir(v.join("courses"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["qx-101.md"]);
        assert!(read(&v, "courses/qx-101.md").contains("code: _55501_1\n"), "the first wins");

        // With no label, two opaque ids and one name share a base slug too: still one note.
        let w = vault("add-lab-unlabelled");
        let mut journal = Journal::new(w.to_path_buf());
        let first = NewClass { code: "_55501_1".into(), name: "Invented Studies".into(), label: None, ends: None };
        let second = NewClass { code: "_55502_1".into(), name: "Invented Studies".into(), label: None, ends: None };
        let added = add(&w, &[], &[first, second], today(), &student(), &mut journal).unwrap();
        assert_eq!(added.created, ["invented-studies"], "{added:?}");
        assert_eq!(added.already_current, ["invented-studies"]);
    }

    #[test]
    fn add_makes_each_note_with_one_create_record_as_the_student() {
        // Test group 4, the bytes half.
        let v = vault("add-bytes");
        let mut journal = Journal::new(v.to_path_buf());
        let class = NewClass {
            code: "_55501_1".into(),
            name: "Invented Studies".into(),
            label: Some("QX 101".into()),
            ends: Some("2027-05-15T04:59:00.000Z".into()),
        };
        let added = add(&v, &[], &[class], today(), &student(), &mut journal).unwrap();
        assert_eq!(added.created, ["qx-101"]);
        let all = records(&mut journal);
        assert_eq!(all.len(), 1, "{all:?}");
        // `write::create` gives the note its `id:`, last in the frontmatter, as it does the wizard's.
        let id = text_of(&all[0], "id");
        assert!(crate::ids::is_id(id) && id.starts_with("course_"), "{id}");
        let want = note_text("QX 101", "Invented Studies", "qx-101", "_55501_1", "2027-01", Some(date(2027, 5, 14)))
            .replacen("ends: 2027-05-14\n---\n", &format!("ends: 2027-05-14\nid: {id}\n---\n"), 1);
        assert_eq!(read(&v, "courses/qx-101.md"), want);
        assert_eq!(
            (text_of(&all[0], "op"), text_of(&all[0], "actor"), text_of(&all[0], "via"), text_of(&all[0], "path")),
            ("create", crate::journal::HUMAN_ACTOR, "dashboard", "courses/qx-101.md")
        );
    }

    #[test]
    fn a_note_that_cannot_be_made_still_leaves_the_earlier_notes_their_tasks() {
        // A retry reads the notes already made as current classes and never attaches them, so the
        // failed `add` must (D5.4).
        let v = vault("add-fails");
        task(&v, "a-first", "task_00000000a1", "QX 101 Homework 1", "", "2027-01-20");
        task(&v, "b-second", "task_00000000b2", "ZZ 200 Essay", "", "2027-01-20");
        let mut journal = Journal::new(v.to_path_buf());
        let new = [typed("QX 101"), typed("ZZ 200"), typed("WY 300")];
        let failed = add_with(&v, &[], &new, today(), &student(), &mut journal, |vault, rel, text, ctx, journal, evidence| {
            if rel == "courses/zz-200.md" {
                return Err(crate::write::WriteError::Io("invented disk error".to_string()));
            }
            crate::write::create(vault, rel, text, ctx, journal, evidence)
        });
        assert_eq!(failed, Err("courses/zz-200.md: not made (invented disk error)".to_string()));
        assert!(v.join("courses").join("qx-101.md").exists());
        assert!(!v.join("courses").join("zz-200.md").exists() && !v.join("courses").join("wy-300.md").exists());
        assert!(read(&v, "tasks/a-first.md").contains("\ncourse: \"qx-101\"\n"), "the note that was made has its task");
        assert!(read(&v, "tasks/b-second.md").contains("\ncourse: \n"));
        let all = records(&mut journal);
        let ops: Vec<(&str, &str, &str)> = all.iter().map(|r| (text_of(r, "op"), text_of(r, "path"), text_of(r, "actor"))).collect();
        assert_eq!(
            ops,
            [
                ("create", "courses/qx-101.md", crate::journal::HUMAN_ACTOR),
                ("set", "tasks/a-first.md", crate::term::ACTOR),
            ]
        );
    }

    #[test]
    fn a_current_class_with_the_same_code_gets_no_note() {
        let v = vault("add-current");
        course(&v, "qx-101.md", "title: QX 101\nname: Invented Studies\nslug: qx-101\ncode: _55501_1\nstatus: active\n");
        let mut journal = Journal::new(v.to_path_buf());
        let added = add(&v, &[], &[typed("QX 101")], today(), &student(), &mut journal).unwrap();
        assert!(added.created.is_empty(), "{added:?}");
        assert_eq!(added.already_current, ["qx-101"]);
        assert!(records(&mut journal).is_empty());
    }

    #[test]
    fn a_hand_made_note_made_before_v046_gives_the_raw_map() {
        // Test group 9's hand-made case, and group 4's last: a note with no `term:` reads as it did.
        let v = vault("map-hand");
        config(&v, "  QX 101: qx-101\n  ZZ-200: zz-200\n");
        course(&v, "qx-101.md", "title: QX 101\nstatus: active\n");
        course(&v, "zz-200.md", "title: \"ZZ 200 - Invented Seminar\"\n");
        let map = course_map(&v);
        assert_eq!(map.lines(), pairs(&[("QX 101", "qx-101"), ("ZZ-200", "zz-200")]).as_slice());
        assert_eq!(map.lines_for(Some(date(2027, 6, 1))), map.lines().to_vec());
        assert_eq!(current_slugs(&v), ["qx-101".to_string(), "zz-200".to_string()].into_iter().collect());
    }

    #[test]
    fn an_ended_classs_line_gives_way_to_the_current_class_that_claims_its_key() {
        // D5.3 steps 1 to 3, D3.5 (c).
        let v = vault("map-retake");
        config(&v, "  QX 101: qx-101\n  _55501_1: qx-101\n  WY 300: wy-300\n");
        course(&v, "qx-101.md", "title: QX 101\nslug: qx-101\ncode: _55501_1\nstatus: archived\nends: 2026-12-15\n");
        course(&v, "qx-101-2027-01.md", "title: QX 101\nslug: qx-101-2027-01\ncode: _66601_1\nstatus: active\nterm: 2027-01\n");
        course(&v, "zz-200.md", "title: ZZ 200\nslug: zz-200\ncode: ZZ 200\nstatus: active\n");
        let map = course_map(&v);
        assert_eq!(
            map.lines(),
            pairs(&[
                ("QX 101", "qx-101-2027-01"),
                ("_55501_1", "qx-101"),
                ("WY 300", "wy-300"),
                ("_66601_1", "qx-101-2027-01"),
                ("ZZ 200", "zz-200"),
            ])
            .as_slice()
        );
        assert_eq!(current_slugs(&v), ["qx-101-2027-01".to_string(), "zz-200".to_string()].into_iter().collect());
    }

    #[test]
    fn a_line_naming_an_ended_class_never_takes_an_item_due_after_its_end_bound() {
        // D5.3 step 4: only ended classes' lines, and only after their bound.
        let v = vault("map-bound");
        config(&v, "  QX 101: qx-101\n  ZZ 200: zz-200\n");
        course(&v, "qx-101.md", "title: QX 101\nslug: qx-101\nstatus: archived\nends: 2026-12-15\n");
        course(&v, "zz-200.md", "title: ZZ 200\nslug: zz-200\nstatus: active\nends: 2026-12-15\n");
        let map = course_map(&v);
        let both = pairs(&[("QX 101", "qx-101"), ("ZZ 200", "zz-200")]);
        assert_eq!(map.lines(), both.as_slice());
        assert_eq!(map.lines_for(None), both);
        assert_eq!(map.lines_for(Some(date(2026, 12, 15))), both);
        assert_eq!(map.lines_for(Some(date(2026, 12, 16))), pairs(&[("ZZ 200", "zz-200")]));
    }

    #[test]
    fn a_class_that_is_neither_current_nor_archived_keeps_its_line_and_its_tasks() {
        // Spec §2: an ended class is one whose status is `archived`. D5.3's step 2 and step 4 and
        // D5.4 read no other word, so a `dropped` class's line and tasks stay as they were.
        let v = vault("map-dropped");
        config(&v, "  QX 101: qx-101\n");
        course(&v, "qx-101.md", "id: course_00000000a1\ntitle: QX 101\nslug: qx-101\ncode: QX 101\nstatus: dropped\nends: 2026-12-15\n");
        task(&v, "a-next-term", "task_00000000a1", "QX 101 Reading", "qx-101", "2027-01-20");
        let mut journal = Journal::new(v.to_path_buf());
        let added = add(&v, &[], &[typed("QX 101")], today(), &student(), &mut journal).unwrap();
        assert_eq!(added.created, ["qx-101-2027-01"], "{added:?}");
        assert!(added.attached.is_empty(), "{added:?}");
        assert!(read(&v, "tasks/a-next-term.md").contains("\ncourse: qx-101\n"));
        let map = course_map(&v);
        assert_eq!(map.lines(), pairs(&[("QX 101", "qx-101")]).as_slice());
        assert_eq!(map.lines_for(Some(date(2027, 6, 1))), map.lines().to_vec(), "no end bound: it is not an ended class");
    }

    #[test]
    fn still_listed_names_the_current_classes_the_school_still_carries() {
        let v = vault("still");
        course(&v, "qx-101.md", "id: course_00000000a1\ntitle: QX 101\nslug: qx-101\ncode: _55501_1\nstatus: active\n");
        course(&v, "zz-200.md", "id: course_00000000b2\ntitle: ZZ 200\nslug: zz-200\ncode: ZZ 200\nstatus: active\n");
        course(&v, "wy-300.md", "id: course_00000000c3\ntitle: WY 300\nslug: wy-300\nstatus: archived\n");
        let captured = [
            NewClass { code: "_77701_1".into(), name: "Invented Studies".into(), label: Some("qx-101".into()), ends: None },
            NewClass { code: "_88801_1".into(), name: "Invented".into(), label: Some("WY 300".into()), ends: None },
        ];
        assert_eq!(still_listed(&v, &captured), ["course_00000000a1".to_string()].into_iter().collect());
        let by_id = [NewClass { code: "_55501_1".into(), name: "x".into(), label: None, ends: None }];
        assert_eq!(still_listed(&v, &by_id), ["course_00000000a1".to_string()].into_iter().collect());
    }

    #[test]
    fn end_and_retake_in_one_add_ends_the_old_meeting_before_the_retake_exists() {
        // Test group 6's last case (D5.1 step 4, re-review N2).
        let v = vault("add-retake");
        course(&v, "qx-101.md", "id: course_00000000a1\ntitle: QX 101\nslug: qx-101\ncode: QX 101\nstatus: archived\n");
        meeting(&v, "qx-lecture", "QX 101 Lecture");
        let mut journal = Journal::new(v.to_path_buf());
        let added = add(&v, &["course_00000000a1".to_string()], &[typed("QX 101")], today(), &student(), &mut journal).unwrap();
        assert_eq!(added.created, ["qx-101-2027-01"], "{added:?}");
        assert!(read(&v, "commitments/qx-lecture.md").contains("\nuntil: 2027-01-11\n"));
        let all = records(&mut journal);
        let ops: Vec<(&str, &str, &str)> = all.iter().map(|r| (text_of(r, "op"), text_of(r, "path"), text_of(r, "actor"))).collect();
        assert_eq!(
            ops,
            [
                ("set", "commitments/qx-lecture.md", crate::term::ACTOR),
                ("create", "courses/qx-101-2027-01.md", crate::journal::HUMAN_ACTOR),
            ]
        );
        // Ended, the meeting covers neither class.
        let set = commitments::load(&v);
        let (codes, _) = Codes::load(&v);
        let classes = crate::term::classes(&v);
        let retake = classes.iter().find(|c| c.slug == "qx-101-2027-01").unwrap();
        assert!(crate::term::meetings_of(retake, &classes, &set, &codes).is_empty());
    }

    #[test]
    fn add_attaches_the_items_that_arrived_before_their_class() {
        // Test group 10's D5.4 cases.
        let v = vault("add-attach");
        course(&v, "qx-101.md", "id: course_00000000a1\ntitle: QX 101\nslug: qx-101\ncode: QX 101\nstatus: archived\nends: 2026-12-15\n");
        task(&v, "a-empty", "task_00000000a1", "QX 101 Homework 1", "", "2027-01-20");
        task(&v, "b-hand", "task_00000000b2", "QX 101 Quiz", "", "2027-01-20");
        task(&v, "c-next-term", "task_00000000c3", "QX 101 Reading", "qx-101", "2027-01-20");
        task(&v, "d-last-term", "task_00000000d4", "QX 101 Final", "qx-101", "2026-12-10");
        task(&v, "e-other", "task_00000000e5", "ZZ 200 Essay", "", "2027-01-20");
        task(&v, "f-past-due", "task_00000000f6", "QX 101 Lab 0", "", "2027-01-05");
        let mut journal = Journal::new(v.to_path_buf());
        let mut hand = serde_json::json!({
            "ts": "2026-11-02T15:00:00.000Z", "op": "set", "id": "task_00000000b2", "path": "tasks/b-hand.md",
            "field": "course", "old": "qx-101", "new": null, "actor": crate::journal::HUMAN_ACTOR, "via": "dashboard",
        })
        .as_object()
        .unwrap()
        .clone();
        journal.append(&mut hand).unwrap();

        let added = add(&v, &[], &[typed("QX 101")], today(), &student(), &mut journal).unwrap();
        assert_eq!(added.created, ["qx-101-2027-01"], "{added:?}");
        assert_eq!(added.attached, ["task_00000000a1", "task_00000000c3", "task_00000000f6"]);
        assert!(added.warnings.is_empty(), "{added:?}");
        for file in ["a-empty", "c-next-term", "f-past-due"] {
            let text = read(&v, &format!("tasks/{file}.md"));
            assert!(text.contains("\ncourse: \"qx-101-2027-01\"\n"), "{file}: {text}");
            assert!(text.contains("\nstatus: active\n"), "{file} stays on the list (Q5)");
        }
        assert!(read(&v, "tasks/b-hand.md").contains("\ncourse: \n"), "set by hand: left alone");
        assert!(read(&v, "tasks/d-last-term.md").contains("\ncourse: qx-101\n"), "last term's item stays");
        assert!(read(&v, "tasks/e-other.md").contains("\ncourse: \n"));
        let sets: Vec<_> = records(&mut journal)
            .into_iter()
            .filter(|r| text_of(r, "field") == "course" && text_of(r, "op") == "set" && text_of(r, "id") != "task_00000000b2")
            .collect();
        assert_eq!(sets.len(), 3, "{sets:?}");
        for r in &sets {
            assert_eq!((text_of(r, "actor"), text_of(r, "via")), (crate::term::ACTOR, "dashboard"));
        }
    }
}
