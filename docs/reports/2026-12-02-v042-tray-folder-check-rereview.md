PASS

# Re-review (round 2 of 2): fix/v042-tray-folder-check

Diff: `git diff origin/main...HEAD` (commits 0be75915, 42ff53dd, 3b277832). No contract-list file is in
the diff (`app/tests/account.rs` untouched), no fixture, no `surface-today-*.json`.

## Round 1 findings

- **M1 (closed).** `app/src/tray.rs:127-133`: the "vault-folder" arm now clones `cs.vault` and
  `cs.data_dir.join("logs")` and runs `open_vault_folder_from_tray` inside `std::thread::spawn`, the
  same shape as the "run-now" (line 46) and "update" (line 73) arms. Nothing but two clones and a
  thread spawn runs on the event loop, so `is_dir` on an unreachable share can no longer freeze the
  tray. The pin `the_trays_folder_check_runs_off_the_event_loop` (`app/tests/open_folder.rs`) checks
  that the spawn comes before the call inside the arm.
- **M2 (closed).** `app/src/open_folder.rs:10-13`: the module doc is re-flowed to under 100 columns
  with the same words.

## What the fixes brought in

Nothing new. In detail:
- `app/src/tray.rs` still holds the quoted literal `"explorer.exe"` exactly once (line 131). The call
  is unchanged: same `no_console()`, same path argument. `account.rs`'s pin still holds.
- `use knowlu_engine::childproc::NoConsole` moved inside the closure, where the call is. It is in scope
  and causes no unused-import warning.
- The refusal log matches the quit arm (lines 112-116): the same `data_dir/logs` folder,
  `create_dir_all`, a colon-free stamp, and a body that holds only the sentence.
- The new pin is coupled to the arm's text: it locates the arm by `"vault-folder" =>` and ends it at
  `"report" =>`. If either arm is renamed or the arms are reordered, the test fails loudly rather
  than passing silently. That is acceptable for a source pin.
- Line endings are LF in all three files. `docs/reference/app.md` matches the code.

## Still open

None.

## For the controller

None to decide. The fixer reports a green workspace (3465 passed, 0 failed, 3 ignored, `.rsrc` only).
I did not run it again (the reviewer runs no cargo).
