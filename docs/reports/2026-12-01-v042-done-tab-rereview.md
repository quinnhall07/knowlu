PASS

# v0.4.2 Done tab (S-02, H-13, F-19): re-review, round 2

Branch `fix/v042-done-tab`, diff `origin/main...HEAD` (head `1d987dd0`). This round reviews the two fix commits, `f74a7e41` (engine and anatomy) and
`36a3620b` (the `ui_classes` comment), against the four round 1 findings. It also re-reads the whole of `closed_this_week` as it stands now. It does not
reopen the sections that passed in round 1 (`docs/reports/2026-12-01-v042-done-tab-review.md`).

## Gates and scope

- The diff has no contract-list file, nothing under `engine/tests/fixtures/`, and no `surface-today-*.json` reference. `engine/tests` and `app/src` are
  untouched.
- No file in the diff contains a carriage return at `HEAD`, and none of them is a `*.ps1`, so all are LF as they should be.
- I ran no cargo, by rule. The fixers report `cargo test --workspace` green: 76 suites, 3439 passed, 0 failed, the 3 designed ignores, and only the
  accepted `.rsrc` warning. The one red run they saw was `app/tests/commands.rs::a_write_waits_for_the_vault_lock_a_sync_would_be_holding`. That test
  asserts a wait of at least 150 ms and never reads the closed list. It passed on the rerun.
- **The t10 envelopes still match after `f74a7e41`, by reading the code; nobody has run it.** In t10 (`t10.py:155-159`), `task_a1b2c3d402` closes in one
  write on two fields, which is two records at one moment. The new `retain` + `push` leaves it as one row in the same place. `task_a1b2c3d406` closes
  once. The re-opened task is removed. No create lands on a freed path. So the order stays `[402, 406]` and the fields do not change.
  `f74a7e41` touches no envelope.

## Round 1 findings

| ID | Status | Evidence |
|---|---|---|
| M1 | Closed | `surface.rs:1970-1971` is now `order.retain(|p| *p != path); order.push(path.clone());`. The doc comment (`1891-1893`) and the in-loop comment (`1906-1908`, `1968-1969`) say "latest close". The test `a_later_close_moves_the_row_to_that_close` (`surface.rs:3416`) closes A at 10:00 and B at 11:00, deletes A at 12:00, and expects `["B","A"]`, with A's `when` set to the 12:00 stamp. Anatomy adds "A later close moves the row". A single write that closes on two fields still makes one row: the `retain` removes the row's first entry before the second is pushed. |
| M2 | Closed | `closed_this_week_reads_the_journal_and_marks_who` now closes `tasks/c.md` as `system:approvals` and expects `("tasks/c.md","system")` (`surface.rs:3252`). Excluding approval cards is still tested by the tasks-only test from round 1. |
| M3 | Closed | Anatomy says "`id` (the note's `id:`, as the closing record carries it; `null` when the note had none)". `Closed::id` has the matching doc comment (`surface.rs:1856-1857`). `ui_classes.rs:234-235` now reads "A close's id is its note's, but the class page's done list is read-only". |
| M4 | Closed | A `create` at a listed row's old path re-keys that row to where its note now lives: `by_path`, `order` and `completion_closes` all move together (`surface.rs:1927-1943`). The new note then starts at `at` with no row. The test `a_new_task_at_a_deleted_tasks_path_is_its_own_row` (`surface.rs:3436`) expects two rows, PHY 101 then ENG 102. Re-opening the new task removes only the ENG 102 row. |

I traced the re-key's edge cases and found none broken:

- **A row later moved again.** The row's key becomes the archive path and its `moved_to` entry is removed. A later record at the archive path matches
  the key directly, and a later `move` from there adds a new `moved_to` entry, because `by_path` contains the key.
- **The final read.** It looks up `moved_to.get(&p).unwrap_or(&p)`, so after a re-key it reads the note at its new key.
- **A stale `moved_to` entry.** One cannot exist without a row: a `delete` always closes and so adds a row, and a `move` adds an entry only for a key
  already in `by_path`. Even so, the code removes the entry before it checks for a row.
- **Rows sharing a `path` value.** The old and new rows can now carry the same `path` value. Nothing in `app/static` reads a closed row's `path`; the only
  `.path` reads are in `week.js`, `settings.js` and `picker.js`, on other data. Anatomy and the `Closed::path` doc comment describe the field as before.

## New in this round

- **N1 (minor, no change needed).** `surface.rs:1938-1940`, `1990-1991`. When a row is re-keyed, its completion-close flag moves with it. The Undo check
  then reads the note at its new place. Before the fix it read the old path, where after a `move` nothing (or the new note) lived. The comment at
  `1990-1991` says a student who "moved it" has already undone the close. That stops being true in one case:
  1. `agent:knowlu.completion` closes a task;
  2. something `move`s it (not `delete`, since a delete is a non-completion close and clears the flag);
  3. a new note is created at its old path.

  If the moved note still reads `status: done`, Undo is offered on it. The id still names a live note, and that note is still the agent's close, so
  offering Undo is defensible. Before the fix, the check would have read the new note instead, which was worse. No test covers the case. I found no
  student journey that reaches it today: task moves come only from `write move` and `sync` replaying a move. Recommendation: leave the code. If
  anyone touches the function again, add "(unless a new note took its old path)" to that comment.

Nothing else new. The fixes add no model call, no vault write, no new JSON path and no new data class, and they leave the frontmatter, `VIAS` and run
records alone. Order is still deterministic: one pass over the journal in order, with `Vec` and `BTreeMap` only.

## For the controller

- **Run t10.** Run `scripts/ui-fixture/checks/t10.py --make` then `git diff --exit-code scripts/ui-fixture/envelopes` before the push. Reading the code
  says they still match, but neither fixer ran it.
- **The live proof is owed.** Roadmap 5.8 asks for "The Done tab on a scratch vault with a re-opened task": a scratch profile on a scratch vault,
  driven through the DOM, before the PR is called ready. Recommendation: in that run, also tick a task, delete it from Details, and confirm it moves
  below a later close (M1). Then open its class page and confirm the read-only done list under Due.
- **The round 1 report is already committed.** `1d987dd0` commits it on the branch, although the dispatch said to leave it for the controller.
  Recommendation: keep it. It is report-only and belongs on the branch anyway. Leave this re-review uncommitted until you commit it.
- **HANDOFF.md:157** still lists the Done tab as a small item. Recommendation: docs-keeper updates it after the merge (carried from round 1).

## For Quinn

These are carried from round 1 and do not block the merge.

- **(b) The "You / Knowlu / Lapsed" mark now sits beside the date.** It moved there because the Class column has to show the class now.
  Recommendation: accept it as is. The v0.4.0 design note fixes the columns as check, Task, Class, Due, Estimate, and the mark is console-ui's call
  inside that.
- **(c) The class page heading is "Done this week".** Recommendation: keep it, since it follows anatomy's `closed_this_week`. Change it to "Done" only if
  you want it to match the tab word. Either way, the window is the last 7 days, not the calendar week.
- **Deleted is not done.** A deleted, tombstoned or restored-away task is still listed under Done with its real title. Recommendation: keep it for v0.4.2.
  Consider leaving out `op: delete` of a still-`active` task in a later release.
