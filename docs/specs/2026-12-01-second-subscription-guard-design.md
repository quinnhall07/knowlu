# The second-subscription guard: design note

**Status, 2026-12-02:** Quinn answered the eight questions of §12, each as recommended (the answer is under each
question); the plan is `docs/plans/2026-12-02-second-subscription-guard-plan.md`.

**Status, 2026-12-01:** round-1 review `docs/reports/2026-12-01-guard-review.md`; re-review
`docs/reports/2026-12-01-guard-rereview.md`, verdict PASS; open items applied as worded after the re-review;
not reviewed again.

Planner (Opus 5.5, xhigh), 2026-12-01. **Size: Contract**: it cancels subscriptions and refunds money. r1 also
had a code fact-check. §11 says what was done with each finding of both rounds. A plan with a fidelity ledger
follows this note (`docs/plans/`), as `CLAUDE.md` asks of Contract work.

**Authority.**
- Quinn, 2026-11-30: the guard is first in v0.4.2, with its own design note "because it cancels and refunds";
  until it ships, a duplicate is refunded by hand (`HANDOFF.md:107-110`).
- The gap it closes is the v0.4.1 note's D5, *Known limits*: "Two requests in the same instant, or a second
  checkout opened in the seconds between paying and the webhook's write, can still give two subscriptions;
  closing that needs a guard in the webhook, which is not built" (`docs/specs/2026-11-19-v041-pricing-design.md:225-228`).
- The by-hand repair it replaces: `cloud/supabase/README.md:198-205` ("read from the code and has not been run").
- Ruling of 2026-12-01 (Quinn, given in this lane's dispatch with each agent's model and effort; not in this
  worktree's files): only the main session runs on Fable, and every delegated agent runs at that day's model
  and effort. Where `CLAUDE.md`'s table differs, the ruling wins. The table still gives `planner` and `debugger`
  "the session's: Fable, high" (`CLAUDE.md:129`) and `docs-keeper` "Sonnet, medium" (`:133`). The ruling makes
  them Opus 5.5 at xhigh, and Sonnet 5.5 at high. The agents this note names: `reviewer` and `cloud-engineer`,
  Opus 5.5 at high; `contract-reviewer`, Opus 5.5 at xhigh; `docs-keeper`, Sonnet 5.5 at high.

**What I read.** `HANDOFF.md` §1; `VISION.md`; the v0.4.1 note (D5, D6, D6b, D11, §3, §5, §7) and plan (T1);
`billing-checkout`, `stripe-webhook`, `billing-jobs`, `billing-portal`, `account` and `_shared`
(`price_catalog.ts`, `stripe.ts`, `db.ts`, `entitlement.ts`, `http.ts`) with their tests; the billing
migrations; the cloud README's Billing section; the S1 report (`docs/reports/2026-11-27-v041-s1-managed-payments.md`);
`docs/reference/price-change.md`; `site/terms.html`; `site/privacy.html`; the roadmap's §5.8 and §6. For r2, also
the app's two checkout callers (`app/static/js/wizard.js`, `app/static/js/carried/account.js`) and their pins
(`app/tests/ui_plans.rs`).

**Limits of what I checked.** No shell, no Stripe page, no Dashboard. Every code fact is cited `path:line`
as read in this worktree (`origin/main`, `d550ea45`). `origin/main` has since moved (PR #96, the auth 503 fix;
PR #97, the billing log lines). PR #96 added one header line to `_shared/entitlement.ts`, so that file is cited
at its new lines (`:22-23`, `:80-82`, read on PR #96's branch). Every other cite is at `d550ea45`, and the plan
cites line numbers from its own base. Every claim about how Stripe or Link behaves is marked
`unverified` and numbered in §9 with the check that settles it. A sandbox read (G0, §8) settles most of them
before any code is written.

## 0. The problem, as the code stands

- **D5 asks the database, and the database learns late.** Checkout refuses a second subscription only when the
  account's `entitlements` row already names one in a live status (`billing-checkout/handler.ts:306-313`,
  read at `billing-checkout/index.ts:50-57`). Only the webhook writes that row, and only when Stripe's event
  arrives (`stripe-webhook/handler.ts:1-4, 350-352`).
- **Gap 2, a second page after paying.** T1b expires the customer's *open* pages before a new one is made
  (`billing-checkout/handler.ts:126-158, 342-345`). A page already paid is no longer open, so in the seconds
  before the webhook writes, a second press makes a second payable page. If the row has never named a
  subscription, that page carries a second trial too. An ordinary student can do this: after a page opens, the wizard turns the plan buttons back
  on and polls (`app/static/js/wizard.js:716-723`), and so does the upgrade sheet
  (`app/static/js/carried/account.js:204-210`; "a payment page that opened draws the buttons back",
  `app/tests/ui_plans.rs:195`). That sheet is raised only for an install with no account (`account.js:69-72`)
  and is held back while Settings is the route (`:9-11`). An attached profile has no plan buttons in Settings
  today (finding 4, the rejoin lane's).
- **Gap 1, two requests at once.** Both read no live row, both list no open page, both make one. Worse, when the
  account has no Stripe customer yet, each request creates its own and stores it with a plain `PATCH`
  (`billing-checkout/handler.ts:332-341`, `billing-checkout/index.ts:69-70`): the last write wins and the other
  customer is forgotten. Deletion and the portal see only the stored customer (`account/handler.ts:175-177`,
  `billing-portal/handler.ts:20-25`), so a subscription paid on the forgotten one survives account deletion.
  The wizard sends one press at a time (`wizard.js:702-711`), so this needs two windows or a modified client,
  but the server must not rely on that.
- **Two subscriptions also corrupt the row.** `entitlements` holds one row per account (`20260910000100_accounts.sql:25-26`),
  written from whichever subscription's event is newest (`stripe-webhook/handler.ts:340-352`). The gate reads
  only its status (`_shared/entitlement.ts:22-23, 80-82`). So cancelling one of two can leave the row
  `canceled` while the other still charges: the README's by-hand repair exists for exactly that (`README.md:200-204`).

## 1. What changes for the student

- **A second press after paying** is refused by checkout with D5's existing sentence, "This account already has
  a subscription. Manage it in Settings, then Membership." (`billing-checkout/handler.ts:311`). The app already
  shows a refusal's own sentence (`app/src/account.rs:210-217, 1285`; `wizard.js:718`; `carried/account.js:208`);
  no app change.
- **If two subscriptions still happen**, within seconds the later one is cancelled, what it charged is refunded
  (whether the tax comes back too is U1), and the student gets one email saying which was kept, which was
  cancelled and what happened to the money (G8). Settings shows the kept one.
- **Nothing changes** for anyone with one subscription, a comp grant, or no subscription.

## 2. Decisions, each with its reason

**G1. The guard lives in three places, and none of them is a database lock.**
1. *Checkout asks Stripe* whether the account already has a subscription (G2). This closes gap 2 where it opens.
2. *Checkout stores a customer once* (G3). This closes the two-customer half of gap 1, which the guard,
   deletion and the portal all depend on.
3. *The webhook is the backstop* (G4 to G8). It cancels and refunds whatever duplicate still gets through: two
   pages made at the same instant and both paid, a Stripe list that lags, or a path nobody foresaw.

*Reasons.*
- The webhook sees every subscription Stripe creates for an account, whatever happened at checkout, and it is
  already the only writer of `entitlements` (`stripe-webhook/handler.ts:1-4`). So the backstop belongs there.
- Prevention at checkout is still worth having: a refusal moves no money and confuses nobody, while every
  duplicate the webhook catches costs a refund and an email.
- **No database lock or constraint.** The payment happens minutes later on Stripe's page, and no database lock
  can span that. A constraint cannot refuse a subscription Stripe has already created, and the one row per
  account (`20260910000100_accounts.sql:25-26`) cannot even hold a second one to refuse. A claim table at
  checkout would need a migration and would still leave gap 2 and list lag to the webhook.

**G2. Checkout refuses when Stripe shows a live subscription.**
- **When.** After D5's row check (`billing-checkout/handler.ts:306-313`) and before D4's price read (`:315-330`),
  and only when the account already has a stored customer. **One exception:** a request that loses G3's store
  race learns of the stored customer only after D4 and after making its own. It runs G2's list then, after the
  conditional store and before T1b's expiry (G3).
- **What.** One list of that customer's subscriptions, at most 100. A subscription in one of D5's own live
  statuses gets the 409 with D5's sentence, word for word. It is the same `LIVE_STATUSES` constant (`:41`:
  `active`, `trialing`, `past_due`, `unpaid`), so checkout keeps one live list and the README's 409 bullet
  (`README.md:162-165`) stays true.
- **Why D5's list and not "anything not ended".** The sentence sends the student to Manage subscription, which is
  right only for those four. An `incomplete` or `paused` subscription gives no access (`_shared/entitlement.ts:22-23`),
  and refusing on it would turn away a student whose first payment did not go through, if Stripe left that
  attempt `incomplete`, until Stripe expired it. If such a subscription later turns live beside a new one, the
  webhook keeps the earlier one and cancels the later (G5).
- **No account id is required on the subscription.** The stored customer belongs to this account alone
  (`stripe_customer_id` is unique, `20260910000100_accounts.sql:19`). Refusing broadly is safe because a
  refusal moves no money. The webhook cancels narrowly (G5).
- **A failed or partial list** (any non-2xx, the network, a list whose `has_more` is not `false`, an item without
  a subscription-shaped id and a string status) answers 502, "the payment provider did not list this account's
  subscriptions". On the ordinary path it comes before T1b's expiry, the consent row and the session. On the
  losing path it comes after the request's own unused customer and still before the rest. Nothing else is
  written. It is logged as one fixed line, as T1b's list failure is (`billing-checkout/handler.ts:137`) (re-review
  N4): `stripeGetFrom` answers `null` for every non-2xx and keeps no status (`_shared/stripe.ts:125`).
  - *Why a 502 here, when the webhook answers 200 to a refusal that will not clear (G4).* At checkout a
    refusal costs the student one more press and moves no money. In the webhook, a 502 that never clears
    would stop every entitlement write.
- **Unchanged:** the trial rule (a trial only when the row never named a subscription, `:309, :313`), T1b, and
  every refusal's place before the consent row (v0.4.1 note §5, `:990-993`).
- *Reason.* By the time a student can press again, Stripe has created the first subscription (U5), even though
  the webhook has not written it yet. The cost is one Stripe call per checkout by a returning customer.

**G3. A customer is stored once.**
- The plain `PATCH` (`billing-checkout/index.ts:69-70`) becomes a conditional store in two calls, both through
  `_shared/db.ts`'s existing helpers, so that file does not change:
  1. `restPatch` (`_shared/db.ts:86-93`) with the filter `id=eq.<account>&stripe_customer_id=is.null`;
  2. `restSelect` (`:41-45`) of the account's `stripe_customer_id`.
  Postgres checks the `is.null` filter again on a row another request has just updated, so of two stores at
  once only the first changes the row. The read then returns the id the account holds. A `PATCH` that matches
  no row is a success, not an error (U12).
- `Deps.saveCustomerId` (`billing-checkout/handler.ts:188`) returns that id instead of `void`. The three test
  fakes that implement it (`billing-checkout/handler_test.ts:88, 538, 629`) change with it. An account that
  reads no id after the store answers 502, and nothing more is written.
- If another request stored one first, this request uses the stored one and treats it as any existing
  customer. **Its order is the one exception to "every refusal before the customer"** (§4): customer, conditional
  store, G2's list, T1b's expiry, then the consent row and the session as today, all on the stored customer.
- The customer this request created stays in Stripe, unused, with no page and no subscription. Knowlu never
  deletes Stripe customers (`account/handler.ts:92-94`), so nothing about retention changes.
- *Reason.* "One account, one customer" is what makes the guard's list (G4), the delete's list
  (`account/handler.ts:175-177`) and the portal (`billing-portal/handler.ts:20-25`) complete.
- **The test that fails without it** (review I3). `index.ts` is never run by a test, so a fake `saveCustomerId`
  in the handler test would pass over today's plain `PATCH`. `handler_test.ts` therefore reads `index.ts` as
  text and pins `saveCustomerId`'s body: the `is.null` filter, then the read of `stripe_customer_id`. It
  already does this for the tester view (`billing-checkout/handler_test.ts:677-689`; `index.ts:39-40`).

**G4. When the webhook guard runs, and what it reads.**
- **On every event of the types that write the row today:** the three `customer.subscription.*` events,
  `checkout.session.completed` and `invoice.payment_failed` (`stripe-webhook/handler.ts:266-270, 312-321`). It
  runs after the subscription is in hand, whether or not the stale guard skipped this event's own write: a
  stale event can be the only one that arrives after the second subscription exists. It never runs on
  `trial_will_end`, which writes nothing.
- **After the existing early exits, unchanged:** the signature, the parse, the type filter, the event-id check,
  duplicates, a missing account id and a deleted account (`:276-304`).
- **What it reads.** The account's stored customer, `accounts.stripe_customer_id`. This is a new read for the
  webhook, by account id, as a dependency of its own (`accountCustomerId`). It is not folded into
  `accountEmail` (`stripe-webhook/index.ts:80-87`), whose body `handler_test.ts:973-976` pins to `select=email`.
  Then one list of that customer's subscriptions, at most 100. A list whose `has_more` is not `false`, or that
  holds an item it cannot read, is **not whole** (the delete's rule, `account/stripe_delete.ts:240-258`).
- **It does nothing to any subscription, and logs one line,** when the account has no stored customer or when
  the event's subscription belongs to another customer.
- **One rule for every Stripe failure in the webhook's guard** (review I4). G5 to G8, G10 and §5 use it:
  - *Transient:* the network, a 5xx, a 429, and on the refund Stripe's answer that the same key is in use
    (U3). The answer is 502, so Stripe redelivers.
  - *Definite or not whole:* any other 4xx (a 404 included), or a list that is not whole. On a read (the list,
    a re-read, the invoice read), the guard changes nothing more and logs one "left as they are" line (G10).
    The event's own work still happens: its row write (G7 e, or its own copy under G7 b) and its mail (G8).
    Then it answers 200. On a write, G6 says what follows: a refused refund is read again and may be `held`,
    a refused mark is logged and the cancel still goes ahead, and a refused cancel is read again.
  - *Why.* A refusal that never clears would otherwise answer 502 to every event of every account. A
    restricted key without the list right (U10) is enough. Stripe would retry each event for days and could
    disable the endpoint (`stripe-webhook/handler.ts:51-52`), and then no entitlement write would land for
    anyone. Leaving a duplicate as it is, logged, keeps M and H; §6 item 3 picks it up by hand.
- *Reason.* The event only names the account. Every decision comes from Stripe's list and reads by id as they
  stand now (G5), never from the event's copy. So a late, repeated or replayed event can only make the guard act on what Stripe shows
  at that moment, and that can never be a subscription that is not a duplicate (H, §3). The signature check
  (`_shared/stripe.ts:59-71`) already refuses a forged event.

**G5. Which subscriptions count, and which one is kept.**
- **Counted:** listed subscriptions whose `metadata.account_id` is this account (checkout sets it,
  `billing-checkout/handler.ts:211`) and whose status has not ended. A subscription without that id is never
  counted and never touched. That includes one whose id Link's data deletion removed (roadmap `:1096`).
- **Kept: the earliest `created`, with a tie going to the smaller id.** Neither field ever changes, so every
  delivery, in any order, keeps the same one.
- **The guard acts only in the clear case:** two or more are counted, and the kept one is `active` or
  `trialing` and not set to cancel at period end. In any other case it changes nothing and logs one line (§6).
- **The clear case is confirmed on fresh reads, not on the list's statuses** (review I1). A list can trail a
  change just made (`account/handler.ts:147-148`). So before any refund the guard re-reads the kept one and
  each duplicate by id, through the webhook's existing strict read (`fetchSubscription`,
  `stripe-webhook/subscription_read.ts:32-72`).
  - It goes ahead only if the kept one still reads `active` or `trialing` and not set to cancel. Otherwise it
    changes nothing and logs one line.
  - A duplicate goes ahead only if it still reads live and still carries this account's id. One that reads
    ended is left alone.
  - A 404 or another definite answer counts as "does not read live"; a transient failure is 502 (G4's rule).
  - After a re-read the guard never picks a different one to keep. The earliest stays the earliest, so the
    re-read can only stop the guard, never point it at another subscription.
  - *Why.* §6 item 4's by-hand path cancels the kept one A, and the student subscribes again (B). A lagging
    list can still show A as `active`, with the earlier `created`. Without the re-read, the guard would keep A
    and refund and cancel the honest B.
- *Why the earliest.* The first subscription is the one D5 would have allowed, and the later one is the one D5
  exists to refuse. An honest subscriber's only subscription is always the earliest.
- *Why not by status or plan.* Status can change between two deliveries, so two deliveries could each keep a
  different one and between them cancel both.
- *Why not the stored id, as the README's by-hand rule does* (`README.md:199-200`). The stored id follows the
  newest event, so two deliveries can read different ids.

**G6. What happens to each duplicate, after G5's re-reads, in this order: refund, mark, cancel.**
1. **Refund.**
   - Every paid invoice of the duplicate with an amount above zero is refunded through the payment behind it
     (U2). Whether a refund returns the tax Link collected is U1; the notice's words wait on that answer (G8).
   - **Only what remains is refunded** (review M4): the amount paid minus what is already refunded, read from
     the payment just before. A remainder of zero counts as refunded, and no refund is sent.
   - One refund per payment, for the remainder, sent with an idempotency key made from the payment's id and
     the remainder. Two runs that read the same remainder send the same key. If Link has partly refunded the
     payment in between, the new remainder gets a new key, rather than Stripe's refusal of a reused key with
     different terms (U3).
   - A trial, or a 100% promotion code, charged nothing, so there is nothing to refund.
   - **A transient failure** answers 502 (G4's rule). Nothing is marked or cancelled, and Stripe redelivers.
   - **A definite refusal** is any other 4xx: a disputed charge (U3), Managed Payments refusing a refund made
     through the API (U1), or a key without the refund right (U10). The guard reads the payment again. If
     nothing remains, the outcome is `refunded`; this covers Stripe's answer that the payment is already
     refunded (U3). Otherwise the outcome is `held`. No further refund is tried, the mark and the cancel still
     go ahead, and the log line names the status and Stripe's error code.
2. **Mark.** One metadata key, `knowlu_duplicate`, set to `nothing_charged`, `refunded` or `held`. Only that key
   is written. Stripe merges metadata, so `account_id` is untouched; this is the move's rule
   (`billing-jobs/handler.ts:70-72`). Writing the same value twice gives the same state, so it needs no key.
   - **A transient failure** answers 502 (G4's rule). The redelivery finds nothing left to refund, then marks
     and cancels.
   - **A definite refusal** (re-review N2) is any other 4xx: for example, a key that may refund but may not
     write subscriptions (U10). The guard logs "the guard could not mark (<status>)" (G10) and goes on with the
     cancel, so the duplicate charges nothing more. No notice goes, because the notice is sent only on a
     marked cancel (G8). The answer is 200, and §6 item 3 sends the notice by hand. The row stays safe: under
     G7 (b), the unmarked `customer.subscription.deleted` cannot write over the kept subscription's live row.
     Test: `a_definite_mark_refusal_still_cancels_and_is_left_for_a_by_hand_notice`.
     - *Why not 502, and why not stop.* A 502 that never clears stalls every event of the account for days.
       Stopping leaves the refunded duplicate live, to charge again at its next period. Stopping the charges
       matters more than the notice, and a by-hand message covers the notice (question 7).
3. **Cancel at once:** an immediate cancel (a `DELETE`) with no proration and no final invoice (U4). It
   carries no idempotency key: Stripe may ignore a key on a `DELETE` (U11). A repeat is made safe by the read
   that follows a refusal, not by a key.
   - If Stripe refuses, the guard reads the subscription again. Ended means done.
   - Otherwise a transient refusal answers 502. A definite one is logged for a by-hand fix and answered 200
     (G4's rule).

*Reasons.*
- **Refund before cancel.** While the duplicate is live, every redelivery finds it again and finishes the
  job. Once it is cancelled, Stripe's default list leaves it out (`account/stripe_delete.ts:215-216`), so a
  refund still owed after the cancel could be lost.
- **At once, not at period end.** The duplicate gives the student nothing the kept subscription does not. At
  period end it would stay live for weeks, refused by every check and counted by every guard run. The terms
  already end access the day of a refund (`site/terms.html:85`).
- **Refunds happen automatically, not on request.**
  - Quinn's ruling says the guard refunds (`HANDOFF.md:107-110`).
  - For a 4-week duplicate the terms already promise the refund: case (b), "charged twice for the same
    period" (`site/terms.html:98`), and here Knowlu caused it.
  - **No terms case covers a yearly duplicate.** Cases (a) to (d) are about 4-week charges, and the only
    yearly refund the terms name is the money-back (`:97`). The guard refunds it anyway, because the error is
    Knowlu's. Question 2 asks Quinn to confirm this, and that it does not use the money-back.
  - The student should not have to ask.
- **Acting without asking.** `VISION.md:40-45` (commitment 5) says that what Knowlu notices is proposed, and
  waits for the student. The 2026-11-30 ruling decides this case: the duplicate charges money for every period
  it stays live, so it cannot wait for an answer. The notice's "reply to this message and we will sort it out"
  is the undo.
- **Whose refund it is.** Under Managed Payments, Link is the seller of record, but KNOWLU LLC "makes the
  promises in these terms, including the refunds below" (`site/terms.html:80`). The v0.4.1 note records,
  from the audit and not from a run, that Knowlu can refund from the Dashboard (`docs/specs/2026-11-19-v041-pricing-design.md:825`).
  The S1 report made no test refund (`:55-57`). Whether the API may refund a Managed Payments charge is
  therefore U1.
  - **If G0 shows the API is refused,** every duplicate's outcome is `held`. Quinn refunds by hand, and the
    guard still cancels (question 5).

**G7. The row follows the kept subscription.**
- (a) A subscription carrying the mark never writes the row.
- (b) An ended subscription does not write over an account that still has a counted live subscription.
  - This applies only to a write the stale guard lets through; a stale event is skipped as today.
  - For such an event the guard's list runs first. The row is written from the earliest counted live
    subscription that is `active` or `trialing`, or, if none is, from the earliest counted live one.
  - That one is re-read by id first (as in G5), and the row is written from the read, only if it still reads
    live. Otherwise the event's own copy is written, as today. A row written from a list that lags would last
    longer now that (d) makes older events stale.
  - Choosing by status is safe here, unlike in G5, because a row write cancels nothing.
  - Under G4's rule, a definite refusal or a list that is not whole writes the event's own copy, as today,
    and logs one line. A transient failure answers 502 with nothing written.
- (c) After the guard cancels duplicates, the row is written from the kept one's re-read (G5).
- (d) **Every write under (b), (c) and (f) is stamped with the guard's own clock** (review I2): `deps.nowSeconds()`,
  taken when the read the row is written from returned, and never earlier than the row's stamp.
  - This changes what `entitlements.updated_at` means (re-review N1). After a guard write it carries the
    function's clock, not the event's `created`. Two comments state the old meaning: `stripe-webhook/handler.ts:45`
    and the applied migration's (`20260910000100_accounts.sql:93-94`). T2 rewrites the first. The migration is
    applied and stays as it is, so T4's README guard bullet says that a guard write stamps the row with the
    function's own clock (§7).
  - Every event created before that read is then stale (`stripe-webhook/handler.ts:340-352`). So a late copy
    of the cancelled duplicate, made before the mark (its `customer.subscription.created`, say), can no longer
    rewrite the row to name it.
  - Today's handler already stamps with its own clock when an event has no `created` (`:299`).
  - *Known limit.* An event about the kept subscription created within the clock difference between Stripe and
    the function is skipped as stale. I expect that difference to be under a second (`unverified`; the
    signature check, which reads the same clock, only shows it is under five minutes, `_shared/stripe.ts:64-68`).
    The next event about that subscription writes the row again.
- (e) An event about a live subscription is written first, exactly as today; then the guard runs. So an honest
  subscriber's access never waits on the guard's list.
- (f) **The row is moved off a subscription the guard does not count** (re-review N3).
  - *The race.* The stale check reads the row's stamp and writes afterwards (`stripe-webhook/handler.ts:346-351`),
    and the two steps are not atomic. A delivery about the duplicate that read it as live before the mark (its
    `checkout.session.completed`, `:322-324`, say) can pass the check before the guard's write under (c), and
    write after it. The row then names the cancelled duplicate.
  - *The rule.* When the guard counts exactly one live subscription and the row's `stripe_subscription_id` names
    a different one, the counted one is re-read by id (as in G5), and the row is written from the read, stamped
    under (d). A subscription carrying the mark is never written, as (a) says. A re-read failure follows G4's
    rule.
  - *The new read.* The webhook reads only the row's `updated_at` today (`stripe-webhook/index.ts:50-60`). The
    row's subscription id is a dependency of its own, `currentSubscriptionId`, which reads `entitlements` by
    account id with `select=stripe_subscription_id`. The column is `20260910000200_billing_jobs.sql:13`.
  - *Why.* Without the rule, the row stays on the cancelled duplicate until the kept one's next event. Settings
    shows the duplicate's plan, and `billing-jobs` re-reads the duplicate and skips it (its view reads the row's
    id, `20260910000200_billing_jobs.sql:23`). The window is milliseconds, and the same race already exists
    between any two events today. But the repair costs one row read and, rarely, one write, and it removes the
    last way the row can name a cancelled subscription (question 8).
- *Reason.* Only `active` and `trialing` let the cloud work for an account (`_shared/entitlement.ts:22-23`). A
  `canceled` row written over a live subscription locks out a student who is paying. This is the repair the
  README now does by hand (`README.md:200-204`).

**G8. What the student is told, and by which message.**
- **The order on each event** (review M1). D6b's rule is that after a send nothing answers 5xx, or Stripe's
  retry mails twice (`stripe-webhook/handler.ts:361-366`). So:
  - on `checkout.session.completed`: the row write (G7 e), then the guard, then the confirmation, then the
    record. A guard failure that answers 502 comes before any send.
  - on the marked `customer.subscription.deleted`: the guard's list, which also gives the Kept line, then the
    notice, then the record.
- **The duplicate gets no Knowlu confirmation and no trial reminder, once the guard has seen it.** A
  subscription that carries the mark, or that this run cancelled, is skipped by D6b and D6. The existing
  status checks already skip a cancelled one (`stripe-webhook/handler.ts:380, 445`). The kept one's
  confirmation goes as today.
  - *Known limit* (review M9). If the duplicate's `checkout.session.completed` is handled while Stripe's list
    does not yet show the other subscription (U5), the guard counts one, and the duplicate's confirmation goes.
    The notice follows when a later event's guard run cancels it.
- **One new email, the duplicate notice.** It is sent on the duplicate's `customer.subscription.deleted` when
  the subscription carries the mark, to the account's own address. Its rules are D6b's
  (`stripe-webhook/handler.ts:361-399`):
  - a failed send answers 502 and records nothing, so Stripe redelivers;
  - after a send, nothing answers 5xx;
  - it does not wait behind the stale guard, as the confirmation does not
    (`docs/specs/2026-11-19-v041-pricing-design.md:293-295`);
  - for a deleted account it is never sent, because the event is ignored first (`:304`).
- **The text** is built beside the other two mails.
  - The Kept and Cancelled lines are `planWords` (`:115-127`), as both mails' plan lines are.
  - The two cancel lines are the confirmation's (`:207-208`). Today the two mails do not share theirs: each
    writes its own, and the reminder's say "To cancel before then" (`:173-174`). So the plan moves the
    confirmation's pair into one constant, used by the confirmation and the notice and written once. A test
    pins it the way the promotion sentence is pinned (`PROMOTION_LINE`, `:145-146`; `handler_test.ts:1763-1769`).
    The confirmation's bytes do not change.
  - The amounts below are today's catalog's, for illustration:

  ```
  Subject: We cancelled a second Knowlu subscription

  Your account had two Knowlu subscriptions, started moments apart. You need only one, so we kept the one
  you started first and cancelled the other straight away.

  Kept: Knowlu, Every 4 weeks, $12.99 every 4 weeks, plus tax where it applies.
  Cancelled: Knowlu, Yearly, $84.37 once a year, plus tax where it applies.
  <one money line>
  [This refund does not use your yearly money-back guarantee.]

  If you meant to keep the other one, reply to this message and we will sort it out.

  To cancel, open Knowlu and go to Settings, then Membership, then
  Manage subscription, or reply to this message and we will cancel it for you.
  ```

  - The money line comes from the mark:
    - `nothing_charged`: "The cancelled one had not charged you anything."
    - `refunded`: "Its charge is refunded in full, to the card or account you paid with." **The words "in
      full" depend on U1** (review M3): they stay only if G0 shows that a refund made through the API returns
      the tax Link collected. If it does not, the line drops "in full". The plan's ledger carries this
      dependency.
    - `held`: "Its charge has not been refunded yet. Reply to this message and we will refund it." The
      student's reply is what reaches Quinn, so the promise does not rest on someone reading a log
      (question 3). A guard run follows the duplicate's creation by seconds, long before a bank dispute could
      be opened, so in practice `held` means U1 or U10.
  - The bracketed line comes only for a yearly duplicate whose charge was refunded (question 2).
  - The Kept line comes only while the kept one is live in the list. When the list is refused or not whole
    (G4's rule), the notice goes without it.
  - The notice carries no id, no link and no "monthly".
- **No terms or privacy change.** The privacy page already says Resend sends "our account and billing email
  (sign-in codes, reminders, notices)" (`site/privacy.html:133`). The terms list the emails Knowlu promises
  (`site/terms.html:88-94`), and this one is a notice about the student's own money.
- **Link may email too.** In live mode Link mails its own messages (`HANDOFF.md:88-89`); whether it mails on
  a cancel or a refund is U8.

**G9. Idempotency and order.**

| What happens | Why nothing goes wrong |
|---|---|
| The same event is delivered twice | Duplicates are dropped after the signature, the parse, the type filter and the event-id check, and before any read or write (`stripe-webhook/handler.ts:276-298`). |
| Two deliveries run at the same moment (one event twice, or two events) | Both keep the same subscription (G5). Both read the same remainder and send the same refund key (G6), and Stripe refuses more refund than was paid (U3). |
| Events arrive out of order | Decisions read Stripe now, never the event's copy. A marked subscription never writes the row. The guard's stamp makes every event older than its read stale (G7 d). |
| A delivery passes the stale check before the guard's row write and writes after it (re-review N3) | The next guard run counts one live subscription, finds the row on another, and writes the row from the counted one's re-read (G7 f). |
| A run stops halfway (timeout, 502) | On redelivery each step finds its own work done: the refund by its remainder read (zero means done) and its key, the mark by its value, the cancel by the ended status. |
| The notice's send fails | 502 and nothing recorded, as D6b. A double send has D6b's known limits (`docs/specs/2026-11-19-v041-pricing-design.md:323-327`). |

**G10. What is logged.**
- **One line per outcome:** `stripe-webhook: <account id>: a second subscription was cancelled (<outcome>)`, or
  `... two live subscriptions were left as they are (<reason>)`, where the reason is one of: the first is not
  active or trialing on its own read, the first is set to cancel, a subscription on another customer, the list
  was not whole, Stripe refused a read (with its status), the cancel was refused.
- **A failed step:** `stripe-webhook: <event type>: the guard could not <list|re-read|read the invoices|refund|mark|cancel>
  (<status or network>)`. A definite refund refusal adds Stripe's error code. The guard parses only `error.code`
  from the body and keeps it only if it is lower-case words and underscores; Stripe's codes are, and an id never
  is (`account/stripe_delete.ts:43-46`). Nothing else of the body reaches a log.
- **Never logged:** a Stripe id, a request path, an address, Stripe's error body, or any error's message.
  `stripePostFrom` logs the path and Stripe's body of a refused call (`_shared/stripe.ts:96-99`, finding 9), so
  the guard's calls do not go through it (G11). The precedents are `subscriptionReader`, which never reads a
  refused body and throws a status or "network" (`stripe-webhook/subscription_read.ts:39-52`), and
  `unloggedRefusals`, which logs by status alone (`billing-checkout/handler.ts:71-79`). The delete's
  `deleteFetch` is not a precedent: it logs Stripe's body, cut short and redacted (`account/stripe_delete.ts:132`).
- The account id is allowed, as D6 already allows it (`docs/specs/2026-11-19-v041-pricing-design.md:269-270`).

**G11. No migration, and no change under `_shared/`.**
- The mark and its outcome live in Stripe's metadata. The row, its statuses (`20260910000100_accounts.sql:28`)
  and `webhook_events` are unchanged.
- The new Stripe calls live in the two functions' own folders. `_shared/stripe.ts` has no DELETE and sends no
  idempotency key (`:84-127`), but changing it would rebundle seven functions. Item (c) of v0.4.2, finding 9,
  may edit its log line, and keeping it untouched here keeps the two lanes' files apart.
- **The webhook's new calls make their own requests** (review M5). `stripe-webhook/guard_stripe.ts` imports
  only `formEncode` and `STRIPE_API_VERSION` (`_shared/stripe.ts:8, 82`). It sends the version on every call
  and an idempotency key on the refund only (G6). It logs nothing itself: it throws an error carrying a status,
  a Stripe error code or "network", and the handler writes the one line (G10). G5's re-reads are the existing
  `fetchSubscription`. Checkout's one new call, G2's list, goes through `stripeGetFrom`, as T1b's list does
  (`billing-checkout/index.ts:61-62`); that helper logs nothing (`_shared/stripe.ts:117-127`).
- **Id shapes.** Every id the guard puts into a path, a query or a form is first checked against a shape: a
  subscription (`sub_`), a customer (`cus_`), an invoice (`in_`), and the payment kind U2 finds. The shapes
  are the guard's own, in its folder. The delete defines only the first two (`account/stripe_delete.ts:35-37`),
  and importing them would tie the webhook's deploys to `account/` (`README.md:188-190`).
- **One list of ended statuses for the webhook.** "Ended" (`canceled`, `incomplete_expired`) is written once
  in `guard.ts`, and a test pins it to the two statuses the row already maps to `canceled`
  (`stripe-webhook/handler.ts:224-226`). The delete keeps its own copy (`account/handler.ts:88`), in another
  function.
- `STRIPE_API_VERSION` is imported, never changed (`:82`).

**G12. Where the guard stops.**
- It refunds only the duplicates it cancels. A refund or dispute made anywhere else still changes nothing about
  access; that is C12, in v0.5.0 (roadmap `:629, :1096`; v0.4.1 note §7, `:1218`).
- It never touches a comp grant (`20261020000500_testers.sql:76-87`).
- It never changes which subscription the student keeps beyond G5.

## 3. The two invariants, and how each path keeps them

**M. Money moves at most once, and only back to the student.**
- The guard never creates a charge. Its cancel has no proration and no final invoice (G6, U4), and it never
  updates the kept subscription.
- It refunds only payments of a subscription it is cancelling as a duplicate in that same run (G6).
- **At most one refund by the guard per payment, and never more than was paid**, held three ways:
  1. only the remainder is refunded, read from the payment just before; a remainder of zero sends nothing;
  2. an idempotency key made from the payment's id and that remainder, so Stripe answers a repeated request
     with the first refund (U3);
  3. Stripe's own refusal to refund more than was paid (U3).

| Path | What keeps M |
|---|---|
| The refund succeeded but its answer was lost; Stripe redelivers within minutes | The remainder read now shows nothing left. If it ran before the refund landed, the same key replays the first refund. |
| Two deliveries refund at the same moment | Both read the same remainder and send the same key: one wins, the other gets "in use", answers 502, and on redelivery reads nothing left. |
| A redelivery days later, after the key has expired (U3) | The remainder read shows nothing left, and Stripe's cap refuses an excess. |
| Link refunded the charge first, in whole or in part | The remainder is what Link left, or zero. A refusal is read again (G6). This holds if Link's refunds go through the same payment (U8). |
| The charge is disputed | Stripe refuses the refund (U3). The outcome is `held`: no refund, the bank's process returns the money, and Quinn follows up (§6). |

**H. An honest subscriber is never cancelled by the guard.**
- The guard cancels a subscription only when one fresh Stripe list shows **two or more** counted live
  subscriptions for the account, and the one cancelled is **later** than the kept one (G5).
- **The earliest counted live subscription of an account is never cancelled by any delivery.** A delivery
  that sees it keeps it, and a delivery that does not see it (a lagging list) has no older one to keep in its
  place, so it cannot cancel it either. So an account with one subscription is never touched.
- **A list can trail a change it has not caught up with** (`account/handler.ts:147-148`): a kept subscription
  that has ended can still show as live. So before any refund, the kept one and each duplicate are re-read by
  id (G5), and the guard acts only if the kept one still reads `active` or `trialing` and not set to cancel.
  A kept subscription that has really ended therefore never costs the subscription after it (§6 item 4's
  case). This rests on a read by id being current where a list may not be (U5).
- The kept one must be `active` or `trialing` and not set to cancel, or nothing happens (G5).
- A subscription the guard cannot tie to the account (no account id on it, or another customer) is never
  cancelled (G4, G5).
- A Stripe refusal of a read that will not clear leaves everything as it is (G4's rule), never half-done in a
  way that cancels. A refused mark still leads to the cancel (G6 step 2), but only of a duplicate that G5's
  re-reads confirmed.
- Checkout's refusals (G2) cancel nothing and charge nothing.

**R, which serves H: the row never shows the kept subscription as gone** (G7). A marked subscription never
writes the row, an ended one never writes `canceled` over a live one, and no copy older than the guard's own
read writes after it (G7 d), except in the race G7 (f) describes, which the next guard run repairs.

## 4. States that must not break

| State | What the guard does | Why it holds |
|---|---|---|
| **A trial** (first subscription, two pages paid) | Both are trialing and nothing was charged. The later one is cancelled at once with `nothing_charged`. | One trial is used. The kept one's reminder (D6) and confirmation (D6b) go as today, and the next checkout gets no trial, because the row names the kept one (`billing-checkout/handler.ts:309, 313`). |
| **A comp grant** | Nothing. | A tester's checkout is refused before any Stripe call (`billing-checkout/handler.ts:304`). The guard reads no grant and writes only a Stripe status, and the view's grant branch is unchanged (`20261020000500_testers.sql:76-87`). |
| **Cancelled, then subscribed again** | The ended subscription is not counted. Its late events do not write over the new one (G7 b, d). A lagging list that still shows the ended one as live cannot cost the new one, because G5's re-read finds it ended. | The trial rule is unchanged. A duplicate on a return is charged at once, so this is the refund path (G6). |
| **A yearly beside a 4-week** | The earliest is kept, whatever its plan, and the notice names both. | A student who wanted the other plan replies, and Quinn sorts it out by hand (question 1). |
| **The 30-day money-back on yearly** | A guard refund is not a money-back refund (question 2). | Money-back stays by hand (`README.md:194-195`). T4 adds to that bullet that a refund on a subscription marked `knowlu_duplicate` does not count as one. |
| **Account deletion, before the guard ran** | Nothing: the account's events are ignored, with no log line (`stripe-webhook/handler.ts:304`). | The delete set every live subscription its list showed to cancel at period end (`account/handler.ts:110-130, 175-177`). A subscription made a moment before the delete may not be in that list yet (U5). The duplicate charge is refunded by hand (§6 item 1), and **this case is found only when the student writes in**. |
| **Account deletion, after the refund and before the cancel** | The redelivery is ignored. | The duplicate is refunded, so nothing it charged is kept. If the delete's list showed it (U5), it is also set to cancel at period end and charges nothing more. M holds. |
| **Account deletion, after the cancel** | The notice is not sent, because the event is ignored. | Nothing is owed: the refund was made before the cancel. |
| **The kept one is `past_due`, `unpaid`, `incomplete` or set to cancel** | Nothing; one log line. | Not the clear case (G5). Quinn decides by hand. |
| **A price change (D14)** | The decision reads no price. The notice's words come from the catalog. | The mark's key differs from the move's `knowlu_price_notice` (`billing-jobs/handler.ts:72`). A move's metadata write only fires an `updated` event. |
| **An old build** | No app change. | The 409's sentence is shown as the server writes it (`app/src/account.rs:210-217`). |

**And every rule the v0.4.1 note's §5 lists for these functions** (`docs/specs/2026-11-19-v041-pricing-design.md:990-1010`):
- the webhook's order (signature, duplicates, the stale guard, a deleted account ignored);
- the webhook as the only writer of `entitlements`;
- no unset price value answering 500;
- the API pin;
- every checkout refusal before the customer, the consent row and the session. There is one exception, G3's
  losing request: its G2 list follows its own customer, which stays unused, and still comes before the consent
  row and the session;
- no amount outside the catalog.

That last rule has a trap. `price_single_source_test.ts` reads every non-test `.ts` file in `stripe-webhook/` and
`billing-checkout/` (`_shared/price_single_source_test.ts:11-19, 35`). A comment in a new file that says "a $0
invoice" fails CI, so write "an invoice for nothing".

**The two overriding rules.** No account, address or id is written in code or tests; test data uses
`example.invalid`. Nothing in `engine/` changes, so no frozen reference is touched.

## 5. If Stripe fails partway

| Where it fails | What the student sees | What happens next |
|---|---|---|
| G2's list at checkout | "the payment provider did not list this account's subscriptions"; no page | Nothing was written, and the student presses again. |
| The guard's list or a re-read, transient | Nothing. A live subscription's row is already written (G7 e). | 502. Stripe redelivers, and the guard runs then. |
| The guard's list or a re-read, definite (a 4xx), or a list that is not whole | Nothing | G4's rule: the event's own row write and mail stand, one "left as they are" line, 200. By hand (§6 item 3). |
| The invoice read, definite | Nothing | The guard stops before the refund; one line; 200. By hand (§6 item 3). |
| The invoice read, the payment read or the refund, transient | Nothing yet | 502 before the mark. The redelivery reads the remainder again and refunds by the same key, then marks and cancels. |
| The refund, definite | The notice says the charge is not refunded yet, unless the read after the refusal shows nothing left | Read again: `refunded` if nothing remains, else `held`; the cancel goes ahead; Quinn refunds or follows the dispute (§6). |
| The mark or the cancel, transient | Nothing yet | 502. The redelivery reads nothing left to refund, then marks and cancels. |
| The mark, definite (re-review N2) | No notice. The duplicate is cancelled, and its money is as the outcome says | One "could not mark" line; the cancel goes ahead; 200. Quinn sends the notice by hand (§6 item 3). |
| The cancel, definite | Nothing | Read again; ended means done. Otherwise logged for a by-hand fix and answered 200 (G4's rule, G6), so the endpoint is never retried into being disabled. |
| The email provider, for the notice | The notice comes a little later | 502 with nothing recorded. The redelivery sends it. |
| Stripe stops retrying (U9) | A duplicate may stay live | The log line is the only trace (question 3). The README's by-hand steps apply. |

Each run makes the list and the kept one's re-read, then about six Stripe calls per duplicate (its re-read,
its invoices, a payment read, the refund, the mark, the cancel). A timed-out delivery is a redelivery, and every
step is safe to repeat, so a timeout costs time and never a second refund (U9).

## 6. What stays by hand

Each case is done on Quinn's word, in the README's order: refund, settle the subscription, read back.
1. **Duplicates on an account deleted before the guard ran.** This is found only when the student writes in:
   the webhook drops the account's events without a log line (§4). Both should already be set to cancel at
   period end, if the delete's list showed them (U5); read that back, and set any that is not. Refund the later
   one's charge: terms case (a) or (b) for a 4-week charge, and for a yearly one as question 2 rules.
2. **An outcome of `held`.** The refund was refused: a disputed charge, Managed Payments refusing an API refund
   (U1), or a key without the refund right (U10). The notice has asked the student to reply, and the refund
   follows their reply: case (b) for a 4-week charge, and for a yearly one as question 2 rules.
3. **Every "left as they are" line** (G10): the kept one is not in the clear state on its own read, a
   subscription sits on a customer the account does not store, the list was not whole, Stripe refused a read,
   or a cancel was refused. Also every "could not mark" line (G6 step 2, re-review N2): the duplicate was
   cancelled, and its outcome line says what happened to the money, but no notice went. Quinn writes to the
   student with the notice's words.
4. **A student who wanted the other plan.** Refund and cancel the kept one by hand, then the student subscribes
   again (finding 4's way back in the app is item (b) of v0.4.2). For a few seconds after the cancel, G2 may
   still refuse the new checkout while Stripe's list shows the old one live; pressing again works.
5. **A duplicate the student cancelled at once before the guard saw it** (at link.com, say). It is not live,
   so the guard never sees it. Refund it on request: case (b) for a 4-week charge, and for a yearly one as
   question 2 rules.
6. **What Link does on its own:** its refunds and its disputes (`site/terms.html:99, 101`; U8).
7. **The yearly money-back on the kept subscription,** as before.

## 7. Files, migration, deploy

| File | Change |
|---|---|
| `cloud/supabase/functions/stripe-webhook/guard.ts` (new) | G5's choice as a pure function: the listed subscriptions, the account and the stored customer in; the kept one and the duplicates, or a reason to leave them, out. The webhook's one list of ended statuses (G11). G5's re-reads and G6's three steps over injected Stripe calls, returning each duplicate's outcome (and whether its mark was refused) or a reason to stop. |
| `stripe-webhook/guard_stripe.ts` (new) | The real calls, as its own requests (G11): the customer's list, a duplicate's paid invoices and their payments, the payment read, the refund (with its key), the metadata write, and the immediate cancel (a DELETE, with no key). Each sends `STRIPE_API_VERSION`, checks every id against the guard's own shapes first, logs nothing, and throws carrying only a status, a code or "network". |
| `stripe-webhook/handler.ts` | The guard is called as G4 says, with G4's failure rule. G7's row rules and stamp, and (f)'s repair. The comment on `currentUpdatedAt` (`:45`), which says the row carries the event's `created`, is rewritten to say that a guard write carries the function's clock (G7 d, re-review N1). G8: the order on each event, skipping the duplicate's confirmation and reminder, the notice and its text, and one constant for the confirmation's two cancel lines, shared with the notice. |
| `stripe-webhook/index.ts` | Wires the new dependencies: `accountCustomerId` (a read of `accounts.stripe_customer_id` by account id, separate from `accountEmail`, `:80-87`), `currentSubscriptionId` (a read of `entitlements.stripe_subscription_id` by account id, G7 f, separate from `currentUpdatedAt`, `:50-60`) and the guard's Stripe calls. The key is the one it already reads (`:24`); there is no new secret. |
| `stripe-webhook/{guard,guard_stripe,handler}_test.ts` | §8. |
| `billing-checkout/handler.ts`, `index.ts`, `handler_test.ts` | G2's list (through `stripeGetFrom`) and refusal, on `LIVE_STATUSES`; the losing request's order; `saveCustomerId` returns the held id. G3's conditional store in `index.ts`: `restPatch` with the `is.null` filter, then `restSelect` (`_shared/db.ts:41-45, 86-93`), so `_shared/db.ts` does not change. The three fakes of `saveCustomerId` change type. |
| `cloud/supabase/README.md` | The Billing section. The 409 bullet (`:162-165`) says the live subscription may be the row's or Stripe's. The "One open page" bullet's limits (`:166-169`) are closed. A guard bullet is added. It says, among the rest, that a guard write stamps the row with the function's own clock, not the event's `created` (G7 d, re-review N1); the applied migration's comment (`20260910000100_accounts.sql:93-94`) is not edited. The second-subscription bullet of "A refund by hand" (`:198-205`) is replaced by §6, including that a duplicate on a deleted account is found only when the student writes in. The money-back bullet (`:194-195`) gains that a refund on a subscription marked `knowlu_duplicate` does not count. B2's T2 edits the same file's Google connection section (`:40-44`, the Gmail disconnect), above this one. Whichever of the two merges second rebases, and finds its bullets by heading, because the other's edit can move these line numbers. |
| `HANDOFF.md` | Afterwards: the "First in v0.4.2" item (a) is done. All five v0.4.2 lanes edit this file, so this edit is made by heading on the `main` of that day. |
| `docs/plans/2026-11-21-v04x-to-v050-roadmap.md` | Afterwards: a row in §5.8 for the guard: a function deploy outside the tag, or, if B2 merged first, part of the tag's billing-function deploy (below). |

- **No migration** (G11). Production holds 42 of 42 migrations (`HANDOFF.md:138-140`), and this adds none.
- **No new Stripe event and no Dashboard change.** The guard uses the six events the endpoints already send
  (`README.md:178-180`).
- **No app change.** No file on the contract list changes.
- **Where it sits among the releases** (review M7). The guard changes no app file, so it needs no app release.
  It ships as a deploy of the three functions below, on Quinn's word, independent of the v0.4.2 tag if it goes
  before B2 merges (*The order with B2*, below). So it
  adds no Contract piece to that tag. The roadmap allows only one release two Contract pieces, v0.4.2's B2
  with C1 (roadmap `:651-652, 1202-1207`). Question 6 asks Quinn to confirm this.
- **Deploy three functions together:**
  - `stripe-webhook`;
  - `billing-jobs`, which imports `chargeDate` from the webhook's handler (`billing-jobs/handler.ts:31`;
    `README.md:188`);
  - `billing-checkout`.

  `account` does not change.
- **The order with B2.** All three functions bundle `_shared/price_catalog.ts` (`stripe-webhook/index.ts:3`,
  `billing-checkout/index.ts:4`, `billing-jobs/index.ts:3`), and B2 moves its `TERMS_VERSION` (`:94`) to B2's
  date. B2 deploys these same three functions only after the tag's site deploy, page first (B2 note D12, *the
  order*; `docs/reference/price-change.md:138-141`). So:
  - **The guard goes to production on its own only from a `main` commit before B2 merges.** A deploy from a
    later `main` would put B2's terms version into checkout before the page that states it is up.
  - **If B2 has merged first,** the guard's production deploy is the v0.4.2 tag's billing-function deploy,
    after the site deploy (B2 note D12, step 2). Question 4's production proof then runs after that deploy, so
    the tag never ships the guard unproven.
  - **On staging,** each lane's proof deploys the same three functions, so the guard's staging proof (§8)
    finishes before B2's D19 step 1 deploys B2's.

## 8. Tests that prove it (each written first, and failing)

Run as CI runs them (`.github/workflows/ci.yml:172`). Every Stripe and database call is injected, and no test
reads a `STRIPE_*` value or leaves the machine.

**`stripe-webhook/guard_test.ts`**
- `one_live_subscription_is_never_touched`, including a list that also holds ended ones.
- `the_earliest_is_kept_whatever_the_lists_order`: every order of three subscriptions keeps the same one.
- `a_tie_on_created_goes_to_the_smaller_id`.
- `a_subscription_without_this_accounts_id_is_never_counted_or_cancelled`.
- `nothing_happens_unless_the_kept_one_is_active_or_trialing_and_not_cancelling`: one case each for
  `past_due`, `unpaid`, `incomplete` and set-to-cancel.
- `a_kept_one_that_reads_ended_on_its_own_read_cancels_nothing` (review I1): the list shows it `active`, its
  re-read shows `canceled`; also set-to-cancel on its re-read, and a 404 on its re-read. No refund, no mark,
  no cancel, one line.
- `a_duplicate_that_reads_ended_on_its_own_read_is_left_alone`.
- `a_transient_reread_failure_is_502_and_a_definite_one_changes_nothing`.
- `the_steps_run_reread_then_refund_then_mark_then_cancel`.
- `a_trial_duplicate_is_cancelled_with_nothing_refunded` (`nothing_charged`), and the same for a 100% code.
- `a_paid_duplicate_is_refunded_once_per_payment`: each payment gets the key built from its own id and its
  remainder, and a second run that reads the same remainder sends the same key.
- `an_already_refunded_payment_is_not_refunded_again`: a remainder of zero sends no refund and reads `refunded`.
- `a_partly_refunded_payment_gets_only_its_remainder` (review M4), under a key that carries the remainder.
- `a_transient_refund_failure_stops_before_the_mark` (502).
- `a_definite_refund_refusal_is_read_again`: nothing left reads `refunded`, something left reads `held`; both
  are still marked and cancelled, and no second refund is tried.
- `a_refused_cancel_on_a_subscription_that_has_ended_counts_as_done`.
- `a_definite_cancel_refusal_is_left_by_hand_without_a_5xx`.
- `a_list_that_is_not_whole_changes_nothing`: `has_more` not `false`, and an item without a subscription-shaped
  id.
- `three_live_cancels_the_two_later`.
- `deliveries_that_see_different_lists_never_cancel_the_earliest`: a lagging list in every order.
- `the_ended_statuses_are_the_ones_the_row_calls_canceled`: for each Stripe status, `guard.ts`'s ended list
  agrees with `entitlementFromSubscription`'s `canceled`.

**`stripe-webhook/guard_stripe_test.ts`**
- The paths, the methods (the cancel is a DELETE), the idempotency key on the refund and none on the metadata
  write or the DELETE, and the pinned version.
- A refusal throws with only a status, a code or "network", and the logs hold no path, no Stripe id and no
  body (as `logsOf` reads them, `stripe-webhook/handler_test.ts:1353`). A code that is not lower-case words
  and underscores is dropped.
- An id of the wrong shape, of each kind, is refused before any request.
- `guard_stripe.ts` imports neither `stripePostFrom` nor `stripeGetFrom` (read as text).

**`stripe-webhook/handler_test.ts`.** The file builds twelve `Deps` literals. Eleven spread `billing()`
(`handler_test.ts:67-73`; the literals at `:206-679`), and `trialDeps` (`:710-727`) lists its own fields. The
guard's defaults, answering one live subscription, go into those two places, so today's tests keep their
meaning, and the type check finds any literal missed. `currentSubscriptionId`'s default names that same
subscription, so G7 (f) does not fire in them.
- `a_second_live_subscription_is_cancelled_and_the_row_names_the_first`.
- `the_duplicates_cancel_never_marks_the_row_canceled`: the marked `updated` and `deleted` events write nothing.
- `an_ended_subscription_does_not_overwrite_a_live_one`: a resubscriber's late event.
- `the_row_prefers_a_live_subscription_the_cloud_works_for`: under G7 (b), an `active` one over an earlier
  `past_due` one, written from its re-read; and the event's own copy when that re-read shows it ended.
- `the_guards_stamp_is_the_time_of_its_read_and_never_moves_backward` (review I2), and an older event after it
  is stale.
- `a_late_copy_of_the_cancelled_duplicate_does_not_rewrite_the_row` (review I2): A's late event triggers the
  guard, which cancels B; then B's `customer.subscription.created` copy, created after A's event and before the
  guard's read, writes nothing.
- `a_row_left_on_a_cancelled_duplicate_is_moved_to_the_one_counted` (re-review N3): the row names B, the guard
  counts only A, and the row is written from A's re-read under the guard's stamp. A row that already names A
  is not written, and a row is never written from a subscription carrying the mark.
- `a_definite_mark_refusal_still_cancels_and_is_left_for_a_by_hand_notice` (re-review N2): the refund done,
  the mark refused with a 4xx; the cancel still goes, one "could not mark" line, 200. B's unmarked
  `customer.subscription.deleted` then sends no notice and does not write over A's row.
- `a_live_subscriptions_row_is_written_before_the_guard_list`: when the list fails transiently, the row is
  written and the answer is 502.
- `a_definite_list_refusal_writes_the_row_logs_one_line_and_answers_200` (review I4), and the same for a list
  that is not whole.
- `an_ended_event_with_a_refused_list_writes_its_own_copy` (review I4).
- `the_guard_runs_on_a_stale_event`.
- `a_guard_failure_on_checkout_completed_answers_502_before_any_send` (review M1).
- `no_confirmation_and_no_reminder_for_a_duplicate`.
- `the_notice_is_sent_once_on_the_marked_cancel`: a failed send is 502 with nothing recorded and is sent once on
  redelivery; a failed record after a send is 200.
- `the_notice_texts_whole`: each of the three outcomes, with the Kept line and without it (a refused list
  among the cases), and the yearly line only for a refunded yearly duplicate. The words come from an invented
  catalog.
- `the_cancel_lines_are_one_constant_for_the_confirmation_and_the_notice`, as
  `the_promotion_sentence_is_one_constant_for_both_mails` does (`handler_test.ts:1763-1769`).
- `the_notice_holds_no_id`.
- `a_deleted_account_is_still_ignored_before_any_stripe_call`.
- `an_event_on_another_customer_changes_no_subscription`.
- `index.ts` read as text: `accountCustomerId` reads `accounts` by account id with `select=stripe_customer_id`;
  `currentSubscriptionId` reads `entitlements` by account id with `select=stripe_subscription_id`; and
  `accountEmail`'s pin (`:973-976`) still holds.

**`billing-checkout/handler_test.ts`**
- `a_live_subscription_at_stripe_is_refused_before_anything_is_written`: one case per `LIVE_STATUSES` status;
  no expiry, no consent row, no session.
- `an_ended_incomplete_or_paused_subscription_at_stripe_is_not_refused`.
- `a_failed_or_partial_subscription_list_is_502_and_writes_nothing`.
- `no_list_for_a_customer_made_and_stored_by_this_request`.
- `a_customer_stored_first_by_another_request_is_the_one_used` (review M2): G2's list, the expiry and the
  session all use the stored id; and a live subscription there is refused after this request's own customer,
  with no consent row and no session.
- `index.ts` read as text (review I3): `saveCustomerId`'s body patches `accounts` with the
  `stripe_customer_id=is.null` filter, then reads `stripe_customer_id` back.
- **Two order tests** (review M2):
  - the ordinary order: method, user, parse, D3, account, 18+, tester, D5's row, G2's list (a stored customer
    only), D4, then either the customer and its store (none stored) or T1b's expiry (one stored), consent,
    session;
  - the losing request's order: the same up to D4, then customer, conditional store, G2's list, expiry,
    consent, session.
  - Source: the v0.4.1 plan's order (`docs/plans/2026-11-19-v041-pricing-plan.md:421-422`), with T1b's expiry,
    which came after that plan (`billing-checkout/handler.ts:341-345`), and G2 inserted.
- `price_single_source_test.ts` passes over the new files.

**G0, the sandbox read (the main session, test mode, before T1 starts).** It settles U1 to U7, U10 and U11,
and the plan's tasks wait for it. Its answers go into the plan's ledger, including the words of the notice's
`refunded` line (U1, G8).

**The staging proof (the main session, on staging and the sandbox, after review).** Its report goes to
`docs/reports/`. It finishes before B2's D19 step 1 deploys B2's three billing functions to staging, because
both lanes deploy the same three and either would overwrite the other's (§7, *The order with B2*).
- **S-a, gap 2, through the app's DOM** (the journey this lane touches, on a scratch profile and a scratch
  vault):
  1. Disable the staging endpoint in test mode (with the Stripe CLI, or Quinn in the Dashboard), so the
     webhook cannot write the row and only G2's list can refuse.
  2. Pay the wizard's page.
  3. Press a plan again. The wizard shows D5's sentence and no page opens.
  4. No second press in Settings today: the upgrade sheet is raised only for an install with no account and is
     held back while Settings is the route (`carried/account.js:9-11, 69-72`), and an attached profile has no
     plan buttons there (finding 4). Once the rejoin lane's section lands, the proof presses there instead, and
     the report records that rejoin's R8 keeps both buttons off for two minutes after a page opens, so gap 2
     cannot be reproduced there inside the wait.
  5. Enable the endpoint again and resend the events. There is one subscription, and the row says
     `trialing`.
- **S-b, gap 1 on a trial,** on a new account with no Stripe customer yet:
  1. Fire two checkout POSTs at the same moment, and repeat until both pages they return are open at once
     (T1b expires the first whenever the second request lists after it).
  2. Pay both.
  3. Expect: the account stores one customer and both pages are on it (G3, U12); the earlier subscription kept,
     the later one cancelled; the row on the kept one, `trialing`; one confirmation (two, if the list lagged:
     G8's known limit, and the report says which); one notice saying nothing was charged; no refund object.
- **S-c, gap 1 on a return:** the same, on an account whose earlier subscription was cancelled. Both charge
  at once. Expect: one refund, on the later one's payment, for what it charged; a notice saying it is
  refunded; the row `active` on the kept one. Record whether the tax came back, and check the notice's
  `refunded` line against it (G8).
- **S-d, redelivery:** resend every event of S-b and S-c with the CLI. Expect no second refund, no second
  notice and no change to the row.
- **S-e, the logs:** no Stripe id, no path and no address in any line from S-a to S-d.
- **Production:** question 4.

## 9. Unverified, with the check that settles each

| # | Claim | Settled by |
|---|---|---|
| U1 | Knowlu's secret key can refund a Managed Payments charge through the API; and whether the tax and Link's fee come back. | G0: refund a paid sandbox invoice through the API. Live fees: the first real case. |
| U2 | How a paid invoice names its payment under the pinned `2025-03-31.basil` (I expect a payments list on the invoice, not the older `charge` and `payment_intent` fields). | G0: read a paid sandbox invoice at the pinned version. |
| U3 | What Stripe answers to a refund of an already-refunded payment; a refund of a disputed charge; a refund of more than remains; a repeated idempotency key, a concurrent one, and a reused one with a different amount; and how long a key lasts. | G0, with Stripe's disputing test card. |
| U4 | An immediate cancel (`DELETE`) of a trialing and of an active subscription makes no invoice, and its `customer.subscription.deleted` carries the metadata. | G0. |
| U5 | A customer's subscription list shows a subscription whose checkout completed a moment earlier; whether a list shows a status changed a moment earlier (review I1); and that a read by id does show it. | G0: list, and read by id, within a second of paying and within a second of an immediate cancel, three times each. |
| U6 | A listed subscription carries its first item's price and period end as a single read does. | G0. |
| U7 | Under Managed Payments a subscription can be made through the API outside Checkout (a simpler way to stage a duplicate). | G0. If not, S-b and S-c use concurrent checkouts as written. |
| U8 | What Link mails on a cancel and a refund, and whether Link's own refunds go through the same Stripe payment. | Live only: recorded the first time it happens. |
| U9 | Stripe's webhook timeout and how long it keeps retrying. | The main session reads Stripe's webhook page. The staging proof records the run times. |
| U10 | The `STRIPE_SECRET_KEY` on each project may refund and cancel (a restricted key may lack the refund right). | Quinn reads each key's kind in the Dashboard; G0 proves the sandbox's. |
| U11 | Whether Stripe honours an idempotency key on a `DELETE`. From memory, not read in this run: Stripe's docs say only `POST` requests use one. The design sends none on the cancel either way (G6). | G0: send the cancel twice; the second answer and the read after it are what the guard relies on. |
| U12 | PostgREST answers a `PATCH` whose filter matches no row with success, not an error (G3). | S-b on staging, or one `PATCH` on a staging account that already holds a customer. |

## 10. Tasks, and who runs them

The plan turns these into steps with a fidelity ledger.

| Task | Files | Agent (model, effort), and why |
|---|---|---|
| Review of this note, then one re-review | this note, then `docs/reports/` | `reviewer` (Opus 5.5, high): spec review is its role in `CLAUDE.md`'s table. |
| G0, the sandbox read | the plan's ledger | **Main session.** It holds the Stripe CLI and staging, and no subagent holds a session. |
| T1, the guard | `stripe-webhook/guard.ts`, `guard_stripe.ts` and their tests | `cloud-engineer` (Opus 5.5, high): `cloud/`, money, fully specified and checked by tests. |
| T2, the webhook wiring | `stripe-webhook/handler.ts`, `index.ts`, `handler_test.ts` | `cloud-engineer` (Opus 5.5, high), after T1: it calls T1's interface. It is large, so the plan splits it in two runs on the same files: G4's call and failure rule with G7's row rules (with (f)'s repair and the rewritten comment at `handler.ts:45`) and their tests, then G8's order, skips and notice. |
| T3, checkout | `billing-checkout/handler.ts`, `index.ts`, `handler_test.ts` | `cloud-engineer` (Opus 5.5, high), a separate run alongside T1 and T2; its files are disjoint from theirs. It includes the type change of `saveCustomerId` and its three fakes. |
| Code review | the diffs of T1 with T2, then of T3 | `reviewer` (Opus 5.5, high), before any push, and beside it `contract-reviewer` (Opus 5.5, xhigh) on the same diffs. No contract-list file changes, but this lane cancels and refunds money, and the other v0.4.2 Contract lanes with no contract-list file put `contract-reviewer` on their diffs too (the rejoin note's R10; the site-environment note's *Files, and what must not break*). |
| T4, docs | `cloud/supabase/README.md`, later `HANDOFF.md` and the roadmap's §5.8 row | `docs-keeper` (Sonnet 5.5, high), then `reviewer` (Opus 5.5, high). The README's guard bullet says that a guard write stamps the row with the function's own clock (G7 d, re-review N1). B2's T2 edits the README's Google connection section (`:40-44`); whichever merges second rebases (§7). |
| Staging deploy and proof (§8) | the report in `docs/reports/` | **Main session**, on staging, finished before B2's D19 step 1 (§7). |
| Production | the three functions | **Main session**, on Quinn's word; questions 4 and 6. From a `main` commit before B2 merges, or else as the tag's billing-function deploy after the site deploy (§7). |

**Order with the rest of v0.4.2.** Item (c), finding 9, also edits `billing-checkout`. It waits until this lane
merges, then rebases. Item (b), the way back after a membership ends, is app work and does not touch these
files.

## 11. The reviews: what was done

### Review r1

The review is `docs/reports/2026-12-01-guard-review.md`. The fact-check came to the controller and is numbered
here W1 to W8 (claims it found wrong) and N1 to N6 (things it found missing), in its order.

- **I1** applied: G5 re-reads the kept one and each duplicate by id before any refund; H's proof (§3), test
  `a_kept_one_that_reads_ended_on_its_own_read_cancels_nothing`, U5 extended to status lag. G7 (b) re-reads too,
  because (d)'s new stamp makes a row written from a lagging list last longer.
- **I2** applied: G7 (d) stamps with the guard's own read time, never earlier than the row's stamp; test
  `a_late_copy_of_the_cancelled_duplicate_does_not_rewrite_the_row`; the clock difference is a stated, unverified
  limit. G4 now also says the guard runs on a stale event.
- **I3** applied: `handler_test.ts` pins `index.ts`'s `saveCustomerId` body as text (G3, §8), as the tester view's is.
- **I4** applied: one failure rule in G4, used by G5 to G8, G10 and §5; tests for the 200 branch and the ended
  event's own copy. Checkout keeps its 502, with the reason stated in G2.
- **M1** applied: G8 states the order on each event; test
  `a_guard_failure_on_checkout_completed_answers_502_before_any_send`.
- **M2** applied: G2 and G3 state the losing request's order as the one exception; §4 says so; two order tests.
- **M3** applied: the `refunded` line keeps "in full" only if G0 shows the tax comes back (U1); the ledger
  carries it; §1 and G6 no longer promise the tax.
- **M4** applied: G6 refunds the remainder under a key made from the payment's id and the remainder; zero counts as
  refunded; a definite refusal is read again before `held`; two tests.
- **M5** applied: `guard_stripe.ts` makes its own requests and logs nothing (G11); the re-reads use the existing
  `fetchSubscription`.
- **M6** applied: §4 and §6 item 1 say the case is found only when the student writes in, and qualify the
  delete's list with U5; T4's README text carries it (§7).
- **M7** applied: §7 places the guard as a function deploy outside the v0.4.2 tag; the roadmap row is T4's.
  Whether that reading of the roadmap's rule stands is Quinn's: question 6.
- **M8** applied: G6's reasons answer VISION commitment 5.
- **M9** applied: a known limit under G8.
- **W1** applied: the Authority line now says the table still gives `planner` and `debugger` Fable (`CLAUDE.md:129`)
  and that the 2026-12-01 ruling is in the dispatch only. The agent labels were already the ruling's.
- **W2** applied: G8 no longer claims shared cancel lines; one constant for the confirmation's pair, shared with
  the notice and pinned like `PROMOTION_LINE`.
- **W3** applied: `deleteFetch` is named as not a precedent (it logs the redacted body); `subscriptionReader` and
  `unloggedRefusals` are.
- **W4** applied: §4 says T4 adds the `knowlu_duplicate` sentence to the README; it is not there today.
- **W5** applied: G6, §6 items 1, 2 and 5, and question 2 say case (b) covers 4-week charges only and no case
  covers a yearly duplicate.
- **W6** applied: the guard has its own id shapes (subscription, customer, invoice, payment), not the delete's,
  so the webhook does not depend on `account/`.
- **W7** applied: G9's first row names the four checks before the duplicate check (`:276-298`).
- **W8** applied: the order tests cite T1b's expiry as added after the v0.4.1 plan's order.
- **N1** applied: the same as M2.
- **N2** applied, with a design change: G2 refuses on D5's `LIVE_STATUSES`, not "anything not ended", so the
  README's 409 bullet stays true and `incomplete` or `paused` is not refused. The webhook writes its ended list
  once, pinned to the row's mapping by a test (G11). The delete's copy stays in its own function.
- **N3** applied: §0 and §1 name the Settings plan sheet (`carried/account.js:204-210`, `ui_plans.rs:195`); S-a
  presses there too where the profile can reach it, or the report says it cannot.
- **N4** applied, with a design change: G3's store is `restPatch` with the `is.null` filter, then `restSelect`.
  Both are existing helpers, so no headers or error handling are rebuilt. `saveCustomerId`'s type and its three
  fakes are named. U12 added.
- **N5** applied: the cancel sends no key (G6, §7, §8); U11 added; the read after a refusal is the cancel's
  repeat safety.
- **N6** partly applied. The new customer-id read is its own dependency, never folded into `accountEmail`, and
  pinned by text (G4, §8). Not applied: "each literal has to gain the new dependencies". Eleven of the twelve
  `Deps` literals spread `billing()` (`handler_test.ts:67-73`, `:206-679`), so the defaults go there and into
  `trialDeps`, two places (§8).

### Cross-document read

A read across v0.4.2's notes (B2, C1, rejoin, site environment, this one) found five items for this note.

- **The deploy order with B2** applied. §7 gains *The order with B2*: all three functions bundle
  `price_catalog.ts`, whose `TERMS_VERSION` B2 moves. The guard goes to production on its own only from a `main`
  commit before B2 merges; otherwise its production deploy is the tag's billing-function deploy after the site
  deploy, with question 4's proof after it. The staging proof finishes before B2's D19 step 1 (§8, §10).
  Question 6 says the same, and asks whether riding the tag's deploy counts against its two Contract pieces. The
  B2 note's D12 order and D19 step 1 are to name the guard. That is B2's change, not made here.
- **`contract-reviewer`** applied. §10's code review puts it (Opus 5.5, xhigh) on the diffs of T1 with T2, and of
  T3, beside `reviewer`, as the rejoin and site-environment notes do for Contract work with no contract-list
  file.
- **A yearly-duplicate refund term** applied. Question 2 names the terms change after B2's. B2's text is final at
  least 14 days before the tag (C1 D6), and C1's lines are fixed to B2's table (C1 D2).
- **The upgrade sheet** applied. §0 names `carried/account.js`'s sheet as the upgrade sheet for an install with no
  account, held back while Settings is the route (`account.js:9-11, 69-72`, read in this worktree). S-a step 4
  no longer presses in Settings. Once the rejoin section lands it presses there, and the report records that
  rejoin's R8 keeps the buttons off for two minutes. r1's N3 line above records the earlier, wrong wording.
- **Shared documents** applied. §7's README row and §10's T4 name B2's T2 edit of the README's Google connection
  section (`:40-44`), and whichever merges second rebases. §7's `HANDOFF.md` row says that all five lanes edit
  that file. The B2, site-environment and rejoin notes' own lines are theirs to change.

### Re-review

The re-review is `docs/reports/2026-12-01-guard-rereview.md`, verdict PASS. Its open items were applied as
worded, and the note was not reviewed again. Its N1 to N4 are not r1's fact-check items of the same names.
- **N1** applied. G7 (d) says what `updated_at` now means. §7 and §10 have T2 rewrite the comment at
  `handler.ts:45`, and T4's README guard bullet say that a guard write stamps the row with the function's own
  clock. The applied migration's comment (`20260910000100_accounts.sql:93-94`) stays.
- **N2** applied as recommended (question 7): G6 step 2's definite refusal, G4, §3 H, §5, §6 item 3, and the
  test `a_definite_mark_refusal_still_cancels_and_is_left_for_a_by_hand_notice` (§8).
- **N3** applied as recommended (question 8): G7 (f), with its new read `currentSubscriptionId`; G7 (d), G9, §3
  R, §7, and the test `a_row_left_on_a_cancelled_duplicate_is_moved_to_the_one_counted` (§8).
- **N4** applied: G2 logs one fixed line, as T1b's list failure does.
- **The drifted cite** applied: `_shared/entitlement.ts` is now cited at `:22-23` and `:80-82`, after PR #96's
  one-line shift. The Limits paragraph says the plan cites from its own base.
- **Cross-document items:** this note's half was already done, as the re-review records. B2's D12 and D19
  step 1, and each lane's lines naming the others' sections, belong to those notes. This lane shares
  `cloud/supabase/README.md` only with B2's T2. The rejoin, site-environment and C1 lanes edit
  `docs/reference/app.md`, which this lane does not touch.
- **Roles:** every agent this note names carries the 2026-12-01 model and effort (the Authority list, §10).
  `docs-keeper` moved from Sonnet at medium to Sonnet 5.5 at high.
- **Questions:** §12 is now the last section and the full list. Questions 1 to 6 keep the numbers the B2 and
  rejoin notes cite, and 7 and 8 are N2 and N3.

## 12. Questions that are Quinn's

Each question has one recommendation and one reason. Questions 1 to 6 keep their numbers, because the B2 and
rejoin notes cite them.

1. **When the two subscriptions are on different plans, keep the first one anyway?** A yearly beside a 4-week
   could mean the student changed their mind.
   *Recommendation: yes, keep the first.* *Reason:* a choice that depends on neither status nor plan is what
   guarantees an honest subscription is never cancelled (H), and the notice offers the undo by reply.
   Quinn, 2026-12-02: keep the first subscription, even when the two are on different plans.
2. **Should the guard refund a yearly duplicate, without using up the student's yearly money-back, and
   should the notice say so?** No terms case covers it. Cases (a) to (d) are about 4-week charges
   (`site/terms.html:98`). The only yearly refund the terms name is the money-back, one in any 12 months
   (`:97`). And outside the cases they list, Knowlu does not refund the rest of a period (`:99`).
   *Recommendation: yes to all three, and if you want a terms line, it goes into the terms change after B2's.*
   *Reason:* the duplicate is Knowlu's error, not the student's choice, and B2's text is frozen too early for
   a new line to join it (C1 note D6 and D2; B2 note D12).
   Quinn, 2026-12-02: yes to all three: refund a yearly duplicate in full, without using up the yearly
   money-back, and the notice says so; a terms line, if wanted, goes into the terms change after B2.
   Amended by Quinn's money-back ruling, 2026-12-02: the money-back covers only the first yearly charge an account
   ever makes, and renewals are not refundable; so a yearly duplicate is still refunded in full, as Knowlu's error
   and never as a money-back refund, the kept subscription keeps exactly the money-back the terms give it
   (30 days from the first yearly charge an account ever makes, none on a renewal), and
   the notice says the refund is not a money-back refund.
   Withdrawn in part, 2026-12-02: the terms line is the money-back amendment draft's P12b, which Quinn took; it rides B2's terms version.
3. **When the guard cannot finish (`held`, a "left as they are" line, or a "could not mark" line), is a log
   line enough for now?**
   *Recommendation: yes for v0.4.2. An alert to Knowlu's support mailbox joins the v0.5.0 billing lane, beside
   the incident plan (C14), before sales open.* *Reason:* paid sign-ups still wait on Amendment 2026-10-16b's
   gate (`docs/specs/2026-11-19-v041-pricing-design.md:1227-1228`), so production's only subscribers are your
   test accounts, and for `held` the notice already asks the student to reply to you.
   Quinn, 2026-12-02: a log line is enough for v0.4.2; the alert to the support mailbox joins the v0.5.0
   billing lane.
4. **Production proof: the trial path only?** On a scratch production account, two trial checkouts on your
   card, which moves no money: one is kept, one is cancelled, and the notice arrives.
   *Recommendation: yes.* *Reason:* the refund path is proven in the sandbox (S-c), and in live mode it would
   move money and pay Link's fee.
   Quinn, 2026-12-02: the production proof is by the trial path only.
5. **If G0 shows that Managed Payments refuses refunds made through the API, ship the guard with every outcome
   `held` (cancel at once, refund by hand), or hold it?**
   *Recommendation: ship it.* *Reason:* the cancel alone stops every later charge, and the notice tells the
   student the truth.
   Quinn, 2026-12-02: if Managed Payments refuses API refunds, ship the guard anyway, with every outcome
   `held` (cancel at once, refund by hand).
6. **Does the guard go to production on its own, on your word, apart from the v0.4.2 tag?** The roadmap lets
   only v0.4.2 carry two Contract pieces, B2 and C1 (roadmap `:651-652, 1202-1207`), and HANDOFF puts the guard
   first in v0.4.2 (`HANDOFF.md:107-110`). Once B2 has merged, every `main` carries B2's terms version, which
   the page must precede (§7, *The order with B2*).
   *Recommendation: yes, from a `main` commit before B2 merges, and `docs-keeper` records it in the roadmap's
   §5.8 as a function deploy outside the tag. If B2 merges first, the guard rides the tag's billing-function
   deploy after the site deploy, with question 4's proof after it, and does not count as a third Contract
   piece.* *Reason:* the guard changes no app file, so no app release has to carry it, and deploying it once
   its staging proof passes closes the money gap sooner while the tag keeps its two pieces.
   Quinn, 2026-12-02: yes, the guard goes to production on its own, on Quinn's word, ahead of the v0.4.2 tag,
   from a `main` commit before B2 merges; if B2 merges first, it rides the tag's deploy.
7. **A definite refusal of the mark (re-review N2): applied as recommended; say if you want otherwise.** G6
   step 2: the guard logs "could not mark", cancels anyway, sends no notice and answers 200, and you send the
   notice by hand (§6 item 3). Test: `a_definite_mark_refusal_still_cancels_and_is_left_for_a_by_hand_notice`.
   The other choices were to answer 502 or to stop before the cancel.
   *Recommendation: keep it.* *Reason:* stopping the charges matters more than the notice, which a by-hand
   message covers, while a 502 would stall the account's events for days.
   Quinn, 2026-12-02: keep the rule for a definite refusal of the mark, as written.
8. **The row race (re-review N3): applied as recommended; say if you want otherwise.** G7 (f): when the guard
   counts exactly one live subscription and the row names a different one, the guard writes the row from the
   counted one's re-read. Test: `a_row_left_on_a_cancelled_duplicate_is_moved_to_the_one_counted`. The other
   choice was a known-limit line only.
   *Recommendation: keep the rule.* *Reason:* it costs one row read and a rare write, and it removes the last
   way the row can name a cancelled subscription.
   Quinn, 2026-12-02: keep the row-race rule, as written.
