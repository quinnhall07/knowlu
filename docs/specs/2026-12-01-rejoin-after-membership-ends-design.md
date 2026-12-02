# The way back after a membership ends: design note

**Status, 2026-12-02:** Quinn answered §8's four questions; each answer is the line under its question, and Quinn's money-back ruling of that day replaces question 3. The plan is `docs/plans/2026-12-02-rejoin-after-membership-ends-plan.md`, which says which lines here assumed the old answer 3 and what it does instead.

**Status, 2026-12-01:** round 1 `docs/reports/2026-12-01-rejoin-review.md`; re-review
`docs/reports/2026-12-01-rejoin-re-review.md`, verdict PASS; open items applied as worded after the re-review; not
reviewed again.

Planner (Opus 5.5, xhigh), 2026-12-01. **Size: Contract** (money: a new door to checkout; credentials: it reads and
refreshes the vault's session). No contract-list file is edited, so it does not queue behind B2 or C1 for that
reason. Question 1 asks whether calling `account.rs`'s browser opener, unchanged, queues it anyway (R10).
§9 says what was done with each finding. Because this is Contract work, a plan with a fidelity ledger in
`docs/plans/` follows once this note settles, and §6's ledger is that plan's.

**Authority.**
- The S1 report's finding 4: "An ended membership has no way back inside the app. A signed-in profile whose
  subscription ended sees 'Ended' and Manage subscription only; the plan buttons exist only in setup and on the
  sheet for installs without an account" (`docs/reports/2026-11-27-v041-s1-managed-payments.md:88-89`).
- Quinn, 2026-11-30: a way to choose a plan again inside the app after a membership ends is first in v0.4.2,
  item (b) (`HANDOFF.md:107-111`). The roadmap's v0.4.2 is its §5.8 (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:1182-1215`).
  This item was ruled after the roadmap and is not in its §6 ledger.
- The offer, the trial and the refusals: the v0.4.1 note's D3, D5 and D9 (`docs/specs/2026-11-19-v041-pricing-design.md:143-228, 416-473`),
  under the cloud design's P9, P12 and Amendment 2026-11-17's (8) and (9) (`docs/specs/2026-09-09-knowlu-cloud-design.md:1083-1098, 1448-1459`).
- The second-subscription guard note (r2, for its re-review, `docs/specs/2026-12-01-second-subscription-guard-design.md`,
  in its own worktree and not yet merged). R11 relies on its G2 and G7 and agrees with its §6 item 4 and §10.
- Ruling of 2026-12-01: only the main session runs on Fable, and nothing delegated does. The agents named here run
  at: planner, Opus 5.5 at xhigh; `test-writer`, `console-ui` and `reviewer`, Opus 5.5 at high; `implementer`,
  Opus 5.5 at medium; `contract-reviewer`, Opus 5.5 at xhigh; `docs-keeper`, Sonnet 5.5 at high.

**Limits.** No shell, no Stripe page, no staging read. Every code fact is cited `path:line` as read in this
worktree (`origin/main`, `d550ea45`). §7 lists, numbered, what I could not confirm and the check that settles each.

## 1. What the student gets

A student whose membership ended opens Settings, then Membership. Under today's "Ended, Every 4 weeks" and
"Through <date>" (`app/static/js/pages/settings.js:31, 176-188`) they now see:

> Pick a plan. The payment page opens in your browser. Cancel any time in Settings.
> [ ] I accept the terms
> Read the terms.
> **[Yearly]** $6.49 every 4 weeks, billed $84.37 once a year. Renews yearly. 30-day money-back guarantee on each yearly charge.
> **[Every 4 weeks]** $12.99 every 4 weeks.
> Plus tax where it applies.

The figures are the server's lines today (`cloud/supabase/functions/_shared/price_catalog.ts:103-114, 253-275`),
shown here for illustration. None of them is in the app. The two buttons wake once the box is ticked (R2a). A press
opens Stripe's page. For a returning account that page reads "Subscribe to Knowlu", the price due today with a tax
line, and "Subscribe", with no trial (report `:46`). When the payment lands, the row reads "Active, Yearly", Knowlu
mails "Your Knowlu subscription has started" (report `:115`), and one slot runs so the day catches up (R9).

Nothing changes in the wizard, the upgrade sheet, the cloud, the engine or `app/src/account.rs`.

## 2. Decisions, each with its reason

**R1. The way back lives in Settings, under Membership, and nowhere else.**
- It is a new Settings section, `rejoin`. Its host is a `<ul class="st-rows st-slot" data-slot="rejoin">` placed
  directly after Membership's own `<ul>`, inside `data-section="membership"`. That is how the `updates` and `report`
  hosts follow their sections' lists (`settings.js:126, 137`).
- No sheet at launch, and no line on Home.
- *Reasons.*
  - There is no overlay for an unentitled signed-in profile to extend. The upgrade sheet is raised only for an
    install with no account (`app/static/js/carried/account.js:69-72`). It signs in and attaches, which an
    attached profile must not redo.
  - Settings, then Membership, is where the terms (`site/terms.html:84`) and every billing mail
    (`cloud/supabase/functions/stripe-webhook/handler.ts:207-208`) already send a student.
  - VISION's standing rules put ambient first and keep nudges for real risks (`VISION.md:181-182`). A student who
    left on purpose is not a risk to chase. Settings' Status section already turns amber once the cloud steps
    stop (`app/static/js/carried/status.js:26`).

**R2. It shows the server's offer as text, and nothing the app holds.**
- Two buttons, Yearly first (red, `btn`) and Every 4 weeks second (outlined, `obtn`). Each has the offer's lines
  beside it, then comes the offer's `note`. The sheet's markup is the model (`account.js:89-94`). Lines are set
  as text, never as markup.
- Above them goes the wizard's lede, word for word: "Pick a plan. The payment page opens in your browser. Cancel
  any time in Settings." (`app/static/js/wizard.js:33`). R2a's tick follows the lede.
- Until an offer arrives, both buttons are disabled and carry no figure. The reasons and Try again are the
  sheet's: "Prices could not be loaded. Check your connection, then try again.", "Prices could not be loaded.
  Update Knowlu, then try again." or the server's own sentence (`account.js:25-26, 153-168`). Nothing is kept,
  and each visit asks again.
- "every 4 weeks" is always on screen. It is the second button's label, and both of the server's lines carry it
  (`price_catalog.ts:256, 260`).
- *Reasons.*
  - P9 asks the app's subscribe step to state the cadence, the billed amount and, on yearly, the money-back
    before the card (the cloud design, `:1083-1087`). Any surface that opens a checkout is that step.
  - Stripe's page under Managed Payments does not say how to cancel inside Knowlu, so the app's step does (the
    paragraph under the v0.4.1 note's D8, `:405-414`).
  - **This supersedes one sentence of the v0.4.1 note.** Its D9 says Settings "still shows no price" (`:464-466`).
    That no longer holds for the rejoin section, on the authority of Quinn's 2026-11-30 ruling (a way to choose a
    plan in the app, which P9 says must state the amounts). The v0.4.0 note's cut list had already moved "price
    lines in the wizard, Membership and the site" to the billing work (`docs/specs/2026-11-17-v0.4.0-new-ui-design.md:99`).
    The frame's own words still carry no price. The status row keeps "Ended, Every 4 weeks" with no figure, and
    `settings.js` stays under its no-price pin (`app/tests/ui_settings.rs:53-76`). T2 rewords that pin's comment to
    say this.

**R2a. One tick, "I accept the terms", wakes the buttons.**
- Above the buttons is the sheet's control without its privacy half: a box labelled "I accept the terms", and
  under it "Read the terms." with "terms" as a link (the sheet's markup, `account.js:79-81`). Both plan buttons stay
  disabled until the box is ticked. Nothing keeps the tick, so each visit starts unticked.
- The link works through `rejoin.js`'s own click handler, which calls `open_policy` with the element's
  `data-policy`, as the sheet's handler does (`account.js:236-240`). Settings' frame cannot serve it, because its
  handler opens a policy only from inside `#set-policy` (`settings.js:511-512`).
- *Reasons.*
  - Starting a checkout writes an `auto_renew` consent row that carries the catalog's terms version
    (`billing-checkout/handler.ts:347-355`, before the Stripe page is made at `:357-367`, whether or not the student
    pays). The v0.4.1 note's D11 treats that row as acceptance of the current terms: "Anyone who subscribes accepts
    the new version at checkout" (`:539-541`). In the wizard and on the sheet the student ticks "I accept the terms
    and the privacy policy" first (`wizard.js:25`; `account.js:80`). Without a tick here, a student who last
    accepted an older version would be recorded as accepting the new one, though no screen asked them.
  - Privacy is left out of the tick because R7 already refuses to go on unless the account has accepted this
    build's privacy version.
  - Not taken: relying on Stripe's own required terms checkbox (the v0.4.1 note, `:407-410`). Under Managed
    Payments the seller is Link, and whether that box links Knowlu's terms is unverified. The evidence D11 and C1
    rely on is Knowlu's own row, so the assent belongs on Knowlu's screen. One line costs less than settling the
    question.

**R3. A returning account is offered the same two plans, with no second trial.**
- The server decides the trial. A row that ever named a subscription gets none, whatever status it holds now
  (`billing-checkout/handler.ts:308-313`). The webhook keeps the subscription id on the row when a subscription
  ends (`stripe-webhook/handler.ts:246`, written by `stripe-webhook/index.ts:61-72`). The test pins `canceled` and
  `none` with an old id as no trial (`billing-checkout/handler_test.ts:287-296`).
- What the student then reads:
  - the app's lines, which never mention a trial either way (the v0.4.1 note, `:79-80`);
  - Stripe's page: "Subscribe to Knowlu", the price due today with a sales-tax line, and the button "Subscribe",
    with no "trial" and no "days free" (report `:46`);
  - Knowlu's mail: "Your Knowlu subscription has started" (D6b; report `:115`);
  - the page after checkout: "Otherwise your plan has started, charged as checkout showed" (`site/subscribed.html:13`).
- A tester whose comp grant ended, and whose row never named a subscription, does get the 14 days. The grant is
  not a trial (`docs/specs/2026-10-18-friends-testers-design.md:225`), and the terms give each account one
  (`site/terms.html:79`).
- *Reason.* Only the server knows. An app copy of D5's rule could drift from it.

**R4. Every state, and what each shows.** The app holds what `GET /entitlement` answers
(`cloud/supabase/functions/entitlement/handler.ts:17-26`), read from the view
(`cloud/supabase/migrations/20261020000500_testers.sql:76-87`). The webhook folds Stripe's statuses into five
(`stripe-webhook/handler.ts:214-230`). `account_status` carries no subscription id (`app/src/account.rs:1179-1188`),
so the page cannot tell the two kinds of `none` apart. It never needs to, because it never mentions a trial.

| State | The server answers | Settings' words (unchanged) | The plans? | Why |
|---|---|---|---|---|
| Ended | `canceled` | "Ended, <plan>", "Through <past date>", Manage subscription | **Yes**, no trial | finding 4 |
| Cancelled, still inside the paid period | `active` or `trialing`; the cache carries no cancel flag (`settings.js:174-175`) | "Active, <plan>", "Through <date>" | No | Still entitled, and checkout refuses (`billing-checkout/handler.ts:41, 310-311`). Undoing the cancel is the portal's (U1). The plans come once it ends. |
| Past due | `past_due` (Stripe's `past_due`, `unpaid` or `incomplete`) | "Payment due, <plan>", Manage subscription | No | The fix is the card, in Manage subscription. Checkout refuses a second subscription while the first is dunning (D5, `:200-203`). |
| A comp grant that ended | `none` if the row never named a subscription, `canceled` if it paid before | "No subscription" or "Ended" | **Yes**; the trial only if the row never named a subscription (R3) | The view passes the Stripe row through once the grant is over. |
| Never subscribed | `none`, with no subscription id on the row | "No subscription", no Manage subscription (`settings.js:179`) | **Yes**, with the trial | For an attached profile this means an ended grant or a hand-deleted row: the wizard and the sheet attach only once entitled (`wizard.js:334-340`; `account.js:142-145`). |
| `none` on a row that once named a subscription | `none`: the webhook folds every Stripe status it does not list, `paused` among them, to `none` and keeps the id (`stripe-webhook/handler.ts:214-230, 246`) | "No subscription", no Manage subscription | **Yes**, no trial (`handler_test.ts:287-296`) | The student has no access and no portal button, so without the plans there is no door. If that subscription later turns live beside the new one, the guard's webhook keeps the earlier one and cancels the later (guard note, G2, "Why D5's list and not 'anything not ended'"). |
| The money-back refund taken | `canceled`: the refund by hand cancels at once (`cloud/supabase/README.md:194-195`) | "Ended, Yearly" | **Yes**, no trial | As for Ended. A second money-back within 12 months is question 3. |
| A comp grant still open | `active`, plan `tester` | "Free tester access" | No | Checkout refuses a tester (`billing-checkout/handler.ts:304`). |
| No account on this install | none read | "No membership on this computer" | No | The upgrade sheet sells (`account.js:9-14`). |

**The 72-hour grace is not a grace after a membership ends.** It keeps an `active` or `trialing` answer good for
72 hours without a fresh one (`app/src/account.rs:890-891, 961-974`; `engine/src/entitle.rs:29-31, 112-121`). A
`canceled` or `past_due` answer is not entitled the moment it is cached (`account.rs:964`; `entitle.rs:114`). The
engine then refuses `coursework`, `grades`, `ingest`, `judge` and `sync` with a named line at exit 0
(`entitle.rs:19-25`). The app learns of an end at launch, at the six-hourly refresh, or at a slot whose cache is not
entitled (`app/src/scheduler.rs:1262-1270, 891-903`), so for up to six hours Settings can still read "Active". This
note leaves that alone (the report's finding 7 stays an observation).

**R5. The plans appear only after a fresh answer, and only on a session that works.**
- When Settings' own read (`settings.js:565`) answers `canceled`, `none` or no status, and the profile is neither
  without an account nor a tester, the section asks `membership_refresh` once per visit. It then has the frame
  read `account_status` again, so the status row shows the fresh words, and asks `membership_offer`.
- The plans are drawn when the latest answer is `canceled` or `none` **and** the refresh says `session_ok`.
  - The fresh answer is the latest. The cached one stands in only when the refresh failed after the token was
    read, or when reading the token failed for want of a network. That case is `account.rs`'s `UNREACHABLE` clause
    (`:175`), which a refresh of the session carries on a transport failure (`:202`, through `refresh_at`, `:477-487`).
  - Any other failure draws its sentence as given, and no buttons: no session stored, an unreadable one, a refresh
    the auth service refused, or an unreadable `config/cloud.yaml`.
  - Every other status draws nothing.
- *Reasons.*
  - The wizard and the sheet ask first and offer second (`wizard.js:405-417`; `account.js:136-147`). A student who
    chose a plan on another computer should see "Active", not plans and then a refusal.
  - Settings has no sign-in row (the v0.4.0 note, `:305`). Buttons on a lost session would be a door that cannot
    open, since every press would fail at the token.
  - `account_status` stays a read of this machine only (`account.rs:1175-1178`). The refresh is a command of its
    own.

**R6. Three console commands in a new module, on the vault's own session. `account.rs` is not edited.**
- `app/src/membership.rs` (new, declared in `app/src/lib.rs:4-24`) holds `membership_refresh`,
  `membership_offer` and `membership_checkout`.
  - Each is a Tauri wrapper over an inner function that takes the vault and the data folder. That is the shape of
    `refresh_privacy`, `privacy_status_in` and `accept_privacy_in` (`account.rs:1548, 1561, 1593`), so the tests
    drive the inner one with no `ConsoleState`.
  - They go in the console's `generate_handler!` list only (`app/src/main.rs:270`), never the wizard's (`:181`).
- Each reads its token as `console_session` does (`account.rs:2229-2234`): `cloud_config(vault)` (`:855`),
  `auth_base` (`:71`), then `valid_access_token_at` on the vault's `session_credential_target` (`:516`).
  - `membership_refresh` runs `refresh_entitlement`'s four steps (`:994-1001`), built from the same public
    functions (`fetch_entitlement_at`, `:976`; `save_cache`, `:924`), so that its answer can say which step failed.
    It writes `entitlement.json` and leaves it as it was on a failure.
    - It answers `{ok, error, status, plan, current_period_end, session_ok}`. The first five are the shape of
      `entitlement_now` (`:1203-1204`). `session_ok` is false only when the token could not be read for a reason
      other than a network (R5).
    - `session_ok` is decided by the step that failed, not by the sentence, because `fetch_entitlement_at`'s
      transport failure carries no `UNREACHABLE` clause (`:978-982`).
    - The wrapper then runs R9.
  - `membership_offer` runs `checkout_offer_at` (`:1302-1316`), answered through `checkout_offer_answer`
    (`:1321-1329`), so the page reads the same five keys the wizard reads.
  - `membership_checkout(plan, amount_cents, terms_version)` runs R7's check, then `checkout_url_at` (`:1340-1350`)
    unchanged, then `open_in_browser` (`:646`) unchanged, behind an opener the test can replace. It answers
    `{ok, error}`.
- *Why not reuse `checkout_offer` and `open_checkout`.* They read `PENDING_TARGET` (`:1667, 1681`). That target is
  empty once a profile is attached (the session is moved, `:1089`). While a second student is onboarding on the
  same machine, it holds *their* session (`:2225-2228`). Called from Settings, these commands would fail, or would
  open a checkout on another student's account. That breaks the first overriding rule.
- *Why a new module.* `account.rs` is on the contract list, and in v0.4.2 the privacy bump B2 and terms
  re-acceptance C1 own it (roadmap `:1198-1207`).
  - Other modules already call its public functions without editing it: `app/src/lms_link.rs:802-803`,
    `app/src/report.rs:352-354` and `app/src/telemetry.rs:333-334` call `auth_base`, `valid_access_token_at` and
    `cloud_config`.
  - This module also calls the opener, `open_in_browser`, which none of them does. The roadmap's test for Settings'
    Open folder is stricter about that function. Open folder stays Small only if it "never touches
    `app/src/account.rs`, where today's opener lives", and "If the implementer needs that function, the piece is
    Contract and queues behind the privacy bump" (`:1195`).
  - This item is Contract already (R10). Whether calling the opener unchanged also queues it is question 1. My
    reading is that it does not, for three reasons:
    - Open folder would have to change the opener, which refuses anything that is not a web address
      (`account.rs:647-648`).
    - This item passes the opener the checkout URL, a caller its own comment names (`:643-645`).
    - The queue exists because B2 and C1 edit the same files (roadmap `:1202-1204`).

**R7. No consent the student did not give.**
- `membership_checkout` sends nothing towards checkout unless a fresh `refresh_privacy` (`account.rs:1548-1553`)
  answers `Accepted` (`:1471-1494`). A fresh read never answers `Unknown`, because the cache it builds carries the
  vault's own account id (`:1526, 1551-1552`).
  - On `Older`, it answers "Accept the privacy update first, then choose a plan." and stops. If C1 has merged
    first, the sentence is C1's: "Accept the terms or privacy update first, then choose a plan.", because C1's gate
    also answers `Older` when only the terms are owed (the C1 note, `docs/specs/2026-12-01-v042-terms-reacceptance-design.md`,
    D1 "How" and D9). If this item merges first, C1's T5 rewords the sentence and its T1 the pin (its D9).
  - On an error, it answers that error as it came and stops. The errors are no network, no session or a refusal
    (`privacy_token`, `:1508-1514`; `consent_status_at`, `:1376-1394`). Answering the error as given is the sheet's
    rule for a failed press (`account.js:208`). So a lost network reads as `account.rs`'s "the account service could
    not be reached (…)" (`:175`), never as a privacy update that does not exist.
- On the page, both plan buttons are start controls (`data-start` with `KnowluKit.owed()` and `owedHtml`,
  `app/static/js/kit.js:8-16, 48-51`). They lock while the privacy update is owed, and the section redraws when
  that changes (`app/static/js/carried/reconsent.js:11`; `settings.js:533-539`).
- *Reasons.*
  - `checkout_url_at` first sends the sign-up consent again with this build's versions (`account.rs:1345`). For an
    account that already consented, the account function moves its privacy version forward on that call
    (`cloud/supabase/functions/account/handler.ts:287, 318-331`).
  - In the wizard and on the sheet that is right, because the student ticked "I accept the terms and the privacy
    policy" moments before (`wizard.js:25`; `account.js:80`). In Settings, nobody ticked the privacy half.
  - With `Accepted` read first, the call is the route's silent 200 (`account/handler.ts:321`). The `tos` row it
    would otherwise write already exists, because the first consent writes the `tos`, `privacy` and `age_18` rows
    together (`account/index.ts:206-239`).
  - The terms half is R2a's tick.

**R8. One press at a time, a fresh read first, and the buttons stay off while the payment page is open, across
visits to Settings.**
- A press needs the tick (R2a). It disables both buttons and asks `membership_refresh`. An entitled answer ends it:
  the row is read again and the section draws nothing. Otherwise `membership_checkout` goes with the plan pressed,
  that plan's `amount_cents` and the offer's `terms_version`.
- A refusal shows the server's sentence as written and asks for the offer again (`account.js:207-208`).
- When a page opens, `rejoin.js` records the time in a variable at module level, outside the section's mount, so
  it survives leaving Settings. (The wizard, by contrast, turns its buttons back on during the wait,
  `wizard.js:716-723`.) For two minutes from that time:
  - the section shows "Waiting for the payment page in your browser…" (`wizard.js:224`);
  - **both buttons stay disabled**;
  - while Settings shows, the section asks `membership_refresh` every 3 seconds.
- Leaving Settings stops the asking (`settings.js:584-593` unmounts every section) but not the wait. A visit inside
  the two minutes draws the waiting line again, with both buttons off, and asks again until the two minutes are up.
- An entitled answer ends the wait. The row is read again and says "Your subscription is active." (`wizard.js:223`).
- After two minutes with no entitled answer, the section says "Still not subscribed. When the payment page is
  done, choose a plan again." (`account.js:219`), and the buttons return.
- *Reason.* Paying, then pressing again before the webhook writes, is the guard note's gap 2 (its §0, "Gap 2, a second page after paying").
  - Keeping the buttons off across visits closes that gap on this path for the life of the window.
  - An app restart inside the two minutes clears the variable. That case is left to the guard's G2, which is why
    R11 orders this section after the guard.
  - The cost: a student who abandons the page for the other plan waits up to two minutes.

**R9. Entitled again means entitled at once, and the day catches up.**
- `membership_refresh` writes the cache that the scheduler and the engine read (`scheduler.rs:291-299`;
  `entitle.rs:124-134`), so the next cloud step runs.
- It reads `scheduler::entitlement_state` (`:291-299`) before and after the refresh. When its answer turns this
  vault from not entitled to entitled, it starts one slot on its own thread, as the mail backfill's hook does
  (`app/src/mail/live.rs:117-122`). It does so only under the tick's full guard:
  - the vault's scheduler is the app's (`mode`, `scheduler.rs:564-566`);
  - this is the designated device (`device_ok`, `:573-578`);
  - the scheduler is not paused (`:57`).

  The tick checks the same three (`:1171`), and the launch slot checks the first two (`:1160`). The decision is
  one pure function of the before and after states and those three facts.
- *Why the full guard.* `run_slot` does not decline quietly on a script-mode vault or on another device. It writes
  a "refused" summary as the last slot (`:704-708, 775-780`), and the sync line, the tray and the Runs view then
  show that summary in place of the last real run. It declines a second slot while one runs by returning the last
  summary (`:781-786`).
- *Reason.* Without this, Home and the Status line stay as the lapse left them until the next scheduled slot.
  Status keeps reading "can't confirm your subscription" (`status.js:26`) beside a row that reads Active. The
  slot's own re-ask for a stale cache exists to prevent the same harm, a student entitled again with every cloud
  step skipped (`scheduler.rs:873-880`). This closes it from the other side.

**R10. Size: Contract.**
- `CLAUDE.md` makes anything that touches money or credentials Contract, at any size ("Gates and conventions").
  This item touches both:
  - it adds a new door to checkout (`membership_checkout`, then `checkout_url_at`, then Stripe);
  - it reads, refreshes and saves the vault's session (`valid_access_token_at`, `account.rs:516-524`, rewrites the
    entry on a refresh).
- What that brings: this note, a plan with a fidelity ledger (§6 holds the ledger), review checkpoints, and
  `contract-reviewer` (Opus 5.5, xhigh) on both T1's and T2's diffs. T2 draws the price lines and the terms tick.
- What does not change:
  - No file on the contract list, no vault byte, no migration, no release step and not the privacy page.
  - Money: what is charged, to whom, with or without a trial, and every refusal stay `billing-checkout`'s, which
    does not change.
- The queue behind B2 and C1 comes with an edit to `account.rs`, which this item avoids (R6). If review moves the
  commands into `account.rs`, this item queues behind them too. Whether calling the opener unchanged queues it is
  question 1.
- Whether it rides v0.4.2's tag is question 4. That release already carries B2 and C1 as the roadmap's one
  allowed pair of Contract pieces (roadmap `:651-652, 1202-1207`). Quinn's 2026-11-30 ruling put this item first
  in v0.4.2 and is newer than the roadmap, but lifting the roadmap's limit is Quinn's call. The guard note leaves
  that limit standing and asks (its question 6).
  - It shares no contract-list file with B2 or C1. If it merges first, C1's T1 and T5 edit its sentence, its pin
    and its consent replies (C1's D8, D9); if second, it carries C1's sentence itself (R7).

**R11. This path is not a new way to a second live subscription.** It relies on three layers:
1. **The page:** plans only for `canceled` or `none`, on a working session (R5); a fresh read, the tick and one
   press at a time; no press during the two-minute wait, across visits (R8); the vault's own account, never the
   pending one (R6).
2. **Checkout as it stands:** D5's row check refuses `active`, `trialing`, `past_due` and `unpaid`
   (`billing-checkout/handler.ts:41, 306-312`). T1b expires the account's open pages before checkout makes a new
   one (`:341-345`).
3. **The guard:**
   - its G2 refuses when Stripe itself lists a live subscription, before anything is written;
   - its G7 (b) keeps the old subscription's late events from writing `canceled` over the new one (its §4, the
     row "Cancelled, then subscribed again");
   - its webhook guard cancels and refunds whatever still gets through.

**This section ships in a release only after the guard's G2 (checkout) and G7 (webhook) are deployed to
production.**
- "Cancelled, then subscribed again" is this item's whole journey.
- The by-hand repair for a row left `canceled` over a live subscription is "read from the code and has not been
  run" (`cloud/supabase/README.md:198-205`).
- R8 does not cover an app restart inside the wait.
- The guard is a function deploy outside the app's tag (guard note §7, "Where it sits among the releases"), so the
  order costs nothing if the guard lands first. Whether to hold this section back if it does not is question 2.

The guard note's §6 item 4 ("A student who wanted the other plan") sends that student back through this path. It
warns that G2 may refuse for a few seconds after the cancel, and R8 shows that refusal as the server's sentence and
asks again. The guard note's §10 ("Order with the rest of v0.4.2") says this item touches none of its files. Both
hold, because this item edits no file under `cloud/`.

## 3. What must not break

- **The app holds no price.** `app/tests/ui_plans.rs:143-150` already scans every shipped script, so it covers
  the new one.
- **Membership's frame still shows no price.** `settings.js` keeps its own pin (`ui_settings.rs:53-76`). The
  no-"Renews" pin (`ui_settings.rs:107`) covers `settings.js`, which holds the status row's words. It does not cover
  the server's lines that `rejoin.js` draws ("Renews yearly.", `price_catalog.ts:256`).
- **The wizard and the sheet are unchanged**, and none of the three new commands names `PENDING_TARGET`.
- **This path records no `tos` or `privacy` consent** (R7). Checkout records its `auto_renew` row, as it does for
  every subscriber, and only after the student ticks "I accept the terms" (R2a).
- **One payment page at a time on this path,** across visits to Settings, for the life of the window (R8).
- **A rejoin never writes a refused slot.** The slot starts only on an app-scheduled vault, on its designated
  device, while the scheduler is not paused (R9).
- **`account_status` makes no network call** (`account.rs:1175-1178`).
- **Unchanged:** `app/src/account.rs`, every billing function, the engine and every fixture. No frozen reference is
  touched. The commands write only `entitlement.json` and `privacy.json` in the profile's app-data folder, never
  the vault.
- **One trial per account, and every refusal, stay the server's.**
- **Settings' pinned words stay:** "Manage subscription" word for word (`ui_settings.rs:148`), "Through <date>",
  and no "Renews" in `settings.js` (`ui_settings.rs:99-110`).
- **No single-user assumption:** each profile's commands read its own `config/cloud.yaml` and its own session.
  Nothing names a person, an account or a machine.
- **Nothing is shown as "coming"** (the v0.4.0 note, `:94`). The section draws no plan it cannot sell. With a lost
  session or no offer, it says why, with no figure.

## 4. Tests that prove it (each written first, and failing)

**`app/tests/membership.rs` (new).** Real servers on `127.0.0.1:0` only.
- Every test that writes a real credential or sets `KNOWLU_API_BASE` holds the file's `CREDMAN_LOCK`. That is the
  cross-process lock, included by `#[path = "support/credman_lock.rs"]` as `app/tests/account.rs:199-204` does.
- Each sets `KNOWLU_API_BASE` through an `ApiBase`-style guard (`app/tests/account.rs:720-745`), because
  `cloud_config` refuses a vault `api_base` that names another host (`app/src/account.rs:869-875`).
- Each uses a generated profile target and cleans up with a `Drop` guard, in the shape of the `console_vault`
  helper (`app/tests/account.rs:2472-2489`).
- Nothing writes `PENDING_TARGET`. It is a real target that a developer's own wizard may be holding
  (`app/tests/account.rs:2466-2468`).
- Every consent reply the loopback serves carries both `privacy_version` and `tos_version`, as
  `app/tests/account.rs`'s `consent_reply` does (`:1572-1574`), with `tos_version` at `TOS_VERSION`
  (`app/src/account.rs:24`). Today `consent_status_at` reads only `privacy_version` (`app/src/account.rs:1389-1393`).
  After C1 it reads both, and a 2xx without `tos_version` as a string or a null is unreadable (the C1 note, D4).
  With both keys, the older-privacy case reads `Older` whichever of the two merges first, and `TOS_VERSION` is
  never below C1's `TERMS_ASK_VERSION` (its D2), so the terms never decide these tests.

The tests:
- `the_commands_use_the_vaults_session_never_the_pending_one`: the vault's session target is not
  `PENDING_TARGET`, and the offer, checkout and entitlement requests carry the profile's bearer. This is the Google
  test's proof (`app/tests/account.rs:2512-2518`). Together with the source pin below, it settles the point without
  writing `PENDING_TARGET`.
- `checkout_sends_nothing_unless_the_privacy_read_is_accepted`: the server answers an older version. The reply is
  R7's sentence (C1's wording if C1 has merged first, R7), and the server saw only `GET /account/consent`.
- `checkout_reports_a_failed_privacy_read_as_itself`, in two cases. Nothing is sent towards checkout in either.
  - (a) The consent route cannot be reached (a closed loopback, `app/tests/account.rs:747-757`). The answer starts
    with `UNREACHABLE` and does not mention a privacy update.
  - (b) No session is stored. The answer is "no session".
- `checkout_sends_the_offer_shown_and_opens_one_page`: the body is exactly `plan`, `amount_cents` and
  `terms_version` as passed, and the opener is called once, with the URL the server gave.
- `a_refusal_is_the_servers_sentence`, for checkout and for the offer.
- `refresh_writes_the_cache_and_a_failure_leaves_it_as_it_was`.
- `refresh_says_whether_the_session_works`:
  - `session_ok` is true on a good fetch, on an unreachable `/entitlement` after the token was read, and on an
    unreachable refresh of an expiring session;
  - it is false with no session stored, and on a refresh that the loopback's `/token` refuses.
- `a_slot_starts_only_on_the_turn_to_entitled_under_the_ticks_guard`: the decision as a pure function, over every
  combination of the before and after states, the app mode, `device_ok` and `paused`. It is true only for not
  entitled to entitled, app mode, this device, and not paused.
- `membership_refresh_wires_the_slot`, a source pin on `membership.rs`. The wrapper's body:
  - reads `entitlement_state` before and after the refresh;
  - calls the decision with `mode`, `device_ok` and `paused`;
  - spawns `scheduler::run_slot` on a thread.
- `the_module_never_names_the_pending_session`: a source pin on `membership.rs`.

**`app/tests/handler_lists.rs`:** `the_three_membership_commands_are_in_the_console_list_only`, on the pattern of
`:34-53`.

**`app/tests/ui_rejoin.rs` (new),** source pins on `js/carried/rejoin.js`, the way `ui_plans.rs` reads the sheet:
- `the_section_sits_in_membership`:
  - `SLOTS` starts with `"rejoin"`;
  - the frame's Membership section holds `<ul class="st-rows st-slot" data-slot="rejoin">` directly after its own
    `<ul>`, inside `data-section="membership"`;
  - `index.html` loads the script after `pages/settings.js`.
- `plans_only_for_an_ended_or_absent_membership`: the deciding function names `canceled` and `none` and no other
  status. It answers no for a profile without an account, for `tester`, and when `session_ok` is false.
- `a_lost_session_draws_its_sentence_and_no_buttons`.
- `the_row_asks_first_then_offers`: `membership_refresh` before `membership_offer`, once per visit.
- `the_offer_is_text_yearly_first` and `the_row_holds_no_price`: the sheet's two pins (`ui_plans.rs:76-138`),
  applied to this file.
- `the_buttons_wait_for_the_terms_tick`: the buttons' enabled state reads the tick, the tick's label is "I accept
  the terms", and nothing stores it.
- `the_terms_link_opens_through_this_files_own_handler`: `rejoin.js`'s click handler calls `open_policy` with the
  element's `data-policy`, and the section holds `data-policy="terms"`.
- `a_press_is_one_at_a_time_reads_first_and_sends_the_offer_shown`.
- `the_buttons_stay_off_for_the_whole_wait`.
- `the_wait_survives_leaving_settings`:
  - the opened-at time is a module-level variable that neither mount nor unmount resets;
  - unmount stops the asking;
  - a mount inside two minutes draws the waiting line, with both buttons disabled.
- `a_refusal_says_the_servers_sentence_and_asks_again`.
- `the_plan_buttons_are_start_controls`, and the section redraws when the owed flag changes.
- `the_row_says_how_to_cancel`: the lede, word for word.
- `only_the_membership_commands_are_called`: no `checkout_offer`, `open_checkout` or `entitlement_now`.

**`app/tests/ui_settings.rs`:**
- the `SLOTS` pin (`:47`) gains `"rejoin"` first;
- the frame gains one API call that reads `account_status` again and redraws Membership;
- the comment on `membership_shows_no_price` (`:53-54`) is reworded: the frame's own words show no price, trial or
  trial length, and the rejoin section draws the server's offer (this note's R2).

**Relied on, unchanged:**
- `billing-checkout/handler_test.ts:278-297` (no second trial), `:299-318` (a live subscription refused) and `:662`
  (an ended grant reaches checkout);
- once it lands, the guard note's §8 tests `an_ended_incomplete_or_paused_subscription_at_stripe_is_not_refused`
  (under `billing-checkout/handler_test.ts`) and `an_ended_subscription_does_not_overwrite_a_live_one` (under
  `stripe-webhook/handler_test.ts`).

The gate is `cargo build --workspace` and `cargo test --workspace` from the root, with 0 warnings apart from the
accepted `.rsrc` line.

## 5. The live proof on staging

The main session runs it alone, on staging and the Stripe sandbox, on a scratch profile and a scratch vault,
through the DOM only. The Stripe CLI is the test-mode one that Quinn logs in. The report goes to `docs/reports/`.
1. **Set up.** Make a fresh scratch profile pointed at staging (`KNOWLU_API_BASE` and `KNOWLU_ANON_KEY`,
   `account.rs:15-17`) and sign it in by emailed code. Subscribe through the wizard with the test card:
   `four_weekly`, `trialing`.
2. **End it.** End that subscription at once with the CLI. Read back `canceled` in Stripe and in `entitlements`.
3. **The row.** Open Settings, then Membership.
   - Expect "Ended, Every 4 weeks", the lede, the unticked box "I accept the terms" with "Read the terms.", both
     buttons disabled with the server's lines, and "Plus tax where it applies.". There is no "trial" anywhere in
     the section.
   - Press "terms": knowlu.com's terms page opens in the browser.
   - Tick the box: both buttons wake.
4. **Choose again.** Press Yearly. Expect both buttons disabled and the waiting line.
   - Go to Home and back to Settings within the wait. Still the waiting line, with both buttons disabled.
   - Stripe's page reads "Subscribe to Knowlu", $84.37 due today with a tax line, and "Subscribe", with no "days
     free". Pay it headless with the test card.
5. **Entitled.** Within the wait:
   - "Active, Yearly", "Through" a date about a year out, "Your subscription is active.", and no buttons.
   - `entitlements` reads `yearly`, `active`, and a subscription id unlike step 1's.
   - `consents` for the account gains one `auto_renew` row per page opened in step 4 (one, as written), each with
     the catalog's terms version, and no new `tos` or `privacy` row.
   - One mail arrives: "Your Knowlu subscription has started".
   - One slot starts. Its steps list `judge` without "(skipped: no entitlement)", and the sync line reads "in step
     with your account".
6. **Refusals.**
   - (a) With the account's recorded privacy version set one behind on staging, as S1's B7 did (report `:51`),
     both buttons are locked with the owed line.
   - (b) A second scratch account is given a comp grant, which is then ended. It reads "No subscription" with the
     buttons, and Stripe's page says "14 days free".
7. **Logs.** No Stripe id, request path or address appears in the app's lines for steps 1 to 6.
8. **Clean up.** Run Delete my data for each scratch account, then remove the scratch profiles, vaults and
   credentials.

## 6. Tasks, who runs them, and the fidelity ledger

T1 and T2 share no file and run side by side. R6 fixes the command names, arguments and answers, so neither
waits on the other.

### T1, the commands
- **Files:**
  - `app/src/membership.rs` (new);
  - `app/src/lib.rs` (one line);
  - `app/src/main.rs` (three names in the console's list);
  - `app/tests/membership.rs` (new);
  - `app/tests/handler_lists.rs`;
  - `app/tests/support/credman_lock.rs` (only its header's list of including files gains `membership.rs`).
- **Agents:** `test-writer` (Opus 5.5, high) writes §4's Rust tests first, then `implementer` (Opus 5.5, medium).
  The work is fully specified, checked by tests, and off the contract list.

### T2, the section
- **Files:**
  - `app/static/js/carried/rejoin.js` (new);
  - `app/static/js/pages/settings.js`: `SLOTS`, the host after Membership's list, and the API call that reads
    `account_status` again;
  - `app/static/index.html` (the script tag);
  - `app/tests/ui_rejoin.rs` (new);
  - `app/tests/ui_settings.rs`: the `SLOTS` pin and the reworded comment.
- **Agents:** `test-writer` (Opus 5.5, high) writes the pins first, then `console-ui` (Opus 5.5, high), whose role
  is `app/static`.

### Reviews and checkpoints
- **This note:** `reviewer` (Opus 5.5, high), one review and one re-review.
- **The code:** `reviewer` (Opus 5.5, high) on T1 and T2, and `contract-reviewer` (Opus 5.5, xhigh) on both T1's
  and T2's diffs (R10).
- **Quinn's checkpoints:** the questions in §8, after the re-review; and the §5 report, before the PR is called
  ready.

### T3, the documents
- **Files:** `docs/reference/app.md` (the three commands), then `HANDOFF.md` (item (b) done, finding 4 closed).
- **Agent:** `docs-keeper` (Sonnet 5.5, high), then `reviewer`.
- **Shared with other v0.4.2 lanes.** `docs/reference/app.md` is also edited by the site environment note
  (`:302-313`), B2's T6 (`:232-234`) and C1's T6 (`:232-265`, starting from B2's edit). This item's edit is the
  console command count (`:7-10`) and a paragraph for the three commands. `HANDOFF.md` is edited by all five
  v0.4.2 lanes (the guard, B2, C1, the site environment and this one). In both files, whichever merges second
  rebases on the other and recounts.

### The live proof
- **Main session**, on staging (§5). No subagent holds a session.

**Order with the rest of v0.4.2.**
- **The guard first.** This section ships in a release only after the guard's G2 and G7 are in production (R11;
  question 2).
- **Open folder (F-24)** also edits `pages/settings.js` and adds a command to `main.rs`'s console list (roadmap
  `:1195`). Whichever merges second rebases and recounts the list.
- **C1's planner** must know two things. First, `checkout_url_at`'s consent call now runs from Settings too (R7).
  Second, this section has its own terms tick (R2a), which C1's re-consent panel may later make redundant.
- **Finding 9** edits only `cloud/`, so there is no overlap.

### The fidelity ledger

| Decision or must-not-break | Task | Proved by |
|---|---|---|
| R1, the host's place | T2 | `the_section_sits_in_membership`; §5 step 3 |
| R2, the offer as text | T2 | `the_offer_is_text_yearly_first`, `the_row_holds_no_price`, `the_row_says_how_to_cancel`, `ui_plans.rs:143-150`; §5 step 3 |
| R2a, the terms tick | T2 | `the_buttons_wait_for_the_terms_tick`, `the_terms_link_opens_through_this_files_own_handler`; §5 steps 3 and 5 |
| R3, no second trial | none (server) | `billing-checkout/handler_test.ts:278-297`; §5 steps 4 and 6 (b) |
| R4, every state | T2 | `plans_only_for_an_ended_or_absent_membership`; `ui_settings.rs:99-110` |
| R5, a fresh answer on a working session | T1, T2 | `refresh_says_whether_the_session_works`, `the_row_asks_first_then_offers`, `a_lost_session_draws_its_sentence_and_no_buttons` |
| R6, the vault's own session, three console commands | T1, T2 | `the_commands_use_the_vaults_session_never_the_pending_one`, `the_module_never_names_the_pending_session`, `the_three_membership_commands_are_in_the_console_list_only`, `checkout_sends_the_offer_shown_and_opens_one_page`, `refresh_writes_the_cache_and_a_failure_leaves_it_as_it_was`, `only_the_membership_commands_are_called` |
| R7, no consent not given | T1, T2 | `checkout_sends_nothing_unless_the_privacy_read_is_accepted`, `checkout_reports_a_failed_privacy_read_as_itself`, `the_plan_buttons_are_start_controls`; §5 steps 5 and 6 (a) |
| R8, one page at a time, across visits | T1, T2 | `checkout_sends_the_offer_shown_and_opens_one_page`, `a_refusal_is_the_servers_sentence`, `a_press_is_one_at_a_time_reads_first_and_sends_the_offer_shown`, `the_buttons_stay_off_for_the_whole_wait`, `the_wait_survives_leaving_settings`, `a_refusal_says_the_servers_sentence_and_asks_again`; §5 step 4 |
| R9, the slot, under the tick's guard | T1 | `a_slot_starts_only_on_the_turn_to_entitled_under_the_ticks_guard`, `membership_refresh_wires_the_slot`, `refresh_writes_the_cache_and_a_failure_leaves_it_as_it_was`; §5 step 5 |
| R10, the size | reviews | `contract-reviewer` on T1's and T2's diffs |
| R11, no second subscription | order, server | the order above; the relied-on tests in §4; §5 steps 4 and 5 |
| §3, no price in the app | T2 | `ui_plans.rs:143-150`, `the_row_holds_no_price` |
| §3, the frame shows no price and no "Renews" | T2 | `membership_shows_no_price`, `membership_says_only_what_the_status_carries` |
| §3, the wizard and the sheet unchanged; no `PENDING_TARGET` | T1, T2 | `the_module_never_names_the_pending_session`, `only_the_membership_commands_are_called`; the reviewer reads that no wizard or sheet file is in the diff |
| §3, no `tos` or `privacy` row | T1 | `checkout_sends_nothing_unless_the_privacy_read_is_accepted`; §5 step 5 |
| §3, one payment page at a time | T2 | `the_wait_survives_leaving_settings`; §5 step 4 |
| §3, no refused slot | T1 | `a_slot_starts_only_on_the_turn_to_entitled_under_the_ticks_guard` |
| §3, `account_status` makes no network call; the unchanged files | all | `account.rs` and every `cloud/`, engine and fixture file are absent from the diff (reviewer) |
| §3, the commands write only `entitlement.json` and `privacy.json` in the profile's app-data folder, never the vault | T1 | `refresh_writes_the_cache_and_a_failure_leaves_it_as_it_was`; the reviewer reads that `membership.rs` calls no vault write |
| §3, one trial and every refusal are the server's | none (server) | `billing-checkout/handler_test.ts:278-318` |
| §3, Settings' pinned words | T2 | `ui_settings.rs:99-110, 148` |
| §3, no single-user assumption | T1 | `the_commands_use_the_vaults_session_never_the_pending_one` |
| §3, nothing shown as "coming" | T2 | `a_lost_session_draws_its_sentence_and_no_buttons`, `plans_only_for_an_ended_or_absent_membership` |

## 7. Unverified, with the check that settles each

| # | Claim | Settled by |
|---|---|---|
| U1 | Stripe's portal, under Managed Payments, offers a way to undo a cancel set for the period's end. Only R4's "cancelled, still inside the paid period" row depends on it. Without it, the student keeps access to the date and then chooses again here. | §5: cancel in the portal on staging, open it again, and look for the control. |
| U2 | Live mode words a returning checkout as the sandbox did (report `:46` read the sandbox only). | The first live return, or a production proof on Quinn's word. |
| U3 | Stripe's CLI can end a sandbox subscription at once so that the webhook writes `canceled` (S1 and T1d cancelled sandbox subscriptions, report `:72, 82`). | §5 step 2. |
| U4 | **Settled.** Neither B2 nor C1 changes `open_in_browser`. B2 touches `app/src/account.rs:24-25` only (the B2 note, `docs/specs/2026-12-01-v042-privacy-bump-b2-design.md`, D2 "The app" and T4). C1 touches `record_consent_at`, `privacy_status`, `consent_status_at`, `privacy_gate`, `PrivacyCache` and Accept, not the opener (the C1 note, D4), and its D9 plans for this item landing before or after it. | Both notes, read as drafts in their worktrees (`v042-b2-spec`, `v042-c1-spec`). If either changes the opener before it merges, this item rebases on it, and the queue question answers itself. |

## 8. Questions that are Quinn's

Four decisions, each with one recommendation and its reason. The numbers are the ones the header, R6, R10, R11 and
§6 cite.

1. **Does calling `account.rs`'s browser opener, unchanged, queue this item behind B2 and C1?** The roadmap's line
   for Open folder says a piece that "needs" the opener is Contract and "queues behind the privacy bump"
   (`:1195`). If it does queue, this item merges after both B2 and C1 and is no longer first in v0.4.2.
   - *Recommendation: no queue.*
   - *Reason:* the roadmap's queue exists because B2 and C1 edit the same file (`:1202-1204`), and this item edits
     nothing in `account.rs`: it calls the opener as it is, for a web address the opener's comment already names,
     and neither B2 nor C1 changes the opener (R6; U4, settled).
   - Quinn, 2026-12-02: no queue. Calling `account.rs`'s browser opener unchanged does not put this item behind B2 and C1.
2. **Should this section ship only after the guard's G2 and G7 are in production?** If it ships first, a student
   who restarts the app during the two-minute wait, or whose new subscription an old one's late event marks ended,
   can be shown the plans while a payment is still landing. Today's checkout would then let a second page through,
   and the duplicate would need the cloud README's refund by hand, which "has not been run".
   - *Recommendation: yes.*
   - *Reason:* R8's wait does not survive an app restart and the by-hand repair for a row left `canceled` over a
     live subscription has never been run, while the order costs nothing if the guard deploys as its question 6
     recommends (on its own, as soon as its staging proof passes).
   - Quinn, 2026-12-02: yes. This item ships only after the guard's G2 and G7 are in production; the guard deploys on its own, ahead of the tag, once its staging proof passes.
3. **A second yearly money-back inside 12 months.** The terms allow one money-back refund in any 12 months and say
   "Every condition is in this paragraph" (`site/terms.html:97`); that is P12 (the cloud design, `:1095-1098`). The
   offer's yearly line promises a "30-day money-back guarantee on each yearly charge" to every account
   (`price_catalog.ts:113`), because the offer reads no account (`billing-checkout/handler.ts:270`). A student who
   took the money-back and returns within the year is shown a promise the terms then withhold.
   - *Recommendation:* a **standing exception to P12**, signed, honoured by hand until the offer can tell. The
     lasting fix belongs to the v0.5.0 billing lane: an offer that reads the account, or the limit written into the
     catalog's words (the v0.4.1 note's D13, the one catalog, `:560`).
   - *Reason:* the screen promises the guarantee on each yearly charge to every account, and with no outside
     customers yet the exception costs nothing today.
   - Quinn, 2026-12-02, replacing this question: "I don't think they should be able to get their money back once every 12 months. Just the 30-day guarantee", and then, offered three choices, "First yearly charge only: the guarantee covers only the first yearly charge an account ever makes. Renewals are not refundable." The standing exception recommended above is not taken.
4. **v0.4.2's tag would carry three Contract pieces (B2, C1 and this item). Does your 2026-11-30 ruling override
   the roadmap's two-piece limit (roadmap `:651-652, 1202-1207`), or does this item take the next tag?**
   - The roadmap lets only v0.4.2 carry two Contract pieces, B2 and C1, because they edit the same three files
     and the student meets them as one panel (`:1202-1205`). Your ruling puts this item first in v0.4.2
     (`HANDOFF.md:107-111`) and is newer. The guard note keeps the tag at two by deploying the guard outside it
     (its question 6). This item changes app files, so only an app tag can carry it.
   - It shares no contract-list file with B2 or C1. If it merges first, C1's T1 and T5 edit its sentence, its pin
     and its consent replies (C1's D8, D9); if second, it carries C1's sentence itself (R7).
   - *Recommendation: the ruling overrides, with the fallback the roadmap gives C1.* This item rides v0.4.2 only
     if it is ready and the guard's G2 and G7 are in production (question 2) when B2 is. Otherwise the tag ships
     without it and it takes the next number, as C1 would (`:1206-1207`).
   - *Reason:* its coupling to C1 is one sentence, one pin and its consent replies, which C1's plan already
     carries, and it has its own `contract-reviewer` reads and its own proof (§5), so it adds nothing to B2 and
     C1's serialization.
   - *If riding costs "first":* if C1 is in the tag, the tag waits at least 14 days after C1's terms email (the C1
     note, D6), and this item waits with it. If that is too late, the other order is this item in a tag ahead of
     B2 and C1, which moves them to the next number. That choice is yours; this note does not make it.
   - Quinn, 2026-12-02: "It really doesn't matter. Just do the three." The controller's reading (a reading, not Quinn's words): the v0.4.2 tag carries B2, C1 and this item, and the fallback above, this item taking the next tag if it is not ready when B2 is, stays the default.

## 9. Review r1: what was done

Findings from the review (`docs/reports/2026-12-01-rejoin-review.md`):
- **I1** applied. The header and R10 say Contract. §6 holds the fidelity ledger, and the plan file follows this
  note. `contract-reviewer` reads both T1 and T2. The old question 1 is deleted. A narrower question about the
  queue returns as question 1, on F1's evidence, not the review's.
- **I2** applied as recommended: R2a, two pins, §5 steps 3 and 5, and a line for C1's planner in §6. The fallback
  is not taken, because the evidence is Knowlu's own row whatever Stripe's checkbox links (R2a).
- **I3** applied. R8 keeps an opened-at time at module level, with the pin `the_wait_survives_leaving_settings`.
  R8's reason is reworded, and R11 and §6 set the order. Question 2 records the residual risk if Quinn wants this
  section first.
- **M1** applied, with one change. An error answers itself as it came, by the sheet's rule for a failed press
  (`account.js:208`). It does not use the sheet's no-connection line, which speaks of prices (`account.js:25`). The
  test `checkout_reports_a_failed_privacy_read_as_itself` is added.
- **M2** applied, through `session_ok`. It is decided by the step that failed, not by the `UNREACHABLE` clause alone,
  because `fetch_entitlement_at`'s transport failure carries no such clause (`account.rs:978-982`). There is a Rust
  test and a pin.
- **M3** applied. R2 states the supersession of D9's sentence, T2 rewords the pin's comment, and §3 narrows the
  no-"Renews" pin to `settings.js`.
- **M4** applied: `membership_refresh_wires_the_slot`, which includes the full guard from X2.
- **M5** applied: §5 step 5 reads back `consents`, and step 3 has the tick.
- **M6** applied in R1 and `the_section_sits_in_membership`.
- **M7** applied. Question 3 frames the recommendation as a standing exception to P12.
- **M8** applied in §4's preamble.

Items from the code fact-check:
- **F1** (the roadmap's Open folder test) applied. R6 no longer cites `:1195` as support. It quotes the line and
  gives the reasons the queue should not follow. Question 1 and U4 are added.
- **F2** (the shape of `google_status_in`) applied. R6 now cites `refresh_privacy`, `privacy_status_in` and
  `accept_privacy_in`.
- **F3** (`scheduler.rs:867-871`) applied. R9's reason cites the slot's re-ask for a stale cache (`:873-880`). The
  launch slot (`:1155-1163`) is cited only for its guard (`:1160`).
- **F4** (the guard note's status and test name) applied: r2, and
  `an_ended_incomplete_or_paused_subscription_at_stripe_is_not_refused`.
- **F5** (`none` with a subscription id) applied. R4 gains a row, and R3 and the comp-grant row now say "never
  named a subscription".
- **X1** (writing `PENDING_TARGET` in a test) applied. The test now proves the point as the Google test does,
  without writing that target. The cross-process lock is included by `#[path]`, and its header gains the file (T1).
- **X2** (a rejoin slot that writes "refused") applied. R9 uses the tick's full guard, with an item in §3 and in
  both Rust tests.
- **X3** (Settings' `open_policy` handler) applied. R2a gives `rejoin.js` its own handler, with the pin
  `the_terms_link_opens_through_this_files_own_handler`.

### Cross-document read

Read against the guard, B2, C1 and site environment notes, each a draft in its own worktree:
- **Three Contract pieces in v0.4.2's tag** applied. Question 4 asks it in the form of the guard note's question 6,
  with a recommendation, and R10's last bullet now points to it instead of deciding it.
- **The refusal sentence after C1** applied. R7 and the pin `checkout_sends_nothing_unless_the_privacy_read_is_accepted`
  take C1's sentence, "Accept the terms or privacy update first, then choose a plan.", if C1 merges first.
- **`tos_version` in the loopback's consent replies** applied. §4's preamble has every consent reply carry both
  versions, as `consent_reply` does (`app/tests/account.rs:1572-1574`). The other half, C1's D8 and T1 retargeting
  `app/tests/membership.rs` if this item merges first, belongs to the C1 note.
- **Shared documents** applied. T3 names the other lanes' edits to `docs/reference/app.md` and `HANDOFF.md`;
  whichever merges second rebases.
- **U4** settled, citing B2's D2 and T4 and C1's D4 and D9, and question 1's recommendation cites them.

### Re-review: what was done after it

The re-review (`docs/reports/2026-12-01-rejoin-re-review.md`) passed the note and left four Minor findings. Each is
applied as worded. Beyond them, only the agent settings and the form of §8 changed:
- **N1** applied: R2a's first reason reads "Starting a checkout writes…", cited to the consent row being written
  before the Stripe page is made (`billing-checkout/handler.ts:347-355, 357-367`). §5 step 5 expects one
  `auto_renew` row per page opened in step 4.
- **N2** applied: every cite into the guard note is by heading or test name (R4's table, R8, R11, §4's "Relied on").
- **N3** applied in R10's last bullet and question 4, in the re-review's words.
- **N4** applied: the four tests join their ledger rows (R2, R6, R8, R9), and the app-data-only line has its own row.
- Agent models and efforts follow the 2026-12-01 ruling (the authority list, R10, §6), and §8 is the full list of
  Quinn's four decisions, numbered as before.
