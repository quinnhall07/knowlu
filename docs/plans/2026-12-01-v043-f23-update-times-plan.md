# F-23 "Change the times the plan updates": one-page Contract plan (v0.4.3)

**Review status, 2026-12-01.** Round 1: `docs/reports/2026-12-01-v043-review.md` (its I2 asked for this plan).
Re-review: `docs/reports/2026-12-01-v043-rereview.md`, verdict PASS. Open items applied as worded after the re-review;
not reviewed again.

**Status:** draft r1, 2026-12-01, new after the design note's review r1 (`docs/reports/2026-12-01-v043-review.md`,
finding I2). It rests on no unsigned ruling, so it can be reviewed now.

**Parent:** `docs/specs/2026-12-01-v043-shown-design.md`, D6.

**Why Contract:** saving new times rewrites a line of `config/runners.yaml`, bytes every wizard-made vault holds, and
adds a vault file, `state/schedule-changed.json`, that `runs::expected_status` reads. Roadmap `:1229` ("if the answer
changes vault bytes a vault already holds, the piece is Contract") and stop rule 8.2.2 (`:2312-2313`). The plan edits
no contract-list file.

## The exact change

1. **The setter.** A new `runs::set_local_times(vault, times, now) -> Result<(), String>` in `engine/src/runs.rs`.
   - **What it accepts:** one to three times, each `HH:MM` with two digits each, from 00:00 to 23:59, no repeats, and at
     least three hours apart, counting across midnight (23:00 and 01:00 are two hours apart). The limit is the note's
     Question 3; this plan builds the recommendation. Anything else is refused by name, and nothing is written.
   - **The line it finds:** the `times:` line of the runner entry named `local`, in the file's raw bytes. The wizard
     writes it as `    times: ['12:00', '18:00']` (`app/src/scaffold.rs:663-668`). If there is no `local` entry, or
     its times are not on one bracketed line (a hand-edited file), it refuses: "The update times in this vault's
     settings file were edited by hand. Change them there." Nothing is written.
   - **The new line:** the same indentation, the times sorted, each single-quoted, joined by comma and space, as the
     wizard writes them (`scaffold.rs:657-662`), with the old line's own ending (`\r\n` or `\n`). Every other byte of
     the file is kept.
   - **A check before writing:** the new text is parsed with the reader the scheduler uses (`load_runners_config`,
     `runs.rs:297-342`). If the `local` runner's times are not exactly the new list, or any other runner or key differs
     from before, it refuses and writes nothing.
   - **Why raw bytes:** `pystr::read_text` turns every line ending to `\n`, and `write_text` writes every line with the
     system's ending (`engine/src/pystr.rs:84-97`), which would change lines the student never touched.
2. **The marker, then the file, each written beside and renamed over.**
   - First `state/schedule-changed.json`: `{"local": {"at": "<ts>", "was": ["12:00", "18:00"]}}`. `at` is from
     `journal::now_ts` (`engine/src/journal.rs:61`); `was` is the times on the list without a break since before any
     save in the last 24 hours, read as `load_runners_config` reads them (re-review N2; branch review I1, so a time
     an earlier save that day added never reads as kept). The object goes through `ledger::dumps_value`
     (`engine/src/ledger.rs:379`) plus a newline, as `grades.rs:575-588` writes `state/grades.json`. An existing marker
     keeps its other runners' keys.
   - Then `config/runners.yaml`, the same way (`commitments.rs:2230-2238` is the pattern).
   - Why beside-and-rename: the scheduler re-reads the file every tick (`app/src/scheduler.rs:1172`). A half-written
     file reads as "no runners" or as Script mode (`runs.rs:297-309`, `:353-366`; `scaffold.rs:480-483` says why that
     is silent), which would switch updates off with nothing said.
   - Why the marker first: if the second write fails, a marker with the old times hides at most a day of "missing"
     rows; the other order would leave a day of false amber rows.
   - No journal record: the file is not a note, and the journal records notes (the note's §0, fact 2). The precedent
     for a line edit to `config/` with no record is `scaffold::restore_capability_url` (`scaffold.rs:629-651`).
3. **`expected_status` reads the marker** (`runs.rs:437-502`). For each runner with an entry, a due time before the
   entry's `at` is dropped only when its `HH:MM` was not in the entry's `was`, compared by hour and minute as
   `due_times` reads them (`runs.rs:391-405`). A time the student kept is judged as today, so its real miss still reads
   "missing" (re-review N2). A marker that is missing, unreadable or not an object, an entry with no readable `at` or
   no `was` list, or a key for a runner not in `runners.yaml`, changes nothing. With no marker, the rows are exactly
   today's.
4. **Two commands** (the note's T12): `update_times` returns the `local` runner's times as the file holds them, even
   ones this plan's rules would refuse; `set_update_times(times)` calls the setter while holding the console's lock, as
   `mutate` does (`app/src/commands.rs:185-200`), and returns the times as saved or the refusal. Both go in the console
   list (`app/src/main.rs:270`).
5. **The row** (the note's T13): Settings shows the times the file holds. Saving sends the whole new list. A refusal
   is shown under the row in words; a save says "Saved. Knowlu updates at 08:00 and 18:00."

## Files

| File | On the contract list? | What happens to it |
|---|---|---|
| `engine/src/runs.rs` | no | edited: the setter, the marker's reader in `expected_status` |
| `app/src/commands.rs`, `app/src/main.rs`, `app/tests/commands.rs`, `app/tests/handler_lists.rs`, `app/tests/ui_shell.rs` | no | edited in the note's T12 |
| `app/static/js/pages/settings.js`, `app/tests/ui_settings.rs` | no | edited in the note's T13 |
| `engine/src/ledger.rs`, `engine/src/journal.rs` | yes | **unchanged**: `dumps_value` and `now_ts` are called, not edited |
| `engine/src/pystr.rs` | yes | **unchanged**, and deliberately not used for this write |
| `engine/src/sync.rs` | yes | **unchanged**: neither file syncs (`config/` and `state/` are not note folders, `ids.rs:23-24`) |
| `app/src/scheduler.rs`, `engine/src/schedule.rs` | no | **unchanged**: they already re-read the file every tick |
| `engine/tests/fixtures/**`, and the run-records oracle | yes | **unchanged**, and must pass |

## The tests, written first and seen to fail

1. **The line edit** (`runs.rs`), on a file as the wizard writes it, with CRLF and with LF: after saving 08:00 and 18:00,
   the bytes equal the original with only the times line changed, and that line ends as it did.
2. **Refusals write nothing**, neither file: an empty list; four times; `8:00`, `24:00`, `12:60` and `noon`; a repeat;
   12:00 and 14:00 (two hours apart); 23:00 and 01:00 (two hours apart across midnight); no `local` entry; times split
   over several lines. Each refusal's words are checked.
3. **The parse check:** a file where the edit would change another entry is refused.
4. **The marker:** after a save at 10:00 that moves 18:00 to 08:00, `expected_status` shows no "missing" row for today's
   08:00, and a due time after the marker is judged as today. After a save at 10:00 that changes 12:00 to 09:00 and
   keeps 18:00, with no run at yesterday's 18:00, that 18:00 still reads "missing" (re-review N2); the marker's bytes
   are `dumps_value`'s, with `was` holding the old list. With no marker, `expected_status_seen_late_missing_crashed`,
   `a_run_still_inside_its_grace_window_is_late_not_crashed` and `malformed_runners_yaml_degrades_to_empty`
   (`runs.rs:810-875`) pass unchanged. A broken marker changes nothing.
5. **The scheduler reads it:** `local_runner` (`scheduler.rs:558-560`) returns the saved times right after a save.
6. **The commands and the row:** in the note's T12 and T13 rows.

## Who builds and who reviews

- **Steps 1 to 3:** `implementer` (Opus 5.5, medium). The file is off the contract list, so `contract-engineer` is not
  needed; a silent error here could switch a vault's updates off, which is why the review is `contract-reviewer`.
- **Steps 4 and 5:** `implementer` (Opus 5.5, medium) in T12, `console-ui` (Opus 5.5, high) in T13.
- **Review:** `contract-reviewer` (Opus 5.5, xhigh) reads steps 1 to 4; `reviewer` (Opus 5.5, high) reads the page.
- **The live run:** the main session (the note's §6, step 4).

## Fidelity ledger

| Source | What it says | This plan |
|---|---|---|
| Roadmap `:1229`; stop rule 8.2.2 (`:2312-2313`) | Contract if it changes vault bytes a vault already holds | This plan |
| Review r1, I2 | The line edit, the marker's bytes, the test first, `contract-reviewer`, stop conditions | Changes 1 to 3; tests 1 to 4; the reviewers above; the stop conditions |
| Review r1, I3; the cloud design `:162` | A limit with its reason; mail runs twice a day, aligned to the slots | Change 1's rules; test 2; the note's Question 3 |
| Fact-check X7 | Write beside and rename; handle line endings itself | Changes 1 and 2; test 1 |
| Fact-check X10; `scaffold.rs:484-489` | The wizard refuses only control characters | Change 4 shows what the file holds; the rules apply to a saved list |
| Inventory F-23 row; settings mockup `:98` | The mockup shows three times; the wizard sets two | Up to three |
| `schedule.rs:40-56` | A late slot is still owed | A passed new time runs at once (the note's Question 2) |
| Re-review N2; `runs.rs:374-418` | Due times come from the current list, so a marker of the save time alone hides a kept time's real miss | The marker carries `was` (change 2); change 3's rule; test 4 |

## Stop conditions

- **A byte outside the times line changes**, CRLF included: stop.
- **The scheduler reads anything but the saved times** after a save: stop.
- **An existing `runs.rs` test, or the run-records oracle, needs a change:** stop and re-plan.
- **The write needs a contract-list file edited** (for example, a new helper in `pystr.rs`): stop and re-plan.
- **The file cannot be replaced atomically on some system the engine builds for:** stop and report.

## Re-review: what was done

- **N2** applied as worded: the marker carries `was`, the list the file held before the save (change 2), and
  `expected_status` drops a due time before `at` only when its time was not in `was` (change 3). Test 4 checks that a
  kept time's real miss still reads "missing". The ledger has a row for it.
- **Roles:** `implementer` is Opus 5.5 at medium (the 2026-12-01 map); the other roles were already on it.
- Nothing else changed. The note's D6 says the same about the marker, and the note's Questions 2 and 3 are below.

## Questions that are Quinn's

These are the note's Questions 2 and 3, with its numbers.

- **2. Should a new time that has already passed today run at once?** **Recommendation:** yes. *Why:* `schedule.rs:40-56`
  already runs a slot it still owes, so it needs no code, and the student gets a fresh plan straight away.
- **3. How many update times, and how far apart?** **Recommendation:** one to three, at least three hours apart counting
  across midnight, as change 1 builds. *Why:* every slot is a cloud judgment and a sign-in to each school site, so more
  would add cost and the risk of a locked school account for little gain.
