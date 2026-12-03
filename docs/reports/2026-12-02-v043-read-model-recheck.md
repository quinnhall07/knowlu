PASS

# Re-check (the second and last review): feat/v043-read-model (T1, T3, T8, T11, T2, T4)

`reviewer` (Opus 5.5, high): PASS. `contract-reviewer` (Opus 5.5, xhigh): PASS. 2026-12-02.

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

## The controller's record of what the re-check left open

- **The co-author lines:** corrected as above, before the first push.
- **T14 ("Show earlier") is not on this branch.** It needs T12's `closed_tasks` command, which needs this branch's `surface::closed_tasks` (T11) and the other branch's console list. It is built on `feat/v043-rest`, cut from both branches merged. This branch's PR says a student sees no "Show earlier" yet.

---

## `reviewer`

PASS

Re-check (round 2) of feat/v043-read-model, diff origin/main...HEAD, 11 commits. No contract-list files are in the diff. I ran no build and edited nothing.

### Round 1 findings

- **I1: closed for this branch (one step left for the PR body).** `ac2f55c9` changes `docs/specs/2026-12-01-v043-shown-design.md:385` to "T14 after T11 and T12". Its commit message says the branch carries only F-20's engine half. The branch still has no PR body. Whoever writes it must leave out T14 and anything a student would see of "Show earlier", and must say that the section 6 step 5 proof waits for the branch cut after T12.
- **I2: closed.**
  - The Rust test is fixed. `app/tests/ui_calendar.rs:95-98` now asserts `!covered({ label: r.title, start: r.start, end: r.end }, on)`. That string matches `calendar_data.js:104` exactly, so removing the `!` fails `cargo test`.
  - The DOM check is fixed in two commits.
    - `f0827417` added the covered row ("Campus job" 10:00-12:00, inside the Saturday 10:00-14:00 occurrence) and the uncovered row ("Haircut"). It also added a `today_unchanged` step that strips `calendar_events` in transit with `page.route`, so nothing on disk changes.
    - `63154440` adds the all-day row ("Club fair day"). It asserts the row is in Saturday's Due lane and draws no block.
  - The envelope diff adds only `state.calendar_events`. It is LF and is not a frozen reference.
- **M1: closed.** `engine/src/grades.rs:428` now filters on `n.counts` before it creates a category entry. The test adds a graded but uncounted "Practice" category, and the expected result has no row for it.
- **M2: still open.** Four commits still carry `Co-Authored-By: Claude Fable 5.2`: b35d2d45, a74308c0, 0093e631 and 30414186. The two new fix commits, `63154440` and `ac2f55c9`, carry the same trailer. If a delegated Opus agent wrote them, they are wrong too. The owner could not rebase, so this is the controller's step.

### What the fixes could have broken

I looked once and found nothing.
- **`reach` (contract-reviewer M1, `grades.rs:408-419`).** It tests the unrounded need against EPS and rounds only the number it shows. So a letter whose need is above EPS and at most 100+EPS is listed, and "secured" means a need of at most EPS. Those two tests do not overlap. I checked the new test by hand: A- 77.04, B+ 44.04, B 0.04 (shown as 0.0), and B- secured. That matches its assertions.
- **`HUMAN_ACTOR` swap (`cli.rs:3834`, `surface.rs:6310`).** It applies only to test helpers and changes no behaviour.
- **`closed_tasks` in `build_state_never_writes`.** It is called before the snapshot comparison, which is what that guard needs.
- **Line endings.** Every touched file is LF.

### Still open
1. M2: fix the trailers before the push (details above).
2. I1: the PR-body wording (details above).

---

## `contract-reviewer`

PASS

## v0.4.3 read model: re-check (round 2), contract-reviewer

I read `git diff origin/main...HEAD` in ``: HEAD ac2f55c9, merge-base 27c9882c, 11 commits, plus each fix commit on its own (221ae8ec, 465c4583, f0827417, 63154440, ac2f55c9). I did not build or run anything. The gate output is the implementer's: 3492 passed, 0 failed, 3 ignored (the three ignored by design); only the accepted `.rsrc` warning; `t11.py` 12 of 12; `ui_calendar` 16 passed.

### Findings

**M1 (reach rounds before testing): closed.**
- `engine/src/grades.rs:408-421` now tests the unrounded need against `EPS = 1e-9` and rounds only the number shown.
- The new test `a_need_that_rounds_to_zero_is_not_secured` matches my hand calculation:
  - Earned 91.296 of 100, with 10 points left.
  - A needs 110.04 and is not listed.
  - A− 77.0, B+ 44.0 and B 0.0 are listed; B's raw need is 0.04.
  - B− is secured.
- `rest > 0` always holds, because an item is counted as remaining only when it is worth more than 0, so `raw` cannot divide by zero.
- The worked examples are unchanged.

**M2 (`"student"` literals in tests): closed.**
- `engine/src/cli.rs:3834` and `plant_create` in `engine/src/surface.rs` now use `crate::journal::HUMAN_ACTOR`.
- No other human-actor literal (`"student"` or `"quinn"`) is added anywhere in the branch's engine or app diff.

**M3 (the never-writes guard skips `closed_tasks`): closed.**
- `build_state_never_writes` now calls `closed_tasks(&vault, &zoned(TODAY))` for every fixture vault, before the snapshot comparison.
- `closed_tasks` only constructs a `Journal` and reads from it.

**M4 (no DOM path for later days' events): closed.**
- `scripts/ui-fixture/checks/t11.py` stages three `calendar_events` rows on Sat 2026-08-29, in the `all` envelope only:
  - "Campus job" 10:00–12:00, inside that commitment's Saturday 10:00–14:00 meeting (t11.py:61).
  - "Haircut" 15:00–16:00, which no commitment covers.
  - An all-day row, "Club fair day".
- The check asserts:
  - Saturday's only unconfirmed block is Haircut, and it draws neutral.
  - Campus job draws exactly once on Saturday, so a dropped `!` before `covered()` would fail.
  - The all-day row is in Saturday's Due lane and draws no block.
  - Today's column is identical with and without `calendar_events`. The second load strips them through `page.route`, nothing on disk changes, and the check confirms the route actually fired.
- The engine's `calendar_events` (`surface.rs:1309`) emits only rows dated after today. A today-dated row therefore cannot reach the page, so the "today unchanged" comparison covers every input the engine can produce.
- `app/tests/ui_calendar.rs` also pins the negated `covered(` call.

**M5 (T14 / F-20 claimed but not built): closed on the branch, still open for the PR body.**
- Spec §3 now reads "T14 after T11 and T12".
- Commit ac2f55c9's message says `closed_tasks` has no caller until T12 and T14.
- There is no PR body yet, so that step falls to whoever writes it (listed under still open).

**M6 (Fable trailers on Opus work): still open, Minor.**
- b35d2d45, a74308c0, 0093e631 and 30414186 still carry `Claude Fable 5.2`.
- The new commits 63154440 and ac2f55c9 carry it too. Those two may be correct if the main session made them, so the fix should reword only the four task commits, not all six (see still open).

### Did the fixes break anything?

- **Reach:** the fix makes a need below 0.05 reachable in `letters`, shown as 0.0. On the class page `KnowluFmt.grade({pct: 0})` gives "0.0%", so the row reads "B 0.0%" (`app/static/js/fmt.js:111` checks `typeof`, not truthiness, so it does not say "No scores"). That is correct to 0.1, and B is no longer falsely shown as "Secured". It is not a finding. If the row reads oddly, an optional tweak is to show `max(0.1, round1(r))` when `r > 0`.
- **Category averages:** another reviewer's M1 fix (221ae8ec) filters on `n.counts` before a category row is created. Expected rows are unchanged, and the new "Practice" category, graded but not counting, has no row.
- **Ordering, writes and sync:**
  - No new vault write.
  - JSON still goes through `ledger::dumps_value`.
  - `journal::VIAS` is untouched.
  - No change to `is_note_path` or sync.
  - No credential code changed.
- **Tests:**
  - No fixture bytes changed under `engine/tests/fixtures/**`.
  - No `#[ignore]` changed.
  - No assertion was weakened; the `"busy|" + date` pin is kept beside the new one.
  - The regenerated `scripts/ui-fixture/envelopes/t11-calendar-all.json` only gains the `calendar_events` key.
- **Merge:** `git merge-tree --write-tree origin/main HEAD` is clean. Since 27c9882c, origin/main has changed only `docs/` and `HANDOFF.md`.

### Verdict

PASS. Nothing Critical or Important is open. Two Minor items need attention before the push: M6, the trailers (a targeted rebase or a PR note), and M5, the PR-body wording.
