PASS

# Review: docs/v042-handoff-after-smalls (HANDOFF's v0.4.2 state, the cloud README's Testing block, one dated line in the v0.4.0 UI note)

**Diff:** `git diff origin/main...HEAD` (base `64e6b302`), three commits: `2c935ebc`, `8cfe9d8e`, `4cb00721`. Docs only.
**Reviewer:** `reviewer` (Opus 5.5). Verdict: PASS, with four minor fixes (PASS_WITH_FIXES). Nothing important.

## Gates

- No contract-list file and nothing under `engine/tests/fixtures/` in the diff. The three files: `HANDOFF.md`, `cloud/supabase/README.md`, `docs/specs/2026-11-17-v0.4.0-new-ui-design.md`.
- LF: 0 CR bytes in each of the three files; `git diff --check origin/main...HEAD` is clean.
- No single-user assumption added. No token, id, promotion code or personal detail. Only names HANDOFF already uses (Quinn, the repo slug). SHAs and PR numbers only.
- No rule changed. No design text changed: §3's order and the RESUME line are untouched. The §4 `authGetUser` row's third column is rewritten from an open problem into a record of what was done. That is a status row, and its new sentence matches `_shared/db.ts:115-194` on main.
- No tests were added. None were needed for a docs-only change.

## What I checked, and how

I used `git log`, `git show` and `git diff` against `origin/main` and the remote branches. I did not use `gh`, because my Bash is limited to git, so the claims that rest only on PR comments are listed under "Not verified by me".

- **Merges and dates:** the first-parent merges after `d550ea45` are #95, #96, #97, #99, #100 and #101 (12-01 UTC), then #102, #103, #104, #106, #107, #108, #109, #110 and #111 (12-02 UTC; 19:43 to 20:43 -05:00 on 12-01). This matches the block, and the "dates are UTC" note makes it right. The newest tag is `v0.4.1`.
- **Each PR's description** was checked against its commits and files:
  - #95 is `docs/reference/incident-plan.md`.
  - #96 is `db.ts`: a 503 is `AUTH_UNAVAILABLE`, and signed out needs one of six codes, with a 400 only on `bad_jwt`.
  - #97 is `http.ts`, which now logs `e.name`, plus the billing functions.
  - #99 is the closed list, which holds tasks only with title and class, and the class page's done list.
  - #100 covers S-01, S-03, S-04, H-17 and fmt.js. S-05 is `app/tests/ui_calendar.rs` and the t05 fixture only, so "tests only" is true.
  - #101 is `open_folder.rs`.
  - #102, #103, #104 and #106 are each a spec and its reports, with no code.
  - #107 changed six handlers: telemetry, issues, billing-checkout, events, judge-rules and gmail-read. These are exactly the six functions the block says were redeployed.
  - #108 is a Cargo.toml space and a docs rewrap.
  - #109 is the FAQ line in `site/index.html`, plus `engine/tests/site.rs`.
  - #110 is `cloudmodel.rs` and `enrich.rs`.
  - #111 is KnowluFmt in 12-hour form and the t20 re-consent envelope.
- **"All 27 functions at `3c7d6131`":** `cloud/supabase/functions/` at `3c7d6131` holds 27 directories besides `_shared`. `3c7d6131` is #97's merge, and #96 is below it. `fd42a96d` is #109's merge, and #107 and #108 are below it.
- **"No PR edits a file CLAUDE.md's contract list names":** I checked `git diff --name-only d550ea45 origin/main` and found no contract-list file. The author's note says #107 touched `_shared/entitlement.ts` and `sync-push/handler.ts`, but `git diff 9bd686f5^1 9bd686f5` does not show them. They are #96's. Either way they are TypeScript files, not on the list, so the sentence holds.
- **Open PRs:**
  - #105's branch `origin/docs/v042-terms-reacceptance` carries `2026-12-01-c1-rereview.md`, whose line 1 is FAIL. Its spec's §5 lists N1 as question 6, applied as worded and not reviewed again.
  - #98's branch `origin/tooling/agent-models-lowest-cost` is unmerged.
- **Follow-ups (a) to (f):**
  - (a) is right: `app/src/account.rs:2303` maps every 503 to "Google sign-in is not available right now".
  - (b) is right: `app/tests/account.rs:2214` pins one `"explorer.exe"`, and the tray spawns it at `tray.rs:125`. The tray review (`2026-12-01-v042-tray-open-folder-review.md:19-22`) places that test file under the entitlement tests.
  - (d) is right: `app/tests/commands.rs:703` has a 150 ms floor, and the waits of 123.7 and 136.6 ms are in `2026-12-01-v042-open-folder-rereview.md:62`.
  - (e) is right: `ci.yml` has no `ui-fixture` step.
  - (f) is right while a profile's `autostart` is on, which is the default (`state.rs:30`); `main.rs:233-245` then enables it on every launch.
  - (c): see M1.
- **README:** the four commands match `ci.yml:155`, `:158`, `:172` and `:178` byte for byte, flags and the `**/*.ts` glob included. Nothing else in the file changed.
- **The UI note's line:** the line is right. #99 kept the 7-day window (`closed_this_week`, still "last 7 days"), so "Tasks 'Done' past seven days" is still cut. #101 shipped Open folder only, so Export, Add a source and Sign in again are still cut.

## Findings

### M1 (minor): (c) names a branch that exists only on this machine and has no commits
- **Where:** `HANDOFF.md:44`, "in flight on `fix/v042-utc-day-slices` (no PR yet)", under the heading "Follow-ups found, not started" (`:41`).
- **Problem:** `fix/v042-utc-day-slices` is a local branch at `64e6b302`, which is origin/main itself. It has no commits of its own and no `origin/` counterpart. HANDOFF is read from other checkouts and later sessions, and the item calls the work "in flight" under a "not started" heading.
- **Failure scenario:** the next session reads "in flight on `fix/v042-utc-day-slices`", runs `git fetch` and finds no such branch. It cannot tell whether the fix was lost or never started. It may also skip (c) as owned when nothing is committed.
- **Fix:** replace "in flight on `fix/v042-utc-day-slices` (no PR yet)" with "being fixed in a local worktree (`fix/v042-utc-day-slices`, not pushed; no commits or PR as of `64e6b302`)".

### M2 (minor): the block's item ids have no pointer to where they are defined
- **Where:** `HANDOFF.md:23-31`. The ids are C14, H-11, S-01 to S-05, H-12 to H-17, F-19, F-24, C28 and BR-04, and C21 at `:48`.
- **Problem:** these are the roadmap's v0.4.2 ids (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:607` and `:1187-1200`). The new block never says so, and the roadmap is first named about 150 lines further down.
- **Failure scenario:** a reader meets "(S-02, H-13, F-19)" with no key and has to grep the repository to learn what was closed.
- **Fix:** at the end of the first sentence of `:23`, after "dates are UTC;", add "the ids are the roadmap's (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md`, its v0.4.2 row and table);".

### M3 (minor): the block does not say what still stands between main and the v0.4.2 tag
- **Where:** `HANDOFF.md:32-33` (the "Open PRs" bullet).
- **Problem:** the roadmap's v0.4.2 row (`:607`) holds the small items, which are all merged, plus two Contract pieces: B2 (P-1, X-1, H-08, C17, C18, C21, C3, C4, M-02's wording, SA-05) and C1. "First in v0.4.2" adds the guard, rejoin and the site environment. The block names each of these somewhere, but only as open PRs or as follow-up (g). It never says that they are what the tag waits on.
- **Failure scenario:** a reader asks "can v0.4.2 be tagged?" The block lists merges and follow-ups and gives no direct answer. C3 and C4 (the retention jobs) and SA-05 appear nowhere in it.
- **Fix:** add one bullet after "Open PRs": "**Left before the tag:** the privacy bump B2 (the roadmap's P-1, X-1, H-08, C17, C18, C21, C3, C4, M-02's wording and SA-05; spec #103, plan waits for Quinn) and terms re-acceptance C1 (#105), which ride one release (roadmap 5.8), plus the first-in-v0.4.2 items (a), (b) and (d) below, whose code waits for Quinn's answers."

### M4 (minor): the README's last command does not parse in Windows PowerShell 5.1
- **Where:** `cloud/supabase/README.md:211` and `:215`. The block is fenced as `powershell`, and `:215` chains with `&&`.
- **Problem:** `&&` works in pwsh 7 and bash (CI runs pwsh, per `ci.yml:174-175`), but Windows PowerShell 5.1 rejects it with a parser error. Copying CI exactly is right, so the fix is a note, not a different command.
- **Failure scenario:** a developer pastes the block into the default Windows PowerShell 5.1. The first three commands run, and the fourth fails with "The token '&&' is not a valid statement separator".
- **Fix:** change the comment on `:211` to "# the four steps of the `cloud` job in .github/workflows/ci.yml, from the repository root (pwsh 7 or bash: Windows PowerShell 5.1 has no `&&`)".

## Not verified by me (gh is outside this reviewer's Bash)

- Whether #98 and #105 are still open on GitHub. I confirmed only that both branches are unmerged.
- The staging deploys (27 functions at `3c7d6131`, six at `fd42a96d`) and the smokes, which are recorded as comments on #96, #97 and #107.
- The live check, which is recorded as comments on #99, #100 and #101.
- #111's body, which the block says states that 12-hour times were not seen live.
- That each PR's body names its review reports. Every PR's diff does carry its review reports under `docs/reports/`.

The commits and files are consistent with every one of these claims. "Production holds none of them" rests, as the author says, on the PR comments and on the last recorded production deploy (2026-11-30, `HANDOFF.md:165-167`).
