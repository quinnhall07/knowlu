PASS

# Review: v0.4.2 F-24, Settings "Open folder" (feat/v042-open-folder)

Base `origin/main`; commits 262cd7dd, 1be4d525, 183113e3, 0f736889, 4188cbaa. Size: Small (roadmap §5.8, row F-24, "Small only if it is a new module ... and never touches `app/src/account.rs`"). It holds to that.

Verdict: PASS with three minor fixes. Nothing here blocks a push. Each fix is a small, fully specified change.

Diff scope: 12 files. Nothing under `engine/`. No contract-list file is touched (`app/src/{account,credentials,updates}.rs`, the oracle/sync/entitlement tests and `engine/tests/fixtures/**` are all untouched). `app/src/commands.rs` is not in the diff. None of the changed files contains a CR byte, so all are LF.

## Findings

### M1 (minor): a regression in the real opener's guard would make the test run a `.cmd` file on the live desktop

- **Where:** `app/tests/open_folder.rs:82-84` (`the_system_opener_refuses_anything_but_an_existing_folder`).
- **Problem:** the test passes a real file, `not-a-folder.cmd`, to the real `shell_open_folder`. Today the `is_dir` check at `app/src/open_folder.rs:47` refuses it. If someone drops or reorders that check, the test does not simply fail. It calls `ShellExecuteW("open", "...\not-a-folder.cmd")`, and that runs the batch file: a console window opens on the shared desktop. The test's only way to fail is to execute a file. The rule against touching the real desktop is meant to prevent exactly this.
- **Failure scenario:** a refactor moves the guard below the `ShellExecuteW` call. `cargo test --workspace` then flashes a `cmd` window on the live desktop and runs `echo no`, and only after that reports a failure. A less harmless file name or body would be worse.
- **Fix:**
  1. Move the guard into its own function in `app/src/open_folder.rs`:
     ```rust
     pub fn existing_folder(dir: &Path) -> Result<(), String> {
         if dir.is_dir() { Ok(()) } else { Err(FOLDER_MISSING.to_string()) }
     }
     ```
  2. Make it the first statement of both `shell_open_folder` bodies: `existing_folder(dir)?;`.
  3. In the test, call `existing_folder` on the file and on the missing path in place of `shell_open_folder`. That way no test ever reaches `ShellExecuteW`.
  4. Add a source pin to `the_module_opens_by_shell_execute_and_takes_no_path_from_the_page`. It should check that in `open_folder.rs` the text `existing_folder(dir)?;` comes before `ShellExecuteW(`.
  5. Rename the scratch file to `not-a-folder.txt`. A `.cmd` then appears nowhere in the suite.

### M2 (minor): no test proves the path is made absolute

- **Where:** `app/src/open_folder.rs:32` (`std::path::absolute(&cs.vault)`). There is no test for it in `app/tests/open_folder.rs`.
- **Problem:** `resolve_vault` (`app/src/state.rs:370`) returns `--vault` as given, so the vault path can be relative. The module comment and `docs/reference/app.md` both say the path is made absolute before the opener sees it. But every test builds its vault from `std::env::temp_dir()`, which is already absolute, so deleting line 32 would fail nothing.
- **Failure scenario:** a later edit drops the `absolute` call as redundant. `ShellExecuteW` then resolves a relative `--vault` against the process's current directory, while the `is_dir` check ran against the same relative path. The suite stays green.
- **Fix:** add a test `a_relative_vault_reaches_the_opener_absolute`:
  - make a folder at the relative path `target/qo-open-folder-rel-<pid>`. Cargo runs integration tests with the package root as the working directory;
  - build `ConsoleState::open(PathBuf::from("target/qo-open-folder-rel-<pid>"), <temp appdata>)`;
  - run it through the recorder and assert `seen[0].is_absolute()` and `seen[0] == std::path::absolute(&rel).unwrap()`;
  - remove the folder afterwards.

### M3 (minor, recommended, not blocking): COM is not initialised before `ShellExecuteW`

- **Where:** `app/src/open_folder.rs:59`. The command runs on a Tauri async worker thread (`#[tauri::command(async)]`, `:75`).
- **Does it matter?** In principle, yes. Microsoft's `ShellExecuteW` remarks (learn.microsoft.com, "ShellExecuteW function (shellapi.h)", Remarks) say: "Because ShellExecute can delegate execution to Shell extensions ... that are activated using Component Object Model (COM), COM should be initialized before ShellExecute is called. Some Shell extensions require the COM single-threaded apartment (STA) type", using `CoInitializeEx(NULL, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE)`. They add that some calls never use an extension, "Nonetheless, it is good practice to always initialize COM". The "open" verb on a folder goes through the shell's folder handler.
- **Does it matter in practice?** Usually not. Shell32 brings up COM for its own handler when the thread has none. The same uninitialised call in `account.rs:659` is live-proven for URLs.
- **The real exposure:** a worker thread that other code has already put into the multithreaded apartment (MTA), combined with an STA-only shell extension. One example is a cloud-sync provider on a OneDrive-backed vault. If that happens, the student sees "Windows could not open the folder (code N)." in the Vault row, and the tray's spawned `explorer.exe` still works.
- **Fix:**
  1. In `#[cfg(windows)] shell_open_folder`, after the guard, make the call on a fresh `std::thread::spawn(...).join()`.
  2. In that thread, call `CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE)`, then `ShellExecuteW`, then `CoUninitialize()` if init succeeded. Map a join error to the same `Err` sentence.
  3. Add `"Win32_System_Com"` to the `windows` features in `app/Cargo.toml:93`.
- **If not taken:** deferring this is defensible because the pattern matches `account.rs`. Record the deferral in the PR.

## The questions in the dispatch

1. **Opens only the console's own vault folder.** Yes. The command's only parameter is `State<'_, ConsoleState>` (`:76`), and a source test pins that. The path is `cs.vault` run through `std::path::absolute` (`:32`), and `is_dir()` is checked before the opener (`:33`) and again inside it (`:47`). Each awkward path:
   - **`.lnk`:** a regular file, so `is_dir` is false and it is refused (Rust does not follow shell links).
   - **Junction or symlink to a folder:** `is_dir` follows it, and Explorer opens the folder. That is correct.
   - **UNC:** `absolute` leaves it as it is. A reachable share opens; an unreachable one fails `is_dir`, possibly after a network timeout on the worker thread, never on the page's thread.
   - **Spaces:** harmless. `lpFile` is a path, not a command line, and `lpParameters` is null.
   - **Trailing dot or space:** `absolute` (GetFullPathNameW) strips it the same way the file system does for `is_dir`, so the check and the call name the same object.
   - **Interior NUL:** Rust's `is_dir` errors, so the path is refused before the wide string is ever truncated.
   - **Verbatim `\\?\` paths:** not produced, because nothing in `app/src` canonicalises.
   - **What remains:** a time-of-check/time-of-use swap of the folder for a file, and a `desktop.ini` or `.{CLSID}` folder. Both need write access to the student's own folder, and Explorer's double click behaves the same way. Neither is a finding.
2. **Wide string and return value.** `encode_wide().chain(once(0))` gives a NUL-terminated string that lives across the call (`:55-59`). `result.0 as isize > 32` is the documented success test, the same as `account.rs:660`.
3. **Thread and panics.** `#[tauri::command(async)]` with `State<'_>` follows the established pattern (28 other commands use it), so the work runs off the webview thread. Nothing can panic: `absolute`'s `Err` falls back to the original path, `is_dir` never panics, and both arms return JSON.
4. **COM:** see M3.
5. **Handler lists.** The console list has it at `app/src/main.rs:270` and the wizard list (`:181`) does not. Recounted by hand from `main.rs`: console 73, wizard 30, 11 shared (`launch_state`, `pick_folder`, `pick_file` and eight `account::` commands: `google_sign_in`, `send_magic_link`, `verify_email_code`, `sign_out`, `open_policy`, `entitlement_now`, `open_checkout`, `checkout_offer`), so 92 distinct. `docs/reference/app.md` is right, and so is the pin in `ui_shell.rs`.
6. **Computation and vault writes.** `commands.rs` is untouched. The new module writes nothing: no note, no app data, no ledger.
7. **Desktop and red tests.** No test opens a window today: the recorder stands in for the opener, and the real opener sees only paths it refuses (but see M1 for what a regression would do). Each new test fails without its code: `open_folder.rs` will not compile without the module, `handler_lists.rs` fails without the registration, `ui_shell.rs` fails on the count, `ui_settings.rs` fails without the markup and the click handler, and t16 fails without the button.
8. **One home, no single-user assumption.** The vault comes from `ConsoleState::vault`. There is no literal path, profile, account or credential, and the fixture uses invented values.
9. **The tray.** `tray.rs:125` still spawns `explorer.exe <vault>` with no check. A student sees a difference only when the folder is gone: Settings says "Knowlu can't find this profile's folder…", while the tray item quietly opens Explorer's default view (Documents or This PC). Leaving it out of this branch is the right scope, because F-24 is Settings only and touching the tray would widen a Small piece. Logged as a follow-up for HANDOFF: the tray should call `open_folder::open_vault_folder_with(&cs, open_folder::shell_open_folder)`. The tray cannot show the refusal, but it would stop opening the wrong folder.
10. **Page behaviour.** The page sends no argument: `KnowluData.call("open_vault_folder", {})`. The refusal goes through `say` (`settings.js:47-51`, `textContent`, so it is escaped). A rejected call becomes `unreachable` in `data.js:150` and is said the same way. Success shows nothing and raises no toast. Each press clears the note first.
11. **Button place and style.** It is an `obtn`, like Copy and Switch profile, sitting first in the row's `.st-c`, which wraps (`settings.css:35`). The note copies Profile name's `st-hint role="status"`. No signed spec decides its placement: the v0.4.0 spec (`docs/specs/2026-11-17-v0.4.0-new-ui-design.md:104`) only defers it, and roadmap `:370`/`:1195` give no layout.
12. **Fixture envelopes.** Both `-answers.json` diffs match `t16.py`'s `dump` exactly: `indent=1`, `sort_keys=True`, `open_vault_folder` sorted between `mail_status` and `profile`, `error` before `ok`. They were made by the tool, not by hand.

The rest of the checklist found nothing: no new data class (privacy page and `PRIVACY_VERSION` untouched), no telemetry, no tokens or student content in logs, and no CI or workflow change.
