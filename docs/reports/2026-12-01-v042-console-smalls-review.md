PASS

# Review: fix/v042-console-smalls (v0.4.2 "Trusted", roadmap §5.8), size Small

Diff: `git diff origin/main...HEAD`, five commits 17eee6ff..7423c534, 14 files, all under `app/static/js`,
`app/tests/ui_*.rs` and `scripts/ui-fixture/`. Merge base d550ea45. origin/main (a0fd918a) has moved only by
docs (#95), and no file overlaps this branch.

No file on the contract list, nothing under `engine/`. `git diff --check` is clean, and none of the 14 files has a
CR byte. Nothing names a person, vault, machine or credential. The diff adds no new data class and no telemetry, and
the only new string shown to a student is the Since line.

Verdict: PASS. There are three Minor findings. M1 and M2 are in the diff. M3 is outside it, a follow-up for the
same release.

## The five items

1. **Router (S-01/H-12)**, `app/static/js/router.js:93-94`. Both `ready` and `finished` are handled now. The only
   other promise is `updateCallbackDone`. It rejects only if `change(r)` throws, and that path was already an
   uncaught error without view transitions, because `mount` and `unmount` catch their own errors. In the skip case
   the update callback still runs, so `updateCallbackDone` and `finished` fulfil and only `ready` rejects. Nothing
   else about navigation changed.
2. **Lock in (S-03/H-14)**, `app/static/js/pages/lockin.js:266`.
   - It writes `encodeURIComponent(QUEUE[POS].id)`. In `beat` mode, POS is less than QUEUE.length, so the id is
     defined (`finish`, `:241`).
   - `replaceState` fires neither `hashchange` nor `popstate`, so the router never remounts (it listens only to
     `hashchange`, `router.js:131`).
   - Back still pops the entry that came before Lock in, because it was replaced and not pushed.
   - After Undo the address names the assignment shown again, because it was never moved.
   - End of queue: `close` mode never calls `next()`, so the address keeps the last assignment started, which is now
     done. A reload filters that row out (`queueFrom`, `:56`) and opens the open queue from the top, as before.
   - See M2 for the router's stale `ARG`.
3. **Clock (S-04/H-15)**, `app/static/js/shell.js:312-327`.
   - The key is exactly the text drawn, and it depends only on `st.now`, never on the machine's clock. A date change
     or a resume moves `now`, and so the text and the key change with it.
   - Nothing else writes `#clock` (`index.html:88`, and only `drawClock` touches it). It lives in the band, which a
     route remount never rebuilds.
   - First run sets the key to `""`, which differs from the initial `null`, so the clock is cleared once.
   - No stale clock is possible.
4. **Midnight (S-05)**. Both paths are exercised.
   - With the same revision, `nowMoved` turns the day: `calendar.js:298`, and t05 step 23:58 to 00:02.
   - With a new revision, `data.js`'s `paint` runs `update` before `polled` runs `nowMoved`. So `update` loads the
     week and draws (`calendar.js:492-493`), and `nowMoved` then returns at `key === NOW_MIN`. The second step
     therefore really is the update path. Removing `update`'s `loadWeek` would leave `weeks` at w0+1 and fail t05.
   - The Rust pin `ui_calendar.rs:306` uses `expect` on the exact lines of both paths and on
     `WEEK_DAY = asked` and `DRAWN_DAY = TODAY`. Removing either path fails it.
   - `update: function (` is unique in `calendar.js` (`:489`).
5. **Since (H-17)**, `app/static/js/carried/sources.js:391-401`.
   - `opened_at` is `journal::now_ts`'s `...SS.mmmZ` form. `KnowluFmt.parse` rejects that form
     (`fmt.js:32`, see M3), so `new Date(x)` reads it as UTC and fmt.js then shows it in local time.
   - A string that does not parse gives `""` through `isNaN`, and so no line is drawn, never "Invalid Date". But see
     M1 about strings that are not ISO.
   - The text goes through `h()`.
   - The t17 envelope already carries `since: "2026-08-27T10:00:00.000Z"` (`envelopes/t17-sources-today.json:270`).
   - The duplicate parse is the same `new Date(at)` fallback that `class.js:80-83` already uses. It is acceptable
     for this branch, but it should become one helper in `KnowluFmt.parse`. That one change also closes M3 (see M1).

## Gates and fixtures

6. **Each new test fails without its fix.** Every new Rust test `expect`s the fixed line, so each fails on the old
   code: `ui_shell.rs:1119` and `:1132`, `ui_lockin.rs:75`, and `ui_sources_mail.rs:741`. The DOM checks fail on the
   old code too:
   - t05 S-04: the old `drawClock` cleared `#clock` on every poll, so the nodes are new and `kept` is false.
   - t09: the hash stays `#lockin/<first id>`.
   - t17: `lines` is one entry, not two.
   - run.py S-01: the second `hashchange` comes one task later, inside the first transition's capture window. That
     skips the first transition, and without the catch the rejected `ready` is a page error.

   I did not run these. This conclusion comes from reading the code.
7. **serve.py**: `revision: null` by default, and the override is behind `if (F.revision && out.state)`. Each check
   runs in a fresh browser context, so a check that never sets it sees no change.
8. **t20 and LF**: see the answers below. LF endings: confirmed.

## Findings

### M1 (minor): `sinceText` falls back to the lenient `Date` parser for any string, and duplicates fmt.js

- Where: `app/static/js/carried/sources.js:392`, `var p = KnowluFmt.parse(x), d = p ? p.d : (x ? new Date(x) : null);`
- Rule: fmt.js's header (`fmt.js:1-2`): "the one date formatter … none writes its own date string".
- Failure: `opened_at` is plain text in a note the student can edit. V8's `new Date` accepts strings that are not
  ISO and makes up the missing parts. If the student edits `opened_at` to `Aug 27`, it parses as Aug 27 **2001**.
  `date()` omits the year, so the row reads "Since Mon Aug 27, 12 AM", with the wrong weekday, instead of showing no
  line. The Rust test pins `isNaN(` but not a strict shape.
- Fix (one helper, which also closes M3):
  - In `fmt.js`, add an instant pattern beside `STAMP`:
    `var INSTANT = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(?::\d{2}(?:\.\d+)?)?(?:Z|[+-]\d{2}:\d{2})$/;`
  - In `parse`, after the `STAMP` miss: `if (INSTANT.test(s)) { var d = new Date(s); return isNaN(d.getTime()) ? null : { d: d, time: true }; }`
  - `sinceText` then becomes `var p = KnowluFmt.parse(x); if (!p) { return ""; }`.
  - Pin it in `ui_shell.rs` or the fmt tests: a `Z` stamp parses, and `"Aug 27"` does not.
  - If the controller wants this branch to stay narrow, take the fix as the same follow-up as M3 instead. Until
    then, replace the fallback with `INSTANT.test(x) ? new Date(x) : null` inside `sinceText`.

### M2 (minor): after Start next, the router's `ARG` still names the first assignment

- Where: `app/static/js/pages/lockin.js:266` writes the address behind the router's back. `router.js:31` keeps
  `ARG`, and `apply` (`:86`) compares against it.
- Failure: nothing a student can see today. Then three things go wrong:
  - `KnowluRouter.arg()` returns the finished id.
  - `KnowluRouter.go("lockin/<id now shown>")` finds `location.hash === target`, calls `apply()` and sees
    `r.arg !== ARG`. That remounts Lock in and loses the queue, the clock and the beat's Undo, which is exactly what
    S-03 set out to avoid.
  - Any later caller of `arg()` (Lock in's own `update` refill, `lockin.js:324`, or telemetry) gets the wrong
    assignment.
- Fix: give the router the write. Add `replace: function (route) { var r = parse("#" + route); history.replaceState(null, "", "#" + route); NAME = r.name; ARG = r.arg; }`
  to `KnowluRouter`. In `next()`, call `KnowluRouter.replace("lockin/" + encodeURIComponent(QUEUE[POS].id))`.
  Change `ui_lockin.rs:78` to expect that call, and assert that the router's `replace` sets `ARG`.

### M3 (minor, outside this diff): the "Read …" line is blank on the Blackboard row and in the Status list

- Where: `app/static/js/carried/sources.js:67`, `KnowluFmt.read(s.fetched_at)`, and `app/static/js/shell.js:127`,
  `KnowluFmt.read(g.fetched_at)`. Both rely on `fmt.js:32,39-40`, whose `STAMP` has no fraction and no `Z`, so it
  returns `null`, and then `read()` returns `""` (`fmt.js:99`).
- Failure: with Blackboard connected and read, Settings > Sources shows an empty hint line where "Read 7:30 PM"
  belongs. The Status list's Grades row has an empty note, not even "Not read yet", because `fetched_at` is truthy.
- Fix: the fmt.js change in M1, as its own v0.4.2 Small (`console-ui`, beside BR-04's remainder). `class.js:80-83`
  can then drop its `new Date` wrapper. Add a test that `KnowluFmt.read("2026-08-28T13:00:00.000Z")` is not empty.

## Answers

**(8) Does t20 already fail on origin/main?** Confirmed, though at `t20.py:204`, not at line 1.
- On origin/main, `scripts/ui-fixture/envelopes/t20-reconsent-answers.json:49-55` and
  `base-reconsent-owed-answers.json` answer `privacy_status.current: "2026-10-20"`.
- `reconsent.js:22-34` holds only `PRIVACY_CHANGES["2026-11-21"]`, matching `account.rs:25`
  `PRIVACY_VERSION = "2026-11-21"`.
- `fillReconsent` builds line 1 from `current`, so `t20.py:203` ("changed on 2026-10-20.") still passes. But
  `PRIVACY_CHANGES["2026-10-20"]` is undefined, so `lines` has one entry, and `t20.py:204`
  (`len(lines) == 4 and "Gmail" in lines[1]`) fails.
- CI does not run t20. `ci.yml` has no python, playwright or `scripts/ui-fixture` step. No `scripts/ui-fixture`
  check runs in CI at all; only the Rust `app/tests/ui_*.rs` pins do.

**(9) Is the "Read …" line blank in production?** Confirmed for the Blackboard row and the Status list. Refuted for
the class page.
- `app/src/grades.rs:568` sets `fetched_at = knowlu_engine::journal::now_ts(None)`, which is
  `YYYY-MM-DDTHH:MM:SS.mmmZ` (`engine/src/journal.rs:61-66`).
- `grades_status` passes `state/grades.json`'s value through unchanged (`app/src/grades.rs:388,392-395`).
- `KnowluFmt.parse` (`app/static/js/fmt.js:32,39-40`) returns `null` for that form, so `KnowluFmt.read` returns
  `""` (`fmt.js:99`). That leaves `sources.js:67` an empty `<p class="st-hint">` and `shell.js:127` an empty note.
- The class page is fine. `class.js:80-83` (`readText`) and `:139` pass `new Date(at)` to `read`, and `parse`
  accepts a `Date` (`fmt.js:37`).
- This is a student-visible bug outside this diff, recorded as M3.
