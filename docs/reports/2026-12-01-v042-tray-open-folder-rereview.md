PASS

# Re-review (round 2, last): fix/v042-tray-open-folder (36b643bf), 2026-12-01

Base: `origin/main`. Diff: `git diff origin/main...HEAD`, two commits, three files:
`app/Cargo.toml` (1+/1-), `docs/reference/app.md` (2+/2-), and the round-1 report
`docs/reports/2026-12-01-v042-tray-open-folder-review.md` (new, 70 lines). No contract-list file is in
the diff.

## Round-1 findings

- **M1 (how a tray refusal is reported): no change in this branch, and none was needed.** M1 was input
  to the follow-up's design, not a defect in this diff. No tray code changed here, so there is nothing
  to apply it to. The fixer adopted the recommendation for the follow-up: one line in
  `cs.data_dir.join("logs")/open-folder-<stamp>.txt`, with `let _ =` on every I/O step, inside the
  spawned thread, and neither `eprintln!` nor `updates::note_error`. That matches what `quit` does
  (`app/src/tray.rs:80-86`). The decision still needs Quinn's yes. It is listed below.

## What changed since round 1

Only 36b643bf, which commits the round-1 report. It is LF (0 CRs at HEAD), and it contains no token,
student content, personal path or account name. The code commit 5b223b81 is the same one round 1
passed: `windows = {` is whitespace only with an identical feature list, and the `app.md` rewrap
keeps the wording.

I checked the fixer's claims again:
- `app/tests/account.rs:2214` still pins `tray_src.matches("\"explorer.exe\"").count() == 1`. The
  file holds the entitlement tests, so it is on the contract list, and handing the tray change back
  was correct.
- `app/src/tray.rs:125` still spawns `explorer.exe` with no check. The tray sentences in
  `docs/reference/app.md:34` and the `app/src/open_folder.rs:10` doc comment ("still spawns
  `explorer.exe`") still describe this branch, so leaving them was right.

The fixes added nothing new. Single-user assumptions, frozen references, engine and app invariants,
`generate_handler!` lists, cloud, privacy and workflows are all untouched. The fixer reports a full
workspace run with 3455 passed, 0 failed, 3 ignored (the by-design three), and only the accepted
`.rsrc` warning.

## Still open: the task's main item

This branch does not deliver the task's main item. With the vault folder missing, the tray's
*Open vault folder* still opens Explorer's default view. Two things have to happen, in this order:

1. contract-engineer changes the `account.rs:2214` pin so it allows the tray to stop using
   `explorer.exe`. Ideally it becomes a pin that the tray arm calls `open_folder` inside
   `std::thread::spawn` and not inline.
2. An implementer task points `tray.rs:120-126` at the checked opener and records a refusal as in M1.
   It must land with or after step 1, or `cargo test --workspace` goes red.

## For Quinn

- **How a tray refusal is recorded.** Recommendation: write one line to
  `logs/open-folder-<stamp>.txt` under the profile's data dir, the way `quit` does. Do not use
  `eprintln!`: release builds set `windows_subsystem = "windows"`, so the message reaches nobody. A
  visible message can be a later, separate ask.
- **Merge this branch now or fold it into the follow-up.** Recommendation: merge it now on green CI.
  It is cosmetic and reviewed. The tray fix then goes to a new contract-engineer + implementer pair,
  and its PR does the student-journey live run.
