FAIL

# v0.4.2 billing log path: leak audit (S1 finding 9)

- Branch `fix/v042-billing-log-path`, commit `50e83e07`, diff `git diff origin/main...HEAD` (7 files, +274 -11).
- Lens: after this diff, can any log line written by a billing function still carry a Stripe request path, a Stripe id
  (`cus_ sub_ cs_ pi_ in_ ch_ evt_ req_ price_ promo_`), an email address, a key, or Stripe's raw reply body?
- Verdict: **PASS_WITH_FIXES.** The diff is correct, and every line it touches is clean. One way out is still open, and
  it is outside the seven files: `_shared/http.ts:67`, every function's last-resort log, still logs an error's message.
  From the billing functions that message can carry an `evt_` id, a `price_` id or a fragment of Stripe's raw reply
  (I1). It closes with a one-line change and a test. The report's first line is FAIL only because I1 is Important and
  still open.
- No contract-list file is in the diff. LF everywhere (I counted 0 CR lines in all 7 files), and `git diff --check` is
  clean.
- **Cloud tests: not run by me.** My role allows Bash for `git diff`, `log` and `show` only, so I did not run
  `deno test`. The commit message reports "cloud suite 1686 passed, 0 failed". The controller should re-run the
  command the `cloud` job in `.github/workflows/ci.yml:172` uses before merge:
  `deno test --allow-read --allow-write=cloud/eval --allow-net=127.0.0.1 --allow-env=ANTHROPIC_WEBHOOK_SIGNING_KEY,ANTHROPIC_AUTH_TOKEN,ANTHROPIC_LOG,ANTHROPIC_CUSTOM_HEADERS --config cloud/supabase/deno.json cloud/supabase/ cloud/eval/`
  (plus `deno check` and `deno lint` from `:155` and `:158`).

## Findings

### I1 (Important): `asResponse` still logs an error's message, and three billing paths put Stripe data in it

- **Where:** `cloud/supabase/functions/_shared/http.ts:67`:
  `console.error("unhandled:", e instanceof Error ? e.message : String(e));`
- **Rule:** finding 9's own premise, which the author's new billing-jobs comment states: "never another error's
  message: a network error's names the URL, and the URL names the subscription". Also the privacy lens: no ids or
  student content in logs. `http.ts`'s own comment says that "a stray error's message can carry a connection string, a
  key or a row of somebody's data". It keeps that out of the response body, but it still writes the message to the log.
- **Failure scenarios.** In each one a non-`Response` throw reaches `asResponse` from a billing `index.ts`:
  1. **`stripe-webhook`, `evt_`.** `seenEvent` (`stripe-webhook/index.ts:29-33`) fetches
     `…/rest/v1/webhook_events?event_id=eq.evt_…&select=event_id`. If the edge-to-REST connection resets or times
     out, Deno's fetch rejects with `TypeError: error sending request for url (https://<ref>.supabase.co/rest/v1/webhook_events?event_id=eq.evt_1Ab…)`.
     Nothing catches it, so it reaches `http.ts:67` and the log line holds the event id.
  2. **`billing-checkout`, `price_`.** A network error on the price read (`billing-checkout/index.ts:59`,
     `stripeGetFrom` on `/v1/prices/price_…`) is not caught by `handle` (`handler.ts:320`). The log line names
     `https://api.stripe.com/v1/prices/price_…`. This is Knowlu's own catalog id, not a student's, but it is on the
     list. The customer create and session create URLs hold no id. The expire and list calls are caught in
     `expireOpenCheckouts` and are logged in fixed words.
  3. **`billing-checkout` and `billing-portal`, a fragment of Stripe's raw reply.** `stripePostFrom` (`stripe.ts:131`)
     and `stripeGetFrom` (`:162`) call `res.json()` before they look at the status. Suppose a non-JSON body arrives, at
     any status: an HTML error page from an edge proxy, or a cut or garbled body. Then V8's `SyntaxError` message
     quotes the body: the whole body when it is short, otherwise about ten characters either side of the bad token
     (`Unexpected token '<', "<html>…"... is not valid JSON`). That message reaches `http.ts:67` from the customer
     create, the session create and the price read (checkout) and from the portal create (portal). In billing-jobs the
     same throw is logged by name only (the new catch). In `account` it goes through `or502` (name only). In
     stripe-webhook it goes through `subscriptionReader` (status only).
  - The PostgREST URLs in all four functions also carry Knowlu's account id, which is allowed (see the last section).
- **Fix (one line plus a test):** log the error's name, never its message:
  ```ts
  console.error("unhandled:", e instanceof Error ? e.name : typeof e);
  ```
  Add an `http_test.ts` case. It replaces `console.error`, then calls
  `asResponse(new TypeError("error sending request for url (https://x.supabase.co/rest/v1/webhook_events?event_id=eq.evt_1Invented)"))`,
  and asserts that the one line equals `unhandled: TypeError` and contains neither `evt_` nor `://`.
  - This changes log lines only. Every response stays the same 500 `internal error`.
  - The cost: every function's last-resort line loses its message. It is the same pattern `judge_handler.ts:48`,
    `events/handler.ts:40` and the google and ingest handlers already use. DB refusals are still logged with their
    status and body at `db.ts:36`, and each handler's own named lines are unchanged.
  - If the controller wants the change kept to billing, a narrower option is a billing-local catch in the four billing
    `index.ts` files that logs `e.name`. I recommend the shared one-liner, because the same hole exists in every
    function.
  - It can go in this PR or in a follow-up before v0.4.2 is tagged. Until then, finding 9 is closed for refusals but
    not for network errors and unreadable replies.

No other findings.

## Audit of every log line in the billing functions

Tests excluded. For each line: what can reach it, on every branch.

**`_shared/stripe.ts:135`** (new). The line is `stripe: <name> answered <status> (code <c>, type <t>)`.
- `<name>` is one of five fixed strings or `a Stripe write`, chosen by regex on the path with the query string
  removed. No part of the path is ever copied into the line.
- `<status>` is a number.
- `<c>` and `<t>` pass only if they are a string of 64 characters or fewer matching `^[a-z]+(?:_[a-z]+)*$`; anything
  else becomes `?`, and a missing value becomes `none`. A hostile code or type cannot carry `@`, `.`, `/`, a digit or a
  capital, so no email, URL, key or real Stripe id can pass.
  - In theory an id whose random part is all lower-case letters would pass. That needs Stripe to put an id in `code`,
    which its API does not do, and even then it is about a 1-in-200,000 shape. Not a finding.
- The path table matches every path any function POSTs:

  | Path | Called from |
  |---|---|
  | `/v1/customers` | `billing-checkout/handler.ts:334` |
  | `/v1/checkout/sessions` | `billing-checkout/handler.ts:358` |
  | `/v1/checkout/sessions/{id}/expire` | `billing-checkout/index.ts:66` (its refusals are thrown earlier by `unloggedRefusals`, so it never reaches this line) |
  | `/v1/billing_portal/sessions` | `billing-portal/handler.ts:22` |
  | `/v1/subscriptions/{id}` | `billing-jobs/handler.ts:170`, and the account cancel (thrown earlier by `deleteFetch`) |

  Every other `stripePostFrom` use is covered by these rows. The unknown branch logs only `a Stripe write`, and the new
  test proves it with a query string carrying a `cus_` id.

**`billing-jobs/handler.ts:242`** (new). What reaches it: the account id, plus one of four things:
- a thrown `Response`'s status;
- a `MoveRefused` message, which is one of two fixed sentences whose only variable is `kept.key`, a `PlanKey` from the
  code's catalog;
- `e.name`;
- the literal `error`.

No URL, id or body can reach it. Network errors (`TypeError`), unreadable replies (`SyntaxError`), DB refusals
(`fail(502)`, which logs its status) and email failures (`fail(502)`) are all covered.

`MoveRefused` goes beyond the brief, but it changes no behaviour: both throws were already caught by the same `catch`
and counted in `failed`. I accept it.

**`billing-jobs/handler.ts:204, 223`** are fixed text plus the account id. **`billing-jobs/index.ts:18`** logs
variable names from the catalog. **`billing-jobs/index.ts:46`** logs a status.
`listSubscribers` sits outside the per-row `try`. Its failure reaches `http.ts:67` (I1), but its URL carries no id.

**`billing-checkout/handler.ts`:**
- `:76` logs a fixed label and a status.
- `:137`, `:142`, `:149` and `:156` are fixed text; the errors are swallowed by bare `catch` blocks and never read.
- `:288`, `:322` and `:328` log a plan key and field names.
- `:317` logs an environment variable's name.
- `index.ts:20` logs variable names.
- The paths that reach `http.ts:67` are covered under I1.

**`billing-portal`** has no line of its own. A refusal reaches `stripe.ts:135`. A network error or a non-JSON body
reaches `http.ts:67`: the URL holds no id, but the body fragment is covered by I1.

**`stripe-webhook/handler.ts`:**
- `:329`, `:336`, `:434` and `:441` log `type`, which is printed only after it has matched the five fixed event names
  (`:289-293`), and `readFailure`, which gives a status or `network`.
- `:390`, `:396`, `:464` and `:472` log the account id only.
- `index.ts:18` logs variable names, and `index.ts:96` logs a status.
- `subscription_read.ts` turns every failure, network included, into a `SubscriptionReadError` that carries only the
  status, and it never reads a refusal's body.
- The one id-bearing path is the `seenEvent` URL under I1.

**`account`** (its Stripe part):
- `stripe_delete.ts:123` and `:144` log the error's name.
- `:133` logs Stripe's refusal body after `redactStripeText`: emails, client secrets, keys and every id with a digit or
  a capital removed, cut to 600 characters. This is T1d's accepted design and is unchanged here.
- `:197`, `:242` and `:251` are fixed text.
- `handler.ts:117-166` are fixed text.
- `stripePostFrom`'s own line cannot be reached from `account`, because `deleteFetch` throws first.

**`entitlement`** has no line of its own. `_shared/entitlement.ts` swallows its count errors. Its last resort is
`http.ts:67`, and its URLs carry the account id only.

**`_shared/db.ts:36`** logs PostgREST's status and body verbatim, on purpose (R-C1-59 M8). I looked for a branch where
a billing write could make PostgREST echo a Stripe id, and found none:
- `accounts.stripe_customer_id` is `unique`, but `saveCustomerId` writes an id Stripe created moments before.
- `entitlements` has no constraint on `stripe_subscription_id`, and `status` is always one of the five allowed values
  (`statusOf`), so neither "Failing row contains" nor "Key (…)=(…)" can arise.
- `webhook_events` writes are upserts on `event_id`.

So there is no finding here. If a later migration adds a check or unique constraint on a table that holds a Stripe id,
this line becomes a leak.

## Knowlu's account id in the billing-jobs and stripe-webhook logs

- **What the privacy page (`site/privacy.html`) says:** nothing about server or function logs.
  - "Your account" and "Your subscription" (`:76`, `:78`) name the data classes: the email, the Stripe customer id,
    the plan, the status and the period end.
  - The page's own "never in a log" promises cover only coursework logins (`:65`), calendar links (`:82`) and forwarded
    mail headers (`:173`).
  - The retention list (`:196-205`) has no entry for edge-function logs. The only log it names is the hosting
    provider's sign-in security log (30 days).
- **What the pricing spec (`docs/specs/2026-11-19-v041-pricing-design.md`) promises:** the account id, and nothing
  else, is the subject of a billing log line.
  - "Logs name the account id only" (`:1010`, billing-jobs).
  - "is logged with the account id only" (`:488`, an unknown price).
  - "the log names the account id only" (`:1093`, a failed email).
  - D6b's 404 line names "the event type only" (`:245`, `:313`).
  - Ledger row M2: "logs with the account id only" (`:1366`).
- **Recommendation: keep the account id.**
  - It is Knowlu's own opaque uuid, not Stripe's, and it is already in a data class the page names.
  - It is the only handle an on-call person has to act on a failed move, reminder or confirmation: re-run the move, or
    mail the student by hand.
  - The spec makes it the contract, so removing it would contradict a signed design and leave the failures unrecoverable.
- **For Quinn, not blocking this diff:** the privacy page has no line for server function logs, meaning what they hold
  (account ids, statuses, event types) and how long the hosting provider keeps them. This diff adds no data class, so
  nothing here requires a page change. If one is wanted, it is a Contract-size change in its own PR, under the
  `PRIVACY_VERSION` rule.
