//! When a class ends, and what happens at the end of a term (v0.4.6, spec
//! `docs/specs/2026-12-01-new-semester-core-design.md`): D1 (a class's end date and the term's
//! state), D2.1 (a new class's `term:` label), D4 (the `term-end` card, its settlement, and
//! ending and restoring a class's meetings) and D6.1 to D6.3 (the `term-leftovers` card and its
//! settlement). Built in C1 and C3 of the plan `docs/plans/2026-12-02-v046-new-semester-core-plan.md`.
//!
//! D1.5: everything here reads `courses/`, the confirmed commitments `commitments::load` returns,
//! `tasks/` and, for [`end_bound`] alone, the journal. Nothing reads
//! `state/calendar-series.json`, the clock (every function takes `today`), the network or a model.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use jiff::civil::Date;
use serde_yaml_ng::Mapping;

use crate::commitments::{self, Codes, Commitment, Commitments, Field};
use crate::journal::Journal;
use crate::models::split_frontmatter;
use crate::pystr;
use crate::write::{write_literals, WriteContext, WriteError, WriteOpts};
use crate::yamlemit::Node;

/// The actor that ends a class and its meetings (D4.5).
pub const ACTOR: &str = "agent:knowlu.term";
/// The actor that gives an ended meeting its old `until:` back (D4.7).
pub const RESTORE_ACTOR: &str = "agent:knowlu.term.restore";
/// The term-end card's kind (D4.1).
pub const END_KIND: &str = "term-end";
/// The leftovers card's kind (D6.1).
pub const LEFTOVERS_KIND: &str = "term-leftovers";

/// One readable `courses/*.md` note. `slug` is read as `active_courses` reads it (`slug:`, else
/// the file stem); `title` is `title:`, else `name:`, else the slug; `status` is the trimmed
/// `status:` text, empty when absent; `term` and `ends` are absent when the note has none (D2.3) or
/// when `ends:` is not a date. `claims` are the compact codes the note claims on the code table
/// (`commitments::class_claims`), which D1.1's "which meetings belong to a class" reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassNote {
    pub id: String,
    pub rel_path: String,
    pub slug: String,
    pub title: String,
    pub code: Option<String>,
    pub status: String,
    pub term: Option<String>,
    pub ends: Option<Date>,
    pub claims: Vec<String>,
}

impl ClassNote {
    /// A current class: `status:` absent or `active` (`commitments::active_courses`).
    pub fn is_current(&self) -> bool {
        self.status.is_empty() || self.status == "active"
    }

    /// An ended class: `status: archived`, the one word (spec §2). A class with any other status
    /// (`dropped`, or `Active` typed by hand) is neither current nor ended, and nothing here ends
    /// its meetings, offers its tasks or moves its lines.
    pub fn is_ended(&self) -> bool {
        self.status == "archived"
    }
}

/// A dated class with its end date (D1.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatedClass {
    pub class: ClassNote,
    pub ends: Date,
}

/// The open task that holds a class back (D1.4): its note `id:`, title and due day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldTask {
    pub id: String,
    pub title: String,
    pub due: Date,
}

/// A class past its end date that still has an open task due on `today` or later (D1.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldBack {
    pub class: ClassNote,
    pub ends: Date,
    pub task: HeldTask,
}

/// D1.4's split of the current classes on one day, each list in slug order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TermState {
    pub ended: Vec<DatedClass>,
    pub held_back: Vec<HeldBack>,
    pub running: Vec<DatedClass>,
    pub undated: Vec<ClassNote>,
}

/// Every readable class note, in slug order (then path order). Each note is paired with its own
/// claim by file name (`commitments::class_claims_by_file`), never by position, so a note one read
/// sees and the other does not costs only that note's claims.
pub fn classes(vault: &Path) -> Vec<ClassNote> {
    classes_with(vault, commitments::class_claims_by_file(vault))
}

/// [`classes`] over claims already read, keyed by file name.
fn classes_with(vault: &Path, mut by_file: BTreeMap<String, commitments::ClassClaim>) -> Vec<ClassNote> {
    let dir = vault.join("courses");
    let Ok(entries) = std::fs::read_dir(&dir) else { return Vec::new() };
    let mut names: Vec<String> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| name.ends_with(".md"))
        .collect();
    names.sort();
    let mut out = Vec::new();
    for name in names {
        let Ok(text) = pystr::read_text(&dir.join(&name)) else { continue };
        let Ok((meta, _)) = split_frontmatter(&text) else { continue };
        let field = |key: &str| {
            commitments::field_text(&meta, key)
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
        };
        let slug = commitments::field_text(&meta, "slug")
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| name.trim_end_matches(".md").to_string());
        let title = commitments::field_text(&meta, "title")
            .or_else(|| commitments::field_text(&meta, "name"))
            .map(|t| commitments::single_line(&t).trim().to_string())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| slug.clone());
        let claims = by_file.remove(&name).filter(|c| c.slug == slug).map(|c| c.codes).unwrap_or_default();
        out.push(ClassNote {
            id: field("id").unwrap_or_default(),
            rel_path: format!("courses/{name}"),
            title,
            code: field("code"),
            status: field("status").unwrap_or_default(),
            term: field("term"),
            ends: field("ends").and_then(|t| t.parse::<Date>().ok()),
            claims,
            slug,
        });
    }
    out.sort_by(|a, b| (&a.slug, &a.rel_path).cmp(&(&b.slug, &b.rel_path)));
    out
}

/// The course a meeting names: its `course:`, or, with none, the code leading its title (the Q2-c
/// rule, as `commitments::covered_course_keys` reads it).
fn meeting_course(meeting: &Commitment) -> Option<String> {
    match meeting.course.as_deref().map(str::trim).filter(|c| !c.is_empty()) {
        Some(course) => Some(course.to_string()),
        None => commitments::to_code_exempt(&meeting.title, &BTreeSet::new()),
    }
}

/// D1.1: `course` names `class` when it is the class's own slug (D3.5 (a)), or, when it is no
/// class note's slug, a code `class` claims and no other class note, current or ended, claims.
fn names_class(course: &str, class: &ClassNote, all: &[ClassNote]) -> bool {
    if all.iter().any(|c| c.slug == course) {
        return class.slug == course;
    }
    let code = commitments::compact(course);
    !code.is_empty()
        && class.claims.contains(&code)
        && !all.iter().any(|c| c.rel_path != class.rel_path && c.claims.contains(&code))
}

/// D1.1's one rule for which confirmed `class` and `lab` meetings belong to `class`, in the set's
/// order. `all` is every class note ([`classes`]). The rule reads the notes' own claims, never the
/// code table: the table gives a shared code to one claimant, and a code two notes share must date
/// neither (D1.1, "Why no other class note"). `_codes` is kept for the plan's §3 interface.
pub fn meetings_of<'a>(
    class: &ClassNote,
    all: &[ClassNote],
    set: &'a Commitments,
    _codes: &Codes,
) -> Vec<&'a Commitment> {
    set.confirmed
        .iter()
        .filter(|m| m.kind == "class" || m.kind == "lab")
        .filter(|m| meeting_course(m).is_some_and(|course| names_class(&course, class, all)))
        .collect()
}

/// D1.1: the later of `ends:` and the latest `until:` among the class's meetings; `None` for an
/// undated class.
pub fn end_date(class: &ClassNote, all: &[ClassNote], set: &Commitments, codes: &Codes) -> Option<Date> {
    let until = meetings_of(class, all, set, codes).iter().filter_map(|m| m.until).max();
    class.ends.max(until)
}

/// D1.1's end bound: the class's end date; for an ended (`archived`) class with none, the
/// vault-local day its `status: archived` was last written, from the journal; else `None`.
pub fn end_bound(
    vault: &Path,
    class: &ClassNote,
    all: &[ClassNote],
    set: &Commitments,
    codes: &Codes,
    journal: &mut Journal,
) -> Option<Date> {
    if let Some(ends) = end_date(class, all, set, codes) {
        return Some(ends);
    }
    if class.status != "archived" || class.id.is_empty() {
        return None;
    }
    let zone = crate::cli::vault_zone(vault);
    let text = |v: Option<&serde_json::Value>| v.and_then(|v| v.as_str()).map(str::to_string);
    journal
        .records_for(&class.id, None)
        .iter()
        .filter(|r| {
            let new = r.get("new");
            match text(r.get("op")).as_deref() {
                Some("set") => {
                    text(r.get("field")).as_deref() == Some("status")
                        && text(new).as_deref().map(str::trim) == Some("archived")
                }
                Some("create") => {
                    text(new.and_then(|n| n.get("status"))).as_deref().map(str::trim) == Some("archived")
                }
                _ => false,
            }
        })
        .filter_map(|r| text(r.get("ts"))?.parse::<jiff::Timestamp>().ok())
        .map(|ts| ts.to_zoned(zone.clone()).date())
        .next_back()
}

/// D1.4: of the class's open tasks (`status: active`, read by `models::load_task_notes`) whose
/// `course:` names it and whose `due:` is on `today` or later, the one due last (the first in path
/// order on a tie). A task names a class when its course and the class's slug give one
/// `course_key`.
fn holding_task(class: &ClassNote, tasks: &[(crate::models::Task, serde_yaml_ng::Mapping)], codes: &Codes, today: Date) -> Option<HeldTask> {
    let key = commitments::course_key(&class.slug, codes);
    let mut best: Option<HeldTask> = None;
    for (task, meta) in tasks {
        let Some(course) = task.course.as_deref() else { continue };
        let Some(due) = task.due.map(|d| d.date()) else { continue };
        if due < today || commitments::course_key(course, codes) != key {
            continue;
        }
        if best.as_ref().is_none_or(|b| due > b.due) {
            best = Some(HeldTask {
                id: commitments::field_text(meta, "id").unwrap_or_default(),
                title: task.title.clone(),
                due,
            });
        }
    }
    best
}

/// D1.4 and D1.5: each current class on `today` is ended, held back, running or undated, each list
/// in slug order. Deterministic: the same vault on the same day gives the same answer.
pub fn state(vault: &Path, set: &Commitments, codes: &Codes, today: Date) -> TermState {
    let all = classes(vault);
    let tasks = crate::models::load_task_notes(&vault.join("tasks"), None);
    let mut out = TermState::default();
    for class in all.iter().filter(|c| c.is_current()) {
        match end_date(class, &all, set, codes) {
            None => out.undated.push(class.clone()),
            Some(ends) if ends >= today => out.running.push(DatedClass { class: class.clone(), ends }),
            Some(ends) => match holding_task(class, &tasks, codes, today) {
                Some(task) => out.held_back.push(HeldBack { class: class.clone(), ends, task }),
                None => out.ended.push(DatedClass { class: class.clone(), ends }),
            },
        }
    }
    out
}

/// A `term:` value of D2.1's `YYYY-MM` form; any other text is not a label this reads.
fn is_label(term: &str) -> bool {
    let b = term.as_bytes();
    b.len() == 7 && b[4] == b'-' && b.iter().enumerate().all(|(i, c)| i == 4 || c.is_ascii_digit())
}

/// D2.1: the `term:` label of a class note made on `today`. It is the newest label a current class
/// carries when every current class with that label is undated or not yet past its end date, and
/// `ends` (when known) is not after the latest end date among them; otherwise today's `YYYY-MM`.
pub fn label_for_new(vault: &Path, set: &Commitments, codes: &Codes, today: Date, ends: Option<Date>) -> String {
    let own = format!("{:04}-{:02}", today.year(), today.month());
    let all = classes(vault);
    let current = || all.iter().filter(|c| c.is_current());
    let Some(newest) = current().filter_map(|c| c.term.as_deref()).filter(|t| is_label(t)).max() else {
        return own;
    };
    let mut latest: Option<Date> = None;
    for class in current().filter(|c| c.term.as_deref() == Some(newest)) {
        if let Some(end) = end_date(class, &all, set, codes) {
            if end < today {
                return own;
            }
            latest = latest.max(Some(end));
        }
    }
    match (ends, latest) {
        (Some(new), Some(latest)) if new > latest => own,
        _ => newest.to_string(),
    }
}

// ---------------------------------------------------------------------------------------------
// C3: the two cards, their settlements, and the meeting passes (D4, D6.1 to D6.3).
// ---------------------------------------------------------------------------------------------

/// What [`run_passes`] did: cards filed (added to the run's pending line), withdrawn cards that
/// were `pending` on disk (taken back out of it), and the warnings for the `calendar` step.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Passes {
    pub filed: i64,
    pub withdrawn_pending: i64,
    pub warnings: Vec<String>,
}

/// How an approved term card settled (D4.4, D6.3).
#[derive(Debug, PartialEq, Eq)]
pub enum Settled {
    /// Carried out: the arm stamps the card `executed` and archives it.
    Executed { warnings: Vec<String> },
    /// Nothing written: the arm puts the card back to `pending` with this one warning.
    Returned(String),
}

/// The term-end card's title (D4.1).
const END_TITLE: &str = "These classes have ended";
/// The leftovers card's title (D6.1).
const LEFTOVERS_TITLE: &str = "Last term's leftovers";

/// File a term card (D4.1, D6.1): `type: approval`, `kind`, `title`, `status: pending`, the card's
/// own list on one line, `proposed_at`, `first_proposed_at`, `expires: null`, `snooze_until:
/// null`, `created_by: term` and the card's own `id:`, every line through
/// `commitments::front_matter`. The id is minted here, so the file is
/// `approvals/<kind>-<id>.md` and two computers' cards never share a path (D4.3). Written with
/// `write::create`, journal first, as [`ACTOR`] whatever `ctx` carries (its `via` and `run_id`
/// are kept). Refuses any kind but the two term kinds.
#[allow(clippy::too_many_arguments)]
pub fn file_card(
    vault: &Path,
    kind: &str,
    list: (&str, Vec<String>),
    title: &str,
    body: &str,
    today: Date,
    ctx: &WriteContext,
    journal: &mut Journal,
) -> Result<PathBuf, String> {
    if kind != END_KIND && kind != LEFTOVERS_KIND {
        return Err(format!("{kind}: not a term card kind, not filed"));
    }
    let id = crate::ids::new_id("appr");
    let (key, items) = list;
    let fields: Vec<(&str, Field)> = vec![
        ("type", Field::Scalar(Node::text("approval"))),
        ("kind", Field::Scalar(Node::text(kind))),
        ("title", Field::Scalar(Node::text(title))),
        ("status", Field::Scalar(Node::text("pending"))),
        (key, Field::Flow(serde_json::json!(items))),
        ("proposed_at", Field::Scalar(Node::Date(today))),
        ("first_proposed_at", Field::Scalar(Node::Date(today))),
        ("expires", Field::Scalar(Node::Null)),
        ("snooze_until", Field::Scalar(Node::Null)),
        ("created_by", Field::Scalar(Node::text("term"))),
        ("id", Field::Scalar(Node::text(&id))),
    ];
    let front = commitments::front_matter(&fields).map_err(|e| format!("card not filed ({title}): {e}"))?;
    let text = format!("---\n{front}---\n\n{body}");
    crate::write::create(vault, &format!("approvals/{kind}-{id}.md"), &text, &ctx.with_actor(ACTOR), journal, None)
        .map_err(|e| format!("card not filed ({title}): {e}"))
}

/// A meeting's vault-relative path, forward slashes.
fn rel_of(meeting: &Commitment) -> String {
    meeting.path.to_string_lossy().replace('\\', "/")
}

/// D4.4 step 2 and D4.6 for one meeting of an ended class: when it is still in play (no
/// `until:`, or one on or after `today`), write `until:` as the class's end date when that is
/// before `today`, else yesterday, unquoted, as [`ACTOR`]. Skipped when the student edited its
/// `until:` by hand, and skipped with a warning when the date would fall before its `from:`.
/// `Ok(true)` when it wrote.
#[allow(clippy::too_many_arguments)]
fn end_one(
    vault: &Path,
    meeting: &Commitment,
    ends: Option<Date>,
    today: Date,
    ctx: &WriteContext,
    journal: &mut Journal,
    warnings: &mut Vec<String>,
) -> Result<bool, WriteError> {
    if meeting.until.is_some_and(|until| until < today) {
        return Ok(false);
    }
    if !meeting.id.is_empty() && journal.human_edited(&meeting.id, "until").is_some() {
        return Ok(false);
    }
    let until = ends.filter(|d| *d < today).unwrap_or_else(|| today.yesterday().unwrap_or(today));
    let rel = rel_of(meeting);
    if meeting.from.is_some_and(|from| until < from) {
        warnings.push(format!("{rel}: not ended: its class ended {until}, before the meeting's first day"));
        return Ok(false);
    }
    let literal = [("until".to_string(), until.to_string())];
    let done = write_literals(vault, &rel, &literal, &ctx.with_actor(ACTOR), journal, &WriteOpts::default())?;
    Ok(!done.records.is_empty())
}

/// D4.6: end the meetings of every ended class, however it was ended (`only` limits the pass to
/// the given class ids; `classes::add` uses it). Idempotent: an ended meeting is no longer in
/// play. Returns warnings.
pub fn end_meetings(
    vault: &Path,
    set: &Commitments,
    codes: &Codes,
    today: Date,
    only: Option<&[String]>,
    ctx: &WriteContext,
    journal: &mut Journal,
) -> Vec<String> {
    end_meetings_counted(vault, set, codes, today, only, ctx, journal).0
}

/// [`end_meetings`], with the number of meetings it wrote.
fn end_meetings_counted(
    vault: &Path,
    set: &Commitments,
    codes: &Codes,
    today: Date,
    only: Option<&[String]>,
    ctx: &WriteContext,
    journal: &mut Journal,
) -> (Vec<String>, usize) {
    let all = classes(vault);
    let mut warnings = Vec::new();
    let mut wrote = 0;
    for class in all.iter().filter(|c| c.is_ended()).filter(|c| only.is_none_or(|ids| ids.contains(&c.id))) {
        let ends = end_date(class, &all, set, codes);
        for meeting in meetings_of(class, &all, set, codes) {
            match end_one(vault, meeting, ends, today, ctx, journal, &mut warnings) {
                Ok(true) => wrote += 1,
                Ok(false) => {}
                Err(e) => warnings.push(format!("{}: until not written ({e})", rel_of(meeting))),
            }
        }
    }
    (warnings, wrote)
}

/// D4.7: for each current class's meetings, when the latest `until` record in the journal, by any
/// actor, is a `set` by exactly [`ACTOR`], write its `old` value back (the date unquoted, or
/// `null`) as [`RESTORE_ACTOR`]. Returns warnings.
pub fn restore_meetings(vault: &Path, set: &Commitments, codes: &Codes, ctx: &WriteContext, journal: &mut Journal) -> Vec<String> {
    restore_counted(vault, set, codes, ctx, journal).0
}

/// [`restore_meetings`], with the number of meetings it wrote.
fn restore_counted(vault: &Path, set: &Commitments, codes: &Codes, ctx: &WriteContext, journal: &mut Journal) -> (Vec<String>, usize) {
    let all = classes(vault);
    let restorer = ctx.with_actor(RESTORE_ACTOR);
    let mut warnings = Vec::new();
    let mut wrote = 0;
    for class in all.iter().filter(|c| c.is_current()) {
        for meeting in meetings_of(class, &all, set, codes) {
            if meeting.id.is_empty() {
                continue;
            }
            let Some(last) = journal.records_for(&meeting.id, Some("until")).pop() else { continue };
            let text = |key: &str| last.get(key).and_then(serde_json::Value::as_str);
            if text("op") != Some("set") || text("actor") != Some(ACTOR) {
                continue;
            }
            let old = last.get("old").cloned().unwrap_or(serde_json::Value::Null);
            let literal = [("until".to_string(), crate::write::to_literal(&crate::yaml::from_json(&old)))];
            match write_literals(vault, &rel_of(meeting), &literal, &restorer, journal, &WriteOpts::default()) {
                Ok(done) if !done.records.is_empty() => wrote += 1,
                Ok(_) => {}
                Err(e) => warnings.push(format!("{}: until not restored ({e})", rel_of(meeting))),
            }
        }
    }
    (warnings, wrote)
}

/// A list field of a card (`classes:`, `tasks:`, `keep:`), or `None` when it is absent or not a
/// list.
fn list_field(meta: &Mapping, key: &str) -> Option<Vec<String>> {
    match crate::yaml::get(meta, key)? {
        serde_yaml_ng::Value::Sequence(items) => Some(items.iter().filter_map(crate::yaml::text).collect()),
        _ => None,
    }
}

/// One term card of a kind, in `approvals/` or `archive/`.
struct Card {
    name: String,
    rel: String,
    status: String,
    items: Vec<String>,
    archived: bool,
}

impl Card {
    /// Pending or snoozed in `approvals/`.
    fn is_open(&self) -> bool {
        !self.archived && matches!(self.status.as_str(), "pending" | "snoozed")
    }
}

/// Every card of `kind`, `approvals/` first, each folder in file-name order; `key` is its list.
fn cards(vault: &Path, kind: &str, key: &str) -> Vec<Card> {
    let mut out = Vec::new();
    for folder in ["approvals", "archive"] {
        let dir = vault.join(folder);
        if !dir.is_dir() {
            continue;
        }
        for path in crate::approvals::sorted_md(&dir) {
            let Ok(text) = pystr::read_text(&path) else { continue };
            let Ok((meta, _)) = split_frontmatter(&text) else { continue };
            let field = |k: &str| commitments::field_text(&meta, k).map(|t| t.trim().to_string()).unwrap_or_default();
            if field("type") != "approval" || field("kind") != kind {
                continue;
            }
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            out.push(Card {
                rel: format!("{folder}/{name}"),
                name,
                status: field("status"),
                items: list_field(&meta, key).unwrap_or_default(),
                archived: folder == "archive",
            });
        }
    }
    out
}

/// D4.2's and D6.2's withdrawal: an open card is stamped `superseded` and moved to `archive/` (as
/// `approvals::withdraw_stale` does) when `still` finds nothing of it in play, or when an open
/// card kept before it sorts first by file name (a twin). Returns whether a card stays open.
fn withdraw(
    vault: &Path,
    kind: &str,
    key: &str,
    still: impl Fn(&[String]) -> bool,
    ctx: &WriteContext,
    journal: &mut Journal,
    out: &mut Passes,
) -> bool {
    let actor = ctx.with_actor(ACTOR);
    let literal = [("status".to_string(), "superseded".to_string())];
    let mut kept = false;
    for card in cards(vault, kind, key).iter().filter(|c| c.is_open()) {
        if !kept && still(&card.items) {
            kept = true;
            continue;
        }
        let moved = write_literals(vault, &card.rel, &literal, &actor, journal, &WriteOpts::default())
            .and_then(|_| crate::write::delete(vault, &card.rel, &actor, journal));
        match moved {
            Ok(_) if card.status == "pending" => out.withdrawn_pending += 1,
            Ok(_) => {}
            Err(_) => {
                out.warnings.push(format!("transition failed: {}", card.name));
                kept = true;
            }
        }
    }
    kept
}

/// The day's budget still has room (D4.2 condition 4), recounted now as `cli.rs` recounts it.
fn has_room(vault: &Path, today: Date, budget: i64) -> bool {
    budget - crate::approvals::count_proposals_created(vault, today) > 0
}

/// `Dec 12`.
fn short(day: Date) -> String {
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    format!("{} {}", MONTHS[(day.month() - 1) as usize], day.day())
}

/// `A`, `A and B`, `A, B and C`.
fn and_list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// D4.1's body: the deck's line naming each class with its end date, then each held-back class
/// with the task holding it, then each undated current class (D1.3).
fn end_body(listed: &[&DatedClass], state: &TermState) -> String {
    let names: Vec<String> = listed.iter().map(|d| format!("{} ({})", d.class.title, short(d.ends))).collect();
    let (verb, them, their) = if names.len() == 1 { ("has", "it", "Its") } else { ("have", "them", "Their") };
    let mut paragraphs = vec![format!(
        "{} {verb} ended. Approve to move {them} under Not current. {their} open tasks stay until you review them.",
        and_list(&names)
    )];
    for held in &state.held_back {
        paragraphs.push(format!(
            "{} passed its end date ({}), but \"{}\" is due {}, so it stays current.",
            held.class.title,
            short(held.ends),
            commitments::single_line(&held.task.title),
            short(held.task.due)
        ));
    }
    for class in &state.undated {
        paragraphs.push(format!("{} has no end date. End it from its page if it is over.", class.title));
    }
    paragraphs.join("\n\n") + "\n"
}

/// D4.2: withdraw, then file the term-end card when all five conditions hold.
#[allow(clippy::too_many_arguments)]
fn file_end(
    vault: &Path,
    set: &Commitments,
    codes: &Codes,
    today: Date,
    budget: i64,
    first_day: bool,
    ctx: &WriteContext,
    journal: &mut Journal,
    out: &mut Passes,
) {
    let all = classes(vault);
    let current = |ids: &[String]| ids.iter().any(|id| all.iter().any(|c| !c.id.is_empty() && &c.id == id && c.is_current()));
    if withdraw(vault, END_KIND, "classes", current, ctx, journal, out) || first_day {
        return;
    }
    let state = state(vault, set, codes, today);
    let rejected: BTreeSet<String> = cards(vault, END_KIND, "classes")
        .into_iter()
        .filter(|c| c.archived && c.status == "rejected")
        .flat_map(|c| c.items)
        .collect();
    let listed: Vec<&DatedClass> = state
        .ended
        .iter()
        .filter(|d| !d.class.id.is_empty() && !rejected.contains(&d.class.id))
        .filter(|d| journal.human_edited(&d.class.id, "status").is_none())
        .collect();
    if listed.is_empty() || !has_room(vault, today, budget) {
        return;
    }
    let ids = listed.iter().map(|d| d.class.id.clone()).collect();
    match file_card(vault, END_KIND, ("classes", ids), END_TITLE, &end_body(&listed, &state), today, ctx, journal) {
        Ok(_) => out.filed += 1,
        Err(e) => out.warnings.push(e),
    }
}

/// An active task in `tasks/`, as the leftovers card reads it.
struct OpenTask {
    rel: String,
    id: String,
    title: String,
    course: Option<String>,
    due: Option<Date>,
}

/// Every `status: active` task in `tasks/`, in file-name order.
fn open_tasks(vault: &Path) -> Vec<OpenTask> {
    let dir = vault.join("tasks");
    if !dir.is_dir() {
        return Vec::new();
    }
    crate::approvals::sorted_md(&dir)
        .into_iter()
        .filter_map(|path| {
            let (task, meta) = crate::models::Task::from_file_with_meta(&path).ok()?;
            (task.status == "active").then(|| OpenTask {
                rel: crate::ids::rel(vault, &path),
                id: commitments::field_text(&meta, "id").map(|t| t.trim().to_string()).unwrap_or_default(),
                title: commitments::single_line(&task.title),
                course: task.course,
                due: task.due.map(|d| d.date()),
            })
        })
        .collect()
}

/// D6.1's body: how many tasks from which classes, then each task with its class and due date.
fn leftovers_body(picked: &[(&ClassNote, &OpenTask)]) -> String {
    let mut names: Vec<String> = Vec::new();
    for (class, _) in picked {
        if !names.contains(&class.title) {
            names.push(class.title.clone());
        }
    }
    let n = picked.len();
    let (noun, verb) = if n == 1 { ("task", "is") } else { ("tasks", "are") };
    let mut text = format!(
        "{n} {noun} from {} {verb} still open. Review them, and clear the ones you no longer need.\n\n",
        and_list(&names)
    );
    for (class, task) in picked {
        let due = task.due.map(|d| format!("due {}", short(d))).unwrap_or_else(|| "no due date".to_string());
        text.push_str(&format!("- {} ({}, {due})\n", task.title, class.title));
    }
    text
}

/// D6.2: withdraw, then file the leftovers card when all four conditions hold.
#[allow(clippy::too_many_arguments)]
fn file_leftovers(
    vault: &Path,
    set: &Commitments,
    codes: &Codes,
    today: Date,
    budget: i64,
    first_day: bool,
    ctx: &WriteContext,
    journal: &mut Journal,
    out: &mut Passes,
) {
    let tasks = open_tasks(vault);
    let active: BTreeSet<&str> = tasks.iter().map(|t| t.id.as_str()).filter(|id| !id.is_empty()).collect();
    let still = |ids: &[String]| ids.iter().any(|id| active.contains(id.as_str()));
    if withdraw(vault, LEFTOVERS_KIND, "tasks", still, ctx, journal, out) || first_day {
        return;
    }
    // Condition 2: a task on any card but a withdrawn one is never offered again.
    let offered: BTreeSet<String> = cards(vault, LEFTOVERS_KIND, "tasks")
        .into_iter()
        .filter(|c| c.status != "superseded")
        .flat_map(|c| c.items)
        .collect();
    let all = classes(vault);
    let mut picked: Vec<(&ClassNote, &OpenTask)> = Vec::new();
    for class in all.iter().filter(|c| c.is_ended()) {
        let bound = end_bound(vault, class, &all, set, codes, journal);
        let key = commitments::course_key(&class.slug, codes);
        for task in &tasks {
            if task.id.is_empty() || offered.contains(&task.id) || picked.iter().any(|(_, t)| t.id == task.id) {
                continue;
            }
            if !task.course.as_deref().is_some_and(|c| commitments::course_key(c, codes) == key) {
                continue;
            }
            let in_term = match (task.due, bound) {
                (None, _) => true,
                (Some(due), Some(bound)) => due <= bound,
                (Some(due), None) => due < today,
            };
            if in_term {
                picked.push((class, task));
            }
        }
    }
    if picked.is_empty() || !has_room(vault, today, budget) {
        return;
    }
    let ids = picked.iter().map(|(_, t)| t.id.clone()).collect();
    match file_card(vault, LEFTOVERS_KIND, ("tasks", ids), LEFTOVERS_TITLE, &leftovers_body(&picked), today, ctx, journal) {
        Ok(_) => out.filed += 1,
        Err(e) => out.warnings.push(e),
    }
}

/// The term passes `rank` runs ("Where the passes run"): [`end_meetings`], [`restore_meetings`],
/// then the term-end card's withdrawal and filing, then the leftovers card's. `budget` is the
/// day's `daily_approval_budget`, recounted before each filing. No card is filed on the vault's
/// first day. When a meeting pass wrote, the cards read the commitments as they now are.
#[allow(clippy::too_many_arguments)]
pub fn run_passes(
    vault: &Path,
    set: &Commitments,
    codes: &Codes,
    today: Date,
    budget: i64,
    ctx: &WriteContext,
    journal: &mut Journal,
) -> Passes {
    let mut out = Passes::default();
    let (warnings, ended) = end_meetings_counted(vault, set, codes, today, None, ctx, journal);
    out.warnings.extend(warnings);
    let (warnings, restored) = restore_counted(vault, set, codes, ctx, journal);
    out.warnings.extend(warnings);
    let fresh;
    let set = if ended + restored > 0 {
        fresh = commitments::load(vault);
        &fresh
    } else {
        set
    };
    let first_day = commitments::vault_day(vault, today) == 1;
    file_end(vault, set, codes, today, budget, first_day, ctx, journal, &mut out);
    file_leftovers(vault, set, codes, today, budget, first_day, ctx, journal, &mut out);
    out
}

/// D4.4: settle an approved term-end card, as [`ACTOR`]. Each listed class still current and
/// still ended (re-checked) gets `status: archived`, one line, unless the journal shows the
/// student set its status by hand (`human_edited`, as [`file_end`] reads it; D4.5): that class
/// and its meetings are left alone. Then the meetings of every listed class archived here or
/// found already ended are ended ([`end_one`]), which meetings belong being decided before the
/// first write. Always `Executed`, with any meeting warnings.
pub fn settle_end(vault: &Path, meta: &Mapping, today: Date, ctx: &WriteContext, journal: &mut Journal) -> Result<Settled, WriteError> {
    let listed = list_field(meta, "classes").unwrap_or_default();
    let set = commitments::load(vault);
    let (codes, _) = Codes::load(vault);
    let all = classes(vault);
    let state = state(vault, &set, &codes, today);
    let actor = ctx.with_actor(ACTOR);
    let mut archive: Vec<&ClassNote> = Vec::new();
    let mut meetings: Vec<(&Commitment, Option<Date>)> = Vec::new();
    for class in all.iter().filter(|c| !c.id.is_empty() && listed.contains(&c.id)) {
        if class.is_current() {
            if !state.ended.iter().any(|d| d.class.rel_path == class.rel_path) {
                continue;
            }
            // Judge once (D4.5): a status the student set by hand after the card was filed.
            if journal.human_edited(&class.id, "status").is_some() {
                continue;
            }
            archive.push(class);
        } else if !class.is_ended() {
            continue;
        }
        let ends = end_date(class, &all, &set, &codes);
        meetings.extend(meetings_of(class, &all, &set, &codes).into_iter().map(|m| (m, ends)));
    }
    let literal = [("status".to_string(), "archived".to_string())];
    for class in archive {
        write_literals(vault, &class.rel_path, &literal, &actor, journal, &WriteOpts::default())?;
    }
    let mut warnings = Vec::new();
    for (meeting, ends) in meetings {
        end_one(vault, meeting, ends, today, &actor, journal, &mut warnings)?;
    }
    Ok(Settled::Executed { warnings })
}

/// D6.3: settle an approved leftovers card, as [`ACTOR`]. With no `keep:` it is `Returned`. With
/// one, each listed task not kept, still in `tasks/` and still `status: active` is moved to
/// `archive/` with `write::delete`, one record each.
pub fn settle_leftovers(vault: &Path, meta: &Mapping, _today: Date, ctx: &WriteContext, journal: &mut Journal) -> Result<Settled, WriteError> {
    let Some(keep) = list_field(meta, "keep") else {
        return Ok(Settled::Returned("no answer yet: open the card and choose the tasks to keep".to_string()));
    };
    let listed = list_field(meta, "tasks").unwrap_or_default();
    let actor = ctx.with_actor(ACTOR);
    let open = open_tasks(vault);
    for id in listed.iter().filter(|id| !keep.contains(id)) {
        if let Some(task) = open.iter().find(|t| &t.id == id) {
            crate::write::delete(vault, &task.rel, &actor, journal)?;
        }
    }
    Ok(Settled::Executed { warnings: Vec::new() })
}

/// A card's vault-relative path and frontmatter.
fn read_card(vault: &Path, target: &str) -> Result<(String, Mapping), String> {
    let path = crate::ids::resolve_target(vault, target).map_err(|e| e.to_string())?;
    let rel = crate::ids::rel(vault, &path);
    let text = pystr::read_text(&path).map_err(|e| e.to_string())?;
    let (meta, _) = split_frontmatter(&text).map_err(|e| e.to_string())?;
    Ok((rel, meta))
}

/// `answer_leftovers`' engine check (D6.3): `target` is a `pending` term-leftovers card, or a
/// `snoozed` one whose `snooze_until` is `today` or earlier, as `commitments::check_answerable`
/// reads an ask. Reads only.
pub fn check_leftovers_answerable(vault: &Path, target: &str, today: Date) -> Result<(), String> {
    let (rel, meta) = read_card(vault, target)?;
    let field = |key: &str| commitments::field_text(&meta, key).unwrap_or_default();
    let woke = field("status") == "snoozed"
        && crate::approvals::as_date(crate::yaml::get(&meta, "snooze_until")).is_some_and(|d| d <= today);
    if field("type") == "approval" && field("kind") == LEFTOVERS_KIND && (field("status") == "pending" || woke) {
        Ok(())
    } else {
        Err(format!("{rel} is not a pending {LEFTOVERS_KIND} card"))
    }
}

/// D6.3: the one-line `keep:` literal for the kept task `ids`, in the card's own order. Refuses an
/// id that is not on the card's `tasks:`. Reads only.
pub fn keep_literal(vault: &Path, target: &str, ids: &[String]) -> Result<String, String> {
    let (rel, meta) = read_card(vault, target)?;
    if commitments::field_text(&meta, "kind").as_deref() != Some(LEFTOVERS_KIND) {
        return Err(format!("{rel} is not a {LEFTOVERS_KIND} card"));
    }
    let tasks = list_field(&meta, "tasks").unwrap_or_default();
    if let Some(stray) = ids.iter().find(|id| !tasks.contains(id)) {
        return Err(format!("{} is not on {rel}", commitments::single_line(stray)));
    }
    let kept: Vec<&String> = tasks.iter().filter(|t| ids.contains(t)).collect();
    Ok(crate::write::to_literal(&crate::yaml::from_json(&serde_json::json!(kept))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;
    use std::path::PathBuf;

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

    /// A made-up vault in the Chicago zone, with the four folders these functions read.
    fn vault(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("knowlu-term-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for folder in ["courses", "commitments", "tasks", "config"] {
            std::fs::create_dir_all(dir.join(folder)).unwrap();
        }
        std::fs::write(dir.join("config").join("ingest.yaml"), "timezone: America/Chicago\n").unwrap();
        Scratch(dir)
    }

    fn course(v: &Path, file: &str, front: &str) {
        let text = format!("---\n{front}---\n\nInvented for a test.\n");
        std::fs::write(v.join("courses").join(file), text).unwrap();
    }

    /// A confirmed meeting; `extra` holds its `course:` and `until:` lines, when it has them.
    fn meeting(v: &Path, file: &str, kind: &str, title: &str, extra: &str) {
        let text = format!(
            "---\ntype: commitment\nkind: {kind}\ntitle: \"{title}\"\nmeets: [{{days: [mon], start: \"09:00\", end: \"09:50\"}}]\n{extra}source_uid: \"test:{file}\"\nstatus: confirmed\n---\n\nInvented.\n"
        );
        std::fs::write(v.join("commitments").join(file), text).unwrap();
    }

    fn task(v: &Path, file: &str, id: &str, course: &str, due: &str, status: &str) {
        let text = format!(
            "---\nid: {id}\ntitle: \"Invented task {id}\"\nstatus: {status}\ncourse: {course}\ndue: {due}\neffort_hours: 1.0\n---\n"
        );
        std::fs::write(v.join("tasks").join(file), text).unwrap();
    }

    fn loaded(v: &Path) -> (Vec<ClassNote>, Commitments, Codes) {
        (classes(v), commitments::load(v), Codes::load(v).0)
    }

    fn by_slug<'a>(all: &'a [ClassNote], slug: &str) -> &'a ClassNote {
        all.iter().find(|c| c.slug == slug).unwrap_or_else(|| panic!("no class {slug} in {all:?}"))
    }

    fn slugs<T>(items: &[T], slug: impl Fn(&T) -> &str) -> Vec<String> {
        items.iter().map(|i| slug(i).to_string()).collect()
    }

    #[test]
    fn classes_reads_every_class_note_in_slug_order() {
        let v = vault("classes");
        course(&v, "b.md", "id: crs-b\ntitle: \"QX 101 - Invented Studies\"\nslug: qx-101\ncode: \"QX 101\"\nterm: 2027-01\nends: 2027-05-14\n");
        course(&v, "a.md", "id: crs-a\nname: \"Invented Seminar\"\nslug: zz-210\nstatus: archived\n");
        let all = classes(&v);
        assert_eq!(slugs(&all, |c| &c.slug), ["qx-101", "zz-210"]);
        let qx = by_slug(&all, "qx-101");
        assert_eq!(qx.id, "crs-b");
        assert_eq!(qx.rel_path, "courses/b.md");
        assert_eq!(qx.title, "QX 101 - Invented Studies");
        assert_eq!(qx.code.as_deref(), Some("QX 101"));
        assert_eq!((qx.term.as_deref(), qx.ends), (Some("2027-01"), Some(date(2027, 5, 14))));
        assert_eq!(qx.claims, ["QX101"]);
        assert!(qx.is_current());
        let zz = by_slug(&all, "zz-210");
        assert_eq!((zz.title.as_str(), zz.status.as_str(), zz.term.as_deref(), zz.ends), ("Invented Seminar", "archived", None, None));
        assert!(!zz.is_current());
    }

    #[test]
    fn a_note_missing_from_the_claims_read_costs_only_its_own_claims() {
        let v = vault("claims-by-file");
        course(&v, "aa-100.md", "title: \"AA 100\"\nslug: aa-100\n");
        course(&v, "qx-101.md", "title: \"QX 101\"\nslug: qx-101\n");
        course(&v, "zz-210.md", "title: \"ZZ 210\"\nslug: zz-210\n");
        // The claims read missed aa-100.md (a lock, or a note made between the two reads).
        let mut by_file = commitments::class_claims_by_file(&v);
        assert!(by_file.remove("aa-100.md").is_some());
        let all = classes_with(&v, by_file);
        assert_eq!(slugs(&all, |c| &c.slug), ["aa-100", "qx-101", "zz-210"]);
        assert!(by_slug(&all, "aa-100").claims.is_empty());
        assert_eq!(by_slug(&all, "qx-101").claims, ["QX101"]);
        assert_eq!(by_slug(&all, "zz-210").claims, ["ZZ210"]);
    }

    #[test]
    fn the_end_date_is_the_later_of_ends_and_the_latest_until() {
        let v = vault("end-date");
        course(&v, "qx-101.md", "title: \"QX 101\"\nslug: qx-101\nends: 2026-12-18\n");
        course(&v, "zz-210.md", "title: \"ZZ 210\"\nslug: zz-210\nends: 2026-12-01\n");
        // qx-101's meetings end before its `ends:`; zz-210's lab ends after it.
        meeting(&v, "qx-lec.md", "class", "Invented lecture", "course: qx-101\nuntil: 2026-12-09\n");
        meeting(&v, "zz-lec.md", "class", "Invented lecture", "course: \"ZZ 210\"\nuntil: 2026-12-04\n");
        meeting(&v, "zz-lab.md", "lab", "ZZ 210 Lab", "until: 2026-12-11\n");
        // A meeting with no `until:` adds nothing, and an office hour is not a class meeting.
        meeting(&v, "zz-open.md", "class", "Invented review", "course: zz-210\n");
        meeting(&v, "zz-oh.md", "office-hours", "ZZ 210 office hours", "course: zz-210\nuntil: 2027-01-30\n");
        let (all, set, codes) = loaded(&v);
        let qx = by_slug(&all, "qx-101");
        let zz = by_slug(&all, "zz-210");
        assert_eq!(end_date(qx, &all, &set, &codes), Some(date(2026, 12, 18)));
        assert_eq!(end_date(zz, &all, &set, &codes), Some(date(2026, 12, 11)));
        let zz_meetings: Vec<String> = meetings_of(zz, &all, &set, &codes)
            .iter()
            .map(|m| m.path.to_string_lossy().into_owned())
            .collect();
        assert_eq!(zz_meetings, ["commitments/zz-lab.md", "commitments/zz-lec.md", "commitments/zz-open.md"]);
    }

    #[test]
    fn an_undated_class_is_never_listed_and_a_series_file_dates_nothing() {
        let v = vault("undated");
        course(&v, "qx-101.md", "title: \"QX 101\"\nslug: qx-101\n");
        meeting(&v, "qx-lec.md", "class", "QX 101 Lecture", "course: qx-101\n");
        // Only the generated series file carries an end; D1.5 never reads it.
        std::fs::create_dir_all(v.join("state")).unwrap();
        std::fs::write(
            v.join("state").join("calendar-series.json"),
            "{\"series\": [{\"key\": \"x\", \"title\": \"QX 101 Lecture\", \"until\": \"2026-12-09\"}]}\n",
        )
        .unwrap();
        let (all, set, codes) = loaded(&v);
        assert_eq!(end_date(by_slug(&all, "qx-101"), &all, &set, &codes), None);
        let st = state(&v, &set, &codes, date(2027, 1, 20));
        assert!(st.ended.is_empty() && st.held_back.is_empty() && st.running.is_empty(), "{st:?}");
        assert_eq!(slugs(&st.undated, |c| &c.slug), ["qx-101"]);
    }

    #[test]
    fn each_class_ends_on_its_own_date() {
        let v = vault("own-dates");
        course(&v, "qx-101.md", "title: \"QX 101\"\nslug: qx-101\nends: 2026-12-12\n");
        course(&v, "zz-210.md", "title: \"ZZ 210\"\nslug: zz-210\nends: 2027-05-14\n");
        course(&v, "old.md", "title: \"WW 300\"\nslug: ww-300\nends: 2026-05-01\nstatus: archived\n");
        let (_, set, codes) = loaded(&v);
        let st = state(&v, &set, &codes, date(2026, 12, 13));
        assert_eq!(slugs(&st.ended, |d| &d.class.slug), ["qx-101"]);
        assert_eq!(st.ended[0].ends, date(2026, 12, 12));
        assert_eq!(slugs(&st.running, |d| &d.class.slug), ["zz-210"]);
        assert!(st.held_back.is_empty() && st.undated.is_empty(), "{st:?}");
        // On its own end date a class is still running.
        let st = state(&v, &set, &codes, date(2026, 12, 12));
        assert_eq!(slugs(&st.running, |d| &d.class.slug), ["qx-101", "zz-210"]);
    }

    #[test]
    fn a_task_due_today_or_later_holds_back_its_class_and_only_its_class() {
        let v = vault("held");
        course(&v, "qx-101.md", "title: \"QX 101\"\nslug: qx-101\nends: 2026-12-10\n");
        course(&v, "zz-210.md", "title: \"ZZ 210\"\nslug: zz-210\nends: 2026-12-10\n");
        task(&v, "a.md", "tsk-a", "qx-101", "2026-12-13", "active");
        task(&v, "b.md", "tsk-b", "qx-101", "2026-12-16", "active");
        task(&v, "c.md", "tsk-c", "qx-101", "2026-12-12", "active");
        // Past due, done, or another class's: none of these holds zz-210 back.
        task(&v, "d.md", "tsk-d", "zz-210", "2026-12-12", "active");
        task(&v, "e.md", "tsk-e", "zz-210", "2026-12-20", "done");
        let (_, set, codes) = loaded(&v);
        let st = state(&v, &set, &codes, date(2026, 12, 13));
        assert_eq!(slugs(&st.held_back, |h| &h.class.slug), ["qx-101"]);
        assert_eq!(st.held_back[0].ends, date(2026, 12, 10));
        assert_eq!(
            st.held_back[0].task,
            HeldTask { id: "tsk-b".into(), title: "Invented task tsk-b".into(), due: date(2026, 12, 16) },
            "the task due last is the one that holds the class back"
        );
        assert_eq!(slugs(&st.ended, |d| &d.class.slug), ["zz-210"]);
    }

    #[test]
    fn after_a_retake_a_shared_code_dates_neither_class() {
        let v = vault("retake");
        course(&v, "qx-101.md", "title: \"QX 101\"\nslug: qx-101\nstatus: archived\n");
        course(&v, "qx-101-2027-01.md", "title: \"QX 101\"\ncode: \"QX 101\"\nslug: qx-101-2027-01\nterm: 2027-01\n");
        meeting(&v, "by-code.md", "class", "Invented lecture", "course: QX 101\nuntil: 2026-12-10\n");
        meeting(&v, "by-title.md", "class", "QX 101 Lecture", "until: 2026-12-11\n");
        meeting(&v, "by-slug.md", "class", "Invented lecture", "course: qx-101\nuntil: 2026-12-09\n");
        let (all, set, codes) = loaded(&v);
        let old = by_slug(&all, "qx-101");
        let new = by_slug(&all, "qx-101-2027-01");
        assert!(meetings_of(new, &all, &set, &codes).is_empty());
        let old_meetings: Vec<String> = meetings_of(old, &all, &set, &codes)
            .iter()
            .map(|m| m.path.to_string_lossy().into_owned())
            .collect();
        assert_eq!(old_meetings, ["commitments/by-slug.md"], "only its own slug names the old class");
        assert_eq!(end_date(new, &all, &set, &codes), None);
        let st = state(&v, &set, &codes, date(2027, 1, 20));
        assert_eq!(slugs(&st.undated, |c| &c.slug), ["qx-101-2027-01"], "{st:?}");
        assert!(st.ended.is_empty() && st.held_back.is_empty() && st.running.is_empty(), "{st:?}");
    }

    fn archived_record(ts: &str, id: &str, field: &str, new: serde_json::Value) -> crate::ledger::Record {
        let value = serde_json::json!({
            "ts": ts, "op": "set", "id": id, "path": "courses/x.md", "field": field,
            "old": "active", "new": new, "actor": crate::journal::HUMAN_ACTOR, "via": "dashboard",
        });
        value.as_object().unwrap().clone()
    }

    #[test]
    fn an_ended_undated_class_is_bound_by_the_day_it_was_ended() {
        let v = vault("bound");
        course(&v, "qx-101.md", "id: crs-qx\ntitle: \"QX 101\"\nslug: qx-101\nstatus: archived\n");
        course(&v, "zz-210.md", "id: crs-zz\ntitle: \"ZZ 210\"\nslug: zz-210\nstatus: archived\nends: 2026-12-11\n");
        course(&v, "ww-300.md", "id: crs-ww\ntitle: \"WW 300\"\nslug: ww-300\n");
        let mut journal = Journal::new(v.to_path_buf());
        for rec in [
            archived_record("2026-12-01T15:00:00.000Z", "crs-qx", "status", serde_json::json!("archived")),
            // 04:30 UTC on the 15th is the 14th in Chicago: the vault-local day counts.
            archived_record("2026-12-15T04:30:00.000Z", "crs-qx", "status", serde_json::json!("archived")),
            archived_record("2026-12-20T15:00:00.000Z", "crs-qx", "title", serde_json::json!("archived")),
            archived_record("2026-12-21T15:00:00.000Z", "crs-ww", "status", serde_json::json!("archived")),
        ] {
            journal.append(&mut rec.clone()).unwrap();
        }
        let (all, set, codes) = loaded(&v);
        let bound = |slug: &str, journal: &mut Journal| end_bound(&v, by_slug(&all, slug), &all, &set, &codes, journal);
        assert_eq!(bound("qx-101", &mut journal), Some(date(2026, 12, 14)));
        assert_eq!(bound("zz-210", &mut journal), Some(date(2026, 12, 11)), "a dated class is bound by its end date");
        assert_eq!(bound("ww-300", &mut journal), None, "a current undated class has no bound");
    }

    #[test]
    fn the_same_vault_gives_the_same_answer_twice() {
        let v = vault("twice");
        course(&v, "zz-210.md", "title: \"ZZ 210\"\nslug: zz-210\nends: 2026-12-10\n");
        course(&v, "qx-101.md", "title: \"QX 101\"\nslug: qx-101\nends: 2026-12-10\n");
        course(&v, "ww-300.md", "title: \"WW 300\"\nslug: ww-300\nends: 2027-05-14\n");
        course(&v, "vv-400.md", "title: \"VV 400\"\nslug: vv-400\n");
        task(&v, "a.md", "tsk-a", "zz-210", "2026-12-20", "active");
        let (_, set, codes) = loaded(&v);
        let first = state(&v, &set, &codes, date(2026, 12, 13));
        assert_eq!(first, state(&v, &set, &codes, date(2026, 12, 13)));
        assert_eq!(
            (first.ended.len(), first.held_back.len(), first.running.len(), first.undated.len()),
            (1, 1, 1, 1)
        );
    }

    #[test]
    fn the_label_is_the_month_of_today() {
        let v = vault("label-today");
        let (_, set, codes) = loaded(&v);
        assert_eq!(label_for_new(&v, &set, &codes, date(2027, 1, 5), None), "2027-01");
        assert_eq!(label_for_new(&v, &set, &codes, date(2026, 9, 30), Some(date(2026, 12, 12))), "2026-09");
    }

    #[test]
    fn drop_add_joins_the_newest_label() {
        let v = vault("label-join");
        course(&v, "qx-101.md", "title: \"QX 101\"\nslug: qx-101\nterm: 2027-01\nends: 2027-05-14\n");
        course(&v, "zz-210.md", "title: \"ZZ 210\"\nslug: zz-210\nterm: 2027-01\n");
        course(&v, "ww-300.md", "title: \"WW 300\"\nslug: ww-300\nterm: 2026-08\nends: 2027-05-20\n");
        // An ended class's label is not a current class's label.
        course(&v, "vv-400.md", "title: \"VV 400\"\nslug: vv-400\nterm: 2027-02\nstatus: archived\n");
        let (_, set, codes) = loaded(&v);
        let today = date(2027, 2, 3);
        assert_eq!(label_for_new(&v, &set, &codes, today, None), "2027-01");
        assert_eq!(label_for_new(&v, &set, &codes, today, Some(date(2027, 5, 14))), "2027-01");
    }

    #[test]
    fn once_a_labelled_class_is_past_its_end_the_label_is_new() {
        let v = vault("label-past");
        course(&v, "qx-101.md", "title: \"QX 101\"\nslug: qx-101\nterm: 2026-08\n");
        course(&v, "zz-210.md", "title: \"ZZ 210\"\nslug: zz-210\nterm: 2026-08\n");
        meeting(&v, "zz-lec.md", "class", "ZZ 210 Lecture", "until: 2026-12-11\n");
        let (_, set, codes) = loaded(&v);
        assert_eq!(label_for_new(&v, &set, &codes, date(2026, 12, 11), None), "2026-08");
        assert_eq!(label_for_new(&v, &set, &codes, date(2027, 1, 6), None), "2027-01");
    }

    #[test]
    fn a_new_class_ending_after_every_labelled_class_takes_a_new_label() {
        let v = vault("label-later");
        course(&v, "qx-101.md", "title: \"QX 101\"\nslug: qx-101\nterm: 2026-08\nends: 2026-12-12\n");
        course(&v, "zz-210.md", "title: \"ZZ 210\"\nslug: zz-210\nterm: 2026-08\n");
        let (_, set, codes) = loaded(&v);
        let today = date(2026, 11, 20);
        assert_eq!(label_for_new(&v, &set, &codes, today, Some(date(2027, 5, 14))), "2026-11");
        assert_eq!(label_for_new(&v, &set, &codes, today, Some(date(2026, 12, 12))), "2026-08");
    }

    // ---- C3: the two cards, their settlements, and the meeting passes ----

    fn agent_ctx() -> WriteContext {
        WriteContext::new("agent:approvals", "cli")
    }

    /// A journal that began before the tests' days, so no test day is the vault's first.
    fn seasoned(v: &Path) -> Journal {
        let mut journal = Journal::new(v.to_path_buf());
        let mut rec = archived_record("2026-11-01T15:00:00.000Z", "crs-season", "title", serde_json::json!("x"));
        journal.append(&mut rec).unwrap();
        journal
    }

    fn read(v: &Path, rel: &str) -> String {
        pystr::read_text(&v.join(rel)).unwrap()
    }

    fn names_in(v: &Path, folder: &str) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(v.join(folder)) else { return Vec::new() };
        let mut names: Vec<String> = entries.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        names
    }

    fn meta_of(v: &Path, rel: &str) -> Mapping {
        split_frontmatter(&read(v, rel)).unwrap().0
    }

    fn list_of(meta: &Mapping, key: &str) -> Vec<String> {
        match crate::yaml::get(meta, key) {
            Some(serde_yaml_ng::Value::Sequence(items)) => items.iter().filter_map(crate::yaml::text).collect(),
            other => panic!("{key} is not a list: {other:?}"),
        }
    }

    const DAY: (i16, i8, i8) = (2026, 12, 14);

    fn day() -> Date {
        date(DAY.0, DAY.1, DAY.2)
    }

    /// The journal orders records by `ts`, to the millisecond. Let one pass, so the next write
    /// sorts after the last whatever else the two records carry.
    fn tick() {
        std::thread::sleep(std::time::Duration::from_millis(2));
    }

    /// Put the card at `from` at `to` with `status`, as a decision and its move leave it.
    fn restamp(v: &Path, from: &str, to: &str, status: &str) {
        let text = read(v, from);
        let line = text.lines().find(|l| l.starts_with("status: ")).unwrap().to_string();
        let text = text.replacen(&line, &format!("status: {status}"), 1);
        if from != to {
            std::fs::remove_file(v.join(from)).unwrap();
        }
        std::fs::create_dir_all(v.join(to).parent().unwrap()).unwrap();
        pystr::write_text(&v.join(to), &text).unwrap();
    }

    #[test]
    fn each_card_is_pinned_byte_for_byte_and_named_by_its_own_id() {
        let v = vault("card-bytes");
        let mut journal = Journal::new(v.to_path_buf());
        for (kind, key, title) in [(END_KIND, "classes", "These classes have ended"), (LEFTOVERS_KIND, "tasks", "Last term's leftovers")] {
            let items = vec!["course_00000000a1".to_string(), "course_00000000b2".to_string()];
            let path = file_card(&v, kind, (key, items), title, "Invented body.\n", day(), &agent_ctx(), &mut journal).unwrap();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let id = name.strip_prefix(&format!("{kind}-")).and_then(|n| n.strip_suffix(".md")).unwrap().to_string();
            assert!(crate::ids::is_id(&id) && id.starts_with("appr_"), "{name}");
            let expected = format!(
                "---\ntype: approval\nkind: {kind}\ntitle: {title}\nstatus: pending\n{key}: [course_00000000a1, course_00000000b2]\nproposed_at: 2026-12-14\nfirst_proposed_at: 2026-12-14\nexpires: null\nsnooze_until: null\ncreated_by: term\nid: {id}\n---\n\nInvented body.\n"
            );
            assert_eq!(read(&v, &format!("approvals/{name}")), expected);
            let last = journal.read(None, None).pop().unwrap();
            assert_eq!(
                (last["op"].as_str(), last["actor"].as_str(), last["id"].as_str()),
                (Some("create"), Some(ACTOR), Some(id.as_str()))
            );
        }
        let other = file_card(&v, "commitment-ask", ("classes", Vec::new()), "x", "x\n", day(), &agent_ctx(), &mut journal);
        assert!(other.is_err(), "only the two term kinds are filed here");
    }

    #[test]
    fn neither_term_card_kind_is_local() {
        for kind in [END_KIND, LEFTOVERS_KIND] {
            assert!(!commitments::LOCAL_CARD_KINDS.contains(&kind), "{kind} syncs (D4.3)");
        }
    }

    #[test]
    fn rank_files_one_term_end_card_for_the_ended_classes_left_to_list() {
        let v = vault("file-end");
        course(&v, "qx-101.md", "id: course_00000000a1\ntitle: \"QX 101\"\nslug: qx-101\nends: 2026-12-10\n");
        course(&v, "zz-210.md", "id: course_00000000b2\ntitle: \"ZZ 210\"\nslug: zz-210\nends: 2026-12-11\n");
        // Made current by hand once: never listed again.
        course(&v, "ww-300.md", "id: course_00000000c3\ntitle: \"WW 300\"\nslug: ww-300\nends: 2026-12-09\n");
        // Left off by a rejected card: never listed again.
        course(&v, "vv-400.md", "id: course_00000000d4\ntitle: \"VV 400\"\nslug: vv-400\nends: 2026-12-08\n");
        course(&v, "uu-500.md", "id: course_00000000e5\ntitle: \"UU 500\"\nslug: uu-500\n");
        course(&v, "tt-600.md", "id: course_00000000f6\ntitle: \"TT 600\"\nslug: tt-600\nends: 2026-12-10\n");
        task(&v, "t.md", "task_00000000f6", "tt-600", "2026-12-20", "active");
        std::fs::create_dir_all(v.join("archive")).unwrap();
        std::fs::write(
            v.join("archive").join("term-end-appr_00000000aa.md"),
            "---\ntype: approval\nkind: term-end\ntitle: These classes have ended\nstatus: rejected\nclasses: [course_00000000d4]\nproposed_at: 2026-12-01\n---\n\nInvented.\n",
        )
        .unwrap();
        let mut journal = seasoned(&v);
        let mut rec = archived_record("2026-12-12T15:00:00.000Z", "course_00000000c3", "status", serde_json::json!("active"));
        journal.append(&mut rec).unwrap();
        // A wizard-made class: its `create` record carries `status: active` as the student. That is
        // not a hand edit (D4.2 reads `human_edited`, not `human_set`), so the class is still listed.
        let mut made = serde_json::json!({
            "ts": "2026-11-02T15:00:00.000Z", "op": "create", "id": "course_00000000a1", "path": "courses/qx-101.md",
            "field": null, "old": null, "new": {"title": "QX 101", "slug": "qx-101", "status": "active"},
            "actor": crate::journal::HUMAN_ACTOR, "via": "dashboard",
        })
        .as_object()
        .unwrap()
        .clone();
        journal.append(&mut made).unwrap();
        assert!(journal.human_set("course_00000000a1", "status").is_some(), "the create record reads as a hand set");
        let (_, set, codes) = loaded(&v);

        let passes = run_passes(&v, &set, &codes, day(), 15, &agent_ctx(), &mut journal);
        assert_eq!((passes.filed, passes.withdrawn_pending), (1, 0), "{passes:?}");
        let cards = names_in(&v, "approvals");
        assert_eq!(cards.len(), 1, "{cards:?}");
        assert!(cards[0].starts_with("term-end-appr_"), "{cards:?}");
        let rel = format!("approvals/{}", cards[0]);
        assert_eq!(list_of(&meta_of(&v, &rel), "classes"), ["course_00000000a1", "course_00000000b2"]);
        let text = read(&v, &rel);
        let body = text.split("---\n\n").nth(1).unwrap();
        assert!(
            body.starts_with("QX 101 (Dec 10) and ZZ 210 (Dec 11) have ended. Approve to move them under Not current. Their open tasks stay until you review them.\n"),
            "{body}"
        );
        assert!(body.contains("TT 600") && body.contains("Invented task task_00000000f6"), "{body}");
        assert!(body.contains("UU 500 has no end date. End it from its page if it is over."), "{body}");

        // A pending card holds a second one back.
        let again = run_passes(&v, &set, &codes, day(), 15, &agent_ctx(), &mut journal);
        assert_eq!((again.filed, again.withdrawn_pending), (0, 0), "{again:?}");
        assert_eq!(names_in(&v, "approvals").len(), 1);
    }

    #[test]
    fn no_card_on_the_first_day_or_past_the_budget() {
        let v = vault("first-day");
        course(&v, "qx-101.md", "id: course_00000000a1\ntitle: \"QX 101\"\nslug: qx-101\nends: 2026-12-10\n");
        let (_, set, codes) = loaded(&v);
        let mut fresh = Journal::new(v.to_path_buf());
        let first = run_passes(&v, &set, &codes, day(), 15, &agent_ctx(), &mut fresh);
        assert_eq!(first.filed, 0, "the vault's first day files nothing");
        let mut journal = seasoned(&v);
        let full = run_passes(&v, &set, &codes, day(), 0, &agent_ctx(), &mut journal);
        assert_eq!(full.filed, 0, "no budget left files nothing");
        assert!(names_in(&v, "approvals").is_empty());
    }

    #[test]
    fn a_twin_and_a_card_with_no_current_class_are_withdrawn() {
        let v = vault("withdraw");
        course(&v, "qx-101.md", "id: course_00000000a1\ntitle: \"QX 101\"\nslug: qx-101\nends: 2026-12-10\n");
        let mut journal = seasoned(&v);
        let ids = || ("classes", vec!["course_00000000a1".to_string()]);
        let first = file_card(&v, END_KIND, ids(), "These classes have ended", "A.\n", day(), &agent_ctx(), &mut journal).unwrap();
        let second = file_card(&v, END_KIND, ids(), "These classes have ended", "B.\n", day(), &agent_ctx(), &mut journal).unwrap();
        let name = |p: &PathBuf| p.file_name().unwrap().to_string_lossy().into_owned();
        let (keep, twin) = if name(&first) < name(&second) { (name(&first), name(&second)) } else { (name(&second), name(&first)) };
        let (_, set, codes) = loaded(&v);

        let passes = run_passes(&v, &set, &codes, day(), 15, &agent_ctx(), &mut journal);
        assert_eq!((passes.filed, passes.withdrawn_pending), (0, 1), "{passes:?}");
        assert_eq!(names_in(&v, "approvals"), [keep.clone()]);
        let gone = meta_of(&v, &format!("archive/{twin}"));
        assert_eq!(commitments::field_text(&gone, "status").as_deref(), Some("superseded"));

        // The class is ended by hand: the card no longer has a current class.
        course(&v, "qx-101.md", "id: course_00000000a1\ntitle: \"QX 101\"\nslug: qx-101\nends: 2026-12-10\nstatus: archived\n");
        let passes = run_passes(&v, &set, &codes, day(), 15, &agent_ctx(), &mut journal);
        assert_eq!((passes.filed, passes.withdrawn_pending), (0, 1), "{passes:?}");
        assert!(names_in(&v, "approvals").is_empty());
        assert!(names_in(&v, "archive").contains(&keep));
    }

    /// The lines of `before` and `after` that differ, as `(before, after)` pairs.
    fn changed_lines(before: &str, after: &str) -> usize {
        let (b, a): (Vec<&str>, Vec<&str>) = (before.lines().collect(), after.lines().collect());
        assert_eq!(b.len(), a.len(), "{before}\n----\n{after}");
        b.iter().zip(&a).filter(|(x, y)| x != y).count()
    }

    #[test]
    fn approving_writes_one_line_per_class_and_ends_its_meetings() {
        let v = vault("settle-end");
        course(&v, "qx-101.md", "id: course_00000000a1\ntitle: \"QX 101\"\nslug: qx-101\nstatus: active\nends: 2026-12-10\n");
        course(&v, "zz-210.md", "id: course_00000000b2\ntitle: \"ZZ 210\"\nslug: zz-210\nstatus: archived\nends: 2026-12-11\n");
        // Listed, but running again by the day of the approval: left alone.
        course(&v, "ww-300.md", "id: course_00000000c3\ntitle: \"WW 300\"\nslug: ww-300\nstatus: active\nends: 2027-01-30\n");
        // Listed, current and still ended, but the student set its status by hand after the card
        // was filed (ended it, then "Make current"): judge once, it is left alone (D4.5).
        course(&v, "vv-400.md", "id: course_00000000d4\ntitle: \"VV 400\"\nslug: vv-400\nstatus: active\nends: 2026-12-09\n");
        meeting(&v, "qx-lec.md", "class", "Invented lecture", "id: cmt_00000000a1\ncourse: qx-101\n");
        meeting(&v, "qx-late.md", "class", "Invented review", "id: cmt_00000000a2\ncourse: qx-101\nfrom: 2026-12-12\n");
        meeting(&v, "zz-lec.md", "class", "Invented lecture", "id: cmt_00000000b1\ncourse: zz-210\n");
        meeting(&v, "zz-lab.md", "lab", "Invented lab", "id: cmt_00000000b2\ncourse: zz-210\n");
        meeting(&v, "ww-lec.md", "class", "Invented lecture", "id: cmt_00000000c1\ncourse: ww-300\n");
        meeting(&v, "vv-lec.md", "class", "Invented lecture", "id: cmt_00000000d1\ncourse: vv-400\n");
        let mut journal = seasoned(&v);
        // The student once edited zz-lec's `until:` by hand: never touched.
        let mut rec = archived_record("2026-12-02T15:00:00.000Z", "cmt_00000000b1", "until", serde_json::json!(null));
        journal.append(&mut rec).unwrap();
        let mut rec = archived_record("2026-12-13T15:00:00.000Z", "course_00000000d4", "status", serde_json::json!("active"));
        journal.append(&mut rec).unwrap();
        let notes = ["qx-101", "zz-210", "ww-300", "vv-400"];
        let before: Vec<String> = notes.iter().map(|s| read(&v, &format!("courses/{s}.md"))).collect();
        let mut meta = Mapping::new();
        meta.insert(
            "classes".into(),
            crate::write::parse_literal("[course_00000000a1, course_00000000b2, course_00000000c3, course_00000000d4]"),
        );

        let settled = settle_end(&v, &meta, day(), &agent_ctx(), &mut journal).unwrap();
        let Settled::Executed { warnings } = settled else { panic!("{settled:?}") };
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].contains("commitments/qx-late.md"), "{warnings:?}");

        let after: Vec<String> = notes.iter().map(|s| read(&v, &format!("courses/{s}.md"))).collect();
        assert_eq!(changed_lines(&before[0], &after[0]), 1);
        assert!(after[0].contains("\nstatus: archived\n"), "{}", after[0]);
        assert_eq!((&before[1], &before[2]), (&after[1], &after[2]));
        assert_eq!(before[3], after[3], "a status the student set by hand is never written over");
        // Every agent's write to a class note (the student's own record on vv-400 is not one).
        let class_records: Vec<_> = journal
            .read(None, None)
            .into_iter()
            .filter(|r| r["id"].as_str().is_some_and(|id| id.starts_with("course_")))
            .filter(|r| r["actor"].as_str().is_some_and(crate::provenance::is_agent))
            .collect();
        assert_eq!(class_records.len(), 1, "{class_records:?}");
        assert_eq!(
            (class_records[0]["field"].as_str(), class_records[0]["new"].as_str(), class_records[0]["actor"].as_str()),
            (Some("status"), Some("archived"), Some(ACTOR))
        );

        assert!(read(&v, "commitments/qx-lec.md").contains("\nuntil: 2026-12-10\n"));
        assert!(read(&v, "commitments/zz-lab.md").contains("\nuntil: 2026-12-11\n"));
        for untouched in ["qx-late", "zz-lec", "ww-lec", "vv-lec"] {
            assert!(!read(&v, &format!("commitments/{untouched}.md")).contains("until:"), "{untouched}");
        }
    }

    #[test]
    fn a_hand_ended_classs_meetings_end_once() {
        let v = vault("end-meetings");
        course(&v, "qx-101.md", "id: course_00000000a1\ntitle: \"QX 101\"\nslug: qx-101\nstatus: archived\n");
        course(&v, "zz-210.md", "id: course_00000000b2\ntitle: \"ZZ 210\"\nslug: zz-210\nstatus: archived\nends: 2026-12-05\n");
        course(&v, "ww-300.md", "id: course_00000000c3\ntitle: \"WW 300\"\nslug: ww-300\n");
        meeting(&v, "qx-lec.md", "class", "Invented lecture", "id: cmt_00000000a1\ncourse: qx-101\n");
        meeting(&v, "zz-lec.md", "class", "Invented lecture", "id: cmt_00000000b1\ncourse: zz-210\n");
        meeting(&v, "ww-lec.md", "class", "Invented lecture", "id: cmt_00000000c1\ncourse: ww-300\n");
        let mut journal = seasoned(&v);
        let (_, set, codes) = loaded(&v);

        let only = ["course_00000000a1".to_string()];
        let warnings = end_meetings(&v, &set, &codes, day(), Some(&only), &agent_ctx(), &mut journal);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert!(read(&v, "commitments/qx-lec.md").contains("\nuntil: 2026-12-13\n"), "an undated class ends yesterday");
        assert!(!read(&v, "commitments/zz-lec.md").contains("until:"), "`only` limits the pass");

        let (_, set, codes) = loaded(&v);
        assert!(end_meetings(&v, &set, &codes, day(), None, &agent_ctx(), &mut journal).is_empty());
        assert!(read(&v, "commitments/zz-lec.md").contains("\nuntil: 2026-12-05\n"), "a dated class ends on its end date");
        assert!(!read(&v, "commitments/ww-lec.md").contains("until:"), "a current class's meeting is left alone");
        let last = journal.read(None, None).pop().unwrap();
        assert_eq!((last["field"].as_str(), last["actor"].as_str()), (Some("until"), Some(ACTOR)));

        let count = journal.read(None, None).len();
        let (_, set, codes) = loaded(&v);
        end_meetings(&v, &set, &codes, day(), None, &agent_ctx(), &mut journal);
        assert_eq!(journal.read(None, None).len(), count, "an ended meeting is no longer in play");
    }

    #[test]
    fn a_class_that_is_neither_current_nor_archived_is_not_an_ended_class() {
        // Spec §2: an ended class is one whose status is `archived`. Any other word is not one.
        let v = vault("not-ended");
        course(&v, "qx-101.md", "id: course_00000000a1\ntitle: \"QX 101\"\nslug: qx-101\nstatus: dropped\n");
        meeting(&v, "qx-lec.md", "class", "Invented lecture", "id: cmt_00000000a1\ncourse: qx-101\n");
        task(&v, "a.md", "task_00000000a1", "qx-101", "2026-12-08", "active");
        let mut journal = seasoned(&v);
        let (all, set, codes) = loaded(&v);
        let class = by_slug(&all, "qx-101");
        assert!(!class.is_current() && !class.is_ended(), "{class:?}");
        let count = journal.read(None, None).len();

        let passes = run_passes(&v, &set, &codes, day(), 15, &agent_ctx(), &mut journal);
        assert_eq!(passes, Passes::default());
        assert!(!read(&v, "commitments/qx-lec.md").contains("until:"), "its meeting is not ended");
        assert!(names_in(&v, "approvals").is_empty(), "its past-due task is on no leftovers card");

        // Listed on an approved term-end card, it is neither archived nor "found already ended".
        let mut meta = Mapping::new();
        meta.insert("classes".into(), crate::write::parse_literal("[course_00000000a1]"));
        let settled = settle_end(&v, &meta, day(), &agent_ctx(), &mut journal).unwrap();
        assert_eq!(settled, Settled::Executed { warnings: Vec::new() });
        assert!(!read(&v, "commitments/qx-lec.md").contains("until:"));
        assert!(read(&v, "courses/qx-101.md").contains("\nstatus: dropped\n"));
        assert_eq!(journal.read(None, None).len(), count, "nothing was written");
    }

    #[test]
    fn a_restore_writes_null_back_when_the_old_value_was_absent() {
        let v = vault("restore");
        course(&v, "qx-101.md", "id: course_00000000a1\ntitle: \"QX 101\"\nslug: qx-101\nstatus: archived\n");
        meeting(&v, "qx-lec.md", "class", "Invented lecture", "id: cmt_00000000a1\ncourse: qx-101\n");
        meeting(&v, "qx-lab.md", "lab", "Invented lab", "id: cmt_00000000a2\ncourse: qx-101\nuntil: 2026-12-20\n");
        meeting(&v, "qx-rev.md", "class", "Invented review", "id: cmt_00000000a3\ncourse: qx-101\n");
        let mut journal = seasoned(&v);
        let (_, set, codes) = loaded(&v);
        end_meetings(&v, &set, &codes, day(), None, &agent_ctx(), &mut journal);
        assert!(read(&v, "commitments/qx-lec.md").contains("\nuntil: 2026-12-13\n"));
        assert!(read(&v, "commitments/qx-lab.md").contains("\nuntil: 2026-12-13\n"));
        assert!(read(&v, "commitments/qx-rev.md").contains("\nuntil: 2026-12-13\n"));

        // The student moved qx-rev's end by hand after Knowlu ended it: its latest `until` record
        // is theirs, so D4.7 leaves it alone.
        crate::journal::create_actor_file(&v, crate::journal::HUMAN_ACTOR).unwrap();
        let student = WriteContext::new(crate::journal::HUMAN_ACTOR, "dashboard");
        let by_hand = [("until".to_string(), "2026-12-18".to_string())];
        tick();
        write_literals(&v, "commitments/qx-rev.md", &by_hand, &student, &mut journal, &WriteOpts::default()).unwrap();
        tick();

        // "Make current".
        course(&v, "qx-101.md", "id: course_00000000a1\ntitle: \"QX 101\"\nslug: qx-101\nstatus: active\n");
        let (_, set, codes) = loaded(&v);
        let warnings = restore_meetings(&v, &set, &codes, &agent_ctx(), &mut journal);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert!(read(&v, "commitments/qx-lec.md").contains("\nuntil: null\n"), "{}", read(&v, "commitments/qx-lec.md"));
        assert!(read(&v, "commitments/qx-lab.md").contains("\nuntil: 2026-12-20\n"));
        assert!(read(&v, "commitments/qx-rev.md").contains("\nuntil: 2026-12-18\n"), "edited by hand since: left alone");
        let rev_actors: Vec<String> = journal
            .records_for("cmt_00000000a3", Some("until"))
            .iter()
            .map(|r| r["actor"].as_str().unwrap_or_default().to_string())
            .collect();
        assert_eq!(rev_actors, [ACTOR, crate::journal::HUMAN_ACTOR], "no restore record for qx-rev");
        let last = journal.read(None, None).pop().unwrap();
        assert_eq!(last["actor"].as_str(), Some(RESTORE_ACTOR));

        let count = journal.read(None, None).len();
        let (_, set, codes) = loaded(&v);
        restore_meetings(&v, &set, &codes, &agent_ctx(), &mut journal);
        assert_eq!(journal.read(None, None).len(), count, "a restore is never restored again");
    }

    #[test]
    fn the_leftovers_card_offers_an_ended_classs_old_tasks_and_settles_on_keep() {
        let v = vault("leftovers");
        course(&v, "qx-101.md", "id: course_00000000a1\ntitle: \"QX 101\"\nslug: qx-101\nstatus: archived\nends: 2026-12-10\n");
        course(&v, "zz-210.md", "id: course_00000000b2\ntitle: \"ZZ 210\"\nslug: zz-210\nends: 2027-05-14\n");
        task(&v, "a.md", "task_00000000a1", "qx-101", "2026-12-08", "active");
        task(&v, "b.md", "task_00000000a2", "qx-101", "2026-12-10", "active");
        // Due after the class's end: likely next term's, never offered.
        task(&v, "c.md", "task_00000000a3", "qx-101", "2026-12-20", "active");
        task(&v, "d.md", "task_00000000a4", "qx-101", "2026-12-01", "done");
        task(&v, "e.md", "task_00000000b1", "zz-210", "2026-12-01", "active");
        // Listed, then marked done before the card is answered.
        task(&v, "f.md", "task_00000000a5", "qx-101", "2026-12-09", "active");
        let mut journal = seasoned(&v);
        let (_, set, codes) = loaded(&v);

        let passes = run_passes(&v, &set, &codes, day(), 15, &agent_ctx(), &mut journal);
        assert_eq!(passes.filed, 1, "{passes:?}");
        let cards = names_in(&v, "approvals");
        assert!(cards.len() == 1 && cards[0].starts_with("term-leftovers-appr_"), "{cards:?}");
        let rel = format!("approvals/{}", cards[0]);
        let meta = meta_of(&v, &rel);
        assert_eq!(list_of(&meta, "tasks"), ["task_00000000a1", "task_00000000a2", "task_00000000a5"]);
        assert_eq!(commitments::field_text(&meta, "title").as_deref(), Some("Last term's leftovers"));
        assert!(read(&v, &rel).contains("Invented task task_00000000a1"));
        assert_eq!(run_passes(&v, &set, &codes, day(), 15, &agent_ctx(), &mut journal).filed, 0);

        assert_eq!(check_leftovers_answerable(&v, &rel, day()), Ok(()));
        assert!(check_leftovers_answerable(&v, "tasks/a.md", day()).is_err());
        assert!(keep_literal(&v, &rel, &["task_00000000b1".to_string()]).is_err());
        let keep = keep_literal(&v, &rel, &["task_00000000a2".to_string()]).unwrap();
        assert_eq!(keep, "[task_00000000a2]");
        assert_eq!(keep_literal(&v, &rel, &[]).unwrap(), "[]");

        // A plain approve, with no answer, comes back.
        assert!(matches!(settle_leftovers(&v, &meta, day(), &agent_ctx(), &mut journal).unwrap(), Settled::Returned(_)));
        assert!(v.join("tasks").join("a.md").exists());

        // The student marked a listed task done meanwhile: it is skipped, not moved (D6.3).
        task(&v, "f.md", "task_00000000a5", "qx-101", "2026-12-09", "done");
        let mut answered = meta.clone();
        answered.insert("keep".into(), crate::write::parse_literal(&keep));
        let settled = settle_leftovers(&v, &answered, day(), &agent_ctx(), &mut journal).unwrap();
        assert_eq!(settled, Settled::Executed { warnings: Vec::new() });
        assert!(!v.join("tasks").join("a.md").exists() && v.join("archive").join("a.md").exists());
        assert!(v.join("tasks").join("b.md").exists(), "a kept task stays");
        assert!(v.join("tasks").join("f.md").exists() && !v.join("archive").join("f.md").exists(), "a done task stays");
        let last = journal.read(None, None).pop().unwrap();
        assert_eq!((last["op"].as_str(), last["actor"].as_str()), (Some("delete"), Some(ACTOR)));
        let deletes = journal.read(None, None).iter().filter(|r| r["op"].as_str() == Some("delete")).count();
        assert_eq!(deletes, 1, "one record per task moved");

        // The card's own rules (D6.2). Rejected and archived: its tasks are never offered again,
        // though task a2 is still active and due inside its class's term.
        let first = format!("archive/{}", cards[0]);
        restamp(&v, &rel, &first, "rejected");
        let passes = run_passes(&v, &set, &codes, day(), 15, &agent_ctx(), &mut journal);
        assert_eq!((passes.filed, passes.withdrawn_pending), (0, 0), "{passes:?}");
        assert!(names_in(&v, "approvals").is_empty());

        // Withdrawn (`superseded`) instead: its tasks can be offered again.
        restamp(&v, &first, &first, "superseded");
        let passes = run_passes(&v, &set, &codes, day(), 15, &agent_ctx(), &mut journal);
        assert_eq!((passes.filed, passes.withdrawn_pending), (1, 0), "{passes:?}");
        let cards = names_in(&v, "approvals");
        assert_eq!(cards.len(), 1, "{cards:?}");
        let second = format!("approvals/{}", cards[0]);
        assert_eq!(list_of(&meta_of(&v, &second), "tasks"), ["task_00000000a2"]);

        // Snoozed, the card still holds a second one back (Q6), even for a task it does not list.
        restamp(&v, &second, &second, "snoozed");
        task(&v, "g.md", "task_00000000a6", "qx-101", "2026-12-07", "active");
        let passes = run_passes(&v, &set, &codes, day(), 15, &agent_ctx(), &mut journal);
        assert_eq!((passes.filed, passes.withdrawn_pending), (0, 0), "{passes:?}");
        assert_eq!(names_in(&v, "approvals"), [cards[0].clone()]);

        // Pending again, and none of its tasks is still active: it is withdrawn, and comes back
        // out of the run's pending count.
        restamp(&v, &second, &second, "pending");
        task(&v, "b.md", "task_00000000a2", "qx-101", "2026-12-10", "done");
        task(&v, "g.md", "task_00000000a6", "qx-101", "2026-12-07", "done");
        let passes = run_passes(&v, &set, &codes, day(), 15, &agent_ctx(), &mut journal);
        assert_eq!((passes.filed, passes.withdrawn_pending), (0, 1), "{passes:?}");
        assert!(names_in(&v, "approvals").is_empty());
        let gone = meta_of(&v, &format!("archive/{}", cards[0]));
        assert_eq!(commitments::field_text(&gone, "status").as_deref(), Some("superseded"));
    }
}
