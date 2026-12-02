FAIL

# Re-review: the second-subscription guard plan, round 2 of 2

Reviewer (Opus 5.5, high), 2026-12-02, spec/plan mode, the last round. Document:
`docs/plans/2026-12-02-second-subscription-guard-plan.md` (uncommitted), against the design note
`docs/specs/2026-12-01-second-subscription-guard-design.md` (its uncommitted §12 answers and the dated ruling line
included), in worktree `v042-guard-note`, branch `docs/v042-guard-plan`, base `origin/main` `3efddada`. No
contract-list file is in the diff (`git diff --stat`: the note only; the plan and round 1's report are untracked).

The money-back amendment draft now exists
(`.claude/worktrees/v042-money-back/docs/specs/2026-12-02-amendment-draft-money-back-first-charge.md`, r0,
UNSIGNED, not yet reviewed) and was read for this round.

## Verdict

All eight of round 1's findings are closed as worded, or better (I4's diff base is justified in §13). Every step
still traces to a note decision or to one of Quinn's answers. The order is buildable. Each code task names its
tests first and says whether it touches a contract-list file. G0, the staging proof, M, D and PP are all steps,
and M, D and PP wait for Quinn's word. PP is trial-only and comes ahead of the tag. Roles follow the dispatch's
map, and nothing delegated runs on Fable. Quinn's eight answers are recorded word for word as relayed, and none is
asked again.

The plan fails this round on two Important findings that round 1 could not see:
- D would ship three other merged PRs to production without naming them.
- The amendment draft, written since, tells the guard to keep the notice line this plan replaces.

Both fixes are one sentence each, and there is no third round. What is still open is listed under *For Quinn*.

## Round 1, closed

| Finding | Closed by | Status |
|---|---|---|
| I1, the notice's yearly line | §4.3 (`plan:449-452`): the new line, its condition, and the sentence that replaces `note:372`; §2.5 | closed (but see I-B: the draft disagrees) |
| I2, answer 2's words | note §12 dated line (`note:924-927`); Authority Q2 clause (`plan:19-21`); ruling bullet (`plan:25-33`) | closed (one phrase reworded in m-A) |
| I3, the README | §4.6 money-back bullet (`plan:546-547`), item 7 (`plan:543-545`), rebase note (`plan:233-235, 526-529`) | closed |
| I4, the money-back lane in the deploy rules | §3 (`plan:213-228`), S (`plan:207, 609-611`), M (`plan:646-647`), D step 1 (`plan:650-661`), stop 7 (`plan:791-794`) | closed for `_shared/`; I-A is a different gap |
| m1, §11 | `plan:806-808` | closed (phrase in m-A) |
| m2, §12 re-asks | 2.4 (d), (e); §12 keeps one condition; T4b writes Q3's line (`plan:560-561`) | closed |
| m3, T1's mark-refusal test | `plan:297-299`; ledger row `plan:724` | closed |
| m4, S-c yearly | `plan:629-635` | closed |

## Findings

### Important

**I-A. D ships #96, #97 and #107 to production unnamed, though each waits for Quinn's word.**
- *Where:* plan §7, D steps 1 to 3 (`plan:649-668`), and §13's I4 line (`plan:866-870`).
- *Conflicts with:* `HANDOFF.md:39-41`: "Staging holds every cloud change (#96, #97, #107) … **Production holds none
  of them:** each PR says production waits for Quinn's word".
- *What would ship:* production runs these three functions from `de2c354d` (`HANDOFF.md:173-175`).
  `git log --first-parent de2c354d..3efddada` on the three function folders and `_shared/` lists #96, #97 and #107.
  The three functions bundle what those PRs changed:
  - `billing-checkout` imports `_shared/auth.ts` and `_shared/db.ts` (#96), `_shared/http.ts`'s `readJsonObject`
    (#107) and `_shared/stripe.ts` (#97) (`billing-checkout/handler.ts:19-21`, `billing-checkout/index.ts:1-5`);
  - `stripe-webhook` and `billing-jobs` import `db.ts`, `http.ts` and, for `billing-jobs`, `stripe.ts`.
- *What the plan does with it:* §13 says why the diff from `de2c354d` "would never be empty", then leaves those
  changes out of what D checks, so they deploy silently.
- *Failure scenario:* Quinn says go for "the guard". Production's checkout then also answers 400 to a body that is
  not a JSON object (#107), answers 503 on an auth-service failure (#96, in three functions only, while the other 24
  keep the old path), and logs the new way (#97). None of these was named in the go. HANDOFF then still reads
  "Production holds none of them", so the next session misreads production.
- *Fix (one sentence, D step 2):* "Quinn's go names what rides with the guard: the list from `git log --first-parent
  --oneline de2c354d..<M's merge commit> -- cloud/supabase/functions/_shared/ cloud/supabase/functions/billing-checkout/
  cloud/supabase/functions/stripe-webhook/ cloud/supabase/functions/billing-jobs/` (today #96, #97 and #107, each of
  which waits for Quinn's word for production, `HANDOFF.md:39-41`). S has already run them together on staging."
- *And in T4b:* HANDOFF records that the three functions now carry them in production.
- *Open:* whether they ride at all is Quinn's (For Quinn, 1).

**I-B. The amendment draft keeps the notice line this plan replaces.**
- *Where:* plan §4.3 (`plan:449-452`) and §2.5 (`plan:182-187`), which replace the note's line with "This refund is
  for our mistake. It is not a money-back refund."
- *Conflicts with:* the amendment draft:
  - §3, *Emails and notices* (`draft:121-122`): "The guard's planned notice, 'This refund does not use your yearly
    money-back guarantee.' … is still true under (e). It stays as it is."
  - §6, guard bullet (`draft:216`): "The notice's bracketed line (`:369`, `:387`) stays."
- *Also stale:* the plan's Authority still says the draft "did not exist … nothing here quotes it" (`plan:32-33`).
- *Failure scenario:* T2b builds and pins the plan's line (`the_notice_texts_whole`). After Quinn signs the
  amendment, the guard note's planner applies the draft's §6 and keeps `note:372`'s line, so the note and the code
  disagree on a sentence about a student's money. The other order is worse: if the draft's §6 lands before T2b, the
  brief carries two authorities for one sentence, and T2b either stops (stop 5, `plan:787-788`) or picks one.
- *Fix in the plan:* add to §2.5: "The amendment draft r0 (§3, §6) keeps the note's line. This plan replaces it as
  the ruling's relay directs (a duplicate's refund is never a money-back refund), and the draft's author aligns at
  its review." Change `plan:32-33` to say the draft exists and is read, unsigned.
- *Fix in the draft, for its author (not edited here):* §3's notice bullet becomes "The guard's notice line is
  replaced, per Quinn's ruling of 2026-12-02, by 'This refund is for our mistake. It is not a money-back refund.'
  (guard plan §4.3); P12a (e) does not depend on it." §6's guard bullet becomes "The notice's bracketed line
  (`:369`, `:387`) is replaced by the guard plan's §4.3 line."
- *Open:* which line ships is Quinn's (For Quinn, 2).

### Minor

**m-A. "The kept subscription's first yearly charge keeps its 30-day guarantee" is wider than the ruling.**
- *Where:* `plan:30-31, 183-184, 807-808`; note §12 (`note:926`).
- *Conflicts with:* the ruling, "only the first yearly charge an account ever makes". A kept subscription's first
  yearly charge is covered only if it is also the account's first.
- *Failure scenario:* S-c is "a return": the account's earlier subscription was cancelled. Say that earlier one was
  yearly and paid, and this time the guard keeps a yearly subscription. Its first charge is not the account's first,
  so the ruling gives it no guarantee. Then R1, or T4 writing the guard bullet, reads §11 and writes "the kept
  subscription keeps its 30-day guarantee" into the README, which is Quinn's refund runbook. Quinn then refunds a
  charge the amended terms do not cover. (Item 7's own words, `plan:543-544`, are right.)
- *Fix:* in all four places, replace the phrase with "the kept subscription keeps exactly the money-back the terms
  give it: 30 days from the first yearly charge an account ever makes, and none on a renewal". In the note's §12
  line, add the same words once, dated. This is the ruling's own scope, not new design.

**m-B. §12 asks two questions the draft now asks, and item 3's condition contradicts the draft.**
- *Where:* plan §12 items 2 and 3 (`plan:841-848`), and §13's "Missing, the amendment draft" (`plan:888`).
- *Item 2* (does a refunded duplicate count as the first yearly charge?) is the draft's P12a (e) (`draft:78-82`),
  which gives the same recommendation.
- *Item 3* (the terms line) is the draft's question 5 (`draft:316-323`). The plan says "provided it ships after B2".
  The draft recommends that the amendment ride B2's own terms version (its question 2, `draft:305-307`; §5 item 4).
- *Failure scenario:* Quinn answers item 3 "yes, after B2" here, and the draft's question 5 "yes" there. The
  duplicate's terms line is then routed two ways, and B2's T3 does not know whether to carry it.
- *Fix:* items 2 and 3 become one line: "Asked once, in the money-back amendment draft (P12a (e) and its question
  5); not asked here." §13's line becomes "the amendment draft appeared after round 1; read in round 2".

## Checked and fine

- **Tracing:** every row of the fidelity ledger (`plan:710-759`) ties to a note decision, a review finding the note
  applied, or Q1 to Q8. The readings in 2.4 are each the cautious choice, and stop 6 sends a refused one to Quinn.
  No new design.
- **Order:** P1, then G0, then T1, T3, T2a, T2b, R1, T4, PR, S, M, D, PP and T4b. Nothing starts before what it
  depends on. T3's files are disjoint from T1's and T2's. T1, T2b and T3 wait for every G0 row (`plan:591`).
- **Tests first:** every code task has its own test list, failing first, and the builder quotes the run
  (`plan:243-245`).
- **Contract list:** every task says whether it touches it, and §8 tabulates it. `app/src/account.rs` is named,
  not edited.
- **Quinn's word:** M, D and PP are marked (`plan:208-210`). PP is the trial path only, and no live refund is
  allowed (stop 10). D runs ahead of the tag, before B2 merges.
- **Roles:**
  - planner: Opus 5.5, xhigh;
  - cloud-engineer and reviewer: Opus 5.5, high;
  - contract-reviewer: Opus 5.5, xhigh;
  - docs-keeper: Sonnet 5.5, high.
  - Integrator and test-writer are named but not used. The main session merges and deploys, as `CLAUDE.md:189-191`
    requires for sessions.
- **Invariants:** no `_shared/`, `app/`, `engine/` or migration change. Tests stay on the machine (`ci.yml:172`
  allows `127.0.0.1` only). No single-user assumption is in code or tests. Quinn's card and accounts appear only in
  the operational steps PP and D.

## Cites spot-checked at `3efddada` (all match)

`billing-checkout/handler.ts:41, 56-58, 61-63, 188, 309, 311-318, 316, 337-350`;
`billing-checkout/handler_test.ts:85-88, 726-727`; `stripe-webhook/handler.ts:45, 64, 200, 204, 207-208, 232, 304,
306-308, 346-356`; `stripe-webhook/index.ts:24, 77`; `stripe-webhook/handler_test.ts:982, 1048, 1353, 1763`;
`_shared/price_catalog.ts:94, 113, 257`; `_shared/stripe.ts:82, 135-136, 162`; `account/stripe_delete.ts:216-217,
236`; `billing-jobs/handler.ts:31, 72`; `app/src/account.rs:210-217`; `.github/workflows/ci.yml:136, 155, 158, 172`;
`docs/reference/price-change.md:99-103`; `cloud/supabase/README.md:194-195, 198-205`; `site/terms.html:97`;
`HANDOFF.md:115-116, 139, 142-145, 173-175, 217-219`; `CLAUDE.md:136-138, 149-150, 168, 184-192`; B2 note
`:562-579`; roadmap `:1096, 1182`; note `:265-267, 372, 390, 507, 574, 586, 915-927`.

## For Quinn

No third round. Each item has one recommendation. None reopens an answer you gave.

1. **Do #96, #97 and #107 go to production with the guard's three functions (I-A)?** Production runs these functions
   from `de2c354d`, and any deploy from today's `main` carries all three PRs.
   *Recommendation:* yes, named in your go for D. Staging has run them since 2026-12-01, and S tests them together
   with the guard. T4b records in HANDOFF that the three functions carry them. The other 24 functions keep waiting
   for your word.
2. **Which notice line ships for a refunded yearly duplicate (I-B)?**
   - *The two lines:* the plan's "This refund is for our mistake. It is not a money-back refund." or the amendment
     draft's choice to keep "This refund does not use your yearly money-back guarantee."
   - *Recommendation:* the plan's line, as your ruling's relay asked. It is true whatever wording you sign, and it
     names no yearly allowance.
   - *The trade-off:* it does not tell a student whose kept plan is 4-week that a later first yearly charge keeps
     its guarantee. The draft's P12a (e) states that in the terms instead.
   - *Then:* the draft's author changes its §3 and §6 lines to match.
3. **Where the duplicate's terms line goes (m-B).** Answer it once, in the amendment draft's question 5, not in this
   plan's §12.
   *Recommendation:* if the amendment rides B2's terms version, the line rides with it. Your answer 2 sent it "after
   B2" only because B2's text froze too early for a new line, and a line that goes in with the amendment, before
   the text is final, removes that reason. If the amendment misses B2, the line follows it.
