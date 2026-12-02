FAIL

Dispatch verdict: **PASS WITH FIXES.** Round 1 of 2, spec/plan mode. The note can be executed once the three Important
findings are fixed with the changes given below. Each finding closes with a stated change. Nothing needs redesigning.

Document: `docs/specs/2026-12-01-rejoin-after-membership-ends-design.md` (r1, uncommitted on `docs/v042-rejoin-after-ended`,
cut from `origin/main` d550ea45). The code was read in that worktree. Reviewer: `reviewer` (Opus 5.5, high).

## What holds

I checked most of the note's code claims against the code, and they are right:
- `checkout_offer` and `open_checkout` read `PENDING_TARGET` (`app/src/account.rs:1667, 1681`).
- The pieces R6 builds on are all `pub` and take the vault's own target: `cloud_config` `:855`, `auth_base` `:71`,
  `valid_access_token_at` `:516`, `refresh_entitlement` `:994-1001`, `checkout_offer_at` `:1302`,
  `checkout_offer_answer` `:1321`, `checkout_url_at` `:1340`, `refresh_privacy` `:1548` and `open_in_browser` `:646`.
  `console_session` is private, and the note recomposes it rather than calling it.
- The upgrade sheet is raised only on `needs_account` (`carried/account.js:69-72`, the one `KnowluSheets.request("upgrade")`).
- D5 and the trial rule are as stated: `billing-checkout/handler.ts:41, 306-313`. The webhook keeps the subscription id
  on an ended row (`stripe-webhook/handler.ts:246`).
- The consent call before checkout is real (`account.rs:1345`), and it moves the privacy version forward for an
  account that already consented (`account/handler.ts:287, 318-331`).
- The 72-hour grace and the refusals past it are as stated (`account.rs:961-974`; `entitle.rs`).
- The wizard turns the plan buttons back on during its wait (`wizard.js:716-723`).

R1 to R6, R8 and R9 are each decided and give their reasons. The tasks' files are disjoint. Every agent carries its
model and effort from the table, and planner is Opus 5.5 at xhigh, as the 12-01 ruling says. Nothing names a person,
a vault, an account or a machine. No frozen reference, vault byte format or contract-list file is touched. The brief's
six items are all answered.

## Important

**I1. The size is wrong, and Question 1 rests on a wrong premise** (header line 3; R10; §8 question 1).
- *Conflicts with:* `CLAUDE.md`, "Gates and conventions": "**Contract**: anything that touches the contract list, a
  vault byte format, a migration, money, credentials, a release or the privacy page, at any size."
- The note concedes the rule and asks Quinn to waive it. This lane adds a new code path that starts a payment
  (`membership_checkout` → `checkout_url_at` → Stripe). It also reads, refreshes and saves the vault's session
  credential (`valid_access_token_at`, `account.rs:516-524`, which rewrites the entry). The signed rule already
  answers Question 1.
- The question's cost is also wrong. Contract size means a spec, a plan with a fidelity ledger, and a
  `contract-reviewer` read. Only editing `account.rs` brings the queue behind B2 and C1. The note's own R6 avoids
  that edit, so Contract does not make the item lose its place in v0.4.2.
- The brief's "Contract if it must touch account.rs" is the dispatch's framing and is narrower than `CLAUDE.md`.
  `CLAUDE.md` wins.
- *Failure if executed as written:* a money path ships under Lane process. No fidelity ledger ties R1 to R11 to a
  task and a test, and nothing prevents what I3 and I2 show: a gap in a decision's proof surfaces only after merge.
- *Fix:*
  - Header: "**Size: Contract** (money: a new door to checkout; credentials: it reads and refreshes the vault's
    session). No contract-list file is edited, so it does not queue behind B2 or C1."
  - R10: rewrite to say the same, and keep its last bullet only as "if review moves the commands into `account.rs`,
    it then also queues behind B2 and C1".
  - Add a short plan with a fidelity ledger mapping each of R1 to R11 and each §3 must-not-break to a task and a §4
    test. §6 and §4 already hold most of it.
  - Have `contract-reviewer` (Opus, xhigh) read both T1's and T2's diffs. T2 draws the price lines and the consent
    surface (I2).
  - Delete Question 1.

**I2. A returning student accepts the current terms on paper but is never asked to on screen** (R2's last reason;
R7; §3 "This path records no `tos` or `privacy` consent").
- Checkout writes an `auto_renew` consent row carrying the catalog's `terms_version`
  (`billing-checkout/handler.ts`, the `recordConsent` call before the session). The v0.4.1 note's D11 makes that row
  the acceptance of the current terms: "Anyone who subscribes accepts the new version at checkout, because the
  auto-renew row carries the catalog's version" (`docs/specs/2026-11-19-v041-pricing-design.md:539-540`).
- In the wizard and on the sheet the student first ticks "I accept the terms and the privacy policy"
  (`wizard.js:25`; `carried/account.js:80`). On this path they see only "Read the terms." R7 refuses to let this path
  record a *privacy* version nobody accepted, but the same path records a *terms* version nobody was asked about.
- Stripe's page has a required checkbox for "the seller's Terms of Service" (v0.4.1 note `:407-410`), and under
  Managed Payments the seller of record is Link. Whether that checkbox links Knowlu's terms is `unverified`.
- *Failure if executed as written:* a student who last accepted terms version A rejoins after version B is published.
  Their consent row says they accepted B, but no screen told them that choosing a plan meant accepting it. This is the
  evidence D11 and C1 rely on.
- *Fix:* take one decision and record it as R2a.
  - *Recommended:* one tick above the buttons, "I accept the terms", with "terms" opening `open_policy`. It is the
    sheet's control without the privacy half (privacy is R7's gate). Both plan buttons stay disabled until it is
    ticked.
  - Add a pin to `ui_rejoin.rs`: the buttons' enabled state reads the tick. Add a live-proof check in §5 step 3.
  - Tell C1's planner that this tick exists.
  - Fallback, only if the §5 run shows Stripe's required checkbox links `knowlu.com/terms`: keep "Read the terms." and
    cite that observation in R2.

**I3. R11 relies on the guard "once it ships" but sets no order, and R8's claim that the gap is closed "whether or not
the guard has shipped" does not hold** (R8's reason; R11 layer 3; §6 "Order with the rest of v0.4.2").
- R8's wait lives in the section. "Leaving Settings ends the wait" (`settings.js:584-593` unmounts every section), and
  a new visit redraws the plans from R5's fresh read. That read can still say `canceled` in the seconds before the
  webhook writes, which is the guard note's gap 2 (`v042-guard-note/...guard-design.md:39-45`).
- R11 layer 3 cites G7 (b) for "Cancelled, then subscribed again". That case is this lane's whole journey, and the
  README calls the by-hand repair for a row left `canceled` over a live subscription "read from the code and has not
  been run" (`cloud/supabase/README.md:198-205`).
- *Failure if executed as written:*
  - The student presses Yearly and pays on Stripe's page. They click Home and back to Settings within a few seconds.
    R5's refresh still reads `canceled`, the plans are drawn, and a second press passes R8's fresh read and D5's row
    check. T1b expires only *open* pages (`billing-checkout/handler.ts:341-345`), so a second payable page opens. If it
    is paid, that is a second yearly charge, which today can only be refunded by hand.
  - If an old subscription's late event writes `canceled` over the new one, this section offers the plans to a
    student who is already paying, and D5 lets the next one through.
- *Fix:*
  1. R8: keep the wait at module level in `rejoin.js`: an "opened at" time that survives leaving Settings. A visit
     inside the 2-minute window draws the waiting line and keeps the buttons off.
  2. Add a pin to `ui_rejoin.rs`: `the_wait_survives_leaving_settings`.
  3. R8's reason: say "closes it on this path for the life of the window; an app restart inside two minutes is left
     to G2".
  4. R11 and §6: add "**This section ships in a release only after the guard's G2 (checkout) and G7 (webhook) are
     deployed to production**". Both are cloud deploys, independent of the app's tag, so the order costs nothing if
     the guard lands first. If Quinn wants this lane out first, record that in §8 as a decision with this residual
     stated.

## Minor

**M1. The privacy check's failure gives the wrong sentence** (R7).
- `refresh_privacy` returns `Err` for no network or no session (`account.rs:1548-1553`, `privacy_token` `:1504-1509`).
- *Failure:* as worded ("unless … reads `Accepted`. Otherwise it answers 'Accept the privacy update first…'"), an
  offline student is told to accept a privacy update that does not exist.
- *Fix:* "`Older` answers R7's sentence; an `Err` answers its own sentence (the `UNREACHABLE` clause reads as the
  sheet's no-connection line)." Add `checkout_reports_a_failed_privacy_read_as_itself` to §4.

**M2. A signed-out profile is shown plans that cannot work** (R5).
- *Failure:* the plans are drawn on the cached answer "if the refresh failed". When it failed because the vault's
  session is gone or refused (`valid_access_token_at` → `load_session`/`refresh_at` errors), every press fails with a
  token error. Settings has no sign-in row (v0.4.0 note `:305`), so the student has a door that cannot open.
- *Fix:* "the cached answer stands in only when the refresh failed for want of a network (the `UNREACHABLE` clause);
  any other failure draws its sentence and no buttons". Add a pin to `ui_rejoin.rs`.

**M3. The note narrows a stated rule rather than superseding it** (R2's third reason; §3 "Settings' pinned words").
- The v0.4.1 note's D9 says of Settings, "It still shows no price" (`pricing-design.md:464-466`).
- The pin `membership_shows_no_price` says "Membership shows … no price, trial or trial length"
  (`app/tests/ui_settings.rs:56-58`). Putting the lines in `rejoin.js` keeps the letter of the pin while Membership
  shows `$84.37`.
- §3 also keeps "no 'Renews'" while the server's yearly line reads "Renews yearly." (`price_catalog.ts:256`).
- *Failure:* a later reader trusts the pin's doc comment and believes Membership never shows a price.
- *Fix:*
  - R2: say plainly that this supersedes D9's sentence for the rejoin section, on the authority of Quinn's 2026-11-30
    ruling and the v0.4.0 cut list's "price lines in the wizard, Membership and the site" (`v0.4.0-new-ui-design.md:99`),
    and that the frame's own words still carry no price.
  - T2: reword the pin's comment ("the frame's own words…").
  - §3: say the no-"Renews" pin covers the status row, not the server's offer.

**M4. The slot test would pass without the behaviour** (§4, `a_slot_starts_only_on_the_turn_to_entitled_and_not_while_paused`).
- *Failure:* the pure decision function is correct, but `membership_refresh` never calls it or never spawns the slot.
  Every test still passes, and R9 is not delivered.
- *Fix:* add a source pin on `membership.rs`: `membership_refresh`'s body reads `entitlement_state` before and after,
  calls the decision, checks `paused`, and spawns `scheduler::run_slot`.

**M5. The live proof does not check R7's central claim** (§5 step 5).
- *Fix:* add to step 5: "`consents` for the account gains exactly one row, `auto_renew` with the catalog's terms
  version; no new `tos` or `privacy` row." Add to step 3: the tick from I2.

**M6. The host's placement is described two ways** (R1 first bullet; §4 `the_section_sits_in_membership`).
- The `updates` and `report` hosts are separate `<ul class="st-rows st-slot">` siblings after their section's list
  (`settings.js:126, 137`), not inside it.
- *Fix:* "a `<ul class="st-rows st-slot" data-slot="rejoin">` directly after Membership's `<ul>`, inside
  `data-section="membership"`". Word the pin the same way.

**M7. Question 2's recommendation departs from signed text without saying so** (§8 question 2).
- P12 says "After a money-back refund, the account gets no second one for 12 months" (cloud design `:1096-1097`).
  The terms add "Every condition is in this paragraph" (`site/terms.html:97`).
- Honouring a second request by hand is a one-off exception to a signed decision. Quinn should see it framed that way.
- *Fix:* "*Recommendation:* make a standing exception to P12 until the offer can tell: honour a second request by hand,
  because the screen promised it. Settle the lasting fix (an account-aware offer, or the limit in the catalog's words,
  D13) in the v0.5.0 billing lane."

**M8. The `membership.rs` tests set process-global state without saying they serialise** (§4, `app/tests/membership.rs`).
- `cloud_config` refuses an `api_base` whose host differs from `api_base()` (`account.rs:869-874`). So every test
  against a `127.0.0.1:0` server must set `KNOWLU_API_BASE`, which is process-global.
- *Fix:* "every test that sets `KNOWLU_API_BASE` does it through an `ApiBase`-style guard while holding the file's
  `CREDMAN_LOCK`, as `app/tests/account.rs:720-745` does".

## For the re-review

Check that I1 to I3 and M1 to M8 are closed, and that the new tick (I2) and the module-level wait (I3) appear in §3,
§4, §5 and §6's file lists. R3, R4, R6 and R9's design passed and are not reopened.
