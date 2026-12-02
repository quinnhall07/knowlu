FAIL

Dispatch verdict: **PASS WITH FIXES.** Round 1 of 2, spec/plan mode. The plan can be executed once the three
Important findings below are fixed. None of them needs new design or a new question for Quinn.

# Review: the way back after a membership ends, build plan (r1)

- **Document:** `docs/plans/2026-12-02-rejoin-after-membership-ends-plan.md` (untracked, worktree `v042-rejoin-note`,
  branch `docs/v042-rejoin-plan`, base `origin/main` at `3efddada`).
- **Read against:** the design note `docs/specs/2026-12-01-rejoin-after-membership-ends-design.md`, including its
  uncommitted answer lines `:596`, `:605`, `:616` and `:634`. Also the money-back amendment draft
  (`.claude/worktrees/v042-money-back/docs/specs/2026-12-02-amendment-draft-money-back-first-charge.md`, r0,
  unsigned), which now exists. Also the C1 note (worktree `v042-c1-spec`), the B2 and guard notes (on `main`), the
  agent definitions and the code.
- **Reviewer:** Opus 5.5, high.

## What holds

- **Quinn's answers are applied as given.**
  - Answer 1 (no queue): T1 and T2 wait for neither B2 nor C1. Stop condition 4 covers the opener changing.
  - Answer 2 (the guard first): this is gate G, a step (§0 step 7, §4 "G and M", ledger row G). Stop conditions 8
    and 9 cover the guard missing production.
  - Answer 4: the controller's reading is labelled as a reading (`:166-168`), and the fallback stays the default.
  - None of the four is asked again (§10, `:699`).
- **Question 3 is replaced by the ruling, not by an exception.** D3 says the standing exception is not taken. The
  plan applies Quinn's own words, "the first yearly charge an account ever makes", and not the dispatch's summary.
  Its point at `:101-113`, that an account which has only ever paid every 4 weeks makes its first yearly charge when
  it returns, matches the amendment draft's P12a (d). The dispatch's line "a returning account's yearly charge is not
  a first yearly charge" is too broad, and the plan is right to narrow it.
- **The money-back dependency is named, and the sentence is not written here.** D2 keeps every money word out of
  `rejoin.js` (a pin in `the_row_holds_no_price`), so the amendment's sentence reaches this section through a
  billing deploy, with no app release. The amendment's §3 says the same ("The app's strings: none").
- **Fidelity.**
  - All ten `membership.rs` tests and all fifteen `ui_rejoin.rs` pins carry the note's names.
  - Each step has a ledger row that ties it to R1 to R11, a section of the note, or A1 to A4.
  - The steps the plan adds (S0, S3, S5, S5b, P and gate M) each trace to the note's U1 or U2, or to the ruling.
- **Contract list.**
  - T1 says it calls `account.rs` unchanged. `git diff --name-only d550ea45 HEAD -- app/src/account.rs` is empty.
  - T2 touches no contract-list file.
  - `credman_lock.rs`, `handler_lists.rs` and `ui_settings.rs` are not on the list.
  - No engine file and no fixture is in any task.
- **Agent roles match the 2026-12-02 map.**
  - `test-writer`, `console-ui`, `reviewer` and `integrator`: Opus high.
  - `contract-reviewer` and `contract-engineer`: Opus xhigh.
  - `docs-keeper`: Sonnet high.
  - `implementer` runs at high, not the note's medium (D1). The map's own exception allows that, because a slip here
    opens checkout on the wrong account.
  - Nothing delegated runs on Fable.
- **Files are disjoint.** T1 and T2 share no file. The collisions with C1 (its T1 and T5 edit `membership.rs` and the
  R7 sentence if C1 lands second; its T4 edits `kit.js`) and with F-24 (merged) are named.
- **The steps that wait for Quinn are marked:** P, the tag, the guard's production deploy and every step of the
  money-back change.

## Cites spot-checked (45, all hold)

- **`app/src/account.rs`:**
  - `:15-19`, `:24`, `:32`, `:71`, `:129`, `:175`, `:202` (inside `post_json_within`, which `refresh_within` uses);
  - `:516`, `:591` (`now_unix`, private), `:643-669`, `:855`, `:924`, `:954`, `:976`, `:985-1001`, `:1175-1178`;
  - `:1302`, `:1321`, `:1340-1350`, `:1368` (`NO_SESSION`, private), `:1508-1514`, `:1526`, `:1548-1553`;
  - `:1602-1605`, `:1673-1686`, `:2225-2234`.
- **Other app source:** `telemetry.rs:334`; `scheduler.rs:57`, `:291-299`, `:564-566`, `:573-578`, `:719-723`;
  `engine/src/schedule.rs:8-9` (`Copy`, `PartialEq`); `mail/live.rs:117-122`; `lib.rs:13-15`.
- **Static files:** `settings.js:5-10`, `:21`, `:24`, `:52`, `:57`, `:63-71`, `:126`, `:137`, `:160-175`, `:178-190`,
  `:521-522`, `:528-533`, `:543-549`, `:575`, `:594-606`; `kit.js:53-57`; `index.html:45-56`; `account.js:25-26`,
  `:207-208`, `:219`, `:235-240`; `wizard.js:33`, `:223-224`; `reconsent.js:11`.
- **App tests:** `ui_settings.rs:47`, `:53-54`, `:98-110`, `:116-123`, `:161`; `ui_plans.rs:142-150`, `:200-210`;
  `handler_lists.rs:129-140`; `credman_lock.rs:2`; `app/tests/account.rs:12`, `:199-204`, `:720-757`,
  `:1572-1574`, `:2464-2498`.
- **Cloud:** `billing-checkout/handler.ts:270`, `:309`, `:311-318`; `billing-checkout/handler_test.ts:304`, `:325`,
  `:688`; `price_catalog.ts:111-114`, `:253-258`; `price_catalog_test.ts:171`, `:180`; `stripe-webhook/handler.ts:204`;
  `stripe-webhook/handler_test.ts:1073`, `:1100`; `cloud/supabase/README.md:191-205`.
- **Site, design documents and records:**
  - `site/terms.html:97`; `engine/tests/site.rs:935`;
  - the cloud design `:1095-1098`; `VISION.md:154-155`, `:181-189`;
  - `HANDOFF.md:23`, `:126-128`, `:138`, `:145-146`, `:173-174`;
  - the B2 note `:562-579`; the guard note `:603-613`, `:911-917`;
  - `release.yml:285-298`; `docs/reference/app.md:7-10` (73 / 30 / 92).

## Answers to the plan's §9 (the plan asks the reviewer)

- **U2: `app/tests/membership.rs` is not one of the contract list's "entitlement tests".**
  - `contract-engineer.md:5-8` names the list's tests beside the modules they guard: `entitle.rs` and "the
    oracle, sync, entitlement and frozen-fixture tests".
  - The entitlement test is `engine/tests/entitlement_gate.rs`, and this plan does not touch it.
  - Stop condition 3 does not apply. A different `test-writer` rule does apply; see I1.
- **U4: built as R5 decides.**
  - R5 says the cached answer "stands in only when the refresh failed after the token was read" (the note `:163`).
  - A 401 from `/entitlement` right after a token was read or refreshed is rare, and a press still stops visibly at
    R7 or at checkout. No change.
- **U5: settled.** `release.yml:285-298` deploys `site/`, with `site/releases/` (the installer and `latest.json`), in
  one step. The billing functions are a separate step that comes later (B2 D12, `:562-568`). Answer 2's
  consequence (`:89-93`) holds.

## Findings

### Important

**I1. T1's tests write real credentials, and the plan has no step for `contract-engineer`'s sign-off.**
- **Where:** plan §4 T1, "The tests, written first" (`:337-364`), and "Who runs what" (`:26-32`).
- **Conflicts with:** `.claude/agents/test-writer.md:21`: "A test that touches the real Credential Manager needs
  contract-engineer's sign-off first (stop and hand back, naming the test)." Every T1 test that uses the
  `console_vault` shape saves a session through `save_session` (`app/tests/account.rs:2475-2498`). Several of them
  write one: `the_commands_use_the_vaults_session_never_the_pending_one`, `checkout_*`, `refresh_*` and
  `a_refusal_is_the_servers_sentence`.
- **Failure scenario:**
  1. `test-writer` is dispatched for T1 as written. It reaches the first credential-writing test and stops by its
     own rule.
  2. T1 stalls with no step to unblock it. T2 has meanwhile gone red-then-green on its own branch, and CR waits on
     a T1 that cannot proceed.
  3. If the main session tries to recover by telling `test-writer` to carry on, a credential-touching test lands
     without the sign-off the agent definition requires.
- **Fix:** add a step T1a before the tests are written. `contract-engineer` (Opus 5.5, xhigh) signs off the
  credential-touching tests, by name, and the copied helpers (`ApiBase`, `console_vault`, `closed_loopback_base`),
  or writes those tests itself. Add a ledger row for it and list `contract-engineer` under "Who runs what". Answer
  U2 as above, so that stop condition 3 does not read as the only way `contract-engineer` comes in.

**I2. D3 states which terms govern a refund. That is the amendment's open question 4.**
- **Where:** plan §1, answer 3, D3 (`:146-149`): "A refund for a student who came back this way follows the cloud
  README's 'A refund by hand' (`:191-205`), under the terms published at the time of the charge."
- **Conflicts with:**
  - The dispatch: the dependency is named, not designed here, and there is no refund to honour by hand.
  - The amendment draft's question 4, which recommends "each charge keeps the guarantee of the terms **that account
    held** on the day of the charge". Its §3 adds the matching README check ("the account must have held the new
    terms version on the day of the charge; if it did not, the old rule applies") and its §5 item 6.
  - "Published" and "held" differ for as long as C1's acceptance window lasts.
- **Failure scenario:**
  1. The new terms are published at the v0.4.2 tag. A returning account that paid yearly before has not yet
     accepted them inside C1's 14-day window.
  2. It returns on Yearly through this section and asks for its money back on day 10.
  3. An operator who follows this plan's D3 applies the published (new) terms and refuses, because the charge is
     not the account's first. Under the amendment's recommended rule, the account still held the old terms, which
     cover "a yearly charge, the first one or any renewal". The refund is owed.
  4. The plan has stated a money rule that the signed amendment may contradict.
- **Fix:** cut D3's last sentence after "Nothing here honours a refund by hand." Replace it with one line: which
  terms govern a refund is the money-back amendment's question 4 and its README check, not this plan's.

**I3. The production proof P can record consent to terms and privacy versions whose pages are not up yet.**
- **Where:** plan §6 P (`:600-623`), step 1: "a dev build of the merge commit at the compiled-in production
  defaults … Subscribe through the wizard". Also §4 P (`:513-516`).
- **Conflicts with:**
  - B2 D12 (`docs/specs/2026-12-01-v042-privacy-bump-b2-design.md:571-577`): after B2 merges, `main` "carries [B2
    DATE], and checkout would record a terms version nobody can read".
  - The privacy rule that a version never ships before a release deploys its page.
  - Facts: the wizard's sign-up records `TOS_VERSION` and `PRIVACY_VERSION` (`app/src/account.rs:24-25`), and so
    does `checkout_url_at` (`:1345`).
  - The account function accepts any date up to tomorrow (`cloud/supabase/functions/account/handler.ts:277-285`).
  - P runs "after gate G and before the tag", so it runs before the tag's site deploy publishes B2's pages.
- **Failure scenario:**
  1. B2 merges before this item (Answer 1 allows either order).
  2. This item's merge commit carries B2's two versions.
  3. P's wizard step writes `tos` and `privacy` consent rows on production at B2's date, before knowlu.com serves
     those pages.
  4. Step 7's Delete my data leaves consent rows with no account id on production (`HANDOFF.md:126-128`). The record
     then permanently shows acceptance of a version that nobody could read on that day.
- **Fix:** T0 (run again before P) compares the build's `TOS_VERSION` and `PRIVACY_VERSION` with the versions the
  live site publishes. If they differ, P runs on a build of the last commit before B2 that contains this item. If no
  such commit exists, P waits until after the tag's site deploy. Name this as a stop condition.

### Minor

**M1. The plan treats the amendment draft as absent. It now exists, and it settles most of U1.**
- **Where:** the plan's header "Not present when read" (`:21-24`), §1's table of places (`:124-139`), U1 (`:689`) and
  §10 question 1.
- **What the draft says:**
  - The catalog line becomes "30-day money-back guarantee on your account's first yearly charge". It states the
    rule, so it is true for both kinds of returning account. That closes the point at `:110-113`.
  - The change rides B2's one terms version, with the catalog words in B2's T2. Its deploy follows B2's order: the
    page at the tag, then the billing functions (§5 items 3 and 4).
  - Its §3 is the full inventory, and it holds places the plan's table lacks: `price_catalog.ts:45` and
    `HANDOFF.md:75, 98`.
  - Its §6 assigns the rejoin note's own edits (§1's illustration, R4's row, withdrawing question 3) to the note's
    planner, after signing.
- **Failure scenario:** a builder or Quinn reads the plan's table as the list of places. The change's author then
  works from two inventories that have already drifted apart. Separately, gate M's timing stays "unverified" even
  though the draft answers it: gate M is met exactly when the amendment rides B2 and B2 rides v0.4.2.
- **Fix:**
  - Replace the table with a pointer to the draft's §3 and §6.
  - Restate U1 from the draft's §5. It is still unsigned; Quinn's signature, and the draft's question 2, decide it.
  - Attribute the reading at `:101-108` to the draft's P12a (a) to (d), which are unsigned.
  - Narrow question 1 in §10 to the one case where it bites: the amendment misses B2.

**M2. Gate M's summary says "no later than this section", but the gate it defines allows a window when that is not
true.**
- **Where:** §0 step 7 (`:53`) against §4 "G and M" (`:508-510`).
- **The conflict:** the gate accepts the sentence arriving in "this tag's own billing-function deploy", which runs
  after the tag has already published the installer and `latest.json` (U5, now settled). For gate G the plan treats
  that same window as disqualifying (`:89-93`).
- **Failure scenario:** the tag publishes the site and the app. The updater installs the new build, and a returning
  student opens Settings before the billing deploy. They read "on each yearly charge" beside newly published terms
  that say first charge only.
- **Fix:** reword `:53` to match `:508-510`. Add one line on why the window is acceptable for M and not for G: the
  wizard and the sheet show the same line through the same window under B2's order, so this item adds no new
  exposure, whereas G's window opens a second-subscription path that only this item adds.

**M3. The merge order that keeps Answer 4's "the three" is detected, but no step makes it happen.**
- **Where:** T0.3 (`:263-264`) and stop condition 8 (`:647`).
- **The gap:** all three ride v0.4.2 only if the guard reaches production before B2 merges (`:84-93`). The plan
  reads that fact but gives no one the job of sequencing B2's merge.
- **Failure scenario:** B2's PR goes green and merges while the guard is still on staging. Under stop condition 8,
  this item then silently leaves v0.4.2, which is the opposite of "Just do the three", and Quinn never saw the
  trade.
- **Fix:** add one line to T0.3 telling the controller to hold B2's merge until the guard is in production, or to
  tell Quinn before B2 merges if the guard is not ready. This applies the existing default; it is not a new
  question.

**M4. The production reads in T0.3, gate G, gate M and P5 are not marked as needing Quinn to authorize the
connector.**
- **Where:** T0.3 and §4 "G and M" ("main session reads; nothing is written").
- **The gap:** production reads have so far been "read-only, on Quinn's word" (`HANDOFF.md:173`), through the
  `supabase-prod` connector after Quinn authorizes it in the browser.
- **Failure scenario:** at the gate, the main session finds the connector unauthorized. Without the step marked,
  the tag waits on an unplanned ask, or the deployed state is inferred from git instead of read.
- **Fix:** mark the gate reads as needing Quinn to authorize the connector, which is a read only, or name a read
  that does not need production access, such as the guard's deploy record.

## Cross-document note (not this plan's)

The amendment draft's §6, rejoin row, cites the note's question 3 at `:602-611` and R4's row at `:144`. The note's
new status line moved them to `:606-616` and `:146`. That is for the amendment's author.

## For the re-review

Check that I1 to I3 are closed and that M1 to M4 are applied or answered. Sections that passed are not reopened.
