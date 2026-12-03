# `cloud/supabase/` — Knowlu's backend

One codebase, two projects: **`knowlu-staging`** and **`knowlu-prod`** (spec §11 R6). Nothing here names a
project; `supabase link` decides.

**Migrations are applied to STAGING from a developer machine, and to PROD only on Quinn's word, one push at a
time (no workflow pushes to a hosted project).** That rule is
the whole of this file:

```powershell
supabase login                                  # Quinn's own login, once
supabase link --project-ref <the STAGING ref>   # never the prod ref in a checkout or worktree
supabase db push                                # applies cloud/supabase/migrations/ in order
supabase db push --include-all                  # when a new file sorts before one already applied
                                                # (20260922120100/120200 on staging after 20260923000100)
supabase functions deploy <name> --project-ref <the STAGING ref>
```

Production is linked only in a scratch copy of `cloud/supabase`, made for one push by a maintainer on
Quinn's word and removed afterwards. A working checkout or a worktree is never linked to production.

Secrets are set by Quinn, from a value they produce, and are never printed:

```powershell
supabase secrets set STRIPE_SECRET_KEY --project-ref <ref>
```

The project URL and the **anon key are public** and are compiled into the app. The **service-role key** is
injected into every function as `SUPABASE_SERVICE_ROLE_KEY` by the platform; nothing here reads it at import
time, so `deno test` needs no environment at all.

## Google connection (`google-connect`, `gmail-read`)

- `GET google-connect?status=1` answers four keys: `connected`, `scopes`, `status` and `email`.
  `status` is `none` (no row), or the row's `active`, `quiet` or `revoked`; `scopes` is `[]` for a
  revoked row; `email` is the stored `email_hint` or `null`.
- `GET google-connect?scope=calendar|gmail|reconnect` returns the consent URL. `reconnect` asks for the
  identity scopes plus every API scope the row records, in one consent; with no row or no recorded
  scopes it answers 400 `nothing to reconnect`.
- `DELETE google-connect` revokes at Google first (a failed revoke answers 502 and purges nothing),
  then calls `delete_google_grant`, which since `20260929000200_gmail_disconnect_purge.sql` deletes the
  account's `gmail_queue` rows, its `gmail_seen` rows, and the `google_accounts` row with its Vault
  secret. The account's `judgments` rows, `origin = 'gmail_api'` included, stay until the account is
  deleted (Q9 (a)(ii)). Account deletion calls it too.
- Only the consent URL is entitlement-gated (402 for a lapsed subscription). `?status=1` and `DELETE`
  need a valid session and nothing more (401 without one), so a canceled or past-due account can still
  see its connection and disconnect it, as it can delete its account.
- `gmail-read` reads the grant row without a status filter: no row is the silent `no_gmail_scope`, a
  `revoked` row answers `revoked` (and marks it), any other row without the Gmail scope is
  `no_gmail_scope`.
- **A Gmail that went quiet (L7).** Every `gmail-read` reply on the Gmail path carries `went_quiet`
  (a boolean). It is true when the 7-day list the handler already makes (`WINDOW`, with Knowlu's
  excluded labels kept) holds no message at all and the grant is at least 7 days old
  (`wentQuiet`, `QUIET_AFTER_MS`; milliseconds, so exactly 7 days counts). The rule reads that list
  raw, before dedup and `READ_CAP`: an already-seen message is still mail. No second Gmail call is
  made. The age is `google_accounts.connected_at`, which `store_google_grant` resets on every connect
  and reconnect. Straight after the list returns, and before the judging loop, the handler moves
  `active` to `quiet` when the rule holds and `quiet` to `active` when the list held mail (each move
  is conditional on the current status, so a `revoked` row is never touched). The reply is the rule,
  never the write's effect, so a row already `quiet` still answers true. The forwarding path moves a
  `quiet` row back to `active` and answers `went_quiet: false`. The not-connected, `revoked` and
  not-configured replies have no `went_quiet` key. The existing `quiet: true` plus `reason` keeps its
  one meaning, not connected; a went-quiet reply has `quiet: false` and no `reason`.
  - `google_accounts.last_read_at` is still never written by anything, and is not the quiet clock;
    do not read it as one.
  - The `status` comment in `20260911000200_google.sql` says "14 days". That is superseded by the
    amended cloud design §5.3 (7 days, Quinn's Q3 of 2026-10-19). The migration is not edited: its
    hash is pinned.
  - The `seen` lookback in `gmail-read/index.ts` is a different thing (the dedup window, twice
    `WINDOW`) and stays as it is.
  - Until `gmail.readonly` is verified, Google's Testing mode kills a refresh token 7 days after
    consent, which takes the `revoked` path first, so the rule cannot fire there yet.
- **Out of credit (L7).** When the model provider answers HTTP 402 (Knowlu's own balance there), the
  `/judge-*` reply gains `unavailable: "out of credit"` beside `cause: "model failed"`
  (`ProviderOutOfCredit`, told apart by class in `judge_pipeline.ts`). The reply is still HTTP 200,
  because a 402 to the device means no entitlement; the charge is refunded and the `judgments` row is
  logged as `model failed`, so no migration. `gmail-read` stops its round on a reply carrying
  `unavailable`, as it does for `capped`, and defers the item.
- The migration and both functions reach staging before a device build with the D4 gate runs a slot
  there (`db push --include-all`).

## Forwarded mail (`mail`, `mail-inbound`, `mail-process`, `mail-canary`, `mail-pull`, `mail-resolve`)

Spec `docs/specs/2026-09-30-email-forwarding-design.md`, plan `docs/plans/2026-09-30-email-forwarding-plan.md`.
Migrations `20261002000200_mail.sql` and, after it, `20261005000100_mail_claim_max_tokens.sql` and
`20261019000100_mail_last_lapsed_at.sql` (each lapse recorded apart from the gap's start); not on production, and no release is cut from a `main` carrying it
before privacy bump #1. All six functions are `verify_jwt = false` in `config.toml`; each authenticates
itself as named below.

- **`mail-inbound`**: SES stores each message in S3 and SNS posts here. Authenticated by the SNS
  signature (`_shared/sns.ts`); only `SignatureVersion` 2 is accepted, and a refusal is a bare 403.
  Finds the mailbox by the address token's HMAC, checks entitlement, fetches the object once, classifies
  it (canary, Gmail's confirmation, batch send, live mail), dedups and hands live mail off under `work/`.
  Mail for no known mailbox is deleted unread.
- **`mail-process`**: the worker over `mail_work`, called by cron every minute and kicked by intake, with
  `x-knowlu-job-token`. Parse, screen (no model), templates (no model), then the model for the rest; each
  item's object and row are deleted when it is done. `{mode: "sweep"}` runs the nightly sweep.
- **`mail-canary`**: hourly cron, same header. Judges delivery checks that did not return and sends one to
  a mailbox that has gone quiet, under the limits of spec §4.10.
- **`mail`** (device routes, session JWT): `GET`/`POST /addresses`, `POST /addresses/<id>/hint`,
  `/rotate` and `/state`, `DELETE /addresses/<id>`, `POST /canary`, `POST /batches` and
  `/batches/<id>/sent`, `POST /reconcile`, `GET /provider?domain=`. The list and the delete need a session
  only, so a lapsed account can always see and disconnect its mailboxes; every other route passes the
  entitlement gate. `DELETE` revokes, deletes the mailbox's `work/` objects, then `delete_mail_address`
  purges every row that serves it.
- **`mail-pull`** (session plus entitlement): acks, closes finished batches, withholds a batch until it is
  whole, and answers one page of queued `mail_claims` in (ordering date, uid) order.
- **`mail-resolve`** (session plus entitlement): one course's ambiguous claims against its candidates;
  the server reads each claim from the account's own row, never from the request.
- **Tables** (all with RLS on, no policy; the service role only): `mail_accounts`, `mail_addresses`,
  `mail_batches`, `mail_canaries`, `mail_seen`, `mail_work`, `mail_claims`. `models`, `usage_daily` and
  `judgments` gain the kinds `mail_claim`, `mail_resolve` and `mail_digest`, and `judgments` the origin
  `forward`. RPCs: `delete_mail_address`, `charge_allowance`, `refund_allowance`, `enforce_budget`,
  `mail_hand_off`, `count_mail_arrival`, `expire_mail_work`. `mail_digest` has a kind and no function
  yet (T16 is Quinn's call at Checkpoint D).
- **Cron** (pg_cron + pg_net, guarded: a missing Vault secret raises into `cron.job_run_details`):
  `knowlu-mail-process` every minute, `knowlu-mail-canary` at :11 each hour, `knowlu-mail-sweep` at
  07:47 UTC daily.

### The AWS runbook (spec §5.1; staging region `us-east-2`)

The receiver is SES inbound on a subdomain of the product domain (MX on it). One receipt rule set holds one
rule with one action: the S3 action, with its own `TopicArn` set and nothing else (no separate SNS action,
no bounce). The bucket blocks public access, encrypts at rest and expires `inbound/` and `work/` objects
after one day. The topic allows publish from SES only. Mail that fails DMARC is stored and judged later,
never rejected at the door (S0, `docs/reports/2026-10-01-email-forwarding-t0-gates.md`).

Secrets, by name only; each is set from the owner's own shell and never printed:

| Where | Names |
|---|---|
| Function secrets (`supabase secrets set`) | `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` (the IAM key pair, Quinn's shell), `AWS_REGION`, `MAIL_BUCKET`, `MAIL_DOMAIN`, `MAIL_SNS_TOPIC_ARN`, `MAIL_ADDRESS_KEY`, `MAIL_ENC_KEY` (generated blind), `MAIL_JOBS_TOKEN`, plus the existing `EMAIL_API_URL` and `EMAIL_API_KEY` |
| Vault (SQL editor, once per project) | `mail_process_url`, `mail_canary_url`, `mail_jobs_token` (the same string as `MAIL_JOBS_TOKEN`) |

Order, per project:

1. `supabase db push` (`--include-all` only when an older stamp is pending), then set the secrets and the
   Vault entries.
2. `supabase functions deploy <name> --use-api --project-ref <ref>` for all six.
3. Set the topic to sign with SHA-256 **before** subscribing, because a topic signs with version 1 by
   default and `verifySns` refuses it: `aws sns set-topic-attributes --topic-arn <MAIL_SNS_TOPIC_ARN>
   --attribute-name SignatureVersion --attribute-value 2`, then read it back with `aws sns
   get-topic-attributes`. Skipped, the SubscriptionConfirmation gets a bare 403 and the subscription
   stays `PendingConfirmation` with no log.
4. Point the topic's HTTPS subscription at `mail-inbound` and confirm it.
5. Smoke by a staging session (at most two one-time codes an hour): a canary round trip, one synthetic
   forward and a count-only query. Production gets its own domain, bucket, topic and rule set.

## Billing (`billing-checkout`, `stripe-webhook`, `billing-jobs`)

- **Plan keys.** `four_weekly` (every 4 weeks) and `yearly` (once a year). A key outlives its price: a
  price change is a new catalog entry under the same key, and adding or dropping a key needs an app
  release (the app's buttons are per key).
- **The catalog** (`functions/_shared/price_catalog.ts`, note D13 in `docs/specs/2026-11-19-v041-pricing-design.md`) is the one place an amount, a price
  variable name or the terms version is written: `SELLING`, `KEPT` (each with its `stay` or `move` rule),
  `TERMS_VERSION`. Each entry's Stripe price id is read from a variable the catalog derives,
  `STRIPE_PRICE_<KEY>_<CENTS>` (today `STRIPE_PRICE_FOUR_WEEKLY_1299` and `STRIPE_PRICE_YEARLY_8437`),
  set as a function secret. A variable names one price forever.
- **The offer.** `GET /billing-checkout` answers `{ terms_version, plans, note }` from `SELLING`, with
  each plan's `amount_cents` and the lines the app shows; it needs a signed-in user and reads no account row. The app renders it as is
  (`checkout_offer`) and sends `{ plan, amount_cents, terms_version }` back on `POST /billing-checkout`.
- **The 409s** on `POST /billing-checkout`: a plan name from a build older than v0.4.1 (`monthly`,
  `academic_year`): "Update Knowlu"; an amount or terms version that differs from the catalog's: prices
  or terms have changed, look again; an account that already has a live subscription (`active`,
  `trialing`, `past_due`, `unpaid`), whether the account's row names it or Stripe lists it on the
  account's stored customer (the webhook may not have written the row yet); and a free tester account.
  Stripe's list is read whole: a refused or partial list answers 502 and writes nothing, and the list is
  asked only of a stored customer, whichever account id its subscriptions carry.
- **One open page.** Before it creates a session, `POST /billing-checkout` expires every Checkout Session
  that customer still has open, so two pages opened before either is paid cannot both be paid. A failure
  there answers 502 and writes nothing: no consent row, no session. Two limits remain, and the guard
  narrows each (next bullet). Two requests in the same instant: a customer is stored only where the account
  holds none and the request that loses reads back the stored one, lists its subscriptions and expires its
  open pages, so both requests work on one customer; but a page the other request opens after that list can
  still be paid. A page paid seconds before the webhook records it: Stripe's own list shows that
  subscription live to the next checkout (a list that lags can still let one through). The webhook's
  guard cancels any second subscription that is paid anyway.
- **The second-subscription guard** (`stripe-webhook/guard.ts`, `guard_stripe.ts`; design note
  `docs/specs/2026-12-01-second-subscription-guard-design.md`). On a subscription event, a completed
  checkout or a failed invoice (not the trial reminder), the webhook lists the account's stored Stripe
  customer's subscriptions and, if two or more are the account's (`metadata.account_id`) and not ended,
  keeps the earliest by `created` (a tie goes to the smaller id), whatever its plan or status. It acts only
  when the kept one is `active` or `trialing` and not set to cancel, on the list and again on its own read;
  otherwise it changes nothing and writes one "left as they are" line. For each later one, after a read of
  its own, it refunds what remains of every payment behind a paid invoice above nothing (the refund's
  idempotency key is the payment and the amount), marks the subscription `knowlu_duplicate` as
  `nothing_charged`, `refunded` or `held` (a refund Stripe refused), and cancels it at once with no
  invoice and no proration. A refused refund or mark does not stop the cancel. The kept subscription's own
  read is then written to `entitlements`, and the row is pointed at the kept one if it named another.
  A subscription carrying the mark never writes the row, and an ended event does not write over a live
  subscription. **A guard write stamps the row with the function's own clock when the read returned, not the
  event's `created`** (never earlier than the row's stamp), so every event made before that read is stale
  after it; the migration's comment on `updated_at` (`20260910000100_accounts.sql:93-94`) is not edited.
  - *Mail.* The student gets one notice, on the marked subscription's `customer.subscription.deleted`, to
    the account's own address: what was kept, what was cancelled and what happened to the money. For
    `refunded` it says the charge is refunded to the card or account paid with; it does not say "in full",
    because the sandbox read (`docs/reports/2026-12-02-guard-g0-sandbox-read.md`, U1) showed a whole charge
    refunded but a charge with no tax, so tax coming back is not shown. For `held` it asks the student to
    reply. A refunded yearly duplicate says the refund is for Knowlu's mistake and is not a money-back
    refund. A marked subscription gets no confirmation and no trial reminder. A checkout confirmation is not
    sent for a subscription another delivery already marked or cancelled: when the guard's whole list no
    longer shows the checkout's subscription as live, the webhook reads it again first. A subscription that
    carries the mark is never counted as live for that check, and if that read is refused or finds nothing,
    a mark the list showed still means no confirmation. (A list that still shows it live under lag
    sends the confirmation.)
  - *Failures.* A failure that may clear (the network, a 5xx, a 429, Stripe's "key in use" on a refund)
    answers 502 with nothing recorded, so Stripe redelivers; every step is safe to repeat. A definite refusal
    of a read stops the guard there: what it already did stays (a refund already made, or an earlier
    duplicate's refund, mark and cancel), and nothing further is changed. Read Stripe back before refunding
    by hand. A subscription on a customer other than the stored one (or no stored customer) is never touched.
  - *Log lines to watch* (each names the account id or the event type, a step, a status and Stripe's error
    code, never a Stripe id or an address): `stripe-webhook: <account id>: two live subscriptions were left
    as they are (<reason>[, <status>])`, with the reason one of: the first is not active or trialing on its
    own read; the first is set to cancel; a subscription on another customer; the list was not whole; Stripe
    refused a read; the cancel was refused. `stripe-webhook: <account id>: a second subscription was
    cancelled (<outcome>)`. `stripe-webhook: <event type>: the guard could not refund (<status>[, <code>])`,
    `could not mark (<status>)`, and the 502s `the guard could not <step> (<status or network>)` and
    `the guard could not re-read (<status or network>)`. Every "left as they are" line and every "could
    not mark" line is settled by hand (below); a duplicate whose mark was refused gets no notice.
- **Deleting an account.** `DELETE /account` asks Stripe before it deletes anything. It reads the stored subscription and
  lists the customer's subscriptions, sets every one that can still charge to cancel at its period's end, and treats a
  subscription that has ended, or one Stripe does not know, as nothing to cancel. Any other answer from Stripe stops the
  delete with a 502 and nothing is deleted: nobody is charged after their account is gone. A checkout page still open at
  that moment is not expired.
- **The price check.** Before a session is created, checkout reads the selling entry's Stripe Price and
  requires it active, USD, the catalog's amount, the key's interval and count, and tax behaviour
  `exclusive` (`priceProblems`); anything else is a 500 and a log line, never a charge at the wrong price.
- **`stripe-webhook`** handles six event types: `checkout.session.completed`,
  `customer.subscription.created`, `customer.subscription.updated`, `customer.subscription.deleted`,
  `customer.subscription.trial_will_end` and `invoice.payment_failed`. Every other type is answered 200
  and dropped. It sends three emails of its own: the subscribe confirmation on `checkout.session.completed`
  (note D6b), the reminder before a trial's first charge on `trial_will_end` (D6), and the guard's notice
  of a cancelled duplicate. When it reads a
  subscription, only Stripe's 404 means none; any other failed read answers 502, so Stripe redelivers.
- **The move** (note D14 in the same design note). `billing-jobs`, run daily, emails a subscriber on a `KEPT` entry whose rule is
  `move` `noticeDays` (7 to 24) before a renewal, marks the subscription, then moves it to the key's
  selling price for that renewal with no proration. A failed notice changes nothing. A `trialing`
  subscription is not moved to a dearer price until it is active; a cut moves it.
- **Deploy all three together.** `billing-jobs` imports `chargeDate` from `stripe-webhook/handler.ts`.
  `account` holds the delete's Stripe reads (`account/stripe_delete.ts`) and is deployed with them when it, or a `_shared`
  module it imports, changes.
- **A refund by hand.** No code turns a refund into a change of access, and a refund in Stripe does not end a
  subscription. Every refund made by hand is on Quinn's word, in this order: refund the charge in Stripe;
  settle what happens to the subscription, as below; read back Stripe and `entitlements`. (The guard's own
  refund of a duplicate is the one the code makes, above.)
  - *The yearly money-back, and the terms' case (d):* the terms end access the day of the refund. Cancel that
    subscription **immediately**, not at its period's end, and read back `canceled` from both. A refund on a
    subscription marked `knowlu_duplicate` is a refund for Knowlu's error, never a money-back refund.
  - *The terms' cases (a) to (c):* the terms do not end access. Ask the student whether they are keeping Knowlu,
    and cancel immediately only if they are not. Under (a) the subscription should already be cancelled: read it back.
  - *A second subscription on one account* (case (b)). The webhook's guard (above) refunds, marks and cancels
    the later one itself, so what stays by hand is what it leaves, each on Quinn's word in this order. For a
    yearly charge, "as question 2 rules" is: refunded in full as Knowlu's error, never a money-back refund.
    1. *A duplicate on an account deleted before the guard ran.* It is found only when the student writes in:
       the webhook drops a deleted account's events without a log line. Both subscriptions should already be
       set to cancel at period end, if the delete's list showed them; read that back, and set any that is not.
       Refund the later one's charge: case (a) or (b) for a 4-week charge, and for a yearly one as question 2
       rules.
    2. *An outcome of `held`.* The refund was refused (a disputed charge, a refund Stripe would not make, or a
       key without the refund right). The notice has asked the student to reply, and the refund follows their
       reply: case (b) for a 4-week charge, and for a yearly one as question 2 rules.
    3. *Every "left as they are" line, and every "could not mark" line.* The first means the kept one is not
       in the clear state on its own read, a subscription sits on a customer the account does not store, the
       list was not whole, Stripe refused a read, or a cancel was refused. The second means the duplicate was
       cancelled and its outcome line says what happened to the money, but no notice went. Quinn writes to
       the student with the notice's words. After a "left as they are" line, a refund may already have been
       made on the duplicate; read its charges first.
    4. *A student who wanted the other plan.* Refund and cancel the kept one by hand, then the student
       subscribes again. For a few seconds after the cancel, the checkout's list may still show the old one
       live and refuse the new checkout; pressing again works.
    5. *A duplicate the student cancelled at once before the guard saw it* (at link.com, say). It is not live,
       so the guard never sees it. Refund it on request: case (b) for a 4-week charge, and for a yearly one
       as question 2 rules.
    6. *What Link does on its own:* its refunds and its disputes (`site/terms.html`).
    7. *The yearly money-back on the kept subscription,* as the terms give it, in the first bullet above.
- **Changing a price** is the written procedure in `docs/reference/price-change.md`.

## Testing

```powershell
# the four steps of the `cloud` job in .github/workflows/ci.yml, from the repository root (pwsh 7 or bash: Windows PowerShell 5.1 has no `&&`)
deno check --config cloud/supabase/deno.json cloud/supabase/functions/**/*.ts cloud/eval/*.ts cloud/eval/redteam/*.ts
deno lint --config cloud/supabase/deno.json cloud/supabase/ cloud/eval/
deno test --allow-read --allow-write=cloud/eval --allow-net=127.0.0.1 --allow-env=ANTHROPIC_WEBHOOK_SIGNING_KEY,ANTHROPIC_AUTH_TOKEN,ANTHROPIC_LOG,ANTHROPIC_CUSTOM_HEADERS --config cloud/supabase/deno.json cloud/supabase/ cloud/eval/
deno check --config app/assets/mail/deno.json app/assets/mail/ && deno lint --config app/assets/mail/deno.json app/assets/mail/ && deno test --allow-read --config app/assets/mail/deno.json app/assets/mail/
```

Every `index.ts` is a thin wire: it reads the environment, builds a `Deps` object and calls the handler. Every
`handler.ts` is pure over that `Deps`, so the tests need no Docker, no Supabase runtime and no network. **No
test here makes an outbound request** — the one thing `deno test` fetches is the assertion library, once, into
Deno's own cache.

### The row-level security suite (`cloud/supabase/tests/`)

A pgTAP suite proves what the migrations leave in `public` and `admin`: every relation is in a matrix, row-level
security and policies are what the matrix says, `anon` reads and writes nothing, a signed-in student reads only
their own rows and changes none of another's, the service-only tables refuse a client, and the client-callable
functions, the platform schemas (`storage`, `realtime`) and the views behave as designed. It runs in the `cloud-rls`
job of `ci.yml` against a local database built from the migrations. With Docker, a developer runs it with two
commands from the repository root:

```powershell
supabase --workdir cloud db start
supabase --workdir cloud test db
supabase --workdir cloud db advisors --type security --level warn --fail-on warn --output-format text
```

The third command is the Supabase Security Advisor's security lints on the same local database, and `cloud-rls` runs
it as its own step after the suite. It fails on any warning. Its lint set lacks 0028 and 0029 (definer functions a
client role may execute); the suite's F1 and F2 read those.

`SUPABASE_DB_PORT` (for example `55322`) overrides the local database port for one machine, without editing
`config.toml`. Use it when Windows reserves the default port range (Hyper-V and WinNAT excluded ranges;
`netsh interface ipv4 show excludedportrange protocol=tcp` lists them): set it in the shell before the three
commands, for instance `$env:SUPABASE_DB_PORT = "55322"`.

- **A new table or view** needs a row in `tests/_matrix.psql` and a case in `tests/_setup.psql`'s `tests.insert_sql`
  (`tests.slot_where` too, for a global table). `_fixtures.psql` loops over the matrix, so it needs no edit.
  Coverage fails by name until both exist.
- **A new trigger** on a table 02 or 03 probes must be in the set `tests.unmask_triggers` finds (an AFTER row trigger
  on insert or update, which those files switch off for their write probes) or in `tests.stamp_only`; otherwise
  coverage check C9 fails. `tests.stamp_only` pins the body of `public.sync_notes_stamp_rev()` by `md5`, so changing
  that function means re-pinning in the same commit. That failure is deliberate.
- **A new trigger function** needs `revoke execute on function … from public, anon, authenticated` in its migration:
  F2 (`05_functions_test.sql`) exempts no trigger function, so one left executable by a client role fails by name.
- **A new check** needs its own planted fault in `09_self_test_test.sql` first: 09 shows every check failing
  against its fault, so a test that can never fail cannot be added green.
- **A CLI bump** updates `SUPABASE_CLI_VERSION`, `SUPABASE_CLI_SHA256` (both in the `cloud-rls` job) and
  `tests/images.lock` in one commit. The first run's `verify` step names each new image and its digest.
- Fixtures are random UUIDs and `@example.invalid` addresses; nothing real is used. The suite runs against a
  database of its own, never staging or production.
