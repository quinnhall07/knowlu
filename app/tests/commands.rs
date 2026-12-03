use std::path::{Path, PathBuf};
use serde_json::json;
use knowlu::state::{resolve_vault, ConsoleState};
use knowlu::commands::{
    answer_card_inner, backup_now_inner, close_info_inner, console_ctx, create_task_inner, decide_inner,
    delete_note_inner, get_settings_inner, mark_seen_inner, note_inner, open_issue_inner,
    dropped_events_inner, profile_inner, resolve_issue_inner, set_body_inner, set_fields_inner, set_interests_inner,
    set_preferences_inner, set_settings_inner, state_inner, sync_inner, ui_event_inner, remove_lane_date_inner,
    source_reads_inner, update_times_inner, set_update_times_inner, export_vault_inner,
    closed_tasks_inner,
};
use knowlu::scheduler::{lock, LiveSlot, RunSummary, Scheduler};

/// Every journal record across `state/journal/*.jsonl`, parsed. Files are CRLF (translate on
/// read per the repo's line-ending rule) and one JSON object per line.
fn journal_records(v: &Path) -> Vec<serde_json::Value> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(v.join("state/journal")).unwrap().flatten() {
        let text = std::fs::read_to_string(e.path()).unwrap().replace("\r\n", "\n");
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            out.push(serde_json::from_str(line).unwrap());
        }
    }
    out
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("qo-console-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    copy(Path::new("../engine/tests/fixtures/vault-full"), &dir);
    dir
}
fn copy(from: &Path, to: &Path) { std::fs::create_dir_all(to).unwrap(); for e in std::fs::read_dir(from).unwrap().flatten() { let p = e.path(); let t = to.join(e.file_name()); if p.is_dir() { copy(&p, &t); } else { std::fs::copy(&p, &t).unwrap(); } } }

#[test]
fn resolve_vault_prefers_the_flag_then_a_vault_shaped_cwd_then_refuses_by_name() {
    let v = scratch("resolve");
    assert_eq!(resolve_vault(Some(v.to_str().unwrap()), Path::new("C:\\nowhere")).unwrap(), v);
    assert_eq!(resolve_vault(None, &v).unwrap(), v);
    let err = resolve_vault(None, &std::env::temp_dir()).unwrap_err();
    assert!(err.contains("--vault") && err.contains("config/planning.yaml"), "{err}");
}

#[test]
fn state_returns_the_envelope_with_the_read_model_and_never_writes() {
    let v = scratch("state");
    let before = std::fs::read(v.join("tasks").join("ph-106-exam-1-prep.md")).unwrap();
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join("qo-console-appdata"));
    let env = state_inner(&cs, "today").unwrap();
    assert_eq!(env["ok"], true);
    assert_eq!(env["state"]["schema"], 1);
    assert_eq!(env["state"]["verdict"]["active"], 5);
    assert!(env["state"]["topline"]["console_build"].is_string());
    assert_eq!(std::fs::read(v.join("tasks").join("ph-106-exam-1-prep.md")).unwrap(), before);
    let bad = state_inner(&cs, "tomorrow").unwrap();
    assert_eq!(bad["ok"], false);
    assert!(bad["error"].as_str().unwrap().contains("tomorrow"));
}

/// D7 / §6: between Finish and the first `rank` a vault has no read model, and the window painted
/// nothing for about a minute — a white page with an error line in it. The envelope now carries a
/// block that says so, with the steps the slot has finished, and the page has a sentence for it.
#[test]
fn a_vault_with_no_read_model_yet_carries_the_first_run_block() {
    let v = scratch("firstrun");
    assert!(!v.join("state").join("today.md").exists(), "this vault has never been ranked");
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-console-appdata-firstrun-{}", std::process::id())));
    // R-C1c-plan-1, the premise tested rather than assumed: the read model builds fine without
    // `state/today.md` (`surface::build_state` has no failure path), so `ok` is true and the BLOCK
    // — not a failed envelope — is what the page keys on.
    let env = state_inner(&cs, "today").unwrap();
    assert_eq!(env["ok"], true);
    let sch = Scheduler::default();
    let fr = knowlu::commands::first_run_value(&cs, &sch).expect("a vault with no today.md carries it");
    assert_eq!(fr["running"], false);
    // No slot has run yet: an empty list, never an invented step.
    assert_eq!(fr["steps"], json!([]));

    *lock(&sch.last) = Some(RunSummary {
        started: "2026-09-22T19:14:37Z".into(),
        ended: "2026-09-22T19:15:38Z".into(),
        steps: vec![("coursework".into(), 0), ("judge (skipped: no entitlement)".into(), 0)],
        ok: true,
        engine_ok: true,
        late: false,
        reason: None,
        attempts: 1,
    });
    let fr = knowlu::commands::first_run_value(&cs, &sch).expect("still no read model");
    assert_eq!(fr["steps"][1][0], "judge (skipped: no entitlement)");
    assert_eq!(fr["steps"][1][1], 0);

    // …and the moment `rank` has written the day, the block is gone and the page paints normally.
    std::fs::create_dir_all(v.join("state")).unwrap();
    std::fs::write(v.join("state").join("today.md"), b"# Today\n").unwrap();
    assert!(knowlu::commands::first_run_value(&cs, &sch).is_none());
}

/// R-C1c-8: while a slot runs, the block carries what `Scheduler.live` has published (the steps
/// that have landed and the one in progress), never `Scheduler.last`, which belongs to an earlier
/// slot and is written only when a slot ends. With no slot running it is `last`'s steps, as before,
/// and nothing is in progress.
#[test]
fn the_first_run_block_reads_the_live_slot_while_one_runs_and_the_last_one_after() {
    let v = scratch("firstrun-live");
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-console-appdata-firstrun-live-{}", std::process::id())));
    let sch = Scheduler::default();
    *lock(&sch.last) = Some(RunSummary {
        started: "2026-09-22T19:14:37Z".into(),
        ended: "2026-09-22T19:15:38Z".into(),
        steps: vec![("coursework".into(), 0), ("rank".into(), 1)],
        ok: false,
        engine_ok: false,
        late: false,
        reason: None,
        attempts: 1,
    });
    *lock(&sch.live) = LiveSlot { steps: vec![("coursework".into(), 0)], current: Some("judge".into()) };
    *lock(&sch.running) = true;
    let fr = knowlu::commands::first_run_value(&cs, &sch).expect("no read model yet");
    assert_eq!(fr["running"], true);
    assert_eq!(fr["current"], "judge", "the step in progress: {fr}");
    assert_eq!(fr["steps"], json!([["coursework", 0]]), "the live steps, not the last slot's: {fr}");

    *lock(&sch.running) = false;
    let fr = knowlu::commands::first_run_value(&cs, &sch).expect("still no read model");
    assert_eq!(fr["running"], false);
    assert_eq!(fr.get("current"), Some(&serde_json::Value::Null), "nothing is in progress: {fr}");
    assert_eq!(fr["steps"], json!([["coursework", 0], ["rank", 1]]), "the ended slot's steps: {fr}");
    let _ = std::fs::remove_dir_all(&v);
}

/// The C1c Task 5 live proof (2026-09-23) found no first-run line on screen, and the test above
/// only reaches `first_run_value`. This drives the whole envelope the `state` command hands the
/// page (`commands::state_envelope`, which the `#[tauri::command]` is one call to) over a vault made
/// the way the wizard makes one (`scaffold::create_vault`: config, the seed task, nothing ranked),
/// with a slot in flight as there was live. `attach_scheduler` runs after the block is attached;
/// this proves it leaves the block alone and still fills the topline.
#[test]
fn the_state_command_carries_the_first_run_block_on_a_wizard_made_vault() {
    let parent = std::env::temp_dir().join(format!("qo-console-firstrun-envelope-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&parent);
    std::fs::create_dir_all(&parent).unwrap();
    let v = parent.join("Fall 2026");
    let plan = knowlu::scaffold::VaultPlan {
        profile_id: knowlu::profiles::id_for(&v),
        ics_url: None,
        personal_calendar: None,
        google_calendar: false,
        timezone: "America/Chicago".into(),
        slots: vec!["12:00".into(), "18:00".into()],
        device: "M".into(),
        campus: "none".into(),
        campus_choice: Default::default(),
        zybooks: false,
        vhl: false,
        zybooks_courses: Vec::new(),
        vhl_sections: Vec::new(),
        zybooks_ignore: Vec::new(),
        course_map: Vec::new(),
        courses: Vec::new(),
        api_base: knowlu::account::api_base(),
        anon_key: "anon".into(),
        account_id: "acc-1".into(),
        human_actor: knowlu_engine::journal::HUMAN_ACTOR,
    };
    knowlu::scaffold::create_vault(&v, &plan).unwrap();
    assert!(!v.join("state").join("today.md").exists(), "a wizard-made vault has never been ranked");
    let cs = ConsoleState::open(v.clone(), parent.join("appdata"));
    let sch = Scheduler::default();
    *lock(&sch.running) = true;

    let env = knowlu::commands::state_envelope(&cs, &sch, "today");
    assert_eq!(env["ok"], true, "{env}");
    assert_eq!(env["first_run"]["running"], true, "{env}");
    assert_eq!(env["first_run"]["steps"], json!([]), "a slot in flight has recorded nothing yet");
    // R-C1c-8's shape: the step in progress rides on the block too, null until a step starts.
    assert_eq!(env["first_run"].get("current"), Some(&serde_json::Value::Null), "{env}");
    assert!(env["state"]["must_do"].is_object(), "the day is built and painted behind the block");
    assert!(env["state"]["topline"]["scheduler"].is_object(), "attach_scheduler still ran: {env}");

    // `rank` writes the day: the block stops coming, and nothing else about the envelope changes.
    std::fs::write(v.join("state").join("today.md"), b"# Today\n").unwrap();
    let env = knowlu::commands::state_envelope(&cs, &sch, "today");
    assert!(env.get("first_run").is_none(), "{env}");
    assert_eq!(env["ok"], true);
    let _ = std::fs::remove_dir_all(&parent);
}

#[test]
fn note_finds_a_note_by_id_and_mark_seen_moves_the_delta_window() {
    let v = scratch("note");
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-console-appdata-{}", std::process::id())));
    let s = state_inner(&cs, "today").unwrap();
    let id = s["state"]["must_do"]["groups"][0]["rows"][0]["id"].as_str().unwrap().to_string();
    let n = note_inner(&cs, &id).unwrap();
    assert_eq!(n["ok"], true);
    assert_eq!(n["note"]["folder"], "tasks");
    let m = mark_seen_inner(&cs).unwrap();
    assert_eq!(m["ok"], true);
    let after = state_inner(&cs, "today").unwrap();
    assert_eq!(after["state"]["delta"]["since_kind"], "seen");
}

#[test]
fn settings_round_trip_and_the_profile_id_is_derived_not_named() {
    use knowlu::state::Settings;
    let d = std::env::temp_dir().join(format!("qo-settings-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap();
    let p = d.join("settings.json");
    let (s, err) = Settings::load(&p, std::path::Path::new(r"C:\anywhere\vault"));
    assert!(err.is_none(), "a missing settings file is not an error: {err:?}");
    assert!(s.profile_id.starts_with("profile_") && s.profile_id.len() == "profile_".len() + 10, "{}", s.profile_id);
    assert!(s.backup_dir.is_none() && s.autostart && s.quit_at.is_none());
    let mut s2 = s.clone(); s2.backup_dir = Some(d.join("bk")); s2.save(&p).unwrap();
    let (s3, err2) = Settings::load(&p, std::path::Path::new(r"C:\anywhere\vault"));
    assert!(err2.is_none(), "{err2:?}");
    assert_eq!(s3, s2);
}

#[test]
fn a_corrupt_settings_file_reports_an_error_and_falls_back_to_defaults() {
    use knowlu::state::ConsoleState;
    let data = std::env::temp_dir().join(format!("qo-corrupt-settings-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&data); std::fs::create_dir_all(&data).unwrap();
    std::fs::write(data.join("settings.json"), "{not json").unwrap();
    let v = scratch("corrupt-settings");
    let cs = ConsoleState::open(v.clone(), data);
    let err = cs.settings_error.as_ref().expect("a corrupt settings.json must report an error");
    assert!(err.contains("settings.json"), "{err}");
    let s = cs.settings.lock().unwrap();
    assert_eq!(s.profile_id, knowlu_engine::ids::derived_id("profile", &v.to_string_lossy()));
    assert!(s.backup_dir.is_none() && s.autostart && s.quit_at.is_none());
}

/// Fix round 1, review M4. `last_error` alone leaves a lapsed subscription or a signed-out machine
/// invisible in a support report — a skip carries no `last_error`, and `HistoryStatus` (Task 10's
/// predecessor) had no skip state to have missed in the first place.
#[test]
fn diagnostics_text_names_a_skipped_sync_as_well_as_a_failed_one() {
    use knowlu::{state::ConsoleState, tray::diagnostics_text};
    let v = scratch("diag-skip");
    // Final review M3: a PID-keyed folder a reused PID would find again (`cea59a9`'s pattern) —
    // start clean and leave nothing behind.
    let data = std::env::temp_dir().join(format!("qo-diag-skip-data-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&data);
    let cs = ConsoleState::open(v.clone(), data.clone());
    *cs.sync.lock().unwrap() = knowlu_engine::sync::SyncStatus {
        ok: false,
        at: Some(knowlu_engine::journal::now_ts(None)),
        lines: vec![],
        last_error: None,
        skipped: Some("no entitlement".to_string()),
    };
    let t = diagnostics_text(&cs);
    assert!(t.contains("sync skipped: no entitlement"), "a lapsed subscription must be visible in the diagnostics blob: {t}");
    drop(cs);
    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn diagnostics_text_carries_no_note_title() {
    use knowlu::{state::ConsoleState, tray::diagnostics_text};
    let v = scratch("diag");
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-diag-data-{}", std::process::id())));

    // Plant an `end` run record whose summary carries a real note *filename* the way the engine
    // actually writes one (`src/cli.rs`'s `an_unreadable_note_is_counted_and_named_in_the_summary`:
    // `"... 1 unreadable: bad.md"`) — the fixture's own run records (none, in vault-full) can never
    // exercise this path, so the redaction guarantee has to be tested against a planted one.
    let mut record = serde_json::json!({
        "run_id": "local-diagnostics-redaction-test",
        "phase": "end",
        "runner": "local",
        "ts": knowlu_engine::journal::now_ts(None),
        "device": "test",
        "result": "WARN",
        "summary": "today.md refreshed (5 active; 1 unreadable: ph-106-exam-1-prep.md)",
        "git_after": serde_json::Value::Null,
        "steps": [],
        "journal_records": 0,
        "seq": 999999999i64
    }).as_object().unwrap().clone();
    knowlu_engine::runs::Runs::new(&v).append(&mut record).unwrap();

    let t = diagnostics_text(&cs);
    assert!(t.contains("Knowlu") && t.contains("build "), "{t}");
    assert!(!t.contains("PH 106"), "a task title leaked into diagnostics: {t}");
    assert!(t.contains("<note>"), "the planted run summary's note filename must be redacted: {t}");
    assert!(!t.contains("ph-106"), "a note filename leaked into diagnostics: {t}");
}

#[test]
fn set_fields_journals_a_quinn_dashboard_record_and_returns_fresh_state() {
    let v = scratch("set");
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-set-data-{}", std::process::id())));
    let id = first_id(&cs);
    let mut f = serde_json::Map::new(); f.insert("importance".into(), json!(1)); f.insert("title".into(), json!("Exam 1: prep, part 2"));
    let env = set_fields_inner(&cs, "today", &id, f).unwrap();
    assert_eq!(env["ok"], true, "{env}");
    let text = std::fs::read_to_string(v.join("tasks/ph-106-exam-1-prep.md")).unwrap();
    assert!(text.contains("importance: 1") && (text.contains("title: 'Exam 1: prep, part 2'") || text.contains("title: \"Exam 1: prep, part 2\"")), "{text}");
    let journal = std::fs::read_dir(v.join("state/journal")).unwrap().flatten().map(|e| std::fs::read_to_string(e.path()).unwrap()).collect::<String>();
    assert!(journal.contains("\"actor\": \"quinn\"") && journal.contains("\"via\": \"dashboard\""));
    assert_eq!(env["state"]["schema"], 1);
    assert!(knowlu_engine::journal::VIAS.contains(&"dashboard"));
}

/// A `vault-full` copy that states the new token, as every vault the wizard now makes does.
fn student_scratch(name: &str) -> PathBuf {
    let v = scratch(name);
    knowlu_engine::journal::create_actor_file(&v, knowlu_engine::journal::HUMAN_ACTOR).unwrap();
    v
}

/// Ruling 11, and the 09-23 plan's deferred M-2 pin: the console's context and the engine's
/// judge-once query agree on who the student is. A console `set` on a `student` vault is journalled
/// as `student`, `journal::human_set` finds it, and a judged agent write is then refused over it.
#[test]
fn console_writes_on_a_student_vault_are_student_and_frozen_against_agents() {
    let v = student_scratch("student-set");
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-student-set-data-{}", std::process::id())));
    let id = first_id(&cs);
    let mut f = serde_json::Map::new(); f.insert("importance".into(), json!(1));
    let env = set_fields_inner(&cs, "today", &id, f).unwrap();
    assert_eq!(env["ok"], true, "{env}");
    let set = journal_records(&v).into_iter().find(|r| r["field"] == "importance").expect("the console's set");
    assert_eq!((set["actor"].as_str(), set["via"].as_str()), (Some("student"), Some("dashboard")), "{set}");
    assert!(knowlu_engine::journal::Journal::new(&v).human_set(&id, "importance").is_some(), "judge-once sees the student's set");

    let agent = knowlu_engine::write::WriteContext::new("agent:knowlu.enrich", "local-runner");
    let opts = knowlu_engine::write::WriteOpts { judged: true, ..Default::default() };
    let res = knowlu_engine::write::write_literals(&v, &id, &[("importance".into(), "5".into())], &agent, &mut knowlu_engine::journal::Journal::new(&v), &opts).unwrap();
    assert!(res.written.is_empty(), "the agent must not write over the student's decision");
    assert!(res.skipped["importance"].starts_with("judge-once: importance set by student at"), "{:?}", res.skipped);
}

#[test]
fn console_create_task_stamps_the_vaults_token() {
    for (v, token) in [(scratch("stamp-legacy"), "quinn"), (student_scratch("stamp-student"), "student")] {
        let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-stamp-{token}-data-{}", std::process::id())));
        let mut f = serde_json::Map::new(); f.insert("title".into(), json!("Invented reading"));
        assert_eq!(create_task_inner(&cs, "today", f).unwrap()["ok"], true);
        let text = std::fs::read_to_string(v.join("tasks/invented-reading.md")).unwrap();
        assert!(text.contains(&format!("created_by: {token}")) && text.contains(&format!("effort_source: {token}")), "{text}");
        let create = journal_records(&v).into_iter().find(|r| r["op"] == "create" && r["path"] == "tasks/invented-reading.md").unwrap();
        assert_eq!(create["actor"], token, "{create}");
    }
}

#[test]
fn console_close_info_stamps_the_vaults_token() {
    let v = student_scratch("close-student");
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-close-student-data-{}", std::process::id())));
    let path = knowlu_engine::info::open_info(
        &v,
        &knowlu_engine::info::NewInfo { title: "Invented notice", kind: "notice", body: "", opened_by: "student", close_key: None, expires: None },
        &console_ctx(&v).unwrap(),
        None,
        None,
    ).unwrap();
    let id = path.file_stem().unwrap().to_string_lossy().to_string();
    assert_eq!(close_info_inner(&cs, "today", &id).unwrap()["ok"], true);
    let closed = std::fs::read_to_string(v.join("archive").join(path.file_name().unwrap())).unwrap();
    assert!(closed.contains("closed_by: \"student\""), "{closed}");
}

/// Ruling 11: a hand-edited `config/actor.yaml` stops the student's own writes by name — `ok: false`,
/// the reader's line, the current state (surface is never gated) and not one byte changed.
#[test]
fn a_console_write_with_a_bad_actor_file_is_refused_by_name_and_writes_nothing() {
    let v = scratch("bad-actor");
    std::fs::write(v.join("config").join("actor.yaml"), "human_actor: alice\n").unwrap();
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-bad-actor-data-{}", std::process::id())));
    let id = first_id(&cs);
    let before: Vec<Vec<u8>> = ["tasks/ph-106-exam-1-prep.md"].iter().map(|p| std::fs::read(v.join(p)).unwrap()).collect();
    let journal_before = journal_records(&v);
    let mut f = serde_json::Map::new(); f.insert("importance".into(), json!(1));
    let mut t = serde_json::Map::new(); t.insert("title".into(), json!("Invented reading"));
    for env in [
        set_fields_inner(&cs, "today", &id, f).unwrap(),
        create_task_inner(&cs, "today", t).unwrap(),
        delete_note_inner(&cs, "today", &id).unwrap(),
    ] {
        assert_eq!(env["ok"], false, "{env}");
        let err = env["error"].as_str().unwrap();
        assert!(err.starts_with("config/actor.yaml: ") && err.contains("\"alice\""), "{err}");
        assert_eq!(env["state"]["schema"], 1, "a refusal still carries the current state");
    }
    assert_eq!(before, vec![std::fs::read(v.join("tasks/ph-106-exam-1-prep.md")).unwrap()]);
    assert_eq!(journal_records(&v), journal_before, "no journal record");
    assert!(!v.join("tasks/invented-reading.md").exists());
}

#[test]
fn a_non_editable_field_is_refused_with_the_current_state_and_nothing_written() {
    let v = scratch("refuse");
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-refuse-data-{}", std::process::id())));
    let id = first_id(&cs);
    let before = std::fs::read(v.join("tasks/ph-106-exam-1-prep.md")).unwrap();
    let mut f = serde_json::Map::new(); f.insert("source_uid".into(), json!("x"));
    let env = set_fields_inner(&cs, "today", &id, f).unwrap();
    assert_eq!(env["ok"], false); assert!(env["error"].as_str().unwrap().contains("source_uid"));
    assert_eq!(env["state"]["schema"], 1, "a refusal still carries the current state");
    assert_eq!(before, std::fs::read(v.join("tasks/ph-106-exam-1-prep.md")).unwrap());
}

#[test]
fn progress_100_and_status_done_land_in_one_write() {
    let v = scratch("done");
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-done-data-{}", std::process::id())));
    let id = first_id(&cs);
    let mut f = serde_json::Map::new(); f.insert("progress".into(), json!(100)); f.insert("status".into(), json!("done"));
    let env = set_fields_inner(&cs, "today", &id, f).unwrap();
    assert_eq!(env["ok"], true);
    assert!(env["state"]["closed_this_week"].as_array().unwrap().iter().any(|c| c["id"] == json!(id)), "one line in CLOSED THIS WEEK");
}

#[test]
fn create_task_defaults_and_slug_and_delete_archives() {
    let v = scratch("create");
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-create-data-{}", std::process::id())));
    let mut f = serde_json::Map::new(); f.insert("title".into(), json!("Read chapter 3: waves")); f.insert("course".into(), json!("ph-106")); f.insert("due".into(), json!("2026-09-10"));
    let env = create_task_inner(&cs, "today", f).unwrap();
    assert_eq!(env["ok"], true, "{env}");
    let path = v.join("tasks/read-chapter-3-waves.md");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("due: 2026-09-10T23:59") && text.contains("effort_hours: 1.0") && text.contains("importance: 3") && text.contains("status: active") && text.contains("created_by: quinn") && text.contains("id: task_"), "{text}");
    let id = text.lines().find_map(|l| l.strip_prefix("id: ")).unwrap().trim().to_string();
    let env = delete_note_inner(&cs, "today", &id).unwrap();
    assert_eq!(env["ok"], true);
    assert!(!path.exists() && v.join("archive/read-chapter-3-waves.md").exists(), "nothing is unlinked");
    let mut f = serde_json::Map::new(); f.insert("title".into(), json!("   "));
    assert_eq!(create_task_inner(&cs, "today", f).unwrap()["ok"], false, "title is required");
}

#[test]
fn approving_a_task_proposal_puts_the_task_in_the_returned_state() {
    let v = scratch("decide");
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-decide-data-{}", std::process::id())));
    // `task-freshman-forum.md` carries a frozen `expires: 2026-09-30` — pin "today" the same way
    // `rejecting_and_snoozing_write_the_decision_fields` does, or this test starts failing from
    // 2026-10-01 when `read_approvals` drops the card the same way it dropped the amend card here.
    cs.set_test_today(Some("2026-08-28".parse().unwrap()));
    let s = state_inner(&cs, "decisions").unwrap();
    let card = s["state"]["decisions"]["cards"].as_array().unwrap().iter().find(|c| c["kind"] == json!("task")).expect("vault-full holds a pending task proposal");
    let approval_id = card["id"].as_str().unwrap().to_string();
    let before = s["state"]["verdict"]["active"].as_i64().unwrap();
    let env = decide_inner(&cs, "today", &approval_id, "approved", "looks right", None).unwrap();
    assert_eq!(env["ok"], true, "{env}");
    assert_eq!(env["decision"]["executed"].as_array().unwrap().len(), 1);
    assert_eq!(env["state"]["verdict"]["active"].as_i64().unwrap(), before + 1, "the approved task is in the ranked list NOW, not six hours later");
    assert!(!env["state"]["decisions"]["cards"].as_array().unwrap().iter().any(|c| c["id"] == json!(approval_id)));

    // R-T9: the decision (status) is Quinn's; execution (materializing the task) is the system
    // acting on that decision, not a fresh human judgement — else `write::write_literals`'s
    // judge-once freeze would treat every field of the new task as hand-set forever.
    let stem = env["decision"]["executed"][0].as_str().unwrap();
    let task_text = std::fs::read_to_string(v.join("tasks").join(format!("{stem}.md"))).unwrap();
    let task_id = task_text.lines().find_map(|l| l.strip_prefix("id: ")).unwrap().trim().to_string();
    let records = journal_records(&v);
    let create_rec = records.iter().find(|r| r["op"] == "create" && r["id"] == json!(task_id)).expect("a create record for the materialized task");
    assert_eq!(create_rec["actor"], "agent:approvals", "{create_rec}");
    assert_eq!(create_rec["via"], "dashboard", "{create_rec}");
    let status_rec = records.iter().find(|r| r["op"] == "set" && r["field"] == "status" && r["id"] == json!(approval_id)).expect("a set record for the approval's status field");
    assert_eq!(status_rec["actor"], "quinn", "{status_rec}");
}

#[test]
fn rejecting_and_snoozing_write_the_decision_fields() {
    let v = scratch("snooze");
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-snooze-data-{}", std::process::id())));
    // `vault-full`'s two approvals carry frozen `expires:` dates (2026-09-20, 2026-09-30) — the
    // fixture is never regenerated (CLAUDE.md rule 2), so this test pins "today" to the fixture's
    // own reference date rather than racing the real clock past 2026-09-20 and losing a card
    // (`engine/src/surface.rs`'s `read_approvals` excludes a pending approval whose `expires` is
    // before today). 2026-08-28 is the date `engine/tests/fixtures/golden-today-full.md` and the
    // oracle tests' `PINNED_DATE` were generated against.
    cs.set_test_today(Some("2026-08-28".parse().unwrap()));
    let s = state_inner(&cs, "decisions").unwrap();
    let cards = s["state"]["decisions"]["cards"].as_array().unwrap().clone();
    let a = cards[0]["id"].as_str().unwrap(); let b = cards[1]["id"].as_str().unwrap();
    assert_eq!(decide_inner(&cs, "today", a, "rejected", "no", None).unwrap()["ok"], true);
    let env = decide_inner(&cs, "today", b, "snoozed", "later", Some("2099-01-01".into())).unwrap();
    assert_eq!(env["ok"], true);
    let text = std::fs::read_to_string(v.join("approvals").join(format!("{}.md", cards[1]["slug"].as_str().unwrap()))).unwrap();
    assert!(text.contains("status: snoozed") && text.contains("snooze_until: 2099-01-01") && text.contains("decision_note:"), "{text}");
    assert_eq!(decide_inner(&cs, "today", a, "maybe", "", None).unwrap()["ok"], false, "verdict is one of three words");
}

/// `ConsoleState::set_test_today` is the seam the test above relies on — proved here on its own
/// terms rather than by the side effect of another test passing. `amend-ph-106-due.md` carries a
/// frozen `expires: 2026-09-20` (never regenerated, CLAUDE.md rule 2); 2026-08-28 is before that
/// date and always will be, so pinning "today" there must keep the card in view regardless of what
/// day this suite actually runs on (`engine/src/surface.rs`'s `read_approvals` excludes a pending
/// approval once `expires` is before today).
#[test]
fn set_test_today_pins_what_the_read_model_treats_as_today() {
    let v = scratch("pin-today");
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-pin-today-data-{}", std::process::id())));
    cs.set_test_today(Some("2026-08-28".parse().unwrap()));
    let s = state_inner(&cs, "decisions").unwrap();
    let cards = s["state"]["decisions"]["cards"].as_array().unwrap();
    assert!(cards.iter().any(|c| c["kind"] == json!("amend")), "pinning today to 2026-08-28 must keep the amend approval (expires 2026-09-20) in view: {cards:?}");
}

#[test]
fn issue_flag_needs_a_category_and_snapshots_the_object_and_info_closes() {
    let v = scratch("issue");
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-issue-data-{}", std::process::id())));
    let id = first_id(&cs);
    assert_eq!(open_issue_inner(&cs, "today", &id, vec![], "x").unwrap()["ok"], false);
    let env = open_issue_inner(&cs, "today", &id, vec!["wrong-effort".into()], "12 h is too much").unwrap();
    assert_eq!(env["ok"], true, "{env}");
    assert_eq!(env["state"]["issues_panel"]["open_count"], 1);
    let issue_id = env["state"]["issues_panel"]["rows"][0]["id"].as_str().unwrap().to_string();
    assert_eq!(resolve_issue_inner(&cs, "today", &issue_id, "effort set to 6").unwrap()["state"]["issues_panel"]["open_count"], 0);

    // `vault-full/info/` holds only `.gitkeep` — plant an info item directly via the engine so
    // `close_info_inner` is actually exercised, not skipped (Task 9 review fix 2).
    knowlu_engine::info::open_info(
        &v,
        &knowlu_engine::info::NewInfo { title: "Library closes early Friday", kind: "notice", body: "", opened_by: "quinn", close_key: None, expires: None },
        &console_ctx(&v).unwrap(),
        None,
        None,
    ).unwrap();
    let s = state_inner(&cs, "today").unwrap();
    let before_count = s["state"]["nav_counts"]["good_to_know"]["count"].as_i64().unwrap();
    let info = s["state"]["good_to_know"].as_array().unwrap().first().expect("the planted info item").clone();
    let env = close_info_inner(&cs, "today", info["id"].as_str().unwrap()).unwrap();
    assert_eq!(env["ok"], true, "{env}");
    assert!(env["state"]["good_to_know"].as_array().unwrap().iter().all(|i| i["id"] != info["id"]));
    assert_eq!(env["state"]["nav_counts"]["good_to_know"]["count"].as_i64().unwrap(), before_count - 1);
}

#[test]
fn sync_on_a_vault_with_no_account_is_calm_and_backup_needs_a_folder() {
    let v = scratch("sync");
    // Both folders are keyed by PID, and a persistent machine (the self-hosted CI runner, a dev
    // laptop) reuses PIDs: a folder left by an earlier run already holds a `backup_dir` in its
    // settings, and "backup needs a folder" then fails. Start clean and leave nothing behind.
    let data = std::env::temp_dir().join(format!("qo-sync-data-{}", std::process::id()));
    let bk = std::env::temp_dir().join(format!("qo-sync-bk-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&data);
    let _ = std::fs::remove_dir_all(&bk);
    let cs = ConsoleState::open(v.clone(), data.clone());
    let env = sync_inner(&cs, "today").unwrap();
    assert_eq!(env["ok"], true);
    // C3', Task 10: `topline.sync` is the engine's `SyncStatus`, not the old git-shaped
    // `HistoryStatus` — a vault with no `config/cloud.yaml` is a calm, named skip, never an error.
    assert_eq!(env["state"]["topline"]["sync"]["skipped"], "no account");
    assert!(env["state"]["topline"]["sync"]["last_error"].is_null());
    let env = backup_now_inner(&cs, "today").unwrap();
    assert_eq!(env["ok"], false); assert!(env["error"].as_str().unwrap().contains("backup folder"));
    let mut patch = serde_json::Map::new(); patch.insert("backup_dir".into(), json!(bk.to_string_lossy()));
    assert_eq!(set_settings_inner(&cs, patch).unwrap()["ok"], true);
    let env = backup_now_inner(&cs, "today").unwrap();
    assert_eq!(env["ok"], true, "{env}");
    assert_eq!(env["state"]["topline"]["backup"]["behind_days"], 0);
    assert!(bk.join(&cs.settings.lock().unwrap().profile_id).join("vault/tasks").is_dir());
    let mut bad = serde_json::Map::new(); bad.insert("profile_id".into(), json!("me"));
    assert_eq!(set_settings_inner(&cs, bad).unwrap()["ok"], false, "only backup_dir and autostart are settable");
    drop(cs);
    let _ = std::fs::remove_dir_all(&data);
    let _ = std::fs::remove_dir_all(&bk);
}

// R-T10 (Task 10 review): `serde_json::Map` iterates alphabetically, so "autostart" is applied
// before the refusal on "zzz_unknown" is reached — `set_settings_inner` must validate the whole
// patch before touching the live settings guard or the file on disk, else a bad patch that
// happens to fail on a later-sorting key still leaves a stray mutation behind.
#[test]
fn set_settings_validates_the_whole_patch_before_touching_anything() {
    let v = scratch("settings-validate");
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-settings-validate-data-{}", std::process::id())));
    // Establish a real settings file first so "unchanged" below is a real byte comparison, not
    // just "still missing".
    let mut seed = serde_json::Map::new(); seed.insert("autostart".into(), json!(true));
    assert_eq!(set_settings_inner(&cs, seed).unwrap()["ok"], true);
    let before = std::fs::read(&cs.settings_path).unwrap();

    let mut patch = serde_json::Map::new();
    patch.insert("autostart".into(), json!(false));
    patch.insert("zzz_unknown".into(), json!(1));
    let env = set_settings_inner(&cs, patch).unwrap();
    assert_eq!(env["ok"], false, "{env}");
    assert!(env["error"].as_str().unwrap().contains("zzz_unknown"), "{env}");

    let g = get_settings_inner(&cs).unwrap();
    assert_eq!(g["settings"]["autostart"], true, "autostart must not have flipped: the whole patch failed");
    assert_eq!(std::fs::read(&cs.settings_path).unwrap(), before, "a refused patch must leave the settings file untouched");

    let mut bad_type = serde_json::Map::new(); bad_type.insert("backup_dir".into(), json!(5));
    let env2 = set_settings_inner(&cs, bad_type).unwrap();
    assert_eq!(env2["ok"], false, "{env2}");
    assert!(env2["error"].as_str().unwrap().contains("backup_dir"), "{env2}");
}

/// M1 grades spec §2, §3 and §9 (T9 finding 3): *Hide grades* is a settings row like the others,
/// through `set_settings`, so the console's grades commands stay four. Its flag lives in
/// `grades.json` beside `settings.json` and never in it. A patch that carries only it leaves
/// `settings.json` byte for byte, and a bad value, or a refused key in the same patch, writes
/// neither file.
#[test]
fn set_settings_hides_grades_in_grades_json_and_never_in_settings_json() {
    use knowlu::grades::{status_for, GradesPrefs};
    let v = scratch("settings-grades-hidden");
    let data = std::env::temp_dir().join(format!("qo-settings-grades-hidden-data-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&data);
    let cs = ConsoleState::open(v.clone(), data.clone());
    let mut seed = serde_json::Map::new(); seed.insert("autostart".into(), json!(true));
    assert_eq!(set_settings_inner(&cs, seed).unwrap()["ok"], true);
    let settings_before = std::fs::read(&cs.settings_path).unwrap();
    let patch = |pairs: &[(&str, serde_json::Value)]| pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect::<serde_json::Map<_, _>>();

    let env = set_settings_inner(&cs, patch(&[("grades_hidden", json!(true))])).unwrap();
    assert_eq!(env["ok"], true, "{env}");
    assert!(GradesPrefs::load(&data).hidden, "grades.json holds the flag");
    assert_eq!(status_for(None, "", &data, &v)["hidden"], json!(true), "grades_status reports it");
    assert_eq!(std::fs::read(&cs.settings_path).unwrap(), settings_before, "settings.json is never touched by Hide grades");

    let env = set_settings_inner(&cs, patch(&[("grades_hidden", json!("yes"))])).unwrap();
    assert_eq!(env["ok"], false, "{env}");
    assert!(env["error"].as_str().unwrap().contains("grades_hidden"), "{env}");
    let env = set_settings_inner(&cs, patch(&[("grades_hidden", json!(false)), ("zzz_unknown", json!(1))])).unwrap();
    assert_eq!(env["ok"], false, "{env}");
    assert!(GradesPrefs::load(&data).hidden, "a refused patch changes neither file");

    assert_eq!(set_settings_inner(&cs, patch(&[("grades_hidden", json!(false))])).unwrap()["ok"], true);
    assert!(!GradesPrefs::load(&data).hidden, "and the student can show grades again");
    assert_eq!(std::fs::read(&cs.settings_path).unwrap(), settings_before);
    drop(cs);
    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn ui_events_land_ids_only_and_refuse_text() {
    let v = scratch("uiev");
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-uiev-data-{}", std::process::id())));
    let id = first_id(&cs);
    assert_eq!(ui_event_inner(&cs, "object_seen", "today", Some(id.clone()), Some("task".into()), Some(2100))["ok"], true);
    assert_eq!(ui_event_inner(&cs, "object_seen", "today", Some("Exam prep".into()), None, None)["ok"], false);
    assert_eq!(ui_event_inner(&cs, "typed", "today", None, None, None)["ok"], false);
    let files: Vec<_> = std::fs::read_dir(v.join("state/events-ui")).unwrap().flatten().collect();
    assert_eq!(files.len(), 1);
    let text = std::fs::read_to_string(files[0].path()).unwrap();
    assert_eq!(text.lines().count(), 1); assert!(text.contains(&cs.session) && !text.contains("Exam"));
}

// C3', Task 10: `vault_head` and `engine_newer` left with git (H9b) — they compared the vault's git
// HEAD against this build, and a vault has not been a git repository since cloud design §4.1. The
// two tests that exercised them (`engine_newer_compares_the_console_build_with_the_vaults_head_and_
// is_false_without_a_repo`, `engine_newer_is_true_only_when_a_present_head_differs_from_the_console_
// build`) go with them — `state::refresh_head` and `ConsoleState::head_sha` no longer exist.

/// The topline's `sync` key is the engine's own `SyncStatus`, copied through verbatim rather than
/// assembled field by field in `commands.rs` (console spec §3.1: nothing here computes) — every
/// field `SyncStatus` carries round-trips exactly, including one this test sets by hand so the
/// assertion is not just "whatever a scratch vault happens to produce" (the case the sync test above
/// already covers).
#[test]
fn topline_sync_is_the_engines_sync_status_verbatim() {
    let v = scratch("sync-verbatim");
    // Final review M3: start clean and leave nothing behind (`cea59a9`'s pattern).
    let data = std::env::temp_dir().join(format!("qo-sync-verbatim-data-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&data);
    let cs = ConsoleState::open(v.clone(), data.clone());
    let status = knowlu_engine::sync::SyncStatus {
        ok: true,
        at: Some("2026-09-24T07:00:00.000Z".to_string()),
        lines: vec!["sync: 1 record(s) and 0 note(s) down; 1 applied, 0 card(s), 0 refused".to_string()],
        last_error: None,
        skipped: None,
    };
    *cs.sync.lock().unwrap() = status.clone();
    let s = state_inner(&cs, "today").unwrap();
    let expected = serde_json::to_value(&status).unwrap();
    assert_eq!(s["state"]["topline"]["sync"], expected, "the wire value must be exactly SyncStatus's own serialisation");
    assert!(s["state"]["topline"].get("vault_head").is_none(), "vault_head left with git");
    assert!(s["state"]["topline"].get("engine_newer").is_none(), "engine_newer left with git");
    assert!(s["state"]["topline"].get("auto_sync").is_none(), "auto_sync left with git");
    drop(cs);
    let _ = std::fs::remove_dir_all(&data);
}

// The brief's `first_id` reads `state["must_do"]["groups"][0]["rows"][0]["id"]` — the first
// Overdue row by wall-clock "now". That group's membership is wall-clock-dependent (must_do only
// holds items with slack <= 0), and every other fixture task's `due` in `vault-full` has since
// fallen behind "today", pushing `ph-106-exam-1-prep.md` (due 2026-09-25, still ahead) out of
// position zero and breaking the hardcoded `tasks/ph-106-exam-1-prep.md` assertions above. The
// tests care about *which specific note* gets written, not about ranking, so this resolves that
// same fixture note's id directly instead of depending on group order (Task 8 deviation).
fn first_id(cs: &ConsoleState) -> String {
    let text = std::fs::read_to_string(cs.vault.join("tasks/ph-106-exam-1-prep.md")).unwrap();
    text.lines().find_map(|l| l.strip_prefix("id: ")).unwrap().trim().to_string()
}

/// B1 (console spec §8/§9): a console write and the engine's `sync::run_lines_with` must never
/// interleave — a pull can write a note it has never seen or file an amend card while a write is
/// single-line surgery on a note it has just read. `ConsoleState::vault_io` is the one lock both
/// take; `run_sync` holds it for the whole of the engine call, so holding it here from a test
/// thread stands in for a sync in flight and the write has to wait for it.
#[test]
fn a_write_waits_for_the_vault_lock_a_sync_would_be_holding() {
    use std::sync::Arc;
    use std::time::{Duration, Instant};
    let v = scratch("vaultio");
    let cs = Arc::new(ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-vaultio-data-{}", std::process::id()))));
    let id = first_id(&cs);

    let held = cs.vault_io.lock().unwrap();   // stands in for `run_sync`'s hold
    let writer = {
        let cs = Arc::clone(&cs);
        std::thread::spawn(move || {
            let started = Instant::now();
            let mut f = serde_json::Map::new();
            f.insert("importance".into(), json!(2));
            let env = set_fields_inner(&cs, "today", &id, f).unwrap();
            (started.elapsed(), env)
        })
    };
    std::thread::sleep(Duration::from_millis(200));
    assert!(!writer.is_finished(), "the write must not have landed while the vault lock was held");
    drop(held);

    let (waited, env) = writer.join().unwrap();
    assert_eq!(env["ok"], true, "…and it goes through the moment the lock is free: {env}");
    assert!(waited >= Duration::from_millis(150), "the write actually waited on the lock, not raced past it: {waited:?}");
    let text = std::fs::read_to_string(v.join("tasks/ph-106-exam-1-prep.md")).unwrap();
    assert!(text.contains("importance: 2"), "{text}");

    // Plan 2 Task 5 (F11): a backup walks and copies the WHOLE working tree — the same tree a sync
    // rewrites — so `backup_now_inner` joins `vault_io` too. Before this it read the vault while a
    // rebase was mid-checkout and mirrored a mixture of two commits.
    let bdir = std::env::temp_dir().join(format!("qo-vaultio-backup-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&bdir);
    { let mut s = cs.settings.lock().unwrap(); s.backup_dir = Some(bdir.clone()); }
    let held = cs.vault_io.lock().unwrap();
    let backer = {
        let cs = Arc::clone(&cs);
        std::thread::spawn(move || {
            let started = Instant::now();
            let env = backup_now_inner(&cs, "today").unwrap();
            (started.elapsed(), env)
        })
    };
    std::thread::sleep(Duration::from_millis(200));
    assert!(!backer.is_finished(), "the backup must not have run while the vault lock was held");
    drop(held);

    let (waited, env) = backer.join().unwrap();
    assert_eq!(env["ok"], true, "…and it goes through the moment the lock is free: {env}");
    assert!(waited >= Duration::from_millis(150), "the backup actually waited on the lock, not raced past it: {waited:?}");
    let _ = std::fs::remove_dir_all(&bdir);
}

/// B8: `status` is what every filter, horizon and `closed_this_week` read. `literal_for` would
/// turn a JSON `null` into the literal `null`, which parses as an absent status and drops the note
/// out of every view at once — so it is refused by name, before any literal is built, and nothing
/// is written.
#[test]
fn a_null_status_is_refused_and_the_note_is_untouched() {
    let v = scratch("nullstatus");
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-nullstatus-data-{}", std::process::id())));
    let id = first_id(&cs);
    let before = std::fs::read(v.join("tasks/ph-106-exam-1-prep.md")).unwrap();
    let mut f = serde_json::Map::new();
    f.insert("status".into(), serde_json::Value::Null);
    let env = set_fields_inner(&cs, "today", &id, f).unwrap();
    assert_eq!(env["ok"], false, "{env}");
    assert_eq!(env["error"], "status cannot be empty");
    assert_eq!(env["state"]["schema"], 1, "a refusal still carries the current state");
    assert_eq!(before, std::fs::read(v.join("tasks/ph-106-exam-1-prep.md")).unwrap());
    // A real status still writes, so the refusal is about `null` and not about the field.
    let mut ok = serde_json::Map::new();
    ok.insert("status".into(), json!("done"));
    assert_eq!(set_fields_inner(&cs, "today", &id, ok).unwrap()["ok"], true);
}

/// The note behind `first_id`, read through the engine's one note reader — `None` if it cannot be.
fn fixture_title_and_status(v: &Path) -> Option<(String, String)> {
    let text = knowlu_engine::pystr::read_text(&v.join("tasks/ph-106-exam-1-prep.md")).ok()?;
    let (meta, _) = knowlu_engine::models::split_frontmatter(&text).ok()?;
    let get = |k: &str| knowlu_engine::yaml::get(&meta, k).and_then(knowlu_engine::yaml::text);
    Some((get("title")?, get("status")?))
}

/// A reviewer's probe: `title: "a---b"` broke the note — it wrote once and then neither read nor
/// took a second edit. A title with dashes is legitimate text and must round-trip; a line break
/// that would reach the note raw is refused by name with nothing written.
#[test]
fn a_title_with_dashes_or_a_line_break_never_breaks_the_note() {
    // `to_literal` escapes `\n`; it leaves U+2028 raw, and a note reads that back intact.
    for (n, title) in ["a---b", "--- x", "line one\nline two", "pasted\u{2028}from a PDF"].into_iter().enumerate() {
        let v = scratch(&format!("dashes{n}"));
        let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-dashes{n}-data-{}", std::process::id())));
        let id = first_id(&cs);
        let mut f = serde_json::Map::new(); f.insert("title".into(), json!(title));
        let env = set_fields_inner(&cs, "today", &id, f).unwrap();
        assert_eq!(env["ok"], true, "{title:?}: {env}");
        assert_eq!(fixture_title_and_status(&v), Some((title.to_string(), "active".to_string())), "{title:?}");
        assert_eq!(note_inner(&cs, &id).unwrap()["ok"], true, "{title:?}: the note must still be found");
        // The second edit is the one the probe broke.
        let mut again = serde_json::Map::new(); again.insert("status".into(), json!("done"));
        let env = set_fields_inner(&cs, "today", &id, again).unwrap();
        assert_eq!(env["ok"], true, "{title:?}: second edit: {env}");
        assert_eq!(fixture_title_and_status(&v), Some((title.to_string(), "done".to_string())), "{title:?}");
    }
    // A raw `\n` or `\r` in a verbatim field (passed through as the literal) is refused.
    for (n, (field, value)) in [("due", "2026-10-01\n---"), ("due", "2026-10-01\r2026-10-02")].into_iter().enumerate() {
        let v = scratch(&format!("breaks{n}"));
        let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-breaks{n}-data-{}", std::process::id())));
        let id = first_id(&cs);
        let before = std::fs::read(v.join("tasks/ph-106-exam-1-prep.md")).unwrap();
        let records = journal_records(&v).len();
        let mut f = serde_json::Map::new(); f.insert(field.into(), json!(value));
        let env = set_fields_inner(&cs, "today", &id, f).unwrap();
        assert_eq!(env["ok"], false, "{value:?}: {env}");
        assert!(env["error"].as_str().unwrap().contains("line break"), "{value:?}: {env}");
        assert_eq!(before, std::fs::read(v.join("tasks/ph-106-exam-1-prep.md")).unwrap(), "{value:?}");
        assert_eq!(journal_records(&v).len(), records, "{value:?}: no journal record");
        let mut ok = serde_json::Map::new(); ok.insert("status".into(), json!("done"));
        assert_eq!(set_fields_inner(&cs, "today", &id, ok).unwrap()["ok"], true, "{value:?}");
    }
}

/// Plan 4a Task 7: the settings panel's one write. `set_profile_name_in` is the testable core —
/// which registry, which vault, which name — so the rename is exercised without an `AppHandle`.
#[test]
fn set_profile_name_renames_the_registry_entry_and_refuses_an_empty_name() {
    let v = scratch("profname");
    let root = std::env::temp_dir().join(format!("knowlu-setname-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    knowlu::profiles::register(&root, "Before", &v).unwrap();
    let out = knowlu::commands::set_profile_name_in(&root, &v, "After").unwrap();
    assert_eq!(out["ok"], true);
    assert_eq!(knowlu::profiles::load(&root).unwrap()[0].name, "After");
    let bad = knowlu::commands::set_profile_name_in(&root, &v, "   ").unwrap();
    assert_eq!(bad["ok"], false);
    assert_eq!(knowlu::profiles::load(&root).unwrap()[0].name, "After", "a refusal changes nothing");
    let _ = std::fs::remove_dir_all(&root);
}

/// Review round 1, IMPORTANT 2: `profiles::load` separates absent from unreadable, and a registry
/// that is THERE and broken must never be written over. `set_profile_name_in` reaches that rule
/// through `register`'s own `?`; this is the proof that it does, and that the bytes survive.
#[test]
fn set_profile_name_refuses_an_unreadable_registry_and_leaves_the_file_byte_for_byte() {
    let v = scratch("profname-broken");
    let root = std::env::temp_dir().join(format!("knowlu-setname-broken-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let reg = root.join("profiles.json");
    std::fs::write(&reg, b"{ this is not a registry").unwrap();
    let before = std::fs::read(&reg).unwrap();

    let out = knowlu::commands::set_profile_name_in(&root, &v, "After").unwrap();
    assert_eq!(out["ok"], false, "a rename over an unreadable registry is a refusal, not a rewrite");
    assert!(out["error"].as_str().unwrap().contains("is not a profile registry"), "{}", out["error"]);
    assert_eq!(std::fs::read(&reg).unwrap(), before, "the refused write changed the file");
    let _ = std::fs::remove_dir_all(&root);
}

/// Review round 1, IMPORTANT 1 + the DRY note: *Open this profile* and *Switch profile…* are one
/// spawn path that differs only in its arguments, and both end in the `--after-pid` handshake
/// (R-P4a-1). The spawn itself needs a window; the argv does not. (Belongs in
/// `app/tests/onboarding.rs` once that file exists.)
#[test]
fn a_relaunch_carries_its_own_arguments_and_always_the_after_pid_handshake() {
    use std::ffi::OsString;
    let open = knowlu::onboarding::relaunch_args([OsString::from("--vault"), OsString::from("C:\\v\\ada")], 4321);
    assert_eq!(open, vec![OsString::from("--vault"), OsString::from("C:\\v\\ada"), OsString::from("--after-pid"), OsString::from("4321")]);
    let switch = knowlu::onboarding::relaunch_args(["--pick"], 4321);
    assert_eq!(switch, vec![OsString::from("--pick"), OsString::from("--after-pid"), OsString::from("4321")]);
}

/// A vault-full copy holding `courses/bui-100.md` and a pending `commitment-ask` card for it
/// (invented), with "today" pinned to the fixture's own reference date.
fn ask_vault(name: &str) -> (PathBuf, ConsoleState) {
    let v = scratch(name);
    std::fs::create_dir_all(v.join("courses")).unwrap();
    std::fs::write(v.join("courses/bui-100.md"), "---\ntitle: \"BUI 100\"\nslug: bui-100\ncode: \"BUI 100\"\nstatus: active\n---\n").unwrap();
    std::fs::write(
        v.join("approvals/commitment-ask-when-does-bui-100-meet.md"),
        "---\nid: appr_00000000a1\ntype: approval\nkind: commitment-ask\ntitle: When does BUI 100 meet?\nstatus: pending\n\
         source_uid: card:bui-100\ncourse: bui-100\nproposed_at: 2026-08-28\nfirst_proposed_at: 2026-08-28\n\
         expires: null\nsnooze_until: null\ncreated_by: agent:commitments\n---\n\nInvented.\n",
    )
    .unwrap();
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-{name}-data-{}", std::process::id())));
    cs.set_test_today(Some("2026-08-28".parse().unwrap()));
    (v, cs)
}

#[test]
fn answer_card_writes_the_answer_as_the_student_and_approves() {
    let (v, cs) = ask_vault("answer");
    let meets = json!([{ "days": ["mon", "wed"], "start": "14:00", "end": "15:15" }]);
    let env = answer_card_inner(&cs, "today", "appr_00000000a1", &meets).unwrap();
    assert_eq!(env["ok"], true, "{env}");
    assert_eq!(env["state"]["schema"], 1);
    let note = std::fs::read_to_string(v.join("commitments/bui-100.md")).unwrap();
    assert!(note.contains("source_uid: card:bui-100") && note.contains("kind: class"), "{note}");
    assert!(v.join("archive/commitment-ask-when-does-bui-100-meet.md").exists());
    let records = journal_records(&v);
    let answer = records.iter().find(|r| r["field"] == "answer_meets").expect("the answer is journaled");
    assert_eq!(answer["actor"], "quinn");
    assert_eq!(answer["via"], "dashboard");
}

/// Final review M1: an ask snoozed until today is shown as pending (surface wakes it), so its
/// answer is taken before any slot rewrites the status; one still asleep is refused.
#[test]
fn answer_card_takes_a_snoozed_ask_that_woke_today() {
    let (v, cs) = ask_vault("woke");
    let card = v.join("approvals/commitment-ask-when-does-bui-100-meet.md");
    let text = std::fs::read_to_string(&card).unwrap();
    let meets = json!([{ "days": ["tue"], "start": "09:00", "end": "10:15" }]);
    std::fs::write(&card, text.replace("status: pending", "status: snoozed").replace("snooze_until: null", "snooze_until: 2026-08-29")).unwrap();
    let env = answer_card_inner(&cs, "today", "appr_00000000a1", &meets).unwrap();
    assert_eq!(env["ok"], false, "still asleep: {env}");
    std::fs::write(&card, text.replace("status: pending", "status: snoozed").replace("snooze_until: null", "snooze_until: 2026-08-28")).unwrap();
    let env = answer_card_inner(&cs, "today", "appr_00000000a1", &meets).unwrap();
    assert_eq!(env["ok"], true, "{env}");
    let note = std::fs::read_to_string(v.join("commitments/bui-100.md")).unwrap();
    assert!(note.contains("source_uid: card:bui-100") && note.contains("kind: class"), "{note}");
    assert!(v.join("archive/commitment-ask-when-does-bui-100-meet.md").exists());
}

/// Review finding 6: `answer_card` pointed at another approval (vault-full's pending task
/// proposal) is refused before any write; the task is not materialised.
#[test]
fn answer_card_refuses_a_card_that_is_not_an_ask() {
    let (v, cs) = ask_vault("notask");
    let s = state_inner(&cs, "decisions").unwrap();
    let task = s["state"]["decisions"]["cards"].as_array().unwrap().iter().find(|c| c["kind"] == json!("task")).expect("vault-full's task proposal").clone();
    let tasks_before = std::fs::read_dir(v.join("tasks")).unwrap().count();
    let env = answer_card_inner(&cs, "today", task["id"].as_str().unwrap(), &json!([])).unwrap();
    assert_eq!(env["ok"], false, "{env}");
    assert!(env["error"].as_str().unwrap().contains("not a pending commitment-ask card"), "{env}");
    assert_eq!(std::fs::read_dir(v.join("tasks")).unwrap().count(), tasks_before, "nothing materialised");
    let card = std::fs::read_to_string(v.join("approvals").join(format!("{}.md", task["slug"].as_str().unwrap()))).unwrap();
    assert!(!card.contains("answer_meets"), "no stray line on the task proposal");
}

#[test]
fn an_invalid_answer_comes_back_as_the_engines_warning_and_the_card_stays_pending() {
    let (v, cs) = ask_vault("badanswer");
    let meets = json!([{ "days": ["mon"], "start": "15:00", "end": "14:00" }]);
    let env = answer_card_inner(&cs, "today", "appr_00000000a1", &meets).unwrap();
    assert_eq!(env["ok"], false, "{env}");
    assert!(env["error"].as_str().unwrap().starts_with("answer_meets entry mon"), "{env}");
    let card = std::fs::read_to_string(v.join("approvals/commitment-ask-when-does-bui-100-meet.md")).unwrap();
    assert!(card.contains("status: pending"), "{card}");
    assert!(!v.join("commitments").exists());
}

#[test]
fn kind_and_level_are_editable_only_on_a_confirmed_commitment() {
    let v = scratch("cmtedit");
    std::fs::create_dir_all(v.join("commitments")).unwrap();
    std::fs::write(
        v.join("commitments/chess-club.md"),
        "---\nid: cmt_00000000c1\ntype: commitment\nkind: club\nlevel: soft\ntitle: \"Chess Club\"\n\
         meets: [{days: [wed], start: \"18:00\", end: \"19:00\"}]\nstatus: confirmed\n---\n\nInvented.\n",
    )
    .unwrap();
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-cmtedit-data-{}", std::process::id())));
    let set = |field: &str, value: serde_json::Value, id: &str| {
        let mut f = serde_json::Map::new();
        f.insert(field.into(), value);
        set_fields_inner(&cs, "today", id, f).unwrap()
    };
    assert_eq!(set("level", json!("optional"), "cmt_00000000c1")["ok"], true);
    assert_eq!(set("kind", json!("meeting"), "cmt_00000000c1")["ok"], true);
    let text = std::fs::read_to_string(v.join("commitments/chess-club.md")).unwrap();
    assert!(text.contains("level: optional") && text.contains("kind: meeting"), "{text}");
    let bad = set("level", json!("urgent"), "cmt_00000000c1");
    assert_eq!(bad["ok"], false);
    assert!(bad["error"].as_str().unwrap().contains("level"), "{bad}");
    let task = set("kind", json!("class"), &first_id(&cs));
    assert_eq!(task["ok"], false);
    assert!(task["error"].as_str().unwrap().contains("commitment"), "{task}");
}

/// Review I1: an answer carrying a line break or `---` is refused by the engine's
/// `answer_literal` before any write. The card is byte-for-byte untouched, nothing is journaled,
/// and it can still be answered afterwards.
#[test]
fn a_multi_line_or_dashed_answer_writes_nothing_and_the_card_stays_answerable() {
    let (v, cs) = ask_vault("dashed");
    let card = v.join("approvals/commitment-ask-when-does-bui-100-meet.md");
    let before = std::fs::read(&card).unwrap();
    for meets in [
        json!([{ "days": ["mon\nstatus: approved"], "start": "14:00", "end": "15:15" }]),
        json!([{ "days": ["mon---x"], "start": "14:00", "end": "15:15" }]),
        json!([{ "days": ["mon"], "start": "14:00\n---", "end": "15:15" }]),
    ] {
        let env = answer_card_inner(&cs, "today", "appr_00000000a1", &meets).unwrap();
        assert_eq!(env["ok"], false, "{env}");
        assert!(env["error"].as_str().unwrap().contains("answer_meets"), "{env}");
        assert_eq!(std::fs::read(&card).unwrap(), before, "the card is untouched");
    }
    assert!(!v.join("state/journal").exists() || journal_records(&v).iter().all(|r| r["field"] != "answer_meets"), "nothing journaled");
    let good = json!([{ "days": ["tue"], "start": "09:00", "end": "10:15" }]);
    let env = answer_card_inner(&cs, "today", "appr_00000000a1", &good).unwrap();
    assert_eq!(env["ok"], true, "{env}");
    let note = std::fs::read_to_string(v.join("commitments/bui-100.md")).unwrap();
    assert!(note.contains("days: [tue]"), "{note}");
}

/// The set_body records in a vault's journal, parsed.
fn body_records(v: &Path) -> Vec<serde_json::Value> {
    journal_records(v).into_iter().filter(|r| r["op"] == "set_body").collect()
}

fn open_scratch(name: &str) -> (PathBuf, ConsoleState) {
    let v = scratch(name);
    let cs = ConsoleState::open(v.clone(), std::env::temp_dir().join(format!("qo-{name}-data-{}", std::process::id())));
    (v, cs)
}

/// M2 spec test 23: the record's actor and via come from the console's own context, and it holds
/// two digests and two byte counts and none of the text.
#[test]
fn set_body_edits_a_task_body_and_returns_fresh_state() {
    let (v, cs) = open_scratch("setbody");
    let id = first_id(&cs);
    let lf = |s: String| s.replace("\r\n", "\n");
    let before = lf(std::fs::read_to_string(v.join("tasks/ph-106-exam-1-prep.md")).unwrap());
    let env = set_body_inner(&cs, "today", &id, "", "Read chapters 3 and 4.\nDo the practice set.").unwrap();
    assert_eq!(env["ok"], true, "{env}");
    assert!(env.get("conflict").is_none() || env["conflict"] == false, "{env}");
    assert_eq!(env["state"]["schema"], 1);
    let after = lf(std::fs::read_to_string(v.join("tasks/ph-106-exam-1-prep.md")).unwrap());
    assert!(after.starts_with(before.trim_end_matches('\n')), "the head is untouched");
    assert!(after.ends_with("Read chapters 3 and 4.\nDo the practice set.\n"), "{after}");
    let recs = body_records(&v);
    assert_eq!(recs.len(), 1, "{recs:?}");
    let ctx = console_ctx(&v).unwrap();
    assert_eq!((recs[0]["actor"].as_str(), recs[0]["via"].as_str()), (Some(ctx.actor.as_str()), Some("dashboard")), "{}", recs[0]);
    assert_eq!(recs[0]["id"], id);
    let new_body = "Read chapters 3 and 4.\nDo the practice set.\n";
    assert_eq!(recs[0]["new"]["sha256"], knowlu_engine::write::body_sha256(new_body));
    assert_eq!(recs[0]["new"]["bytes"], new_body.len());
    assert!(recs[0]["old"]["sha256"].is_string() && recs[0]["old"]["bytes"].is_number());
    assert!(!recs[0].to_string().contains("practice set"), "no text in the record: {}", recs[0]);
}

/// M2 spec test 24, with Checkpoint A's CF2: only `tasks/` and `courses/`, reached by id. An
/// approval, an issue and a path-shaped id are refused by name, and nothing is journalled.
#[test]
fn set_body_refuses_an_approval_and_an_issue_by_name() {
    let (v, cs) = open_scratch("setbody-refuse");
    knowlu_engine::journal::create_actor_file(&v, knowlu_engine::journal::HUMAN_ACTOR).unwrap();
    std::fs::create_dir_all(v.join("issues")).unwrap();
    std::fs::write(v.join("issues/flag.md"), "---\nid: iss_0123456789\nstatus: open\n---\n\nA flag.\n").unwrap();
    let approval = std::fs::read_to_string(v.join("approvals/task-freshman-forum.md")).unwrap().lines().find_map(|l| l.strip_prefix("id: ").map(|s| s.trim().to_string())).unwrap();
    let snapshot = |p: &str| std::fs::read(v.join(p)).unwrap();
    let (a0, i0, c0) = (snapshot("approvals/task-freshman-forum.md"), snapshot("issues/flag.md"), snapshot("config/actor.yaml"));
    let before = journal_records(&v).len();
    for (target, folder) in [(approval.as_str(), "approvals"), ("iss_0123456789", "issues"), ("config/actor.yaml", "config")] {
        let env = set_body_inner(&cs, "today", target, "", "New text.").unwrap();
        assert_eq!(env["ok"], false, "{target}: {env}");
        assert!(env["error"].as_str().unwrap().contains(folder), "{target}: the error names the folder: {env}");
        assert!(env["state"].is_object(), "a refusal carries the state: {env}");
    }
    assert_eq!(journal_records(&v).len(), before, "nothing was journalled");
    assert_eq!((snapshot("approvals/task-freshman-forum.md"), snapshot("issues/flag.md"), snapshot("config/actor.yaml")), (a0, i0, c0));
}

/// M2 spec test 25: a stale `expected` is a conflict the page can see without reading the error.
#[test]
fn set_body_conflict_carries_conflict_true_and_the_state() {
    let (v, cs) = open_scratch("setbody-conflict");
    let id = first_id(&cs);
    assert_eq!(set_body_inner(&cs, "today", &id, "", "First.").unwrap()["ok"], true);
    let note = std::fs::read(v.join("tasks/ph-106-exam-1-prep.md")).unwrap();
    let env = set_body_inner(&cs, "today", &id, "Something older.\n", "Second.").unwrap();
    assert_eq!((env["ok"].clone(), env["conflict"].clone()), (json!(false), json!(true)), "{env}");
    assert!(env["state"].is_object() && env["error"].is_string(), "{env}");
    assert_eq!(std::fs::read(v.join("tasks/ph-106-exam-1-prep.md")).unwrap(), note, "the file is untouched");
    assert_eq!(body_records(&v).len(), 1, "no second record");
    let other = set_body_inner(&cs, "today", "task_0000000000", "", "x").unwrap();
    assert_eq!(other["ok"], false);
    assert!(other.get("conflict").is_none() || other["conflict"] == false, "only a Conflict sets the flag: {other}");
}

/// M2 spec test 26: preferences, then interests, then the read; and a block list is refused by
/// name with the file and the journal untouched.
#[test]
fn profile_commands_round_trip() {
    let (v, cs) = open_scratch("profile-rt");
    std::fs::remove_dir_all(v.join("profile")).unwrap();
    let env = profile_inner(&cs).unwrap();
    assert_eq!((env["ok"].clone(), env["profile"]["preferences"].clone(), env["profile"]["interests_editable"].clone()), (json!(true), json!(""), json!(true)), "{env}");
    let env = set_preferences_inner(&cs, "today", "", "I work best at night.").unwrap();
    assert_eq!(env["ok"], true, "{env}");
    let items = |xs: &[&str]| xs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let env = set_interests_inner(&cs, "today", items(&[" AI talks ", "", "AI talks", "research"]), items(&["music"]), items(&[]), items(&["chess club"])).unwrap();
    assert_eq!(env["ok"], true, "{env}");
    let env = profile_inner(&cs).unwrap();
    assert_eq!(env["ok"], true, "{env}");
    let p = &env["profile"];
    assert_eq!(p["preferences"], "I work best at night.\n");
    assert_eq!((p["strong"].clone(), p["mild"].clone(), p["never"].clone(), p["clubs"].clone()), (json!(["AI talks", "research"]), json!(["music"]), json!([]), json!(["chess club"])), "{p}");
    assert_eq!(p["interests_editable"], true);
    let stale = set_preferences_inner(&cs, "today", "Not what is there.", "Again.").unwrap();
    assert_eq!((stale["ok"].clone(), stale["conflict"].clone()), (json!(false), json!(true)), "{stale}");

    let (v2, cs2) = open_scratch("profile-block");
    let env = profile_inner(&cs2).unwrap();
    assert_eq!(env["profile"]["interests_editable"], false, "the fixture's block lists: {env}");
    let (file, before) = (std::fs::read(v2.join("profile/interests.md")).unwrap(), journal_records(&v2).len());
    let env = set_interests_inner(&cs2, "today", items(&["x"]), items(&[]), items(&[]), items(&[])).unwrap();
    assert_eq!(env["ok"], false, "{env}");
    assert!(env["state"].is_object());
    assert_eq!((std::fs::read(v2.join("profile/interests.md")).unwrap(), journal_records(&v2).len()), (file, before));
}

/// Every file under `dir` with its bytes, in path order: the whole vault, to prove a read wrote nothing.
fn tree_bytes(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() { out.extend(tree_bytes(&p)); } else { out.push((p.clone(), std::fs::read(&p).unwrap())); }
    }
    out.sort();
    out
}

/// M2 plan T4b: the roster's audit drops come back as `{ok, dropped}`, Coming up is not among them,
/// and the vault's bytes (the journal included) are the same afterwards.
#[test]
fn dropped_events_lists_the_audit_drops_and_writes_nothing() {
    let (v, cs) = open_scratch("dropped-events");
    let roster = v.join("state/events.md");
    let text = std::fs::read_to_string(&roster).unwrap().replace(
        "- Nothing else in the window.",
        "- Fri 2026-09-04 18:30 · Pep Rally · Spirit Club · @ Gym `localist:pep` · filtered",
    );
    std::fs::write(&roster, text).unwrap();
    let before = tree_bytes(&v);
    let env = dropped_events_inner(&cs).unwrap();
    assert_eq!((env["ok"].clone(), env["error"].clone()), (json!(true), json!(null)), "{env}");
    assert_eq!(env["dropped"], json!([{ "uid": "localist:pep", "title": "Pep Rally", "date": "2026-09-04", "time": "18:30", "reason": "filtered by your interests" }]), "{env}");
    assert_eq!(tree_bytes(&v), before, "nothing was written");
}

/// Spec test 28: accepting an `event-accept` card in the console books the event before the call
/// returns, the way approving a task card puts the task in the returned state. The card is
/// hand-built (spec §5.1's shape); every title, place and uid is invented.
#[test]
fn decide_accepting_an_event_card_books_it_before_returning() {
    let (v, cs) = open_scratch("decide-event");
    cs.set_test_today(Some("2026-10-01".parse().unwrap()));
    std::fs::write(
        v.join("approvals/event-career-fair-2026-10-01.md"),
        "---\nid: appr_00000000e1\ntype: approval\nkind: event-accept\ntitle: \"Required · Career fair · Thu 1 Oct 10am–3pm\"\n\
         status: pending\nverdict: obligation\nsource_uid: \"lx:77:1\"\nseries_uid: \"lx:77\"\nevents: [\"lx:77:1\"]\ninstances:\n  \
         - {uid: \"lx:77:1\", title: \"Career fair\", start: '2026-10-01T10:00:00', end: '2026-10-01T15:00:00', location: \"Ferguson Center\", \
         registration: false, registration_deadline: null}\njudgment_kind: event\nproposed_at: 2026-09-24\nfirst_proposed_at: 2026-09-24\n\
         expires: 2026-10-01\nsnooze_until: null\ncreated_by: events\n---\n\nInvented.\n",
    )
    .unwrap();
    let env = decide_inner(&cs, "today", "appr_00000000e1", "approved", "", None).unwrap();
    assert_eq!(env["ok"], true, "{env}");
    assert_eq!(env["decision"]["executed"], json!(["event-career-fair-2026-10-01"]), "{env}");

    let notes: Vec<_> = std::fs::read_dir(v.join("commitments")).unwrap().flatten().collect();
    assert_eq!(notes.len(), 1, "the commitment exists before the call returned");
    let text = std::fs::read_to_string(notes[0].path()).unwrap().replace("\r\n", "\n");
    assert!(text.contains("source_uid: lx:77:1") || text.contains("source_uid: \"lx:77:1\""), "{text}");
    let note_id = text.lines().find_map(|l| l.strip_prefix("id: ")).unwrap().trim().to_string();

    let records = journal_records(&v);
    let status_rec = records.iter().find(|r| r["op"] == "set" && r["field"] == "status" && r["id"] == json!("appr_00000000e1")).expect("the card's status record");
    assert!(!knowlu_engine::provenance::is_agent(status_rec["actor"].as_str().unwrap()), "the decision is the student's: {status_rec}");
    let create_rec = records.iter().find(|r| r["op"] == "create" && r["id"] == json!(note_id)).expect("the commitment's create record");
    assert!(knowlu_engine::provenance::is_agent(create_rec["actor"].as_str().unwrap()), "the booking is the system's: {create_rec}");
}

/// P17: "Remove from my day" takes an accepted all-day date off the day, in the returned state,
/// with one `declined` ledger line. Tested through the call the console sends once the Undo toast
/// has closed (PQ6 (b)); there is no toast here.
#[test]
fn remove_lane_date_takes_the_date_off_the_day_before_returning() {
    let (v, cs) = open_scratch("remove-lane-date");
    let day = "2026-10-09";
    cs.set_test_today(Some(day.parse().unwrap()));
    let card = "appr_0123456789";
    std::fs::create_dir_all(v.join("archive")).unwrap();
    std::fs::write(
        v.join("archive/event-weekly-meeting-2026-10-06.md"),
        format!(
            "---\nid: {card}\ntype: approval\nkind: event-accept\ntitle: \"Weekly meeting\"\nstatus: executed\nverdict: opportunity\n\
             source_uid: \"lx:77:1\"\nseries_uid: \"lx:77\"\nevents: [\"lx:77:1\"]\ninstances:\n  \
             - {{uid: \"lx:77:1\", title: \"Weekly meeting\", start: '2026-10-06T19:00:00', end: '2026-10-06T21:00:00', location: \"Hall\", \
             registration: false, registration_deadline: null}}\nproposed_at: 2026-09-24\nfirst_proposed_at: 2026-09-24\n\
             expires: 2026-10-06\nsnooze_until: null\ncreated_by: events\n---\n\nInvented.\n"
        ),
    )
    .unwrap();
    let dt = |s: &str| -> jiff::civil::DateTime { s.parse().unwrap() };
    knowlu_engine::eventledger::record_carried_answer(
        &v, "lx:77:3", "Open house", "2026-10-01".parse().unwrap(), "opportunity", card, dt("2026-10-09T00:00:00"), dt("2026-10-10T00:00:00"),
    )
    .unwrap();
    let ledger_path = v.join("state/events-seen.md");
    let ledger = || std::fs::read(&ledger_path).unwrap();
    let declined_lines = || String::from_utf8(ledger()).unwrap().lines().filter(|l| l.starts_with("- lx:77:3 ") && l.contains("declined")).count();
    let carry_pos = String::from_utf8(ledger()).unwrap().find("verdict:opportunity").unwrap();

    let s = state_inner(&cs, "today").unwrap();
    assert!(s["state"]["the_day"]["all_day"].as_array().unwrap().contains(&json!("Open house")), "{}", s["state"]["the_day"]);
    assert!(s["state"]["the_day"]["all_day_uids"].as_array().unwrap().contains(&json!("lx:77:3")), "{}", s["state"]["the_day"]);

    let env = remove_lane_date_inner(&cs, "today", "lx:77:3").unwrap();
    assert_eq!(env["ok"], true, "{env}");
    let the_day = &env["state"]["the_day"];
    assert!(!the_day["all_day"].as_array().unwrap().contains(&json!("Open house")), "{the_day}");
    assert!(the_day.get("all_day_uids").is_none(), "{the_day}");
    assert_eq!(declined_lines(), 1);
    let text = String::from_utf8(ledger()).unwrap();
    assert!(text.find(&format!("- lx:77:3 · declined {day}")).unwrap() > carry_pos, "the declined line comes after the carry line");

    let before = ledger();
    let again = remove_lane_date_inner(&cs, "today", "lx:77:3").unwrap();
    assert_eq!(again["ok"], true, "{again}");
    assert_eq!(ledger(), before, "a second removal writes nothing");

    let nope = remove_lane_date_inner(&cs, "today", "lx:nothing:1").unwrap();
    assert_eq!(nope["ok"], false, "{nope}");
    assert!(nope["error"].as_str().unwrap().contains("lx:nothing:1") && nope["state"].is_object(), "{nope}");
    assert_eq!(ledger(), before, "a refusal writes nothing");
}

/// v0.4.3 T12 (note D4, F-17): `source_reads` serves `runs::source_reads` as `{ok, sources}` on the
/// console's clock (a run inside the last 14 days of the pinned day counts) and writes nothing.
/// The config and the run are made up.
#[test]
fn source_reads_lists_each_configured_source_with_its_last_read_and_writes_nothing() {
    let (v, cs) = open_scratch("source-reads");
    cs.set_test_today(Some("2026-10-07".parse().unwrap()));
    std::fs::write(v.join("config/ingest.yaml"), "timezone: America/Chicago\ncoursework:\n  zybooks:\n    enabled: true\n").unwrap();
    let when: jiff::Timestamp = "2026-10-06T14:00:00Z".parse().unwrap();
    let rid = knowlu_engine::runs::start_run(&v, "coursework", Some(when), Some("desk"), None);
    knowlu_engine::runs::add_step(&v, &rid, "zybooks", "ok", &[("items", 3)], "", Some(when));
    let end = knowlu_engine::runs::end_run(&v, &rid, "ok", "x", 0, Some(when), None, &[], Some("coursework"));
    let before = tree_bytes(&v);
    let env = source_reads_inner(&cs).unwrap();
    assert_eq!((env["ok"].clone(), env["error"].clone()), (json!(true), json!(null)), "{env}");
    assert_eq!(env["sources"], json!([{ "kind": "coursework", "id": "zybooks", "last_read": end["ts"] }]), "{env}");
    assert_eq!(tree_bytes(&v), before, "nothing was written");
}

/// `config/runners.yaml` as the wizard writes it on Windows (`scaffold::runners_yaml`, CRLF).
const WIZARD_RUNNERS: &str = "runners:\r\n  - name: local\r\n    times: ['12:00', '18:00']\r\n    tz: America/Chicago\r\n    grace_minutes: 20\r\n    device: desk\r\n    scheduler: app\r\n";

/// v0.4.3 T12 (note D6, the F-23 plan's step 4): `update_times` returns the times the file holds,
/// even ones a save would refuse; `set_update_times` saves through `runs::set_local_times` and
/// returns the times as saved, or the engine's refusal with nothing written.
#[test]
fn update_times_reads_the_file_and_set_update_times_saves_or_refuses_by_name() {
    let (v, cs) = open_scratch("update-times");
    let path = v.join("config/runners.yaml");
    std::fs::write(&path, WIZARD_RUNNERS).unwrap();
    assert_eq!(update_times_inner(&cs).unwrap(), json!({ "ok": true, "error": null, "times": ["12:00", "18:00"] }));

    let env = set_update_times_inner(&cs, vec!["18:00".into(), "08:00".into()]).unwrap();
    assert_eq!(env, json!({ "ok": true, "error": null, "times": ["08:00", "18:00"] }));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), WIZARD_RUNNERS.replace("['12:00', '18:00']", "['08:00', '18:00']"), "only the times line changed");
    let marker = v.join("state/schedule-changed.json");
    let was = serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(&marker).unwrap()).unwrap()["local"]["was"].clone();
    assert_eq!(was, json!(["12:00", "18:00"]));
    assert_eq!(update_times_inner(&cs).unwrap()["times"], json!(["08:00", "18:00"]));

    let (file, mark) = (std::fs::read(&path).unwrap(), std::fs::read(&marker).unwrap());
    for (times, words) in [(vec!["06:00", "10:00", "14:00", "20:00"], "at most three"), (vec!["12:00", "14:00"], "less than three hours apart"), (vec!["noon"], "is not a time")] {
        let env = set_update_times_inner(&cs, times.iter().map(|t| t.to_string()).collect()).unwrap();
        assert_eq!((env["ok"].clone(), env["times"].clone()), (json!(false), json!(null)), "{times:?}: {env}");
        assert!(env["error"].as_str().unwrap().contains(words), "{times:?}: {env}");
        assert_eq!((std::fs::read(&path).unwrap(), std::fs::read(&marker).unwrap()), (file.clone(), mark.clone()), "{times:?}: nothing written");
    }

    std::fs::write(&path, WIZARD_RUNNERS.replace("'18:00'", "'13:00'")).unwrap();
    assert_eq!(update_times_inner(&cs).unwrap()["times"], json!(["12:00", "13:00"]), "a list the rules refuse is still shown");
    std::fs::remove_file(&path).unwrap();
    assert_eq!(update_times_inner(&cs).unwrap(), json!({ "ok": true, "error": null, "times": [] }), "no file, no times");
}

/// v0.4.3 T12 (note D7, F-25): `export_vault` writes `backup::export`'s zip into the folder the page
/// picked, dated on the console's clock, never overwrites, refuses a missing folder by name and
/// writes nothing in the vault.
#[test]
fn export_vault_writes_one_zip_into_the_chosen_folder_and_refuses_no_folder() {
    let (v, cs) = open_scratch("export-vault");
    cs.set_test_today(Some("2026-10-07".parse().unwrap()));
    let dest = std::env::temp_dir().join(format!("qo-export-dest-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dest);
    let before = tree_bytes(&v);
    let first = dest.join("Knowlu export 2026-10-07.zip");
    let env = export_vault_inner(&cs, dest.to_str().unwrap()).unwrap();
    assert_eq!(env, json!({ "ok": true, "error": null, "path": first.to_string_lossy() }));
    assert!(first.is_file());
    let env = export_vault_inner(&cs, dest.to_str().unwrap()).unwrap();
    assert_eq!(env["path"], json!(dest.join("Knowlu export 2026-10-07 (2).zip").to_string_lossy()), "{env}");
    for bad in ["", "relative/folder"] {
        let env = export_vault_inner(&cs, bad).unwrap();
        assert_eq!((env["ok"].clone(), env["path"].clone()), (json!(false), json!(null)), "{bad:?}: {env}");
        assert_eq!(env["error"], json!("Choose a folder to export to."), "{env}");
    }
    assert_eq!(tree_bytes(&v), before, "nothing was written in the vault");
    let _ = std::fs::remove_dir_all(&dest);
}

/// v0.4.3 T12 (note D5, F-20): `closed_tasks` serves `surface::closed_tasks` as `{ok, closed}` on the
/// console's clock: `State`'s row shape, reaching back past `State`'s week, and it writes nothing.
#[test]
fn closed_tasks_lists_a_close_older_than_the_week_in_states_row_shape_and_writes_nothing() {
    let (v, cs) = open_scratch("closed-tasks");
    let id = first_id(&cs);
    let mut f = serde_json::Map::new(); f.insert("status".into(), json!("done"));
    assert_eq!(set_fields_inner(&cs, "today", &id, f).unwrap()["ok"], true);
    let row = |rows: &serde_json::Value| rows.as_array().unwrap().iter().find(|c| c["id"] == json!(id)).cloned();

    let week = state_inner(&cs, "today").unwrap()["state"]["closed_this_week"].clone();
    let before = tree_bytes(&v);
    let env = closed_tasks_inner(&cs).unwrap();
    assert_eq!((env["ok"].clone(), env["error"].clone()), (json!(true), json!(null)), "{env}");
    assert_eq!(row(&env["closed"]), row(&week), "the same row as State's week: {env}");
    assert!(row(&env["closed"]).is_some(), "{env}");

    // Thirty days on, the close has left State's week and is still in the term.
    let later = { use jiff::ToSpan; jiff::Zoned::now().date().checked_add(30.days()).unwrap() };
    cs.set_test_today(Some(later));
    assert_eq!(row(&state_inner(&cs, "today").unwrap()["state"]["closed_this_week"]), None);
    assert!(row(&closed_tasks_inner(&cs).unwrap()["closed"]).is_some(), "a close thirty days back is listed");
    assert_eq!(tree_bytes(&v), before, "nothing was written");
}

// ---- v0.4.3 T15 (spec D9, "End this class"; plan docs/plans/2026-12-01-v043-t04-end-this-class-plan.md) ----

/// A vault the wizard made (`scaffold::create_vault`) with one enrolled class, `courses/abc-101.md`,
/// in the wizard's own bytes: an `id: course_…` line and `status: active` unquoted, CRLF on Windows.
/// Returns the folder to remove, the vault and its console. Every name and code is invented.
fn class_vault(name: &str) -> (PathBuf, PathBuf, ConsoleState) {
    let parent = std::env::temp_dir().join(format!("qo-class-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&parent);
    std::fs::create_dir_all(&parent).unwrap();
    let v = parent.join("Fall 2026");
    let plan = knowlu::scaffold::VaultPlan {
        profile_id: knowlu::profiles::id_for(&v),
        ics_url: None,
        personal_calendar: None,
        google_calendar: false,
        timezone: "America/Chicago".into(),
        slots: vec!["12:00".into(), "18:00".into()],
        device: "M".into(),
        campus: "none".into(),
        campus_choice: Default::default(),
        zybooks: false,
        vhl: false,
        zybooks_courses: Vec::new(),
        vhl_sections: Vec::new(),
        zybooks_ignore: Vec::new(),
        course_map: Vec::new(),
        courses: vec![knowlu::scaffold::CourseSeed {
            code: "UAABC101Fall2026".into(),
            name: "Invented Studies".into(),
            slug: "abc-101".into(),
            label: "ABC 101".into(),
        }],
        api_base: knowlu::account::api_base(),
        anon_key: "anon".into(),
        account_id: "acc-1".into(),
        human_actor: knowlu_engine::journal::HUMAN_ACTOR,
    };
    knowlu::scaffold::create_vault(&v, &plan).unwrap();
    let cs = ConsoleState::open(v.clone(), parent.join("appdata"));
    (parent, v, cs)
}

/// The class's entry in the read model `state` returns, which is where the page reads it.
fn class_entry(cs: &ConsoleState, slug: &str) -> serde_json::Value {
    let s = state_inner(cs, "today").unwrap();
    let courses = &s["state"]["courses"];
    courses.as_array().and_then(|c| c.iter().find(|e| e["slug"] == slug)).cloned().unwrap_or_else(|| panic!("no entry for {slug}: {courses}"))
}

/// The class's `id`, from its entry, as the page will call `set_fields` with it.
fn class_id(cs: &ConsoleState, slug: &str) -> String {
    let e = class_entry(cs, slug);
    e["id"].as_str().unwrap_or_else(|| panic!("{slug}: the entry carries no id: {e}")).to_string()
}

fn set_status(cs: &ConsoleState, target: &str, value: serde_json::Value) -> serde_json::Value {
    let mut f = serde_json::Map::new();
    f.insert("status".into(), value);
    set_fields_inner(cs, "today", target, f).unwrap()
}

/// Test 1: ending a class changes exactly one line of the wizard's note, to `status: archived`
/// unquoted, CRLF kept, and journals one `set` record as the vault's human via `dashboard`.
#[test]
fn ending_a_class_changes_one_line_to_status_archived_and_journals_it() {
    let (parent, v, cs) = class_vault("end");
    let note = v.join("courses/abc-101.md");
    let original = std::fs::read_to_string(&note).unwrap();
    let nl = knowlu_engine::pystr::NEWLINE;
    let was = format!("{nl}status: active{nl}");
    assert_eq!(original.matches(&was).count(), 1, "the wizard's note, unquoted: {original:?}");
    assert!(original.contains(&format!("{nl}id: course_")), "the wizard's note carries an opaque id: {original:?}");
    let before = journal_records(&v);
    let id = class_id(&cs, "abc-101");

    let env = set_status(&cs, &id, json!("archived"));
    assert_eq!(env["ok"], true, "{env}");
    let expected = original.replacen(&was, &format!("{nl}status: archived{nl}"), 1);
    assert_eq!(std::fs::read(&note).unwrap(), expected.into_bytes(), "exactly one line changed");
    let after = journal_records(&v);
    assert_eq!(after.len(), before.len() + 1, "one record");
    let rec = after.iter().find(|r| !before.contains(r)).unwrap();
    assert_eq!(
        (&rec["op"], &rec["path"], &rec["id"], &rec["field"], &rec["old"], &rec["new"]),
        (&json!("set"), &json!("courses/abc-101.md"), &json!(id), &json!("status"), &json!("active"), &json!("archived")),
        "{rec}"
    );
    assert_eq!((rec["actor"].as_str(), rec["via"].as_str()), (Some(knowlu_engine::journal::HUMAN_ACTOR), Some("dashboard")), "{rec}");
    assert_eq!(rec["actor"], json!(console_ctx(&v).unwrap().actor), "the vault's own token");
    let entry = env["state"]["courses"].as_array().unwrap().iter().find(|e| e["slug"] == "abc-101").unwrap().clone();
    assert_eq!(entry["status"], "archived", "the returned state shows it ended: {entry}");
    let _ = std::fs::remove_dir_all(&parent);
}

/// Test 2: Undo (`status: active`) on the ended wizard's note gives back its original bytes.
#[test]
fn undo_gives_back_the_wizards_class_note_byte_for_byte() {
    let (parent, v, cs) = class_vault("undo");
    let note = v.join("courses/abc-101.md");
    let original = std::fs::read(&note).unwrap();
    let id = class_id(&cs, "abc-101");
    assert_eq!(set_status(&cs, &id, json!("archived"))["ok"], true);
    assert_ne!(std::fs::read(&note).unwrap(), original, "setup: ended");
    let env = set_status(&cs, &id, json!("active"));
    assert_eq!(env["ok"], true, "{env}");
    assert_eq!(std::fs::read(&note).unwrap(), original, "the wizard's bytes, exactly");
    let undo: Vec<_> = journal_records(&v).into_iter().filter(|r| r["field"] == "status" && r["id"] == json!(id) && r["new"] == "active").collect();
    assert_eq!(undo.len(), 1, "{undo:?}");
    assert_eq!((&undo[0]["old"], &undo[0]["actor"], &undo[0]["via"]), (&json!("archived"), &json!(knowlu_engine::journal::HUMAN_ACTOR), &json!("dashboard")));
    assert_eq!(class_entry(&cs, "abc-101")["status"], "active");
    let _ = std::fs::remove_dir_all(&parent);
}

/// Test 3: a class note with no `status:` line (current) ends by gaining `status: archived`
/// (record `old` null), and Undo leaves `status: active`, which reads as current too.
#[test]
fn a_class_note_with_no_status_line_ends_and_undoes_to_status_active() {
    let (parent, v, cs) = class_vault("nostatus");
    let note = v.join("courses/def-202.md");
    std::fs::write(&note, "---\ntitle: \"DEF 202\"\nslug: def-202\nid: course_0000000202\n---\n\nInvented.\n").unwrap();
    let lines = || std::fs::read_to_string(&note).unwrap().replace("\r\n", "\n").lines().filter(|l| l.starts_with("status")).map(str::to_string).collect::<Vec<_>>();
    assert_eq!(class_entry(&cs, "def-202")["status"], serde_json::Value::Null, "no status line: current");
    let id = class_id(&cs, "def-202");

    assert_eq!(set_status(&cs, &id, json!("archived"))["ok"], true);
    assert_eq!(lines(), ["status: archived"]);
    let rec = journal_records(&v).into_iter().find(|r| r["field"] == "status" && r["id"] == json!(id)).unwrap();
    assert_eq!((&rec["old"], &rec["new"]), (&serde_json::Value::Null, &json!("archived")), "{rec}");
    assert_eq!(class_entry(&cs, "def-202")["status"], "archived");

    assert_eq!(set_status(&cs, &id, json!("active"))["ok"], true);
    assert_eq!(lines(), ["status: active"], "Undo leaves status: active");
    assert_eq!(class_entry(&cs, "def-202")["status"], "active", "which reads as current");
    let _ = std::fs::remove_dir_all(&parent);
}

/// Test 4: on a class note, any status but `active` or `archived` is refused with the engine's
/// words, the current state, and nothing written, to the note or the journal: by id, by path on a
/// note with no `id:`, through `tasks/../courses/`, and (Windows) by a path in another case. `null`
/// keeps its own error. A status sent with another field writes neither (review M4: the shape
/// `KnowluKit.check` sends). A task still takes `done`.
#[test]
fn a_class_takes_only_active_or_archived_and_a_refusal_writes_nothing() {
    let (parent, v, cs) = class_vault("refuse");
    std::fs::write(v.join("courses/ghi-303.md"), "---\ntitle: \"GHI 303\"\nslug: ghi-303\nstatus: active\n---\n\nInvented.\n").unwrap();
    let id = class_id(&cs, "abc-101");
    let mut targets = vec![id.as_str(), "courses/ghi-303.md", "tasks/../courses/ghi-303.md", "tasks/../courses/abc-101.md"];
    if cfg!(windows) {
        targets.push("COURSES/GHI-303.MD");
    }
    for target in targets {
        for (value, shown) in [(json!("done"), "\"done\""), (json!(""), "\"\""), (json!(3), "3")] {
            let before = tree_bytes(&v);
            let env = set_status(&cs, target, value.clone());
            assert_eq!(env["ok"], false, "{target} {value}: {env}");
            assert_eq!(env["error"], json!(format!("status on a class can only be \"active\" or \"archived\", not {shown}")), "{target}: {env}");
            assert_eq!(env["state"]["schema"], 1, "a refusal carries the current state");
            assert_eq!(tree_bytes(&v), before, "{target} {value}: nothing written");
        }
        let env = set_status(&cs, target, serde_json::Value::Null);
        assert_eq!(env["error"], "status cannot be empty", "{target}: null keeps its own error");
    }
    let before = tree_bytes(&v);
    let mut f = serde_json::Map::new();
    f.insert("progress".into(), json!(100));
    f.insert("status".into(), json!("done"));
    let env = set_fields_inner(&cs, "today", &id, f).unwrap();
    assert_eq!(env["ok"], false, "progress with status: {env}");
    assert_eq!(env["error"], json!("status on a class can only be \"active\" or \"archived\", not \"done\""), "{env}");
    assert_eq!(tree_bytes(&v), before, "progress with status: neither is written");
    assert_eq!(class_entry(&cs, "abc-101")["status"], "active");
    assert_eq!(class_entry(&cs, "ghi-303")["status"], "active");
    let env = set_status(&cs, "tasks/get-to-know-knowlu.md", json!("done"));
    assert_eq!(env["ok"], true, "a task still takes done: {env}");
    let _ = std::fs::remove_dir_all(&parent);
}

/// Review M1 (contract-reviewer): `decide` writes `status` too, so it asks the same check before it
/// writes. A verdict on a class note, by its id or by its path, is refused with the class's words
/// and the current state, and nothing is written: no `status:` word but `active` or `archived`, no
/// `decision_note:` line, no record.
#[test]
fn a_verdict_on_a_class_note_is_refused_and_writes_nothing() {
    let (parent, v, cs) = class_vault("decide");
    let id = class_id(&cs, "abc-101");
    for target in [id.as_str(), "courses/abc-101.md"] {
        for (verdict, until) in [("approved", None), ("rejected", None), ("snoozed", Some("2099-01-01".to_string()))] {
            let before = tree_bytes(&v);
            let env = decide_inner(&cs, "today", target, verdict, "", until).unwrap();
            assert_eq!(env["ok"], false, "{target} {verdict}: {env}");
            assert_eq!(env["error"], json!(format!("status on a class can only be \"active\" or \"archived\", not \"{verdict}\"")), "{target}: {env}");
            assert_eq!(env["state"]["schema"], 1, "a refusal carries the current state");
            assert_eq!(tree_bytes(&v), before, "{target} {verdict}: nothing written");
        }
    }
    assert_eq!(class_entry(&cs, "abc-101")["status"], "active");
    let _ = std::fs::remove_dir_all(&parent);
}

/// Test 8: an ended class never appears in Done, which lists tasks only; a task closed beside it
/// does, so the list is being read.
#[test]
fn an_ended_class_never_appears_in_done() {
    let (parent, _v, cs) = class_vault("done");
    let id = class_id(&cs, "abc-101");
    assert_eq!(set_status(&cs, &id, json!("archived"))["ok"], true);
    let env = set_status(&cs, "tasks/get-to-know-knowlu.md", json!("done"));
    assert_eq!(env["ok"], true, "{env}");
    let closed = closed_tasks_inner(&cs).unwrap()["closed"].clone();
    for (list, rows) in [("closed_this_week", &env["state"]["closed_this_week"]), ("closed_tasks", &closed)] {
        let rows = rows.as_array().unwrap_or_else(|| panic!("{list}: {rows}"));
        assert!(rows.iter().any(|r| r["path"] == "tasks/get-to-know-knowlu.md"), "{list}: {rows:?}");
        assert!(rows.iter().all(|r| r["id"] != json!(id) && r["path"] != "courses/abc-101.md"), "{list}: {rows:?}");
    }
    let _ = std::fs::remove_dir_all(&parent);
}

/// Test 10: ending a class that is already ended writes no record and no byte, and is `ok`.
#[test]
fn ending_an_ended_class_again_writes_nothing() {
    let (parent, v, cs) = class_vault("again");
    let id = class_id(&cs, "abc-101");
    assert_eq!(set_status(&cs, &id, json!("archived"))["ok"], true);
    let before = tree_bytes(&v);
    let env = set_status(&cs, &id, json!("archived"));
    assert_eq!(env["ok"], true, "{env}");
    assert_eq!(tree_bytes(&v), before, "no record and no byte");
    let _ = std::fs::remove_dir_all(&parent);
}

/// Test 11: with a bad `config/actor.yaml`, End is refused with the reader's own named line, the
/// current state, and nothing written.
#[test]
fn ending_a_class_with_a_bad_actor_file_is_refused_by_name_and_writes_nothing() {
    let (parent, v, cs) = class_vault("bad-actor");
    let id = class_id(&cs, "abc-101");
    std::fs::write(v.join("config").join("actor.yaml"), "human_actor: alice\n").unwrap();
    let before = tree_bytes(&v);
    let env = set_status(&cs, &id, json!("archived"));
    assert_eq!(env["ok"], false, "{env}");
    let err = env["error"].as_str().unwrap();
    assert!(err.starts_with("config/actor.yaml: ") && err.contains("\"alice\""), "{err}");
    assert_eq!(err, knowlu_engine::journal::read_human_actor(&v).unwrap_err().to_string(), "the reader's own line");
    assert_eq!(env["state"]["schema"], 1, "a refusal still carries the current state");
    assert_eq!(tree_bytes(&v), before, "nothing written");
    let _ = std::fs::remove_dir_all(&parent);
}
