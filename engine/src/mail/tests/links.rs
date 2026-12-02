//! The mail tripwire (v0.4.7, spec D12, §3 row 8, §7 "Mail tripwire"): no mail writer gives a note or a
//! card a `link:` line. A task's link comes only from a source the device fetched (zyBooks, VHL, the
//! school's feed); no mail claim carries one. These pass on arrival: they fail the day a mail writer
//! starts writing one, so that change comes through review and meets the open-time check.

use super::*;

/// What the failure says, so whoever trips it knows which rule it is.
const ROW_8: &str = "spec 2026-12-02-open-on-a-task-design.md §3 row 8: no mail writer writes a `link:` line \
                     (a mail link would be a new way for an address to reach the opener; it needs its own review)";

/// A page address in the claim's own words, so a writer that lifted one out of the text would show.
const URL_IN_MAIL: &str = "https://lms.example.invalid/courses/12/assignments/34";

/// A claim whose evidence and reason both carry an address.
fn with_url(c: Claim) -> Claim {
    Claim {
        evidence: format!("Lab 5 is now due Monday, details at {URL_IN_MAIL}"),
        why: format!("The instructor moved the due date ({URL_IN_MAIL})"),
        ..c
    }
}

/// The lines of a `---` frontmatter block at the start of `text`, or none.
fn frontmatter_lines(text: &str) -> Vec<&str> {
    let Some(rest) = text.strip_prefix("---\n") else { return Vec::new() };
    let end = rest.find("\n---\n").or_else(|| rest.strip_suffix("\n---").map(str::len)).unwrap_or(rest.len());
    rest[..end].lines().collect()
}

/// Every `link:` line a writer left in `vault`: in a note's or a card's frontmatter, or in the frontmatter
/// of a `kind: task` card's payload (which `materialize` copies whole into a new note, §3 row 9). Returns
/// the files it read, so a scan that read nothing is seen.
fn link_lines(vault: &Path) -> (Vec<String>, Vec<String>) {
    let (mut read_files, mut found) = (Vec::new(), Vec::new());
    for folder in ["tasks", "archive", "approvals", "info"] {
        for name in files(vault, folder) {
            let rel = format!("{folder}/{name}");
            let text = read(vault, &rel);
            let mut blocks = vec![frontmatter_lines(&text)];
            if let Some((_, payload)) = text.split_once("```task\n") {
                blocks.push(frontmatter_lines(payload));
            }
            for line in blocks.into_iter().flatten() {
                if line.trim_start().starts_with("link:") {
                    found.push(format!("{rel}: {line}"));
                }
            }
            read_files.push(rel);
        }
    }
    (read_files, found)
}

fn assert_no_link_line(vault: &Path, what: &str, at_least: usize) {
    let (read_files, found) = link_lines(vault);
    assert!(read_files.len() >= at_least, "{what}: the scan read {read_files:?}, fewer than the {at_least} files the writer leaves");
    assert!(found.is_empty(), "{what} wrote {found:?}. {ROW_8}");
}

/// The scan itself: a `link:` line planted in a note's frontmatter, and one in a task card's payload, are
/// both found. Without this, a scan that stopped working would pass the cases below.
#[test]
fn the_tripwire_sees_a_planted_link_line() {
    let vault = scratch("links-planted");
    let ctx = WriteContext::new(MAIL_ACTOR, VIA);
    let note = format!("---\ntitle: Lab 5\nstatus: active\nlink: \"{URL_IN_MAIL}\"\n---\n\nbody\n");
    write::create(&vault, "tasks/lab-5.md", &note, &ctx, &mut Journal::new(&vault), None).unwrap();
    let card = format!(
        "---\ntype: approval\nkind: task\ntitle: Lab 6\nstatus: pending\n---\n\n```task\n---\ntitle: Lab 6\nlink: \"{URL_IN_MAIL}\"\n---\n\nbody\n```\n"
    );
    write::create(&vault, "approvals/task-lab-6.md", &card, &ctx, &mut Journal::new(&vault), None).unwrap();
    let (_, found) = link_lines(&vault);
    assert_eq!(found.len(), 2, "both planted lines are found: {found:?}");
}

/// The note writer, for a task and for a past item it files in `archive/`.
#[test]
fn a_mail_note_has_no_link_line() {
    let vault = scratch("links-note");
    let claims = vec![with_url(new_item("Lab 6", Some("2026-10-20"))), with_url(new_item("Lab 1", Some("2026-09-01")))];
    let m = message("mail:bb", Phase::Backfill, claims);
    let plan = mailreconcile::plan(&mailreconcile::VaultView::default(), std::slice::from_ref(&m), today(), 9);
    let wrote: Vec<Wrote> = plan.iter().enumerate().map(|(i, action)| apply(&vault, action, &m, i, held())).collect();
    assert_eq!(wrote, [Wrote::Note("tasks/cs-101-lab-6.md".to_string()), Wrote::Note("archive/cs-101-lab-1.md".to_string())]);
    assert_no_link_line(&vault, "the note writer", 2);
}

/// The direct-set writer, on a mail note.
#[test]
fn a_mail_set_adds_no_link_line() {
    let vault = scratch("links-set");
    mail_note(&vault, "tasks/lab-5.md", "2026-10-03");
    let m = message("mail:bb", Phase::Backfill, vec![with_url(change("Lab 5", "2026-10-08"))]);
    let done = apply(&vault, &set_due(at("mail:bb", 0), "tasks/lab-5.md", "2026-10-08", "2026-10-01T12:00:00Z"), &m, 0, held());
    assert_eq!(done, Wrote::Set("tasks/lab-5.md".to_string()));
    assert_no_link_line(&vault, "the direct-set writer", 1);
}

/// The two card writers: an amend card on a mail note, and a task card with its payload.
#[test]
fn a_mail_card_has_no_link_line() {
    let vault = scratch("links-amend");
    mail_note(&vault, "tasks/lab-5.md", "2026-10-03");
    let m = message("mail:bb", Phase::Live, vec![with_url(change("Lab 5", "2026-10-08"))]);
    let card = due_card(at("mail:bb", 0), "tasks/lab-5.md", json!("2026-10-03"), "2026-10-08", pending());
    assert_eq!(apply(&vault, &card, &m, 0, held()), Wrote::Card("approvals/amend-lab-5-due.md".to_string()));
    assert_no_link_line(&vault, "the amend-card writer", 2);

    let vault = scratch("links-task");
    let m = message("mail:bb", Phase::Live, vec![with_url(new_item("Lab 6", Some("2026-10-20")))]);
    let plan = mailreconcile::plan(&VaultView::default(), std::slice::from_ref(&m), today(), 1);
    let [action @ Action::TaskCard { .. }] = &plan[..] else { panic!("{plan:?}") };
    assert_eq!(apply(&vault, action, &m, 0, held()), Wrote::Card("approvals/task-lab-6.md".to_string()));
    assert!(read(&vault, "approvals/task-lab-6.md").contains("```task\n"), "the task card carries its payload");
    assert_no_link_line(&vault, "the task-card writer", 1);
}

/// The notice writer and the receipt writer.
#[test]
fn a_mail_notice_and_a_receipt_card_have_no_link_line() {
    let vault = scratch("links-notice");
    let room = with_url(Claim { topic: Some(crate::mailreconcile::Topic::Room), ..claim(ClaimKind::CourseInfo) });
    let m = message("mail:bb", Phase::Live, vec![room]);
    let plan = mailreconcile::plan(&VaultView::default(), std::slice::from_ref(&m), today(), 5);
    let [action @ Action::Notice { .. }] = &plan[..] else { panic!("{plan:?}") };
    assert!(matches!(apply(&vault, action, &m, 0, held()), Wrote::Notice(_)));
    assert_no_link_line(&vault, "the notice writer", 1);

    let vault = scratch("links-receipt");
    mail_note(&vault, "tasks/lab-5.md", "2026-10-03");
    let receipt = with_url(Claim { kind: ClaimKind::Receipt, source: ClaimSource::Template, target: Some("Lab 5".to_string()), ..claim(ClaimKind::Receipt) });
    let m = message("mail:bb", Phase::Live, vec![receipt]);
    let action = Action::ProposeDone { claim: at("mail:bb", 0), target: Place::Path("tasks/lab-5.md".to_string()) };
    assert_eq!(apply(&vault, &action, &m, 0, held()), Wrote::Receipt("approvals/amend-lab-5-done.md".to_string()));
    assert_no_link_line(&vault, "the receipt writer", 2);
}
