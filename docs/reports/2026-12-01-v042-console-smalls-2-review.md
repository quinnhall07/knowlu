FAIL

Dispatch verdict: **PASS WITH FIXES.** One important finding: a site of the same raw stamp the branch fixed on Home was missed. Two minor ones. Each closes with a small change specified below.

# Review: fix/v042-console-smalls-2 (v0.4.2, roadmap §5.8 BR-04 remainder + t20 fixture), size Small

Diff: `git diff origin/main...HEAD`. Merge base bf0e0ffb (= origin/main). Two commits: 08b1025a (ui-fixture), 68a85c23 (console). 15 files, all under `app/static/js`, `app/tests/ui_*.rs` and `scripts/ui-fixture/`.

## Gates and rules

- **Contract list:** no file on it, and nothing under `engine/` or `engine/tests/fixtures/`. `app/tests/ui_*.rs` are not oracle, sync or entitlement tests.
- **Line endings:** `git diff --check` is clean, and the diff carries no CR byte.
- **Single-user assumptions, privacy:** nothing names a person, vault, machine or credential. No new data class, no telemetry.
- **Privacy version:** `PRIVACY_VERSION` and `app/src/account.rs` are untouched. `make_base_courses.py` only reads `account.rs`; `site/` is untouched.
- **Envelopes rebuilt by the tool:**
  - `make_base_courses.py` now takes `current` from `account.rs` (`2026-11-21`, the one key in `reconsent.js`'s `PRIVACY_CHANGES`). The `base-reconsent-owed-answers.json` bytes match its `dump` (indent 1, insertion order).
  - The `t20-*` answers come from `t20.py make()`, which copies `owed["privacy_status"]`.
  - The `plan: monthly -> four_weekly` lines are the same rebuild picking up `t16.ACCOUNT_MEMBER`, which main already holds.
  - No envelope was edited by hand.
- **t20 check changes:**
  - Line 1 and the change lines are now read from the envelope and from `reconsent.js`. A missing version fails, through `changes and ...`.
  - The "no dismiss" scan is narrowed to the controls, because the shipped text says "later in Settings". Both changes are justified, and neither weakens what the check proves.
- **Engine-owned work:** no page computes anything the engine should. `recordText`, `regClock` and `regDay` only format values the read model already carries.
- **Visual additions:** no chip, ring or badge.
- **Behaviour identity:**
  - `status.js` and `update.js` `localHM`: every stamp they read (`SyncStatus.at`, the slot summary, `last_check`) is `journal::now_ts`'s `...SS.mmmZ`. `KnowluFmt.parse`'s INSTANT pattern reads that, so the output is identical.
  - `class.js`: `KnowluFmt.read` already parses, so removing `readText` and the double `new Date` is identical for every real stamp shape.
- **The new test fails without its code:**
  - `every_shown_time_goes_through_fmt_in_twelve_hour_time` fails on main: `details.js new Date(ts)`, `status.js`, `update.js` and `class.js` all fail the single-argument `new Date` scan.
  - Each pin in it names a construct the old code lacked.
  - The two pins changed elsewhere (`ui_home_aside.rs`, `ui_week.rs`) follow renamed reads. Neither loosens an escaping assertion.
- **Ignored tests:** none changed.

## Findings

### I1 (important): Details' History still shows the raw 24-hour stamp that Home's What changed now formats

- **Where:** `app/static/js/carried/details.js:160` (`histRowHtml`: `h(r.text)`).
- **Rule:** BR-04 (task item 1: "any time the new UI still shows in 24-hour or raw form must go through KnowluFmt"). The site is not listed among the author's open questions.
- **Why it is the same case:**
  - `n.history` is built by `surface::note_detail` as `journal.records_for(id).map(describe)` (`engine/src/surface.rs:2278`). That is the same `describe()` and the same `DeltaRecord` (text, old, new) that `recordText` handles in `home_aside.js`.
  - The author's open question 3 treats engine text as out of reach. But this text has the same JS fix the branch already wrote.
- **Failing scenario:**
  1. A student moves a task's due date in Details.
  2. Home's What changed reads `tasks/lab-4.md: due Thu 11:59 PM → Fri Dec 11, 11:59 PM (student via console)`.
  3. The same task's Details History, one click away, reads `tasks/lab-4.md: due "2026-12-03T23:59" → "2026-12-11T23:59" (student via console)`.
- **Fix:**
  1. Move `recordText(r)` out of `home_aside.js` into `kit.js` as `KnowluKit.recordText`, unchanged. `kit.js` loads after `fmt.js` and before both pages (`index.html:32`).
  2. Call it from `home_aside.js` `recordHtml` and from `details.js` `histRowHtml`: `h(KnowluKit.recordText(r))`.
  3. Repoint the pins in `ui_home_aside.rs` and `ui_shell.rs` to `kit.js`'s body, and add `histRowHtml contains "h(KnowluKit.recordText(r))"`.
  4. Check that the pin fails against today's `details.js`.

### M1 (minor): the registrar's meeting window is not the date rule's window form, nor the engine's `meets_label` form beside it

- **Where:** `app/static/js/carried/week.js:254-258` (`regMeets`).
- **Rule:** fmt.js's header defines a window as `4:30 to 6:30 PM`, produced by `KnowluFmt.span`. `regMeets` joins two `clock()` results with an en dash.
- **Failing scenario:**
  - Your week's registrar list says `Mon/Wed 3:10 PM–4 PM`.
  - The commitment row for the same class, a few lines away (engine `meets_label`, `week.js:326`), says `Mon/Wed 3:10–4pm`.
  - Home's schedule says `3:10 to 4 PM`.
  - The student sees three spellings of one meeting. This is better than the old `15:10–16:00`, so it is not a regression, but it is not "through KnowluFmt" as a window.
- **Fix:**
  1. Replace `regClock` with `regSpan(a, b)`, which parses `"2000-01-01T" + a` and `"2000-01-01T" + b` with `KnowluFmt.parse`, re-anchors both on `KnowluFmt.now()`'s day, and returns `KnowluFmt.span(...)`, or `""` when either does not parse. Re-anchoring means `new Date(n.getFullYear(), n.getMonth(), n.getDate(), d.getHours(), d.getMinutes())`, which the new test allows as a multi-argument date.
  2. In `regMeets`, emit `days + (span ? " " + span : "")`.
  3. Update the `ui_shell.rs` pins to name `regSpan` and `KnowluFmt.span(`.

### M2 (minor): Settings' membership date slices a UTC instant to its UTC day, unlisted

- **Where:** `app/static/js/pages/settings.js:155` (`periodEnd`: `KnowluFmt.parse(String(stamp).slice(0, 10))`).
- **Rule:** task item 1 names "slice of an ISO stamp" as a pattern to find. It is a date, not a time, and it does go through KnowluFmt. But the slice predates PR #100, and since #100 `KnowluFmt.parse` reads the instant itself. The author's report neither fixes it nor lists it.
- **Failing scenario:** a student in US Central has `current_period_end` `2026-12-29T02:30:00Z`, which is Dec 28, 8:30 PM local. Settings says "Through Tue Dec 29", one day late.
- **Fix:** do not change it on this branch, because dropping the slice moves t16's expected date with the test machine's zone. Add it to the PR's open questions as a third date-only follow-up beside `deck.js:84` `mail_date` and `mail.js:72` `mpDate`, with the reason above. The follow-up drops the slice and pins t16's envelope to an instant that is the same day in every US zone (for example `...T18:00:00Z`).

## Remaining time strings in app/static/js

Each one either goes through KnowluFmt or is listed:

- `deck.js:84` `mail_date`: listed by the author, open question 1. Agreed: a separate Small that admits `h(KnowluFmt.day(c.mail_date))` past the two mail-field pins.
- `mail.js:72` `mpDate`: listed, open question 2. It is a date, and it falls back to the raw value.
- `settings.js:155`: M2 above.
- `details.js:160`: I1 above.
- `calendar.js` `clockOf`, `calendar_data.js` slices, `home_aside.js` `nowHM` and `slice(0, 16)`, `class.js:247/252`, `tasks.js:62`: these are comparisons or keys, never shown, or are shown through `KnowluFmt.clock`.
- Engine-worded `when` strings shown as-is (`week.js:224/326/331`, `weeksetup.js:74/152`, `class.js:259/281`): these are `commitments::meets_label`, which is already 12-hour (`Mon/Wed/Fri 12–12:50pm`).
- `Closed.when` (`local_stamp`, `%Y-%m-%d %H:%M`): goes through `KnowluFmt.done`.
- `week.js:95`: builds the YAML the engine is sent, not page text.

## Not verified here

- No live run and no headless run by this reviewer.
- The author's gate results (3483 passed, 0 warnings beyond `.rsrc`, t20 34/34) are taken as reported.
