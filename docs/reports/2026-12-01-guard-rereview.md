PASS

# Re-review, round 2 of 2: the second-subscription guard (design note)

Reviewer (Opus 5.5, high), 2026-12-01. Spec/plan mode, the last round. Document:
`docs/specs/2026-12-01-second-subscription-guard-design.md` (r2, uncommitted in the `v042-guard-note` worktree,
base `d550ea45`). Round 1: `docs/reports/2026-12-01-guard-review.md`. This report is a new file rather than an
appended section, because a review never writes over an earlier report.

Verdict: PASS. All four Important findings from round 1 are closed, and so are all nine Minor ones. The five
cross-document items asked of this note have all been applied. The revision adds four Minor findings (N1 to N4) and
no Important one. Under the two-round rule, these four and the note's own six questions go to Quinn below, each with
a recommendation.

## Round-1 findings

| Id | Status | Where it closed, and what I checked |
|---|---|---|
| I1 | Closed | G5 "confirmed on fresh reads", §3 H, U5, test `a_kept_one_that_reads_ended_on_its_own_read_cancels_nothing`. The re-read is `fetchSubscription` (`stripe-webhook/subscription_read.ts:32-72`). It returns the whole object, so `status`, `cancel_at_period_end` and `metadata.account_id` can all be read. It throws a numeric status for any non-404, so G4's split between transient and definite failures can be built on it. G5 also keeps the earlier choice of which subscription to keep after the re-read, so a re-read can stop the guard but never turn it toward a different subscription. |
| I2 | Closed | G7 (d) stamps the row with `nowSeconds()`, taken when the read the row is written from returns. That is later than round 1 asked for, and safe. The stale check is `seenMs >= createdMs` (`handler.ts:349`), so every copy made before the read is skipped. Test: `a_late_copy_of_the_cancelled_duplicate_does_not_rewrite_the_row`. The clock difference between Stripe and the function is stated as an unverified known limit. |
| I3 | Closed | G3 and §8 pin the body of `saveCustomerId` in `index.ts` as text. This is the same method the file already uses for `isTester` (`billing-checkout/handler_test.ts:677-689`). `restPatch` with `return=minimal` and `restSelect` (`_shared/db.ts:41-45, 86-93`) are unchanged on today's `origin/main`. |
| I4 | Closed | G4 now has one rule, and G5 to G8, G10 and §5 all use it. The ended event under G7 (b) writes its own copy. Tests: `a_definite_list_refusal_writes_the_row_logs_one_line_and_answers_200` and `an_ended_event_with_a_refused_list_writes_its_own_copy`. Checkout keeps its 502 and says why (G2). That matches T1b, which answers 502 on every list failure (`billing-checkout/handler.ts:126-158`). One gap remains, the mark's definite refusal: see N2. |
| M1 | Closed | G8 states the order on each event, and test `a_guard_failure_on_checkout_completed_answers_502_before_any_send` covers it. It agrees with D6b's comment (`handler.ts:361-366`). |
| M2 | Closed | G2 "One exception", G3, §4 and the two order tests. The ordinary order agrees with `handler.ts:295-345`. |
| M3 | Closed | The `refunded` line keeps "in full" only on G0's answer to U1. §1 and G6 no longer promise the tax back. |
| M4 | Closed | G6 refunds only the remainder, under a key built from the payment's id and that remainder. A remainder of zero counts as refunded, and a definite refusal is read again before the outcome becomes `held`. Two tests. |
| M5 | Closed | `guard_stripe.ts` makes its own requests and imports only `formEncode` and `STRIPE_API_VERSION`. Both are exported (`_shared/stripe.ts:8, 82`). |
| M6 | Closed | §4 and §6 item 1 say the case is found only when the student writes in, and qualify the claim with U5. T4 carries the same text into the README. |
| M7 | Closed | §7 says where the guard sits among the releases. Question 6 puts the reading of the roadmap's rule to Quinn. |
| M8 | Closed | G6's reasons now cite `VISION.md:40-45` and the 2026-11-30 ruling. |
| M9 | Closed | A known limit under G8, which S-b's expectation now names. |

**The cross-document items asked of this note** are all applied:
- the deploy order with B2: §7 *The order with B2*, §8, §10 and question 6;
- `contract-reviewer` in §10;
- the terms change after B2's, in question 2;
- the upgrade sheet: §0 and S-a step 4, checked against `carried/account.js:9-11, 69-72, 200-210` and `ui_plans.rs:195`;
- the shared README section: the §7 row and T4. `cloud/supabase/README.md:32` is the Google connection heading and
  `:149` the Billing heading, so the two edits are in separate sections.

The other halves of these items belong to B2, site-env and rejoin, and I have not checked them here. In particular,
B2's D12 and D19 step 1 must still name the guard (see "Still open across documents").

**The code the revision relies on.** I re-read all of it in this worktree:
- `stripe-webhook/handler.ts:45, 224-226, 266-359, 361-399, 445`;
- `stripe-webhook/index.ts:50-87`;
- `billing-checkout/handler.ts:41, 56-158, 188, 295-345`;
- `billing-checkout/index.ts:39-70`;
- `_shared/stripe.ts:8, 82-127`;
- `_shared/price_catalog.ts:94` and the three functions' imports of it;
- `billing-jobs/handler.ts:31, 72`;
- `account/handler.ts:147-148`;
- `docs/reference/price-change.md:136-141`;
- `stripe-webhook/handler_test.ts:213, 710, 976, 1353`.

All of them say what the note says.

`origin/main` has moved from `d550ea45` to `5ffd854d` (PR #96, the auth 503 fix). That PR changes `authGetUser` in
`_shared/db.ts` and adds one line to the header of `_shared/entitlement.ts`, which shifts the cited `:21-22` to
`:22-23`. It does not touch `restPatch`, `restSelect`, `_shared/stripe.ts` or any billing function. Nothing the note
relies on changed, but the plan should cite line numbers from the new base.

## New findings (Minor)

**N1. G7 (d) changes what `entitlements.updated_at` means, and two comments still state the old meaning.**
- *Where:* G7 (d) and the `handler.ts` row of §7.
- *The conflict:* `stripe-webhook/handler.ts:45` says `updated_at` "carries the EVENT's `created`", and so does the
  applied migration's comment (`20260910000100_accounts.sql:93-94`). After the guard writes, it carries the
  function's clock.
- *What goes wrong:* the next person to read the stale guard trusts the comment and reasons about it wrongly. The
  migration cannot be edited, because it is applied, so the correction has to live somewhere else.
- *Fix:* T2 rewrites the comment at `handler.ts:45`. T4's README guard bullet says that a guard write stamps the
  row with the function's own clock. The migration stays as it is.

**N2. The I4 rule has no branch for a definite refusal of the mark.**
- *Where:* G6 step 2, G4's "On a write, G6 says what follows", and §5.
- *The conflict:* G6 gives a failure rule for the refund and for the cancel, but not for the mark. §5 covers only
  "The mark or the cancel, transient".
- *What goes wrong:* say the refund succeeds and the metadata write then answers a 4xx. That can be a key with the
  refund right but not the right to write subscriptions (U10), or Stripe's metadata limit. The implementer has to
  guess:
  - Answer 502. Every event for that account then fails for days, which is I4's failure confined to one account.
  - Cancel without the mark. No notice is sent, because the notice is keyed on the mark, so a refunded student is
    told nothing.
  - Stop. The refunded duplicate stays live and charges again at its next period.
- *Fix:* state one branch. Recommended: log "the guard could not mark (status)", go on with the cancel so that it
  charges nothing more, send no notice, answer 200, and list the case under §6 item 3. This is safe: under G7 (b),
  the unmarked `deleted` event cannot write over the kept subscription's live row. Test:
  `a_definite_mark_refusal_still_cancels_and_is_left_for_a_by_hand_notice`.

**N3. Two deliveries can still race on the row, and the guard never repairs it.**
- *Where:* G7 (e) and (c), and G9.
- *The conflict:* the stale check reads the row first and writes it after (`handler.ts:346-351`); the two steps
  are not atomic. Take a delivery about the duplicate B that read B as live before the mark (for example its
  `checkout.session.completed`, `:322-324`). It can pass the stale check before the guard's write under (c), and
  write after it.
- *What goes wrong:* the row names the cancelled B. The next guard run counts one live subscription, never looks
  at the row, and does nothing. The row stays on B until A's next event:
  - Settings shows B's plan;
  - `billing-jobs` re-reads B and skips it.

  The window is the milliseconds between the read and the write, so the case is rare. The same race already exists
  between any two events today.
- *Fix:* either state it as a known limit under G7, or add a rule: when the guard counts exactly one live
  subscription and the row's `stripe_subscription_id` names a different one, write the row from the counted one's
  re-read under (d). The rule would need its own test.

**N4. G2's failure "is logged by status only", but the helper G11 assigns it never sees a status.**
- *Where:* G2's "A failed or partial list", and G11.
- *The conflict:* `stripeGetFrom` answers `null` for every non-2xx and drops the status (`_shared/stripe.ts:125`).
  T1b, which uses the same helper, logs a fixed line instead (`billing-checkout/handler.ts:137`).
- *What goes wrong:* the implementer either drops the status the note asks for or adds a wrapper the note does not
  name.
- *Fix:* say "a fixed line, as T1b's", or name a wrapper in the style of `unloggedRefusals`. This is wording only.

## Still open across documents (not this note's to change)

- B2's D12 order and D19 step 1 must name the guard. B2 should deploy from a head that already contains the guard
  if the guard has merged, and never during the guard's staging proof. The guard's half is done.
- B2's T2, site-env's Files and rejoin's T3 should each name the other lane's section of the README or `app.md`
  that they edit.

## For Quinn

1. **N2, a definite refusal of the mark:** recommended, cancel anyway, send no notice, log the case for a by-hand
   follow-up, and answer 200. Stopping the charges matters more than the notice. The by-hand reply covers the
   notice, and answering 502 would stall the account's events for days.
2. **N3, the row race:** recommended, add the one-counted repair rule with its test, not just a known-limit line.
   It is one cheap row write, and it removes the last way the row can name a cancelled subscription.
3. **N1 and N4:** recommended, fix both in the plan as worded above. No decision is needed beyond that.
4. **Question 1, different plans:** recommended, keep the first. A choice that depends neither on status nor on
   plan is what makes H hold, and the notice offers the undo.
5. **Question 2, a yearly duplicate's refund:** recommended, yes: refund it, it does not use the money-back, and
   the notice says so. Any terms line goes into the change after B2's. The error is Knowlu's, and B2's text is
   frozen too early for the line to join it.
6. **Question 3, a log line enough for now:** recommended, yes for v0.4.2. Paid sign-ups are still gated, and for
   `held` the student's reply reaches Quinn.
7. **Question 4, the production proof on the trial path only:** recommended, yes. The refund path is proven in the
   sandbox (S-c), and in live mode it would move money and pay Link's fee.
8. **Question 5, ship even if the API cannot refund:** recommended, ship with every outcome `held`. The cancel alone
   stops every later charge, and the notice tells the truth.
9. **Question 6, a production deploy outside the tag:** recommended, yes, from a `main` commit before B2 merges.
   No app file changes, the money gap closes sooner, and the tag keeps its two Contract pieces. If B2 merges first,
   the guard rides the tag's billing-function deploy after the site deploy, and the guard does not count as a third
   Contract piece.
