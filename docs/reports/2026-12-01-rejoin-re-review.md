PASS

# Re-review: the way back after a membership ends (design note r2)

Round 2 of 2, spec/plan mode, and the last. Document: `docs/specs/2026-12-01-rejoin-after-membership-ends-design.md`
(r2, uncommitted in the worktree `v042-rejoin-note`, cut from `origin/main` d550ea45). Round 1:
`docs/reports/2026-12-01-rejoin-review.md`. Reviewer: `reviewer` (Opus 5.5).

The dispatch asked for a "Re-review" section appended to round 1's report. This file is that section. The filing
rule gives each round its own file and never writes over an earlier report.

Verdict: **PASS.** Every Important finding from round 1 is closed, and so are all eight Minor ones and the five
cross-document items. The revision introduced four Minor findings (N1 to N4). None blocks execution. Each is a
wording or ledger fix that the plan file this note promises can carry. Quinn has four decisions, listed at the end.

## Round 1, finding by finding

| ID | Closed? | What I checked |
|---|---|---|
| I1 | Closed | The header and R10 say Contract on money and credentials. The queue is tied to an edit of `account.rs`, which R6 avoids. §6 holds a fidelity ledger over R1 to R11 and §3, and `contract-reviewer` reads both T1 and T2. The old question 1 is gone. The new question 1 (does calling the opener unchanged queue the item?) is a separate question resting on the roadmap's F-24 row (`roadmap:1195`, quoted correctly). A plan file in `docs/plans/` is still owed before dispatch. The note says so (header, line 7). |
| I2 | Closed | R2a adds the tick "I accept the terms", which gates both buttons, plus its own `open_policy` handler, two pins, §5 steps 3 and 5, and a line for C1's planner. The reason holds against the code: the `auto_renew` row carries `catalog.termsVersion` (`billing-checkout/handler.ts:349-355`). The handler at `settings.js:511-512` opens a policy only inside `#set-policy`, so R2a's own handler is needed. See N1 for one wording slip in the reason. |
| I3 | Closed | R8 keeps the opened-at time at module level, so it survives unmount (`settings.js:584-593` unmounts the sections, not the scripts), with the pin `the_wait_survives_leaving_settings`. R8's reason is narrowed to the life of the window, and a restart is left to G2. R11 and §6 put this section behind G2 and G7 in production. Question 2 states the risk if it ships first. |
| M1 | Closed | An error answers as it came. With no network it starts with `UNREACHABLE` (`account.rs:175, 1382`). With no session it reads "no session" (`privacy_token`, `:1508-1511`). The test `checkout_reports_a_failed_privacy_read_as_itself` has both cases. The author's choice not to use the sheet's no-connection line, which speaks of prices, is sound. |
| M2 | Closed | `session_ok` is decided by the step that failed. That is right because `fetch_entitlement_at` maps a transport failure with a bare `e.to_string()` (`:982`). On the token step, the `UNREACHABLE` clause comes through `refresh_within` → `post_json_within` (`:484`, `:202`). The Rust test and the JS pin are both listed. |
| M3 | Closed | R2 states the supersession of D9's sentence, on the 2026-11-30 ruling and the v0.4.0 cut list. §3 narrows the no-"Renews" pin to `settings.js` (`ui_settings.rs:107`). `membership_shows_no_price` reads only `settings.js` and `settings.css` (`ui_settings.rs:57`), so `rejoin.js` drawing "Renews yearly." leaves it green. |
| M4 | Closed | The source pin `membership_refresh_wires_the_slot` is added, and the full guard of mode, device and pause matches the tick (`scheduler.rs:1171`). `entitlement_state` takes `&ConsoleState` and `run_slot` takes an `AppHandle` (`:291`, `:719`), so the wrapper needs both, which a Tauri command can take. |
| M5 | Closed | §5 step 5 reads back `consents` (one `auto_renew` row, no `tos` or `privacy` row), and step 3 has the tick. |
| M6 | Closed | R1 and the pin name a `<ul class="st-rows st-slot" data-slot="rejoin">` directly after Membership's `<ul>`, inside `data-section="membership"`. That follows the `updates` and `report` hosts (`settings.js:126, 137`). |
| M7 | Closed | Question 3 frames the recommendation as a standing exception to P12, with the lasting fix in the v0.5.0 billing lane. |
| M8 | Closed | §4's preamble covers it: `ApiBase`-style guard under the cross-process `CREDMAN_LOCK`, included by `#[path]` (`app/tests/account.rs:199-204, 720-745`). T1 adds the file to `credman_lock.rs`'s header list. |

Cross-document items:

| Item | Closed? | What I checked |
|---|---|---|
| Three Contract pieces in v0.4.2's tag | Closed | Question 4 is in the guard's question-6 form, with a recommendation. R10's last bullet points to it. The roadmap cites are correct (`:651-652, 1202-1207`). See N3. |
| The refusal sentence after C1 | Closed | R7 and its pin take C1's sentence if C1 merges first. That agrees with C1's D9 (C1 note, lines 316-321) and its T1 and T5 rows (lines 349, 353). |
| `tos_version` in consent replies | Closed | §4's preamble has every consent reply carry both keys, as `consent_reply` does (`app/tests/account.rs:1572-1574`). C1's D8 and T1 take the other half (C1 note, lines 264-267, 445-447). |
| Shared documents | Closed | T3 names the edits to `app.md` and `HANDOFF.md` by the other lanes, and says whichever merges second rebases. |
| U4 | Closed | Marked settled. It cites B2's D2 and T4 and C1's D4 and D9, and question 1 cites them too. |

## What the revision introduced (all Minor)

**N1. R2a's reason says the `auto_renew` row is written on completing checkout, but it is written when the page
is made** (§2 R2a, first reason; §5 step 5).
- *Conflicts with:* `billing-checkout/handler.ts:349-355`. `recordConsent` runs before the Stripe session is
  created, whether or not the student pays.
- *Consequence:* the decision still stands, and the early write makes the tick more needed, not less. But §5
  step 5's "gains exactly one row" holds only if step 4 opens exactly one page. An abandoned page, or a press
  repeated after the two-minute wait, adds a row the step does not expect, and the person running the proof reads
  it as a defect.
- *Fix:* "Starting a checkout writes an `auto_renew` consent row…". In step 5: "one `auto_renew` row per page
  opened in step 4 (one, as written)".

**N2. The line cites into the guard note no longer match it** (§2 R4's last-but-two row, R11, §4's "Relied on").
- *Conflicts with:* the guard note as it now stands (worktree `v042-guard-note`, 863 lines):
  - §6 item 4 is at `:517-519` (cited `:515-517`);
  - §10's "does not touch these files" is at `:738-739` (cited `:719-721`, which is the end of its U table);
  - `an_ended_subscription_does_not_overwrite_a_live_one` is at `:618` and
    `an_ended_incomplete_or_paused_subscription_at_stripe_is_not_refused` at `:650` (cited `:604, 636`, and in the
    other order).
- *Consequence:* the implementer or a later reviewer opens the wrong lines. The content cited is still there.
- *Fix:* cite the guard note by heading and test name, or refresh the numbers when the guard note merges.

**N3. Question 4 says this item "shares no source file with B2 or C1", but C1 edits this item's files in one
order** (§8 question 4; R10's last bullet).
- *Conflicts with:* the C1 note's T1 and T5 (lines 349, 353) and R7's own second bullet. If this item merges
  first, C1 edits `app/tests/membership.rs` (the R7 pin and the consent replies) and R7's sentence in
  `app/src/membership.rs`. All three lanes also edit `docs/reference/app.md` and `HANDOFF.md` (T3).
- *Consequence:* Quinn decides the three-piece question believing the pieces are independent, when one order
  couples them. The coupling is small: one sentence, one pin, the test fixtures. It still belongs in the
  question.
- *Fix:* "It shares no contract-list file with B2 or C1. If it merges first, C1's T1 and T5 edit its sentence,
  its pin and its consent replies (C1's D8, D9); if second, it carries C1's sentence itself (R7)."

**N4. The fidelity ledger leaves four tests and one §3 line unmapped** (§6, the fidelity ledger).
- *Conflicts with:* `CLAUDE.md`, "Contract": a plan with a fidelity ledger, in which every requirement maps to a
  task and a test.
  - §4 lists four tests that appear in no ledger row:
    - `checkout_sends_the_offer_shown_and_opens_one_page` (R6, R8);
    - `a_refusal_is_the_servers_sentence` (R8);
    - `refresh_writes_the_cache_and_a_failure_leaves_it_as_it_was` (R6, R9);
    - `the_row_says_how_to_cancel` (R2).
  - §3's line "the commands write only `entitlement.json` and `privacy.json` in the profile's app-data folder,
    never the vault" has no row.
- *Consequence:* the plan copies the ledger, and a task can drop a test that no row asks for.
- *Fix:* add the four tests to their rows. Add a row for the app-data-only line, proved by
  `refresh_writes_the_cache_and_a_failure_leaves_it_as_it_was` and by the reviewer reading that `membership.rs`
  calls no vault write.

## Checked and found sound in the revision

- R7's claim that a fresh read never answers `Unknown`: `read_privacy` builds the cache with the vault's own
  `account_id`, and `privacy_gate` filters on it (`account.rs:1526, 1489`).
- R7's claim that `Accepted` makes the retry a silent 200: `recordLaterPrivacy` returns 200 for an equal or older
  version (`account/handler.ts:321`).
- R9's guard is the tick's three checks (`scheduler.rs:1171`). `run_slot_with` writes "refused" on mode or device
  (`:775-780`) and returns the last summary while a slot runs (`:781-786`).
- Two more claims hold against the code. The two-minute wait matches the sheet's 40 tries of 3 seconds
  (`account.js:218`). The wizard's lede and its waiting and active lines are word for word (`wizard.js:33,
  223-224`).
- Adding `rejoin.js` breaks none of the existing UI pins:
  - `ui_shell.rs:451-463` needs each placeholder listed once and in order, not an exhaustive list;
  - `ui_cross.rs::the_settings_rows_all_render` and `every_expected_start_control_is_marked` enumerate a minimum,
    not every row;
  - `ui_plans.rs:143-150` scans for a literal dollar amount, which `rejoin.js` never writes.
- Disjoint files: T1 and T2 share none. No file overlaps with B2. Open folder (F-24) shares `settings.js` and the
  console `generate_handler!` list, and §6 names that. No contract-list file, vault byte format, frozen reference
  or migration is touched.
- Agent labels: every task carries one, at `CLAUDE.md`'s table, and planner is Opus 5.5 at xhigh per the 12-01
  ruling. No task carries pre-written code.
- No single-user assumption: each command reads its own profile's `config/cloud.yaml` and session target, and
  never `PENDING_TARGET`.

## For Quinn

1. **Does calling `account.rs`'s browser opener, unchanged, queue this item behind B2 and C1?**
   *Recommendation: no queue.* The opener is called as it is, for a web address its comment already names. Neither
   B2 nor C1 edits it. The roadmap's queue exists because B2 and C1 edit the same file, and this item edits
   nothing in that file.
2. **Ship this section only after the guard's G2 and G7 are in production?** *Recommendation: yes.* R8's wait does
   not survive an app restart. The by-hand repair for a row left `canceled` over a live subscription has never been
   run. If the guard deploys as its question 6 recommends, the order costs nothing.
3. **A second yearly money-back inside 12 months.** *Recommendation: a standing exception to P12, honoured by hand,
   until the offer can tell.* The screen promises the guarantee "on each yearly charge" to every account. There
   are no outside customers yet, so the exception costs nothing today. The lasting fix belongs to the v0.5.0
   billing lane.
4. **Three Contract pieces in v0.4.2's tag (B2, C1, this item).** *Recommendation: let the 2026-11-30 ruling
   override the roadmap's two-piece limit, with C1's fallback.* This item rides v0.4.2 if it is ready and the guard
   is in production when B2 is. Otherwise it takes the next tag. It shares no contract-list file with B2 or C1 and
   has its own `contract-reviewer` reads and its own proof. N3's coupling is one sentence, one pin and one test
   fixture, which C1's plan already carries. If C1's 14-day email wait makes v0.4.2 too late for "first", the
   other order (this item in a tag ahead of B2 and C1) is yours to choose.
