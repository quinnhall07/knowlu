FAIL

# Review, round 1 of 2: the second-subscription guard (design note)

Reviewer (Opus 5.5, high), 2026-12-01. Spec/plan mode. Document:
`docs/specs/2026-12-01-second-subscription-guard-design.md` (r1, uncommitted on
`docs/v042-second-subscription-guard`, cut from `origin/main` d550ea45). Size claimed: Contract (money). That size is right.

Line 1 says FAIL because four Important findings must be fixed before the plan is written. Every finding below can be
closed with a specified change, and none needs a redesign, so the structured verdict is PASS_WITH_FIXES.

**What holds.** I checked every code citation in §0, G2 to G11, §4 and §7 against the worktree, and the one that matters
are right: `billing-checkout/handler.ts:306-313, 332-345, 126-158, 211, 304`; `billing-checkout/index.ts:69-70`;
`stripe-webhook/handler.ts:266-352, 361-399, 445`; `account/handler.ts:88, 92-94, 110-130, 175-177`;
`account/stripe_delete.ts:36-37, 43-46, 110-135, 215-216, 240-258`; `_shared/stripe.ts:82, 84-127`; `_shared/entitlement.ts:21-22`;
`20260910000100_accounts.sql:19, 25-28`; `_shared/price_single_source_test.ts:11-19` (the `$0` trap is real, `/\$\d/`).
Seven functions import `_shared/stripe.ts`, as G11 says. Nothing in the contract list, `engine/` or the app changes, no
frozen reference is touched, no migration is needed, and nothing names a person in code or tests. The agent labels match
`CLAUDE.md`'s table and the 2026-12-01 ruling. Each question for Quinn has a recommendation, and no signed text already
answers any of them. On Q2: the terms' case (b) covers only a 4-week charge (`site/terms.html:98`), so a yearly
duplicate's refund really is open.

## Important

**I1. H rests on the list's statuses being current, and the codebase says they can trail.** (G5, §3 H)
- *Conflict.* H argues that the earliest counted live subscription is never cancelled, because a delivery that does not
  see it cannot cancel it. That covers a list that is missing an item. It does not cover a list that shows an *ended*
  subscription as still `active`. `account/handler.ts:147-148` records that "Stripe's list can trail the update just
  made, and still show it as not cancelling". U5 checks only that a new subscription shows up, not that a changed status
  shows up.
- *Failure.* §6 item 4 is the by-hand path for "a student who wanted the other plan". Quinn refunds the kept
  subscription A and cancels it at once, and the student subscribes again (B). A lagging list still shows A as `active`
  with the earlier `created`. The guard keeps A, refunds the honest new B, and cancels it. That is the money and the
  subscription of an honest subscriber, which H says can never happen.
- *Fix.* Add to G5/G6: "Before any refund, the guard re-reads the kept subscription and each duplicate by id
  (`subscriptionReader`'s strict read). It goes ahead only if the kept one still reads `active` or `trialing` and not
  set to cancel, and the duplicate still reads live. Otherwise it changes nothing and logs one line." Add this
  read to the proof of H. Add a test,
  `a_kept_one_that_reads_ended_on_its_own_read_cancels_nothing`, and add to U5: "and whether a list shows a status
  changed a moment earlier".

**I2. A late copy of the duplicate without the mark can rewrite the row after the guard.** (G7 (a), (d), (e))
- *Conflict.* G7(d) stamps the guard's row write with the later of the row's stamp and the *triggering event's*
  `created`. G7(e) writes any live event's copy first, as today. G7(a) blocks only copies that carry the mark, and
  G7(b) blocks only ended ones.
- *Failure.* In gap 1, A's `customer.subscription.created` (created T=100) arrives late, after B exists (created T=101).
  The guard cancels B and writes the row from A, stamped 100. Then B's own `customer.subscription.created` arrives,
  created 101, a copy from before the mark that reads `trialing`. It is not stale, so it writes the row naming the
  cancelled B. The guard's next list counts only A and does nothing. The row now names a cancelled subscription,
  possibly on the other plan. Settings shows B's plan and date. `billing-jobs` reads the row's subscription
  (`billing-jobs/index.ts:28-32`), re-reads B, finds it cancelled, skips it, and so never moves A at a price change.
- *Fix.* G7(d): "A write under (b) or (c) is stamped with the time of the guard's own list read
  (`deps.nowSeconds()` when the list returned), and never earlier than the row's stamp." Every event created before the
  read is then stale. Add a test, `a_late_copy_of_the_cancelled_duplicate_does_not_rewrite_the_row`.

**I3. G3's conditional store has no test that fails without it.** (G3, §7, §8)
- *Conflict.* §7 puts the conditional `PATCH` (`stripe_customer_id=is.null`, rows returned) in `billing-checkout/index.ts`,
  which no test runs. `a_customer_stored_first_by_another_request_is_the_one_used` drives `handler.ts` with a fake
  `saveCustomerId`.
- *Failure.* An implementer keeps today's plain `PATCH` (`index.ts:69-70`) and makes the fake return the other id. The test
  passes, and gap 1's two-customer half stays open. That is the half deletion and the portal depend on (§0).
- *Fix.* Do one of two things. Either export the query builder from `handler.ts` (for example
  `customerStoreQuery(id)` returning `id=eq.<id>&stripe_customer_id=is.null`) and test it, or have `handler_test.ts` pin
  `index.ts`'s text, as it already does for the tester view (`billing-checkout/index.ts:39-40`). Name the test in §8.

**I4. The guard's list failures are classified three different ways. A refusal that never clears turns every event
into a 502 that never ends.** (G4, G10, §5, §8)
- *Conflict.* G4 says a list with `has_more`, or with an item it cannot read, "counts as failed". §5 and
  `a_live_subscriptions_row_is_written_before_the_guard_list` make every list failure a 502. G10 lists "the list was
  not whole" as a "left as they are" outcome. G6 already answers 200 to a definite cancel refusal "so Stripe does not
  retry it for days and disable the endpoint" (`stripe-webhook/handler.ts:51-52`). The list gets no such rule.
- *Failure.* `STRIPE_SECRET_KEY` is replaced by a restricted key without the list right (U10). Every event for every
  account, honest ones included, answers 502 and is retried for days, and the endpoint can be disabled. Then no
  `entitlements` write lands for anyone: cancellations, failed payments, new subscribers. Under G7(b), ended events
  don't even write first.
- *Fix.* Write one rule and use it in G4, G7(b), G10, §5 and §8:
  - A transient failure (network, 5xx, 429) answers 502.
  - A definite 4xx, or a list that is not whole, logs one "left as they are" line and answers 200 after the row
    write.
  - On an ended event under G7(b), a definite list refusal writes the event's copy as today and logs the line.
  - Test both branches.

## Minor

**M1. The order of the guard and the mails is not stated.** (G4, G8)
- *Problem.* D6b and the notice both rely on "after a send, nothing answers 5xx". The note never says that on
  `checkout.session.completed` the guard runs before the confirmation, or that on the marked
  `customer.subscription.deleted` the guard and the Kept-line list run before the notice is sent.
- *Failure.* If the guard ran after a send and then answered 502, the student would get the mail twice.
- *Fix.* State the order. Add a test: `a_guard_failure_on_checkout_completed_answers_502_before_any_send`.

**M2. The loser's order under G3 contradicts G2's "When" and §4.** (G2, G3, §4, §8)
- *Problem.* G2 runs "before D4 ... only when the account already has a stored customer", and §4 keeps "every checkout
  refusal before the customer". But a request that loses G3's race runs G2's list after D4 and after it has created
  its own Stripe customer.
- *Fix.* State that path's order as the one exception: customer, conditional store, G2's list, expiry. Add it to the
  order test.

**M3. "Refunded in full" is promised before U1 is known.** (G6, G8)
- *Problem.* The `refunded` line says "refunded in full", and G6 says "tax included". Under Managed Payments, Link
  collects the tax, and whether an API refund returns it is U1. S-c only records it.
- *Failure.* If the tax doesn't come back, the notice is untrue.
- *Fix.* "The `refunded` line's wording is fixed from G0's answer to U1. If the tax does not come back, the line
  drops 'in full'." Make the plan's ledger carry that dependency.

**M4. Partly refunded payments are not covered.** (G6)
- *Problem.* G6 doesn't say what happens to a payment Link has already partly refunded (U8). If the guard refunds the
  remainder and that remainder changes between two attempts made with the same key, Stripe answers 400
  `idempotency_error`. G6 counts that as a definite refusal, so the outcome is `held`.
- *Fix.* "Refund the remainder (the amount minus what is already refunded). The key carries the payment's id and the
  remainder. A remainder of zero counts as refunded."

**M5. G10 and G11 describe the Stripe calls differently.** (G10, G11, §7)
- *Problem.* G10 says every new call goes through "a fetch that throws before that helper logs anything". G11 and §7
  say the calls (a DELETE, idempotency keys) cannot use `_shared/stripe.ts`'s helpers.
- *Fix.* Pick one. Either `guard_stripe.ts` makes its own requests and logs nothing itself, or it wraps the helpers
  with a fetch that adds `Idempotency-Key` and throws on a refusal.

**M6. §6 item 1 has no trigger, and §4 overstates what the delete covers.** (§4, §6 item 1)
- *Problem.* Events for a deleted account are dropped without a log line (`stripe-webhook/handler.ts:304`), so nobody
  learns that a duplicate was charged. Separately, the delete's list can miss a subscription created a moment earlier
  (U5), but §4 says "The delete already set every live subscription to cancel".
- *Fix.* Say plainly, in the note and in T4's README text, that this case is found only when the student writes in.
  Qualify §4's row with U5.

**M7. The note doesn't say where the guard sits among the release rules.** (§7, §10)
- *Problem.* The roadmap allows no release two unrelated release-sized Contract pieces, with v0.4.2's one exception
  being B2 with C1 (roadmap:651-652, 1202-1207). HANDOFF adds the guard and `site.yml` (item (d)) to v0.4.2
  (`HANDOFF.md:107-114`).
- *Fix.* Add one line: the guard changes no app file and ships as a function deploy, on Quinn's word, independent of
  the v0.4.2 tag, so it does not add a Contract piece to the tag. Have `docs-keeper` add the roadmap §5.8 row
  afterwards.

**M8. VISION commitment 5 isn't addressed.** (G6, G8)
- *Problem.* The guard cancels a subscription the student started, without asking. VISION.md:40-45 says that what
  Knowlu notices is proposed, not acted on.
- *Fix.* Add one line to G6's reasons: the 2026-11-30 ruling decides this, the money cannot wait for an answer, and
  the notice's "reply and we will sort it out" is the undo.

**M9. "No confirmation for the duplicate" is not guaranteed.** (G8)
- *Problem.* Under list lag (U5), the duplicate's `checkout.session.completed` can be handled while only one
  subscription is counted. Its confirmation then goes out, and a later run's notice follows.
- *Fix.* State this as a known limit.

## For the plan (not findings)
- T2 holds the wiring, G7's five row rules, G8's skips, the notice and its text. That is large. The plan should split
  it: the row rules and their tests, then the mail.
- For each of I1, I2, I3 and I4, the fidelity ledger needs a row with its test.
