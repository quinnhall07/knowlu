PASS WITH FIXES

# v0.4.1 pricing lane: final delta review, re-review 1

Reviewer, 2026-11-30. Branch `feat/v0.4.1-pricing`, head `19ecbc6e` plus the uncommitted fix round (`git diff`, seven
files). First report: `docs/reports/2026-11-30-v041-delta-review.md`. This is the one re-review the workflow allows;
what is open below goes to Quinn, not to a third round.

`git diff --stat` holds seven documentation files and no code, no contract-list file, no fixture. `git diff --check` is
clean, and all seven files are `i/lf w/lf`. No deno run was needed.

Counts: every first-round finding is closed. **0 Critical, 0 Important, 5 new Minor**, two of them about the new refund
procedure, which handles money.

## First-round findings

| Finding | Status | Where |
|---|---|---|
| I1 (deploy `account`; "T0 to T5b") | Fixed | plan `:1015-1017`; `HANDOFF.md:73-75` names the four functions; `HANDOFF.md:45-48` separates the lane's `t05a`/`t05b` from the plan's T5b. See N5 for one qualifier. |
| I2 (refunds by hand) | Fixed | `cloud/supabase/README.md:190-199`; both HANDOFF lines point at it (`HANDOFF.md:85`, `:98`). See N1 and N2. |
| M1 (D11; terms promises with no code) | Fixed, with one gap | the D11 marker (pricing note `:514-516`) and the HANDOFF bullet `:99-102`. The shutdown paragraph is missing from HANDOFF (N4). |
| M2 (§8's "Still open"; items 11 and 12) | Fixed | pricing note `:1235-1237`; `HANDOFF.md:75-76` |
| M3 (D5's reason) | Fixed | pricing note `:222-223` |
| M4 (runbook; S1 report's D8) | Fixed | `docs/reference/price-change.md:215-216`; S1 report `:24-26` |
| M5 (a) header refresh list | Fixed | `HANDOFF.md:10-12` |
| M5 (b) "below" | Fixed | `HANDOFF.md:114` |
| M5 (c) "the site and the signed text" | Fixed | `HANDOFF.md:117` |
| M6 (rewordings of dated text) | Left by ruling; I agree | See below. |
| M7 (a) "by the main session" | Fixed | `cloud/supabase/README.md:19` |
| M7 (b) the runner's local path | Fixed | `HANDOFF.md:145` |
| The unmarked "Quinn's words" bullet | Fixed | cloud design `:1509-1512`; the marker is true (`VISION.md:153-156`, `CLAUDE.md:199`, and VISION's pilot and Launch lines no longer carry "discounted" or "$9.99") |

**M6.** I agree with the controller's ruling. The first report already called the three hunks cosmetic and offered
"leave it as is". Neither document is signed, and each rewording keeps its history in a dated parenthesis.

## What the fix round adds, read against the code

### The refund procedure (`cloud/supabase/README.md:190-199`)

These claims are true of the code on this head:
- "A refund in Stripe does not end a subscription", and no code turns a refund into a change of access. The webhook
  handles six types (`stripe-webhook/handler.ts:266-270`, `:289-294`). `charge.refunded` is answered 200 and dropped.
- "The webhook writes that row from the newest event of any of the account's subscriptions." The account id comes from
  the event's own metadata (`handler.ts:254-261`). `billing-checkout` puts it on every subscription it creates
  (`billing-checkout/handler.ts:211`). The stale guard compares the event's `created` with the row's `updated_at` and
  never compares subscription ids (`handler.ts:346-352`). `writeEntitlement` then writes the event's own subscription id
  and status (`:242-251`).
- So cancelling the duplicate sends `customer.subscription.deleted`, which writes `canceled` and the duplicate's id over
  the kept subscription's row.
- A metadata change to the kept subscription sends `customer.subscription.updated`. Its `data.object` carries the
  subscription's full metadata, `account_id` included. Its `created` is later than the delete's, so it is not stale, and
  it writes the kept subscription's id and live status.
- If Stripe delivers the two events out of order, the guard still ends on the newer one. The README says, correctly,
  that this step was read from the code and not run.

Safety: the procedure never leaves a refunded subscription billing. The cancel is a required step, and the read-back
from Stripe catches a cancel that did not take. Two gaps remain: N1 and N2.

### "`account` ... is deployed with them when it changes" (`README.md:189`)

This is true for this release: T1d changed `account/` (`5f58a6b7`). It is narrower than the code, though (N3).

### "Promises in the published terms that no code keeps" (`HANDOFF.md:99-102`)

- The bullet matches `site/terms.html:124`: email first, a refund counted by the day, 30 days kept for an export. The
  terms' own exception, "except where an account is doing active harm", is left out, which is an acceptable shortening.
- It matches `:101` ("while it is open the charge does not count as paid").
- "Never close someone's account with `DELETE /account`" is safe advice. In fact `DELETE /account` needs the holder's own
  session (`account/handler.ts:20`, `requireUser`), so the founder cannot reach someone else's account through it at all.
- It omits the shutdown paragraph (`:125`). See N4.

### T5b and step 12 (`HANDOFF.md:45-48`; plan `:1015-1017`)

- These agree with the plan's T5b, "only if T0 found an account that is not Quinn's" (`:237`, `:710`).
- They agree with step 12, "does not apply if T5b ran" (`:1055-1057`).
- The commit labels are true: `t05a` is `e1f1efa4`, the terms version; `t05b` is `3f7e028e`.
- Both statements are flat where the plan is conditional (N5).

### The design note's three markers and the S1 report's dated line

- All four are insert-only.
- The D5 marker is true (`account/stripe_delete.ts`; README `:170-174`).
- The §8 marker is true:
  - item 13 is answered;
  - item 10 is settled by the evidence it names (`site/privacy.html:78`, `:127` name Link);
  - items 11 and 12 are still open (`:1274-1280`).
- The S1 line is true: `dc31bf00` (D8's ruling) and `4cb82d9b` (T1c) are both dated 2026-11-27.
- The D11 marker's last sentence is true except for the shutdown paragraph (N4).

### Marker hygiene of the fix round

- Every hunk in the plan, the design note, the runbook, the S1 report and the signed cloud design inserts text only.
- The cloud design's hunk appends a marker after an unchanged "tag."
- The only rewordings are in HANDOFF and the cloud README. Both are living documents, and HANDOFF's header now lists its
  2026-11-30 edits.

## New findings (all Minor)

### N1. The refund procedure has no next step if the second read-back is still wrong

**Where:** `cloud/supabase/README.md:197-199`.

**What is wrong:** the procedure ends with "read back once more". It does not say what to do if the row still reads
`canceled`, and it does not warn against touching `account_id` when the metadata is edited. The Dashboard's metadata
editor shows that key beside the new one. An update event without it is dropped as "no account id on the event"
(`handler.ts:301-302`).

**Failure scenario:**
1. A student has two subscriptions. The founder refunds and cancels the duplicate, and the row turns `canceled`.
2. The founder edits the kept subscription's metadata and overwrites or deletes `account_id`. Or the unrun step fails for
   some other reason.
3. The second read-back still shows `canceled`. The procedure has nothing more to say.
4. The student keeps paying for the kept subscription with no access, and nobody is assigned to notice.

**Smallest fix:** add "Add a new key; never edit or remove `account_id`. If the row still reads `canceled`, stop: the
student is paying without access. Write to them that day, and take it to Quinn."

### N2. "Cancel immediately" is applied to every refund, but the terms end access only for some of them

**Where:** `cloud/supabase/README.md:191-192`; `site/terms.html:97-98`.

**What is wrong:**
- The procedure cites "the terms: access ends the day of the refund" for every refund. The terms say that only for the
  yearly money-back (`:97`) and for case (d) (`:98`).
- For case (b), the README itself keeps access through the kept subscription.
- For case (c), the first charge after a late reminder, the terms are silent. HANDOFF sends exactly that case here
  (`HANDOFF.md:97-98`).
- The procedure also picks the duplicate by the stored id. Which id is stored depends on which subscription sent the last
  event, not on which plan the student meant to buy. A student can hold one yearly and one 4-week subscription.

**Failure scenario, case (c):**
1. A student whose reminder came late asks for the first charge back under (c) and means to keep using Knowlu.
2. The procedure cancels the subscription at once, so access ends.
3. When the student subscribes again, the account already had a subscription, so there is no trial
   (`billing-checkout/handler.ts:309`, `:313`). They are charged in full the same day.

**Failure scenario, duplicate:** the stored id is the 4-week subscription. The founder cancels the yearly one the student
meant to keep.

**Smallest fix:**
- Scope the parenthetical: "(the money-back and (d) end access that day; (a) and (b) leave nothing to keep)".
- For (c), ask the student whether to keep the subscription.
- For a duplicate, keep the one the student chooses. The metadata step restores the row either way.

This is Quinn's call (below).

### N3. `account` shares `_shared` modules with the billing functions

**Where:** `cloud/supabase/README.md:189`.

**What is wrong:** `account` imports `_shared/stripe.ts` (`STRIPE_API_VERSION`, `stripeGetFrom`, `stripePostFrom`) and
`_shared/http.ts`, as the billing functions do (`account/stripe_delete.ts:28-29`, `account/handler.ts:21-22`). "When it
changes" reads as "when `account/` changes".

**Failure scenario:** a later pin bump of `STRIPE_API_VERSION` deploys the three billing functions. `account` keeps the
old pin and reads the list responses of another API version.

**Smallest fix:** "when it, or a `_shared` module it imports, changes".

### N4. The D11 marker says HANDOFF covers the shutdown paragraph; it does not

**Where:** pricing note `:514-516`; `HANDOFF.md:99-102`; `site/terms.html:125`.

**What is wrong:** the marker says "`HANDOFF.md` says how each is kept", and it lists the shutdown paragraph. A grep of
HANDOFF finds no shutdown line. Its bullet covers only Knowlu closing one account and a disputed charge. The terms
promise 30 days' notice and a refund by the day if Knowlu closes down.

**Failure scenario:** a wind-down follows HANDOFF and finds no 30-day notice step.

**Smallest fix:** add to the HANDOFF bullet: "and if Knowlu closes down, at least 30 days' notice by email and the unused
part refunded by the day (`site/terms.html`, *If Knowlu closes down*)".

### N5. "T5b is not needed" is stated flatly; plan step 7 can still require it

**Where:** `HANDOFF.md:47-48`; plan `:1016-1017`; against plan `:1005-1006`.

**What is wrong:** both lines say T5b is not needed and step 12 applies. Step 7's re-count says "A new account that is not
Quinn's makes T5b required". The plan's step 7 still governs, so the risk is small.

**Failure scenario:** a tester signs up before step 7. A reader of HANDOFF skips T5b and runs step 12 on Quinn's accounts
alone.

**Smallest fix:** append "unless step 7's re-count finds one" to both.

## For Quinn

1. **N2, refunds under case (c).** The terms do not say that access ends.
   - *Recommend:* cancel at once only for a money-back refund, a (d) refund, or a charge under (a) or (b).
   - For (c), ask the student whether to keep the subscription, and keep it if they want to.
   - For a duplicate, keep the plan the student chooses.
2. **N1.** *Recommend:* add the stop line now. A paying student without access must be noticed the same day.
3. **N3, N4 and N5** are one-line wording fixes, recommended before the PR body is written. None of them holds the tag.
