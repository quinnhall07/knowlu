PASS

# Review: fix/v042-tray-folder-check (0be75915), tray "Open vault folder" checks the folder first

Base: `origin/main` (64e6b302). Diff: `git diff origin/main...HEAD`, 4 files, +65 / -4:
`app/src/tray.rs`, `app/src/open_folder.rs`, `app/tests/open_folder.rs`, `docs/reference/app.md`.

No contract-list file is touched and nothing under `engine/tests/fixtures/` changed. `app/tests/account.rs`
was not edited.

## What was checked

- **Does what was asked, and no more.** The "vault-folder" arm (`app/src/tray.rs:120-129`) now calls
  `open_vault_folder_from_tray` (`tray.rs:155-164`). That function runs `open_folder::existing_folder(vault)`
  and calls the opener only on `Ok`. The single `Command::new("explorer.exe").no_console().arg(..)` is now
  inside the opener closure. It gets the same argument it got before, because `dir` is `vault` itself
  (`tray.rs:157`). No other arm, module or handler changed.
- **The account.rs pin.** `tray.rs` contains the quoted literal `"explorer.exe"` once (line 127). The comment
  on line 121 uses backticks, not quotes. `account.rs:2214` still holds.
- **The open_folder.rs pin.** `open_folder.rs` still contains none of `"explorer.exe"`, `Command::new` or
  `"cmd` (`app/tests/open_folder.rs:167`). The only change to that file is in the module doc. Keeping the
  new function in `tray.rs` is the right call.
- **What the student sees on a refusal.** The arm logs the refusal and stays silent. This matches the
  "diag", "run-now" and old "vault-folder" arms, which all ignore their errors with `let _`. The "update"
  arm is the one exception, and it has a settings row to show its error. A student who clicks the item
  with the folder gone now gets nothing, where before Explorer opened its default view. That is the change
  the task asked for, and nothing the student sees is worse.
- **The log file.** `logs/open-folder-<stamp>.txt` holds `format!("{refusal}\n")`, and `refusal` is
  always `FOLDER_MISSING` (`open_folder.rs:46`). It holds no path, no id and no student content. The
  stamp drops its colons the same way the quit arm's does (`tray.rs:115` and `:160`). These files are not
  pruned (`scheduler.rs:636` keys only on `slot-`), and `report::log_tail` does not read them
  (`report.rs:144`), so they never leave the device. Each file comes from a student's click, and two clicks
  in the same second write to the same name, so this is the quit arm's precedent and needs no finding.
- **Panics.** `is_dir`, `create_dir_all` and `write` return no error that can panic: the first returns a
  bool and the other two are discarded with `let _`. `now_ts(None)` is the call the quit arm already
  makes. Nothing is unwrapped.
- **The tests.**
  - `the_tray_opens_an_existing_vault_folder_and_logs_nothing` (`app/tests/open_folder.rs:114`) fails
    against an implementation that never calls the opener.
  - `the_tray_refuses_a_missing_vault_folder_and_logs_only_the_sentence` (`:130`) fails against the old
    behaviour (open with no check), because the opener would be called. It also fails if nothing is
    logged, because `read_dir(&logs).unwrap()` panics.
  - Each opener is a `RefCell` recorder, so no test spawns `explorer.exe`, opens a window or touches the
    network. Each scratch name is distinct and carries the pid, so the tests do not collide when run in
    parallel.
- **Handler lists.** `app/src/main.rs` is untouched. No command was added or removed, so the handler lists
  and their count pins are unchanged.
- **Docs.** The tray sentence at `docs/reference/app.md:34-37` now describes the check and the log file.
  It is the only tray mention under `docs/reference/`.
- **Gates.**
  - All four files are `i/lf w/lf`, and `git diff --check` is clean.
  - The author reports 3464 passed, 3 ignored and only the accepted `.rsrc` warning. I did not re-run it,
    because a reviewer does not run cargo.
- **Single-user assumptions.** There are none. The paths come from `ConsoleState`, and the stamp is the
  only generated name.

## Findings

**M1 (minor): the folder check runs on the tray's event-loop thread.**
- Where: `app/src/tray.rs:126`.
- Rule: the dispatch's check that the tray handler cannot block the tray thread.
- Problem: Tauri runs `on_menu_event` on the main event loop. The new `cs.vault.is_dir()` call (through
  `existing_folder`) now runs synchronously before anything else, where before there was only a
  `spawn()`. Settings' Open folder makes the same check inside an `async` command, off the UI thread.
- Failure scenario: a vault on a mapped network drive or UNC share whose server is unreachable (a laptop
  off the school network). `GetFileAttributesW` can wait out the SMB timeout, often several seconds and
  sometimes tens of seconds. During that time the tray menu, the window and every other tray item freeze.
  A local folder or an unplugged USB drive answers at once, so most students never see it.
- Fix: move the call onto a thread of its own, as the "run-now" and "update" arms do. Keep the single
  quoted literal:

  ```rust
  let (vault, logs) = (cs.vault.clone(), cs.data_dir.join("logs"));
  std::thread::spawn(move || open_vault_folder_from_tray(&vault, &logs, |dir| {
      let _ = std::process::Command::new("explorer.exe").no_console().arg(dir.as_os_str()).spawn();
  }));
  ```

  Keep the `use ...::NoConsole;` line in that scope. No test changes are needed, because the function's
  contract is the same.

**M2 (minor): a module-doc line is left at 135 columns.**
- Where: `app/src/open_folder.rs:11`.
- Rule: the file's own wrapping (the module doc wraps at about 100 columns).
- Problem: the edit lengthened the line instead of re-flowing the paragraph.
- Failure scenario: cosmetic only. The line runs past the column every other doc line keeps to.
- Fix: re-flow lines 10-13 so that each stays within about 100 columns. Keep the same words.

No important findings.

## Rulings the author made

- **A silent refusal, recorded in a log file.** Agreed. The three silent arms set the precedent, and the
  task allowed this fallback.
- **The function lives in `tray.rs`.** Agreed. The pin on `open_folder.rs` forbids `Command::new` there.
- **A failed Explorer start is still ignored.** Agreed. That is unchanged and was not in scope.
- **The vault path is not made absolute.** Agreed. The task asked for the same argument. A relative path
  is checked against the current directory, and the child process inherits that directory, so the check
  and the open resolve the same way.

## Unverified

No live tray click was made, by me or by the author.
