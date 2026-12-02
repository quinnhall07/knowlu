PASS

# Re-review (round 2 of 2): fix/v042-utc-day-slices (v0.4.2, small)

- Branch `fix/v042-utc-day-slices`, diff `git diff origin/main...HEAD`, five commits. The new ones since round 1 are `92cb317e` (t20 rebuild and the M2 comment), `17e3a644` (t17 rebuild) and `10596fac` (the round-1 report).
- 16 files. Nothing on the contract list, nothing under `engine/tests/fixtures/`, and no `surface-today-*` reference.
- This round checks only that M1 and M2 are closed and that the fixes brought nothing in. It does not reopen what round 1 passed: the `periodEnd` change, the `deck.js` and `mail.js` findings, and the `ui_settings` pin.

## Round-1 findings

### M1: closed

- `92cb317e` changes only the `current_period_end` line in each of the three envelopes, from `2026-09-24T00:00:00Z` to `T18:00:00Z`:
  - `t20-report-answers.json:5`
  - `t20-report-failed-answers.json:5`
  - `t20-reconsent-answers.json:10`
- This is the three-line diff round 1 predicted from `t20.py --make`.
- The optional t17 rebuild landed in its own commit, `17e3a644`:
  - `t17-setup-answers.json` changes only the period end and the plan word (`monthly` to `four_weekly`). Both come from `t16.ACCOUNT_MEMBER`.
  - `t17-sources-answers.json` has those two lines, plus new engine-generated values: `id`, `ts`, `opened_at`, `path` and `since`.
  - I checked that no ui-fixture check names any of the replaced ids (`task_d718317ed2`, `task_cd6e298649` or `info_c931f4623b`). The only fixed ids the t17 checks use are the `task_a1b2c3d40x` base notes (`t17.py:112-116`), and those did not change. The churn is what any rebuild produces, and the commit message says so.
- A grep over `scripts/ui-fixture` finds no `account_status` envelope that still holds a midnight-UTC period end.

### M2: closed

- `t16.py:66-67` now has the wording round 1 proposed: "still Sep 24 from UTC-12 to UTC+5 (every US mainland, Alaska and Hawaii zone)".
- The comment is the only change. The data on line 69 is unchanged.

## Did the fixes bring anything in

- **LF:** there are 0 CR bytes in the diff, and every touched file shows `i/lf w/lf`.
- **Single-user assumptions:** none. The test data is still invented (`acct_f1x7ure01`, `student@example.edu`, `staff@example.edu`). The new `ts` values are the fixer's own build times, not personal data.
- **Not findings:**
  - `t20.py:60` (`ENTITLED`) and `t21.py:115` (`active`, which goes into `t21-wizard-answers.json:31`) still hold midnight-UTC period ends. Both are `entitlement_now` results, not `account_status`.
  - The console reads `current_period_end` in one place only: `settings.js:184`, from `account_status`. Neither of those values ever reaches the screen as a date.
  - Changing them would be noise, so leave them.

## For the controller

- **The round-1 report is committed.** `10596fac` commits `docs/reports/2026-12-02-v042-utc-day-slices-review.md` on the branch, but reports are left uncommitted for the controller.
  - This is harmless.
  - Recommendation: keep the commit and add this re-review beside it in one docs commit, rather than rewriting branch history.
- **The t17-sources churn (the fixer's ruling).**
  - Recommendation: keep `17e3a644`. Hand-editing the ids back is not allowed, and leaving t17 stale would leave the same stale-envelope trap that M1 removed from t20. The PR body should say in one line that those values change on every rebuild.

Nothing is open. The PR is ready after the controller's live check of the Settings membership line, or a line in the PR saying that the fixture checks (t16 24/24) stand in for it.
