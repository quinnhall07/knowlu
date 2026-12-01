//! Settings' *Open folder* (v0.4.2, F-24): `open_folder::open_vault_folder` opens the profile's own
//! vault folder in the system file manager and nothing else. It takes no path from the page; the
//! path is `ConsoleState::vault`. Every test here drives the testable core with a recording opener,
//! or the real opener only on paths it must refuse, so no test ever opens a window on the desktop.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use knowlu::open_folder::{open_vault_folder_with, shell_open_folder};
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
    let file = root.join("not-a-folder.cmd");
    std::fs::write(&file, "echo no\n").unwrap();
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

/// The real opener checks for itself, before `ShellExecuteW` is reached: a file or a missing path is
/// an `Err` and nothing is launched. (It is never called here on a real folder: that would open a
/// window on a live desktop.)
#[test]
fn the_system_opener_refuses_anything_but_an_existing_folder() {
    let root = scratch("system");
    let file = root.join("not-a-folder.cmd");
    std::fs::write(&file, "echo no\n").unwrap();
    assert!(shell_open_folder(&file).is_err(), "a file must be refused before ShellExecuteW");
    assert!(shell_open_folder(&root.join("missing")).is_err(), "a missing path must be refused before ShellExecuteW");
    let _ = std::fs::remove_dir_all(&root);
}

/// Source pins: the folder opens through `ShellExecuteW`, never through `explorer.exe`, a child
/// process or a shell string; the command takes nothing from the page but the managed state; and it
/// does not reach into `account.rs`, which is on the contract list.
#[test]
fn the_module_opens_by_shell_execute_and_takes_no_path_from_the_page() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("open_folder.rs");
    let src = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    assert!(src.contains("ShellExecuteW("), "the folder opens through ShellExecuteW");
    for banned in ["\"explorer.exe\"", "Command::new", "\"cmd", "account::"] {
        assert!(!src.contains(banned), "open_folder.rs must not use {banned}");
    }
    let sig_at = src.find("pub fn open_vault_folder(").expect("the command is defined here");
    let sig = &src[sig_at..sig_at + src[sig_at..].find(')').unwrap()];
    assert_eq!(sig, "pub fn open_vault_folder(cs: State<'_, ConsoleState>", "the command's only argument is the managed state");
}
