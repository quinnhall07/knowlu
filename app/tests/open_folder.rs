//! Settings' *Open folder* (v0.4.2, F-24): `open_folder::open_vault_folder` opens the profile's own
//! vault folder in the system file manager and nothing else. It takes no path from the page; the
//! path is `ConsoleState::vault`. Every test here drives the testable core with a recording opener,
//! or the real opener's guard on its own, so no test reaches `ShellExecuteW` or opens a window.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use knowlu::open_folder::{existing_folder, open_vault_folder_with};
use knowlu::state::ConsoleState;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("qo-open-folder-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The opener the command is handed, as a recorder: every path it was asked to open.
fn recorder(seen: &RefCell<Vec<PathBuf>>) -> impl FnOnce(&Path) -> Result<(), String> + '_ {
    move |p: &Path| { seen.borrow_mut().push(p.to_path_buf()); Ok(()) }
}

#[test]
fn opens_the_profiles_vault_folder_and_only_that_path() {
    let root = scratch("opens");
    let vault = root.join("vault");
    std::fs::create_dir_all(&vault).unwrap();
    let cs = ConsoleState::open(vault.clone(), root.join("appdata"));
    let seen = RefCell::new(Vec::new());
    let env = open_vault_folder_with(&cs, recorder(&seen));
    assert_eq!(env, serde_json::json!({ "ok": true, "error": null }));
    assert_eq!(*seen.borrow(), vec![vault], "the opener is asked for the vault folder, once, and nothing else");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_vault_folder_that_is_gone_is_refused_and_nothing_is_opened() {
    let root = scratch("gone");
    let vault = root.join("vault");
    std::fs::create_dir_all(&vault).unwrap();
    let cs = ConsoleState::open(vault.clone(), root.join("appdata"));
    std::fs::remove_dir_all(&vault).unwrap();
    let seen = RefCell::new(Vec::new());
    let env = open_vault_folder_with(&cs, recorder(&seen));
    assert_eq!(env["ok"], false);
    assert!(env["error"].as_str().is_some_and(|e| !e.is_empty()), "a refusal names itself: {env}");
    assert!(seen.borrow().is_empty(), "a missing folder must never reach the opener");
    let _ = std::fs::remove_dir_all(&root);
}

/// A vault path that names a file must never reach `ShellExecuteW`'s `open` verb, which would RUN it.
#[test]
fn a_vault_path_that_is_a_file_is_refused_and_nothing_is_opened() {
    let root = scratch("file");
    let file = root.join("not-a-folder.txt");
    std::fs::write(&file, "no\n").unwrap();
    let cs = ConsoleState::open(file.clone(), root.join("appdata"));
    let seen = RefCell::new(Vec::new());
    let env = open_vault_folder_with(&cs, recorder(&seen));
    assert_eq!(env["ok"], false);
    assert!(seen.borrow().is_empty(), "a file must never reach the opener");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_opener_failure_is_the_commands_error() {
    let root = scratch("fails");
    let vault = root.join("vault");
    std::fs::create_dir_all(&vault).unwrap();
    let cs = ConsoleState::open(vault, root.join("appdata"));
    let env = open_vault_folder_with(&cs, |_: &Path| Err("Windows could not open the folder".to_string()));
    assert_eq!(env, serde_json::json!({ "ok": false, "error": "Windows could not open the folder" }));
    let _ = std::fs::remove_dir_all(&root);
}

/// The real opener's guard, on its own: a file or a missing path is an `Err`. The test calls the
/// guard, never `shell_open_folder` itself, so no test can reach `ShellExecuteW` even if the guard
/// were to regress; the source pin below holds the guard first in both opener bodies.
#[test]
fn the_openers_guard_refuses_anything_but_an_existing_folder() {
    let root = scratch("system");
    let file = root.join("not-a-folder.txt");
    std::fs::write(&file, "no\n").unwrap();
    assert!(existing_folder(&root).is_ok(), "an existing folder passes the guard");
    assert!(existing_folder(&file).is_err(), "a file must be refused before ShellExecuteW");
    assert!(existing_folder(&root.join("missing")).is_err(), "a missing path must be refused before ShellExecuteW");
    let _ = std::fs::remove_dir_all(&root);
}

/// A relative `--vault` (`state::resolve_vault` can return one) reaches the opener absolute, so
/// `ShellExecuteW` never resolves it against some other current directory. The folder is relative to
/// the package root, the integration tests' working directory, inside the workspace's ignored target/.
#[test]
fn a_relative_vault_reaches_the_opener_absolute() {
    let rel = PathBuf::from(format!("../target/qo-open-folder-rel-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&rel);
    std::fs::create_dir_all(&rel).unwrap();
    let appdata = scratch("rel");
    let cs = ConsoleState::open(rel.clone(), appdata.join("appdata"));
    let seen = RefCell::new(Vec::new());
    let env = open_vault_folder_with(&cs, recorder(&seen));
    let _ = std::fs::remove_dir_all(&rel);
    let _ = std::fs::remove_dir_all(&appdata);
    assert_eq!(env, serde_json::json!({ "ok": true, "error": null }));
    let seen = seen.borrow();
    assert_eq!(seen.len(), 1);
    assert!(seen[0].is_absolute(), "the opener is handed an absolute path: {}", seen[0].display());
    assert_eq!(seen[0], std::path::absolute(&rel).unwrap());
}

/// The tray's *Open vault folder* (`tray::open_vault_folder_from_tray`): an existing folder reaches
/// the opener once and nothing is logged. The opener here is a recorder, so no test spawns a process.
#[test]
fn the_tray_opens_an_existing_vault_folder_and_logs_nothing() {
    let root = scratch("tray-opens");
    let vault = root.join("vault");
    std::fs::create_dir_all(&vault).unwrap();
    let logs = root.join("logs");
    let seen = RefCell::new(Vec::new());
    knowlu::tray::open_vault_folder_from_tray(&vault, &logs, |p: &Path| seen.borrow_mut().push(p.to_path_buf()));
    assert_eq!(*seen.borrow(), vec![vault], "the opener is asked for the vault folder, once");
    assert!(!logs.exists(), "an opened folder writes no log");
    let _ = std::fs::remove_dir_all(&root);
}

/// A vault folder that is gone, or a path that is a file, never reaches the tray's opener. The tray
/// has no row to show a sentence in, so the refusal is one file in the profile's logs folder,
/// `open-folder-<stamp>.txt`, holding the refusal sentence and nothing else (no path, no id).
#[test]
fn the_tray_refuses_a_missing_vault_folder_and_logs_only_the_sentence() {
    let root = scratch("tray-gone");
    let file = root.join("not-a-folder.txt");
    std::fs::write(&file, "no\n").unwrap();
    for (i, vault) in [root.join("vault-gone"), file].into_iter().enumerate() {
        let logs = root.join(format!("logs-{i}"));
        let seen = RefCell::new(Vec::new());
        knowlu::tray::open_vault_folder_from_tray(&vault, &logs, |p: &Path| seen.borrow_mut().push(p.to_path_buf()));
        assert!(seen.borrow().is_empty(), "{} must never reach the opener", vault.display());
        let entries: Vec<PathBuf> = std::fs::read_dir(&logs).unwrap().map(|e| e.unwrap().path()).collect();
        assert_eq!(entries.len(), 1, "one log file: {entries:?}");
        let name = entries[0].file_name().unwrap().to_string_lossy().into_owned();
        assert!(name.starts_with("open-folder-") && name.ends_with(".txt"), "named open-folder-<stamp>.txt: {name}");
        assert!(!name.contains(':'), "a Windows file name holds no colon: {name}");
        let body = std::fs::read_to_string(&entries[0]).unwrap();
        assert_eq!(body, format!("{}\n", knowlu::open_folder::FOLDER_MISSING), "the refusal sentence and nothing else");
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// Source pin (review M1): the tray's menu handler runs on the event loop, and `is_dir` on an
/// unreachable network share can wait out the SMB timeout, so the "vault-folder" arm hands the check
/// and the open to a thread of its own, as "run-now" and "update" do, and never calls them inline.
#[test]
fn the_trays_folder_check_runs_off_the_event_loop() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("tray.rs");
    let src = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let arm_at = src.find("\"vault-folder\" =>").expect("the tray's vault-folder arm");
    let arm = &src[arm_at..arm_at + src[arm_at..].find("\"report\" =>").expect("the arm after it")];
    let spawn = arm.find("std::thread::spawn(").expect("the vault-folder arm spawns a thread");
    let call = arm.find("open_vault_folder_from_tray(").expect("the vault-folder arm calls open_vault_folder_from_tray");
    assert!(spawn < call, "the folder check runs inside the spawned thread, not on the event loop");
}

/// Source pins: the folder opens through `ShellExecuteW`, never through `explorer.exe`, a child
/// process or a shell string; the command takes nothing from the page but the managed state; and it
/// does not reach into `account.rs`, which is on the contract list.
#[test]
fn the_module_opens_by_shell_execute_and_takes_no_path_from_the_page() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("open_folder.rs");
    let src = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    assert!(src.contains("ShellExecuteW("), "the folder opens through ShellExecuteW");
    // Both opener bodies begin with the guard, and the guard comes before the shell call.
    let guard = "existing_folder(dir)?;";
    assert_eq!(src.matches(guard).count(), 2, "both shell_open_folder bodies start with {guard}");
    assert!(src.find(guard).unwrap() < src.find("ShellExecuteW(").unwrap(), "{guard} must come before ShellExecuteW(");
    for body_at in src.match_indices("pub fn shell_open_folder(").map(|(i, _)| i) {
        let body = &src[body_at..];
        let first = body[body.find('{').unwrap() + 1..].trim_start();
        assert!(first.starts_with(guard), "a shell_open_folder body must start with {guard}");
    }
    for banned in ["\"explorer.exe\"", "Command::new", "\"cmd", "account::"] {
        assert!(!src.contains(banned), "open_folder.rs must not use {banned}");
    }
    let sig_at = src.find("pub fn open_vault_folder(").expect("the command is defined here");
    let sig = &src[sig_at..sig_at + src[sig_at..].find(')').unwrap()];
    assert_eq!(sig, "pub fn open_vault_folder(cs: State<'_, ConsoleState>", "the command's only argument is the managed state");
}
