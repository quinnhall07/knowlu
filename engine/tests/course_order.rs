//! v0.4.3 D8 (T17r): what `rank` writes to `state/course-order.json` for a class note made by hand
//! (`docs/surface/anatomy.md` §3.17, the slot rule; review `2026-12-02-v043-t17-docs-review.md` I1).
//! It pins behaviour that already exists: the id pass stamps the hand-made note's `id`,
//! `detect_external` journals an `op: create` for it stamped with the file's modified time, and the
//! order file dates the slug by that record's vault-local date. Where `detect_external` does not
//! run, the note stays undated and sorts after the dated ones by slug.
//!
//! Run as the binary on scratch vaults with made-up classes. Every note's modified time is set
//! here, `rank` and `surface` get a fixed `--today`/`--now`, and the vault names its own zone. The
//! one value no test can pin is the modified time the id pass leaves on an id-less note (it
//! rewrites the file at the wall clock), so case 1 reads that time back from the file and checks
//! the record and the order file against it, never against a clock.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use knowlu_engine::ledger::dumps_value;

const TODAY: &str = "2026-01-20";
const NOW: &str = "2026-01-20T09:00";
/// The vault's zone. A UTC stamp a few hours after midnight is the day before here, so a date read
/// in UTC instead of the vault's zone is a different date.
const ZONE: &str = "America/Chicago";
/// The wizard's day: noon UTC, the same date in the vault's zone.
const WIZARD_TS: &str = "2025-08-25T17:00:00.000Z";
const WIZARD_DATE: &str = "2025-08-25";

fn binary() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_knowlu-engine"))
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("knowlu-course-order-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for sub in ["config", "tasks", "courses", "archive", "state/journal"] {
        std::fs::create_dir_all(dir.join(sub)).unwrap();
    }
    std::fs::write(dir.join("config").join("ingest.yaml"), format!("timezone: {ZONE}\n")).unwrap();
    std::fs::write(dir.join("config").join("actor.yaml"), "human_actor: student\n").unwrap();
    dir
}

/// Set `path`'s modified time to `ts` (RFC 3339).
fn set_mtime(path: &Path, ts: &str) {
    let at: jiff::Timestamp = ts.parse().unwrap();
    let file = std::fs::File::options().write(true).open(path).unwrap();
    file.set_modified(std::time::SystemTime::from(at)).unwrap();
}

/// `path`'s modified time as the journal stamps one (`journal::now_ts`).
fn mtime_ts(path: &Path) -> String {
    let modified = std::fs::metadata(path).unwrap().modified().unwrap();
    knowlu_engine::journal::now_ts(Some(jiff::Timestamp::try_from(modified).unwrap()))
}

/// The vault-local date of a journal `ts`.
fn local_date(ts: &str) -> String {
    let at: jiff::Timestamp = ts.parse().unwrap();
    at.to_zoned(jiff::tz::TimeZone::get(ZONE).unwrap()).date().to_string()
}

fn append(vault: &Path, spec: knowlu_engine::journal::NewRecord<'_>) {
    let mut rec = knowlu_engine::journal::make_record(spec).unwrap();
    knowlu_engine::journal::Journal::new(vault).append(&mut rec).unwrap();
}

/// The wizard's `system:migration` seed (`app/src/scaffold.rs`), which `detect_external` needs.
fn seed_migration(vault: &Path) {
    std::fs::write(
        vault.join("archive").join("_migrated.md"),
        "---\nid: note_00000000m1\ntitle: Vault created\nstatus: archived\n---\n\nSeed.\n",
    )
    .unwrap();
    set_mtime(&vault.join("archive").join("_migrated.md"), WIZARD_TS);
    let mut spec = knowlu_engine::journal::NewRecord::new("create", "archive/_migrated.md", "system:migration", "cli");
    spec.id = Some("note_00000000m1");
    spec.new = serde_json::json!({"id": "note_00000000m1", "title": "Vault created", "status": "archived"});
    spec.ts = Some(WIZARD_TS.into());
    append(vault, spec);
}

/// The front matter of a class note: `slug`, a title from it, `status: active`, and `id` when given.
fn class_front(slug: &str, id: Option<&str>) -> (String, serde_json::Value) {
    let title = slug.to_uppercase().replace('-', " ");
    let mut text = String::new();
    let mut json = serde_json::Map::new();
    if let Some(id) = id {
        text.push_str(&format!("id: {id}\n"));
        json.insert("id".into(), id.into());
    }
    text.push_str(&format!("title: \"{title}\"\nslug: {slug}\nstatus: active\n"));
    json.insert("title".into(), title.into());
    json.insert("slug".into(), slug.into());
    json.insert("status".into(), "active".into());
    (format!("---\n{text}---\n\n## Grade weights\n"), serde_json::Value::Object(json))
}

/// A class note the wizard made: the file, its modified time and its `create` record, as
/// `scaffold::seed_writes` journals it (the student's token, `via: dashboard`).
fn wizard_class(vault: &Path, slug: &str, id: &str) {
    let rel = format!("courses/{slug}.md");
    let (text, whole) = class_front(slug, Some(id));
    std::fs::write(vault.join(&rel), text).unwrap();
    set_mtime(&vault.join(&rel), WIZARD_TS);
    let mut spec = knowlu_engine::journal::NewRecord::new("create", &rel, "student", "dashboard");
    spec.id = Some(id);
    spec.new = whole;
    spec.ts = Some(WIZARD_TS.into());
    append(vault, spec);
}

/// A class note made by hand: the file and its modified time, nothing in the journal.
fn hand_class(vault: &Path, slug: &str, id: Option<&str>, mtime: &str) -> PathBuf {
    let path = vault.join("courses").join(format!("{slug}.md"));
    std::fs::write(&path, class_front(slug, id).0).unwrap();
    set_mtime(&path, mtime);
    path
}

fn rank(vault: &Path) -> Output {
    let out = Command::new(binary())
        .args(["rank", "--vault"])
        .arg(vault)
        .args(["--today", TODAY, "--now", NOW, "--runner", "manual"])
        .output()
        .expect("run knowlu-engine rank");
    assert!(out.status.success(), "rank failed: {out:?}");
    out
}

/// The `courses` region's slugs in slot order (`c1`, `c2`, ...), from `surface`.
fn slot_order(vault: &Path) -> Vec<String> {
    let out = Command::new(binary())
        .args(["surface", "--vault"])
        .arg(vault)
        .args(["--view", "today", "--today", TODAY, "--now", NOW, "--build-sha", "pinned"])
        .output()
        .expect("run knowlu-engine surface");
    assert!(out.status.success(), "surface failed: {out:?}");
    let state: serde_json::Value = serde_json::from_slice(&out.stdout).expect("surface prints one JSON document");
    let mut slots: Vec<(u32, String)> = state["courses"]
        .as_array()
        .expect("a courses array")
        .iter()
        .map(|c| {
            let slot = c["slot"].as_str().unwrap().strip_prefix('c').unwrap().parse().unwrap();
            (slot, c["slug"].as_str().unwrap().to_string())
        })
        .collect();
    slots.sort();
    slots.into_iter().map(|(_, slug)| slug).collect()
}

fn order_file(vault: &Path) -> Vec<u8> {
    std::fs::read(vault.join("state").join("course-order.json")).expect("rank wrote state/course-order.json")
}

fn order_map(vault: &Path) -> serde_json::Map<String, serde_json::Value> {
    serde_json::from_slice(&order_file(vault)).expect("the order file is a JSON object")
}

/// Every journal record, in file then line order.
fn journal(vault: &Path) -> Vec<serde_json::Value> {
    let mut files: Vec<PathBuf> =
        std::fs::read_dir(vault.join("state").join("journal")).unwrap().flatten().map(|e| e.path()).collect();
    files.sort();
    files
        .iter()
        .flat_map(|f| {
            std::fs::read_to_string(f).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect::<Vec<_>>()
        })
        .collect()
}

fn note_id(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).unwrap();
    let front = text.split("---").nth(1)?;
    front.lines().find_map(|l| l.strip_prefix("id: ")).map(|s| s.trim().trim_matches('"').to_string())
}

/// Case 1. A class note with no `id:` beside two wizard-made ones. One `rank` gives it an opaque
/// id, journals an `op: create` for it (`via: external`, the student's token, stamped with the
/// file's modified time), and the order file dates its slug by that record's vault-local date; it
/// sorts by that date, then slug, so after the wizard's classes although its slug sorts first.
#[test]
fn a_hand_made_class_without_an_id_is_dated_by_its_external_create() {
    let v = scratch("noid");
    seed_migration(&v);
    wizard_class(&v, "pqr-110", "course_00000000a1");
    wizard_class(&v, "pqr-120", "course_00000000a2");
    let hand = hand_class(&v, "abc-050", None, "2025-09-02T15:00:00Z");
    assert_eq!(note_id(&hand), None, "precondition: no id");

    rank(&v);

    let id = note_id(&hand).expect("rank's id pass stamped an id");
    assert!(knowlu_engine::ids::is_id(&id), "an opaque id: {id}");
    let creates: Vec<serde_json::Value> =
        journal(&v).into_iter().filter(|r| r["op"] == "create" && r["path"] == "courses/abc-050.md").collect();
    assert_eq!(creates.len(), 1, "one create for the hand-made note: {creates:?}");
    let create = &creates[0];
    assert_eq!(create["id"], serde_json::json!(id), "{create}");
    assert_eq!(create["via"], "external", "{create}");
    assert_eq!(create["actor"], "student", "{create}");
    // The id pass rewrote the file, so its modified time is the one `detect_external` read next.
    let ts = create["ts"].as_str().expect("a ts").to_string();
    assert_eq!(ts, mtime_ts(&hand), "stamped with the file's modified time");

    let dates = order_map(&v);
    let hand_date = local_date(&ts);
    assert_eq!(
        dates,
        serde_json::json!({"abc-050": hand_date, "pqr-110": WIZARD_DATE, "pqr-120": WIZARD_DATE})
            .as_object()
            .unwrap()
            .clone(),
        "the order file dates every slug, the hand-made one by its create record's vault-local date"
    );
    // The expected order, from the file's own dates: by (date, slug).
    let mut want: Vec<(String, String)> =
        dates.iter().map(|(slug, d)| (d.as_str().unwrap().to_string(), slug.clone())).collect();
    want.sort();
    let want: Vec<String> = want.into_iter().map(|(_, slug)| slug).collect();
    assert_eq!(slot_order(&v), want, "slots follow (date, slug)");
    // Its date is the day `rank` saw it, after the wizard's day, so it follows their classes.
    assert_eq!(want, ["pqr-110", "pqr-120", "abc-050"], "dates {dates:?}");

    // A second `rank` with nothing changed journals no second create and leaves the file whole.
    let before = order_file(&v);
    rank(&v);
    let again = journal(&v).into_iter().filter(|r| r["op"] == "create" && r["path"] == "courses/abc-050.md").count();
    assert_eq!(again, 1, "no second create");
    assert_eq!(order_file(&v), before, "byte-identical after a second rank");
    let _ = std::fs::remove_dir_all(&v);
}

/// Case 2. A note brought in with its own valid opaque id and a modified time older than the
/// wizard's day: the id pass leaves it alone, so `detect_external` stamps that older time, and it
/// sorts ahead of the wizard's classes. The stamp is 03:30 UTC, the evening before in the vault's
/// zone, so the date is read in the vault's zone.
#[test]
fn a_copied_class_with_its_own_id_and_an_older_mtime_sorts_first() {
    let v = scratch("copied");
    seed_migration(&v);
    wizard_class(&v, "abc-110", "course_00000000a1");
    wizard_class(&v, "abc-120", "course_00000000a2");
    let copied = hand_class(&v, "zyx-300", Some("course_00000000b9"), "2025-08-20T03:30:00Z");

    rank(&v);

    assert_eq!(note_id(&copied).as_deref(), Some("course_00000000b9"), "its own id kept");
    let creates: Vec<serde_json::Value> =
        journal(&v).into_iter().filter(|r| r["op"] == "create" && r["path"] == "courses/zyx-300.md").collect();
    assert_eq!(creates.len(), 1, "{creates:?}");
    assert_eq!(creates[0]["via"], "external");
    assert_eq!(creates[0]["id"], "course_00000000b9");
    assert_eq!(creates[0]["ts"], "2025-08-20T03:30:00.000Z", "stamped with the file's modified time");
    assert_eq!(
        order_map(&v),
        serde_json::json!({"abc-110": WIZARD_DATE, "abc-120": WIZARD_DATE, "zyx-300": "2025-08-19"})
            .as_object()
            .unwrap()
            .clone()
    );
    assert_eq!(slot_order(&v), ["zyx-300", "abc-110", "abc-120"], "the older date sorts ahead of the wizard's");
    let _ = std::fs::remove_dir_all(&v);
}

/// Case 3. The file is exactly `{slug: "YYYY-MM-DD"}` through the crate's JSON writer and a newline,
/// and a second `rank` with nothing changed leaves it byte-identical.
#[test]
fn the_order_file_is_the_crates_json_and_a_second_rank_keeps_its_bytes() {
    let v = scratch("bytes");
    seed_migration(&v);
    wizard_class(&v, "abc-110", "course_00000000a1");
    wizard_class(&v, "abc-120", "course_00000000a2");
    hand_class(&v, "zyx-300", Some("course_00000000b9"), "2025-08-20T03:30:00Z");

    rank(&v);
    let first = order_file(&v);
    let value = serde_json::json!({"zyx-300": "2025-08-19", "abc-120": WIZARD_DATE, "abc-110": WIZARD_DATE});
    let want = format!("{}\n", dumps_value(&value));
    assert_eq!(String::from_utf8_lossy(&first), want);

    rank(&v);
    assert_eq!(order_file(&v), first, "byte-identical after a second rank");
    let _ = std::fs::remove_dir_all(&v);
}

/// Case 4. Where `detect_external` does not run, an id-less hand-made note gets its id but no
/// `create` record, so the order file leaves it out and it sorts after the dated classes, by slug.
/// `detect_external` stops before any record when the journal holds no `create` by a
/// `system:migration` actor while the vault has notes, or when `config/actor.yaml` does not read
/// as a known token (`engine/src/passes.rs`, `detect_external`).
#[test]
fn a_hand_made_class_stays_undated_where_detect_external_does_not_run() {
    for (name, migrated, actor) in [
        ("nomigration", false, "human_actor: student\n"),
        ("badactor", true, "human_actor: alice\n"),
    ] {
        let v = scratch(name);
        std::fs::write(v.join("config").join("actor.yaml"), actor).unwrap();
        if migrated {
            seed_migration(&v);
        }
        wizard_class(&v, "xyz-200", "course_00000000a1");
        wizard_class(&v, "xyz-210", "course_00000000a2");
        // The older modified time is on the later slug: an undated note sorts by slug, not by it.
        let older = hand_class(&v, "abc-095", None, "2025-07-01T15:00:00Z");
        let newer = hand_class(&v, "abc-090", None, "2025-09-01T15:00:00Z");

        rank(&v);

        for path in [&older, &newer] {
            assert!(note_id(path).is_some_and(|id| knowlu_engine::ids::is_id(&id)), "{name}: {path:?} has an id");
        }
        let hand_creates = journal(&v)
            .into_iter()
            .filter(|r| r["op"] == "create" && r["path"].as_str().is_some_and(|p| p.starts_with("courses/abc-")))
            .count();
        assert_eq!(hand_creates, 0, "{name}: no create for a hand-made note");
        assert_eq!(
            order_map(&v),
            serde_json::json!({"xyz-200": WIZARD_DATE, "xyz-210": WIZARD_DATE}).as_object().unwrap().clone(),
            "{name}: the undated notes are left out"
        );
        assert_eq!(slot_order(&v), ["xyz-200", "xyz-210", "abc-090", "abc-095"], "{name}: undated after, by slug");
        let _ = std::fs::remove_dir_all(&v);
    }
}
