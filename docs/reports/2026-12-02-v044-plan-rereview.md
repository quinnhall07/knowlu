PASS

# v0.4.4 plan re-review, round 2 of 2

**Document:** `docs/plans/2026-12-02-v044-sources-in-the-console-plan.md`, draft r2 (untracked), on `docs/v044-plan` at
`84b60c85`.
**Round 1:** `docs/reports/2026-12-02-v044-plan-review.md` (FAIL: I1 to I3, M1 to M7).
**Reviewer:** `reviewer` (Opus 5.5), spec/plan mode. Nothing was edited except this new report.
**Verdict:** PASS. All ten round-1 findings are closed. Round 2 finds no Critical or Important issue. It finds six
Minor ones. Each has a fix of a line or two, and the controller can apply them without a third round. Nothing new
needs Quinn: the plan's own §11 Q1 and Q2 are the only open questions for Quinn, and both are worded correctly.

## Round 1, closed

| Finding | Closed by | Checked against |
|---|---|---|
| I1 the session read misses the store | P7 names `coursework.rs:1923`; T4b moves it to `resolve_with(vault, store)`; T7's Add uses `resolve_with` with the store it is given; T5 proves the account path through the recording seam | `coursework.rs:1923` is `match (fetchers, crate::cloudmodel::resolve(vault).ok())`; `cloudmodel.rs:138-168`; `wincred::read_credential` has no other caller in `engine/src` or `app/src` beyond the ones T4b, T6 and T8 move |
| I2 step 2 cannot fail | Step 2 counts exactly one password field in `sources.js`, matches the id whole and bans script-typed fields; T9a writes the field as markup | `ui_shell.rs:809-824`, `ui_wizard.rs:500-516`; `sources.js` holds no `.type = ` or `setAttribute("type"` today. See N4 for a gap the count leaves |
| I3 parked work on the critical path | R0 (docs only, wave 0); T10c is off the proof's path and carries T16 under the M-03 plan's own builder | `v043-shown-design.md:405`, `:417-419`; M-03 plan `:8`, `:107`; `HANDOFF.md:37-38`. See N1 and N2 for what R0 still leaves |
| M1 | T6 names its two `app/tests/onboarding.rs` tests; T10b moves to wave 3 after T6 | `onboarding.rs:250`, `:408`, `:1001`, `:1386` |
| M2 | §9 item 3 adds `privacy.html:227`; item 16 adds constraint 4 | `privacy.html:227`; roadmap `:521-525` |
| M3 | T11 rewords `app.md:230-236`, `:278`, `engine-commands.md:55`, `:128` | each line read |
| M4 | T2b fixes the API (about 25 lines, under the 40-line limit) | - |
| M5 | `status` sorts the other computers; a T5 test asserts that the note and journal carry no target, username or site error text | spec `:604` |
| M6 | One slot by hand, automatic slots off, three refused zyBooks sign-ins and one VHL in all | C17's own rule |
| M7 | T0 states the one exception and its reason | CLAUDE.md `:136` |

## What holds (not reopened)

- **The steers.** No task edits `site/terms.html`, `site/privacy.html` or `PRIVACY_VERSION`. No task waits on a
  signature, an account count, a notice period or a wording. §8 has three of Quinn's steps: the contract-list edit
  (Quinn's word given, Q1), the required check and the tag. None of them moves money or touches production.
- **Quinn's answers.** Q1 to Q9 are applied as answered. None is asked again. Q9 ("write Draft C now") was overtaken by
  the second steer, and the plan follows the steer, as the dispatch reads it.
- **Credentials.** D3.3's guard covers Sign in again, Add on an existing block, and both kinds of delete. New-block Add,
  `store_credentials` and `retarget_credentials` write only derived targets. `sources_status` uses `exists`. No secret
  goes anywhere except the store and the vendor.
- **No single-user assumption.** Nothing in the plan names a person's vault, machine, account or credential. A grep for
  machine names, user paths and the dev targets finds nothing.
- **Waves.** In every wave, the parallel tasks edit disjoint files. I traced T0 to T10c through §2's file-order list.
- **Roles.** Every role matches the dispatch's map. P11's three extra `implementer`-at-high tasks (T2b, T3, T6) each
  touch where a password goes or is saved. Nothing delegated runs on Fable.

## Cites spot-checked (34, against this worktree)

All of these hold:
- `coursework.rs:134`, `:664`, `:846`, `:945`, `:1025`, `:1078`, `:1394`, `:1415`, `:1425`, `:1460`, `:1467`, `:1718`,
  `:1848`, `:1923`, `:1936`, `:1979`, `:3295`, `:3322`, `:3378`, `:3389` and `:3654`;
  `:795`/`:1096`/`:1664` (VHL's default base).
- `cloudmodel.rs:78`, `:116`, `:138-160`, `:164`, `:285`.
- `zybooks.rs:668-672` and `:1277-1289`; `vhl.rs:509-512`; `journal.rs:74-82`; `source_issues.rs:22`; `wincred.rs:108-110`
  and `:158-164`.
- `onboarding.rs:32`, `:63`, `:94-103`, `:1000`, `:1001`, `:1020`, `:1028`, `:1031`; `app/tests/onboarding.rs:250`,
  `:408`, `:1386`.
- `scheduler.rs:58`, `:203`, `:209`, `:213`; `updates.rs:110-124`; `profiles.rs:18`; `tray.rs:21`; `commands.rs:408`,
  `:540`, `:546`, `:705`; `report.rs:181-192`; `state.rs:288`; `build.rs:15-21`, `:70-74`; `account.rs:1120`, `:1133`.
- `ui_shell.rs:300`, `:809-824`; `ui_wizard.rs:500-516`; `handler_lists.rs:10-29`; `bundle_config.rs:91`, `:118-138`;
  `entitlement_gate.rs:313-359` (`:331`); `workflows.rs:207`, `:295`; `registrar.rs:40`; `week.rs:117`, `:136`, `:169`;
  `scheduler.rs:348-353`.
- `wizard.js:80-82`; `settings.css:23`; `classes.css:160`; `mail.css:7-8`; `sources.js:76`; `class.js:77-80`.
- `privacy.html:64`, `:65`, `:80`, `:84`, `:217`, `:227`; `terms.html:64`, `:69`, `:74`, `:75`, `:148`; `VISION.md:150`;
  CLAUDE.md `:104`, `:107`, `:136-138`.
- The spec at `:327-328`, `:585-604`, `:968-972`, `:1140-1210`, `:1246-1249`, `:1427-1438`, `:1550-1631`.
- `v043-shown-design.md:393-420`; M-03 plan `:8`, `:100-107`; roadmap `:512-527`, `:550-566`, `:607-608`,
  `:1110`, `:1182-1198`.

**One cite holds only in part.** `scheduler.rs:52` is the `lock` helper, not the flag. The flag is at `:58`. T7 cites
both, so this is harmless.

**`origin/main` drift, re-run** (`git diff --stat 84b60c85 origin/main`, 37 files): no file under `app/`, `engine/` or
`site/` changed. Nor did `HANDOFF.md`, the v0.4.3 note, the M-03 plan or this spec. CLAUDE.md's change is the
model map (#98). The roadmap's hunks (`:174`, `:252`, `:608`, `:635`, `:1114` and later) move none of the plan's cited
roadmap lines. See N2 on `HANDOFF.md`.

## Findings

All six are Minor.

**N1. The proof's path still waits for v0.4.2's tag, through T9.**
- *Where:* §2, wave 5 ("T9b step 1 and T9a: v0.4.3's T13 and T4 on `main`"); §2's "longest chain", which puts the T9
  pages "beside it"; P15.
- *Conflicts with:* `docs/specs/2026-12-01-v043-shown-design.md:395-398`. v0.4.3's T4 and T13 are "built and reviewed
  now … then held until v0.4.2 is tagged" (constraint 2). So they reach `main` only after v0.4.2 tags. T11 and the live
  proof wait for the T9 branch (§2, wave 7). That means the proof waits for v0.4.2's tag, behind the three "First in
  v0.4.2" items and Quinn's tag word. The plan's chain does not show this.
- *Failure scenario:* v0.4.2's three items run into the second week of December. T9a cannot start, so T9b step 2, T11
  and the live proof slip past finals. Steps 3 and 4 then fall to spring, although every v0.4.4 engine and app task
  was ready weeks earlier.
- *Fix:* T9b step 1 and T9a branch from the reviewed v0.4.3 branches that carry T13 and T4 (`feat/v043-records-settings`
  and the others). They rebase onto `main` when those branches land, and the proof runs on that stack. If the
  controller prefers to keep "on `main`", §2's chain and P15 should say instead that the proof waits for v0.4.2's tag.

**N2. R0 leaves three records of the old gates, and the Google wording that B2 carries.**
- *Where:* R0; P1; §9.
- *Conflicts with:* CLAUDE.md names the roadmap as the release order. Its table still makes v0.4.3 depend on "draft A
  signed for the Mac riders" (`:608`). It still puts B2 and C1 in v0.4.2 (`:607`, §5.8 `:1182-1198`). Separately, B2
  carries the Google Limited Use wording. Google reviews that wording on the live page, and the roadmap times the
  Calendar-permission submission "at v0.4.2's tag" (`:1110`). That submission is a default condition of v0.5.0. B2
  also carries code: C3 and C4 (the retention jobs) and two migrations.
- *Also:* P1 and R0 assume `origin/main`'s `HANDOFF.md` may already record Draft D's signature. It does not, because
  `HANDOFF.md` is unchanged since `84b60c85`. So R0's "if a record already says the same, leave it" will find nothing.
- *Failure scenario 1:* `integrator`, or a later session sequencing tags, reads the roadmap row. It holds v0.4.3 for
  Draft A, which undoes R0.
- *Failure scenario 2:* the pass before the pilot treats B2 as wording alone. The Google submission is first prepared
  then, and Google's up-to-ten-business-day review lands on v0.5.0's critical path.
- *Fix:*
  - R0's commit also adds one line under the roadmap's v0.4.2 and v0.4.3 rows, or under §5.8: these gates are lifted
    by Quinn's steers of 2026-12-02.
  - §9 gains one item: B2, when it is picked up, also carries the Google verification wording, whose live page gates
    the Calendar submission (roadmap `:1110`). It also carries C3 and C4, which are code, so that pass starts early
    enough for Google's review.
  - P1's sentence about `HANDOFF.md` says that `origin/main`'s copy still calls Draft D unsigned.
  - No question goes to Quinn: this records the consequences of the steer and asks nothing.

**N3. T4a does not pin the error shape that P10 and T5 need.**
- *Where:* T4a ("One error type exists on every system …"), P9 (which moves `Credential` and `Secret` but not
  `CredError`), P10, and T5's tests.
- *The miss:* P10 splits `NotFound` by its code: 1168 counts as `NoLogin`, and any other code as `Failed`. T5's
  account-path test needs a fake store that answers "not found, 1168". Today the code lives in
  `CredError::NotFound { target, code }` (`wincred.rs:108-110`). T4a's row does not say that the cross-platform error
  type keeps that variant and its code, or that a test can construct it.
- *Failure scenario:* `contract-engineer` makes the new type carry a message and a kind, which satisfies "every message
  … byte for byte". T5 must then parse "(error 1168)" out of `Display` text, or edit `credstore.rs`, which is on the
  list and outside T5's row. Editing it hits stop 11 and sends the work back to wave 1.
- *Fix:* T4a's row says that the store's error keeps `NotFound { target, code }` and `Blob` as today, adds the distinct
  no-store kind, and is public, so tests outside the crate can build any variant.

**N4. Step 2's count sees only the guard's five spellings.**
- *Where:* T9b step 2 ("the guard's password patterns (`:816`) occur exactly once").
- *The miss:* the patterns are `type="password"`, its escaped form, `type = "password"`, `.type = 'password'` and
  `type: "password"`. `sources.js` builds markup in both single- and double-quoted JS strings (for example `">Connect</button>"`,
  `:62`). A field written `"<input type='password' id='src-pw'>"` or `type=password` matches none of the patterns. It
  is not counted, not allow-listed and not refused.
- *Failure scenario:* a second password field in that spelling ships in the panel. Both the widened guard and the count
  stay green, and Q3's "Settings' one" is broken unseen. This weakness exists elsewhere today. Here it is the step that
  claims "no password field is built any other way" (spec `:1248`).
- *Fix:* in `sources.js`, the count also matches `type='password'` and an unquoted `type=password`, case-insensitively.
  The failing cases in step 2's "Test first" gain one with single quotes.

**N5. §9 misses one published sentence.**
- *Where:* §9, published pages.
- *The miss:* `site/privacy.html:106`. An issue report carries "your Windows build". T10b changes `report.rs`'s
  `os_build` (`:181-192`) to report the system's name off Windows. This is the same kind of change as §9 item 5: true on
  Windows, and different on a Mac that does not ship yet.
- *Failure scenario:* the pass before the pilot reads §9 as complete. When the Mac ships, the page still says "Windows
  build" for a report that carries something else.
- *Fix:* add the line to §9, beside item 5.

**N6. Three rows have no contract-list status, and two have no test line.**
- *Where:* T9b step 2 ("Files. `app/tests/ui_shell.rs` (the guard only)"), T11 and R0.
- *The miss:* the dispatch asks every task to name its contract-list status and its test first. None of these files is
  on the list. T11 and R0 are documents with no test.
- *Failure scenario:* a hook or reviewer that reads the rows mechanically flags three tasks as unclassified.
- *Fix:* add "None on the list" to each of the three rows. T11 and R0 also get "No test: documents only".

## Not findings

- **C17 and the spec.** The spec's item 17 saves the wrong password under "a scratch profile's" target. C17 uses a
  target that is not a profile's. The plan's choice is the safer one, and it tests the same thing.
- **P10** narrows the spec's `NotFound`. Round 1 accepted it, and it is not reopened.
- **`app/tests/week.rs:104`** seeds a made-up `C:\nowhere\knowlu-engine.exe`, and T10b's "stay" list omits it. It
  fails the same way on both systems, so it needs no edit.
- **`app/src/sources.rs` orchestrates** (it reads the config, applies the guard, takes the hold and writes the login),
  but computes no read model. `commands.rs` is not touched. That is what D3 places there.

## For Quinn

Nothing new. The plan's §11 holds the only two open questions. Both are product or rule questions, not wording, and
each carries a recommendation that this review endorses:
1. **Disconnect for zyBooks and VHL.** Recommended: not in v0.4.4. Give it its own short design note next, and keep it
   on §9's list.
2. **CLAUDE.md `:104` and `:107`.** Recommended: yes. Reword both in the lane PR's last commit, shown in the diff.
