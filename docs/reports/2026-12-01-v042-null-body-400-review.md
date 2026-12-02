PASS

# Review: fix/v042-null-body-400 (null JSON body answers 400, not 500)

- Branch: `fix/v042-null-body-400`, five commits, `24e2b60f..958b3711`
- Base: `origin/main` `bf0e0ffb` (merge-base equals `origin/main`)
- Diff: `git diff origin/main...HEAD`, 14 files, all under `cloud/supabase/functions/`, +165 / -10
- Size: Small. It touches `billing-checkout`, which is money-adjacent, but only the body check before any read, write or Stripe call. No contract-list file is in the diff and nothing under `engine/tests/fixtures/`.

## Verdict

The branch does what was asked. Telemetry and issues no longer answer 500 to a `null` body, and neither do the other four handlers that had the same hole (billing-checkout, events, judge-rules, gmail-read). Every new test asserts something that the pre-fix code fails: either a TypeError that becomes a 500, or a 200 for a non-object. No existing test was edited. No valid object body changes its answer. One minor point is left for the controller to decide (M1). It needs no code change.

## Findings

### M1 (minor): the new 400 wording is not each function's existing wording, and telemetry now refuses arrays and scalars

- Where: `cloud/supabase/functions/_shared/http.ts:66-75` (`readJsonObject`), used at `telemetry/handler.ts:163`, `issues/handler.ts:34`, `billing-checkout/handler.ts:272`.
- Rule: the dispatch asked for "400 with the function's existing bad-request wording" and "no behaviour change for any valid body".
- Scenario: `POST /issues` with body `[]` used to answer 400 `"an issue report needs a sentence about what went wrong"`. It now answers 400 `"body must be a JSON object"`. `POST /billing-checkout` with `[]` used to answer 400 `"unknown plan; use ..."` and now answers 400 `"body must be a JSON object"`. `POST /telemetry` with `[]`, `5` or `"text"` used to answer 200 with zero counts and now answers 400.
- Why it is minor: no client is affected. The app and engine send only objects to these three routes (`app/src/telemetry.rs`, `engine/tests/cloud_contract.rs:1084`, `app/tests/account.rs:1441`). No client or doc matches on any of the replaced strings; a grep finds them only in the handlers, their tests and an old plan. Telemetry has no 400 wording of its own for a whole body, because `{}` is accepted there. The status code is unchanged everywhere: 400. The author named all three trade-offs as rulings.
- Fix: none required. I recommend accepting the ruling and saying in the PR body that these three routes now share one 400 text for a non-object body. If the controller wants the function's own wording instead, the smallest change is an optional `message = "body must be a JSON object"` third parameter on `readJsonObject`. Issues would pass `"an issue report needs a sentence about what went wrong"`, billing-checkout would pass `` `unknown plan; use ${PLANS.join(" or ")}` ``, and the three new tests' expected text would change to match.

Nothing else was found.

## What was checked

**Each new test fails without its code.**
- `http_test.ts:57`: fails without the helper, which does not exist on main.
- `telemetry/handler_test.ts:269` and `issues/handler_test.ts:93`: on main, `null` throws a TypeError, and telemetry answers 200 to `[]`, `5` and `"text"`.
- `billing-checkout/handler_test.ts:240`: `null` throws a TypeError on `body.plan`.
- `events/handler_test.ts:55` and `judge-rules/handler_test.ts:59`: the `"null"` case answers 500 on main.
- `gmail-read/handler_test.ts:624`: the `"null"` case answers 500 on main and logs an error.
- Each test also asserts that nothing is saved, fetched or decided, and that no Stripe call or consent row is made.

**No valid request changes its answer.**
- `readJsonObject` passes every object through unchanged. It keeps `readJson`'s 413 and its 400 for a body that is not JSON, and the issues route keeps its `1 << 18` cap.
- `?? {}` in events, judge-rules and gmail-read changes only the `null` case. Primitives and arrays already read as `undefined` fields there and keep their old answers.
- gmail-read's `null` now answers exactly what `{}` answers, which the test asserts.

**stripe-webhook.** Unchanged. `handler.ts:274-277` verifies the signature over the raw text before `JSON.parse` at `:281`. Every field read after that uses `?.` (`:255-260`, `:286`, `:296`, `:299`), so a signed `null` event answers 200 `ignored`, not 500.

**The 400 text leaks nothing.** `"body must be a JSON object"` is a constant. It echoes no input, and nothing new is logged.

**Handlers the author did not change, and why each is safe.**

These read a body:
- `account/handler.ts:211-215` and `:262-265`: `?? {}`.
- `sync-push/handler.ts:45-48`: its own object guard.
- `mail/handler.ts:348` and `:388`: `body?.`.
- `mail/routes.ts:93-94`: the same guard and wording as the new helper.
- `mail-pull/handler.ts:220`: object check before `.ack`.
- `mail-resolve/handler.ts:141`: `isRecord`.
- `mail-process/handler.ts:469`: `body?.mode`.
- `mail-inbound/handler.ts:245-249` (`rec()`) and `_shared/sns.ts:185`: object checks.
- `ingest-coursework/handler.ts:120`: `obj()` maps a non-object to `{}`.
- `_shared/judge_handler.ts:25`: `body?.kind` short-circuits before `body.item`. This covers judge-email, judge-event and judge-task, whose `index.ts:10` and `:7` are `judgeHandler(...)`.

These read no request body (a grep for `req.json`, `req.text`, `formData`, `arrayBuffer` and `readJson` finds nothing): billing-jobs, billing-portal, entitlement, google-callback, google-connect, ingest-calendar, ingest-ics, sync-pull. The `.json()` calls in `google-callback/exchange.ts` and `ingest-calendar/index.ts` read upstream responses, not the request. mail-canary only cancels its body (`handler.ts:236`).

**Gates.**
- LF in index and working tree for all 14 files (`git ls-files --eol`). There are no CR bytes in the diff, and `git diff --check` is clean.
- No workflow change. No `#[ignore]` change.
- I did not run deno myself, since this role runs only git. The author reports `deno check`, `deno lint` and `deno test` (1714 passed, 0 failed) green with CI's own commands. The fmt drift they report is pre-existing and not a CI gate.

**Rules 1 and 7.**
- No single-user assumption: no vault, machine, account or credential is named.
- No new data class, no `PRIVACY_VERSION` change, and no student content or token in tests or logs. The test strings are invented.

## For the controller

- The change is invisible to students. Valid clients never send a non-object body. Per CLAUDE.md, the PR should say so rather than claim a student-journey run.
- A staging deploy of the six functions and one `null`-body POST per route would confirm the 400s live. That is the controller's to run, and the author did not run it.
- Optional, not part of this fix: `mail/routes.ts:93-94` and `sync-push/handler.ts:45-48` could later call `readJsonObject`. Neither is broken, and changing them now would be scope creep.
