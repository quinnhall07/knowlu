# The second-subscription guard: plan

**Status, 2026-12-02:** round 1 applied: the review `docs/reports/2026-12-02-guard-plan-review.md` (FAIL), its
code fact-check, and Quinn's money-back ruling of 2026-12-02 (section 13 lists each change). Round 2 applied: the
re-review `docs/reports/2026-12-02-guard-plan-rereview.md` (FAIL) and Quinn's answers to its questions (section 14
lists each change). There is no third round. Next: G0.

Planner (Opus 5.5, xhigh), 2026-12-02. **Size: Contract** (money: the guard cancels subscriptions and refunds
charges; `CLAUDE.md:184-186`). This plan builds the design note
`docs/specs/2026-12-01-second-subscription-guard-design.md` ("the note") exactly as it decides it. Nothing here is
new design: every step is tied to a decision of the note or to one of Quinn's answers in the fidelity ledger
(section 9). Where the note and today's code disagree, section 2 says so and the step stops rather than
redesigns.

**Authority.**
- The note, with its reviews `docs/reports/2026-12-01-guard-review.md` and `docs/reports/2026-12-01-guard-rereview.md`
  (verdict PASS).
- **Quinn's answers to the note's eight questions, 2026-12-02**, each the note's own recommendation. They were
  relayed in this plan's dispatch, and this plan records them in the note's §12 under each question; they are in
  no file older than that edit. In short: Q1 keep the first subscription whatever the plans; Q2 refund a yearly
  duplicate in full; it is Knowlu's error and never a money-back refund, and the notice says so (as amended by the
  ruling below); Q3 a log line is enough for v0.4.2; Q4 the
  production proof is the trial path only; Q5 ship with every outcome `held` if the API cannot refund; Q6 the
  guard goes to production on its own, on Quinn's word, from a `main` commit before B2 merges; Q7 and Q8 keep
  the mark-refusal and row-race rules as written.
- **Quinn's money-back ruling, 2026-12-02**, given after this plan's first draft: "First yearly charge only: the
  guarantee covers only the first yearly charge an account ever makes. Renewals are not refundable." Today the
  terms say otherwise ("the first one or any renewal ... one money-back refund in any 12 months",
  `site/terms.html:97`), and so does the plans sentence ("30-day money-back guarantee on each yearly charge",
  `_shared/price_catalog.ts:113`); the money-back lane changes both, not this plan. For the guard it changes one
  thing: a duplicate's refund is Knowlu's error and never a money-back refund, and the kept subscription keeps
  exactly the money-back the terms give it: 30 days from the first yearly charge an account ever makes, and none
  on a renewal (section 2.5). The note's §12 records it under question 2. Its wording will come from the amendment
  draft `docs/specs/2026-12-02-amendment-draft-money-back-first-charge.md`
  ("the draft", cited `draft:<line>`). The draft appeared after round 1. It was read for round 2 at r1, unsigned.
  Its author is aligning it to this plan's notice line (section 2.5).
- Models and effort, from this plan's dispatch: `cloud-engineer`, `reviewer`, `test-writer` and `integrator` are
  Opus 5.5 at high; `contract-reviewer` Opus 5.5 at xhigh; `docs-keeper` Sonnet 5.5 at high. Nothing delegated
  runs on Fable. Where `CLAUDE.md`'s table (`CLAUDE.md:127-134`) differs, the dispatch wins, as the note's
  Authority list already says.

**The base.** This worktree, branch `docs/v042-guard-plan`, at `origin/main` `3efddada`. Every `path:line` below
was read there. The note cites `d550ea45`; section 2 lists every cite that has moved.

**What I read.** `HANDOFF.md` §1; `VISION.md`; `CLAUDE.md`; the note whole, and both its reviews; the code of
`stripe-webhook/` (`handler.ts`, `index.ts`, `subscription_read.ts`, `handler_test.ts`), `billing-checkout/`
(`handler.ts`, `index.ts`, `handler_test.ts`), `account/stripe_delete.ts`, `account/handler.ts:80-184`,
`billing-jobs/handler.ts` (its imports and metadata key), `billing-portal/handler.ts`, `_shared/stripe.ts`,
`_shared/db.ts`, `_shared/entitlement.ts:15-86`, `_shared/price_single_source_test.ts`; the two billing migrations'
cited lines; the cloud README's Billing and Google connection sections; `docs/reference/price-change.md:92-146`;
the S1 report's lines on refunds; B2's design note on the order with the guard; the roadmap's §5.8; the app's
refusal path (`app/src/account.rs`, `app/static/js/wizard.js`, `app/static/js/carried/account.js`,
`app/tests/ui_plans.rs`).

**Limits.** No shell, no Stripe page, no Dashboard, no deploy. Every claim about how Stripe behaves is the note's
`unverified` U1 to U12, settled by G0 (section 5) or by the staging proof (section 6). Section 2.4 names seven
details the note leaves open, for the reviewer to start with.

## 1. What gets built, in plain words

1. **Checkout asks Stripe first.** Before it makes a payment page for an account that already has a Stripe
   customer, checkout lists that customer's subscriptions. If one is live, the student gets the existing
   "already has a subscription" sentence and no page opens (G2).
2. **One customer per account.** Two checkout presses at the same instant can no longer each save their own
   Stripe customer; the second one adopts the first one's (G3).
3. **The webhook cleans up whatever still gets through.** When Stripe tells the webhook about any subscription
   of an account, the webhook lists the account's subscriptions. If there are two or more live ones, it keeps the
   earliest, refunds what each later one charged, marks it, cancels it at once, and points the account's row at
   the kept one (G4 to G7). The student gets one email saying what happened (G8).
4. **Nothing changes** for anyone with one subscription, a tester grant, or none. No app change, no migration,
   no `_shared/` change, no new secret, no Stripe Dashboard change (note §7).

The order of work: plan review, then G0 (a read of Stripe's sandbox that settles how Stripe answers), then the
three code tasks with their tests written first, then code review, then the README, then the staging proof, then
merge and production, each of the last two on Quinn's word (section 3).

## 2. Where the note and today's code differ, and what the note leaves open

### 2.1 Cites that moved since the note's base

`origin/main` moved from `d550ea45` to `3efddada`. PR #97 (billing logs) and PR #107 (a body that is not a JSON
object answers 400) touched the billing files. Every step below uses the right-hand column.

| The note cites (`d550ea45`) | Today (`3efddada`) | What is there |
|---|---|---|
| `billing-checkout/handler.ts:306-313` | `:311-318` | D5's row check |
| `billing-checkout/handler.ts:311` | `:316` | D5's sentence, "This account already has a subscription. Manage it in Settings, then Membership." |
| `billing-checkout/handler.ts:309, :313` | `:314, :318` | the trial rule |
| `billing-checkout/handler.ts:304` | `:309` | the tester refusal |
| `billing-checkout/handler.ts:315-330` | `:320-335` | D4's price read |
| `billing-checkout/handler.ts:332-341` | `:337-345` | the customer's create and its save |
| `billing-checkout/handler.ts:341-345`, `:342-345` | `:346-350` | T1b's expiry, on a stored customer only |
| `billing-checkout/handler_test.ts:88, 538, 629` | `:88, :564, :655` | the three fakes of `saveCustomerId` |
| `billing-checkout/handler_test.ts:677-689` | `:703-715` | the test that reads `index.ts` as text for the tester view |
| `_shared/stripe.ts:117-127`, `:125` | `:154-164`, `:162` | `stripeGetFrom`, `null` on any non-2xx |
| `_shared/stripe.ts:84-127` | `:120-164` | the two helpers: still no DELETE and no idempotency key |
| `_shared/stripe.ts:96-99` | `:84-100, :132-137` | **changed in substance**: see 2.2 |
| `account/stripe_delete.ts:35-37`, `:43-46`, `:132`, `:215-216`, `:240-258` | `:36-38`, `:44-47`, `:133`, `:216-217`, `:241-259` | the id shapes, the codes comment, `deleteFetch`'s log, the default list, "not whole" (`:240` is `const list = got.body;`) |
| `HANDOFF.md:107-110`, `:88-89`, `:138-140` | `:142-145`, `:123-124`, `:173-175` | the ruling that the guard is first in v0.4.2; Link mails its own; 42 of 42 migrations |

The left column's `HANDOFF.md` lines were read in the `v042-incident-plan` worktree, whose branch has `d550ea45`
under four `docs:` commits of the incident plan: there `:107-110`, `:88-89` and `:138-140` hold these three
passages. That those commits leave `HANDOFF.md` as it was at `d550ea45` is `unverified` (no shell).

Read and unchanged: every `stripe-webhook/handler.ts` cite of the note (`:1-4, 45, 51-52, 115-127, 145-146,
173-174, 207-208, 224-226, 266-270, 276-304, 299, 312-324, 340-352, 361-399, 380, 445`); `stripe-webhook/index.ts:3,
24, 50-60, 80-87`; `subscription_read.ts:32-72`; `stripe-webhook/handler_test.ts:67-73` (`billing()`), the note's
`:206-679` for the eleven `Deps` literals that spread `billing()` (the spreads are at `:213, 234, 279, 330, 364, 416,
465, 510, 560, 625, 678`), `trialDeps` at `:710-727`, `:973-976`, `:1353`, `:1763-1769`;
`billing-checkout/handler.ts:41, 71-79, 126-158, 137, 188, 211`; `billing-checkout/index.ts:4, 39-40, 50-57, 61-62,
69-70`; `_shared/db.ts:41-45, 86-93`; `_shared/entitlement.ts:22-23, 80-82`; `_shared/stripe.ts:8, 59-71, 82`;
`_shared/price_single_source_test.ts:11-19, 35`; `account/handler.ts:88, 92-94, 110-130, 147-148, 175-177`;
`billing-portal/handler.ts:20-25`; `billing-jobs/handler.ts:31, 70-72`; `billing-jobs/index.ts:3`;
`_shared/price_catalog.ts:94`; the README's `:40-44, 162-169, 178-180, 188-190, 194-205`;
`20260910000100_accounts.sql:19, 25-26, 28, 93-94`; `20260910000200_billing_jobs.sql:13, 23`;
`20261020000500_testers.sql:76-87`; `.github/workflows/ci.yml:172`; `app/src/account.rs:210-217, 1285`;
`app/static/js/wizard.js:702-723`; `app/tests/ui_plans.rs:195`.

### 2.2 One reason in the note is out of date; its rule still holds

- **The note says** the guard's calls stay out of `stripePostFrom` because it "logs the path and Stripe's body of
  a refused call" (G10 and G11, citing `_shared/stripe.ts:96-99`, finding 9).
- **The code today:** since PR #97 it logs a fixed operation name, the status and Stripe's code and type, and
  never the path or the body (`_shared/stripe.ts:84-100, 132-137`).
- **Why no step stops.** The rule (`guard_stripe.ts` makes its own requests, G11, review M5) still stands on what
  is true today: `stripePostFrom` turns every refusal into one 502 with no status (`:136`), so the guard could not
  tell a transient refusal from a definite one, which G4's rule needs; it writes its own log line on every refusal
  (`:135`), where G11 says the guard's calls log nothing; and neither helper has a DELETE or sends an idempotency
  key (`:120-164`). T1 builds `guard_stripe.ts` as the note says. The reviewer reads G10's and G11's sentence about
  `stripePostFrom` as a stale reason, not a stale rule. The note is not edited for it here (this dispatch allows
  only §12 and the status line).

### 2.3 A placement the code forces

`billing-checkout/handler_test.ts:726-727` fails on any number of three or more digits in `index.ts`'s code. G2's
list carries `limit=100`, so its path is built in `handler.ts`, beside T1b's `openCheckoutsPath`
(`handler.ts:56-58`), and `index.ts` calls it, as it calls T1b's (`index.ts:61-62`).

### 2.4 Details the note leaves open (the reviewer starts here)

Each has the plan's reading and why it adds no design. If the reviewer disagrees with a reading, it goes to Quinn
as a decision, not to a third review round.

- **(a) A guard read that answers 2xx with a body that is not the object expected.** `subscriptionReader`, which
  the `fetchSubscription` dependency (`stripe-webhook/handler.ts:64`) is wired to (`stripe-webhook/index.ts:77`),
  throws `SubscriptionReadError` with the 2xx status then (`subscription_read.ts:58-69`). G4 names transient (the network,
  a 5xx, a 429) and definite (any other 4xx), not this. *Reading:* transient, 502, which is what today's handler
  answers for every read that throws (`stripe-webhook/handler.ts:325-330`). For the list itself G4 already decides:
  a body or item it cannot read makes the list not whole, which is definite.
- **(b) The event's subscription carries no `customer`.** A subscription from Stripe is expected to carry one
  (`unverified` here; the checkout fixture models it, `stripe-webhook/handler_test.ts:1012`), but several test
  fixtures do not (`stripe-webhook/handler_test.ts:245-260`). *Reading:* a `customer` that is not the stored id,
  absent included, is "another customer": nothing is touched and one line is logged (G4). This is H's rule that a
  subscription the guard cannot tie to the account is never cancelled (note §3).
- **(c) The list's path.** The note says "one list of that customer's subscriptions, at most 100", and G6's reasons
  rely on Stripe's default list leaving ended ones out (`account/stripe_delete.ts:216-217`). *Reading:* the delete's
  own path, `/v1/subscriptions?customer=<id>&limit=100` (`account/stripe_delete.ts:236`), for G2 and G4 alike.
- **(d) Quinn's "in full" (Q2) and G8's rule on the words "in full" (review M3).** G6 refunds the whole remainder of
  each payment. Whether Link's tax comes back through the API is U1, and the notice keeps "in full" only if G0
  shows it does (G8). *Reading, the plan's application of Q2 and G8:* Quinn's "in full" is G6's whole remainder;
  the notice's words follow G8. Nothing waits on Quinn for it. One case goes to Quinn when it arises: if G0 shows
  that refunding a payment's whole remainder does not return everything the student paid, that conflicts with
  Q2's "in full" (section 12, item 1).
- **(e) G0 may not be able to show the tax half of U1.** The S1 report's sandbox charges carried no tax
  (`docs/reports/2026-11-27-v041-s1-managed-payments.md:55-57`). Then G0 cannot show the tax comes back, and by G8's
  rule the `refunded` line drops "in full". *Reading:* that is G8's rule applied; nothing waits on Quinn for it.
- **(f) Two sentences the note does not word:** the 502 when G3's read-back finds no id, and the fixed log line for
  G2's failed list. Both are the builder's, in the shape of T1b's (`billing-checkout/handler.ts:61-63, 137`), with
  no id in either; the reviewer checks them.
- **(g) A definite refusal of the payment read.** G4's rule names three reads (the list, a re-read, the invoice
  read) and §5 the invoice read; the payment read is not named. *Reading:* before a refund, it is a read like the
  invoice read: the guard stops before the refund, changes nothing more, logs one line and answers 200 (G4, §5).
  After a definite refund refusal (G6 step 1's "reads the payment again"), a definite refusal of that read leaves
  the outcome `held`, because nothing shows the money came back, and the mark and the cancel still go ahead, as G6
  step 1 says they do after a refused refund.

### 2.5 The note's money-back words, out of date since Quinn's ruling of 2026-12-02

- **The note says** a guard refund "does not use" the yearly money-back: the notice's bracketed line "This refund
  does not use your yearly money-back guarantee." (G8's block, `note:372`, and its rule, `:390`); G6's reasons
  (`:265-267`); the §4 row on the 30-day money-back (`:507`); §6 item 7, "The yearly money-back on the kept
  subscription, as before" (`:574`); the §7 README row (`:586`); and question 2 as Quinn answered it (`:915-923`).
- **The ruling:** the guarantee covers only the first yearly charge an account ever makes, and renewals are not
  refundable. There is no allowance left for a refund to use up.
- **What the plan does.** The rule stands: a yearly duplicate is refunded in full. Its words change: a duplicate's
  refund is Knowlu's error and never a money-back refund, and the kept subscription keeps exactly the money-back
  the terms give it: 30 days from the first yearly charge an account ever makes, and none on a renewal. The
  notice's line is 4.3's, "This refund is for our mistake. It is not a money-back refund.", which replaces the
  note's bracketed line; the README's lines are 4.6's. The note gains one dated line under question 2 in its §12
  and is otherwise not edited. A builder or reviewer reads the passages above as superseded by that line, not as
  a disagreement that stops a step.
- **The draft's line.** The amendment draft r0 kept the note's line. Its r1 proposes another, "This refund is not
  the money-back guarantee." (its §3, *Emails and notices*, `draft:135-139`, and §6's guard bullet,
  `draft:306-308`). Quinn chose this plan's line (section 12, item 6). The draft's author is aligning the draft to
  it. T2b builds 4.3's line, and the draft's r1 wording is not a second authority for it.

## 3. The order of work

**Waits for Quinn's word** marks a step that can move money, touch production or change a rule. No other step
needs it. Branch for the code: `feat/v042-guard`, cut from `origin/main` when T1 starts; worktree by absolute
path; a subagent never pushes.

| # | Step | Who (model, effort) | Starts after | Quinn's word |
|---|---|---|---|---|
| 0 | Quinn's answers recorded in the note's §12; this plan written | `planner` (Opus 5.5, xhigh) | the answers | no (docs) |
| P1 | Plan review, then one re-review; reports in `docs/reports/` | `reviewer` (Opus 5.5, high) | step 0 | no; what is open after the re-review goes to Quinn as decisions |
| G0 | The sandbox read (section 5): U1 to U7, U10 (the sandbox key), U11 | **main session** | P1 | no: test mode only, moves no real money. **U10's production half is Quinn's own read** |
| T1 | The guard: `guard.ts`, `guard_stripe.ts`, their tests | `cloud-engineer` (Opus 5.5, high) | G0 | no |
| T3 | Checkout: G2 and G3 | `cloud-engineer` (Opus 5.5, high), a separate run | G0; runs beside T1 and T2 (disjoint files) | no |
| T2a | The webhook: G4's call and failure rule, G7's row rules | `cloud-engineer` (Opus 5.5, high) | T1 | no |
| T2b | The webhook: G8's order, skips, notice and shared cancel lines | `cloud-engineer` (Opus 5.5, high) | T2a | no |
| R1 | Code review of T1 with T2a and T2b; then of T3 | `reviewer` (Opus 5.5, high) and `contract-reviewer` (Opus 5.5, xhigh) on the same diffs | T2b; T3 | no |
| T4 | The README's Billing section | `docs-keeper` (Sonnet 5.5, high), then `reviewer` (Opus 5.5, high) | R1 passes | no (docs) |
| PR | One PR for T1 to T4; CI's `cloud` job green, 0 other warnings | main session | T4 | no (a push of a lane branch) |
| S | Staging deploy of the three functions from the PR head, and the staging proof S-a to S-e (section 6) | **main session** | PR's CI green; **before any other lane deploys these three functions to staging** (B2's D19 step 1; the money-back lane's) | no (staging and the sandbox) |
| M | Merge the PR | main session | S passes; reviewer and contract-reviewer PASS on the final diff | **waits for Quinn's word** (a money lane: "money ... still ask Quinn", `HANDOFF.md:217-219`) |
| D | Production deploy of the three functions | **main session** | M; Quinn reads U10's production key first | **waits for Quinn's word** (Q6) |
| PP | The production proof, trial path only (section 7) | **main session** | D | **waits for Quinn's word** (Q4) |
| T4b | `HANDOFF.md`, the roadmap's §5.8 row and its §5.5 alert line (Q3) | `docs-keeper` (Sonnet 5.5, high), then `reviewer` (Opus 5.5, high) | PP | no (docs) |

**The order with B2 and the money-back lane** (note §7, *The order with B2*; Q6; B2's note, *Decision: the order*,
`docs/specs/2026-12-01-v042-privacy-bump-b2-design.md:562-579`; round 1's review, I4). All three functions bundle
`_shared/price_catalog.ts` (`stripe-webhook/index.ts:3`, `billing-checkout/index.ts:4`, `billing-jobs/index.ts:3`).
B2 moves its `TERMS_VERSION` (`_shared/price_catalog.ts:94`). The money-back ruling means the money-back lane must
change `WORDS.moneyBack` (`:113`), which the confirmation prints for a yearly plan (`stripe-webhook/handler.ts:204`)
and the plans sentence uses (`price_catalog.ts:257`), and probably `TERMS_VERSION`; its deploy of the three
functions then follows its page, as B2's does.
- **S finishes before any lane that deploys these three functions or edits `_shared/price_catalog.ts` deploys
  them to staging:** B2's D19 step 1, and the money-back lane's staging deploy. Either deploy overwrites the
  guard's.
- **D runs only from a `main` commit that carries neither B2 nor another lane's change under `_shared/`.** Before
  D, the main session runs D step 1's two reads (section 7): the `_shared/` diff, then `git log origin/main` for
  B2's merge. If B2 has merged by then, whether before M or after it, D does not run: B2's note sends "a guard
  that has merged but not gone to production" with the tag's billing-function deploy, its D12 step 2, after the
  site deploy, and PP runs after that deploy (B2 note `:575-579`). If the money-back lane's catalog change is on
  that commit, the guard rides that change's own deploy, after its page, in the same way.

**Other v0.4.2 lanes.** Item (c), finding 9, is merged (#97), so nothing waits on it here. The rejoin lane (#106)
touches no file of this plan's (note §10). Two other lanes edit `cloud/supabase/README.md`. B2's T2 edits two of
its sections: Google connection (`:40-44`) and Forwarded mail (`:104-105`, and a new cron line beside `:116-118`)
(B2 note `:1098`; its N4, `:1247-1249`). The money-back lane will rewrite the Billing section's money-back bullet
(`:194-195`), which T4 also edits (4.6). Whichever of these lanes merges second rebases and finds its bullets by
heading (note §7).

## 4. The tasks

### 4.0 Rules for every code task (T1, T2a, T2b, T3)

- **The brief is extracted by heading:** the task's own subsection here, the note's sections it names, and the
  G0 results (section 5). Never by line number.
- **Tests first.** Each test named below is written first, run, and seen to fail for the reason it names; the
  builder's report quotes that failing run. A test that passes before the code is written stops the task
  (section 10).
- **The gate** is CI's `cloud` job, run as CI runs it from the repository root: `deno check` (`ci.yml:155`),
  `deno lint` (`:158`) and `deno test` (`:172`), all clean. Every Stripe and database call is injected; no test
  reads a `STRIPE_*` value or leaves the machine (`CLAUDE.md:168`); test data uses `example.invalid` and invented
  ids (note §4, *The two overriding rules*).
- **The price rule's trap.** `_shared/price_single_source_test.ts:11-19, 35` reads every non-test `.ts` file in
  `billing-checkout/`, `stripe-webhook/`, `billing-jobs/` and `billing-portal/` (its `FOLDERS`, `:11`; this lane's
  code is in the first two) and fails on a dollar figure, a decimal money figure, `STRIPE_PRICE_`,
  "per month" or "a month". In code and comments write "an invoice for nothing", never a dollar sign before a
  digit (note §4).
- **What no task touches:** any file on the contract list (`CLAUDE.md:136-138`), any file under `_shared/`, any
  migration, any file under `app/` or `engine/` (note §7, G11). A diff that names one stops the task.
- **Logs** (G10): the account id is allowed; never a Stripe id, a request path, an address, Stripe's error body or
  any error's message.
- **Size.** Behaviour and tests are specified here; the code is the builder's. No task here pre-writes code.

### 4.1 T1: the guard (`guard.ts`, `guard_stripe.ts`)

**Who:** `cloud-engineer` (Opus 5.5, high): `cloud/`, money, fully specified and checked by tests (note §10).
Review: R1.

**Files.**
- New: `cloud/supabase/functions/stripe-webhook/guard.ts`, `guard_stripe.ts`, `guard_test.ts`, `guard_stripe_test.ts`.
- Named, not edited: `_shared/stripe.ts` (only `formEncode` and `STRIPE_API_VERSION` are imported, `:8, :82`);
  `stripe-webhook/subscription_read.ts` (G5's re-reads go through the existing `fetchSubscription` dependency,
  `stripe-webhook/handler.ts:64`, which `stripe-webhook/index.ts:77` wires to `subscriptionReader`, `:32-72`; injected);
  `stripe-webhook/handler.ts` (T2's).
- Contract list: none of these files is on it.

**Waits for G0's answers** (section 5): the invoice list's path, how a paid invoice names its payment and that
payment's id shape (U2); the refund's parameters (U2); Stripe's status and code for "the same key is in use" (U3),
which the refund's transient branch must recognise (G4); the cancel's parameters for no proration and no final
invoice (U4); what a second `DELETE` answers (U11).

**Tests written first** (note §8, as named there):
- `guard_test.ts`: `one_live_subscription_is_never_touched`; `the_earliest_is_kept_whatever_the_lists_order`;
  `a_tie_on_created_goes_to_the_smaller_id`; `a_subscription_without_this_accounts_id_is_never_counted_or_cancelled`;
  `nothing_happens_unless_the_kept_one_is_active_or_trialing_and_not_cancelling`;
  `a_kept_one_that_reads_ended_on_its_own_read_cancels_nothing`; `a_duplicate_that_reads_ended_on_its_own_read_is_left_alone`;
  `a_transient_reread_failure_is_502_and_a_definite_one_changes_nothing`; `the_steps_run_reread_then_refund_then_mark_then_cancel`;
  `a_trial_duplicate_is_cancelled_with_nothing_refunded` (and a 100% code); `a_paid_duplicate_is_refunded_once_per_payment`;
  `an_already_refunded_payment_is_not_refunded_again`; `a_partly_refunded_payment_gets_only_its_remainder`;
  `a_transient_refund_failure_stops_before_the_mark`; `a_definite_refund_refusal_is_read_again`;
  `a_refused_cancel_on_a_subscription_that_has_ended_counts_as_done`; `a_definite_cancel_refusal_is_left_by_hand_without_a_5xx`;
  `a_list_that_is_not_whole_changes_nothing`; `three_live_cancels_the_two_later`;
  `deliveries_that_see_different_lists_never_cancel_the_earliest`; `the_ended_statuses_are_the_ones_the_row_calls_canceled`
  (it compares `guard.ts`'s list with `entitlementFromSubscription`'s `canceled`, exported at
  `stripe-webhook/handler.ts:232`, for each Stripe status; `guard.ts` itself does not import `handler.ts`).
- Added by this plan for section 2.4's readings, each tied to the note's rule it reads: a definite payment read
  before a refund changes nothing more (2.4 g, G4); a definite payment read after a refused refund gives `held`,
  and the mark and the cancel go ahead (2.4 g, G6 step 1); a re-read that answers 2xx with a body that is not a
  subscription is transient (2.4 a).
- Added in round 1 (review m3), tied to G6 step 2 and Q7: `a_definite_mark_refusal_is_reported_and_the_cancel_still_runs`:
  the duplicate is reported with its mark refused, the cancel is still called, and its outcome is the one its
  refund step gave.
- `guard_stripe_test.ts`: the paths and methods (the cancel is a `DELETE`); the idempotency key on the refund only,
  none on the metadata write or the `DELETE`; `Stripe-Version` on every call, equal to `STRIPE_API_VERSION`; a
  refusal throws with only a status, a code or "network", and `logsOf`-style capture shows nothing logged (the
  helper is `stripe-webhook/handler_test.ts:1353`; this file keeps its own copy or the same shape); a code that is
  not lower-case words and underscores is dropped; an id of the wrong shape, of each kind, is refused before any
  request; `guard_stripe.ts` imports neither `stripePostFrom` nor `stripeGetFrom` (read as text).

**The change (behaviour).**
- `guard.ts`, pure over injected calls:
  - **Ended** is `canceled` and `incomplete_expired`, written once (G11).
  - **Counted** (G5): listed subscriptions whose `metadata.account_id` is the account and whose status is not
    ended. Anything else is never counted and never touched.
  - **Kept** (G5, Q1): the earliest `created`, a tie to the smaller id, whatever the plan or status.
  - **The clear case** (G5): two or more counted, and the kept one `active` or `trialing` with
    `cancel_at_period_end` not `true`. Otherwise a reason to leave, from G10's list.
  - **Fresh reads** (G5, review I1): the kept one, then each duplicate, read by id through the injected
    `fetchSubscription` (the `Deps` field, `stripe-webhook/handler.ts:64`, passed in by T2a). The kept one must still read `active` or `trialing` and not cancelling, or nothing
    happens. A duplicate goes ahead only if it still reads live and still carries the account's id. A 404 or a
    definite answer is "does not read live"; a transient failure is thrown for the 502. The choice of kept one is
    never redone after a read.
  - **Each duplicate, in order** (G6): refund every paid invoice above nothing through the payment behind it, for
    the remainder read just before, under a key made from the payment's id and that remainder (a remainder of
    nothing sends no refund and counts as refunded); then the mark `knowlu_duplicate` = `nothing_charged`,
    `refunded` or `held`; then the immediate cancel. A transient failure at any step is thrown before the next
    step. A definite refund refusal reads the payment again (`refunded` if nothing remains, else `held`, and no
    further refund is tried); a definite mark refusal is recorded and the cancel still goes ahead (Q7); a refused
    cancel reads the subscription again (ended is done; else transient is thrown, definite is left for a by-hand
    fix).
  - **What it returns:** nothing to do; or a reason to leave everything (with the step and status, for G10's
    line); or, per duplicate, its outcome, whether its mark was refused and whether it is cancelled, with the kept
    one's fresh read (T2a writes the row from it, G7 c).
- `guard_stripe.ts`: the list (`/v1/subscriptions?customer=<id>&limit=100`, 2.4 c), a duplicate's paid invoices,
  the payment read, the refund with its key, the metadata write and the `DELETE`, each its own request with the
  key and `STRIPE_API_VERSION`; every id checked against the guard's own shapes first (`sub_`, `cus_`, `in_`, and
  the payment kind G0 names; W6: not imported from `account/`); a refusal parsed for `error.code` only and thrown
  with a status, that code (kept only if lower-case words and underscores) or "network"; nothing logged.

**Done when** the two test files pass with the gate (4.0), and `price_single_source_test.ts` still passes.

### 4.2 T2a: the webhook calls the guard, and the row follows the kept subscription

**Who:** `cloud-engineer` (Opus 5.5, high), after T1: it calls T1's interface (note §10, which splits T2 in two
runs on the same files, as review r1's "For the plan" asks). Review: R1.

**Files.**
- Edited: `stripe-webhook/handler.ts`, `stripe-webhook/index.ts`, `stripe-webhook/handler_test.ts`.
- Named, not edited: `guard.ts` and `guard_stripe.ts` (T1's); `subscription_read.ts`; `_shared/db.ts`;
  `billing-jobs/handler.ts`, which imports `chargeDate` from this handler (`billing-jobs/handler.ts:31`), so
  `chargeDate` stays exported and unchanged; `20260910000100_accounts.sql`, whose comment on `updated_at`
  (`:93-94`) stays as it is (applied migration).
- Contract list: none of these files is on it.

**Tests written first** (T2a's share of note §8's `handler_test.ts` list):
`a_second_live_subscription_is_cancelled_and_the_row_names_the_first`; `the_duplicates_cancel_never_marks_the_row_canceled`;
`an_ended_subscription_does_not_overwrite_a_live_one`; `the_row_prefers_a_live_subscription_the_cloud_works_for`;
`the_guards_stamp_is_the_time_of_its_read_and_never_moves_backward`; `a_late_copy_of_the_cancelled_duplicate_does_not_rewrite_the_row`;
`a_row_left_on_a_cancelled_duplicate_is_moved_to_the_one_counted`; `a_definite_mark_refusal_still_cancels_and_is_left_for_a_by_hand_notice`
(the "sends no notice" half holds trivially until T2b, which keeps it passing);
`a_live_subscriptions_row_is_written_before_the_guard_list`; `a_definite_list_refusal_writes_the_row_logs_one_line_and_answers_200`
(and a list that is not whole); `an_ended_event_with_a_refused_list_writes_its_own_copy`; `the_guard_runs_on_a_stale_event`;
`a_deleted_account_is_still_ignored_before_any_stripe_call`; `an_event_on_another_customer_changes_no_subscription`
(with an event whose subscription has no `customer`, 2.4 b); and the text test on `index.ts`: `accountCustomerId`
reads `accounts` by account id with `select=stripe_customer_id`, `currentSubscriptionId` reads `entitlements` by
account id with `select=stripe_subscription_id`, and `accountEmail`'s pin (`handler_test.ts:973-976`) still holds.

**The defaults for today's tests** (note §8). The file builds twelve `Deps` literals: eleven spread `billing()`
(`handler_test.ts:67-73`; the spreads at `:213-678`) and `trialDeps` (`:710-727`) lists its own fields. The guard's
defaults go into those two places only: one live counted subscription, a stored customer that matches it, and a
`currentSubscriptionId` that names it, so G7 (f) never fires there. They are chosen so that no existing test gains
a call it counts, a log line it counts (several count lines exactly, e.g. `:1393, :1424, :1477, :1524`) or a field
in a response body it compares. The type check finds any literal missed. **If a default cannot keep an existing
assertion as it is, stop** (section 10).

**The change (behaviour).**
- **`Deps` gains** `accountCustomerId` (a read of `accounts.stripe_customer_id` by account id, not folded into
  `accountEmail`, `index.ts:80-87`), `currentSubscriptionId` (a read of `entitlements.stripe_subscription_id` by
  account id, beside `currentUpdatedAt`, `index.ts:50-60`; the column is `20260910000200_billing_jobs.sql:13`) and
  the guard's Stripe calls, built in `index.ts` from `guard_stripe.ts` with the key it already reads (`index.ts:24`).
  No new secret (note §7).
- **When it runs** (G4): on the three `customer.subscription.*` events, `checkout.session.completed` and
  `invoice.payment_failed`, after every existing early exit (`handler.ts:276-304`) and once the subscription is in
  hand (`:310-338`), whether or not the stale check skipped the event's own write. Never on `trial_will_end`
  (`:306-308`).
- **What it reads first** (G4): the stored customer. None stored, or the event's subscription on another customer
  (2.4 b): nothing is done to any subscription, one line.
- **The row** (G7):
  - (e) a live, unmarked event writes the row exactly as today (`:346-352`), and the guard runs after;
  - (a) an event whose subscription carries `knowlu_duplicate` never writes the row;
  - (b) an ended, unmarked event that passes the stale check runs the guard's list first; if a counted live
    subscription exists, the earliest counted `active` or `trialing` one, or else the earliest counted live one,
    is re-read, and the row is written from that read if it reads live; otherwise the event's own copy, as today.
    A stale ended event is skipped, as today;
  - (c) after the guard cancels, the row is written from the kept one's fresh read;
  - (f) when exactly one is counted and `currentSubscriptionId` names another, the counted one is re-read and the
    row written from the read, if it reads live and carries no mark (Q8);
  - (d) every write under (b), (c) and (f) is stamped with `deps.nowSeconds()` taken when the read it is written
    from returned, and never earlier than the row's own stamp (`currentUpdatedAt`) (review I2).
- **The comment** on `currentUpdatedAt` (`handler.ts:45`, "It carries the EVENT's `created`") is rewritten to say
  that a guard write carries the function's own clock (re-review N1).
- **Failures** (G4's rule, review I4): a transient one answers 502 and records nothing, with a live event's row
  already written; a definite one or a list that is not whole leaves the subscriptions as they are, keeps the
  event's own row write (or its own copy under (b)), logs one line and answers 200. A definite cancel refusal the
  guard reports is a line and 200 too.
- **Lines** (G10): `stripe-webhook: <account id>: a second subscription was cancelled (<outcome>)`;
  `stripe-webhook: <account id>: two live subscriptions were left as they are (<reason>)`; `stripe-webhook: <event
  type>: the guard could not <list|re-read|read the invoices|refund|mark|cancel> (<status or network>)`, a definite
  refund refusal adding Stripe's code. Nothing else from Stripe.
- **Response bodies** keep today's shapes (`{ ok: true }`, `{ stale: <id> }`, `:353`); the note adds no field.
- **On `checkout.session.completed`** the guard is called after the row write and before `confirmSubscription`
  (`:354-356`), so T2b's order test needs no move (G8, review M1).

### 4.3 T2b: what the student is told

**Who:** `cloud-engineer` (Opus 5.5, high), after T2a, on the same three files. Review: R1.

**Files.** Edited: `stripe-webhook/handler.ts`, `handler_test.ts` (and `index.ts` only if the notice needs a
dependency T2a did not wire; the note names none). Contract list: none.

**Waits for G0's U1 answer** (section 5): the `refunded` line's final words.

**Tests written first** (T2b's share of note §8): `a_guard_failure_on_checkout_completed_answers_502_before_any_send`;
`no_confirmation_and_no_reminder_for_a_duplicate`; `the_notice_is_sent_once_on_the_marked_cancel` (a failed send is
502 with nothing recorded and is sent once on redelivery; a failed record after a send is 200);
`the_notice_texts_whole` (each of the three outcomes, with the Kept line and without it, a refused list among the
cases, and the yearly line, in 4.3's words, only for a refunded yearly duplicate; the words from an invented catalog, as
`handler_test.ts:25-52` builds one); `the_cancel_lines_are_one_constant_for_the_confirmation_and_the_notice`, the way
`the_promotion_sentence_is_one_constant_for_both_mails` does it (`handler_test.ts:1763-1769`); `the_notice_holds_no_id`.

**The change (behaviour)** (G8).
- **The order:** on `checkout.session.completed`, the row write, the guard, the confirmation, the record; a guard
  failure that answers 502 comes before any send. On a marked `customer.subscription.deleted`: the guard's list
  (which gives the Kept line), the notice, the record.
- **The skips:** a subscription that carries the mark, or that this run cancelled, gets no confirmation (D6b) and
  no reminder (D6: the reminder's fresh read, `handler.ts:428-448`, carrying the mark is recorded and answered 200
  with nothing sent). The existing status checks stay (`:380, :445`). Known limit, kept (review M9): under list lag
  the duplicate's own confirmation can still go.
- **The notice:** sent on `customer.subscription.deleted` when the subscription carries the mark, to `accountEmail`,
  under D6b's rules (`:361-399`): a failed send answers 502 and records nothing; after a send nothing answers 5xx (a
  failed record is logged, the account id only, and answered 200); it does not wait behind the stale check; a
  deleted account's event is ignored before it (`:304`).
- **The text**, built beside the two mails (`:157-211`):
  - subject "We cancelled a second Knowlu subscription"; the opening paragraph, the reply line and the cancel lines
    as the note's block gives them, word for word;
  - "Kept: " and "Cancelled: " lines built by `planWords` (`:115-127`) with the catalog's tax words, as the
    confirmation's plan line is (`:200`); the Kept line from the kept one in the guard's list (U6), and only while it
    is live there; with the list refused or not whole, the notice goes without it;
  - the money line from the mark: `nothing_charged` "The cancelled one had not charged you anything."; `refunded`
    the words section 5 records from U1 (with "in full" only if G0 showed the tax comes back, G8, review M3);
    `held` "Its charge has not been refunded yet. Reply to this message and we will refund it.";
  - "This refund is for our mistake. It is not a money-back refund." only for a yearly duplicate (its catalog
    entry's key is `yearly`) whose mark is `refunded` (Q2 as amended, section 2.5). This line replaces the note's
    bracketed line (G8's block, `note:372`), per Quinn's money-back ruling of 2026-12-02, and Quinn chose it on
    2026-12-02 (section 12, item 6); the brief carries section 2.5 with G8;
  - no id, no link, no "monthly", and no amount written outside the catalog (`price_single_source_test.ts`).
- **One constant for the cancel lines.** The confirmation's two lines (`handler.ts:207-208`) move into one
  constant, written once, used by the confirmation and the notice. The confirmation's bytes do not change (the
  existing `the_four_confirmation_texts`, `handler_test.ts:1048`, keeps passing unedited). The reminder keeps its
  own "To cancel before then" lines (`:173-174`), unchanged.

### 4.4 T3: checkout asks Stripe, and stores a customer once

**Who:** `cloud-engineer` (Opus 5.5, high), a separate run beside T1 and T2; its files are disjoint from theirs
(note §10). Review: R1.

**Files.**
- Edited: `billing-checkout/handler.ts`, `billing-checkout/index.ts`, `billing-checkout/handler_test.ts`.
- Named, not edited: `_shared/db.ts` (G3 uses `restPatch`, `:86-93`, and `restSelect`, `:41-45`, as they are);
  `_shared/stripe.ts` (G2's list goes through `stripeGetFrom`, `:154-164`); **`app/src/account.rs`, which is on the
  contract list and is not edited**: it shows the server's sentence for any refusal (`provider_error`,
  `:210-217`, reached from `post_for_url` at `:1285`), so G2's 409 and 502 reach the student with no app change;
  `app/static/js/wizard.js:718` and `app/static/js/carried/account.js:208` show that sentence (note §1).
- Contract list: of the files above, only `app/src/account.rs` is on it, and it is named, not edited.

**Tests written first** (note §8, `billing-checkout/handler_test.ts`):
`a_live_subscription_at_stripe_is_refused_before_anything_is_written` (one case per `LIVE_STATUSES` status; no
expiry, no consent row, no session); `an_ended_incomplete_or_paused_subscription_at_stripe_is_not_refused`;
`a_failed_or_partial_subscription_list_is_502_and_writes_nothing`; `no_list_for_a_customer_made_and_stored_by_this_request`;
`a_customer_stored_first_by_another_request_is_the_one_used` (review M2); the `index.ts` text test (review I3):
`saveCustomerId`'s body patches `accounts` with the `stripe_customer_id=is.null` filter, then reads
`stripe_customer_id` back, as the tester view's body is read (`handler_test.ts:703-715`); and the two order tests
(review M2): the ordinary order (method, user, parse, D3, account, 18+, tester, D5's row, G2's list for a stored
customer only, D4, then the customer and its store when none is stored or T1b's expiry when one is, consent,
session) and the losing request's order (the same up to D4, then customer, conditional store, G2's list, expiry,
consent, session). Source of the order: `docs/plans/2026-11-19-v041-pricing-plan.md:421-422`, with T1b's expiry
(`handler.ts:346-350`) and G2 inserted.

**The defaults for today's tests.** The new list's default in `fakes()` (`handler_test.ts:69-109`) answers a
whole, empty list and is not recorded, as `listOpenCheckouts`' default is not (`:85-86`), so `THE_PURCHASE`
(`:129-136`) and every order assertion keep their meaning. `testerDeps()` (`:637-669`) gains the same default; its
accounts have no stored customer, so no list runs there. The three fakes of `saveCustomerId` (`:88, :564, :655`)
change type and answer the id they were given.

**The change (behaviour).**
- **G2.** `Deps` gains the customer's subscription list, read through `stripeGetFrom` (`null` on any non-2xx,
  `_shared/stripe.ts:162`), on the path 2.4 (c) names, built in `handler.ts` (2.3). It runs after D5's row check
  (`handler.ts:311-318`) and before D4 (`:320-335`), and only when `account.stripe_customer_id` is set. A listed
  subscription in `LIVE_STATUSES` (`:41`) gets the 409 with D5's sentence word for word (`:316`); no account-id
  check on the items. `null`, a body without a `data` array, a `has_more` that is not `false`, or an item without a
  `sub_`-shaped id and a string status answers 502 "the payment provider did not list this account's
  subscriptions", with one fixed log line (2.4 f) and nothing written. The trial rule (`:314, :318`) and T1b
  (`:126-158`) are unchanged.
- **G3.** `saveCustomerId` (`:188`) returns the id the account holds after the store, or `null`. In `index.ts`
  (`:69-70` today) it becomes `restPatch` on `accounts` with `id=eq.<account>&stripe_customer_id=is.null`, then
  `restSelect` of that account's `stripe_customer_id`. In `handler.ts` (`:337-350` today): a `null` answers 502
  with nothing more written (2.4 f); the same id as the one just created goes on as today (no list, no expiry); a
  different id is the losing request, which runs G2's list, then T1b's expiry, then the consent row and the
  session, all on the stored id, and a live subscription there is the 409 after its own customer, with no consent
  row and no session. The unused customer stays in Stripe (Knowlu never deletes customers, `account/handler.ts:92-94`).
- **The 409 bullet stays true:** checkout keeps one live list, `LIVE_STATUSES` (G2, review N2).

### 4.5 R1: code review

**Who:** `reviewer` (Opus 5.5, high) and, on the same diffs, `contract-reviewer` (Opus 5.5, xhigh): no
contract-list file changes, but the lane cancels and refunds money (note §10). Two diffs: T1 with T2a and T2b, then
T3. Reports: `docs/reports/2026-12-0X-guard-code-review.md` (the date of the run), and a re-review of the fixes.

**They start with:** section 2.2 and the readings of 2.4; the defaults for today's tests (4.2, 4.4); every log line
against G10; that `git diff --name-only` names no contract-list file, nothing under `_shared/`, `app/`, `engine/`
or `migrations/`; that each builder's report quotes its tests failing first; the ledger rows for I1 to I4
(section 9), each with its test.

### 4.6 T4: the README's Billing section

**Who:** `docs-keeper` (Sonnet 5.5, high), then `reviewer` (Opus 5.5, high). After R1 passes, so the README states
what was built.

**File:** `cloud/supabase/README.md`, the section headed "Billing", found by heading. B2's T2 edits the sections
headed "Google connection" (`:40-44`) and "Forwarded mail" (`:104-105`, and a cron line beside `:116-118`); the
money-back lane will rewrite this section's money-back bullet (`:194-195`), which T4 also edits; whichever merges
second rebases and finds its bullets by heading (section 3). Contract list: not on it.

**The edits** (note §7's README row):
- **The 409 bullet** (`:162-165` today): the live subscription may be the one the row names or one Stripe lists.
- **"One open page"** (`:166-169`): its last sentence's limits (two requests in the same instant; a page paid
  seconds before the webhook records it) are closed by the guard; say how in one sentence each (G2, G3, the
  webhook's guard).
- **A new guard bullet:** what the webhook does with a second live subscription (keeps the earliest, refunds,
  marks `knowlu_duplicate`, cancels at once, notices the student, points the row at the kept one), the log lines to
  watch, and that a guard write stamps the row with the function's own clock, not the event's `created` (G7 d,
  re-review N1); the applied migration's comment (`20260910000100_accounts.sql:93-94`) is not edited.
- **"A refund by hand":** the second-subscription bullet (`:198-205`) is replaced by the note's §6 items 1 to 7,
  including that a duplicate on a deleted account is found only when the student writes in (review M6). Where an
  item says "for a yearly one as question 2 rules", the README says it: refunded in full as Knowlu's error, never
  a money-back refund (section 2.5). Item 7 reads: "The money-back on the kept subscription, as the terms give it:
  30 days from the first yearly charge an account makes; renewals are not refundable." If T4 merges before the
  money-back amendment, item 7 keeps the note's wording, and the money-back lane rewords it.
- **The money-back bullet** (`:194-195`) gains: "A refund on a subscription marked `knowlu_duplicate` is a refund
  for Knowlu's error, never a money-back refund." (Q2 as amended, section 2.5; review W4.)

### 4.7 T4b: `HANDOFF.md` and the roadmap, afterwards

**Who:** `docs-keeper` (Sonnet 5.5, high), then `reviewer` (Opus 5.5, high). After PP, on that day's `main`.

**Files:** `HANDOFF.md`, `docs/plans/2026-11-21-v04x-to-v050-roadmap.md`. Contract list: neither.

**The edits** (note §7): in `HANDOFF.md` §1, the "First in v0.4.2" item (a) (`:142-145` today) is marked done, with
the PR, the merge commit, the staging report and the production deploy; found by heading, because all five v0.4.2
lanes edit this file. In the same §1, the bullet that says staging holds #96, #97 and #107 and production holds
none of them (`HANDOFF.md:39-41` today) records that `billing-checkout`, `stripe-webhook` and `billing-jobs` now
carry #96, #97 and #107 in production, from the commit they were deployed from (Quinn, 2026-12-02, section 12,
item 5), and that the other 24 of the 27 functions (`HANDOFF.md:39`) keep waiting for Quinn's word (round 2, I-A).
In the roadmap's §5.8 (`:1182-1215` today), one row for the guard: a function deploy outside
the tag (Q6); or, if B2 merged first, part of the tag's billing-function deploy; or, if the money-back lane's
catalog change merged first, part of that change's deploy. In the
roadmap's §5.5, the cloud track's v0.5.0 row (`:1096` today), one line: the alert to the support mailbox for
`held`, "left as they are" and "could not mark" (Q3). It is a docs edit of a ruling and needs no ask (review m2).

## 5. G0: the sandbox read (main session, test mode, before T1)

**Who and where.** The main session, which holds the Stripe CLI and staging; no subagent holds a session (note
§10). Stripe's sandbox only, with test cards, as the S1 report worked (`docs/reports/2026-11-27-v041-s1-managed-payments.md:11-12`).
If the CLI is not signed in to the sandbox, Quinn signs it in. Nothing on staging or production changes. It moves
no real money. The details go to `docs/reports/2026-12-0X-guard-g0-sandbox-read.md` with what it left in the
sandbox; the answers go into the table below, which is this plan's ledger for them (note §8, *G0*).

**What to do, and what each answer changes** (note §9):

| U | Do | Record | Stops |
|---|---|---|---|
| U1 | Refund a paid sandbox invoice's payment through the API with the sandbox secret key | allowed or refused, with the status and code; whether the tax came back (if the charge carried any) | **Not a stop if refused with a 4xx**: Q5, ship with every outcome `held`; no code changes. **Stop T1** if refused with a 5xx or 429 (G4 would read it as transient and answer 502 to every delivery). |
| U2 | Read a paid sandbox invoice at `2025-03-31.basil`; list a subscription's paid invoices | how a paid invoice names its payment; that payment's id shape; the fields that give what was paid and what was refunded; the list's path and filters | **Stop T1** if a paid invoice cannot be tied through the API to a payment that can be refunded. |
| U3 | Refund a payment already refunded; a disputed charge (Stripe's disputing test card); more than remains; one key twice with the same terms; the same key at once from two calls; one key again with another amount; read Stripe's page on how long a key lasts | each answer's status and code; the "key in use" status and code (T1's transient branch matches it) | **Stop T1** if Stripe refunds more than remains, or answers a reused key with other terms as a success (M rests on both, note §3). |
| U4 | Cancel at once (`DELETE`) one trialing and one active sandbox subscription, each marked first | whether an invoice or a proration is made; the parameters that ask for neither; whether `customer.subscription.deleted` carries the mark | **Stop T1** if an invoice or a proration is made (M: the guard never creates a charge). **Stop T2b** if the event lacks the metadata (the notice is keyed on the mark). |
| U5 | Within a second of a checkout completing, list the customer's subscriptions and read the new one by id, three times; the same within a second of an immediate cancel | whether each shows the new state, each time | **Stop, to Quinn,** if a read by id lags as a list can (H's fresh reads rest on it, review I1). A lagging list alone is not a stop: record it (G8's known limit, M9). |
| U6 | Compare one listed subscription with its single read | whether the list item carries the first item's price and period end | **Stop T2b's Kept line only** if it does not. |
| U7 | Try to create a subscription through the API, outside Checkout, under Managed Payments | allowed or refused | Not a stop: if refused, S-b and S-c use concurrent checkouts, as written. |
| U10 | Refund, mark and cancel with the sandbox key (the three acts above) | that the sandbox key may do all three | **Production half: Quinn reads the production key's kind in the Dashboard before D.** A key without the refund right gives `held` (Q5); without the subscription-write right, a refused mark (Q7); without the cancel right, Quinn decides before D. |
| U11 | Send the same `DELETE` twice; read the subscription after | the second answer; the read after it | **Stop T1** if the second answer is neither a definite refusal nor the ended subscription. |

U8 (what Link mails on a cancel or a refund, and whether Link's refunds go through the same payment) is live only:
recorded the first time it happens, PP included. U9 (the webhook's timeout and how long Stripe retries) is not
G0's: as the note's §9 gives it, the main session reads Stripe's webhook page, and the staging proof records the
run times (section 6); it is not a stop, and no task waits on it. U12 (a `PATCH` that matches no row is a success)
is settled on staging in S-b.

**The results** (the main session fills this in; T1, T2b and T3 start only when every row is filled):

| U | Answer, with the date | What the plan does with it |
|---|---|---|
| U1 | Allowed (2026-12-02). A full refund through the API of a Managed Payments payment (the invoice's issuer is Stripe) succeeded for the whole charge, 1299 of 1299. That charge carried $0.00 tax, so tax coming back was not shown | the `refunded` line: with the tax shown to come back, "Its charge is refunded in full, to the card or account you paid with."; otherwise "Its charge is refunded, to the card or account you paid with." (G8, review M3; 2.4 d and e). If the whole remainder does not return everything the student paid: section 12, item 1, before T2b |
| U2 | Read (2026-12-02). At `2025-03-31.basil` a paid invoice names no payment itself: `GET /v1/invoice_payments?invoice=<id>` returns one item, `status` `paid`, whose `payment.type` is `payment_intent` and `payment.payment_intent` is a `pi_…` id. That payment intent's `latest_charge` gives `amount` and `amount_refunded`. A refund is `POST /v1/refunds` with `payment_intent=<pi>` (and `amount` for a part). A subscription's paid invoices: `GET /v1/invoices?subscription=<id>&status=paid`; each names its subscription at `parent.subscription_details.subscription` | T1's invoice and payment paths, the payment id shape, the refund's parameters |
| U3 | Read (2026-12-02). Already refunded: refused, `invalid_request_error`, code `charge_already_refunded`. More than remains: refused, `invalid_request_error`, no code ("greater than unrefunded amount on charge"; above the charge itself, "greater than charge amount"). Disputed (the disputing test card): refused, code `charge_disputed`. One key twice with the same terms: the first refund comes back again, same id. One key with another amount: refused, type `idempotency_error`. The same key at once from two calls: one succeeds and the other is refused with code `idempotency_key_in_use`, which is T1's transient match. Key lifetime, from Stripe's page: "For API v1, you can remove keys from the system automatically after they’re at least 24 hours old." | T1's "key in use" match |
| U4 | Read (2026-12-02). `DELETE /v1/subscriptions/<id>` with `invoice_now=false` and `prorate=false`: one trialing and one active (yearly, paid) subscription each went to `canceled` with no new invoice, no proration line and no pending invoice item. `customer.subscription.deleted` carried the metadata mark both times. Both subscriptions were made through the API (U7), not through Checkout | T1's cancel parameters |
| U5 | Read (2026-12-02). After a create and after an immediate cancel, the list and the read by id both showed the new state on the first read, sent as soon as the write returned, and on two more. A CLI call takes 1.5 to 3 s, so "within a second" here is the write's own return. Not tried after a Checkout completing: S-b records that | — |
| U6 | Read (2026-12-02). A listed subscription carries the same first item's price and `items.data[0].current_period_end` as its single read (this version has no top-level `current_period_end`) | T2b's Kept line |
| U7 | Allowed (2026-12-02): `POST /v1/subscriptions` with a saved test card made a trialing and an active subscription. They are not Managed Payments subscriptions (their invoice's issuer is `self`, with no tax line), so S-b and S-c still use concurrent checkouts | S-b and S-c's method |
| U10 | The sandbox key refunded, marked and cancelled (2026-12-02) sandbox; production: Quinn's read before D | — |
| U11 | Read (2026-12-02). The second `DELETE` is refused: `invalid_request_error`, code `resource_missing` ("No such subscription"), and the subscription still reads `canceled` | T1's refused-cancel branch |

## 6. The staging proof (main session; staging and the sandbox; after R1 and T4, on the PR's head)

This is the lane's live run of the student journey (`CLAUDE.md:189-192`): a scratch profile on a scratch vault,
driven through the app's DOM, against staging. The main session runs it and holds every session; no subagent
does. Its report goes to `docs/reports/2026-12-0X-guard-staging-proof.md`, with each guard run's time (U9). **It
finishes before any lane that deploys these three functions or edits `_shared/price_catalog.ts` deploys them to
staging:** B2's D19 step 1, and the money-back lane's staging deploy (section 3).

**Deploy.** The three functions together, from the PR head, with the runbook's commands
(`docs/reference/price-change.md:99-103`): `billing-checkout`, `stripe-webhook`, `billing-jobs`. Not `account`
(note §7). No migration, no secret.

**The cases** (note §8, *The staging proof*):
- **S-a, gap 2, through the app's DOM.** Disable the staging endpoint in test mode (the CLI, or Quinn in the
  Dashboard), so only G2's list can refuse; pay the wizard's page; press a plan again: the wizard shows D5's
  sentence and no page opens. No second press in Settings: the upgrade sheet is raised only for an install with no
  account and is held back while Settings is the route (`app/static/js/carried/account.js:9-11, 69-72`); if the
  rejoin lane's Settings section has landed by then, press there and record that its R8 keeps both buttons off for
  two minutes. Enable the endpoint again and resend the events: one subscription, the row `trialing`.
- **S-b, gap 1 on a trial,** on a new account with no Stripe customer: fire two checkout POSTs at the same moment
  until both pages they return are open at once (or U7's way, if G0 allowed it); pay both. Expect: one stored
  customer with both pages on it (G3; this settles U12); the earlier subscription kept, the later cancelled; the row
  on the kept one, `trialing`; one confirmation (two if the list lagged, M9; say which); one notice saying nothing
  was charged; no refund object.
- **S-c, gap 1 on a return:** the same on an account whose earlier subscription was cancelled; both charge at once.
  One page is 4-week and the other yearly; pay the 4-week page first, so the yearly one is the later (review m4;
  the note's §4 "a yearly beside a 4-week" row covers the kept 4-week one). Expect: one refund, on the yearly
  one's payment, for what it charged; a notice saying it is refunded, in the words section 5 recorded, carrying
  4.3's line "This refund is for our mistake. It is not a money-back refund."; the row `active` on the kept one.
  Record which one the guard kept, whether the tax came back, against the `refunded` line, and that the notice
  carries 4.3's line.
- **S-d, redelivery:** resend every event of S-b and S-c with the CLI. Expect no second refund, no second notice and
  no change to the row.
- **S-e, the logs:** no Stripe id, no request path and no address in any line from S-a to S-d.

**After it:** the staging endpoint enabled, every scratch subscription in the sandbox ended, the scratch profile,
vault and accounts removed, and the report lists what is left.

## 7. Merge, production, and the production proof (each waits for Quinn's word)

**M, merge.** Waits for Quinn's word: a money lane (`HANDOFF.md:217-219`). Before it: CI green on the PR head, R1's
reviewer and contract-reviewer PASS on the final diff, T4's review PASS, the staging report written. Merge before B2
merges and before the money-back lane's catalog change merges, or D cannot run on its own (section 3).

**D, the production deploy.** Waits for Quinn's word (Q6). In order:
1. Two reads, in this order (review I4).
   - Run `git diff 3efddada <M's merge commit> -- cloud/supabase/functions/_shared/`. This lane changes nothing
     there (4.0), so anything it shows is another lane's. A change to `_shared/price_catalog.ts` (B2's
     `TERMS_VERSION`, or the money-back lane's `WORDS.moneyBack` and terms version, `:94, :113`): stop here; the
     guard rides that change's own deploy, after its page, as with B2. Any other change: stop and take it to Quinn
     before D. The base is this plan's, not production's `de2c354d` (`HANDOFF.md:173-175`), because from
     `de2c354d` the diff already shows the merged #96's line in `_shared/entitlement.ts` (note `:37-39`) and #97's
     `_shared/stripe.ts` (section 2.2; #97 is on staging, not production, `HANDOFF.md:139`), so it would never be
     empty.
   - Read `git log origin/main` for B2's merge. If B2 has merged, before M or after it, stop here: the guard
     reaches production with the v0.4.2 tag's billing-function deploy after the site deploy (B2's D12 step 2,
     `docs/specs/2026-12-01-v042-privacy-bump-b2-design.md:575-579`), and PP runs after that deploy.
2. Quinn reads the production `STRIPE_SECRET_KEY`'s kind in the Dashboard (U10) and says go. Quinn's go names what
   rides with the guard: the list from `git log --first-parent --oneline de2c354d..<M's merge commit> --
   cloud/supabase/functions/_shared/ cloud/supabase/functions/billing-checkout/
   cloud/supabase/functions/stripe-webhook/ cloud/supabase/functions/billing-jobs/` (today #96, #97 and #107, each
   of which waits for Quinn's word for production, `HANDOFF.md:39-41`). S has already run them together on staging.
   Quinn has ruled that #96, #97 and #107 ride with the guard's three functions (section 12, item 5); the other 24
   functions keep waiting for Quinn's word, and D deploys none of them. *(The `git log` list is `unverified`: not
   run from this worktree; the re-review ran it on `de2c354d..3efddada`.)*
3. Deploy the three functions together from M's merge commit, never from a later `main`, with the runbook's
   commands and the production ref (`docs/reference/price-change.md:99-103, 135-136`). No migration (production
   holds 42 of 42, `HANDOFF.md:173-175`; this adds none), no secret, no Stripe Dashboard change (the endpoints
   already send the six events, `cloud/supabase/README.md:178-180`).
4. Read back that the three functions were deployed at that commit. *(The read-back command is `unverified`: not
   run from this worktree.)*

**PP, the production proof: the trial path only** (Q4). Waits for Quinn's word. No refund in live mode.
1. A scratch production account, as the v0.4.1 pre-tag proof used one (`HANDOFF.md:115-116`: "on a scratch account
   with Quinn's own card and a promotion code Quinn supplied"; it does not say how that account was made). This
   one is made through the app on a scratch profile and a scratch vault, the live run's way (`CLAUDE.md:189-191`).
2. Two trial checkouts on that account at the same moment (S-b's way), both paid with Quinn's card. A trial
   charges nothing.
3. Expect what S-b expects: one customer; the earlier kept, the later cancelled with `nothing_charged`; the row on
   the kept one, `trialing`; the notice arrives saying nothing was charged; no refund object; clean logs. Record
   what Link mails (U8).
4. Clean up, on the same word: cancel the kept trial at once and read back `canceled` (it would charge at the
   trial's end); `DELETE /account` on the scratch account; list what is left, as the v0.4.1 proof did
   (`HANDOFF.md:126-128`).
5. Anything other than expected: stop, cancel any trial still live, and take it to Quinn.

## 8. The contract list, task by task

The list is `CLAUDE.md:136-138`. **No task edits a file on it**, so no step needs `contract-engineer`; the
`contract-reviewer` read in R1 is for the money (note §10). The note says no app file changes; that holds: G2's
409 is D5's existing sentence and its 502 is a new server sentence, and the app shows either one as the server
writes it (`app/src/account.rs:210-217, 1285`; `app/static/js/wizard.js:718`; `app/static/js/carried/account.js:208`).

| Task | Edits | Contract-list files it names, unchanged |
|---|---|---|
| 0 (this dispatch) | the note's §12 and status line; this plan | none |
| T1 | four new files in `stripe-webhook/` | none |
| T2a, T2b | `stripe-webhook/handler.ts`, `index.ts`, `handler_test.ts` | none |
| T3 | `billing-checkout/handler.ts`, `index.ts`, `handler_test.ts` | `app/src/account.rs` (shows the refusal; not edited) |
| T4 | `cloud/supabase/README.md` | none |
| T4b | `HANDOFF.md`, the roadmap | none |
| G0, S, M, D, PP | nothing in the repository but reports | none |

The engine's entitlement test (`engine/tests/entitlement_gate.rs`) and `engine/src/entitle.rs` are untouched, and
nothing outside the webhook reads `entitlements.updated_at`, whose meaning G7 (d) changes: it is read only at
`stripe-webhook/index.ts:50-60` (searched in `cloud/supabase/`, `engine/src/entitle.rs` and `app/src/account.rs`).

## 9. Fidelity ledger

Every step, tied to the note's decision, a review finding the note applied, or Quinn's answer. "Plan" in the
third column means a reading of section 2, which the reviewer checks.

| Step | What it does | Ties to | Proved by |
|---|---|---|---|
| 0 | Quinn's answers under each question, and the status line; in round 1, the money-back amendment line under question 2 | Q1 to Q8; Quinn's money-back ruling of 2026-12-02 | the note's §12 |
| P1 | Plan review and re-review | `CLAUDE.md:187-188` | reports in `docs/reports/` |
| G0 | The sandbox read; its answers in section 5 | note §8 *G0*, §9 U1 to U7, U10, U11; review M3 | section 5's results |
| T1 ended | `canceled` and `incomplete_expired`, written once | G11; r1 N2 | `the_ended_statuses_are_the_ones_the_row_calls_canceled` |
| T1 counted | the account's id and not ended; nothing else touched | G5; H | `a_subscription_without_this_accounts_id_is_never_counted_or_cancelled`, `one_live_subscription_is_never_touched` |
| T1 kept | the earliest `created`, the smaller id on a tie, whatever the plan | G5; **Q1** | `the_earliest_is_kept_whatever_the_lists_order`, `a_tie_on_created_goes_to_the_smaller_id`, `three_live_cancels_the_two_later`, `deliveries_that_see_different_lists_never_cancel_the_earliest` |
| T1 clear case | two or more, the kept one `active` or `trialing`, not cancelling | G5 | `nothing_happens_unless_the_kept_one_is_active_or_trialing_and_not_cancelling` |
| T1 fresh reads | the kept one and each duplicate read by id before any refund | G5; review **I1** | `a_kept_one_that_reads_ended_on_its_own_read_cancels_nothing`, `a_duplicate_that_reads_ended_on_its_own_read_is_left_alone`, `a_transient_reread_failure_is_502_and_a_definite_one_changes_nothing` |
| T1 refund | the remainder of each payment, keyed by its id and remainder | G6 step 1; review M4; M (note §3); **Q2** (a yearly duplicate refunded too) | `a_paid_duplicate_is_refunded_once_per_payment`, `an_already_refunded_payment_is_not_refunded_again`, `a_partly_refunded_payment_gets_only_its_remainder` |
| T1 refund failures | transient stops before the mark; definite is read again, `refunded` or `held` | G6 step 1; G4 (review **I4**); **Q5** | `a_transient_refund_failure_stops_before_the_mark`, `a_definite_refund_refusal_is_read_again` |
| T1 trial | nothing charged, nothing refunded | G6; note §4 *A trial* | `a_trial_duplicate_is_cancelled_with_nothing_refunded` |
| T1 order | re-read, refund, mark, cancel | G6 | `the_steps_run_reread_then_refund_then_mark_then_cancel` |
| T1 mark | one key, three values; a definite refusal still cancels | G6 step 2; re-review N2; **Q7** | `a_definite_mark_refusal_is_reported_and_the_cancel_still_runs` (T1's own, round 1 m3); T2a's `a_definite_mark_refusal_still_cancels_and_is_left_for_a_by_hand_notice` |
| T1 cancel | at once, no key; a refusal is read again | G6 step 3; review N5; U4, U11 | `a_refused_cancel_on_a_subscription_that_has_ended_counts_as_done`, `a_definite_cancel_refusal_is_left_by_hand_without_a_5xx` |
| T1 not whole | `has_more` not `false`, or an unreadable item | G4 (the delete's rule) | `a_list_that_is_not_whole_changes_nothing` |
| T1 own requests | version on every call, key on the refund only, id shapes, nothing logged, errors carry a status, a code or "network" | G11; review M5, W6; G10 | `guard_stripe_test.ts` (section 4.1) |
| T1 readings | 2xx not a subscription is transient; a definite payment read | Plan 2.4 (a), (g), reading G4 and G6 | the three tests 4.1 adds |
| T2a reads | `accountCustomerId`, `currentSubscriptionId`, beside `accountEmail` | G4; G7 (f); r1 N6 | the `index.ts` text test |
| T2a when | every row-writing type, after the early exits, stale events too | G4; review I2 | `the_guard_runs_on_a_stale_event`, `a_deleted_account_is_still_ignored_before_any_stripe_call` |
| T2a whose | no stored customer, or another customer: nothing, one line | G4; H; Plan 2.4 (b) | `an_event_on_another_customer_changes_no_subscription` |
| T2a (e) | a live event's row before the guard | G7 (e) | `a_live_subscriptions_row_is_written_before_the_guard_list` |
| T2a (a) | a marked subscription never writes the row | G7 (a) | `the_duplicates_cancel_never_marks_the_row_canceled` |
| T2a (b) | an ended event does not write over a live one | G7 (b) | `an_ended_subscription_does_not_overwrite_a_live_one`, `the_row_prefers_a_live_subscription_the_cloud_works_for`, `an_ended_event_with_a_refused_list_writes_its_own_copy` |
| T2a (c) | the row from the kept one's fresh read | G7 (c) | `a_second_live_subscription_is_cancelled_and_the_row_names_the_first` |
| T2a (d) | the guard's own clock, never backward | G7 (d); review **I2** | `the_guards_stamp_is_the_time_of_its_read_and_never_moves_backward`, `a_late_copy_of_the_cancelled_duplicate_does_not_rewrite_the_row` |
| T2a (f) | the row moved off a subscription not counted | G7 (f); re-review N3; **Q8** | `a_row_left_on_a_cancelled_duplicate_is_moved_to_the_one_counted` |
| T2a comment | `handler.ts:45` says a guard write carries the function's clock | G7 (d); re-review N1 | R1 reads it |
| T2a failures | transient 502; definite or not whole: own work, one line, 200 | G4; review **I4** | `a_definite_list_refusal_writes_the_row_logs_one_line_and_answers_200` |
| T2a mark refusal | cancel anyway, no notice, one line, 200 | G6 step 2; re-review N2; **Q7** | `a_definite_mark_refusal_still_cancels_and_is_left_for_a_by_hand_notice` |
| T2a lines | G10's three lines; nothing of Stripe's | G10; **Q3** (a log line is enough for v0.4.2) | tests that count lines; S-e |
| T2a defaults | in `billing()` and `trialDeps` only; today's tests unchanged | note §8 (`handler_test.ts` paragraph); r1 N6 | every existing test passes unedited |
| T2b order | row, guard, confirmation, record; list, notice, record | G8; review M1 | `a_guard_failure_on_checkout_completed_answers_502_before_any_send` |
| T2b skips | no confirmation or reminder for a duplicate | G8; known limit review M9 | `no_confirmation_and_no_reminder_for_a_duplicate` |
| T2b notice | on the marked cancel, D6b's rules | G8 | `the_notice_is_sent_once_on_the_marked_cancel` |
| T2b text | Kept and Cancelled lines, the money line, the yearly line, no id | G8; review M3 (U1); **Q2** as amended by the money-back ruling (the yearly line in 4.3's words, section 2.5; round 1 I1); **Q1** (the reply line is the undo) | `the_notice_texts_whole`, `the_notice_holds_no_id`; S-c records the line live |
| T2b constant | the confirmation's cancel lines, once, shared | G8; review W2 | `the_cancel_lines_are_one_constant_for_the_confirmation_and_the_notice`; `the_four_confirmation_texts` unedited |
| T3 G2 | the list, the 409 on `LIVE_STATUSES`, the 502 | G2; r1 N2; re-review N4 | `a_live_subscription_at_stripe_is_refused_before_anything_is_written`, `an_ended_incomplete_or_paused_subscription_at_stripe_is_not_refused`, `a_failed_or_partial_subscription_list_is_502_and_writes_nothing` |
| T3 path | built in `handler.ts` | G2; Plan 2.3 (`handler_test.ts:726-727`) | that test, unedited |
| T3 G3 | `restPatch` with `is.null`, then `restSelect`; `saveCustomerId` returns the id | G3; review **I3**; r1 N4 | the `index.ts` text test; `a_customer_stored_first_by_another_request_is_the_one_used` |
| T3 orders | the ordinary order and the losing request's | G2, G3; review M2 | the two order tests; `no_list_for_a_customer_made_and_stored_by_this_request` |
| R1 | code review, `reviewer` and `contract-reviewer` | note §10 | reports |
| T4 | the README's five edits | note §7 README row; re-review N1; review M6, W4; **Q2** as amended (the money-back bullet and item 7, section 2.5; round 1 I3) | `reviewer` |
| PR | one PR, CI green | `.github/workflows/ci.yml:136` (the `cloud` job; its steps `:155, :158, :172`, section 4.0) | CI |
| S | deploy three, S-a to S-e, before any other lane's staging deploy of the three functions (B2's D19 step 1; the money-back lane's) | note §8 *The staging proof*; §7 *The order with B2*; round 1 I4 | the staging report |
| M | merge, on Quinn's word | `HANDOFF.md:217-219` | Quinn |
| D | production, three functions, from a `main` commit before B2's merge and with no other lane's `_shared/` change; Quinn's go names #96, #97 and #107, which ride with them | **Q6**; note §7; B2 note `:575-579`; round 1 I4 (D step 1's `_shared/` diff); round 2 I-A and Quinn's answer (section 12, item 5) | read-back |
| PP | the trial path only | **Q4** | the record |
| T4b | `HANDOFF.md` item (a), and what the three functions carry in production; the roadmap's §5.8 row; the v0.5.0 alert line in §5.5 | note §7; **Q6**; **Q3** (round 1 m2); round 2 I-A (section 12, item 5) | `reviewer` |

**Review r1's four Important findings, each with its test** (its "For the plan"):
- **I1**, fresh reads before any refund: `a_kept_one_that_reads_ended_on_its_own_read_cancels_nothing`.
- **I2**, the guard's own stamp: `a_late_copy_of_the_cancelled_duplicate_does_not_rewrite_the_row`.
- **I3**, `index.ts`'s store pinned as text: the `billing-checkout` `index.ts` text test (4.4).
- **I4**, one failure rule: `a_definite_list_refusal_writes_the_row_logs_one_line_and_answers_200` and
  `an_ended_event_with_a_refused_list_writes_its_own_copy`.

**Quinn's answers that need no code of their own.** Q3: the guard only logs (G10), and §6's by-hand steps follow
the lines; the support-mailbox alert is v0.5.0's billing lane, outside this plan's code, and T4b records it in the
roadmap (4.7). Q5: no branch is built for it; a
definite refund refusal already gives `held` (G6 step 1), so an API that refuses every refund gives `held` every
time.

## 10. Stop conditions

Stop the step, report what was seen, and take it back to the main session; nothing is redesigned inside a task.

1. **A test passes before its code is written,** or fails for a reason other than the one it names.
2. **An existing test's assertion would have to change,** other than the three `saveCustomerId` fakes' type
   (4.4) and the defaults the note puts in `billing()`, `trialDeps`, `fakes()` and `testerDeps()` (4.2, 4.4).
3. **A diff names a file it must not:** anything on the contract list (`CLAUDE.md:136-138`), under `_shared/`,
   `app/`, `engine/` or `migrations/`. A contract-list file would also need `contract-engineer` and Quinn.
4. **G0 answers as section 5's "Stops" column says:** U1 refused with a 5xx or 429; U2 no refundable payment
   behind a paid invoice; U3 an over-refund or a reused key with other terms accepted; U4 an invoice or a
   proration from the cancel, or no metadata on the deleted event; U5 a read by id that lags; U6 (T2b's Kept line
   only); U11 a second `DELETE` that is neither refused nor ended.
5. **The code disagrees with a cite in this plan** in a way that changes what a step relies on (not merely a
   moved line): stop that step; do not work round it.
6. **A reading of section 2.4 is refused by the reviewer:** that reading goes to Quinn as a decision; the task
   that depends on it waits.
7. **Another lane that deploys these three functions or edits `_shared/price_catalog.ts`** (B2; the money-back
   lane). If B2 has merged, or D step 1's `_shared/` diff shows anything, when D would run: D does not run; the
   guard rides B2's D12 step 2 or the catalog change's own deploy, and any other `_shared/` change goes to Quinn
   (section 7). If such a lane deploys the three functions to staging before S finishes: S stops (section 3).
8. **The staging proof shows** a second refund, a second notice, a row naming a cancelled duplicate after a guard
   run, a refund on a trial, or a Stripe id, path or address in a log: no merge.
9. **Production differs from what PP expects:** stop, cancel any trial still live, and take it to Quinn.
10. **Anything would refund real money in live mode:** not in this plan (Q4). Stop.
11. **Two failed attempts at a task:** one level up, effort before model, never straight to `max`
    (`CLAUDE.md:149-150`); `max` and Fable are Quinn's call.

## 11. What must not break

- **Every state in the note's §4 table:** one subscription, a trial, a tester grant (refused before any Stripe
  call, `billing-checkout/handler.ts:309`; the view's grant branch unchanged, `20261020000500_testers.sql:76-87`),
  cancelled then subscribed again, a yearly beside a 4-week (the earliest kept, Q1), the money-back (a guard
  refund is never a money-back refund, Q2 as read after the ruling of 2026-12-02; the kept subscription keeps
  exactly the money-back the terms give it: 30 days from the first yearly charge an account ever makes, and none
  on a renewal), account deletion before, during and after a guard run, a kept one that is
  `past_due`, `unpaid`, `incomplete` or set to cancel (nothing happens), a price change (the mark's key differs
  from the move's `knowlu_price_notice`, `billing-jobs/handler.ts:72`), and an old build (no app change).
- **The v0.4.1 note's §5 rules for these functions** (`docs/specs/2026-11-19-v041-pricing-design.md:990-1010`): the
  webhook's order (signature, duplicates, the stale check, a deleted account ignored, `stripe-webhook/handler.ts:276-304`);
  the webhook as the only writer of `entitlements` (`:1-4`); no unset price value answering 500; the API pin
  (`_shared/stripe.ts:82`); every checkout refusal before the customer, the consent row and the session, with G3's
  losing request the one exception; no amount outside the catalog.
- **The two mails today:** the confirmation's bytes (`the_four_confirmation_texts`) and the reminder's
  (`the_trial_reminder_text_is_unchanged`, `stripe-webhook/handler_test.ts:982`); D6b's rule that nothing answers 5xx
  after a send (`handler.ts:361-366`); `accountEmail`'s pinned read (`handler_test.ts:973-976`).
- **`billing-jobs`:** it still imports `chargeDate` (`billing-jobs/handler.ts:31`), so the three functions deploy
  together (`cloud/supabase/README.md:188-190`).
- **T1b and the trial rule** in checkout (`billing-checkout/handler.ts:126-158, 314, 318`), and the README's 409
  bullet (`:162-165`), which stays true because checkout keeps one live list.
- **Tests never leave the machine** (`CLAUDE.md:168`), and no test reads a `STRIPE_*` value.
- **The two overriding rules** (`CLAUDE.md`'s box): no account, address or id is written in code or tests (test
  data uses `example.invalid`); nothing in `engine/` changes, so no frozen reference is touched.
- **`VISION.md`.** The guard acts without asking, against commitment 5's "Knowlu noticed ... proposes and waits"
  (`VISION.md:40-46`), because Quinn ruled that the guard cancels and refunds (`HANDOFF.md:142-145`) and a duplicate
  charges every period it stays live (G6's reasons); the notice's reply line is the undo. The guard sends the
  student only a notice about their own money, never anything to anyone else (`VISION.md:173`), and logs no
  student data beyond the account id (G10).

## 12. For Quinn

Nothing here waits on Quinn before a task starts. "In full" is G6's whole remainder, and the notice's words follow
G0 under G8 (2.4 d and e); Q3's alert line goes into the roadmap through T4b (4.7). One condition comes to Quinn
only if it arises (item 1). Round 1's review raised three items from the money-back ruling (items 2 to 4); since
round 2, items 2 and 3 are asked once, in the amendment draft, not here. The re-review raised two more (items 5
and 6), and Quinn answered both on 2026-12-02. Each item has a recommendation.

1. **If G0 shows that refunding a payment's whole remainder does not return everything the student paid** (Link
   keeps the tax it collected, say), that conflicts with your answer to Q2, "in full". It comes to you then, with
   G0's record, before T2b. *Recommendation:* decide it then; a top-up by hand would be new design.
2. *Not asked here (round 2, m-B): asked once, in the amendment draft's P12a (e) (`draft:81-85`), which gives the
   same recommendation. Kept as history:*
   **Does a yearly charge the guard refunds as a duplicate count as "the first yearly charge an account ever
   makes"?** The kept one is 4-week and the yearly duplicate is refunded; months later the student moves to yearly.
   Read literally, that charge is not the account's first, so it has no guarantee. *Recommendation:* no: the
   amendment's sentence does not count a yearly charge refunded as Knowlu's error. Word it in the money-back
   amendment, not in this plan.
3. *Not asked here (round 2, m-B, and the re-review's third question): asked once, in the amendment draft's
   question 5 (P12b, `draft:424-440`) and its question 2 (riding B2, `draft:413-415`). Kept as history:*
   **The terms line your answer to Q2 allowed ("if wanted").** *Recommendation:* if you want it, carry it in the
   money-back amendment's Refunds paragraph, which that change rewrites anyway, provided it ships after B2, as
   answer 2 routes it.
   Your answers in the draft, to its question 5 and then its question 2:
   Quinn, 2026-12-02: "Yes, add the sentence (Recommended)"
   Quinn, 2026-12-02: "Yes, with B2 in v0.4.2 (Recommended)"
   *What the plan does now:* the duplicate's terms line is the draft's P12b sentence (`draft:429-431`, as you word
   it), and it rides B2's terms version in v0.4.2, not a terms change after B2. No task in this plan carries it,
   and the guard's code and notice do not wait on it. The note's §12 marks answer 2's terms-line part withdrawn.
4. **If the money-back amendment's catalog change merges before the guard's production deploy,** the guard goes to
   production with that change's own deploy, after its page, as it would with B2 (section 3; D step 1).
   *Recommendation:* yes, for the reason of answer 6. D step 1's `_shared/` diff carries it out.
5. **Do #96, #97 and #107 go to production with the guard's three functions (re-review I-A)?** Production runs
   these functions from `de2c354d` (`HANDOFF.md:173-175`), and any deploy from today's `main` carries all three
   PRs. *Recommendation:* yes, named in your go for D. Staging has run them since 2026-12-01, and S tests them
   together with the guard. T4b records in HANDOFF that the three functions carry them. The other 24 functions keep
   waiting for your word.
   Quinn, 2026-12-02: "Yes, carry them (Recommended)"
   *What the plan does:* D step 2 (section 7) names them in the go; T4b (4.7) records them in `HANDOFF.md`.
6. **Which notice line ships for a refunded yearly duplicate (re-review I-B)?** This plan's "This refund is for our
   mistake. It is not a money-back refund.", or the amendment draft's (r0 kept the note's line; r1 proposes "This
   refund is not the money-back guarantee.", `draft:135-139, 306-308`). *Recommendation:* this plan's line, as
   your ruling's relay asked. It is true whatever wording you sign, and it names no yearly allowance. *The
   trade-off:* it does not tell a student whose kept plan is 4-week that a later first yearly charge keeps its
   guarantee; the draft's P12a (e) states that in the terms instead.
   Quinn, 2026-12-02: "This refund is for our mistake. It is not a money-back refund."
   *What the plan does:* T2b builds 4.3's line, unchanged; the draft's author is aligning the draft to it
   (section 2.5).

## 13. What round 1 changed

Review `docs/reports/2026-12-02-guard-plan-review.md`, its code fact-check, and Quinn's money-back ruling of
2026-12-02. One line each.

- **The ruling:** an Authority bullet and section 2.5; the note's §12 gains one dated line under question 2 and
  nothing else in the note changes.
- **I1:** 4.3's yearly line is now "This refund is for our mistake. It is not a money-back refund.", with its
  condition kept and a sentence saying it replaces `note:372`; section 2.5 records the note as out of date.
- **I2:** the Authority Q2 clause reworded as the review gives it; the ruling's bullet names the amendment
  draft's path; the note's §12 line added.
- **I3:** 4.6's money-back bullet and §6 item 7 take the review's words (item 7 keeps the note's wording if T4
  merges first); "as question 2 rules" is spelled out; the money-back lane joins the rebase note (sections 3, 4.6).
- **I4:** S's timing, the §3 order, M, D step 1 and stop 7 now cover any lane that deploys the three functions or
  edits `_shared/price_catalog.ts`, naming the money-back lane. **Not as worded:** the review's diff from
  `de2c354d` would never be empty (#96 and #97 changed `_shared/entitlement.ts` and `_shared/stripe.ts` after it,
  note `:37-39`, `HANDOFF.md:139`), so D step 1 diffs from this plan's base `3efddada`: a catalog change rides its
  own deploy; any other `_shared/` change goes to Quinn.
- **m1:** section 11's money-back item reworded as the review gives it.
- **m2:** 2.4 (d) and (e) are stated as the plan's application of Q2 and G8; section 12 keeps only the "whole
  remainder" condition, plus the review's three For-Quinn items; T4b writes Q3's alert line into the roadmap's
  §5.5 v0.5.0 row (`roadmap:1096`).
- **m3:** T1 gains `a_definite_mark_refusal_is_reported_and_the_cancel_still_runs`; the "T1 mark" ledger row cites it.
- **m4:** S-c's later subscription is yearly, and S-c records 4.3's line in the notice.
- **Fact-check, B2's README sections:** sections 3 and 4.6 now cite `:40-44`, `:104-105` and the cron line beside
  `:116-118` (B2 note `:1098`, N4 `:1247-1249`), not `:32-47`.
- **Fact-check, `stripe_delete.ts` "not whole":** 2.1 reads `:241-259`.
- **Fact-check, the `billing()` literals:** 2.1 quotes the note's `:206-679` and lists the eleven spreads.
- **Fact-check, PP step 1:** `HANDOFF.md:115-116` is quoted for what it says; making the account through the app
  rests on `CLAUDE.md:189-191`.
- **Fact-check, `fetchSubscription`:** 4.1's Files and Fresh reads, and 2.4 (a), name the `Deps` field
  (`handler.ts:64`), its wiring (`index.ts:77`) and `subscriptionReader`.
- **Fact-check, ledger PR row:** cites `ci.yml:136` and its steps, not `CLAUDE.md:157-163`.
- **Fact-check, U9:** removed from G0's two tables; section 5 gives it to the main session and the staging proof,
  as note §9 does, and no task waits on it; section 6's report records run times.
- **Missing, the amendment draft:** still absent when round 1 was applied; nothing quotes it.
- **Missing, `HANDOFF.md` at `d550ea45`:** read in the `v042-incident-plan` worktree (the three passages are at the
  note's lines); its bytes being `d550ea45`'s is marked `unverified` in 2.1.
- **Missing, Stripe's behaviour U1 to U12:** unchanged; still settled by G0 and the staging proof.
- **Missing, `FOLDERS`:** 4.0 now names all four folders (`price_single_source_test.ts:11`).

## 14. What round 2 changed

Re-review `docs/reports/2026-12-02-guard-plan-rereview.md` and Quinn's answers of 2026-12-02. One line each.

- **I-A:** D step 2 names #96, #97 and #107 in Quinn's go, by the re-review's `git log` list; T4b records in
  `HANDOFF.md` that the three functions carry them in production and that the other 24 keep waiting for Quinn's
  word; the D and T4b ledger rows cite it; section 12, item 5 records Quinn's answer.
- **I-B:** 4.3's line is kept; section 2.5 says the draft's r1 line differs and its author is aligning the draft to
  this plan's line; the Authority bullet says the draft exists and was read at r1, unsigned; section 12, item 6
  records Quinn's answer.
- **m-A:** the phrase "the kept subscription's first yearly charge keeps its 30-day guarantee" is replaced, in the
  Authority bullet, section 2.5 and section 11, by the re-review's words: "the kept subscription keeps exactly the
  money-back the terms give it: 30 days from the first yearly charge an account ever makes, and none on a renewal".
  The note's §12 line is not given the same words (section 12 of the note gets one line only, for m-B).
- **m-B and the re-review's third question:** section 12's items 2 and 3 are no longer asked here and point to the
  draft; item 3 records Quinn's two answers and keeps its old recommendation ("after B2") as history; the note's
  §12 gains one dated line under answer 2 withdrawing its terms-line part.
- **The draft's question 4** (Quinn, 2026-12-02: "New rule for everyone at once"): no step of this plan assumed
  older terms are honoured by hand, so no sentence changed. Item 7's README words in 4.6 already state one rule for every
  account.
- **The status line** says round 2 is applied and G0 is next.
