PASS

# Review, round 1: feat/v043-records-settings (T10, T9, T5, T6, T7, T12, T13)

Two reviewers, 2026-12-02: `reviewer` (Opus 5.5, high), verdict PASS_WITH_FIXES, and `contract-reviewer` (Opus 5.5, xhigh), verdict PASS_WITH_FIXES. Every finding was answered in the fix commits; the re-check is `docs/reports/2026-12-02-v043-records-settings-recheck.md`.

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

---

## `reviewer`

PASS

## Review: feat/v043-records-settings (T10, T9, T5, T6, T7, T12, T13)

Base: `origin/main...HEAD` in ``. I read each of the 7 commits and did not build anything.

### Gates checked

- **Contract list:** no file on it is edited. The engine changes are in `ingest.rs`, `runs.rs` and `backup.rs`, none of which is on the list. The run-records oracle and the `expected_status` tests are unchanged.
- **Fixtures and references:** nothing under `engine/tests/fixtures/**` changes, and no frozen reference or `surface-today-*.json` file is regenerated. `backup.rs`'s tests copy `vault-full` to a temp folder before writing.
- **Line endings:** every changed file is `i/lf w/lf`, no added line ends in CR, and `git diff --check` is clean.
- **Single-user assumptions:** none. Test data is made up (`desk`, `BOX-1`, `example.invalid`, `Quiz`), and no label names a school (the LMS row reads "School feed").
- **Handler list:** the four new commands are in the console `generate_handler!` list only. There is one `handler_lists.rs` test per command, and the count is 77.

### Task by task

- **T10 (2f7566eb).** It adds the `.gitattributes` binary lines and the toolchain trap. The trap's claims match `app/build.rs:15-31` (the zero-byte placeholder is staged there). It changes no bytes, as D10 says.
- **T9 (ccf26144).** It adds `is_pin_form` and `uid_claims` and makes the one call-site swap at `match_course_fields`, without the `course_exclude` change, as D11 says.
  - The builder reports 4 of the 8 tests failing on the old `contains`. The other 4 guard matches that already work.
- **T5 (c6a3fca3).** `ingest` opens its run only after the fetch returns, so:
  - the no-feed 404, a config that cannot be read, and a vault with no address and no account write nothing;
  - a failed fetch, or a cloud failure with no local address, is a WARN `lms` step whose message is the printed line;
  - a parsed feed is ok, with the summary line as its summary.

  Exit codes, printed lines, the journal's `run_id` and `runner-log.md` are unchanged. `source_reads_at` follows D4's table:
  - zyBooks/VHL count as read when the step is ok and either the run is ok or items is above 0;
  - a calendar counts as read when rank's (`local`) `calendar` step has no `{name}: fetch failed` or `{name}: no ics_url` line. Step messages are not truncated, and rank always fetches;
  - the LMS feed counts as read when its `lms` step is ok;
  - reads are bounded to 14 days, and it writes nothing.

  There is a test for each row, including a coursework run that failed as a whole and a skipped event.
- **T6 (5686a9da).** This is the plan's steps 1 to 3, as written:
  - the strict rules, with refusals by name;
  - an edit to the raw bytes of one line that keeps that line's ending;
  - a parse check through `load_runners_config` plus a whole-document comparison;
  - the marker written first through `dumps_value`, keeping other runners' keys;
  - write beside and rename over;
  - `expected_status` drops a due time before `at` only when that time was not in `was`.

  A broken or missing marker gives today's rows, and a kept time's real miss still reads "missing" (N2). Every test the plan lists is there.
- **T7 (ec35d9ab).** The export holds the note folders and `profile/`, and no `config/` or `state/` file. Local commitment cards are left out by `LOCAL_CARD_KINDS`, named and not copied, in the same way as `sync.rs:521`. Neither capability address appears anywhere in the zip's bytes. A taken name gets ` (2)` or ` (3)`, and nothing is overwritten. See M2.
- **T12 (7f3f2b30).** The commands compute nothing: they call the engine under `vault_io` and then `cs.lock`, in `mutate`'s order. `update_times` reads through `scheduler::local_runner`. Export refuses a destination that is not an absolute path. See M1 (closed_tasks) and M3.
- **T13 (9414b1ca).** Each mailbox row gains "Last message …", and Blackboard keeps its time. There is one plain row per `source_reads` entry, keyed by step name, with no control and nothing shown as coming. It is read at mount and never on the poll. The Plan updates row reads the times and sends the whole list, and the engine's refusal is shown under the row. Export goes through `pick_folder` and then `export_vault`, and says "Exported to <path>". Every time and date goes through `KnowluFmt` (`read`, `parse`, `clock`, `date`, `day`), and the logos exist. See M3 and M4.

### Findings

**M1, minor. `app/src/main.rs:270`, `app/tests/ui_shell.rs:300`: T12's `closed_tasks` is not on this branch.**
- **Problem:** the note's T12 has five commands and a count of 78. This branch has four commands and a count of 77, because T11's `surface::closed_tasks` lives on feat/v043-read-model. The commit message says so.
- **Failure:** when the two branches merge, the count test breaks, or the count is moved to 78 without the per-command `handler_lists.rs` test and the `commands.rs` envelope test that §5 asks for.
- **Fix:** the merge train (T18) records that whichever of the two branches merges second does three things:
  1. adds `commands::closed_tasks` to the console list;
  2. adds `the_console_list_names_closed_tasks_and_the_wizard_list_does_not` using `console_only`;
  3. moves `ui_shell.rs:300` to 78.

  T17 then recounts `docs/reference/app.md`. Nothing changes on this branch.

**M2, minor. `engine/src/backup.rs:158-168`, `app/src/commands.rs:323`: Export accepts a folder inside the vault.**
- **Problem:** the temp zip is created in `dest` before the note folders are walked.
- **Failure:** a student who picks their vault's `tasks` folder gets an export that holds a truncated copy of itself. The finished zip stays in `tasks/`, and every later export carries all earlier exports, so it keeps growing. The backup mirror copies them as well.
- **Fix:**
  - In `export`, after `create_dir_all`, canonicalize `vault` and `dest`.
  - If `dest` is the vault or under it, return `Err("Choose a folder outside your Knowlu folder.")` and write nothing.
  - Add a test that exports into `v/tasks` and into `v` and checks that the vault's bytes are unchanged.

**M3, minor. `app/src/commands.rs:326`; `engine/src/runs.rs:407-417`: refusal copy.**
- **Problem:** Export's refusal reads "choose a folder to export to", lowercase with no full stop, and is shown as written. The update-time refusals are in 24-hour form ("12:00 and 14:00 are less than three hours apart.", "12:00 is there twice."), while the same row says "Knowlu updates at 12 PM and 6 PM."
- **Fix:**
  - Change the Export refusal to "Choose a folder to export to.".
  - In `runs.rs`, add `fn said(t)`: the hour % 12 or 12, then `:MM` only when the minutes are not 00, then ` AM` or ` PM`. Use it in the `too_close` and repeat messages, so they read "12 PM and 2 PM are less than three hours apart." and "12 PM is there twice.".
  - Update the four expected strings in `a_list_the_rules_refuse_writes_nothing_and_says_why`. The app test matches only on "less than three hours apart" and still passes.

**M4, minor. `app/static/js/pages/settings.js:470-500`: a time the time input cannot show is dropped on Save without a word.**
- **Problem:** plan step 5 says Save sends the whole list, but a held time such as "8:00" shows as an empty field and is left out of what Save sends.
- **Failure:** the file holds `['8:00', '18:00']` (the wizard checks only for control characters). The first field shows empty while the sentence says "8:00 and 6 PM". The student adds 12:00 and saves, and `['18:00', '12:00']` is saved, so 8:00 is gone without being named.
- **Fix:**
  - Give each field `data-held="<the file's text>"`.
  - In `saveTimes`, send `el.value || el.getAttribute("data-held")` for each field, so the engine refuses "8:00" by name.
  - Pin it in `t13_the_update_times_row_reads_saves_and_says_a_refusal`.

### Not findings, for the record

- `docs/reference/engine-commands.md` still says `ingest` writes no run record. Correcting that is T17's job.
- `source_reads` and `update_times` are synchronous commands, as `state`, `note` and `dropped_events` already are.
- A `cloud:google` calendar feed gets a "Google Calendar" read-time row next to the existing Google connect row. That follows D4's explicit "`cloud:` markers included".

---

## `contract-reviewer`

PASS

**Verdict: PASS_WITH_FIXES.** One Important finding and three Minor ones; each closes with a small, specified change. Nothing is Critical.

**Scope:** worktree ``, branch `feat/v043-records-settings`, diff `origin/main...HEAD`. The merge base is `27c9882c`, origin/main is `bad3939d`, and `git merge-tree` is clean. The commits were read one by one:
- T10 `2f7566eb`
- T9 `ccf26144`
- T5 `c6a3fca3`
- T6 `5686a9da`
- T7 `ec35d9ab`
- T12 `7f3f2b30`
- T13 `9414b1ca`

**Sources:** `docs/specs/2026-12-01-v043-shown-design.md` (§1, §2, §5 and §7) and `docs/plans/2026-12-01-v043-f23-update-times-plan.md`. On origin/main, Quinn's answers of 2026-12-02 were added to the note. They change no decision; they only add the merge-as-it-passes ruling.

### Cross-cutting checks
- **Line endings:** 0 added lines carry a CR, and `git ls-files --eol` shows all 13 changed files as `i/lf w/lf`.
- **No contract-list file is edited.** `runs.rs`, `ingest.rs` and `backup.rs` are off the list. `ledger.rs`, `journal.rs`, `pystr.rs` and `sync.rs` are called, never edited.
- **Nothing under `engine/tests/`** (fixtures included), no frozen reference regenerated, and no `#[ignore]` touched.
- **No edit to `engine/src/surface.rs`**, so the three surface-today references cannot move.
- **Deleted lines:** every one is a replaced line. The `ui_settings.rs` `set-slots` absence assertion keeps its assertion; only its message changed.
- **Run records:** no existing record changes. `ingest`'s new records use `start_run`, `add_step` and `end_run` unchanged, with the same keys as coursework's, so the run-records oracle is untouched.
- **All crate-written JSON goes through `ledger::dumps_value`.** The marker is `dumps_value` plus `\n`, exactly as `grades.rs:575-588` writes `state/grades.json`, and run records go through the ledger.
- **No note write bypasses `write`.** `config/runners.yaml` and `state/schedule-changed.json` are not notes, as the plan says. The export writes outside the vault.
- **No single-user assumption.** Device names (`BOX-1`, `desk`), addresses (`*.example.test`, `*.example.invalid`) and course ids in tests are made up. "Personal calendar" and "Google Calendar" are the wizard's own feed names (`scaffold.rs:540-548`), and no label names a school.
- **Credentials:** none are touched. The export leaves out `config/`, which holds the credential targets and the capability addresses.

### Task by task

**T10 (D10).** `.gitattributes` gains `*.woff2`, `*.ttf` and `*.png` as `binary` after main's `*.ico` and `*.rgba`, and `toolchain.md` gains the `os error 193` trap. The trap's text matches `app/build.rs:15-31, 65-78`. No byte changes. OK.

**T9 (D11).** `is_pin_form`, `uid_claims` and the `uid_claims` call are identical to `d04dfcf3`'s hunks; the `course_exclude` code and `ingest_exclude.rs` are left out. The `bounded_pin` tests: four were seen failing first, and four are guards. OK.

**T5 (D4, ingest record and reader).**
- The ingest record:
  - **Every return after `start_ingest_run` writes the step and the end:** a fetch failure writes a WARN step and end and returns exit 1; a parsed feed writes an ok step and end.
  - **The cloud dead end** (no local address) goes through `cloud_failure_recorded`: the 404 "no LMS feed" answer writes nothing, and any other failure writes a WARN run.
  - **An unreadable config, a bad time zone and an empty address** return before the run starts.
  - **Printed lines and exit codes are byte-identical,** and the journal keeps the caller's `run_id`.
  - **No capability address can reach the record:** `calfeed::fetch_ics` passes its errors through `scrub_fetch_error`, and a `CloudError`'s text names the service, not the feed.
- The reader:
  - `source_reads_at` follows D4's table. It reads 14 days through `Runs::read` (day files are filtered by their first 10 characters, then each record by its full `ts`).
  - The coursework rule is "ok step and (run ok or items > 0)". Cloud failures (`coursework: the service is unavailable`) name no source, so such a run ends WARN with both steps ok and 0 items, which is not a read. The entitlement gate sits before dispatch (`main.rs:447`), so a gated run writes no record.
  - The calendar rule matches only `{name}: fetch failed` and `{name}: no ics_url`.
  - `load_coursework_config` and `calendar_entries` are pure reads. The `source_reads_never_writes` test holds.

**T6 (F-23 plan, steps 1 to 3).**
- **The setter:**
  - It checks the times first, then edits the raw bytes.
  - `local_times_line` finds only a one-line bracketed `times:` in the `runners:` block; anything else is refused as edited by hand.
  - The new line keeps the old line's prefix and its own ending.
  - The parse check compares `load_runners_config` before and after, plus a whole-YAML compare via `with_local_times`, which covers `scheduler` and `device`, so the scheduler's mode and device cannot change.
  - The marker is written first, then the settings file is written beside and renamed over, and the temp file is removed on every refusal.
  - A missing `local` entry, a second `local` entry, a nested `times:`, a byte-order mark or a top-level sequence at indent 0 is refused safely.
- **`expected_status`:** with no marker it takes the old `due_times` path exactly. With a marker it computes per time, then sorts, which is equivalent.
- **The scheduler:** `local_runner` re-reads every tick (`scheduler.rs:1172`), so a save takes effect within a minute.
- **The tests:** every one of the plan's tests 1 to 5 is present, with the CRLF and LF variants, a mixed file, the refusal words, the "nothing written, no temp file" checks, the marker bytes, N2's kept-time miss and a broken marker.
- **But see I1.**

**T7 (D7).**
- It zips `ids::NOTE_FOLDERS` plus `profile/` (preferences and interests) and leaves out `config/` and `state/`.
- Local cards are found by the same prefilter-then-frontmatter test as `sync::local_card_note`, with the list named, not copied, and `archive/` included.
- A taken name gets ` (2)`, then ` (3)`, and the zip is written as a temp file and renamed into place.
- The test checks that neither address appears anywhere in the zip's bytes.
- See M2.

**T12.**
- `source_reads` and `update_times` hold `cs.lock`. `set_update_times` holds `vault_io`, then `cs.lock` (`mutate`'s order). `export_vault` holds `vault_io`, as `backup_now` does, and refuses a destination that is not absolute.
- All four are in the console list only, with one `handler_lists` test each, and the count moves 73 → 77.
- `pick_folder`'s `{title}` argument matches its signature.
- See M3 (`closed_tasks`).

**T13.**
- **Mailbox rows:** each gains "Last message …" from `last_received_at`, parsed by fmt.js. Postgres's `+00:00` form matches `INSTANT`.
- **Source rows:** one plain row per `source_reads` entry, keyed by `data-src=id`, with no control. They are read on mount and never on the poll, and the logos `zybooks`, `vhl` and `gcal` exist.
- **Update times:**
  - `timeText` builds `"2000-01-01T"+t`, which matches `STAMP`, so it is read as local wall time with no zone shift.
  - Save sends the whole list, and the engine's refusal is said in the row.
- **Export:** the picker comes first, then `export_vault`, and the row then says "Exported to <path>".
- See M1.

### Findings

#### I1 (Important): a second save on the same day brings back the false "missing" row
**Where:** `engine/src/runs.rs:567`, `:581` and `:596`.

**Problem:**
- **Mechanism:** `was` is always the list in place just before this save, and `write_marker` replaces the `local` entry. After a second save within 24 hours, a time the first save added reads as kept, so its due times from before the first save, when it was not on the list, are judged.
- **What the student sees:** the amber missing row in Settings, Status, a line in the tray diagnostics and `warn_count`, for up to a day. Removing that row is the marker's purpose (D6).
- **Source:** the plan's change 2 has the same gap.

**Scenario:**
1. The wizard's `['12:00', '18:00']`, in UTC.
2. On 2026-08-29 at 10:00, the student saves 08:00 and 18:00. The marker becomes `{at 10:00, was [12:00, 18:00]}`, and the scheduler runs the owed 08:00 slot at about 10:00, outside the window 07:55 to 08:20.
3. At 10:05, they save 08:00 and 21:00. The marker becomes `{at 10:05, was [08:00, 18:00]}`.
4. `expected_status` at 10:30 returns `[("2026-08-29T08:00:00Z", "missing")]`, and the row stays until about 08:00 on the 30th.

**Fix:** keep as kept only the times also in an earlier save's `was` when that save is less than 24 hours old.
```rust
let at = now.unwrap_or_else(Timestamp::now);
let was = kept_since_last_save(vault, &was, at);
if let Err(e) = write_marker(vault, &now_ts(Some(at)), &was) { /* unchanged */ }

fn kept_since_last_save(vault: &Path, before: &[String], now: Timestamp) -> Vec<String> {
    match schedule_changes(vault).remove("local") {
        Some(prev) if now.duration_since(prev.at) < SignedDuration::from_hours(24) => before
            .iter().filter(|t| runner_clock(t).is_some_and(|c| prev.was.contains(&c))).cloned().collect(),
        _ => before.to_vec(),
    }
}
```
- **Tests, written first:**
  - The two saves above give no rows at 10:30. This fails today.
  - A time kept through both saves still reads yesterday's real miss as "missing".
- **Unchanged:** single-save marker bytes, so the marker-bytes test passes as it is.
- **Docs:** amend the plan's change 2, and the matching sentence in D6.

#### M1 (Minor): Settings can blank a time the file holds, and Save then drops it
**Where:** `app/static/js/pages/settings.js:468` and `:490`.

**Problem:** the wizard's slot fields are `type="text"` (`wizard.js:97`), so a vault can hold `7:30`. `<input type="time">` sanitises that to "", so the field is blank, and `saveTimes` filters out blank fields.

**Scenario:** the file holds `['7:30', '18:00']`. The student changes 6 PM to 7 PM and presses Save. `set_update_times(["19:00"])` succeeds, and the 7:30 update is gone.

**Fix:**
- Pad a one-digit hour.
- A value still not `HH:MM` goes in a `type="text"` field with `data-time`, so the engine refuses it by name.
- Add a pin in `t13_the_update_times_row_reads_saves_and_says_a_refusal`.

#### M2 (Minor): Export into a folder inside the vault
**Where:** `engine/src/backup.rs:158-163`; `app/src/commands.rs:323`.

**Problem:** with the destination at `<vault>/tasks`, the temp zip is created before the walk and walked into itself. The zip is then left in a note folder, and every later export carries the earlier ones.

**Fix:** before the temp file is created, `if dest.canonicalize()?.starts_with(vault.canonicalize()?)`, refuse with "Choose a folder outside your Knowlu folder." Add a test that exporting into `tasks/` is an error and changes nothing.

#### M3 (Minor): T12 has four of its five commands
**Where:** `app/tests/ui_shell.rs:300`, `app/src/main.rs:270`, `docs/reference/app.md:7-10`.

**Problem:** `closed_tasks` needs T11's `surface::closed_tasks`, which is on `feat/v043-read-model`. So the count is 77, not the note's 78, and `app.md` still says 73.

**Fix:**
- The PR body names the gap.
- `closed_tasks` (its inner function, its command, the console-list entry, a `handler_lists` test and the count moved to 78) lands with or after T11 and before T14.
- T17 recounts `app.md`.

### Not verified
- **The test run for this commit.** The builders' results for T7, T12 and T13 were cut off in the dispatch. The last full `cargo test --workspace` reported is T6's (3495 passed, 0 failed, 3 ignored; only the `.rsrc` warning) at `5686a9da`. HEAD `9414b1ca` needs a full workspace run, with its warnings line, before the push.
- **The live proof** (note §6) has not been run.

### Two notes, not findings
- A school feed link that answers with a web page instead of a calendar parses to 0 events. That is an ok `lms` step, shown as "Read …". This is D4 as written (a parsed feed is ok) and `ingest`'s existing exit 0; it belongs to v0.4.5's route health.
- Five commits (`2f7566eb`, `ccf26144`, `c6a3fca3`, `5686a9da`, `ec35d9ab`) carry a `Co-Authored-By: Claude Fable 5.2` trailer, while note §2 assigns those tasks to `implementer` (Opus) and `mechanical` (Sonnet). This is a process note only.
