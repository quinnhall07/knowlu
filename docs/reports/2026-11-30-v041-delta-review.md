PASS WITH FIXES

# v0.4.1 pricing lane: final delta review, e92b3d94..19ecbc6e

Reviewer, 2026-11-30. Branch `feat/v0.4.1-pricing`, head `19ecbc6e`, draft PR #91. Range `e92b3d94..HEAD`: 24 commits, 43
files. Read-only: git diff, log and show (including `git show origin/main:` for the roadmap, which is not in this tree),
grep, and the three deno gates. No cargo, no network, no CLI.

`git diff --stat` holds no contract-list file. `Cargo.lock` is not on the list. `engine/tests/fixtures/**` and the
three `surface-today-*.json` references are untouched.

Counts: **0 Critical, 2 Important, 7 Minor.**

## Gates (run from the worktree root, in the foreground, as CI runs them)

- `deno check ...`: exit 0. 211 files checked.
- `deno lint ...`: exit 0. 211 files checked.
- `deno test ...`: **1680 passed (588 steps), 0 failed**, exit 0. This equals the last recorded count.
- Line endings: all 43 files are `i/lf w/lf`. `git diff --check` flags only trailing whitespace at
  `docs/reports/2026-11-27-v041-t06b-rereview-1.md:33`. That is harmless, and the eol check does not test it.

## Important

### I1. The production deploy no longer names `account`, and since T1d it must be deployed

**Where:** `docs/plans/2026-11-19-v041-pricing-plan.md:1012-1014`, `HANDOFF.md:66-70` (item 4), and `HANDOFF.md:43`.

**What is wrong:**
- Plan §8 C step 10 deploys "the three functions (and `account`, if T5b ran)". The plan's T5b is the conditional terms
  re-acceptance (`plan :710`, `:237`, `account.rs`).
- T1d (`5f58a6b7`, in this range) changed `account/handler.ts`, `account/index.ts` and the new
  `account/stripe_delete.ts`. So production's `account` must be deployed regardless of T5b.
- HANDOFF's "What remains" item (4) says only "the functions on production".
- Nothing in the range adds a dated note to step 10. No doc names `account` among the functions to deploy.
- `HANDOFF.md:43` makes this worse. It says "T0 to T5b" were merged into the lane. The lane's commit labelled `t05b`
  (`3f7e028e`) is the subscribed page and the site pins, not the plan's T5b. Nothing in the tree shows that the plan's
  T5b ran.
- So a reader of step 10 can conclude two wrong things: that T5b ran, so `account` is deployed and step 12 is skipped;
  or that T5b did not run, so `account` is not deployed.

**Failure scenario:**
- The next session follows step 10 and deploys `billing-checkout`, `stripe-webhook` and `billing-jobs`. Production's
  `account` stays at its 2026-10-20 code.
- On production, a former subscriber presses Delete my data. Stripe refuses the cancel of an ended subscription, and the
  delete stops with a 502. This is the S1 report's finding 2, which HANDOFF calls fixed.
- A subscriber with a duplicate subscription (D5's known limit, which stays open until v0.4.2) deletes the account. Only
  the stored id is set to cancel, so the second subscription goes on billing a deleted account.
- Both break the terms' "delete everything at any time", and the second also charges money.
- Or: the session reads "T5b merged" and skips step 12, Quinn's written acceptance and the legal spec §4 rows on Quinn's
  accounts.

**Smallest fix:**
- Add a dated line under plan step 10: "*Added 2026-11-30 (T1d):* deploy `account` too, from the merge SHA, whether or
  not T5b ran."
- In HANDOFF item (4), name the four functions.
- At `HANDOFF.md:43`, say "T5 (with the lane's `t05b`, the subscribed page)". State whether the plan's T5b
  (re-acceptance) ran or was not needed, as T0 found.

### I2. HANDOFF now relies on refunds made by hand, and no procedure keeps the terms' refund conditions

**Where:** `HANDOFF.md:79` ("a duplicate is refunded by hand") and `HANDOFF.md:87-92` ("refunded on request under the
terms' refund case (c)"). Both lines are new in this range. `docs/reference/` and `cloud/supabase/README.md` hold no
refund procedure: a grep for "refund" finds only the judgment-allowance refunds.

**What is wrong:**
- The published terms attach conditions to every refund:
  - "Your access ends the day of the refund" (`site/terms.html:97`, and (d) at `:98`);
  - case (b) promises a refund when "you were charged twice for the same period".
- A refund made in the Stripe Dashboard does not end a subscription. No code turns a refund into an entitlement change:
  C12 is not built, by design.
- HANDOFF says only "refunded by hand". It does not say that the duplicate subscription must also be cancelled at once.

**Failure scenario:**
- Before v0.4.2, a student ends up with two subscriptions. Both trials end and both charge.
- The founder refunds the second charge, as HANDOFF says, and does not cancel that subscription. Four weeks later it
  charges again.
- The same holds for a money-back refund on the yearly plan, which leaves next year's renewal in place.

**Smallest fix:** add one runbook paragraph (for example a "Refunds by hand" section in `docs/reference/price-change.md`
or the cloud README), and point both HANDOFF lines at it. The paragraph:
- refund the charge;
- cancel that subscription immediately (not at period end);
- read back `canceled` from Stripe and from `entitlements`;
- for a duplicate, cancel the subscription that is not the stored `stripe_subscription_id`.

## Minor

### M1. Terms promises with no code and no HANDOFF line, and D11 still says they are left out

**Where:** `docs/specs/2026-11-19-v041-pricing-design.md:502-507`; `site/terms.html:101`, `:124`, `:125`.

**What is wrong:**
- D11 says these paragraphs are left out of the terms because the release builds none of their code:
  - the yearly renewal notice (C10);
  - "a disputed charge is not a paid period" (C12);
  - the "We" and shutdown paragraphs (C13).
- The published terms carry all of them, on purpose. `3f7e028e`'s message records the ruling: "The published terms
  carry the launch promises on purpose."
- This range edits that same D11 sentence (`f16179b4`, for C8) and leaves the rest of the list false.
- HANDOFF records only C10's yearly notice (`:81`) and the "at least 3 days" gap (`:87`). Two promises rest on nothing:
  - Knowlu's own closure of an account: email first, a refund counted by the day, and the server data kept 30 days for
    export. The only delete path, `DELETE /account`, purges at once.
  - "while it is open the charge does not count as paid": during a dispute the entitlement stays as Stripe reports it.

**Failure scenario:** someone closes an abusive or unpaid account with `DELETE /account`. That breaks the 30-day export
promise at `:124`.

**Fix:**
- Add a dated line under D11: C10, C12 and C13 are in the published terms by ruling.
- Add one HANDOFF bullet naming C12 and C13 as promises kept by hand, with "never close an account with
  `DELETE /account`".

### M2. Design note §8's "Still open" line is stale, and HANDOFF does not name the two questions that block step 10b

**Where:** `docs/specs/2026-11-19-v041-pricing-design.md:1227`, against `:1272` and `HANDOFF.md:66-70`.

**What is wrong:**
- The line reads "Still open: 10, 11, 12 and 13". Item 13 is now "Answered 2026-11-27" (`a5943e9b`). Item 10 is
  effectively settled by D8's ruling and the published Link texts.
- Items 11 (the live reminder round trip, Quinn's card) and 12 (accept 10b's leftover production records) still block
  step 10b. HANDOFF's "What remains" item (4) says only "the pre-tag live proof".

**Failure scenario:** the next session reaches 10b without asking 11 and 12. 10b's own "If Q11 is agreed" branch then
has no recorded answer to follow.

**Fix:**
- Update line 1227 as a dated addition.
- Name items 11 and 12 in HANDOFF item (4) as Quinn's, before 10b.

### M3. D5's reason is stale after T1d

**Where:** `docs/specs/2026-11-19-v041-pricing-design.md:219-221`.

**What is wrong:** the reason says "Account deletion sets only the one stored id to cancel at period end ... so the
second would bill a deleted account". Since T1d, the delete lists every subscription of the customer and cancels each one
that can charge. The cloud README states the new behaviour (`cloud/supabase/README.md:170-174`). The dated "Known limits"
added under D5 in this range does not mark the old reason.

**Failure scenario:** the v0.4.2 webhook-guard design note quotes D5's reason as the current risk.

**Fix:** a dated marker after `:221`: "since T1d the delete cancels every live subscription of the customer".

### M4. Two "open" statements that T1f and D8's ruling have closed

**Where:** `docs/reference/price-change.md:211-214` and `docs/reports/2026-11-27-v041-s1-managed-payments.md:21`, `:74-75`.

**What is wrong:**
- The runbook's rehearsal bullet still says that ending a trial by hand mails the old date, and "the report lists it as
  open". T1f fixed it, and the report's second addendum proves the fix.
- The report body still says T1c "waits for the founder's yes" and "D8 needs the founder's ruling". Neither addendum
  records D8's ruling of 2026-11-27.

**Failure scenario:** a price-change operator avoids an end-to-end trial test that is now safe. A reader of the report
thinks D8 is still undecided.

**Fix:**
- Add a dated clause to the runbook bullet: "fixed by T1f; the report's second addendum".
- Add one dated line to the report recording D8's ruling.

### M5. HANDOFF wording

**`HANDOFF.md:104`:**
- **What is wrong:** it says "the three items under 'First in v0.4.2' below". That bullet is above, at `:76`.
- **Fix:** "above".

**`HANDOFF.md:7-10`:**
- **What is wrong:** the header's refresh list is dated 2026-11-27. It omits this range's 2026-11-30 edits:
  - the "Ruled, not yet signed" bullet (`:106`);
  - the v0.4.1 sub-bullets dated 2026-11-30;
  - `21bde33f`'s edits to the cut-day block, the `quinn-ops` line, §5's standing rule and the 2026-10-16 signature
    paragraph.

  T6b re-review 1 flagged this pattern once already (its Minor A).
- **Fix:** "and 2026-11-30 (...)".

**`HANDOFF.md:106-107`:**
- **What is wrong:** it says "three places where the site and the signed text differ". The Sales ruling (ruling 16) is
  not a place where the site differs. The site says "Pricing will be announced before launch" (`site/index.html:425`).
  It is the roadmap that differs from Amendment 2026-10-16b.
- **Fix:** "where the site or the roadmap and the signed text differ".

### M6. Marker hygiene: three hunks reword dated text

Every other marker hunk in the range inserts text only. These three hunks reword dated text:
- **`66404620`, pricing note `:223`:**
  - "*Known limit:*" became "*Known limits:*".
  - The added sentence "Two requests in the same instant ... which is not built" carries no date of its own. The
    "(added 2026-11-27)" at the end of the paragraph reads as belonging to the later sentence only.
- **`dc31bf00`, plan `:1022`:** the original step 10b reading "the tax line and D8's sentence;" was replaced in place.
- **`dc31bf00`, plan `:1174`:** the words "the emails and `custom_text`" were reworded. Both plan hunks keep the history
  in a dated parenthesis.

Neither document is signed, so these are cosmetic. The `t01c` rewrites of the note's cadence bullet and its D8 test list
were reviewed with T1c.

**Fix:** restore "Known limit:" with a dated addition beside it, or leave it as is. A future pass should append rather
than replace.

### M7. Public-README and local-path residue

**Where:** `cloud/supabase/README.md:19` and `HANDOFF.md:135`.

**What is wrong:**
- `cloud/supabase/README.md:19` says "by the main session". This is the repository's agent vocabulary in a public README.
  It is T6c's Minor 6, left unfixed, and T6c had no re-review.
- `HANDOFF.md:135` still carries a local path: `C:\actions-runner\start-knowlu-runner.cmd`. The range did not add it. But
  `21bde33f`'s subject says HANDOFF "names no local path".

**Fix:** "by a maintainer" in the README. Remove the runner path, or let the commit message claim less.

## What I checked and found correct

**Seams between the functions** (`stripe-webhook`'s `handler.ts`, `subscription_read.ts` and `index.ts`;
`billing-checkout`; `billing-portal`; `billing-jobs`; `account`; `_shared/price_catalog.ts`):
- The webhook's three reading events agree with one another, with D6, with D6b and with the cloud README:
  - `checkout.session.completed` and `invoice.payment_failed` read through `subscriptionReader`: a 404 is ignored with
    one log line naming the type only; any other failure answers 502 and records nothing.
  - `trial_will_end` reads afresh by the copy's id: a 404 is recorded; there is a 3600-second lead; the read's status,
    cancel flag, trial end, price and discount are used; the promotion line is `PROMOTION_LINE`, shared by both mails.
  - The confirmation is sent past the stale guard and is never sent on another event.
- The emails keep the terms' promises:
  - Both mails state plan, price, cadence and how to cancel, so they meet `site/terms.html:90-91`.
  - `billing-jobs`' annual reminder (`:93`) and move notice (`:81`) both state how to cancel. "Every email we send about
    billing says how to cancel" holds.
- The move notice window:
  - `inMoveWindow` gives N to N+6 days, so N in 7..24 stays inside the terms' "7 and 30 days".
  - The runbook's yearly floor of 16 is consistent with the 15-to-45-day promise. It is the founder's rule, with one
    day's margin.
- `billing-checkout`:
  - The open-page expiry runs before the consent row and answers 502 on any failure (`handler.ts:126-157`, `:342-344`),
    as D5 and the cloud README say.
  - No `custom_text` key is sent.
  - `billing-portal` is unchanged in the range.
- `account` and `stripe_delete.ts` match the cloud README's delete paragraph:
  - the stored subscription is read and the customer's subscriptions are listed;
  - every chargeable one is set to cancel at period end;
  - only a 404 `resource_missing` on the read, or a 400/404 on the list's customer, is nothing to cancel;
  - anything else is a 502.
- `price-change.md`'s other claims are true:
  - the sign-up refuses a version later than tomorrow (`account/handler.ts:277-285`);
  - `the_terms_state_the_signed_prices` exists (`engine/tests/site.rs:861`);
  - the handlers' tests build their own catalogs, and none imports `CATALOG`.
- The design note's D16 step 4 reuse rule is true: the webhook writes `plan: null` for an id the catalog does not resolve
  (`handler.ts:237`).

**Truth of the docs:**
- **File and line citations:**
  - `site/terms.html:90` is the confirmation line;
  - `site/privacy.html` line 110 holds the Google Form sentence, at version 2026-11-21;
  - `app/src/account.rs:24-25` holds `TOS_VERSION` and `PRIVACY_VERSION`, both 2026-11-21;
  - `tauri.conf.json` and `Cargo.toml` are at 0.4.1.
- **Commit dates:** T1e was merged on 2026-11-28 and T1f on 2026-11-29.
- **The report's findings** are numbered 1-10, as HANDOFF says. Its two addenda support HANDOFF's statements: four
  checkouts with one confirmation each, the trial ended by hand with no mail, the promotion line, and nothing within
  30 minutes.
- **"What remains" follows plan §8 C/D's order.** T6b re-review 1's Important I is fixed. Its Minors A (in part; see
  M5), B, C and D are fixed. T6c's Importants 1 and 2 and its Minors 3, 4 and 5 are fixed in the tree.
- **The roadmap facts**, read from `origin/main`:
  - draft r3;
  - twenty-four releases, v0.4.1 to v0.4.23, then v0.5.0;
  - rulings 16, 19, 23, 41 and 42;
  - draft A before v0.4.3's Mac riders and draft B for v0.4.22;
  - sections 5.6 and 7.4 exist;
  - PR #86 is merged on `origin/main` and is not an ancestor of HEAD, so the dangling pointer is expected, as ruled.
- **PR #87** (the note and plan on `main`) is an ancestor of HEAD.
- **The L6 row's "CLAUDE.md now says three"** is true (`CLAUDE.md:164`).
- **VISION's One edition line** matches Amendments 2026-11-10 and 2026-11-17: $6.49 × 13, money back on every yearly
  charge, the card taken first, no summer pause, no Pell price. Its "regular prices" marker matches the Amendment
  2026-11-17 decision at `docs/specs/2026-09-09-knowlu-cloud-design.md:1287`.
- **CLAUDE.md's Direction line and the `docs/reference/app.md` note** agree with it.

**Markers:**
- Head commit `19ecbc6e` inserts text only, at:
  - the cloud design's four places (`:1248`, `:1402`, `:1470`, `:1507`);
  - the legal note (`:7-10`);
  - the v0.4.0 note (`:27-29`, where the original `;` follows the marker unchanged);
  - the pricing note's D14 marker (`:633`), which matches §8 item 15.
- The marker at `:1507` is true: `site/subscribed.html:13` says 14 days.
- One gap: the cloud design's next bullet ("Quinn's words", `:1509`) is now done but carries no marker. This is not a
  rewording.

**Public repository hygiene:**
- Every added line was grepped for Stripe object ids, keys, mail addresses, local paths, user names, project refs,
  profile ids, checkout URLs and promotion codes.
- Everything found is invented test data (`sub_1InventedForTests`, `a@example.invalid`, `sk_test_invented`), the
  public `knowlu.com` mailboxes, or the production ref inside a line that already held it before the range.
- The proof report holds counts, statuses and wording only. It names no promotion code and quotes no receipt.
- `21bde33f` removes a local vault path, a profile id and a grant's name.

**CLAUDE.md's rules:**
- Rule 1: nothing in the range names a person's vault, machine, account or credential in code.
- Rule 2: no fixture or reference is touched.
- The founder rulings of 2026-11-27 to 2026-11-30 are stated consistently in HANDOFF, the note and the runbook, apart
  from M5's "site" wording.

## What I could not check

- PR #91's body. It is not written yet (HANDOFF item 1). The Workflow rule requires it to say what was run and seen.
  Note for it: the DOM run (S1) predates T1d's final form, T1e and T1f. Those three were proven through the API and the
  Stripe CLI, not the app's DOM. The app code is unchanged in the range, so the DOM run still stands for the app side,
  but the body should say so.
- "CI was green (15 of 15 checks) at the head of 2026-11-27" (`HANDOFF.md:42`).
- The production state: 42 of 42 migrations, 2 accounts, functions last deployed 2026-10-20.
- The lane's ledger, which is not in the tree.
- The live endpoint's enabled events.
- What knowlu.com serves (the live subscribed page's "seven-day trial").
- `README.md`'s "v0.4.0 shipped with the switch off". It needs the Release or the repository variable.
