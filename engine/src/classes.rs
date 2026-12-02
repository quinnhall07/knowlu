//! A class note and the course map across terms (v0.4.6, spec
//! `docs/specs/2026-12-01-new-semester-core-design.md`): D2.2, D2.4 and D2.6 (a new class
//! note's fields and bytes), D3.1 to D3.3 (its slug), D5.1, D5.3 and D5.4 (adding this term's
//! classes and the effective course map) and D5.5 (the current classes `judge` offers). Built in
//! C2a, C2b and C21 of the plan `docs/plans/2026-12-02-v046-new-semester-core-plan.md`.

use std::path::Path;

use jiff::civil::Date;
use jiff::Timestamp;

use crate::commitments::{self, Codes};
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

    /// A made-up vault in the Chicago zone, with a `courses/` folder.
    fn vault(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("knowlu-classes-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for folder in ["courses", "config"] {
            std::fs::create_dir_all(dir.join(folder)).unwrap();
        }
        std::fs::write(dir.join("config").join("ingest.yaml"), "timezone: America/Chicago\n").unwrap();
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
}
