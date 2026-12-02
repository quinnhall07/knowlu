PASS

# Review: fix/v042-tray-open-folder (5b223b81), 2026-12-01

Base: `origin/main`. Diff: `git diff origin/main...HEAD`, one commit, two files, 3+/3-.

## What the diff does

- `app/Cargo.toml:95`: `windows ={` becomes `windows = {`. Whitespace only; the feature list is
  byte-identical.
- `docs/reference/app.md:33-34`: the 117-character line is rewrapped at "browser / opener". The
  wording is unchanged. The new lines are 102 and 98 characters. Line 35 (the UA registrar heading,
  114) was already long and was not part of the ask.

Both cosmetic asks are done, and nothing else changed.

## The tray change was handed back, and that was correct

I checked the author's claim. `app/tests/account.rs:2214` pins
`tray_src.matches("\"explorer.exe\"").count() == 1`. The same file holds the entitlement tests at
:350, :381, :463 and :496, so it falls under "the oracle/sync/entitlement tests" on the contract
list, and only contract-engineer may edit it. Pointing the tray at `open_folder::shell_open_folder`
breaks that assertion. A dummy literal kept to satisfy it would defeat the pin. Stopping was the right
call. The docs sentence "the tray's *Open vault folder* still spawns `explorer.exe`" still describes
the code on this branch, so leaving it alone was also right.

## Checks

- Single-user assumptions: none.
- Frozen references and `engine/tests/fixtures/**`: untouched.
- Contract-list files: none in the diff.
- Engine and app invariants, `generate_handler!` lists and their count pins: untouched, since no code
  changed.
- Tests: none added, and none needed for a whitespace-only change. Nothing opens a window or reaches
  `ShellExecuteW`.
- Tray handler panic or blocking: not applicable, since `tray.rs` is unchanged.
- LF: both files have 0 CRs at HEAD, and `.gitattributes` gives `eol: lf`.
- Cloud, privacy, workflows: not touched.

## Findings

**M1 (minor; input to the author's decision 1, not a fix to this diff).** The author recommends
reporting a tray refusal with `eprintln!` plus no visible change. Two things in the code argue
against that:

- `app/src/main.rs:1` sets `windows_subsystem = "windows"` in release builds. A shipped build has no
  attached stderr, so the `eprintln!` line reaches nobody.
- The tray's own precedent rejects silent failure. `app/src/tray.rs:80-86` (R-P4a-24) and
  `app/README.md:83-87` both say that a tray action failing with nothing but `let _ = …` "is a menu
  item that visibly did nothing".

Failure scenario: a student moves or deletes their vault folder, then clicks *Open vault folder*.
Today Explorer opens its default view. With `eprintln!`, nothing happens at all, and no record is
left that support could read.

`updates::note_error` is callable without editing `updates.rs`. But its field shows on the update row
(`commands.rs:756`, `"action_error"`), so a folder error there would be mislabelled.

Fix: in the follow-up implementer task, record the refusal the way `quit` does. Write one line to
`cs.data_dir.join("logs")/open-folder-<stamp>.txt` with `let _ =` on every I/O step, inside the
spawned thread. Treat a visible settings-row message as a separate, later ask. If Quinn picks
`eprintln!` anyway, the PR should say plainly that it is invisible in release builds.

## For the follow-up (advisory, from the author's items 1-4)

- Item 2's source pin should also check that the arm spawns a thread (`std::thread::spawn`) and does
  not call the opener inline. Otherwise a blocking `ShellExecuteW` on the tray's event thread would
  pass the pin.
- Item 1 is contract-engineer's alone, and it should land before or with item 3. Otherwise
  `cargo test --workspace` goes red on `account.rs:2214`.
