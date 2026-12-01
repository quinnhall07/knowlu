PASS

# Re-review (round 2, last): fix/v042-console-smalls

Diff: `git diff origin/main...HEAD`, seven commits 17eee6ff..a77e9172, 16 files. This round reads the fix commit
d20fefaa (9 files) against the round 1 report, `docs/reports/2026-12-01-v042-console-smalls-review.md`. I did not
re-open the five items or the gates that passed in round 1.

## Gates, as the branch stands now

- No contract-list file is in the diff, nothing under `engine/` is, and nothing under `engine/tests/fixtures/` is. The
  three `surface-today-*.json` references are untouched.
- `git diff --check origin/main...HEAD` is clean. None of the 16 files has a CR byte at HEAD. No `*.ps1` is touched.
- Nothing names a person, vault, machine or credential. There is no new data class, no telemetry and no new string
  shown to a student beyond round 1's Since line.
- I did not run the tests or the fixture checks. The totals below are the fixer's. My conclusions come from reading
  the code.

## Round 1 findings

### M1: closed
- `fmt.js:35` adds `INSTANT` exactly as round 1 worded it.
- `parse` (`fmt.js:38-49`) tries `STAMP` first, then `INSTANT`, and `new Date(s)` runs only behind `INSTANT`, with
  an `isNaN` guard. Anything else is `null`.
- `sinceText` (`carried/sources.js:391-397`) now reads only `KnowluFmt.parse`, so "Aug 27" gives no line.
- Pins:
  - `ui_shell.rs::fmt_parse_reads_a_utc_stamp_by_a_strict_pattern` holds the pattern, the order, and exactly one
    `new Date(s)`.
  - `ui_sources_mail.rs` now forbids `new Date(` in `sinceText`.
  - t17 checks that three UTC forms parse to their exact instants, and that "Aug 27" and "2026-08-27 10:00 GMT" are
    `null`.

### M2: closed
- `KnowluRouter.replace` (`router.js:132-138`) parses the route the way `apply` does (`parse` decodes, so `ARG` is
  the decoded id, as `apply` would compute it). It calls `history.replaceState` and sets `ARG`. A route for another
  page falls back to `go()`.
- It skips `KnowluShell.routed` and `view_opened`. That is correct: the page did not change (`shell.js:362`'s
  `routed` acts only on the name).
- `lockin.js:267` calls it, and `lockin.js` no longer contains `history.`.
- Lock in's one `arg()` reader, the `update` refill (`lockin.js:324-326`), runs only while `QUEUE` and `DONE` are
  both empty. That can never follow `next()`, so the new `ARG` changes nothing there.
- Pins:
  - `ui_shell.rs::the_router_replaces_the_address_and_keeps_its_argument`.
  - `ui_lockin.rs:75-85`.
  - t09 checks `arg()`, then that `go()` to the route shown keeps the same root, id and place.

### M3: closed, in this branch rather than as its own Small
- The `INSTANT` change makes `KnowluFmt.read("...SS.mmmZ")` non-empty. That fixes `carried/sources.js:67` (the
  Blackboard row) and `shell.js:127` (the Grades row in the Status list).
- t17 asserts that `read` starts with "Read ".
- `class.js:80-83` and `:139` keep their `new Date` wrappers. Round 1 said these "can" go. They still work, because
  `parse` accepts a `Date`, so this is not a finding.

## New findings

None.

The fix makes `parse` accept more than before. I checked every other caller (`grep KnowluFmt.(parse|read|day|...)`):
- `carried/status.js:47-51` `stamp()`: a UTC stamp was shown raw before and now shows "Today, 7:01 AM", which is what
  its own comment intends.
- `carried/mail.js:224`: a `due` value in UTC form now goes through `KnowluFmt.due` instead of showing the raw string.
- `carried/mail.js:230`: `x.date` in UTC form now shows a day instead of `""`.
- `shell.js:315`: `S.now` is the read model's local stamp, which `STAMP` still matches first, so nothing changes.
- `settings.js:155` slices to the day first, so nothing changes.

Each change shows a stamp the engine or the app writes as text where it used to show nothing or the raw stamp. The
fixer reports every fixture check green except t20, so no screen's expectation broke.

A day that does not exist, such as `2026-02-30T10:00Z`, rolls over in V8 exactly as `STAMP`'s
`new Date(y, m, d, ...)` already did. The fix adds no new way to misread a date.

## Fixer's totals (as reported, not re-run)

- `cargo test --workspace -j 2`: 3438 passed, 0 failed, 3 ignored. The 3 ignored are the three by design. The only
  warning is the accepted `.rsrc` line.
- Fixture checks: base 67/67. t05, t07-t11, t13-t19 and t21 all pass.
- t20 is 26/34. Every failure is the pre-existing reconsent envelope mismatch from round 1's answer 8 (the envelope
  answers `2026-10-20`, the code holds only `2026-11-21`). CI runs no fixture check.

## Still open

Nothing from rounds 1 and 2.

## For the controller and Quinn

1. **The live check.** This is a Small, so the lane rule's live journey is not required. But two of the changes are
   visible to a student: the Since line on a source heads-up, and "Read …" returning to the Blackboard row in Settings
   > Sources and to the Grades row in the Status list. Recommendation: the controller runs one DOM pass on a dev build
   in a scratch profile with a scratch vault before calling the PR ready. Check a source heads-up's Since line, the
   Blackboard row's Read line, the Grades row in the Status list, and Start next on Lock in (the address, then Back
   leaving Lock in). Say in the PR what was seen.
2. **M3 rode in this branch.** Round 1 suggested M3 as its own v0.4.2 Small. The fix is the same one-pattern change
   as M1, and its tests are in this branch. Recommendation: accept it here, and name M3 and the Read-line fix in the
   PR body so the roadmap ledger (BR-04's neighbour) can tick it.
3. **t20's stale envelope.** It was failing before this branch and has nothing to do with it. Recommendation: a
   separate `console-ui` Small that moves `t20-reconsent-answers.json` and `base-reconsent-owed-answers.json` to
   `current: "2026-11-21"` (or gives `PRIVACY_CHANGES` a fixture entry), so that t20 is green before the v0.4.2 tag.
   This needs no privacy-page or `PRIVACY_VERSION` change.
4. **class.js's `new Date` wrappers** (`class.js:80-83`, `:139`). Now that `parse` reads the stamp, they are
   redundant. Recommendation: leave them for now, and drop them in the next change that touches `class.js`. They are
   harmless.
