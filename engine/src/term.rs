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
use std::path::Path;

use jiff::civil::Date;

use crate::commitments::{self, Codes, Commitment, Commitments};
use crate::journal::Journal;
use crate::models::split_frontmatter;
use crate::pystr;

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
}
