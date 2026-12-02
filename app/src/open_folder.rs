//! Settings' *Open folder* (v0.4.2, F-24): the profile's vault folder, opened in the system file
//! manager. One console command, and it opens that folder and nothing else:
//!
//! - it takes **no path from the page**. The folder is `ConsoleState::vault`, the one the running
//!   console was launched on, so a page that has been tampered with cannot point it anywhere else;
//! - it refuses a path that is not an existing folder before the opener is reached, and the opener
//!   checks again for itself. `ShellExecuteW`'s `"open"` verb on a file would *run* that file, so a
//!   file is never handed to it;
//! - it opens by `ShellExecuteW`, the API the shell uses for a double click: no child process, no
//!   `cmd`, no shell string. The tray's *Open vault folder* (`tray.rs`) still spawns `explorer.exe`
//!   with the path, after the same `existing_folder` check; this module does not share that code, and it does not share `account.rs`'s
//!   browser opener either (that file is on the contract list, and that opener refuses anything but
//!   a web address).
//!
//! It writes nothing: no note, no app data.

use std::path::Path;
use serde_json::{json, Value};
use tauri::State;
use crate::state::ConsoleState;

/// The refusal for a vault folder that is not there (moved, renamed, deleted, or a drive that is not
/// plugged in), in words the page can show as they are.
pub const FOLDER_MISSING: &str = "Knowlu can't find this profile's folder. It may have been moved, renamed or deleted.";

/// The testable core: the vault comes from `cs`, the opener is passed in. The command hands it
/// `shell_open_folder`; a test hands it a recorder, so no test opens a window. Answers
/// `{ok: true, error: null}` or `{ok: false, error: "<sentence>"}`.
pub fn open_vault_folder_with(cs: &ConsoleState, opener: impl FnOnce(&Path) -> Result<(), String>) -> Value {
    // An absolute path, so `ShellExecuteW` never resolves a relative `--vault` against some other
    // current directory. On an absolute path this is the path unchanged.
    let dir = std::path::absolute(&cs.vault).unwrap_or_else(|_| cs.vault.clone());
    if !dir.is_dir() {
        return json!({ "ok": false, "error": FOLDER_MISSING });
    }
    match opener(&dir) {
        Ok(()) => json!({ "ok": true, "error": Value::Null }),
        Err(e) => json!({ "ok": false, "error": e }),
    }
}

/// The opener's guard: `Ok` only for an existing folder. Both `shell_open_folder` bodies begin with
/// it, so `ShellExecuteW`'s `"open"` verb, which would *run* a file, is never handed one; tests call it
/// on its own and never reach the shell call.
pub fn existing_folder(dir: &Path) -> Result<(), String> {
    if dir.is_dir() { Ok(()) } else { Err(FOLDER_MISSING.to_string()) }
}

/// Opens `dir` in the system file manager by `ShellExecuteW`'s `"open"` verb. Refuses anything that
/// is not an existing folder before the call, so this function on its own can open nothing else.
/// Success is a return value above 32, as the Win32 documentation defines it.
///
/// The call is made on a thread of its own with COM initialised as a single-threaded apartment
/// (`COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE`), as the `ShellExecuteW` documentation asks,
/// because the shell may hand the folder to a COM extension (a cloud-sync folder, say) that needs an
/// STA; the async command's worker thread may already be in the multithreaded apartment.
#[cfg(windows)]
pub fn shell_open_folder(dir: &Path) -> Result<(), String> {
    existing_folder(dir)?;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::{w, PCWSTR};
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let wide: Vec<u16> = dir.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let code = std::thread::spawn(move || {
        // SAFETY: a fresh thread, so this is its first COM call; it is balanced by `CoUninitialize`
        // below only when it succeeded, as the COM rules require.
        let init = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
        // SAFETY: `wide` is a null-terminated UTF-16 path owned by this closure and alive across the
        // call; `w!("open")` is a static null-terminated literal; the parameters and the working
        // directory are `None`, which the "open" verb on a folder does not read.
        let result = unsafe { ShellExecuteW(None, w!("open"), PCWSTR(wide.as_ptr()), None, None, SW_SHOWNORMAL) };
        if init.is_ok() {
            // SAFETY: pairs the successful `CoInitializeEx` above, on the same thread.
            unsafe { CoUninitialize() };
        }
        result.0 as isize
    })
    .join()
    .map_err(|_| "Windows could not open the folder.".to_string())?;
    if code > 32 { Ok(()) } else { Err(format!("Windows could not open the folder (code {code}).")) }
}

/// Knowlu is Windows-only; elsewhere the opener refuses rather than guess at a file manager.
#[cfg(not(windows))]
pub fn shell_open_folder(dir: &Path) -> Result<(), String> {
    existing_folder(dir)?;
    Err("opening a folder is only supported on Windows".to_string())
}

/// Settings' *Open folder*. Its only argument is the managed state: the page sends nothing. `async`
/// so the shell call runs off the webview's thread.
#[tauri::command(async)]
pub fn open_vault_folder(cs: State<'_, ConsoleState>) -> Value {
    open_vault_folder_with(&cs, shell_open_folder)
}
