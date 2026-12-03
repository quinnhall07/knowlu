# The guard's sandbox read (G0), 2026-12-02

Run by the main session in Stripe's sandbox, test mode, with the Stripe CLI at API version `2025-03-31.basil`. No real
money moved; nothing on staging or production was changed. Statuses, types and codes only: no id, no address.
This is section 5 of `docs/plans/2026-12-02-second-subscription-guard-plan.md`, whose table now carries each answer.

**No stop condition fired.** T1, T2a, T2b and T3 can start.

## What was used

- Three paid invoices left by the v0.4.1 staging proof, each 1299, made through Checkout under Managed Payments (the
  invoice's `issuer.type` is `stripe`; its one tax line is $0.00).
- Three new test customers and three subscriptions made through the API for this read (a trialing 4-week one, an active
  yearly one, and a 4-week one on Stripe's disputing test card).

## Answers

| U | Answer |
|---|---|
| U1 | Allowed (2026-12-02). A full refund through the API of a Managed Payments payment (the invoice's issuer is Stripe) succeeded for the whole charge, 1299 of 1299. That charge carried $0.00 tax, so tax coming back was not shown |
| U2 | Read (2026-12-02). At `2025-03-31.basil` a paid invoice names no payment itself: `GET /v1/invoice_payments?invoice=<id>` returns one item, `status` `paid`, whose `payment.type` is `payment_intent` and `payment.payment_intent` is a `pi_…` id. That payment intent's `latest_charge` gives `amount` and `amount_refunded`. A refund is `POST /v1/refunds` with `payment_intent=<pi>` (and `amount` for a part). A subscription's paid invoices: `GET /v1/invoices?subscription=<id>&status=paid`; each names its subscription at `parent.subscription_details.subscription` |
| U3 | Read (2026-12-02). Already refunded: refused, `invalid_request_error`, code `charge_already_refunded`. More than remains: refused, `invalid_request_error`, no code ("greater than unrefunded amount on charge"; above the charge itself, "greater than charge amount"). Disputed (the disputing test card): refused, code `charge_disputed`. One key twice with the same terms: the first refund comes back again, same id. One key with another amount: refused, type `idempotency_error`. The same key at once from two calls: one succeeds and the other is refused with code `idempotency_key_in_use`, which is T1's transient match. Key lifetime, from Stripe's page: "For API v1, you can remove keys from the system automatically after they’re at least 24 hours old." |
| U4 | Read (2026-12-02). `DELETE /v1/subscriptions/<id>` with `invoice_now=false` and `prorate=false`: one trialing and one active (yearly, paid) subscription each went to `canceled` with no new invoice, no proration line and no pending invoice item. `customer.subscription.deleted` carried the metadata mark both times. Both subscriptions were made through the API (U7), not through Checkout |
| U5 | Read (2026-12-02). After a create and after an immediate cancel, the list and the read by id both showed the new state on the first read, sent as soon as the write returned, and on two more. A CLI call takes 1.5 to 3 s, so "within a second" here is the write's own return. Not tried after a Checkout completing: S-b records that |
| U6 | Read (2026-12-02). A listed subscription carries the same first item's price and `items.data[0].current_period_end` as its single read (this version has no top-level `current_period_end`) |
| U7 | Allowed (2026-12-02): `POST /v1/subscriptions` with a saved test card made a trialing and an active subscription. They are not Managed Payments subscriptions (their invoice's issuer is `self`, with no tax line), so S-b and S-c still use concurrent checkouts |
| U10 | The sandbox key refunded, marked and cancelled (2026-12-02) |
| U11 | Read (2026-12-02). The second `DELETE` is refused: `invalid_request_error`, code `resource_missing` ("No such subscription"), and the subscription still reads `canceled` |

## What this means for the build

- **U1, Quinn's question 5:** Managed Payments did not refuse the API refund, so the guard's refund path is live and
  the "every outcome held" fallback is not needed. The charge read here carried no tax, so the notice uses the plan's
  line without "in full" unless S-c shows a taxed charge coming back whole.
- **U3:** no refund above what remains is possible, and a reused key with other terms is refused, never a success.
  Both are what M rests on.
- **U4:** a cancel at once makes no charge and no proration with the two parameters, and the deleted event carries the
  mark, so the notice can be keyed on it.
- **U7:** the API can make a subscription in the sandbox, but not a Managed Payments one, so the staging proof keeps
  its concurrent checkouts.

## Not read

- HTTP status numbers. The CLI prints none by default, and its header flag prints the request's key, so it was not
  used. Stripe's error types and codes are recorded instead; Stripe documents `idempotency_key_in_use` as a 409.
- U5 after a Checkout completing (S-b records it).
- U10's production half: Quinn reads the production key's kind in the Dashboard before D.

## What it left in the sandbox

Three test customers named "G0 sandbox read"; three cancelled subscriptions; refunds of 1299 (whole) on one old
payment, 200 on another, and the whole 8437 of the API-made yearly charge; one test dispute. No live subscription.
The sandbox's webhook endpoint is staging's, so staging received these events for customers that belong to no account.
