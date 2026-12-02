//! Grades from Blackboard, the pure half (M1 spec 2026-09-29, §5, §6 and §8).
//!
//! The app captures Blackboard's gradebook responses verbatim into a bundle (§5); this module
//! reads that bundle, decides which vault course each captured course is, turns one gradebook
//! column plus the student's row for it into the fields of a `grades/` note (§6), and computes a
//! course's standing from its notes (§8, G2, G3).
//!
//! The pure half has no I/O, no clock, no network and no model. The apply half (below its marker,
//! Task 3) is the `grades` command: it reads the bundle and the vault's course notes and writes
//! only through `write::create` and `write::write`, journal first, as `agent:knowlu.grades`. Rows
//! stay `serde_json::Value`, verbatim, so this module owns every interpretation and a fixture
//! recorded from a real account replays through the same code.
//!
//! **No grade reaches a log** (spec §11): every line the command prints or logs is a count, a
//! course code, a note path or an error code — never a column name, category title or score.

use std::collections::BTreeSet;
use std::path::Path;

use jiff::tz::TimeZone;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::journal::Journal;
use crate::write::{WriteContext, WriteError, WriteOpts};
use crate::yamlemit::Node;

/// The letter scale's minus sign is U+2212, the character the spec (G3) writes; the tests build
/// the expected letters from it.
#[cfg(test)]
const MINUS: char = '\u{2212}';

/// The capture bundle, version 1 (spec §5).
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Bundle {
    pub schema: u32,
    pub lms: String,
    pub host: String,
    pub fetched_at: String,
    pub user_id: String,
    pub courses: Vec<BundleCourse>,
}

/// One captured course. Every list is verbatim from the LMS; `error` is `"<status or reason>"`
/// for a course whose calls failed (its lists are then empty), and `categories` is `None` when
/// the category list was refused, which only drops the grouping.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct BundleCourse {
    pub membership: Value,
    #[serde(default)]
    pub columns: Vec<Value>,
    #[serde(default)]
    pub grades: Vec<Value>,
    #[serde(default)]
    pub categories: Option<Vec<Value>>,
    #[serde(default)]
    pub error: Option<String>,
}

/// A vault course note, reduced to what matching needs: its slug and its `code:`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseRef {
    pub slug: String,
    pub code: String,
}

/// `kind:` of a grade note (spec §6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Item,
    Overall,
}

/// `status:` of a grade note (spec §6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Graded,
    NeedsGrading,
    InProgress,
    NotSubmitted,
    Exempt,
    Removed,
}

/// The fields one gradebook column yields (spec §6), less the ones the caller knows: `id`,
/// `type`, `course` and `source`. `category` is filled from `category_title`.
#[derive(Debug, Clone, PartialEq)]
pub struct GradeFields {
    pub title: String,
    pub source_uid: String,
    pub kind: Kind,
    pub possible: Option<f64>,
    pub score: Option<f64>,
    pub status: Status,
    pub counts: bool,
    pub category: Option<String>,
    pub due: Option<String>,
}

/// A grade note as `course_grade`, `reach` and `category_averages` read it. `due` is the note's
/// vault-local wall time as written (`2026-09-04T23:59`).
#[derive(Debug, Clone, PartialEq)]
pub struct GradeNote {
    pub kind: Kind,
    pub score: Option<f64>,
    pub possible: Option<f64>,
    pub status: Status,
    pub counts: bool,
    pub category: Option<String>,
    pub due: Option<String>,
}

/// Which number the ring shows (spec §8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    Overall,
    Points,
    None,
}

/// A course's standing, computed from its notes (spec §8). `earned` and `possible` are the
/// points-so-far sums whatever the basis.
#[derive(Debug, Clone, PartialEq)]
pub struct Standing {
    pub basis: Basis,
    pub pct: Option<f64>,
    pub letter: Option<&'static str>,
    pub family: Option<char>,
    pub earned: f64,
    pub possible: f64,
    pub graded: usize,
    pub items: usize,
    pub pending: usize,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Item => "item",
            Kind::Overall => "overall",
        }
    }
    pub fn parse(text: &str) -> Option<Kind> {
        match text {
            "item" => Some(Kind::Item),
            "overall" => Some(Kind::Overall),
            _ => None,
        }
    }
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Graded => "graded",
            Status::NeedsGrading => "needs-grading",
            Status::InProgress => "in-progress",
            Status::NotSubmitted => "not-submitted",
            Status::Exempt => "exempt",
            Status::Removed => "removed",
        }
    }
    pub fn parse(text: &str) -> Option<Status> {
        [
            Status::Graded,
            Status::NeedsGrading,
            Status::InProgress,
            Status::NotSubmitted,
            Status::Exempt,
            Status::Removed,
        ]
        .into_iter()
        .find(|s| s.as_str() == text)
    }
}

/// A bundle course's vault course: `membership.courseId`, else `course.courseId`, else
/// `course.id`, each against the notes' `code:`; no match is `None`, never a guess (spec §6).
pub fn match_course<'a>(course: &BundleCourse, notes: &'a [CourseRef]) -> Option<&'a CourseRef> {
    let m = &course.membership;
    [&m["courseId"], &m["course"]["courseId"], &m["course"]["id"]]
        .into_iter()
        .filter_map(Value::as_str)
        .filter(|key| !key.is_empty())
        .find_map(|key| notes.iter().find(|n| n.code == key))
}

/// One column and the student's row for it (`None` when Blackboard has no row: an unattempted
/// item) as the fields of a grade note. `due` is converted into `zone`, the vault's.
pub fn column_to_fields(column: &Value, row: Option<&Value>, zone: &TimeZone) -> GradeFields {
    let text = |v: &Value| v.as_str().unwrap_or("").to_string();
    // A top-level `score` wins, whatever the status. The v2 rows seen live never carry one (0 of 107);
    // an instructor override there shows as `overridden`, its value already under `displayGrade`, so
    // the fallback below reads it, under its gates, and no `overridden` branch is needed. Else what the student
    // sees in the v2 row, `displayGrade.score`, only where it is points and final: a `Score` or
    // `CompleteIncomplete` column (full points or 0), on a row that is Graded or has no status. A
    // NeedsGrading or InProgress row's number is an auto-score (a test with manual questions), and
    // Percent's and Tabular's units are unconfirmed, so those rows stay graded with no number.
    let score = row.and_then(|r| {
        r["score"].as_f64().or_else(|| {
            let final_row = matches!(r["status"].as_str(), None | Some("Graded"));
            let points = matches!(r["displayGrade"]["scaleType"].as_str(), Some("Score" | "CompleteIncomplete"));
            if final_row && points { r["displayGrade"]["score"].as_f64() } else { None }
        })
    });
    let status = match row {
        None => Status::NotSubmitted,
        Some(r) if r["exempt"].as_bool() == Some(true) => Status::Exempt,
        Some(_) if score.is_some() => Status::Graded,
        Some(r) => match r["status"].as_str() {
            Some("NeedsGrading") => Status::NeedsGrading,
            // A Text, Percent or Tabular column or a row with no displayGrade, graded: graded, no score.
            Some("Graded") => Status::Graded,
            _ => Status::InProgress,
        },
    };
    GradeFields {
        title: text(&column["name"]),
        source_uid: text(&column["id"]),
        kind: if column["externalGrade"].as_bool() == Some(true) { Kind::Overall } else { Kind::Item },
        possible: column["score"]["possible"].as_f64(),
        score,
        status,
        counts: column["includeInCalculations"].as_bool().unwrap_or(true),
        category: None,
        due: column["grading"]["due"].as_str().and_then(|raw| due_in(raw, zone)),
    }
}

/// An ISO instant (`2026-09-05T04:59:00.000Z`) as the vault writes a due: local wall time, minutes.
fn due_in(raw: &str, zone: &TimeZone) -> Option<String> {
    let instant: Timestamp = raw.parse().ok()?;
    let local = instant.to_zoned(zone.clone()).datetime();
    Some(crate::ingest::format_due(crate::ingest::Due::DateTime(local)))
}

/// The title of the category a column belongs to, when the category list came back and names it.
pub fn category_title(column: &Value, categories: Option<&[Value]>) -> Option<String> {
    let id = column["gradebookCategoryId"].as_str()?;
    categories?
        .iter()
        .find(|c| c["id"].as_str() == Some(id))
        .and_then(|c| c["title"].as_str())
        .map(str::to_string)
}

/// Longest slug part: with `grades/`, the joining dash and `.md` a path stays under 140 bytes.
const SLUG_MAX: usize = 60;

/// `[a-z0-9-]` only, runs of anything else one dash, trimmed, bounded; `fallback` when nothing is left.
fn slug_part(text: &str, fallback: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let capped: String = out.trim_matches('-').chars().take(SLUG_MAX).collect();
    let capped = capped.trim_end_matches('-');
    if capped.is_empty() { fallback.to_string() } else { capped.to_string() }
}

/// `grades/<course-slug>-<column-id-slug>.md`, both parts reduced to `[a-z0-9-]` and bounded, so
/// a hostile column id cannot name a path outside `grades/` (`_4686399_1` → `4686399-1`).
pub fn note_path(course_slug: &str, column_id: &str) -> String {
    format!("grades/{}-{}.md", slug_part(course_slug, "course"), slug_part(column_id, "item"))
}

/// G3's default scale: 93 A, 90 A−, 87 B+, 83 B, 80 B−, 77 C+, 73 C, 70 C−, 67 D+, 63 D, 60 D−,
/// F below. Anything from 93 up, 100 and over included, is an A.
pub fn letter(pct: f64) -> &'static str {
    SCALE.iter().find(|(floor, _)| pct >= *floor).map_or("F", |(_, l)| l)
}

/// G3's default scale, highest floor first.
const SCALE: [(f64, &str); 11] = [
    (93.0, "A"),
    (90.0, "A\u{2212}"),
    (87.0, "B+"),
    (83.0, "B"),
    (80.0, "B\u{2212}"),
    (77.0, "C+"),
    (73.0, "C"),
    (70.0, "C\u{2212}"),
    (67.0, "D+"),
    (63.0, "D"),
    (60.0, "D\u{2212}"),
];

/// A course's standing from its grade notes (spec §8).
pub fn course_grade(notes: &[GradeNote]) -> Standing {
    let items: Vec<&GradeNote> = notes
        .iter()
        .filter(|n| n.kind == Kind::Item && n.status != Status::Removed)
        .collect();
    let (mut earned, mut possible) = (0.0, 0.0);
    for n in &items {
        if let (Status::Graded, true, Some(score), Some(out_of)) = (n.status, n.counts, n.score, n.possible) {
            if out_of > 0.0 {
                earned += score;
                possible += out_of;
            }
        }
    }
    let overall = notes.iter().find_map(|n| match (n.kind, n.status, n.score, n.possible) {
        (Kind::Overall, Status::Graded, Some(score), Some(out_of)) if out_of > 0.0 => Some(score * 100.0 / out_of),
        _ => None,
    });
    let (basis, pct) = match overall {
        Some(pct) => (Basis::Overall, Some(pct)),
        None if possible > 0.0 => (Basis::Points, Some(earned * 100.0 / possible)),
        None => (Basis::None, None),
    };
    let letter = pct.map(letter);
    Standing {
        basis,
        pct,
        letter,
        family: letter.and_then(|l| l.chars().next()),
        earned,
        possible,
        graded: items.iter().filter(|n| n.status == Status::Graded).count(),
        items: items.len(),
        pending: items
            .iter()
            .filter(|n| matches!(n.status, Status::NeedsGrading | Status::InProgress | Status::NotSubmitted))
            .count(),
    }
}

/// "Needed on the rest" (v0.4.3 note, D2): what the items not graded yet must average for each
/// letter within reach.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Reach {
    /// Items left: turned in and waiting for a mark, or not turned in and not yet due.
    pub remaining: usize,
    /// Items not turned in whose due has passed; each counts as 0 of its points.
    pub missed: usize,
    /// Each letter whose need is above 0 and at most 100, highest first, at most four.
    pub letters: Vec<Need>,
    /// The highest letter whose need is 0 or less.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secured: Option<&'static str>,
}

/// One target letter and the percent the items left must average to reach it, to 0.1.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Need {
    pub letter: &'static str,
    pub need: f64,
}

/// One category's unweighted average (v0.4.3 note, D3): points earned and possible over its graded
/// items that count and are worth more than 0. `pct` is `None` when none is graded.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CategoryAverage {
    pub category: String,
    pub earned: f64,
    pub possible: f64,
    pub pct: Option<f64>,
}

/// Python's `round(x, 1)`, half to even, as `render::round2` is to two places.
fn round1(x: f64) -> f64 {
    (x * 10.0).round_ties_even() / 10.0
}

/// Whether a not-submitted item's due has passed. No due, or one that does not read, is not yet due.
fn past_due(due: Option<&str>, now: jiff::civil::DateTime) -> bool {
    due.and_then(|d| jiff::civil::DateTime::strptime("%Y-%m-%dT%H:%M", d).ok()).is_some_and(|d| d < now)
}

/// The course's reach on basis points only, with at least one graded counting item and at least one
/// counting item left worth more than 0; `None` otherwise (D2). `now` is the vault-local wall time.
/// E is the points earned on graded items, P the points possible on those plus the missed ones, R
/// the points possible on the items left; the need for floor f is (f·(P+R)/100 − E) / R × 100.
pub fn reach(notes: &[GradeNote], basis: Basis, now: jiff::civil::DateTime) -> Option<Reach> {
    if basis != Basis::Points {
        return None;
    }
    let (mut earned, mut possible, mut rest) = (0.0, 0.0, 0.0);
    let (mut graded, mut remaining, mut missed) = (0, 0, 0);
    for n in notes.iter().filter(|n| n.kind == Kind::Item && n.counts) {
        let Some(out_of) = n.possible.filter(|p| *p > 0.0) else { continue };
        match (n.status, n.score) {
            (Status::Graded, Some(score)) => {
                earned += score;
                possible += out_of;
                graded += 1;
            }
            (Status::NotSubmitted, _) if past_due(n.due.as_deref(), now) => {
                possible += out_of;
                missed += 1;
            }
            (Status::NeedsGrading | Status::InProgress | Status::NotSubmitted, _) => {
                rest += out_of;
                remaining += 1;
            }
            _ => {}
        }
    }
    if graded == 0 || remaining == 0 {
        return None;
    }
    // Tested unrounded, so a need of 0.04 is not secured and one of 100.04 is not listed; only the
    // number shown is rounded.
    const EPS: f64 = 1e-9;
    let raw = |floor: f64| (floor * (possible + rest) / 100.0 - earned) / rest * 100.0;
    let letters = SCALE
        .iter()
        .filter_map(|(floor, letter)| {
            let r = raw(*floor);
            (r > EPS && r <= 100.0 + EPS).then(|| Need { letter, need: round1(r) })
        })
        .take(4)
        .collect();
    let secured = SCALE.iter().find(|(floor, _)| raw(*floor) <= EPS).map(|(_, l)| *l);
    Some(Reach { remaining, missed, letters, secured })
}

/// Every category named by an item that counts and is not removed, by name, each with its
/// unweighted average (D3). Items with no category are left out, and so is a category none of
/// whose items count; missed work is in no average.
pub fn category_averages(notes: &[GradeNote]) -> Vec<CategoryAverage> {
    let mut sums: std::collections::BTreeMap<&str, (f64, f64)> = Default::default();
    for n in notes.iter().filter(|n| n.kind == Kind::Item && n.counts && n.status != Status::Removed) {
        let Some(category) = n.category.as_deref() else { continue };
        let sum = sums.entry(category).or_default();
        if let (Status::Graded, Some(score), Some(out_of)) = (n.status, n.score, n.possible) {
            if out_of > 0.0 {
                sum.0 += score;
                sum.1 += out_of;
            }
        }
    }
    sums.into_iter()
        .map(|(category, (earned, possible))| CategoryAverage {
            category: category.to_string(),
            earned: crate::render::round2(earned),
            possible: crate::render::round2(possible),
            pct: (possible > 0.0).then(|| crate::render::round2(earned * 100.0 / possible)),
        })
        .collect()
}

// ---- the apply half (Task 3): the `grades` command -------------------------------------------

/// The actor every grade write carries: an agent, so `provenance::is_agent` holds and a field the
/// student set is never re-set.
pub const ACTOR: &str = "agent:knowlu.grades";
/// Generated and device-local, rewritten on every run, never synced (spec §6).
pub const STATE_FILE: &str = "state/grades.json";
pub const SOURCE: &str = "blackboard";

/// What one run did, in the only terms it may print: counts, course codes, note paths and error
/// codes (spec §6, §11).
#[derive(Debug, Default, PartialEq)]
pub struct Report {
    pub matched: usize,
    /// Course codes no vault course note matched.
    pub skipped: Vec<String>,
    /// `(course code, the bundle's error code)`.
    pub failed: Vec<(String, String)>,
    /// Notes created, or written with at least one changed field.
    pub changed: usize,
    /// `(path, error kind)`: a write `write` refused.
    pub not_written: Vec<(String, &'static str)>,
}

impl Report {
    pub fn lines(&self) -> Vec<String> {
        let plural = |n: usize, word: &str| if n == 1 { format!("1 {word}") } else { format!("{n} {word}s") };
        let mut out = vec![format!("grades: {}, {}", plural(self.matched, "course"), plural(self.changed, "changed item"))];
        out.extend(self.skipped.iter().map(|c| format!("grades: {c} not matched")));
        out.extend(self.failed.iter().map(|(c, why)| format!("grades: {c} failed ({why})")));
        out.extend(self.not_written.iter().map(|(p, kind)| format!("grades: {p} not written ({kind})")));
        out
    }
}

/// Only `[A-Za-z0-9_.-]` (and spaces when `spaces`), at most 40 characters: a course code or an
/// error code from the capture, made safe for one log line.
fn code_text(raw: &str, spaces: bool, fallback: &str) -> String {
    let kept: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-') || (spaces && *c == ' '))
        .take(40)
        .collect();
    let kept = kept.trim().to_string();
    if kept.is_empty() { fallback.to_string() } else { kept }
}

/// The code a student would recognise: `course.courseId`, else the membership's, else `course.id`.
fn code_of(course: &BundleCourse) -> String {
    let m = &course.membership;
    let raw = [&m["course"]["courseId"], &m["courseId"], &m["course"]["id"]]
        .into_iter()
        .filter_map(Value::as_str)
        .find(|s| !s.is_empty())
        .unwrap_or("");
    code_text(raw, false, "course")
}

/// `<dir>/*.md`, sorted, so a run is deterministic.
fn notes_in(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut out: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "md"))
        .collect();
    out.sort();
    out
}

fn meta_text(meta: &serde_yaml_ng::Mapping, key: &str) -> Option<String> {
    crate::yaml::get(meta, key).and_then(crate::yaml::text).filter(|s| !s.is_empty())
}

/// The vault's course notes that carry a `code:`: slug from `slug:`, else the file stem.
fn course_refs(vault: &Path) -> Vec<CourseRef> {
    notes_in(&vault.join("courses"))
        .into_iter()
        .filter_map(|path| {
            let meta = crate::ids::read_meta(&path)?;
            let code = meta_text(&meta, "code")?;
            let stem = path.file_stem()?.to_string_lossy().to_string();
            Some(CourseRef { slug: meta_text(&meta, "slug").unwrap_or(stem), code })
        })
        .collect()
}

/// Spec §6's fields after `id`, `type`, `course` and `source`, in the table's order; `Null` is
/// absent.
fn desired(f: &GradeFields) -> Vec<(&'static str, Value)> {
    let opt = |v: Option<Value>| v.unwrap_or(Value::Null);
    vec![
        ("title", Value::from(f.title.clone())),
        ("source_uid", Value::from(f.source_uid.clone())),
        ("kind", Value::from(f.kind.as_str())),
        ("possible", opt(f.possible.map(Value::from))),
        ("score", opt(f.score.map(Value::from))),
        ("status", Value::from(f.status.as_str())),
        ("counts", Value::from(f.counts)),
        ("category", opt(f.category.clone().map(Value::from))),
        ("due", opt(f.due.clone().map(Value::from))),
    ]
}

fn node_of(v: &Value) -> Node {
    match v {
        Value::Bool(b) => Node::Bool(*b),
        Value::Number(n) if n.is_f64() => Node::Float(n.as_f64().unwrap_or(0.0)),
        Value::Number(n) => Node::Int(n.as_i64().map(i128::from).unwrap_or(0)),
        Value::String(s) => Node::text(s),
        _ => Node::Null,
    }
}

/// Equal as the note means it: `20` and `20.0` are the same number.
fn same(old: &Value, new: &Value) -> bool {
    match (old.as_f64(), new.as_f64()) {
        (Some(a), Some(b)) => a == b,
        _ => old == new,
    }
}

fn error_kind(e: &WriteError) -> &'static str {
    match e {
        WriteError::NoFrontmatter(_) => "no-frontmatter",
        WriteError::AppendLine(_) => "append",
        WriteError::LineBreak(_) => "line-break",
        WriteError::Exists(_) => "exists",
        WriteError::Id(_) => "id",
        WriteError::Ingest(_) => "frontmatter",
        WriteError::Provenance(_) => "block-style",
        WriteError::Io(_) => "io",
        WriteError::Actor(_) => "actor",
        // M2's body and list writes; grades makes neither, so these arms only keep the match whole.
        WriteError::Conflict(_) => "conflict",
        WriteError::Body(_) => "body",
        WriteError::MultiLine(_) => "multi-line",
    }
}

/// A new note: `write::create` with the deterministic id, so every desktop mints the same file.
fn create_note(vault: &Path, rel: &str, slug: &str, fields: &[(&'static str, Value)], ctx: &WriteContext, journal: &mut Journal) -> Result<bool, WriteError> {
    let mut front = vec![
        ("id", Node::text(&crate::ids::derived_id("grade", rel))),
        ("type", Node::text("grade")),
        ("title", node_of(&fields[0].1)),
        ("course", Node::text(slug)),
        ("source", Node::text(SOURCE)),
    ];
    front.extend(fields[1..].iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| (*k, node_of(v))));
    let text = format!("---\n{}---\n", crate::yamlemit::safe_dump_block(&Node::map(front)));
    crate::write::create(vault, rel, &text, ctx, journal, None).map(|_| true)
}

/// An existing note: only the fields whose values differ, less every field the journal shows the
/// student set (judge once, explicit here: `write`'s own guard covers only `task` and `appr`).
fn update_note(vault: &Path, rel: &str, fields: &[(&'static str, Value)], ctx: &WriteContext, journal: &mut Journal) -> Result<bool, WriteError> {
    let Some(meta) = crate::ids::read_meta(&vault.join(rel)) else {
        return Err(WriteError::NoFrontmatter(rel.to_string()));
    };
    let id = meta_text(&meta, "id").unwrap_or_else(|| crate::ids::derived_id("grade", rel));
    let mut changes: Vec<(String, serde_yaml_ng::Value)> = Vec::new();
    for (name, want) in fields {
        let old = crate::yaml::get(&meta, name).map(crate::yaml::to_json).unwrap_or(Value::Null);
        if same(&old, want) || journal.human_set(&id, name).is_some() {
            continue;
        }
        let value = serde_yaml_ng::to_value(want).map_err(|_| WriteError::Io("unrepresentable".into()))?;
        changes.push((name.to_string(), value));
    }
    if changes.is_empty() {
        return Ok(false);
    }
    let result = crate::write::write(vault, rel, &changes, ctx, journal, &WriteOpts::default())?;
    Ok(!result.written.is_empty())
}

/// This course's Blackboard notes whose column no longer comes back, not yet `removed`.
fn gone(vault: &Path, slug: &str, seen: &BTreeSet<String>) -> Vec<String> {
    notes_in(&vault.join("grades"))
        .into_iter()
        .filter_map(|path| {
            let meta = crate::ids::read_meta(&path)?;
            let uid = meta_text(&meta, "source_uid")?;
            let ours = meta_text(&meta, "course").as_deref() == Some(slug) && meta_text(&meta, "source").as_deref() == Some(SOURCE);
            let removed = meta_text(&meta, "status").as_deref() == Some(Status::Removed.as_str());
            (ours && !removed && !seen.contains(&uid)).then(|| crate::ids::rel(vault, &path))
        })
        .collect()
}

/// Spec §6: every matched course's columns become `grades/` notes, created or changed field by
/// field; a column gone from a matched course becomes `status: removed`. A failed or unmatched
/// course is named and changes nothing.
pub fn apply(vault: &Path, bundle: &Bundle, ctx: &WriteContext, journal: &mut Journal) -> Report {
    let zone = crate::cli::vault_zone(vault);
    let refs = course_refs(vault);
    let mut report = Report::default();
    let outcome = |report: &mut Report, rel: String, r: Result<bool, WriteError>| match r {
        Ok(true) => report.changed += 1,
        Ok(false) => {}
        Err(e) => report.not_written.push((rel, error_kind(&e))),
    };
    for course in &bundle.courses {
        if let Some(err) = &course.error {
            report.failed.push((code_of(course), code_text(err, true, "error")));
            continue;
        }
        let Some(cref) = match_course(course, &refs) else {
            report.skipped.push(code_of(course));
            continue;
        };
        report.matched += 1;
        let mut seen = BTreeSet::new();
        for column in &course.columns {
            let Some(col_id) = column["id"].as_str().filter(|s| !s.is_empty()) else { continue };
            seen.insert(col_id.to_string());
            let row = course.grades.iter().find(|r| r["columnId"].as_str() == Some(col_id));
            let mut fields = column_to_fields(column, row, &zone);
            fields.category = category_title(column, course.categories.as_deref());
            let rel = note_path(&cref.slug, col_id);
            let mut want = desired(&fields);
            if course.categories.is_none() {
                // Spec 5: a refused category list says nothing about a column's category, so the
                // note keeps what it has; only a list that no longer names the column clears it.
                want.retain(|(name, _)| *name != "category");
            }
            let r = if vault.join(&rel).exists() {
                update_note(vault, &rel, &want, ctx, journal)
            } else {
                create_note(vault, &rel, &cref.slug, &want, ctx, journal)
            };
            outcome(&mut report, rel, r);
        }
        for rel in gone(vault, &cref.slug, &seen) {
            let status = [("status", Value::from(Status::Removed.as_str()))];
            let r = update_note(vault, &rel, &status, ctx, journal);
            outcome(&mut report, rel, r);
        }
    }
    report
}

/// `state/grades.json`, whole, through `ledger::dumps_value`; written beside and renamed over, so a
/// crash leaves the old file intact.
fn save_state(vault: &Path, bundle: &Bundle, report: &Report) -> std::io::Result<()> {
    let value = serde_json::json!({
        "fetched_at": bundle.fetched_at,
        "host": bundle.host,
        "courses": {"matched": report.matched, "skipped": report.skipped.len(), "failed": report.failed.len()},
    });
    let path = vault.join(STATE_FILE);
    std::fs::create_dir_all(vault.join("state"))?;
    let tmp = path.with_file_name(format!("grades.json.tmp{}", std::process::id()));
    std::fs::write(&tmp, format!("{}\n", crate::ledger::dumps_value(&value)))?;
    std::fs::rename(&tmp, &path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

/// The bundle, or the exit-1 line. serde's `Display` can quote the offending value, so the line
/// names only its category, line and column.
fn read_bundle(input: &Path) -> Result<Bundle, String> {
    let text = std::fs::read_to_string(input)
        .map_err(|e| format!("knowlu-engine: --input could not be read ({})", e.kind()))?;
    let bundle: Bundle = serde_json::from_str(&text).map_err(|e| {
        let category = match e.classify() {
            serde_json::error::Category::Io => "io",
            serde_json::error::Category::Syntax => "syntax",
            serde_json::error::Category::Data => "data",
            serde_json::error::Category::Eof => "eof",
        };
        format!("knowlu-engine: --input is not a capture bundle ({category}, line {}, column {})", e.line(), e.column())
    })?;
    if bundle.schema != 1 {
        return Err(format!("knowlu-engine: --input is not a capture bundle (schema {})", bundle.schema));
    }
    Ok(bundle)
}

/// What a run prints, at exit 0 having written nothing, when `state/sync.lock` is already held.
pub const BUSY: &str = "grades (skipped: the vault is busy with a sync or another grades run)";

/// What a run prints, at exit 0 having written nothing, when its bundle is older than the last one
/// applied.
pub const OLDER: &str = "grades (skipped: a newer capture is already applied)";

/// Whether the bundle stamped `bundle_at` is strictly older than the capture `state/grades.json`
/// records (T9 finding 2). The slot captures before `sync`, `coursework` and `ingest` and applies
/// after `sync` and `coursework` and before `ingest`, so a Refresh in between can apply a newer capture first. Both stamps are compared as
/// instants, never as text (`…:00Z` and `…:00.500Z` both occur). A stamp on either side that does
/// not parse orders nothing, and neither does a recorded stamp later than now. A clock that once ran
/// ahead and was put right must not refuse every capture until it catches up.
fn older_than_applied(vault: &Path, bundle_at: &str) -> bool {
    let applied = fetched_at(vault).and_then(|s| s.parse::<Timestamp>().ok());
    match (applied, bundle_at.parse::<Timestamp>()) {
        (Some(applied), Ok(bundle)) => applied <= Timestamp::now() && bundle < applied,
        _ => false,
    }
}

/// A skip: the one line, also to `state/runner-log.md` with `status`; nothing else is written.
fn skipped(vault: &Path, status: &str, line: String) -> Vec<String> {
    let _ = crate::cli::append_run_log(vault, "local", status, &line, None);
    vec![line]
}

/// `knowlu-engine grades`: `Ok(lines)` for stdout at exit 0 (every per-course outcome, and the
/// skips), `Err(line)` for stderr at exit 1 (a missing or unparseable bundle: a capture bug, not a
/// slow school). Either way the run appends one line to `state/runner-log.md`.
///
/// **One writer of `grades/` at a time** (T9 finding 1). The run holds [`crate::sync::RunLock`] from
/// before its first read of the vault until it returns. `grades/` is a synced folder: without the
/// lock, a pull could land between `update_note`'s read and its surgery, which then writes over
/// the pulled text. Two runs (the slot's and a Refresh) could also both pass `write::create`'s
/// exists check for one note. Every sync (the slot's child, *Sync now*, the quit push) takes the
/// same lock, across processes. A run that finds it held takes the named skip [`BUSY`] and never
/// waits.
pub fn run(vault: &Path, input: &Path, via: &str, run_id: Option<&str>) -> Result<Vec<String>, String> {
    let bundle = match read_bundle(input) {
        Ok(bundle) => bundle,
        Err(line) => {
            let _ = crate::cli::append_run_log(vault, "local", "FAIL", &line, None);
            return Err(line);
        }
    };
    let _lock = match crate::sync::RunLock::try_acquire(vault) {
        Ok(Some(lock)) => lock,
        Ok(None) => return Ok(skipped(vault, "ok", BUSY.to_string())),
        Err(e) => return Ok(skipped(vault, "WARN", format!("grades (skipped: the vault could not be locked ({}))", e.kind()))),
    };
    if older_than_applied(vault, &bundle.fetched_at) {
        return Ok(skipped(vault, "ok", OLDER.to_string()));
    }
    let mut ctx = WriteContext::new(ACTOR, via);
    ctx.run_id = run_id.map(str::to_string);
    let mut journal = Journal::new(vault);
    let mut report = apply(vault, &bundle, &ctx, &mut journal);
    if save_state(vault, &bundle, &report).is_err() {
        report.not_written.push((STATE_FILE.to_string(), "io"));
    }
    let lines = report.lines();
    let status = if report.failed.is_empty() && report.not_written.is_empty() { "ok" } else { "WARN" };
    let _ = crate::cli::append_run_log(vault, "local", status, &lines.join("; "), None);
    Ok(lines)
}

// ---- the read model (Task 4): the strip and its drawer (spec §8), read from the vault -----------

impl Basis {
    pub fn as_str(self) -> &'static str {
        match self {
            Basis::Overall => "overall",
            Basis::Points => "points",
            Basis::None => "none",
        }
    }
}

/// One line of a course's breakdown (spec §8). `pct` is the item's own percentage, `None` until it
/// has a score and a positive `possible`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GradeEntry {
    pub title: String,
    pub category: Option<String>,
    pub score: Option<f64>,
    pub possible: Option<f64>,
    pub pct: Option<f64>,
    pub status: String,
    pub due: Option<String>,
    pub counts: bool,
}

/// One course on the Grades strip (spec §8). `earned` and `possible` are the points-so-far sums
/// whatever the basis; `pct`, `letter` and `family` are `None` on basis `none`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CourseGrade {
    pub course: String,
    pub title: String,
    pub pct: Option<f64>,
    pub basis: &'static str,
    pub letter: Option<&'static str>,
    pub family: Option<String>,
    pub earned: f64,
    pub possible: f64,
    pub graded: usize,
    pub items: usize,
    pub pending: usize,
    pub fetched_at: Option<String>,
    pub entries: Vec<GradeEntry>,
    /// "Needed on the rest", only where [`reach`] can work it out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reach: Option<Reach>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<CategoryAverage>,
}

/// When the last capture ran, from `state/grades.json`; a missing or unreadable file is `None`.
fn fetched_at(vault: &Path) -> Option<String> {
    let text = std::fs::read_to_string(vault.join(STATE_FILE)).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    value["fetched_at"].as_str().filter(|s| !s.is_empty()).map(str::to_string)
}

/// A grade note read for the read model: the vault course slug it belongs to, the numbers
/// `course_grade` needs and the entry it shows.
fn read_grade_note(meta: &serde_yaml_ng::Mapping) -> Option<(String, GradeNote, GradeEntry)> {
    let course = meta_text(meta, "course")?;
    let number = |key: &str| crate::yaml::get(meta, key).and_then(crate::yaml::f64_of);
    let kind = meta_text(meta, "kind").and_then(|k| Kind::parse(&k)).unwrap_or(Kind::Item);
    let status = meta_text(meta, "status").and_then(|s| Status::parse(&s))?;
    let counts = !matches!(crate::yaml::get(meta, "counts"), Some(serde_yaml_ng::Value::Bool(false)));
    let (score, possible) = (number("score"), number("possible"));
    let pct = match (score, possible) {
        (Some(s), Some(p)) if p > 0.0 => Some(crate::render::round2(s * 100.0 / p)),
        _ => None,
    };
    let (category, due) = (meta_text(meta, "category"), meta_text(meta, "due"));
    let entry = GradeEntry {
        title: meta_text(meta, "title").unwrap_or_default(),
        category: category.clone(),
        score,
        possible,
        pct,
        status: status.as_str().to_string(),
        due: due.clone(),
        counts,
    };
    Some((course, GradeNote { kind, score, possible, status, counts, category, due }, entry))
}

/// Every course with grade notes, in the order of the course notes' titles (spec §8). Pure over
/// the vault's `courses/`, `grades/` and `state/grades.json`; it writes nothing. A vault with no
/// `grades/` notes yields an empty list. A grade note whose course has no course note is not
/// shown, and a course whose notes are all `removed` is not shown. `now` is the vault-local wall
/// time, which decides what is missed for [`reach`].
pub fn course_grades(vault: &Path, now: jiff::civil::DateTime) -> Vec<CourseGrade> {
    let mut by_course: std::collections::BTreeMap<String, Vec<(GradeNote, GradeEntry)>> = Default::default();
    for path in notes_in(&vault.join("grades")) {
        let Some(meta) = crate::ids::read_meta(&path) else { continue };
        if let Some((course, note, entry)) = read_grade_note(&meta) {
            by_course.entry(course).or_default().push((note, entry));
        }
    }
    if by_course.is_empty() {
        return Vec::new();
    }
    let fetched = fetched_at(vault);
    let mut courses: Vec<(String, String)> = notes_in(&vault.join("courses"))
        .into_iter()
        .filter_map(|path| {
            let meta = crate::ids::read_meta(&path)?;
            let stem = path.file_stem()?.to_string_lossy().to_string();
            let slug = meta_text(&meta, "slug").unwrap_or(stem);
            let title = meta_text(&meta, "title").unwrap_or_else(|| slug.clone());
            Some((slug, title))
        })
        .collect();
    courses.sort_by(|a, b| (a.1.to_lowercase(), &a.1, &a.0).cmp(&(b.1.to_lowercase(), &b.1, &b.0)));
    courses
        .into_iter()
        .filter_map(|(slug, title)| {
            let pairs = by_course.remove(&slug)?;
            if pairs.iter().all(|(n, _)| n.status == Status::Removed) {
                return None;
            }
            let notes: Vec<GradeNote> = pairs.iter().map(|(n, _)| n.clone()).collect();
            let standing = course_grade(&notes);
            let mut shown: Vec<GradeEntry> = pairs
                .into_iter()
                .filter(|(n, _)| n.kind == Kind::Item && n.status != Status::Removed)
                .map(|(_, e)| e)
                .collect();
            let key = |e: &GradeEntry| (e.status != Status::Graded.as_str(), e.due.is_none(), e.due.clone(), e.title.clone());
            shown.sort_by_key(key);
            Some(CourseGrade {
                course: slug,
                title,
                pct: standing.pct.map(crate::render::round2),
                basis: standing.basis.as_str(),
                letter: standing.letter,
                family: standing.family.map(String::from),
                earned: crate::render::round2(standing.earned),
                possible: crate::render::round2(standing.possible),
                graded: standing.graded,
                items: standing.items,
                pending: standing.pending,
                fetched_at: fetched.clone(),
                entries: shown,
                reach: reach(&notes, standing.basis, now),
                categories: category_averages(&notes),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const BASIC: &str = include_str!("../tests/fixtures/grades/bundle-basic.json");
    /// Where the pure half ends: everything above it is checked for I/O.
    const APPLY_MARKER: &str = "// ---- the apply half";

    fn bundle() -> Bundle {
        serde_json::from_str(BASIC).expect("bundle-basic.json is spec 5's shape")
    }

    fn chicago() -> TimeZone {
        TimeZone::get("America/Chicago").unwrap()
    }

    fn row_for<'a>(course: &'a BundleCourse, column_id: &str) -> Option<&'a Value> {
        course.grades.iter().find(|r| r["columnId"] == column_id)
    }

    fn fields_of(course: &BundleCourse, column_id: &str) -> GradeFields {
        let column = course.columns.iter().find(|c| c["id"] == column_id).unwrap();
        column_to_fields(column, row_for(course, column_id), &chicago())
    }

    fn crefs() -> Vec<CourseRef> {
        vec![
            CourseRef { slug: "syn-110".into(), code: "_900110_1".into() },
            CourseRef { slug: "syn-330".into(), code: "SYN-330-002-FA2026".into() },
            CourseRef { slug: "other".into(), code: "_1_1".into() },
        ]
    }

    fn note(kind: Kind, score: Option<f64>, possible: Option<f64>, status: Status) -> GradeNote {
        GradeNote { kind, score, possible, status, counts: true, category: None, due: None }
    }

    // ---- the bundle ----

    #[test]
    fn the_bundle_deserializes_spec_5_and_keeps_rows_verbatim() {
        let b = bundle();
        assert_eq!((b.schema, b.lms.as_str(), b.host.as_str()), (1, "blackboard", "lms.example.test"));
        assert_eq!(b.fetched_at, "2026-09-29T14:02:11Z");
        assert_eq!(b.courses.len(), 3);
        let first = &b.courses[0];
        assert_eq!(first.columns.len(), 7);
        assert_eq!(first.grades[0]["displayGrade"]["text"], "18.00", "a row is the LMS's own object");
        assert_eq!(first.categories.as_ref().map(Vec::len), Some(3));
        assert_eq!(first.error, None);
        assert_eq!(b.courses[1].error.as_deref(), Some("403"));
        assert!(b.courses[1].columns.is_empty());
    }

    #[test]
    fn a_refused_category_list_is_none() {
        let course: BundleCourse = serde_json::from_value(
            json!({"membership": {}, "columns": [], "grades": [], "categories": null, "error": null}),
        )
        .unwrap();
        assert_eq!(course.categories, None);
    }

    // ---- matching ----

    #[test]
    fn a_course_matches_by_membership_course_id_then_course_course_id_then_course_id() {
        let notes = crefs();
        let by = |m: Value| -> Option<String> {
            let c = BundleCourse { membership: m, columns: vec![], grades: vec![], categories: None, error: None };
            match_course(&c, &notes).map(|n| n.slug.clone())
        };
        // the fixture's first course: membership.courseId is the note's code
        assert_eq!(by(bundle().courses[0].membership.clone()).as_deref(), Some("syn-110"));
        // the external key only
        assert_eq!(
            by(json!({"courseId": "_zzz_1", "course": {"courseId": "SYN-330-002-FA2026", "id": "_q_1"}})).as_deref(),
            Some("syn-330")
        );
        // the internal id only
        assert_eq!(by(json!({"courseId": "_zzz_1", "course": {"courseId": "no", "id": "_1_1"}})).as_deref(), Some("other"));
        // membership.courseId wins over the two below it
        assert_eq!(
            by(json!({"courseId": "_1_1", "course": {"courseId": "SYN-330-002-FA2026", "id": "_900110_1"}})).as_deref(),
            Some("other")
        );
        assert_eq!(by(json!({"courseId": "_nope_1", "course": {"courseId": "x", "id": "y"}})), None);
        assert_eq!(by(json!({})), None);
    }

    #[test]
    fn match_course_never_matches_an_empty_code() {
        let notes = vec![CourseRef { slug: "blank".into(), code: String::new() }];
        let c = BundleCourse { membership: json!({"courseId": ""}), columns: vec![], grades: vec![], categories: None, error: None };
        assert_eq!(match_course(&c, &notes), None);
    }

    // ---- column_to_fields ----

    #[test]
    fn a_numeric_score_is_graded() {
        let f = fields_of(&bundle().courses[0], "_8110001_1");
        assert_eq!(f.title, "Homework 1");
        assert_eq!(f.source_uid, "_8110001_1");
        assert_eq!((f.kind, f.status, f.counts), (Kind::Item, Status::Graded, true));
        assert_eq!((f.score, f.possible), (Some(18.0), Some(20.0)));
        assert_eq!(f.category, None, "category comes from category_title");
        assert_eq!(f.due.as_deref(), Some("2026-09-04T23:59"), "04:59Z is 23:59 in Chicago");
    }

    #[test]
    fn the_other_statuses() {
        let b = bundle();
        let c = &b.courses[0];
        let needs = fields_of(c, "_8110002_1");
        assert_eq!((needs.status, needs.score), (Status::NeedsGrading, None));
        let prog = fields_of(c, "_8110003_1");
        assert_eq!((prog.status, prog.score), (Status::InProgress, None));
        let none = fields_of(c, "_8110004_1");
        assert_eq!((none.status, none.score), (Status::NotSubmitted, None), "no row is not-submitted");
        assert!(row_for(c, "_8110004_1").is_none());
        let ex = fields_of(c, "_8110005_1");
        assert_eq!((ex.status, ex.score), (Status::Exempt, None));
    }

    #[test]
    fn exempt_wins_over_a_score_and_a_score_wins_over_needs_grading() {
        let col = json!({"id": "_1_1", "name": "X", "score": {"possible": 10.0}});
        let exempt = json!({"columnId": "_1_1", "status": "Graded", "score": 9.0, "exempt": true});
        assert_eq!(column_to_fields(&col, Some(&exempt), &chicago()).status, Status::Exempt);
        let regrade = json!({"columnId": "_1_1", "status": "NeedsGrading", "score": 9.0, "exempt": false});
        let f = column_to_fields(&col, Some(&regrade), &chicago());
        assert_eq!((f.status, f.score), (Status::Graded, Some(9.0)));
    }

    #[test]
    fn a_graded_row_with_no_number_is_graded_with_no_score() {
        let col = json!({"id": "_1_1", "name": "X"});
        let row = json!({"columnId": "_1_1", "status": "Graded", "text": "Pass"});
        let f = column_to_fields(&col, Some(&row), &chicago());
        assert_eq!((f.status, f.score), (Status::Graded, None));
    }

    /// A v2 gradebook row (`v2/courses/{id}/gradebook/users/{user_id}`) in the shape the live check
    /// saw: no top-level `score`, the student's number under `displayGrade`. Invented data.
    fn v2_row(display_grade: Value) -> Value {
        json!({"columnId": "_9_1", "userId": "_77_1", "status": "Graded", "exempt": false,
               "displayGrade": display_grade})
    }

    fn v2_fields(display_grade: Value) -> GradeFields {
        let col = json!({"id": "_9_1", "name": "XX-101 Quiz", "score": {"possible": 40.0}});
        column_to_fields(&col, Some(&v2_row(display_grade)), &chicago())
    }

    #[test]
    fn a_v2_score_scale_row_takes_display_grade_score() {
        let f = v2_fields(json!({"scaleType": "Score", "score": 31.5, "possible": 40.0}));
        assert_eq!((f.status, f.score, f.possible), (Status::Graded, Some(31.5), Some(40.0)));
    }

    /// Percent's and Tabular's `displayGrade.score` has never been compared with the column's
    /// points, so neither is taken as points: the row stays graded with no number (spec §6).
    #[test]
    fn a_v2_percent_row_is_graded_with_no_score_until_its_unit_is_confirmed() {
        let f = v2_fields(json!({"scaleType": "Percent", "score": 85.0, "possible": 100.0}));
        assert_eq!((f.status, f.score, f.possible), (Status::Graded, None, Some(40.0)));
    }

    #[test]
    fn a_v2_complete_incomplete_row_takes_display_grade_score() {
        let f = v2_fields(json!({"scaleType": "CompleteIncomplete", "score": 40.0, "possible": 40.0, "text": "Complete"}));
        assert_eq!((f.status, f.score), (Status::Graded, Some(40.0)));
    }

    #[test]
    fn a_v2_tabular_row_is_graded_with_no_score_until_its_unit_is_confirmed() {
        let f = v2_fields(json!({"scaleType": "Tabular", "score": 36.0, "possible": 40.0, "text": "B"}));
        assert_eq!((f.status, f.score), (Status::Graded, None));
    }

    #[test]
    fn a_v2_row_needing_grading_keeps_its_status_and_takes_no_auto_score() {
        // A test with manual questions: auto-scored 12 of 40, the instructor has not finished.
        let col = json!({"id": "_9_1", "name": "XX-101 Quiz", "score": {"possible": 40.0}});
        let mut row = v2_row(json!({"scaleType": "Score", "score": 12.0, "possible": 40.0}));
        row["status"] = json!("NeedsGrading");
        let f = column_to_fields(&col, Some(&row), &chicago());
        assert_eq!((f.status, f.score), (Status::NeedsGrading, None));
    }

    #[test]
    fn a_v2_row_in_progress_takes_no_display_grade_score() {
        let col = json!({"id": "_9_1", "name": "XX-101 Quiz", "score": {"possible": 40.0}});
        let mut row = v2_row(json!({"scaleType": "CompleteIncomplete", "score": 0.0, "possible": 40.0}));
        row["status"] = json!("InProgress");
        let f = column_to_fields(&col, Some(&row), &chicago());
        assert_eq!((f.status, f.score), (Status::InProgress, None));
    }

    #[test]
    fn a_v2_row_with_no_status_takes_display_grade_score() {
        let col = json!({"id": "_9_1", "name": "XX-101 Quiz", "score": {"possible": 40.0}});
        let mut row = v2_row(json!({"scaleType": "Score", "score": 31.5, "possible": 40.0}));
        row.as_object_mut().unwrap().remove("status");
        let f = column_to_fields(&col, Some(&row), &chicago());
        assert_eq!((f.status, f.score), (Status::Graded, Some(31.5)));
    }

    #[test]
    fn a_top_level_override_still_wins_over_needs_grading_on_a_v2_row() {
        let col = json!({"id": "_9_1", "name": "XX-101 Quiz", "score": {"possible": 40.0}});
        let mut row = v2_row(json!({"scaleType": "Score", "score": 12.0, "possible": 40.0}));
        row["status"] = json!("NeedsGrading");
        row["score"] = json!(30.0);
        let f = column_to_fields(&col, Some(&row), &chicago());
        assert_eq!((f.status, f.score), (Status::Graded, Some(30.0)));
    }

    #[test]
    fn a_v2_text_row_has_no_score() {
        let f = v2_fields(json!({"scaleType": "Text", "text": "Well argued"}));
        assert_eq!((f.status, f.score), (Status::Graded, None));
    }

    #[test]
    fn a_top_level_score_override_wins_over_display_grade() {
        let col = json!({"id": "_9_1", "name": "XX-101 Quiz", "score": {"possible": 40.0}});
        let mut row = v2_row(json!({"scaleType": "Score", "score": 31.5, "possible": 40.0}));
        row["score"] = json!(38.0);
        let f = column_to_fields(&col, Some(&row), &chicago());
        assert_eq!((f.status, f.score), (Status::Graded, Some(38.0)));
    }

    #[test]
    fn a_row_with_no_number_and_an_unknown_or_absent_status_is_in_progress() {
        let col = json!({"id": "_1_1", "name": "X"});
        let unknown = json!({"columnId": "_1_1", "status": "Mystery"});
        assert_eq!(column_to_fields(&col, Some(&unknown), &chicago()).status, Status::InProgress);
        let absent = json!({"columnId": "_1_1"});
        assert_eq!(column_to_fields(&col, Some(&absent), &chicago()).status, Status::InProgress);
    }

    #[test]
    fn the_external_grade_column_is_the_overall() {
        let b = bundle();
        let f = fields_of(&b.courses[0], "_8110007_1");
        assert_eq!((f.kind, f.status, f.score, f.possible), (Kind::Overall, Status::Graded, Some(88.25), Some(100.0)));
        assert_eq!(f.due, None, "a calculated column has no due");
    }

    #[test]
    fn a_column_with_no_possible_omits_it_and_include_in_calculations_false_is_not_counted() {
        let b = bundle();
        let part = fields_of(&b.courses[2], "_8330003_1");
        assert_eq!((part.possible, part.score, part.status), (None, Some(5.0), Status::Graded));
        assert_eq!(part.due, None);
        let practice = fields_of(&b.courses[0], "_8110006_1");
        assert!(!practice.counts);
        assert_eq!(practice.due, None);
    }

    #[test]
    fn due_moves_into_the_vaults_zone_and_a_bad_due_is_absent() {
        let col = |due: &str| json!({"id": "_1_1", "name": "X", "grading": {"due": due}});
        let f = |due: &str, tz: &TimeZone| column_to_fields(&col(due), None, tz).due;
        assert_eq!(f("2026-09-30T20:00:00.000Z", &chicago()).as_deref(), Some("2026-09-30T15:00"));
        assert_eq!(f("2026-09-30T20:00:00.000Z", &TimeZone::UTC).as_deref(), Some("2026-09-30T20:00"));
        assert_eq!(f("2026-01-15T05:30:00Z", &TimeZone::get("Asia/Tokyo").unwrap()).as_deref(), Some("2026-01-15T14:30"));
        assert_eq!(f("not a date", &chicago()), None);
    }

    #[test]
    fn a_column_missing_its_include_flag_counts() {
        assert!(column_to_fields(&json!({"id": "_1_1", "name": "X"}), None, &chicago()).counts);
    }

    #[test]
    fn category_title_names_the_column_category_or_nothing() {
        let b = bundle();
        let c = &b.courses[0];
        let hw = c.columns.iter().find(|x| x["id"] == "_8110001_1").unwrap();
        assert_eq!(category_title(hw, c.categories.as_deref()).as_deref(), Some("Homework"));
        let overall = c.columns.iter().find(|x| x["id"] == "_8110007_1").unwrap();
        assert_eq!(category_title(overall, c.categories.as_deref()), None, "no gradebookCategoryId");
        assert_eq!(category_title(hw, None), None, "a refused list drops the grouping");
        let unknown = json!({"id": "_1_1", "gradebookCategoryId": "_nope_1"});
        assert_eq!(category_title(&unknown, c.categories.as_deref()), None);
    }

    // ---- note_path ----

    #[test]
    fn note_path_slugs_the_column_id() {
        assert_eq!(note_path("cs-100", "_4686399_1"), "grades/cs-100-4686399-1.md");
    }

    #[test]
    fn a_hostile_column_id_stays_inside_grades() {
        for hostile in ["../x", "a b/../../etc", "..\\x", "_1_1\n", "\u{202e}evil", "", "///"] {
            let p = note_path("cs-100", hostile);
            let name = p.strip_prefix("grades/").expect("under grades/");
            assert!(name.ends_with(".md"), "{p}");
            let stem = name.strip_suffix(".md").unwrap();
            assert!(!stem.is_empty() && stem.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "{p}");
        }
        assert_eq!(note_path("cs-100", "../x"), "grades/cs-100-x.md");
        let long = "9".repeat(300);
        let p = note_path("cs-100", &long);
        assert!(p.len() <= 140, "bounded: {}", p.len());
        assert!(p.starts_with("grades/cs-100-999"));
        let hostile_course = note_path("../../tasks/x y", "_1_1");
        assert!(hostile_course.starts_with("grades/") && !hostile_course[7..].contains('/'), "{hostile_course}");
        assert!(note_path(&"c".repeat(300), "_1_1").len() <= 140);
    }

    // ---- letter ----

    #[test]
    fn every_boundary_of_g3_on_both_sides() {
        let m = |c: char| format!("{c}{MINUS}");
        let s = |t: &str| t.to_string();
        let edges: [(f64, String, f64, String); 11] = [
            (93.0, s("A"), 92.999, m('A')),
            (90.0, m('A'), 89.999, s("B+")),
            (87.0, s("B+"), 86.999, s("B")),
            (83.0, s("B"), 82.999, m('B')),
            (80.0, m('B'), 79.999, s("C+")),
            (77.0, s("C+"), 76.999, s("C")),
            (73.0, s("C"), 72.999, m('C')),
            (70.0, m('C'), 69.999, s("D+")),
            (67.0, s("D+"), 66.999, s("D")),
            (63.0, s("D"), 62.999, m('D')),
            (60.0, m('D'), 59.999, s("F")),
        ];
        for (at, at_letter, below, below_letter) in edges {
            assert_eq!(letter(at), at_letter, "at {at}");
            assert_eq!(letter(below), below_letter, "at {below}");
        }
        assert_eq!(letter(100.0), "A");
        assert_eq!(letter(112.5), "A", "extra credit is still an A");
        assert_eq!(letter(0.0), "F");
        assert_eq!(letter(-3.0), "F");
    }

    // ---- course_grade ----

    #[test]
    fn basis_overall_when_the_overall_note_is_scored_and_it_still_carries_points_so_far() {
        let notes = [
            note(Kind::Overall, Some(88.25), Some(100.0), Status::Graded),
            note(Kind::Item, Some(18.0), Some(20.0), Status::Graded),
            note(Kind::Item, Some(7.0), Some(10.0), Status::Graded),
        ];
        let s = course_grade(&notes);
        assert_eq!(s.basis, Basis::Overall);
        assert_eq!(s.pct, Some(88.25));
        assert_eq!(s.letter, Some("B+"));
        assert_eq!(s.family, Some('B'));
        assert_eq!((s.earned, s.possible), (25.0, 30.0), "points so far, whatever the basis");
        assert_eq!((s.graded, s.items, s.pending), (2, 2, 0));
    }

    #[test]
    fn basis_points_is_earned_over_possible_on_counted_graded_items() {
        let mut uncounted = note(Kind::Item, Some(0.0), Some(50.0), Status::Graded);
        uncounted.counts = false;
        let notes = [
            note(Kind::Item, Some(18.0), Some(20.0), Status::Graded),
            note(Kind::Item, Some(45.0), Some(50.0), Status::Graded),
            note(Kind::Item, None, Some(100.0), Status::InProgress),
            note(Kind::Item, None, Some(20.0), Status::NeedsGrading),
            note(Kind::Item, None, Some(10.0), Status::NotSubmitted),
            uncounted,
        ];
        let s = course_grade(&notes);
        assert_eq!(s.basis, Basis::Points);
        assert_eq!((s.earned, s.possible), (63.0, 70.0));
        assert_eq!(s.pct, Some(90.0));
        assert_eq!((s.letter, s.family), (Some("A\u{2212}"), Some('A')));
        assert_eq!((s.graded, s.items, s.pending), (3, 6, 3));
    }

    #[test]
    fn exempt_uncounted_removed_and_possible_zero_never_enter_points() {
        let mut uncounted = note(Kind::Item, Some(10.0), Some(10.0), Status::Graded);
        uncounted.counts = false;
        let notes = [
            note(Kind::Item, Some(8.0), Some(10.0), Status::Graded),
            // each of these carries a score, so only the filter keeps it out
            note(Kind::Item, Some(10.0), Some(10.0), Status::Exempt),
            note(Kind::Item, Some(10.0), Some(10.0), Status::Removed),
            note(Kind::Item, Some(5.0), Some(0.0), Status::Graded),
            note(Kind::Item, Some(5.0), None, Status::Graded),
            uncounted,
        ];
        let s = course_grade(&notes);
        assert_eq!((s.earned, s.possible, s.pct), (8.0, 10.0, Some(80.0)));
        assert_eq!(s.items, 5, "a removed column is not an item any more");
    }

    #[test]
    fn an_overall_that_cannot_stand_falls_back_to_points() {
        let item = note(Kind::Item, Some(9.0), Some(10.0), Status::Graded);
        for overall in [
            note(Kind::Overall, None, Some(100.0), Status::InProgress),
            note(Kind::Overall, Some(80.0), None, Status::Graded),
            note(Kind::Overall, Some(80.0), Some(0.0), Status::Graded),
            note(Kind::Overall, Some(80.0), Some(100.0), Status::Removed),
            note(Kind::Overall, Some(80.0), Some(100.0), Status::Exempt),
        ] {
            let s = course_grade(&[overall.clone(), item.clone()]);
            assert_eq!((s.basis, s.pct), (Basis::Points, Some(90.0)), "{overall:?}");
        }
    }

    #[test]
    fn basis_none_when_nothing_is_graded() {
        let s = course_grade(&[note(Kind::Item, None, Some(10.0), Status::NotSubmitted)]);
        assert_eq!((s.basis, s.pct, s.letter, s.family), (Basis::None, None, None, None));
        assert_eq!((s.earned, s.possible, s.graded, s.items, s.pending), (0.0, 0.0, 0, 1, 1));
        let empty = course_grade(&[]);
        assert_eq!((empty.basis, empty.items), (Basis::None, 0));
    }

    #[test]
    fn the_fixtures_first_course_reads_as_overall_88_25() {
        let b = bundle();
        let c = &b.courses[0];
        let notes: Vec<GradeNote> = c
            .columns
            .iter()
            .map(|col| {
                let f = column_to_fields(col, row_for(c, col["id"].as_str().unwrap()), &chicago());
                GradeNote { kind: f.kind, score: f.score, possible: f.possible, status: f.status, counts: f.counts, category: f.category, due: f.due }
            })
            .collect();
        let s = course_grade(&notes);
        assert_eq!((s.basis, s.pct), (Basis::Overall, Some(88.25)));
        // Homework 1 (18/20) counts; the uncounted practice quiz (7/10) and the exempt quiz do not
        assert_eq!((s.earned, s.possible), (18.0, 20.0));
    }

    #[test]
    fn status_and_kind_round_trip_through_their_words() {
        for s in [Status::Graded, Status::NeedsGrading, Status::InProgress, Status::NotSubmitted, Status::Exempt, Status::Removed] {
            assert_eq!(Status::parse(s.as_str()), Some(s));
        }
        assert_eq!(Status::parse("done"), None);
        assert_eq!(Kind::parse("overall"), Some(Kind::Overall));
        assert_eq!(Kind::parse(Kind::Item.as_str()), Some(Kind::Item));
        assert_eq!(Kind::parse("x"), None);
    }

    // ---- reach: "Needed on the rest" (v0.4.3 note, D2) ----

    /// The vault-local wall clock the reach tests read as now: noon on 2026-10-01.
    fn now() -> jiff::civil::DateTime {
        jiff::civil::date(2026, 10, 1).at(12, 0, 0, 0)
    }

    fn item(score: Option<f64>, possible: f64, status: Status, due: Option<&str>, category: Option<&str>) -> GradeNote {
        GradeNote {
            kind: Kind::Item,
            score,
            possible: Some(possible),
            status,
            counts: true,
            category: category.map(str::to_string),
            due: due.map(str::to_string),
        }
    }

    fn reach_of(notes: &[GradeNote]) -> Option<Reach> {
        reach(notes, course_grade(notes).basis, now())
    }

    fn needs(r: &Reach) -> Vec<(&'static str, f64)> {
        r.letters.iter().map(|n| (n.letter, n.need)).collect()
    }

    #[test]
    fn worked_example_1_lists_the_four_letters_within_reach() {
        // E 80, P 100, R 100: the need is 2f - 80, so A (93) needs 106 and is not listed.
        let notes = [
            item(Some(80.0), 100.0, Status::Graded, Some("2026-09-20T23:59"), None),
            item(None, 100.0, Status::NotSubmitted, None, None),
        ];
        let r = reach_of(&notes).expect("a points course with work left has a reach");
        assert_eq!(needs(&r), [("A\u{2212}", 100.0), ("B+", 94.0), ("B", 86.0), ("B\u{2212}", 80.0)]);
        assert_eq!((r.remaining, r.missed, r.secured), (1, 0, None));
    }

    #[test]
    fn worked_example_2_counts_a_missed_item_as_zero_never_as_left() {
        // 80 of 100 graded, 20 missed (due yesterday), 80 not yet due: P 120, R 80, need 2.5f - 100.
        let notes = [
            item(Some(80.0), 100.0, Status::Graded, None, None),
            item(None, 20.0, Status::NotSubmitted, Some("2026-09-30T23:59"), None),
            item(None, 80.0, Status::NotSubmitted, Some("2026-10-02T23:59"), None),
        ];
        let r = reach_of(&notes).unwrap();
        assert_eq!(needs(&r), [("B\u{2212}", 100.0), ("C+", 92.5), ("C", 82.5), ("C\u{2212}", 75.0)]);
        assert_eq!((r.remaining, r.missed), (1, 1));
        // The same item due tomorrow is left, not missed: B+ then reads 94.0.
        let mut later = notes.clone();
        later[1].due = Some("2026-10-02T09:00".into());
        let r = reach_of(&later).unwrap();
        assert_eq!((r.remaining, r.missed), (2, 0));
        assert_eq!(needs(&r)[1], ("B+", 94.0));
    }

    #[test]
    fn turned_in_work_is_left_and_a_due_that_does_not_read_is_not_yet_due() {
        let notes = [
            item(Some(80.0), 100.0, Status::Graded, None, None),
            item(None, 30.0, Status::NeedsGrading, Some("2026-09-01T23:59"), None),
            item(None, 30.0, Status::InProgress, Some("2026-09-01T23:59"), None),
            item(None, 40.0, Status::NotSubmitted, Some("not a date"), None),
        ];
        let r = reach_of(&notes).unwrap();
        assert_eq!((r.remaining, r.missed), (3, 0));
        assert_eq!(needs(&r)[0], ("A\u{2212}", 100.0));
    }

    #[test]
    fn exempt_removed_uncounted_and_worthless_items_are_never_left() {
        let mut uncounted = item(None, 50.0, Status::NotSubmitted, None, None);
        uncounted.counts = false;
        let notes = [
            item(Some(80.0), 100.0, Status::Graded, None, None),
            item(None, 100.0, Status::NotSubmitted, None, None),
            item(None, 50.0, Status::Exempt, None, None),
            item(None, 50.0, Status::Removed, None, None),
            item(None, 0.0, Status::NotSubmitted, None, None),
            uncounted,
        ];
        let r = reach_of(&notes).unwrap();
        assert_eq!(r.remaining, 1);
        assert_eq!(needs(&r)[1], ("B+", 94.0));
    }

    #[test]
    fn secured_names_the_highest_letter_whose_need_is_zero_or_less() {
        // E 90, P 100, R 10: the need is (1.1f - 90) x 10; B- (80) needs -20.
        let notes = [
            item(Some(90.0), 100.0, Status::Graded, None, None),
            item(None, 10.0, Status::InProgress, None, None),
        ];
        let r = reach_of(&notes).unwrap();
        assert_eq!(needs(&r), [("A\u{2212}", 90.0), ("B+", 57.0), ("B", 13.0)]);
        assert_eq!(r.secured, Some("B\u{2212}"));
    }

    #[test]
    fn a_need_that_rounds_to_zero_is_not_secured() {
        // E 91.296, P 100, R 10: B (83) needs 0.04, which shows as 0.0 but is not secured; a zero
        // on the rest gives 91.296 / 110 = 82.996%, a B-.
        let notes = [
            item(Some(91.296), 100.0, Status::Graded, None, None),
            item(None, 10.0, Status::InProgress, None, None),
        ];
        let r = reach_of(&notes).unwrap();
        assert_eq!(r.secured, Some("B\u{2212}"));
        assert_eq!(needs(&r), [("A\u{2212}", 77.0), ("B+", 44.0), ("B", 0.0)]);
    }

    #[test]
    fn no_reach_off_basis_points_with_nothing_graded_or_with_nothing_left() {
        let left = item(None, 100.0, Status::NotSubmitted, None, None);
        let graded = item(Some(80.0), 100.0, Status::Graded, None, None);
        let overall = GradeNote { kind: Kind::Overall, ..item(Some(85.0), 100.0, Status::Graded, None, None) };
        assert_eq!(reach_of(&[overall, graded.clone(), left.clone()]), None, "basis overall");
        assert_eq!(reach_of(std::slice::from_ref(&left)), None, "basis none: nothing graded");
        assert_eq!(reach_of(std::slice::from_ref(&graded)), None, "nothing left");
        let missed_only = item(None, 20.0, Status::NotSubmitted, Some("2026-09-01T23:59"), None);
        assert_eq!(reach_of(&[graded, missed_only]), None, "a missed item is not left");
    }

    // ---- category averages (v0.4.3 note, D3) ----

    #[test]
    fn category_averages_are_unweighted_points_over_graded_counting_items() {
        let mut uncounted = item(Some(0.0), 10.0, Status::Graded, None, Some("Quizzes"));
        uncounted.counts = false;
        let mut practice = item(Some(7.0), 10.0, Status::Graded, None, Some("Practice"));
        practice.counts = false;
        let notes = [
            practice,
            item(Some(8.0), 10.0, Status::Graded, None, Some("Quizzes")),
            item(Some(9.0), 10.0, Status::Graded, None, Some("Quizzes")),
            uncounted,
            item(None, 10.0, Status::Exempt, None, Some("Quizzes")),
            item(None, 20.0, Status::NotSubmitted, Some("2026-09-01T23:59"), Some("Homework")),
            item(None, 30.0, Status::NeedsGrading, None, Some("Labs")),
            item(Some(5.0), 5.0, Status::Graded, None, None),
            item(Some(5.0), 5.0, Status::Removed, None, Some("Gone")),
        ];
        let got: Vec<(String, f64, f64, Option<f64>)> =
            category_averages(&notes).into_iter().map(|c| (c.category, c.earned, c.possible, c.pct)).collect();
        assert_eq!(
            got,
            [
                ("Homework".to_string(), 0.0, 0.0, None),
                ("Labs".to_string(), 0.0, 0.0, None),
                ("Quizzes".to_string(), 17.0, 20.0, Some(85.0)),
            ],
            "a missed item is in no average; no category, removed and uncounted items are left out, \
             and a category whose items all do not count has no row"
        );
    }

    /// A scratch vault with two made-up courses: `aa` with nothing left and no categories, `bb`
    /// with a graded exam, a missed item due before [`now`] and an item not yet due.
    fn reach_vault() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("knowlu-grades-reach-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let put = |rel: &str, text: &str| {
            let path = dir.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        put("courses/aa.md", "---\nid: crs_0000000001\ntype: course\ntitle: Course A\n---\n");
        put("courses/bb.md", "---\nid: crs_0000000002\ntype: course\ntitle: Course B\n---\n");
        let note = |name: &str, course: &str, fields: &str| {
            put(&format!("grades/{name}.md"), &format!("---\nid: grade_0000000000\ntype: grade\ncourse: {course}\nsource: blackboard\nkind: item\ncounts: true\n{fields}---\n"));
        };
        note("aa-1", "aa", "title: One\npossible: 10\nscore: 9\nstatus: graded\n");
        note("bb-1", "bb", "title: Exam\npossible: 100\nscore: 80\nstatus: graded\ncategory: Exams\n");
        note("bb-2", "bb", "title: Missed\npossible: 20\nstatus: not-submitted\ndue: 2026-09-30T23:59\n");
        note("bb-3", "bb", "title: Final\npossible: 80\nstatus: not-submitted\ndue: 2026-10-02T23:59\n");
        dir
    }

    #[test]
    fn course_grades_carries_reach_and_categories_from_now_and_leaves_them_out_when_none() {
        let vault = reach_vault();
        let rows = serde_json::to_value(course_grades(&vault, now())).unwrap();
        let _ = std::fs::remove_dir_all(&vault);
        let (aa, bb) = (&rows[0], &rows[1]);
        assert!(aa.get("reach").is_none() && aa.get("categories").is_none(), "{aa}");
        assert_eq!(bb["reach"]["remaining"], 1);
        assert_eq!(bb["reach"]["missed"], 1, "due before now, not turned in");
        assert_eq!(bb["reach"]["letters"][0], json!({"letter": "B\u{2212}", "need": 100.0}));
        assert!(bb["reach"].get("secured").is_none(), "no letter secured, no key");
        assert_eq!(bb["categories"], json!([{"category": "Exams", "earned": 80.0, "possible": 100.0, "pct": 80.0}]));
        assert_eq!(bb["pct"], 80.0, "the ring still counts graded items only");
    }

    #[test]
    fn the_pure_half_reads_no_files_and_opens_no_sockets() {
        let src = include_str!("grades.rs");
        let code = &src[..src.find(APPLY_MARKER).unwrap()];
        for banned in ["std::fs", "std::net", "ureq", "std::process"] {
            assert!(!code.contains(banned), "{banned}");
        }
    }
}
