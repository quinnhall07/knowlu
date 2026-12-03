# The second-subscription guard: code review (R1), 2026-12-02

Branch `feat/v042-guard`, the plan's section 4.5. Two reviewers read T1, T2a, T2b and T3 against
`docs/plans/2026-12-02-second-subscription-guard-plan.md`: `reviewer` (Opus 5.5, high) and `contract-reviewer`
(Opus 5.5, xhigh). Both returned PASS with fixes. Filed by the main session as returned (`contract-reviewer` cannot
write files); local folder paths were made repository-relative. The re-review is
`docs/reports/2026-12-02-guard-code-rereview.md`.

---

## reviewer

PASS

# R1 code review: the second-subscription guard (T1, T2a, T2b, T3)

Worktree ``, branch `feat/v042-guard`, diff `origin/main...HEAD` (commits 7269fcb2 G0 docs, 28519b66 + cad2822a T1, 478d9f35 T2a, a39af924 T2b, 945afa10 T3). Source: `docs/plans/2026-12-02-second-subscription-guard-plan.md` sections 4, 8 to 11, and its note `docs/specs/2026-12-01-second-subscription-guard-design.md` (G4 to G11). Read-only review: no build or test was run here. The gate results are the builders' (cloud gate green, 1786 passed, 0 warnings).

**Verdict: PASS with fixes.** There are four minor findings and no important ones. Each closes with a small, specified change or a line in the PR body.

## Gates and boundaries
- `git diff --name-only` names ten files under `cloud/supabase/functions/{stripe-webhook,billing-checkout}/` plus the plan and the G0 report. None is on the contract list, and nothing is under `_shared/`, `app/`, `engine/`, `migrations/` or `engine/tests/fixtures/`. No frozen reference is touched.
- No `\r` in any changed file at HEAD (LF).
- The price trap holds: no `$` before a digit, no decimal money, no `STRIPE_PRICE_`, no "per month" or "a month" in non-test code.
- No single-user assumption: test data is `a@example.invalid`, `acc-1` and invented `sub_`, `cus_`, `pi_` and `in_` ids. The G0 report records statuses and codes only.
- Existing tests: the only removed lines are the three `saveCustomerId` fakes' return type and the `billing()` doc comment, both allowed by 4.2, 4.4 and stop condition 2. The guard's defaults go into `billing()` and `trialDeps` only (`guardDefaults()`).

## T1: `guard.ts`, `guard_stripe.ts`
- **Ended, counted, kept and the clear case** follow G5 and Q1. `ENDED_STATUSES` is written once. Ties go to the smaller id. The kept one is chosen once from the list and is never re-chosen after a read.
- **Fresh reads before any refund** (review I1). A 2xx that is not a subscription is transient (2.4 a).
- **Refund**
  - It goes through G0's path: `invoices?subscription&status=paid`, then `invoice_payments?invoice`, then the payment intent's `latest_charge`.
  - The remainder is `amount - amount_refunded`, read just before the refund, and the code refuses to read a charge where `amount_refunded > amount`. A remainder of zero sends nothing.
  - The key is `knowlu_duplicate_<pi>_<remainder>`. Payment ids are deduplicated across invoices. **A refund can never exceed what remains on the charge.**
  - `idempotency_key_in_use` on the refund is transient (U3). Any other 4xx is read again: `refunded` if nothing remains, else `held`. A definite refusal of that read is `held` (2.4 g).
- **Mark, then cancel.** A definite mark refusal is recorded and the cancel still runs (Q7). The cancel is `DELETE ...?invoice_now=false&prorate=false` (U4) with no key. A refused cancel is read again: ended counts as done (U11), and a definite refusal is left for a by-hand fix with no 5xx. **The guard never creates a charge**, and the metadata-only POST cannot prorate.
- **`guard_stripe.ts`**
  - Every id is checked against the guard's own shapes before any request.
  - The version is sent on every call; the idempotency key goes on the refund only.
  - A refusal carries a status, a Stripe-shaped code or "network". A network error drops its message, which would name the URL. Nothing is logged.
  - It imports only `formEncode` and `STRIPE_API_VERSION`.
- All 21 plan-named tests are present, plus the m3 test and the three 2.4 readings.

## T2a: the webhook and the row (G4, G7, G10)
- **When the guard runs.** It runs after every early exit and on stale events, never on `trial_will_end`. No stored customer, or a customer that differs (an absent one included, 2.4 b), touches nothing and logs one line.
- **Row rules (a) to (f).**
  - (e) A live, unmarked event writes first, as before.
  - (a) A marked event never writes the row.
  - (b) An ended event lists first, then re-reads the earliest counted `active` or `trialing` one, else the earliest counted, and falls back to its own copy.
  - (c) After a cancel, the row is written from the kept one's fresh read.
  - (f) One counted, with the row on another: re-read and write.
  - (d) Each guard write is stamped `max(readAt, row stamp)`. The `currentUpdatedAt` comment is rewritten (N1).
- **Failures.** A transient one answers 502 before any send. A definite one, or a list that is not whole, keeps the event's own work, logs one line and answers 200.
- **Lines** are G10's. They carry the account id, event type, step, status and a code of Stripe's shape on a refund refusal. They never carry an id, a path or an address.
- **Wiring.** `index.ts` adds `accountCustomerId` (accounts, `select=stripe_customer_id`) and `currentSubscriptionId` (entitlements, `select=stripe_subscription_id`), both pinned as text, and uses the existing key. `chargeDate` is unchanged for `billing-jobs`.

## T2b: what the student is told (G8)
- **Order.** On `checkout.session.completed`: row, guard, confirmation, record. On a marked `customer.subscription.deleted`: list, notice, record. A failed send answers 502 with nothing recorded; a failed record after a send is logged with the account id only and answered 200. The notice ignores the stale check, and a deleted account is ignored first.
- **Skips.** There is no confirmation for a marked subscription or one this run settled, and no reminder when the fresh read carries the mark.
- **The text matches the plan word for word**: the subject, the opening, the Kept and Cancelled lines via `planWords` with the catalog's tax words, the three money lines (`refunded` without "in full", per U1), "This refund is for our mistake. It is not a money-back refund." (only for a yearly duplicate marked `refunded`), the reply line, and `CANCEL_LINES`, now one constant. The confirmation's bytes are unchanged. The opening is one line where the note's block wraps; the words are identical.
- `the_notice_holds_no_id` checks that no id, link, address or "monthly" appears.

## T3: checkout (G2, G3)
- **G2.** The list runs only for a stored customer, after D5 and before D4, on `/v1/subscriptions?customer=<enc>&limit=100`, built in `handler.ts` (2.3). Any `LIVE_STATUSES` item gives D5's 409 word for word (one shared constant now). A null, non-array, `has_more` or unreadable list gives a 502 "the payment provider did not list this account's subscriptions" and one fixed log line. Nothing is written in either case.
- **G3.** The store is `restPatch ... &stripe_customer_id=is.null`, then `restSelect`, pinned as text. If nothing reads back: a 502 with nothing more written. The losing request runs list, expiry, consent and session on the stored customer. The student-facing refusals reach the app unchanged (`account.rs` is not edited).

## Findings
- **M1 (minor), `stripe-webhook/handler.ts:466`, `:681`.** The confirmation skip uses a read taken before the guard ran. If another delivery's guard marks and cancels the duplicate between this run's read and this run's list, the duplicate's confirmation still goes, followed by the notice. Fix: when the list was whole and does not show `sub.id` live, read it again and skip on a mark or an ended status, with a test. Or, if Quinn prefers no code, name the race in T4's README beside M9.
- **M2 (minor), `stripe-webhook/guard.ts:313-318`.** The comment says every read precedes any refund, but payment reads are interleaved with refunds. With two payments, a definite refusal of the second read after the first refund leaves the duplicate partly refunded and live. Fix: correct the comment, or read every remainder before the first refund.
- **M3 (minor), commit a39af924.** The T2b trailer says Fable 5.2, while the plan assigns `cloud-engineer` on Opus 5.5. Fix: the PR body says who built T2b. No history rewrite.
- **M4 (minor), test-first record.** T1's first red was a compile failure plus six mutation runs. T3's `no_list_for_a_customer_made_and_stored_by_this_request` passed before its code (stop condition 1), and the builder proceeded on its own ruling. Fix: the controller ratifies both in the PR body. No code change.

## Notes (no change asked)
- A duplicate that answers 404 or a definite refusal on its own re-read stops the whole run (G4's rule), rather than being skipped while the run goes on to the next one (G5's wording). This matters only with three or more live subscriptions. G4 governs, and the test `a_transient_reread_failure_is_502_and_a_definite_one_changes_nothing` pins it.
- The checkout 502 sentence "the account's payment customer was not saved" is the builder's (2.4 f), in T1b's shape, with no id.
- G2 does not refuse `incomplete` or `paused` (per the plan). The webhook counts them, and an earliest one in either state leaves everything as it is, with a log line.

---

## contract-reviewer

PASS

# R1 code review: the second-subscription guard (T1, T2a, T2b, T3)

**Verdict: PASS_WITH_FIXES.** Two minor findings, both about process. Nothing Critical or Important.

**What was reviewed**
- Branch `feat/v042-guard` in ``: `git diff origin/main...HEAD` (merge base `27c9882c`), and each commit on its own: `7269fcb2` (G0, docs), `28519b66` and `cad2822a` (T1), `478d9f35` (T2a), `a39af924` (T2b), `945afa10` (T3).
- Measured against the plan `docs/plans/2026-12-02-second-subscription-guard-plan.md` (sections 2.4, 4, 5, 8, 9, 10, 11) and the note `docs/specs/2026-12-01-second-subscription-guard-design.md` (G2 to G11, §3).
- Nothing was built or run here. Bash was used only for git. The gate result is the builders': deno check and deno lint clean, `deno test` 1786 passed, 0 failed, 0 warnings.

## The repository checks

- **Contract list:** `git diff --name-only` names only:
  - `billing-checkout/{handler,handler_test,index}.ts`
  - `stripe-webhook/{guard,guard_stripe,guard_test,guard_stripe_test,handler,handler_test,index}.ts`
  - the plan, and the G0 report

  No contract-list file, nothing under `_shared/`, `app/`, `engine/`, `migrations/` or `engine/tests/fixtures/`. No frozen reference was regenerated. `app/src/account.rs` is named in the plan and not edited.
- **Line endings:** `git ls-files --eol` shows `i/lf w/lf` for every changed file, and `git diff --check` is clean.
- **Main has moved since the branch was cut:** `27c9882c..origin/main` holds only docs PRs (#112, #116, #121, #123, #124). `git merge-tree` gives a clean tree. The money-back amendment signed on main uses the notice's line, "This refund is for our mistake. It is not a money-back refund."
- **Engine checklist** (journal records, `journal::VIAS`, `ledger::dumps_value`, judge once, sync, credential shape): nothing under `engine/` or `app/` changed, so none of it is touched.
- **Single-user assumptions:** none. Tests use invented ids and `example.invalid` addresses. The G0 report holds no key and no real Stripe id.
- **Tests leave nothing:** every Stripe and database call is injected. No test reads a `STRIPE_*` value.

## T1: `guard.ts` and `guard_stripe.ts`

- **Ended statuses:** `ENDED_STATUSES` is written once. Its test pins it against `entitlementFromSubscription`'s `canceled` for every Stripe status, and checks that `guard.ts` imports no `handler.ts` and has no `console.`.
- **Counted and kept:** counted means this account's id and a status not ended. The kept one is the earliest `created`, then the smaller id, and status and plan play no part (Q1). `deliveries_that_see_different_lists_never_cancel_the_earliest` tries every subset and order of the list.
- **Fresh reads:** the kept one is read again first and must still be `active` or `trialing` and not cancelling. Each duplicate must still read live and carry the account id. The choice of kept one is never redone after a read (I1).
- **G6 order:** the invoice and payment reads come first; then the refund of each payment's remainder under `knowlu_duplicate_<pi>_<remainder>` (a remainder of nothing sends nothing); then the mark; then the `DELETE` with `invoice_now=false&prorate=false`.
  - A definite refund refusal reads the payment again: `refunded` if nothing remains, else `held`.
  - A definite mark refusal is recorded and the cancel still goes (Q7).
  - A refused cancel reads the subscription again: ended means done, a transient refusal is a 502, a definite one is left for a by-hand fix.
- **G4 failure rule:** network, 5xx, 429 and, on the refund only, `idempotency_key_in_use` throw `GuardTransient`. Any other 4xx, or an answer that cannot be read, is definite.
- **Section 2.4 readings, each with its test:**
  - (a) a 2xx re-read whose body is not a subscription is transient.
  - (g) a definite payment read before a refund changes nothing more.
  - (g) a definite payment read after a refused refund gives `held`, and the mark and the cancel still go.
- **`guard_stripe.ts`:**
  - It imports only `formEncode` and `STRIPE_API_VERSION`, and the test checks this as text.
  - Every call sends the version and the key; only the refund sends an idempotency key.
  - Every id is checked against its shape before any request (`sub_`, `cus_`, `in_`, and `pi_`, which is the payment kind G0 found).
  - A refusal throws only a status, a code (kept only if it is lower-case words and underscores) or "network". Nothing is logged.
  - The paths match G0's U2, U4 and U11 results.
- **Money (M):** a refund is never more than what remains. Redelivery finds a remainder of nothing or sends the same key. Two runs at once send the same key, and the loser gets "in use", which is transient. A disputed charge gives `held`, and a cancelled duplicate drops out of the default list, so it is never revisited.

## T2a: the webhook calls the guard, and the row follows the kept one

- **When it runs:** after every existing early exit, including the deleted-account exit before any Stripe call. It runs on stale events too, and never on `trial_will_end`.
- **Row rules:**
  - (e) a live, unmarked event writes the row first, exactly as before.
  - (a) a marked subscription never writes the row.
  - (b) an ended event first lists, then writes from a fresh read of the earliest active or trialing counted one, else the earliest counted one, else its own copy.
  - (c) after the guard acts, the row is written from the kept one's fresh read.
  - (d) a guard write is stamped `max(read time, row stamp)`.
  - (f) when exactly one is counted and the row names another, the counted one is read again and written from that read if it reads live and carries no mark.
- **Failure rule (I4):** a transient failure answers 502 with nothing recorded, after a live event's own write. A definite failure, or a list that is not whole, logs one line, keeps the event's own work and answers 200.
- **Log lines:** they match G10 word for word. Only the account id, the event type, a step, a status and, for a refund refusal, Stripe's code appear. `assertCleanLines` checks this.
- **Defaults:** only in `billing()` and `trialDeps`, as the plan allows. The stored customer is `confirmSub`'s and the list holds one counted subscription the row names, so (f) never fires in older tests. No existing assertion was edited.
- **`index.ts`:**
  - `accountCustomerId` reads `accounts` with `select=stripe_customer_id`.
  - `currentSubscriptionId` reads `entitlements` with `select=stripe_subscription_id`.
  - The guard is wired as `guardStripeFrom(stripeKey, globalThis.fetch)`, so there is no new secret.
  - The `accountEmail` pin still holds.
- **Section 2.4 (b):** an event whose subscription has no `customer`, or a customer that is not the stored one, touches no subscription and logs one line. The test covers both cases and an account with no stored customer.
- **Ledger rows:** I1 is `a_kept_one_that_reads_ended_on_its_own_read_cancels_nothing`. I2 is `a_late_copy_of_the_cancelled_duplicate_does_not_rewrite_the_row`. I4 is `a_definite_list_refusal_writes_the_row_logs_one_line_and_answers_200` and `an_ended_event_with_a_refused_list_writes_its_own_copy`. All are present.

## T2b: what the student is told

- **Order:**
  - On `checkout.session.completed`: the row, the guard, the confirmation, the record.
  - On a marked `customer.subscription.deleted`: the guard's list, the notice, the record.
  - A guard failure that answers 502 comes before any send.
- **Skips:** no confirmation for a subscription that carries the mark or that this run marked or cancelled. A reminder whose fresh read carries the mark is recorded, answered 200, and nothing is sent.
- **Notice under D6b's rules:**
  - A failed send answers 502 with nothing recorded, and the notice goes once on redelivery.
  - A failed record after a send logs the account id only and answers 200.
  - It does not wait behind the stale check.
  - A deleted account's event is ignored before it.
- **Notice text:**
  - The subject, opening, reply line and cancel lines are the note's words.
  - The Kept and Cancelled lines come from `planWords` with the catalog's tax words. The Kept line comes from the kept one in the guard's list, and is left out when the list is refused, not whole, or shows it ended.
  - The money line follows the mark. The `refunded` line has no "in full", per section 5's U1 result.
  - "This refund is for our mistake. It is not a money-back refund." appears only for a yearly duplicate marked `refunded`.
  - The notice holds no id and no link.
- **One constant:** `CANCEL_LINES` is written once and shared by the confirmation and the notice. `the_four_confirmation_texts` and the reminder's text are unedited, so their bytes are unchanged.

## T3: checkout asks Stripe, and stores a customer once

- **G2:**
  - It runs after D5's row check and before D4, and only for a stored customer.
  - The path is built in `handler.ts` as `/v1/subscriptions?customer=<encoded>&limit=100`, so `index.ts` holds no three-digit number.
  - The whole list is checked first: refused, no `data` array, `has_more` not `false`, or an item without a `sub_` id and a string status gives the 502 with the note's sentence and one fixed log line.
  - A status in `LIVE_STATUSES` gives D5's 409, word for word, and the sentence now comes from one constant.
  - Ended, `incomplete` and `paused` subscriptions are not refused.
- **G3:** `saveCustomerId` is a `restPatch` with `stripe_customer_id=is.null`, then a `restSelect` that reads the id back. The `index.ts` text test pins both.
  - Nothing read back gives a 502 and nothing more is written.
  - The losing request runs G2's list, then T1b's expiry, then the consent row and the session, all on the stored customer. A live subscription there is the 409 after its own customer.
- **Defaults:** `fakes()` and `testerDeps()` gain an empty list (the tester one records the call, which is stricter). The three `saveCustomerId` fakes now answer the id they were given. No other assertion changed.

## Readings checked and accepted (no change asked)

- **A duplicate's 404 or definite re-read stops the whole run** (`guard.ts:375`). G5 calls such a duplicate "left alone"; G4 says a definite read changes nothing more. The code follows G4 and the note's own test name, `a_transient_reread_failure_is_502_and_a_definite_one_changes_nothing`. The two readings differ only with three or more live subscriptions and a 404 by id, which Stripe does not give for a subscription it holds.
- **A kept one that answers 404 on its read** is logged as "Stripe refused a read, 404" rather than "the first is not active or trialing on its own read". Both are G10 reasons, and either way nothing is changed.
- **"two live subscriptions were left as they are" with fewer than two:** G10 uses this one line both for "a subscription on another customer" (including no stored customer) and for "Stripe refused a read". So an account with one subscription can still log it, if the production key lacks the list right (U10) or the stored customer is not the subscription's. That wording is the note's. It is worth knowing when following §6 item 3 by hand.

## Findings

### M1 (minor): T3 kept going past stop condition 1
- **Where:** `cloud/supabase/functions/billing-checkout/handler_test.ts:1366`, `no_list_for_a_customer_made_and_stored_by_this_request`, commit `945afa10`.
- **What happened:** the pre-T3 handler makes exactly the asserted calls (the gates, getPrice, `/v1/customers`, saveCustomerId, recordConsent, the session) with `cus_new` on the page, so the test passed before G2 existed. Plan section 10, stop 1, says to stop and report. The builder continued, and its stated reason was cut from the dispatch.
- **Fix (no code change):** the R1 report records that this negative test passes before G2 by construction, and that the main session waives stop 1 for it. It also records the mutation that makes it fail: a G2 that lists the customer this request just made, which adds `subscriptions:cus_new` to the calls and turns the 200 into a 409.

### M2 (minor): the T2b commit names Fable as co-author
- **Where:** commit `a39af924`.
- **What happened:** the trailer reads "Co-Authored-By: Claude Fable 5.2". Plan section 3 assigns T2b to cloud-engineer on Opus 5.5 at high, and the Authority bullet says nothing delegated runs on Fable. Every other code commit names Opus 5.5.
- **Why it matters:** the history of the task that writes the money notice says it was built on a model the plan excludes, and the record cannot tell whether the trailer is wrong or a delegated agent ran on the session's Fable definition.
- **Fix (no history rewrite):** the main session confirms which model built T2b and states it in the PR body and the R1 report. If a delegated agent ran on Fable, record that as a deviation from the plan's model ledger.

## Builders' first-failure claims

- **T1:** both files failed to type-check before the code existed. Six deliberate breakages of the finished code each failed a test.
- **T2a:** 15 of the 16 new tests failed first. The plan expected the "sends no notice" half to hold until T2b.
- **T2b:** 5 of 6 failed first. The order test was expected to pass, because T2a already placed the guard before the confirmation (plan 4.2).
- **T3:** see M1.
