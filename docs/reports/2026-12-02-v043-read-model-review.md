PASS

# Review, round 1: feat/v043-read-model (T1, T3, T8, T11, T2, T4)

Two reviewers, 2026-12-02: `reviewer` (Opus 5.5, high), verdict PASS_WITH_FIXES, and `contract-reviewer` (Opus 5.5, xhigh), verdict PASS_WITH_FIXES. Every finding was answered in the fix commits; the re-check is `docs/reports/2026-12-02-v043-read-model-recheck.md`.

Both reviewers read the branch before its commit messages were corrected, so the hashes in their text are the old ones. The builders' dispatch had passed the main session's co-author line, and six commits built by Opus or Sonnet agents ended with a Fable line. Neither branch was on origin, so the main session rewrote the messages only (the tree at the head is identical, checked with `git diff`) on 2026-12-02. Old hash, new hash:

| Before | Now | Commit |
|---|---|---|
| `b35d2d45` | `028758f2` | T1 (F-08): calendar_events, later days' calendar events on th |
| `a74308c0` | `1dccc0af` | T3 (F-12, F-13): reach and category averages on each course's |
| `2c933f80` | `647e7cb9` | T8 (T-21): a class keeps the colour it first had |
| `0093e631` | `373a5078` | T11 (F-20): closed_tasks reaches back a term; State keeps its |
| `8f505e99` | `ea606010` | T2 (F-08): the Calendar draws later days' calendar events |
| `30414186` | `99345bc0` | T4 (F-12, F-13): category averages and "Needed on the rest" o |
| `221ae8ec` | `f973691b` | Review fixes: reach tests unrounded needs; uncounted categori |
| `465c4583` | `50588765` | Review fixes: tests use HUMAN_ACTOR; the never-writes guard c |
| `f0827417` | `da69b20a` | Review fix: the Calendar DOM check stages later days' calenda |
| `63154440` | `6b93200d` | Review fix: later days' calendar events are pinned by behavio |
| `ac2f55c9` | `f825f16d` | docs: T14 waits on T12 as well as T11 |

---

## `reviewer`

PASS

## Review: feat/v043-read-model (T1, T3, T8, T11, T2, T4; T14 named but absent)

Worktree ``, diff `origin/main...HEAD` (merge base `27c9882c`). Commits read one at a time: b35d2d45 (T1), a74308c0 (T3), 2c933f80 (T8), 0093e631 (T11), 8f505e99 (T2), 30414186 (T4). Source: `docs/specs/2026-12-01-v043-shown-design.md` §1, §2, §5 and §7. Since the base, origin/main has changed only docs; the note's 2026-12-02 edits change no decision these tasks build. Per the dispatch, I ran no build or tests. The gate claims below are the builders' reports.

**Verdict: PASS_WITH_FIXES.** There are two important findings and two minor ones. Each closes with a small change that is spelled out below.

### Gates
- **LF endings:** the diff has no CR byte. All eight files are `i/lf w/lf`.
- **Contract list:** no file on it is edited. `surface.rs`, `grades.rs` and `cli.rs` are not on it. T8 calls `ledger::dumps_value` and changes nothing in it.
- **Fixtures and references:** nothing under `engine/tests/fixtures/` changed. No frozen or surface reference was regenerated. The builders report that `surface_oracle` passes unchanged. `calendar_events`, `reach` and `categories` are all skipped when empty or None, and no fixture vault has a `courses/` or `grades/` note.
- **Single-user assumptions:** none. The test data is made up (`abc-101`, "Saturday brunch"), and the one zone in a test is a generic `America/Chicago`.
- **Determinism:** `calendar_events` follows snapshot order. `course_order` takes the first `create` in the journal's `(ts, device, seq)` order. `ledger::read` sorts by that key, so two desktops get the same answer, and `two_desktops_compute_one_order` tests it. `reach` depends only on the `now` it is passed.
- **"Never writes":** `surface`, `closed_tasks` and `build_state` only read. `write_course_order` is called only from `rank` (`cli.rs:808-813`), writes beside the file and renames over it as `grades.rs` does, and goes through `ledger::dumps_value`.
- **Warnings and tests:** the builders report a workspace run with 0 warnings and 3 ignored tests (the three by design). Not re-run here.

### Task by task
- **T1 (D1):** `calendar_events(l, today)` repeats `the_day`'s rule for each later day. It uses the unclamped span, keeps only commitments that reach into the window, and keeps NEW-1. It is filled only when `horizon.is_some()`, and the today view has no key. The tests cover all three behaviours in the §5 row. The measured payload is about 22.8 KB for a 175-row busy calendar. That is more than the note's "a few kilobytes", but it only crosses local IPC, and the page skips a repaint while `revision` is unchanged. Nothing to fix.
- **T3 (D2, D3):** E/P/R and the need formula match D2. Missed `NotSubmitted` work counts as 0 earned and is never counted as left. A due that does not parse counts as not yet due. `Exempt` and `Removed` never count. There are at most four letters with a need above 0 and at most 100, plus `secured`. Both worked examples in §5 are tested exactly. `course_grades(vault, civil)` is the only call site. See M1.
- **T8 (D8):** the order is (first-create date, slug), with undated slugs after the dated ones. An active class whose slot is taken moves to the next free slot. An ended class keeps its own slot. With no file, or one that does not parse, the order is slug order. The file is written only when `courses/` holds a note. Every §5 case is tested, both N1 exception cases included, along with Make current restoring the colours and two desktops computing one order. `the_seventeenth_course_wraps_to_c1` is unchanged.
- **T11 (D5):** `closed_within(.., days, ..)` is the old function with a day count. `State` still uses 7 days. `closed_tasks` reads 120 days, converts `now` to UTC as `build_state` does, and keeps Undo for completion-agent closes. The test checks the 119-day and 121-day edges, Undo, and that both functions give the same row shape. The seven existing tests changed only their call.
- **T2 (D1, the page):** later days draw `calendar_events` through `KnowluCalData.later()`, using the same `covered()` rule as today. All-day rows go into that day's Due lane, and today's column is untouched. The drawing logic is right. See I2.
- **T4 (D2, D3, the page):** Categories and "Needed on the rest" are drawn before Breakdown. Both go through `KnowluFmt.grade`, which adds no letter for these objects. Both are hidden behind Show when grades are hidden. `GRADE_SIG` covers the whole entry, so a change in reach or categories triggers a repaint. The copy is plain and matches D2: "On the 4 items not graded yet · 2 missed items count as 0", "Secured", "Not graded". There is no "Add syllabus". The CSS classes it uses already exist in `classes.css`.
- **T14:** not built. See I1.

### Findings

**I1 (important): T14 is not on the branch and cannot be built here.**
- **Where:** no commit touches `app/static/js/pages/tasks.js`. The note's §3 :385 lists only "T14 after T11".
- **Problem:** "Show earlier" has to call T12's `closed_tasks` Tauri command, and that command is not on this branch.
- **Failure scenario:** the branch merges as if F-20 were done. Tasks, Done still shows 7 days, `closed_tasks` ships with nothing calling it, and §6 step 5 fails.
- **Fix:** take T14 out of this branch's description and PR. Change §3 :385 to "T14 after T11 and T12". Build T14 after T12.

**I2 (important): T2's test is a source-text pin, not the staged-fixture check §5 asks for.**
- **Where:** `app/tests/ui_calendar.rs:88-110`, and `calendar_data.js:104`.
- **Problem:** the test asserts only that `covered(` appears in the source. It still passes if the `!` is dropped.
- **Failure scenario:** with the `!` dropped, every later day draws only the calendar copies of the student's own commitments, and CI stays green.
- **Fix, part (a):** in the Rust test, pin `!covered({ label: r.title, start: r.start, end: r.end }, on)`.
- **Fix, part (b):** extend `scripts/ui-fixture/checks/t11.py --make` to add `calendar_events` rows to `t11-calendar-all.json`: one timed row that matches nothing, one inside a `your_week` occurrence with the same title, and one all-day row. Then make the check assert:
  - the first row draws as a neutral unconfirmed block on its day;
  - the second row does not draw;
  - the all-day title is in that day's Due lane;
  - today's blocks are unchanged.

**M1 (minor): a category whose items all have `counts: false` reads "Not graded".**
- **Where:** `engine/src/grades.rs:421-424`.
- **Failure scenario:** a practice category the gradebook leaves out of the calculation, with three scored quizzes, says "Not graded" while Breakdown lists the three scores.
- **Fix:** add `n.counts` to the item filter before creating the category entry. Extend the test with an uncounted-only "Practice" category and assert it is absent.

**M2 (minor): four commits name Fable as co-author.**
- **Where:** the trailers of b35d2d45, a74308c0, 0093e631 and 30414186.
- **Problem:** the trailers say `Co-Authored-By: Claude Fable 5.2`, but the builders were Opus. Note §2 says nothing delegated runs on Fable.
- **Failure scenario:** the model-and-effort record counts these four tasks as Fable work.
- **Fix:** before the push, reword the trailers to `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. The branch is unpushed, so a rebase that only rewords is enough. If Quinn prefers to keep the history, note the mismatch in the PR body.

### What else I checked and found clean
- Callers of `course_grades`: only `surface.rs:2707`.
- The active test in T8 matches `commitments::active_courses`: status trimmed, empty or `active`.
- `past_due` parses the exact format `ingest::format_due` writes.
- `rank` writes the order file after `journal.invalidate()`, so this run's own records are included. A failed write is ignored, which suits a cache.
- Page copy names no school.

---

## `contract-reviewer`

PASS

## Review: feat/v043-read-model (v0.4.3 T1, T3, T8, T11, T2, T4)

**Verdict:** PASS with fixes. Six minor findings, nothing important. Every finding closes with a small change that is spelled out below.

I reviewed `git diff origin/main...HEAD` (merge base `27c9882c`) commit by commit against `docs/specs/2026-12-01-v043-shown-design.md` §§1, 2, 5 and 7. origin/main has moved to `bad3939d`, but only in docs (the v0.4.3 note gained Quinn's answers, all as recommended; Question 1, "up to four", is what T3 and T4 build). `git merge-tree` against origin/main is clean.

**T14 is not on this branch.** No commit touches `pages/tasks.js`, and T12's `closed_tasks` command does not exist yet (M5).

### The global checks

- **The three surface-today references:** unchanged by construction.
  - `surface_oracle.rs` builds `--view today` only.
  - `calendar_events` is filled only when there is a horizon, and is skipped when empty.
  - `courses` and `grades` are skipped when empty, and no fixture vault has a `courses/` or `grades/` note (checked with `git ls-tree`).
  - The builders report the oracle green.
- **Frozen references and fixtures:** nothing under `engine/tests/fixtures/**` changed, and nothing was regenerated.
- **The contract list:** no file on it was edited.
- **Line endings:** the diff carries no CR bytes, so LF holds.
- **Run records, ledgers and the journal:** unchanged bytes. `rank`'s `journal_records` count is computed from the same whole-journal read, now held in `all_records`, and the end record is unchanged.
- **JSON:** the one new file, `state/course-order.json`, is written through `ledger::dumps_value`, beside the file and renamed over it.
- **Writes:** no note is written and no vault write bypasses `write`. T8's write is a generated `state/` cache.
- **Can a silent error switch updates off?** No.
  - `write_course_order`'s result is discarded with `let _`, and none of its paths can panic (`read_meta` and `parse` are Option or Result, and `to_zoned` is infallible).
  - A failure leaves the old file, and `courses()` falls back to slug order.
  - `state/` is not a note folder, so sync never carries the file, and export (D7) leaves it out.
- **Tests:** no assertion was weakened and no `#[ignore]` was touched. The only removed assert line is T11's rename of the call, with the same assertion.
- **Single-user assumptions:** none. All test data is invented (abc-101, "Saturday brunch", "Course A").
- **Human actor:** two new `"student"` literals in tests, although `journal::HUMAN_ACTOR` exists (M2).

### Task by task

**T1 (F-08, region), `b35d2d45`.** It does what D1 decides.
- `calendar_events` covers `today+1 ..= today+27`, which matches calfeed's `window_end = fetch + HORIZON_DAYS`.
- Each day applies `the_day`'s own rule. A commitment span hides an event only if it reaches into `window(d)`, and the comparison uses the unclamped span, so NEW-1 holds.
- All-day events come from `events_on`, which yields one on every day it covers.
- The region is filled only on the horizon views, so the today view has no key.
- The tests would fail without the code (the field would not exist), and the builder also stubbed the function to see them fail.
- The busy calendar measures 175 rows and about 22.8 KB. That is more than the note's "a few kilobytes", but under the test's 64 KB bound; worth one line in the PR for contract-reviewer.

**T3 (F-12, F-13), `a74308c0`.** It matches D2 and D3.
- Missed work (`NotSubmitted` past due, read in vault-local `%Y-%m-%dT%H:%M`, which is the same format `format_due` writes) counts as 0 and never as left.
- `Exempt`, `Removed`, uncounted and zero-point items never count.
- Both worked examples assert the exact needs in §5.
- `course_grades` has one caller, which passes `civil`.
- The pure half still does no I/O.
- One edge is wrong: the letters filter and `secured` test the rounded need (M1).

**T8 (T-21), `2c933f80`.** It matches D8 and re-review N1.
- Classes are ordered by (first `create` date in the vault zone, slug), and undated ones go after, by slug.
- An active class whose slot is held takes the next free slot, wrapping; with none free it keeps its own. An ended class keeps its own.
- Journal records come back sorted by (ts, device, seq), so "first" is deterministic, and `two_desktops_compute_one_order` proves §8 item 5.
- The wizard journals each class through `write::create` with its `id`, so a wizard-made vault orders by slug and keeps its colours.
- `rank` reuses the whole-journal read it already made, writes the file only when `courses/` holds a note, and `rank_on_vault_full_writes_no_new_state` checks that no fixture gets one.
- `the_seventeenth_course_wraps_to_c1` is unchanged.
- Expected and accepted by D8: a vault whose classes were created on different days sees a one-time colour move after the first `rank` on the new build.
- The 730-day cost check was measured, not committed. §5 asks only that it be reported, so the PR should quote the number.

**T11 (F-20, engine), `0093e631`.** A faithful refactor.
- `closed_within(.., days, ..)` keeps `State` at `CLOSED_THIS_WEEK_DAYS = 7`.
- `closed_tasks` reads 120 days in the same `Closed` shape, Undo included, and reads only.
- The new test plants closes 121, 119, 30 and 3 days back, and would not compile without the code.
- `closed_tasks` is not under `build_state_never_writes` (M3).

**T2 (F-08, page), `8f505e99`.**
- A later day's timed rows draw through `later()`, which applies the same `covered()` rule as today's blocks.
- All-day rows join that day's Due lane.
- Today's column and today's Due lane follow exactly the code path they did before.
- Block keys carry the date, so they never collide, and Details is read-only.
- The test is a source pin rather than the staged fixture §5 names (M4).

**T4 (F-12, F-13, page), `30414186`.**
- Categories and "Needed on the rest" draw under the figure and before Breakdown, through `KnowluFmt.grade`. That formatter adds no letter here, so a need shows only as a percent, such as "94.0%".
- A category reads "Not graded" exactly when the engine sends no percent.
- When grades are hidden, the body is still Show alone.
- The grade signature covers the whole entry, so a change in reach repaints.
- Every CSS class used exists in `classes.css`, unscoped.
- There is no "Add syllabus" anywhere, so nothing is shown as coming.
- The test fails without the code.

### Findings

#### M1 (minor): `engine/src/grades.rs:408-415`
- **Problem:** `reach` rounds each need to 0.1 before comparing it, in both the letters filter and `secured`.
- **Failure:** E 91.296 of 100 graded, with 10 points left. B's raw need is 0.04, which rounds to 0.0, so the page says "B Secured". A zero on the rest gives 82.996%, which is B−.
- **Fix:** compare raw needs with `EPS = 1e-9`: letters where `r > EPS && r <= 100.0 + EPS`, showing `round1(r)`; `secured` where `r <= EPS`. Add that case as a test; the worked examples are unchanged.

#### M2 (minor): `engine/src/cli.rs:3834`, `engine/src/surface.rs:6308`
- **Problem:** new `"student"` actor literals, although `journal::HUMAN_ACTOR` exists.
- **Fix:** use `crate::journal::HUMAN_ACTOR` in both places.

#### M3 (minor): `engine/src/surface.rs:4109`
- **Problem:** §7 says `closed_tasks` never writes, but no test pins it.
- **Fix:** add `let _ = closed_tasks(&vault, &zoned(TODAY));` inside `build_state_never_writes`' fixture loop.

#### M4 (minor): `app/tests/ui_calendar.rs:88`
- **Problem:** T2's test checks the source text, not a staged fixture. The covered-occurrence rule and "today unchanged" are not proven in the DOM.
- **Fix:** stage an `all` envelope with two `calendar_events` rows (one covered, one not) and extend `scripts/ui-fixture/checks/t11.py`. Failing that, the PR should name the gap and point to §6 step 2.

#### M5 (minor): T14 absent
- **Problem:** the dispatch lists T14 as built, but no commit carries it, and `closed_tasks` has no caller until T12.
- **Fix:** the PR must not claim that "Show earlier" or F-20 ships. Build T14 after T12, per §3.

#### M6 (minor): co-author trailers on T1, T3, T11 and T4
- **Problem:** these four commits carry `Co-Authored-By: Claude Fable 5.2`, but §2 gives those tasks to Opus agents, and T3's builder says Opus did its work.
- **Fix:** if the work was Opus, reword before the push: `git rebase --exec 'git log -1 --format=%B | sed "s/Claude Fable 5.2/Claude Opus 5.5/" | git commit --amend -q -F -' 27c9882c`. If not, the PR should say why the Fable line is there.

### Still owed
§2 marks T1, T3, T8 and T11 as CR, so `contract-reviewer` still reads their diffs. The PR should quote T8's measured `rank` time and T1's 22.8 KB payload.
