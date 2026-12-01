PASS

# Re-review (round 2, the last): v0.4.2 billing log path (S1 finding 9)

- Branch `fix/v042-billing-log-path`; diff `git diff origin/main...HEAD` (origin/main a0fd918a), commits
  50e83e07, 5b225596 (the fixes), 2fcd2e5e (the round-1 reports).
- This round's report is its own file: the round-1 files
  (`2026-12-01-v042-billing-log-path-review.md`, `2026-12-01-v042-billing-log-path-leak-audit.md`) are
  committed and are not edited.
- No contract-list file is touched. Everything is under `cloud/supabase/functions/` or `docs/reports/`.
  `git ls-files --eol` gives LF for all 11 files. `git diff --check` is clean. No engine, app,
  workflow, migration or site file changed.

## Round-1 findings

### M1 (minor): closed

`handler_test.ts:348` `the_moves_missing_item_id_keeps_its_fixed_words_in_the_log` is the test the
finding asked for, as worded:
- `onOld(1, 12)`, with `items.data[0].id` deleted and the price kept.
- The `MOVE10()` catalog.
- It asserts `{ reminded: 0, moved: 0, failed: 1 }`, the log
  `["billing-jobs: acc-1: the subscription has no item id"]`, and `seen.posts == []`.

The fixer says that turning `handler.ts:168` back into `throw new Error(...)` makes the test fail with
`billing-jobs: acc-1: Error`. That matches the code: `MoveRefused` has no `name` override, so the
fallback branch would log `Error`. `handler.ts` is byte-identical to 50e83e07, and 5b225596 does not
touch it.

### I1 (important): closed

`_shared/http.ts:69` now reads `console.error("unhandled:", e instanceof Error ? e.name : typeof e);`.
- The responses are unchanged. A thrown `Response` is still returned as it is, and anything else is
  still `fail(500, "internal error")`.
- `http_test.ts:65` passes an invented `TypeError` whose message holds a PostgREST URL with an `evt_`
  id. It asserts the status 500, the body `{ error: "internal error" }`, the log
  `["unhandled: TypeError"]`, and that the log contains neither `evt_` nor `://`.
- So all three leak routes the audit named now log only a class name: a webhook `seenEvent` network
  error, a checkout price-read network error, and a non-JSON Stripe reply's `SyntaxError`.
- No test anywhere asserted the old `unhandled: <message>` form. A grep for `unhandled:` finds only the
  new line and its test, so nothing else depended on it.

## Did the fixes break anything?

I found nothing new.
- `asResponse` is a leaf. Its callers are the `index.ts` catches, plus the handler-level catches in
  `account/handler.ts`, `mail/handler.ts`, `mail-pull/handler.ts` and `mail-resolve/handler.ts`. Each
  one only returns its result, and none reads the log.
- A thrown non-`Error` value now logs its `typeof`, such as `string`. Before, it logged `String(e)`.
  That also removes the one case where `String(e)` itself could throw (an object with no prototype).

## Gates

I did not run the deno suite. This role's Bash is limited to `git diff`, `log` and `show`, so the
totals below are the fixer's report, not my own run:
- `deno test`: 1688 passed (588 steps), 0 failed. That is round 1's 1686, which the round-1 reviewer
  did run, plus the two new tests.
- `deno check` exits 0. `deno lint` exits 0 on 211 files.

CI's `cloud` job runs the same commands on the PR, and that run is the gate to rely on.

## Still open

Nothing important. Two items carried over, neither blocking:
- **The commit message of 50e83e07** says "Tests first: 6 new", but only four of those tests failed
  first. 5b225596's message is accurate. The PR description should say "4 red-first, 2 guards" rather
  than repeat the 50e83e07 line.
- **The audit's privacy-page side note.** The page has no sentence on server function logs. This
  diff adds no data class, so it is not part of this PR.

## For the controller and Quinn

1. **The scope went past the brief.** 5b225596 changes the shared `asResponse`, which every function
   uses, not only the billing ones. Recommendation: keep it. The same hole exists in every function,
   and the alternative is four copies of a billing-only catch.
2. **Staging deploy list.** The new `asResponse` line runs only where a function calls it. These 16
   functions call it and need a redeploy: `account`, `billing-checkout`, `billing-jobs`,
   `billing-portal`, `entitlement`, `issues`, `mail`, `mail-canary`, `mail-inbound`, `mail-process`,
   `mail-pull`, `mail-resolve`, `stripe-webhook`, `sync-pull`, `sync-push` and `telemetry`. The
   `stripePostFrom` line change is already covered by `billing-jobs`, `billing-checkout` and
   `billing-portal`.
   Recommendation: deploy all 16 to staging from this branch in one pass, then read one forced 500's
   log line before production. The deploy is the controller's job; production is Quinn's.
3. **Debugging cost.** An unexpected 500 now logs only its class name, such as `unhandled: TypeError`.
   Finding the cause means reproducing the failure. Recommendation: accept this, because it is what
   finding 9 asks for. If it hurts later, add a fixed-word context label at each call site, never the
   message.
4. **Privacy page.** It has no line about server function logs. Recommendation: Quinn decides whether
   to add one, and if so it goes in its own Contract-size PR under the `PRIVACY_VERSION` rule. It does
   not block this PR.
5. **Contract-list or Rust follow-up:** none needed.
