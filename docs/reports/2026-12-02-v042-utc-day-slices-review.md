PASS

# Review: fix/v042-utc-day-slices (v0.4.2, small)

- Branch `fix/v042-utc-day-slices`, diff `git diff origin/main...HEAD`. Two commits: `20453717` (ui-fixture: pin the period end to 18:00 UTC) and `ed7842a7` (settings: the period end on the student's own day).
- 10 files: `app/static/js/pages/settings.js`, `app/tests/ui_settings.rs`, `scripts/ui-fixture/checks/t16.py` and seven envelopes under `scripts/ui-fixture/envelopes/` (t16, t18 x3, t19 x3).
- Verdict: PASS with two minor fixes. Neither changes what a student sees.

## What was asked, checked against the code

- **`settings.js:155` `periodEnd`.** I traced the value. It is an instant. The `entitlement` function returns the row's `timestamptz` unchanged: `cloud/supabase/functions/entitlement/handler.ts:23`, and its test shows `"2026-10-10T00:00:00+00:00"`. `app/src/account.rs:885/1186/1203` keeps it as an `Option<String>` and passes it on as is.
  - Now that the slice is gone, `KnowluFmt.parse` (`app/static/js/fmt.js:38-49`) handles each kind of value correctly:
    - An instant, with `Z` or `+00:00` and optional fractional seconds, matches `INSTANT` and is shown on the local day.
    - A plain cached `YYYY-MM-DD` matches `STAMP` and is built as a local date, so it shows the same date in every time zone.
    - `null`, `""` or an unparseable value returns `null`, so the period end shows nothing.
  - The old `stamp ? … : null` guard is no longer needed, because `parse` handles `null` and `""` itself (line 39).
  - `periodEnd` is the only place in the console that reads `current_period_end` (`settings.js:184`).
- **`deck.js:84` `mail_date`.** No slice exists at `origin/main`, and the author's account is correct. `engine/src/mail/text.rs:129` writes `origin.day`, which `engine/src/mailreconcile/rules.rs:317` (`message_day`) formats as `%Y-%m-%d`. `deck.js` shows that string as is (`h(c.mail_date)`), so it shows the same date in every time zone. Leaving it alone is correct.
- **`mail.js:72` `mpDate`.** No slice here either. The function accepts only `^\d{4}-\d{2}-\d{2}$` and builds the text from the matched digits, with no `Date` involved, so it cannot shift. Leaving it alone is correct.
- **Remaining `.slice(0, 10)` calls at `origin/main`** (`git grep` over `app/static`):
  - `calendar_data.js:59/60/99/105/109/118`, `class.js:247/252` and `home_aside.js:229` remain.
  - The task did not name them, so this branch rightly leaves them alone.
  - Each one compares two vault-local strings: `state.now`, `due` and a commitment's `from`/`until`. None of them takes the date out of a UTC instant. I did not check each one further.
- **The engine hand-back about `message_day`'s UTC day** is accurate, and it is out of scope here. The doc comment at `rules.rs:315-316` already says "as a UTC day". It needs its own ruling.

## Tests

- **`ui_settings::the_period_end_is_said_on_the_local_day`** fails against the old body:
  - the old body lacks `KnowluFmt.parse(stamp)`;
  - it contains `.slice(`.
  - `js()` strips comments, so the new comment in `periodEnd` cannot satisfy or break the pin.
- **The t16 fixture check** (`t16.py:270`: `"Sep 24" in member`) is the behaviour test. With the slice gone and the data at `T00:00:00Z`, it reads "Sep 23" west of UTC. That is the failure the author reports seeing, and the `T18:00:00Z` data closes it.
- **Envelopes.** Each changed envelope matches what its script's `make()` now produces:
  - t16 from `ACCOUNT_MEMBER`;
  - t18 and t19 from `t16.ACCOUNT_MEMBER` via `common`.
  - The `plan: "monthly"` to `"four_weekly"` change is the earlier stale value catching up with `t16.ACCOUNT_MEMBER`.
  - No check in t17-t20 tests the plan word or the period day (searched for `Through`, `Sep 2x` and `onthly`).

## Gates

- **LF:** 0 CR bytes in the diff, and `git ls-files --eol` shows `i/lf w/lf` for the changed files.
- **Contract list:** no file on it is touched.
- **Fixtures and references:** nothing under `engine/tests/fixtures/` changed, and no frozen or `surface-today-*` reference was touched.
- **Single-user assumptions:** none. The test data is invented (`acct_f1x7ure01`, `student@example.edu`).
- **Privacy and telemetry:** no new data class.
- **Engine and app invariants:** no engine change and no Rust app-source change.

## Findings

### M1 (minor): the t20 envelopes built from `t16.ACCOUNT_MEMBER` are now stale

- **Where:** these three envelopes still hold `"current_period_end": "2026-09-24T00:00:00Z"`:
  - `scripts/ui-fixture/envelopes/t20-report-answers.json:5`
  - `scripts/ui-fixture/envelopes/t20-report-failed-answers.json:5`
  - `scripts/ui-fixture/envelopes/t20-reconsent-answers.json:10`
- **Why they are stale:** `t20.py:85/87/91` (`make()`) builds all three from `t16.ACCOUNT_MEMBER`, which now says `T18:00:00Z`.
- **Why the author's reason does not hold for t20:** the stated reason for skipping it was "rebuilding t17 needs an engine build". That is true of t17 but not of t20, whose `make()` runs no engine. The author's own reason for rebuilding t18 and t19 applies to t20 as well: envelopes that no longer match their script.
- **Failure scenario:**
  - The next person to run `t20.py --make` for an unrelated reason gets an unexplained three-line diff in their PR.
  - Until then, the t20 report sheet shows the period end as "Sep 23" in US time zones, where t16 says Sep 24, with no check failing.
- **Fix:** run `python scripts/ui-fixture/checks/t20.py --make` and commit the regenerated `t20-report-answers.json`, `t20-report-failed-answers.json` and `t20-reconsent-answers.json`. The diff should be only the three `current_period_end` lines; anything more means something else is stale, and the commit should say so.
- **Optional, t17:** `t17-setup-answers.json:5` and `t17-sources-answers.json:5` are stale the same way. `t17.py:168` copies `account_status` from the t16-settings envelope at make time. Run `t17.py --make --no-build` if an engine is already in `target/debug`; otherwise say in the PR that t17 is left stale.

### M2 (minor): the comment's "every US time zone" claim is slightly wrong

- **Where:** `scripts/ui-fixture/checks/t16.py:66`
- **Problem:** the comment says 18:00 UTC is Sep 24 "in every US time zone". Guam and the Northern Marianas (UTC+10) are US time zones, and there 18:00 UTC on Sep 24 is 04:00 on Sep 25.
- **Failure scenario:** the comment states a guarantee the data does not give. Anyone running the check on a machine set to UTC+6 or further east sees "Thu Sep 25" and a failed check the comment says cannot happen.
- **Fix:** reword the comment, with no data change and no rebuild: `# the period's end is an instant said on the local day: 18:00 UTC is still Sep 24 from UTC-12 to UTC+5 (every US mainland, Alaska and Hawaii zone), so the check's "Sep 24" holds there`.

## Not findings

- The new behaviour on screen is "Through Wed Sep 23" for a period ending at `2026-09-24T00:00:00Z`, seen from Central time. That is the intended result: access ends at 19:00 on the 23rd, local time.
- A space-separated Postgres text timestamp such as `2026-09-24 00:00:00+00` would now show nothing where it used to show the UTC date. However, PostgREST returns ISO `T…+00:00`, which `INSTANT` accepts, and nothing in `account.rs` reformats the value.
