PASS

# Re-review (round 2 of 2): v0.4.2 F-24, Settings "Open folder" (feat/v042-open-folder)

Base `origin/main`. Head `48bff267`, which holds the fixes on top of round 1's five commits (262cd7dd, 1be4d525, 183113e3, 0f736889, 4188cbaa). Round 1's report is `docs/reports/2026-12-01-v042-open-folder-review.md`, still uncommitted.

## Scope checks

- The diff is 13 files: round 1's 12 plus `app/Cargo.toml`.
- No file on the contract list is in the diff. Nothing under `engine/` is in it, so `engine/tests/fixtures/**` and the three `surface-today-*.json` references are untouched. `app/src/commands.rs` is not in the diff.
- `git ls-files --eol` reports `i/lf w/lf` for all 13 files, and none contains a CR byte.
- The fix commit did not touch `generate_handler!`. `open_folder::open_vault_folder` is still in the console list only, so the counts of 73 / 30 / 92 still hold.

## Round 1's findings

### M1: closed

- `app/src/open_folder.rs:45-47` adds `pub fn existing_folder`, worded as the fix asked.
- `existing_folder(dir)?;` is the first statement of both `shell_open_folder` bodies (`:59` and `:89`).
- `app/tests/open_folder.rs` no longer imports `shell_open_folder`, so no test can reach `ShellExecuteW`, whatever happens to the guard.
- The new test `the_openers_guard_refuses_anything_but_an_existing_folder` checks three cases: the guard accepts a real folder, and refuses a file and a missing path.
- The source pin checks three things:
  - the guard appears exactly twice;
  - its first appearance comes before `ShellExecuteW(`;
  - each `pub fn shell_open_folder(` body begins with it.
- I checked the pin against the source. The signature `-> Result<(), String>` contains no `{`, so `find('{')` lands on the opening brace of the body. The doc comments never quote the guard text exactly, so the count of 2 is exact.
- Both scratch files are now `not-a-folder.txt`, and `.cmd` appears nowhere in the suite.

### M2: closed

- `a_relative_vault_reaches_the_opener_absolute` (`app/tests/open_folder.rs:95-109`) uses `../target/qo-open-folder-rel-<pid>`.
- The implementer's reason for changing the path from `target/` holds. Integration tests run in `app/`, and `.gitignore:2` ignores only the root `/target/`, so an `app/target/` folder would show up as untracked.
- The test asserts that the opener is handed an absolute path equal to `std::path::absolute(&rel)`. The implementer reports removing the `absolute()` call for one run and seeing the test fail.
- It deletes the folder before the asserts run, so a failing assert leaves nothing behind. `absolute()` does not need the path to exist, so the comparison is sound after the deletion.

### M3: closed (no automated test, which is expected)

- `ShellExecuteW` now runs on a fresh thread, `open_folder.rs:67-82`:
  - that thread first calls `CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE)`;
  - it calls `CoUninitialize` only when `init.is_ok()`, which covers `S_FALSE`, and `RPC_E_CHANGED_MODE` is correctly left unbalanced;
  - only the `Vec<u16>` moves into the closure, and it lives across the call;
  - the closure turns the `HINSTANCE` into an `isize` before it returns, so nothing that is not `Send` crosses back.
- A join error becomes the sentence "Windows could not open the folder."
- `app/Cargo.toml` adds `Win32_System_Com`, with a comment, and `Cargo.lock` does not change.
- `docs/reference/app.md` describes the thread and the COM setup.

## New findings

I found nothing important. Two cosmetic nits, neither blocking:

- **N1, `app/Cargo.toml:95`:** the line reads `windows ={ version = ...`, with the space after `=` missing. It is valid TOML and only a formatting slip. **Fix:** `windows = { version = ...`, whenever that file is next touched.
- **N2, `docs/reference/app.md:32-33`:** the rewrapped sentence leaves one line much longer than its neighbours. **Fix:** rewrap it on the next docs pass.

## For Quinn / the controller

1. **The live check is still owed.** CLAUDE.md requires a live run before the PR is called ready, and M3 has no automated test, so the live run is the only proof that the COM thread opens Explorer.
   - **Recommendation:** on a scratch profile and scratch vault, open Settings through the DOM and press Open folder.
     - Confirm that an Explorer window for the vault appears: enumerate top-level windows, or take a `PrintWindow` capture of it. Never use OS input.
     - Confirm that the Vault row shows no status text.
     - Rename the vault folder, press the button again, and confirm the row shows the "can't find this profile's folder" sentence.
   - Say all of this in the PR.
2. **The timing test failed in the implementer's workspace run.** The test is `commands.rs::a_write_waits_for_the_vault_lock_a_sync_would_be_holding`, with measured waits of 123.7 ms and 136.6 ms against a 150 ms floor. It passed 3 of 3 runs on its own. This branch does not touch `commands.rs` or the vault lock.
   - **Recommendation:** treat it as load-related flakiness, which is not this branch's to fix. Merge on a green CI run. Record it in HANDOFF as a possible flake so it can get its own small fix (a looser floor, or a check that measures order rather than duration) if it recurs.
3. **The tray follow-up (round 1, question 9).** `tray.rs:125` still spawns `explorer.exe` without checking the folder.
   - **Recommendation:** leave it out of F-24, which is scoped to Settings. Log it in HANDOFF: the tray should call `open_folder::open_vault_folder_with(&cs, open_folder::shell_open_folder)`.
4. **The two reports are uncommitted.** Round 1's report and this one are both untracked in the worktree.
   - **Recommendation:** the controller commits both in one docs commit on this branch before the PR.
5. **M3 has no test.** That is expected, since the only proof opens a window.
   - **Recommendation:** the PR should say so and point to the live check in item 1.
