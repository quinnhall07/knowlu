PASS

# Re-check (the second and last review): feat/v043-records-settings (T10, T9, T5, T6, T7, T12, T13)

`reviewer` (Opus 5.5, high): PASS. `contract-reviewer` (Opus 5.5, xhigh): PASS. 2026-12-02.

Both reviewers read the branch before its commit messages were corrected, so the hashes in their text are the old ones. The builders' dispatch had passed the main session's co-author line, and seven commits built by Opus or Sonnet agents ended with a Fable line. Neither branch was on origin, so the main session rewrote the messages only (the tree at the head is identical, checked with `git diff`) on 2026-12-02. Old hash, new hash:

| Before | Now | Commit |
|---|---|---|
| `2f7566eb` | `80ec349a` | docs: toolchain names the zero-byte engine trap; .gitattribut |
| `ccf26144` | `8b27ee1c` | T9, salvage slice 2: ingest bounds the gradebook uid pin |
| `c6a3fca3` | `8ac864c9` | T5, F-17: ingest writes a run record; runs::source_reads read |
| `5686a9da` | `508dba10` | T6, F-23: runs::set_local_times rewrites the local times line |
| `ec35d9ab` | `0b39dfd2` | T7, F-25: backup::export zips the note folders and profile/ f |
| `7f3f2b30` | `d907cc7e` | T12: source_reads, update_times, set_update_times and export_ |
| `9414b1ca` | `73e3edd3` | T13: Settings shows read times, the new source rows, the upda |
| `fbe3d6c4` | `92e7d103` | F-23 review I1: a time an earlier save that day added never r |
| `a5205d4b` | `d1b9a67c` | F-25 review M2: export refuses a folder inside the vault |
| `e03cfb34` | `3ce014c9` | Review M3: the update-times refusals say times as the row doe |
| `602969d9` | `17ded932` | Review M1 and M4: a time a time field cannot hold is kept, no |
| `73c361af` | `4aeec8b6` | Review M1 follow-up: the time fields escape their label inlin |

## The controller's record of what the re-check left open

- **The co-author lines:** corrected as above, before the first push.
- **Four of T12's five commands are here.** `closed_tasks` (its inner function, its command, the console-list entry, a `handler_lists.rs` test, and the console count moved from 77 to 78) is built on `feat/v043-rest`, cut from both branches merged.
- **The marker's under-count** (a time a first save added is left out of `was` on a second save within 24 hours): accepted as the re-check recommends, no false amber. D6 gains one sentence and the doc comment on `SCHEDULE_CHANGED` is reworded, both on `feat/v043-rest`.
- **`docs/reference/app.md` still quotes 73:** T17 (docs) recounts by script after the last merge.

---

## `reviewer`

PASS

## Second review of feat/v043-records-settings (worktree v043-records), checked against origin/main

No contract-list file is in `git diff --stat origin/main...HEAD`. The fix commits are `fbe3d6c4`, `a5205d4b`, `e03cfb34`, `602969d9` and `73c361af`. I did not run cargo; the test results below are as the owners reported them.

### My round-1 findings

- **M1, still open, and it belongs to the merge train.** As planned, nothing changed on this branch. `closed_tasks` is still missing from the console list, and `app/tests/ui_shell.rs:300` still pins 77. Nothing on the branch records the follow-up: the spec's T12 row at `docs/specs/2026-12-01-v043-shown-design.md:353` still says five commands and 78. Recommendation: the T18 record and this PR's body should say that whichever of this branch and feat/v043-read-model merges second adds `commands::closed_tasks` to the console `generate_handler!` list, adds `the_console_list_names_closed_tasks_and_the_wizard_list_does_not` using `console_only`, and moves ui_shell.rs:300 to 78. After that, T17 recounts `docs/reference/app.md`, which still says 73.
- **M2, closed** (`a5205d4b`).
  - The fix: `engine/src/backup.rs:160-163` canonicalizes the destination and the vault after `create_dir_all` and before the temp zip exists. If the destination is the vault or inside it, export returns "Choose a folder outside your Knowlu folder."
  - The test: `an_export_into_the_vault_is_refused_and_writes_nothing` tries `tasks/` and the vault root and compares `tree_bytes`.
  - Both paths are canonicalized the same way, so the `\\?\` prefix Windows adds cannot cause a false negative.
  - One small gap, not raised as a finding: if the chosen folder does not exist yet and sits inside the vault, `create_dir_all` makes an empty folder there before the refusal. The picker only returns folders that already exist, and the engine ignores empty folders.
- **M3, closed** (`e03cfb34`).
  - Export's refusal now reads "Choose a folder to export to." (`app/src/commands.rs:326`), and `app/tests/commands.rs` checks for that exact sentence.
  - `runs::said` gives 12-hour times. I checked the edge cases: 0 shows as 12 AM, 12:00 as 12 PM, 00:05 as 12:05 AM, and 22:45 as 10:45 PM. The repeat and too-close refusals now use it.
  - The tests cover both the plain cases and the cases with minutes. The "not a time" refusal still says HH:MM. That is correct, because it quotes what is in the file.
- **M4, closed by a different fix** (`602969d9`, `73c361af`).
  - The owners were right to reject my wording. A `data-held` fallback would send a time back when the student empties its field on purpose, so no time could ever be removed.
  - Their fix: `timesInputsHtml` pads a one-digit hour ("8:00" becomes "08:00", which `strict_minutes` accepts). Any other value a time field cannot hold is drawn as a `type="text"` field that keeps it.
  - `saveTimes` reads every `input[data-time]` whatever its type, so a time from the file is either sent back and refused by name, or removed because the student cleared it. Nothing is dropped without a word.
  - The label is now escaped inline with `h(name)`, which the markup scan in `ui_shell.rs` accepts. Three pins were added to `t13_the_update_times_row_reads_saves_and_says_a_refusal`.

### What the fixes could have broken

I found nothing.
- **Contract-reviewer's I1 fix** (`fbe3d6c4`, `runs.rs:581-602`, `kept_since_last_save`): `kept_since_last_save` only filters `was` against the marker from the last 24 hours. It is deterministic, keeps the order of the list it replaces, and the marker still goes through `write_marker`. The test `the_marker_is_dumps_value_...` is unchanged.
- **Byte formats:** no fixture, run record, `VIAS` or frontmatter format changed.
- **Single-user assumptions:** none were added.
- **Tests and warnings:** the owners report 3511 passed, 0 failed and 3 ignored (the three ignored by design). The only warning is the accepted `.rsrc` line.

No report path was named, so this message is the report.

---

## `contract-reviewer`

PASS

## Re-check of feat/v043-records-settings, round 2 (contract-reviewer)

I diffed `origin/main...HEAD` in ``. The fix commits are fbe3d6c4, a5205d4b, e03cfb34, 602969d9 and 73c361af. `git merge-tree --write-tree origin/main HEAD` reports no conflicts. I did not run a build. I relied on the implementer's gate: 77 binaries, 3511 passed, 0 failed, 3 ignored, with only the accepted `.rsrc` warning.

### Round-1 findings

- **I1, closed.** `set_local_times` (`engine/src/runs.rs:589-591`) now calls `kept_since_last_save` (`:601-610`) before `write_marker`. Both comparisons go through `runner_clock`, so '7:30' and '07:30' count as the same time. I traced both new tests by hand:
  - (a) After saves at 10:00 and 10:05 the marker holds `was` ['18:00'], so the 08:00 due time falls before `at` and is dropped. The result is [].
  - (b) After two saves `was` is ['18:00'], so yesterday's 18:00 still reads missing, and today's 09:00 and yesterday's 23:00 are dropped.

  A third save stays correct, because each save's `was` is filtered by the one before. An older entry (24 hours or more) falls back to `before` and cannot reach any due time still in the window. With one save, the marker bytes are unchanged: `now_ts(Some(at))` gives the same string as `now_ts(now)`. The plan's change 2, D6 and the setter's doc all say what `was` now holds.
- **M1, closed.** `timesInputsHtml` (`app/static/js/pages/settings.js:468-480`):
  - It pads a one-digit hour, so '7:30' becomes '07:30'.
  - It draws a time field only for `([01]\d|2[0-3]):[0-5]\d`. Anything else, including '24:00', '7:60' and ' 7:30', goes in a text field that keeps the value. Save sends it back and `strict_minutes` refuses it by name.
  - No non-empty time is dropped without the student seeing it, and emptying a field on purpose still removes that time.

  Three pins in `t13_the_update_times_row_reads_saves_and_says_a_refusal` cover this. Writing the label as `h(name)` inline keeps it inside the D5 markup scan. Declining M4 is right: falling back to `data-held` would mean a time could never be removed.
- **M2, closed.** `backup::export` (`engine/src/backup.rs:160-163`) canonicalises both paths and refuses a destination at or under the vault before the temp file exists. `an_export_into_the_vault_is_refused_and_writes_nothing` covers both `tasks/` and the vault root and checks the vault's bytes are unchanged.
  - Observation, no action needed: `create_dir_all(dest)` still runs before the check. A destination that does not exist yet but would sit inside the vault leaves an empty folder behind (`tree_bytes` does not see empty folders). The folder picker only returns folders that exist, so the app cannot reach this.
- **M3, still open (PR body only).** `ui_shell.rs:300` is still 77 and `docs/reference/app.md:7-10` still says 73. This has to be carried into the PR body. See still_open.

### What the fixes could have broken

- **Byte identity:** the marker is still built with `ledger::dumps_value` plus a newline, and the single-save bytes are unchanged. No note, journal record, run record, ledger or `journal::VIAS` is touched. `runners.yaml` is still edited one line at a time on its raw bytes.
- **Ordering:** the marker is written before `runners.yaml` is renamed over, as before. A failed marker write still deletes the temp file and writes nothing.
- **Refusal wording (e03cfb34):** `said` matches fmt.js `clock`: 0 → '12 AM', 12 → '12 PM', minutes shown as ':05'. No doc or other test pins the old 'HH:MM' wording. `app/tests/commands.rs:1279` matches only a substring. The export test moved from `is_string()` to an exact sentence, which is stronger.
- **Tests:** no assertion is weakened. The changed strings are the deliberate new wording, and two cases were added. No `#[ignore]` was touched and no fixture bytes changed: the diff touches nothing under `engine/tests/fixtures`.
- **Judge once, sync, credentials:** not touched by these fixes.

### New, both Minor

1. **`engine/src/runs.rs:601-610`: real misses can be under-reported after two saves within 24 hours.**
   - Input: runners ['12:00','18:00'], UTC.
   - 2026-08-29 06:00: the student saves ['08:00','18:00'], and the 08:00 slot does not run.
   - 10:00: the student saves ['08:00','21:00'].
   - expected_status at 10:30 returns []. Before the fix it returned [(2026-08-29T08:00:00Z, missing)], which was a real miss.
   - If saves keep coming less than 24 hours apart, a time added by the first save is never counted as kept.

   This is the opposite trade-off to I1. A single `at` cannot avoid both errors, and this is the safe direction (an under-count, as in runs.rs:728). Recommendation: accept it, and say so in D6 in one sentence.
2. **`engine/src/runs.rs:373-374`: stale doc comment.** The doc on `SCHEDULE_CHANGED` still describes `was` as 'the list the file held before'. It needs a one-line rewording.

Nothing Critical or Important is open.
