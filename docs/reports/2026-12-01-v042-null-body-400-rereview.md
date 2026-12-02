PASS

# Re-review, round 2: null-body 400 fix (fix/v042-null-body-400)

Diff: `git diff origin/main...HEAD`. Round 1 is `docs/reports/2026-12-01-v042-null-body-400-review.md`.
The only code change since round 1 is `247f03a3`. No contract-list file is touched.

## Round 1 finding

**M1 is closed.**

- `cloud/supabase/functions/_shared/http.ts:68-78`: `readJsonObject` now takes an optional
  `message`, and its default is still "body must be a JSON object".
- `issues/handler.ts:6,42,44`: the handler passes `NO_SENTENCE`, the same constant its empty-text
  check uses.
- `billing-checkout/handler.ts:272-284`: the handler passes `unknownPlan`, the same string its plan
  check uses.

I traced what each body used to get on origin/main:

- Issues: for `[]`, a string, a number or `true`, `b.body` is `undefined`. `String("")` is empty,
  so the route answered `NO_SENTENCE` with 400. The branch gives the same answer.
- Billing-checkout: for `[]` or a scalar, `body.plan` is `undefined`. That is not retired and not
  in `PLANS`, so the route answered "unknown plan; use yearly or four_weekly" with 400. The branch
  gives the same answer.
- `null` used to answer 500 on both routes. It now answers the route's own 400 sentence.

The retired-plan 409 still runs after the object check. Only an object body could reach it before,
so its order is unchanged.

The three tests now expect the route's own sentence:

- `http_test.ts:69-79`
- `issues/handler_test.ts:91-110`
- `billing-checkout/handler_test.ts:238-262`

Billing-checkout still asserts that no account read, customer, consent row or session happens for
these bodies. No valid object body changes its answer.

Telemetry keeps the shared "body must be a JSON object" text, and it now refuses arrays and scalars
with 400. Round 1 recommended accepting this. The fixer kept it and gave the reason in the commit
message. I agree: `{}` is a valid telemetry body, so the route has no whole-body sentence of its own.

## Nothing new

- `readJsonObject` has three callers: telemetry, issues and billing-checkout. Telemetry uses the
  default text.
- The events, judge-rules and gmail-read changes (`?? {}`) passed round 1 and have not changed
  since.
- `git diff --check` is clean. The touched files and the round 1 report are LF.
- No secrets, student content, migrations, RLS, webhooks or privacy data classes are touched.
- The fixer's gates: `deno check`, `deno lint` and `deno test` (1714 passed, 0 failed). I did not
  re-run them, because this role does not run builds.

## Still open

- No live proof yet. Nothing is deployed. **Recommendation:** after deploy, the controller sends a
  signed-in staging POST with the JSON body `null` to each of the six changed functions: telemetry,
  issues, billing-checkout, events, judge-rules and gmail-read. Confirm 400 for the first five and
  the empty-body behaviour for gmail-read.
- Telemetry's new 400 for arrays and scalars is a small behaviour change. **Recommendation:** accept
  it, and say in the PR body that `POST /telemetry` with an array or scalar body now answers 400
  instead of 200 with zero counts. No shipped client sends one.
- `deno fmt` drift in `gmail-read` and `judge-rules` predates this branch, and CI does not gate it.
  **Recommendation:** leave it out of this PR.
