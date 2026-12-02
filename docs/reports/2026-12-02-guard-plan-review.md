FAIL

# Review: the second-subscription guard plan, round 1 of 2

Reviewer (Opus 5.5, high), 2026-12-02, spec/plan mode. Document:
`docs/plans/2026-12-02-second-subscription-guard-plan.md` (uncommitted), against the design note
`docs/specs/2026-12-01-second-subscription-guard-design.md` (its uncommitted §12 answers included), in worktree
`v042-guard-note`, branch `docs/v042-guard-plan`, base `origin/main` `3efddada`. No contract-list file is in the
diff (`git status`: the note and the plan only).

Ruling applied on top of the plan: Quinn, 2026-12-02, on the money-back: "First yearly charge only: the guarantee
covers only the first yearly charge an account ever makes. Renewals are not refundable." The amendment draft
(`.claude/worktrees/v042-money-back/docs/specs/2026-12-02-amendment-draft-money-back-first-charge.md`) did not
exist when this review ran, so the reworded sentences below avoid any wording the draft will settle.

## Verdict

The plan is buildable and faithful to the note and to Quinn's eight answers: every step ties to a decision or an
answer, each code task names its tests first and says whether it touches a contract-list file, G0, the staging
proof and the production step (trial path only, on Quinn's word, ahead of the tag) are all steps, and the roles
follow the dispatch's map. It fails this round because it predates the money-back ruling: four places say a
duplicate's refund "does not use" a yearly money-back, as if the money-back were an allowance that renews, and the
deploy rule does not see the money-back lane, which edits a file all three functions bundle. Each fix below is
rewording or one extra check. None is new design.

## Findings

### Important

**I1. The notice's yearly line goes against the ruling, and the note's block still carries the old words.**
- *Where:* plan §4.3, "The text" (`plan:402-403`): "This refund does not use your yearly money-back guarantee."
  It comes from the note's G8 block (`note:372`) and its rule (`note:390`).
- *Conflict:* the ruling. The guarantee is no longer a yearly allowance that a refund could use up. It covers the
  account's first yearly charge only. A duplicate's refund is Knowlu's error and never a money-back.
- *Failure:* T2b builds the line as written and `the_notice_texts_whole` pins it. A student whose yearly duplicate
  is refunded reads about "your yearly money-back guarantee", which implies a guarantee on every yearly charge. The
  amended terms will not give one. The plan could be reworded alone, but T2b's brief takes the note's G8 block "word
  for word" (`plan:394-395`), and the dispatch let the planner edit only the note's §12. The builder would then find
  plan and note disagreeing and stop under stop condition 5 (`plan:714-715`).
- *Fix:* in §4.3 replace the line with:
  > "This refund is for our mistake. It is not a money-back refund."

  Keep its condition: a yearly duplicate whose mark is `refunded`. This sentence is true whatever the amendment
  says, so the guard does not wait for the amendment. Add to §4.3: "This line replaces the note's bracketed line
  (G8's block, `note:372`), per Quinn's money-back ruling of 2026-12-02." Also add that sentence to §2 as a
  further way the note is out of date.

**I2. Answer 2, as recorded and as the plan summarises it, says "without using up the yearly money-back".**
- *Where:* the note's §12, question 2, Quinn's line (`note:922-923`); the plan's Authority summary
  (`plan:18-19`: "Q2 refund a yearly duplicate, without using the money-back, and the notice says so"). The note's
  G6 reasons say the same (`note:266-267`) but sit outside §12.
- *Conflict:* the ruling. Under the ruling there is nothing for a refund to "use up". The kept subscription's
  first yearly charge keeps its 30-day guarantee.
- *Failure:* R1 and T4 read Q2 as a 12-month allowance that the duplicate refund leaves unused. They pass or write
  text in those terms, such as the README line in I3 and the notice line in I1, which contradicts the amended terms.
- *Fix:* leave Quinn's line of 2026-12-02 as it was recorded, and add one dated line under it in the note's §12:
  > "Quinn, 2026-12-02, later: the money-back covers only the first yearly charge an account ever makes, and
  > renewals are not refundable. So answer 2 reads: a duplicate's refund is Knowlu's error and never a money-back
  > refund, and the kept subscription's first yearly charge keeps its 30-day guarantee. The notice says the
  > refund is not a money-back refund."

  In the plan's Authority list, reword the Q2 clause to:
  > "Q2 refund a yearly duplicate in full; it is Knowlu's error and never a money-back refund, and the notice says
  > so."

  Add a bullet naming the ruling and the amendment draft's path.

**I3. T4 puts the old rule into the README, and it edits the bullet the money-back lane will edit.**
- *Where:* plan §4.6 (`plan:491-492`): "a refund on a subscription marked `knowlu_duplicate` does not count as the
  yearly money-back". Also §4.6's "A refund by hand" (`plan:489-490`), which copies the note's §6 items 1 to 7 into
  the README. Item 7 reads "The yearly money-back on the kept subscription, as before" (`note:574`). The note's §4
  row (`note:507`) and §7 README row (`note:586`) say the same.
- *Failure, part 1:* the README is the runbook Quinn refunds by. "As before" points at today's terms (`site/terms.html:97`:
  "the first one or any renewal ... one money-back refund in any 12 months"). A student asks for the money-back on
  a kept yearly renewal, and Quinn, following the README, refunds a charge the amended terms say is not refundable.
- *Failure, part 2:* the money-back lane must rewrite the same bullet, "The yearly money-back, and the terms' case
  (d)" (`cloud/supabase/README.md:194-195`). The two edits conflict, and the second to merge can silently drop the
  first's words.
- *Fix:* in §4.6 make the money-back edit read:
  > "A refund on a subscription marked `knowlu_duplicate` is a refund for Knowlu's error, never a money-back
  > refund."

  Give §6 item 7 these words in the README:
  > "The money-back on the kept subscription, as the terms give it: 30 days from the first yearly charge an
  > account makes; renewals are not refundable."

  If T4 merges before the amendment, it keeps today's wording here and the money-back lane rewords it. Add the
  money-back lane to the README rebase note: found by heading, and whichever merges second rebases.

**I4. The deploy and staging rules check only B2, but the money-back lane edits the file all three functions bundle.**
- *Where:* plan §3, the order with B2 (`plan:179-188`); D step 1 (`plan:588-590`); S "before B2's D19 step 1"
  (`plan:173, 551-552`); stop condition 7 (`plan:718`).
- *Conflict:* `_shared/price_catalog.ts` holds `WORDS.moneyBack`, "30-day money-back guarantee on each yearly
  charge" (`:113`), and `TERMS_VERSION` (`:94`). The confirmation prints `WORDS.moneyBack` for a yearly plan
  (`stripe-webhook/handler.ts:204`), and the plans sentence uses it too (`price_catalog.ts:257`). The ruling means
  the money-back lane must change this file, and probably `TERMS_VERSION`. All three functions bundle it
  (`stripe-webhook/index.ts:3`, `billing-checkout/index.ts:4`, `billing-jobs/index.ts:3`). This is the same reason
  Q6 and B2's note give for B2 (`docs/specs/2026-12-01-v042-privacy-bump-b2-design.md:570-577`).
- *Failure:* the money-back lane merges its catalog change, and B2 has not merged. D's step 1 finds no B2 merge and
  deploys from M's merge commit, which contains the change. Production's checkout records a terms version, and the
  confirmation states a guarantee, that `knowlu.com/terms` does not yet publish. On staging, the money-back lane's
  deploy of the three functions can likewise overwrite the guard's functions during S, and S-a to S-d would then
  test the wrong build.
- *Fix:* in D step 1, before the B2 check, add: "Run `git diff de2c354d <M's merge commit> --
  cloud/supabase/functions/_shared/`. `de2c354d` is production's deployed commit (`HANDOFF.md:173-175`). If it shows
  anything, stop: the guard rides that change's own deploy, after its page, as with B2." Extend S's timing rule
  and stop condition 7 to "any lane that deploys these three functions or edits `_shared/price_catalog.ts`", naming
  the money-back lane.

### Minor

**m1. §11 restates the old rule.**
- *Where:* `plan:730-731`: "the yearly money-back (not used by a guard refund, Q2)".
- *Failure:* R1 checks the code against "what must not break" as written, so the wrong rule survives into review.
- *Fix:* "the money-back (a guard refund is never a money-back refund, Q2 as read after the ruling of 2026-12-02;
  the kept subscription's first yearly charge keeps its 30-day guarantee)".

**m2. §12 asks Quinn to confirm things already ruled.**
- *Where:* `plan:757-772`, with 2.4 (d) and (e) at `plan:138-144`.
- *Items 1 and 2:* Q2's "in full" is G6's whole remainder, and G8 (review M3) already rules that the notice's
  words follow G0, dropping "in full" when G0 cannot show the tax comes back.
- *The "one more" item:* Q3 already rules that the alert joins the v0.5.0 billing lane.
- *Failure:* the plan says both decisions are "needed before T2b" (`plan:757`), so T2b waits on Quinn for
  something already decided, and Quinn is asked a ruled question again.
- *Fix:* state both readings as the plan's application of Q2 and G8, and drop the T2b wait. Keep one condition: if
  G0 shows that refunding a payment's whole remainder does not return everything the student paid, that conflicts
  with Q2's "in full" and goes to Quinn then. T4b records Q3's v0.5.0 alert line in the roadmap without asking:
  it is a docs edit of a ruling.

**m3. T1 builds the mark-refusal branch with no failing test of its own first.**
- *Where:* plan §4.1's test list (`plan:235-258`); ledger row "T1 mark" (`plan:652`), proved only by T2a's test.
- *Failure:* `guard.ts` implements "a definite mark refusal is recorded and the cancel still goes ahead" (Q7), but
  no `guard_test.ts` test covers it. T1 finishes, and its gate passes, before that code was ever seen to fail
  (§4.0, "Tests first"). If `guard.ts` stops before the cancel on a refused mark, T1 passes and T2a's test fails.
  T2a lists `guard.ts` as "named, not edited" (`plan:299`), so T2a stops, and the fix falls between two tasks.
- *Fix:* add one `guard_test.ts` case to T1, tied to G6 step 2 and Q7: a definite mark refusal is reported as
  refused, the cancel is still called, and the outcome is unchanged. It is a test of a rule the note already
  states, not new design.

**m4. Nothing in the staging proof shows the reworded line live.**
- *Where:* S-c (`plan:570-573`) does not say which plan the later subscription is on.
- *Failure:* the yearly line comes only with a refunded yearly duplicate. If S-c uses a 4-week duplicate, the one
  sentence this ruling changed is first seen by a real student. PP, on the trial path, never shows it.
- *Fix:* make S-c's later subscription yearly. The kept one is then the 4-week one, which the note's §4 "yearly
  beside a 4-week" row already covers. Record that the notice carries I1's line.

## Spot-checked cites (all match at `3efddada`)

- `billing-checkout/handler.ts`: `:41` `LIVE_STATUSES`; `:56-58`; `:61-63`; `:188`; `:309`; `:311-318` and `:316`
  (D5's sentence); `:320-335`; `:337-350`.
- `stripe-webhook/handler.ts`: `:45`; `:204`; `:232` (exported); `:299`; `:304`; `:325-330`; `:346-356`; `:380`;
  `:428-448`.
- `stripe-webhook/handler_test.ts`: `:67`; `:710`; `:973-976`; `:982`; `:1012`; `:1048`; `:1353`; the
  log-count assertions at `:1393, :1424, :1524`.
- `billing-checkout/handler_test.ts`: `:85-88`; `:564`; `:655`; `:703-706`; `:726-727`, which fails on any
  number of three or more digits (so 2.3's placement is right).
- Shared and other functions: `_shared/stripe.ts:82, 132-137, 154-164`; `account/stripe_delete.ts:216, 236`;
  `subscription_read.ts:58-69`; `account/handler.ts:92-94`; `billing-jobs/handler.ts:31, 72`;
  `_shared/price_catalog.ts:94, 113`.
- Repository docs: `HANDOFF.md:115-119, 126-128, 142-145, 173-175, 217-219`;
  `CLAUDE.md:127-138, 149-150, 168, 184-192`; `ci.yml:155, 158, 172`; `price-change.md:99-103, 135-136`; B2 note
  `:562-579`; roadmap `:1182`; S1 report `:55-57`.
- App and site: `app/src/account.rs:210-217, 1285`; `wizard.js:718`; `carried/account.js:9-11, 69-72, 208`;
  `site/terms.html:96-97`.

Checked and fine:
- Each task's contract-list line (§8).
- Roles against the dispatch's map: planner Opus xhigh; cloud-engineer, reviewer and test-writer Opus high;
  contract-reviewer Opus xhigh; docs-keeper Sonnet high; nothing delegated on Fable.
- Steps that wait for Quinn: M, D and PP are marked.
- G0's stop rules against U1 to U11.
- 2.2's stale reason: `_shared/stripe.ts:132-137` now logs the operation name only.
- The readings in 2.4 (a), (b), (c), (f) and (g): each is the more cautious choice and ties to G4, G6 or H.
- Single-user assumptions: none in code or tests. Quinn's card in PP is an operational step.

## For Quinn

These are new items the ruling raises; none re-opens an answer. None blocks the guard once I1 to I4 are fixed.

1. **Does a yearly charge the guard refunds as a duplicate count as "the first yearly charge an account ever
   makes"?**
   - *Scenario:* the kept subscription is on the 4-week plan and the yearly duplicate is refunded. Months later the
     student moves to yearly. Read literally, that charge is not the account's first, so it has no guarantee.
   - *Recommendation:* no. The amendment's sentence counts only a yearly charge that was not refunded as Knowlu's
     error. Word it in the amendment draft, not in this plan.
2. **The terms line answer 2 allowed ("if wanted").**
   - *Recommendation:* if you want it, carry it in the money-back amendment's Refunds paragraph, which that change
     rewrites anyway, provided the amendment ships after B2, as answer 2 routes it.
3. **If the money-back amendment's catalog change merges before the guard's merge, the guard goes to production
   with that change's own deploy, after its page, as it would with B2 (I4).**
   - *Recommendation:* yes, for the reason of answer 6. D's `_shared/` diff check carries it out.
