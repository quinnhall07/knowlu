# The second-subscription guard: the re-review, and what followed it, 2026-12-02

Branch `feat/v042-guard`. Round 1 is `docs/reports/2026-12-02-guard-code-review.md`. Both re-reviews returned PASS.
Filed by the main session as returned; local folder paths were made repository-relative.

## The controller's record

The re-reviews left four things to the main session. Each is recorded here and in the PR.

1. **Stop condition 1 and one test.** `no_list_for_a_customer_made_and_stored_by_this_request`
   (`cloud/supabase/functions/billing-checkout/handler_test.ts`, commit `945afa10`) passed before G2 existed, by
   construction: it asserts that a call is *not* made. T3's builder went on instead of stopping. The main session
   waives stop 1 for this one test. The mutation it catches: a G2 that also lists the customer this request has just
   made, which adds `subscriptions:cus_new` to the calls and turns the 200 into a 409.
2. **T1's first red run** was a compile failure (the modules did not exist yet), which is not a behavioural reason.
   The builder then broke the code six ways and saw one test fail each time; that stands as the proof.
3. **A commit trailer.** T2b's commit `a39af924` says it was co-authored by Claude Fable 5.2. T2b was built by
   `cloud-engineer` on Opus 5.5 at high, as the plan assigns; the workflow dispatched it with that model. The trailer
   came from the dispatch text, which gave every builder the main session's own attribution line. History is not
   rewritten. Later dispatches tell each builder to use its own line.
4. **Two items the contract re-review found new** (a missing test for a definite refusal of the re-read; a
   subscription carrying the mark counted as live). Both were closed test-first by `cloud-engineer` (`7ed92508`,
   `548285bc`), then T4 wrote the README's Billing section (`2b02f958`), and `reviewer` read those new commits once:
   PASS with two Minor findings (N1, N2), fixed in `6150560b` and `8cfa4249`, re-checked PASS. That read and its
   re-check are the last two sections below.

---

## reviewer, re-review

PASS

# Second-round check of feat/v042-guard (diff origin/main...HEAD)

The diff touches no contract-list file. The 12 changed files are all under `cloud/supabase/functions/{stripe-webhook,billing-checkout}/` or `docs/`. Since round 1, two commits were added: 3f1ad98e and a7ddc5d8.

## Round-1 findings

**M1: closed (3f1ad98e).**
- What changed in `cloud/supabase/functions/stripe-webhook/handler.ts`:
  - `guardAndRow` now returns `live`: the ids a whole list showed as not ended (line 625). It is `null` on every path where the list did not run, was refused, or was not whole (`unlisted`).
  - On `checkout.session.completed` (lines 466-483), the handler reads the subscription again with `deps.fetchSubscription` before any send. It does this when the subscription is not already a duplicate and a whole list does not show it live.
  - If the second read carries the mark or has ended, the duplicate gets no confirmation. A network, 5xx or 429 failure answers 502 before any send or record. A definite 4xx logs one line and confirms as before.
- This closes the race in the failure scenario.
- The new test `a_duplicate_cancelled_by_a_concurrent_run_gets_no_confirmation` covers three cases: the race, a transient failure on the second read, and list lag (M9's known limit still confirms). No earlier assertion changed.
- Side effects checked:
  - The extra read can only turn the result into `duplicate`, never out of it.
  - `confirmSubscription` already refused to confirm a subscription that is not trialing or active. So an ended or not-started subscription that now hits the extra read loses nothing it would have received before.
  - The new 502 comes after the row write and the guard, on the same path as the existing guard-transient 502. A redelivery reruns the same idempotent steps.
  - The log line carries the event type and the status (or "network") only: no id, no address, no error text.

**M2: closed (a7ddc5d8).** The comment in `guard.ts` `settle` (lines 313-315) now matches the code: `paymentsOf` reads every invoice first, then `refundPayment` reads each payment's remainder just before its own refund. Only the comment changed.

**M3: open, record only.** Commit a39af924's trailer says Fable, but the plan assigns T2b to cloud-engineer on Opus. The builder reports that its own dispatch told it to stamp Fable, which is a plausible cause. Recommendation: leave history alone. The controller should say in the PR body who built T2b and on which model, and fix the dispatch template's trailer line.

**M4: open, record only.** The PR body needs to record two things:
- T1's red run was a compile failure plus six mutation runs.
- T3's negative test `no_list_for_a_customer_made_and_stored_by_this_request` is ratified. It would fail under a G2 that also lists the customer this request just made.

No code change is needed.

## Did the fixes break anything?

No. Neither fix changes the single-user assumptions, frozen references, engine invariants, app invariants or migrations. The new code adds no secrets, ids or student content to logs. The builder reports `deno check` 0, `deno lint` 0, and `deno test` 1787 passed, 0 failed. Per the dispatch, I did not re-run them.

---

## contract-reviewer, re-review

PASS

# Re-check (round 2): feat/v042-guard, contract-reviewer

Base `origin/main` (dc1e349b), head `a7ddc5d8`, worktree ``. I read `git diff origin/main...HEAD`, `git show 3f1ad98e`, `git show a7ddc5d8`, and the surrounding code in `handler.ts` and `guard.ts`. I ran no build and no tests; I rely on the gate output the implementer supplied (`deno check` 0, `deno lint` 0, `deno test` 1787 passed, 0 failed).

## My round 1 findings

| id | status | evidence |
|---|---|---|
| M1 (T3's negative test passes before G2 by construction; stop 1 not waived on the record) | **Still open, Minor, a record only.** | Neither fix commit touches `billing-checkout/`. The branch has no R1 code-review report in `docs/reports/`; the only new report is `2026-12-02-guard-g0-sandbox-read.md`. The owners agree it stays with the controller. |
| M2 (T2b commit a39af924's trailer names Fable 5.2) | **Still open, Minor, a record only.** | The trailer is unchanged, which is correct because history is not to be rewritten. The builder suggests a likely cause: the dispatch's attribution line named the session's model. It cannot confirm which model built T2b, and nothing on the branch states it yet. The two fix commits name Opus 5.5. |

Neither blocks the merge. Both have to be written into the PR body and the R1 report before the PR is called ready.

## What the fixes could have broken

**3f1ad98e (review M1, the re-read before a checkout confirmation)**, `cloud/supabase/functions/stripe-webhook/handler.ts:464-483`, `:527-531`, `:554`, `:625`.
- **Order (G8):** row, then guard, then re-read, then mail, then record. The 502 on a transient re-read comes before any send and records nothing, so Stripe redelivers. A guard that has already acted is idempotent on redelivery, through the mark and the refund key on the remainder. This is the same exposure as the existing `GuardTransient` 502.
- **Transient or definite:** the handler counts "network", 5xx and 429 as transient and any other 4xx as definite. That is the same split as `guard.ts` `classify()`/`definiteStatus()`. A 2xx whose body is not a subscription lands on the transient side, as in `classify()`. A 404 comes back as `null`, so nothing is logged and the confirmation goes, as before.
- **Scope:** `live` is `null` whenever the guard returns `unlisted`, which covers another customer, a refused list and a list that is not whole. In those cases there is no extra call and nothing changes. `live` is read only on `checkout.session.completed`. The ended-on-re-read rule cannot newly suppress a confirmation that was due, because `confirmSubscription` already required the event-time read to be `trialing` or `active`.
- **Log line:** `stripe-webhook: checkout.session.completed: the guard could not re-read (<status>)` names only the type and the status (G10).
- **Tests:** one new test with three blocks, all assertions added and none weakened. List lag still confirms, which keeps M9's known limit.
- No byte-format, journal, credential, sync or Rust surface is touched. The branch is cloud TS and docs only.

**a7ddc5d8 (review M2, a comment only)**, `guard.ts:313-315`. I checked the comment against `paymentsOf` → `refundPayment` → `remainderOf`. Every invoice and invoice-payment is read first. Each payment's remainder is read just before its own refund. A definite refusal of a later payment's read throws `Stop` out of `settle`, and `runGuard` returns `left` with the earlier refund kept. The comment is accurate, and the commit changes no behaviour.

**Merge:** `git merge-tree --write-tree origin/main HEAD` is clean. Main moved from 27c9882c to dc1e349b with docs only, and nothing under `cloud/`.

## New in this round (Minor, not blocking)

1. **`cloud/supabase/functions/stripe-webhook/handler.ts:478`: the definite branch of the re-read is untested.** Failing input: change the condition so that a 403 also answers 502, or drop the log line on a 4xx. The suite still passes, because only the 503 case is pinned (`handler_test.ts:2652-2661`). Recommendation: add a 403 block that asserts 200, `confirmed: true`, one mail, the record, and the single `(403)` line.
2. **`cloud/supabase/functions/stripe-webhook/handler.ts:625`: `live` counts a listed subscription that already carries the mark.** Failing input: run X has refunded and marked B but not yet cancelled it when run Y, on B's checkout, lists. Y's `runGuard` stops before settling B because its re-read of A gets a definite 403 (`kind: left`). B is then neither in `settled` nor missing from `live`, so Y sends no re-read and B is confirmed. X's cancel then sends B's duplicate notice. Recommendation: build `live` from items that are not ended and not marked (`&& !carriesMark(s.subscription)`), so a marked item takes the re-read path the fix already has. Otherwise, record this window beside M9's limit.

## Nothing found

Nothing Critical or Important. No assertion was weakened, no `#[ignore]` touched and no fixture bytes changed. No credential shape or vault contract is involved.

---

## reviewer, the commits after the re-review (`a7ddc5d8..2b02f958`)

PASS

# Review: feat/v042-guard, a7ddc5d8..HEAD (7ed92508, 548285bc, 2b02f958)

Scope: only the new commits. These are the two R2 re-check items in `stripe-webhook` (`handler.ts` +5 −2, `handler_test.ts` +42) and the README Billing section (plan 4.6, +83 −16). The work is uncommitted-clean, and `git diff --check` is clean. The README has 0 CRs.

## Item 1: pin the confirmation after a definite refusal of the re-read (7ed92508)
- **Change:** test only. The fourth block of `a_duplicate_cancelled_by_a_concurrent_run_gets_no_confirmation` (handler_test.ts:2662-2673) queues the 403 inside the list hook, so it applies to the checkout's re-read (handler.ts:474) and not to the first read of B.
- **What happens on the path:** A is the only one counted, so the guard does nothing. B is not in `live`, so it is re-read. The re-read returns 403, which logs one line, and `again` is null. `duplicate` stays false and the confirmation goes.
- **Fails without its change:** yes, by reasoning, and consistent with both mutations the authors report.
  - Mutation A, 502 on every failure: the status assert fails.
  - Mutation B, the log line only on the 502 path: the log assert fails.
- **Logs:** the asserted line names only the event type and the status.

## Item 2: a marked subscription is not counted as live (548285bc)
- **Change:** `live` now also leaves out subscriptions that carry the mark (handler.ts:626-628). `live` is read in exactly one place, the checkout re-read condition at handler.ts:471.
- **Behaviour change, and its only effect:** a checkout whose subscription the whole list shows as marked now reads it again before any send. Nothing else is affected:
  - `kept`, `settled`, `runGuard`, the row writes and every other event type are unchanged.
  - The extra step is a read, and nothing in the change refunds, marks, cancels or creates a charge.
  - The one new outcome is a 502 when that re-read fails transiently. Before, that case sent a confirmation. That is the intended direction.
- **Fails without its change:** yes.
  - Without the filter, B is in `live`, so it is not re-read. `duplicate` is `marked` (false at the first read) or `settled.has` (false, because the guard stopped on A's 403). The result is `confirmed: true`, which matches the reported failure at :2708. The "B fetched twice" assert would also fail.
  - With the change, B is re-read, the re-read carries the mark, and no mail goes.
- **Other assertions:** the test also checks that this run makes no refund, mark or cancel, that B stays active, and the exact LEFT line with `assertCleanLines`.
- **Doc comment:** the `GuardSeen` comment matches the code.
- **Gate:** I ran the stripe-webhook folder with the repo config: 120 passed, 0 failed.

## Logs
- The new commits add no log line to the code.
- The test lines name only the event type, the account id (`acc-1`), a reason and a status: no Stripe id, request path or address.

## README Billing (2b02f958), checked against the code
| README claim | Checked against | Result |
|---|---|---|
| The 409 covers a live subscription in the row or on the Stripe list. A refused or partial list is a 502. Only a stored customer is asked, whatever account id its subscriptions carry. | billing-checkout/handler.ts:93-113, 381-383 | Matches |
| G3: a customer is stored only where the account holds none, and the losing request reads it back, lists and expires its pages | billing-checkout/handler.ts:410-422 | Matches |
| The guard runs on subscription events, checkout and invoice failed, but not the reminder | handler.ts:377, 392 | Matches |
| Earliest by `created`, a tie goes to the smaller id | guard.ts:187-191 | Matches |
| It acts only when the kept one is clear, on the list and again on its own read | guard.ts:364-373 | Matches |
| The refund's key is the payment and the remainder | guard.ts:194-196 | Matches |
| `nothing_charged` / `refunded` / `held` | guard.ts:321 | Matches |
| A refused refund or mark does not stop the cancel | guard.ts:323-331 | Matches |
| The cancel uses `invoice_now=false&prorate=false` | guard_stripe.ts:172 | Matches |
| The row is written from the kept one's read, stamped with the function's own clock and never earlier than the row's stamp | handler.ts:577-585, 657-661 | Matches |
| A marked subscription never writes the row, and an ended event does not write over a live one | handler.ts:578, 670-674 | Matches |
| Three emails, and the notice text has no "in full" and has the mistake line | handler.ts:248, 284 | Matches |
| The six LEFT reasons | guard.ts:54-61 | Match verbatim |
| The refund, mark, cancelled and 502 lines | handler.ts:460, 477, 638-644 | Match |
| "Key in use" counts as transient | guard.ts:133 | Matches |

The one inaccurate sentence is in N2.

## Findings
**N1 (minor).** handler.ts:471-482. When the re-read of a subscription the whole list already showed marked is refused (403) or returns 404, the confirmation goes. The list's evidence that it is a duplicate is thrown away. Fix: keep the list's marked ids in `GuardSeen` and fall back to them when the re-read returns nothing, plus one fail-first test. The full scenario and fix are in the findings.

**N2 (minor).** README.md:206-207. "A definite refusal of a read leaves every subscription as it is" overstates it: a refund, or an earlier duplicate's refund, mark and cancel, already made before the refusal stays. Fix: reword the sentence and add "read the charges first" to by-hand item 3.

Neither finding blocks.

---

## reviewer, its re-check (`..8cfa4249`)

PASS

# Re-check of the guard follow-up commits (feat/v042-guard, a7ddc5d8..HEAD)

Worktree:  I read commits 6150560b (N1) and 8cfa4249 (N2). The other three commits in the range were covered in the earlier round. The dispatch named no report path, so this message is the report.

## N1: closed (6150560b)
- **Type:** `GuardSeen` has a new field, `markedOnList: Set<string> | null`.
  - `unlisted` sets it to null (handler.ts:561), so it is null on both paths that return `unlisted`: the other-customer path and the not-whole list.
  - After a whole list it is filled from the marked subscriptions (handler.ts:635).
  - Every place that builds a `GuardSeen` now has to set it, so the type check enforces this.
- **Fallback:** the re-read now ends at handler.ts:483-485. A refused re-read or a 404 uses the mark the list showed. A re-read that succeeds still decides on its own result, as before. A failure that may clear still returns 502 before this line (handler.ts:478-480).
- **Test:** the new test is the R2 item 2 setup with `fetch sub_B` refused (403). It asserts:
  - status 200 and `{ ok: true, confirmed: false }`;
  - no mail, and `recorded == ["evt_checkout_1"]`;
  - no refund, mark or cancel in this run;
  - the two log lines in order: the 403 "left as they are" line, then the "could not re-read (403)" line.
  
  The owner reports the test failed with `confirmed: true` before the fix.
- **What I checked could break:**
  - A subscription the list did not show at all (list lag, then a 404) is not in `markedOnList`, so it still gets the confirmation. That is the same as before and is the known M9 limit.
  - A subscription that is marked and also ended is in `markedOnList`. That is correct: it gets no confirmation either way.
  - Nothing else reads `live` or `settled` differently.

## N2: closed (8cfa4249)
- **Failures (README.md:206-210):** the sentence now says the guard stops at a refused read, that what it already did stays, and that Stripe should be read back before refunding by hand. This matches guard.ts: a later payment read that is refused keeps the earlier refund, and a refused re-read comes back as `kind: "left"` with the duplicates already settled.
- **By-hand item 3 (README.md:266-267):** it now says a refund may already have been made after a "left as they are" line, and to read the duplicate's charges first.
- **Mail bullet (README.md:203-204):** the owner added one sentence I did not ask for. I checked it against handler.ts:482-485 and it is accurate: if the re-read is refused or finds nothing, a mark the list showed still means no confirmation. I see no reason to revert it.

## Other checks
- No contract-list files, fixtures, engine code, migrations or workflows were touched.
- The tests and logs contain no secrets and no student content. Log lines carry statuses only.
- The owner reports a clean worktree and a green gate: deno check, lint and fmt clean, and 1789 tests passed with 0 failed. I did not run it, because my role allows only git reads.

## Findings
None.
