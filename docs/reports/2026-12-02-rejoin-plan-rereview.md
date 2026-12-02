PASS

Dispatch verdict: **PASS WITH FIXES.** Round 2 of 2 (the last), spec/plan mode. Every round-1 finding is closed. Three
Minor findings remain: two are leftovers of round-1 fixes and one is a role level. None needs new design. The plan's
two questions go to Quinn under "For Quinn", with one reason corrected.

# Re-review: the way back after a membership ends, build plan (r2)

- **Document:** `docs/plans/2026-12-02-rejoin-after-membership-ends-plan.md` (draft r2, untracked, worktree
  `v042-rejoin-note`, branch `docs/v042-rejoin-plan`, base `origin/main` at `3efddada`).
- **Read against:**
  - round 1 (`docs/reports/2026-12-02-rejoin-plan-review.md`);
  - the note's four answer lines (`docs/specs/2026-12-01-rejoin-after-membership-ends-design.md:596, 605, 616, 634`,
    uncommitted);
  - the money-back amendment draft, r1, UNSIGNED (worktree `v042-money-back`,
    `docs/specs/2026-12-02-amendment-draft-money-back-first-charge.md`);
  - the B2 note's D12 (`:562-579`), the agent definitions, `CLAUDE.md` and the code.
- **Reviewer:** Opus 5.5, high.

## Round 1, closed

- **I1, closed.** T1a (`:299-312`) has `contract-engineer` (Opus 5.5, xhigh) sign off seven tests by name, or write
  them, before `test-writer` starts. Those seven are the one `the_commands_*`, the three `checkout_*`,
  `a_refusal_*` and the two `refresh_*` tests. It also covers the copied helpers (`Cleanup`, `console_vault`, `ApiBase`
  and `closed_loopback_base`).
  - The counts add up: seven credential tests plus three others (the pure slot test and two source pins) make the
    note's ten.
  - The step has its own ledger row (`:588`) and is listed under "Who runs what" (`:37`).
  - Stop condition 3 cites `test-writer.md:21`, and that line says what the plan quotes.
- **I2, closed in D3.** D3 (`:151-154`) now says only that nothing is honoured by hand. It leaves which terms govern a
  refund to the draft's question 4 and its README check (draft `:163-166`, `:420-423`). A small leftover is in the §1
  table; see N2.
- **I3, closed.**
  - T0.6 (`:283-290`) compares the build's `TOS_VERSION` and `PRIVACY_VERSION` (`account.rs:24-25`) with the live
    site's versions.
  - Stop condition 12 (`:707-710`) names the rule, and P runs on the commit T0.6 picks.
  - The facts the step rests on hold. The consent retry is at `:1345`, and the account function accepts any date up
    to tomorrow (`account/handler.ts:283-285`).
- **M1, closed.**
  - The header (`:24-29`) treats the draft as present and unsigned.
  - The reading of answer 3 is credited to the draft's P12a (a) to (d) (`:115`; draft `:66-80`).
  - The old inventory table is gone, and the plan points to the draft's §3 and §6 instead (`:140-144`).
  - U1 restates the draft's §5.
  - Question 1 is narrowed to the case where the amendment misses B2.
- **M2, closed.** §0 step 7 (`:63-65`) matches §4 "G and M" (`:552-560`). That section now says why gate M accepts the
  window and gate G does not.
- **M3, closed.** T0.3 (`:274-279`) holds B2's merge or tells Quinn first. A leftover remains; see N3.
- **M4, closed.** §0 (`:71-72`), T0.3, "G and M" (`:544-546`) and P (`:656-657`) each say that the production reads
  wait for Quinn to authorize the `supabase-prod` connector, for reading only.

## What holds (the dispatch's checks)

- **Every step traces to a source.** Each ledger row (`:580-623`) ties its step to R1 to R11, a section of the note,
  A1 to A4, or the note's U1 and U2. The steps this plan adds are T1a, T0.6, S0, S3, S5, S5b, gate M and P. Each one
  traces to an agent rule, a round-1 fix, the ruling or the note's own open items.
- **Quinn's answers are applied as given, and none is asked again** (`:758`).
  - The four answer lines in the note quote the dispatch word for word.
  - The controller's reading of answer 4 is labelled as a reading (`:171-173`).
- **Question 3 is handled by the ruling and nowhere by an exception.**
  - D3 refuses the standing exception.
  - Stop condition 7's refund by hand (`:700-701`) is for a duplicate subscription, not a money-back.
  - The plan applies Quinn's own phrase, "the first yearly charge an account ever makes". The dispatch's summary is
    broader, and the plan says correctly where it holds and where it does not (`:125-129`).
  - The draft's catalog line, "on your account's first yearly charge" (draft `:47`), is true for both kinds of
    returning account. The plan rightly leaves those words to Quinn's signature.
- **The order after the guard is a step.** It appears as gate G (§0 step 7, §4, ledger row G), as T0.3 and as stop
  conditions 8 and 9. It matches the B2 note's D12: nothing goes to production from `main` between B2's merge and the
  tag, and the guard's proof runs after step 2 when the guard rides the tag (B2 `:571-579`).
- **The money-back change is named as a dependency and not designed here** (`:140-144`, D2, D4, gate M, question 1).
  This plan edits none of the places the draft lists in its §3.
- **Each task says whether it touches a contract-list file.**
  - T1: none edited. `account.rs`, `credentials.rs`, `wincred.rs` and `ledger.rs` are called unchanged (`:331-333`).
  - T2: none (`:423`). T3: none (`:508`).
  - `contract-reviewer` reads T1's and T2's diffs anyway, by the note's R10.
- **Each build task writes its tests first and sees them fail.** T1 names its tests at `:377-405` and records them red
  at `:404-405`. T2 does the same at `:478-504`.
- **What waits for Quinn's word is marked:**
  - P and the tag;
  - the production reads, which need Quinn to authorize the connector;
  - logging the Stripe CLI in, for S;
  - a refund by hand (stop condition 7);
  - the guard's production deploy and every step of the money-back change, which are outside this plan.
- **`CLAUDE.md`'s invariants hold.**
  - `commands.rs` gains no computation; the commands live in their own module, `membership.rs`.
  - Registration is in the console's handler list only.
  - Nothing writes the vault.
  - Tests use only `127.0.0.1:0`, `CREDMAN_LOCK`, generated targets with a `Drop` guard, and never `PENDING_TARGET`.
  - No engine file and no fixture is touched.
  - Nothing names a person, a machine or an account.

## Cites spot-checked (41, all hold)

- **`app/src/account.rs`:** `:24-25`, `:591` (`now_unix`, private), `:646-647` (`open_in_browser`), `:994-1001`
  (`refresh_entitlement`'s five steps), `:1345`, `:1368` (`NO_SESSION`), `:1548-1553`.
- **App tests:** `app/tests/account.rs:180`, `:200-204`, `:720`, `:751`, `:1572-1573`, `:2475-2487`, `:2502`;
  `ui_settings.rs:47`; `handler_lists.rs:129-131`; `support/credman_lock.rs:2`.
- **App source and static files:**
  - `telemetry.rs:334`; `scheduler.rs:719-723`; `lib.rs:13-15`; `main.rs:181`, `:270`;
  - `settings.js:24`, `:70`, `:160-162`, `:528-533`; `account.js:219`;
  - `wizard.js:33`, `:223-224` (at `app/static/js/wizard.js`); `reconsent.js:11`.
- **Cloud and site:** `site/terms.html:97`; `price_catalog.ts:113`; `stripe-webhook/handler.ts:204`;
  `billing-checkout/handler.ts:270`, `:314-318`; `account/handler.ts:277-285`; `release.yml:292-298`.
- **Signed text, records and rules:**
  - the cloud design `:1095-1098`; `VISION.md:154-155`;
  - `HANDOFF.md:126-128`, `:138`, `:145-146`, `:173-174`;
  - `CLAUDE.md:127-141`; `test-writer.md:21`; the `model:` and `effort:` lines of nine agent files;
  - the note `:41`, `:146`, `:504`, `:575-582`, `:596-634`;
  - the draft `:47`, `:62-64`, `:66-80`, `:163-166`, `:263-285`, `:309-315`, `:420-423`;
  - the B2 note `:562-579`.

## Findings

### Minor

**N1. `docs-keeper` runs at Sonnet 5.5 medium. The dispatch's role map gives Sonnet 5.5 high.**
- **Where:** "Who runs what" (`:31-33`, `:39`) and T3 (`:508`). The line "The model map of 2026-12-02 … is not relied
  on" (`:32-33`) sets the map aside in favour of the checked-in definitions.
- **Conflicts with:** the dispatch's map ("docs-keeper: Sonnet 5.5 at high"). The checked-in definition says `effort:
  medium` (`.claude/agents/docs-keeper.md:15-16`). Every other role in the plan agrees with the map. `implementer` at
  high fits the map's exception for a silent error that could leak a credential or move money. Round 1 recorded
  `docs-keeper` at high. The r2 fact-check moved it to medium.
- **Failure scenario:**
  1. T3 is dispatched as written, so it runs at the definition's medium.
  2. That agent recounts handler lists that "other v0.4.2 lanes edit". It also edits `HANDOFF.md` by heading on a
     day when all five v0.4.2 lanes edit the file (`:510-516`).
  3. It does this one level below the level the map assigns. A miscount or a clobbered heading then reaches
     `reviewer` from an agent run below its assigned level.
- **Fix:** have T3 dispatch `docs-keeper` at Sonnet 5.5, high, with the effort passed by hand because the definition
  says medium. Reword `:32-33` so the dispatch's map governs wherever it differs from a definition.

**N2. The §1 table still states which terms govern a returning account's refund. This is a leftover of round 1's I2.**
- **Where:** §1, the table row for the note's `:146` (`:163`): "Under the ruling, once its terms are published, that
  account's next yearly charge is not its first, so it has no money-back at all."
- **Conflicts with:** the draft's question 4 and its README check (draft `:163-166`, `:420-423`). Under these, a
  charge carries the guarantee of the terms the account *held* on the day of the charge, read from `consents`. The
  date the terms were *published* does not decide it. D3 (`:151-154`) now defers this point correctly, and this row
  contradicts D3.
- **Failure scenario:**
  1. The amendment publishes at the v0.4.2 tag.
  2. An account that paid yearly before has a latest `tos` consent row older than the amendment's version. This
     section's path records no `tos` row (P step 5, `:669-670`).
  3. The account returns on Yearly through this section and asks for its money back on day 10.
  4. Anyone who reads this row as guidance refuses the refund. Under the draft's recommended rule, the old terms
     ("the first one or any renewal") govern that charge, and the refund is owed.
- **Fix:** replace "Under the ruling, once its terms are published," with "Under P12 as amended (which terms govern
  a given charge is the draft's question 4),".

**N3. The hold on B2's merge exists only in this plan.**
- **Where:** T0.3 (`:274-279`): "the main session holds B2's merge until the guard is in production, or … tells
  Quinn before B2 merges".
- **Conflicts with:** nothing in the record says B2 waits. B2's own plan and `HANDOFF.md`'s v0.4.2 section do not
  mention the hold. Lane PRs merge on green CI and a passing `reviewer`. T0.3 runs only at fixed points: before
  dispatch, before the PR, and before P.
- **Failure scenario:**
  1. Between two T0 reads, B2's PR goes green and passes review.
  2. A session working from B2's plan or from `HANDOFF.md` merges it. Neither document carries the hold.
  3. The guard is still on staging. Under stop condition 8, this item leaves v0.4.2, and Quinn never sees the trade
     before it happens. This is the outcome round 1's M3 was meant to prevent.
- **Fix:** at T0.3's first read, the main session records the hold where B2's merge is decided: B2's PR
  description, and one line under `HANDOFF.md`'s v0.4.2 heading. The hold stays recorded until gate G's guard
  deploy is read in production, or until Quinn has been told.

No Critical or Important finding remains. No contract-list file, frozen reference, migration or signed text is in
any task's file list.

## For Quinn

These are the plan's two questions (§10) and the decisions still open after both rounds. Your four answers and the
money-back ruling are not asked again.

1. **If the money-back change misses B2's terms version, should this section wait for it (gate M)?**
   - *Recommendation:* **yes**, as the plan says, with its reason corrected.
   - *Reason, corrected:*
     - In this case, the published terms still promise the guarantee on "a yearly charge, the first one or any
       renewal" (`site/terms.html:97`). The draft honours those published terms until the new version is live (draft
       `:268-269`).
     - So the screen's line, "on each yearly charge", matches the binding terms in all but one case. The exception is
       an account that took a money-back in the last 12 months. The screen promises it a refund that the terms, and
       your ruling of no exception, then withhold.
     - The plan's reason (`:765-768`) says a returning account that paid yearly before "gets no money-back on its
       return". That describes the amended rule, which is not yet in force in this case, so it overstates what
       waiting protects.
     - What waiting protects is that one case, and only this screen creates it, since this screen is built for
       returning accounts.
   - *The cost:* if you sign the amendment after B2's terms text is final, this section misses v0.4.2. That is the
     fallback your answer 4 already accepts. If you sign in time, gate M is met with no wait.
   - *The other choice:* ship anyway. No account is in that case today, because production holds only your two
     accounts (`HANDOFF.md:173-174`).
2. **Should the production proof (P) stop at Stripe's live page, on your card, without paying?**
   - *Recommendation:* **yes.**
   - *Reason:* it shows how live mode words a returning checkout (the note's U2) and moves no money. The paid return
     is proven in the sandbox (S4 and S5).

N1 to N3 are wording and dispatch fixes for the planner to apply as worded. None of them needs your word.
