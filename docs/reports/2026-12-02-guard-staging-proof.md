# The second-subscription guard: the staging proof (S), 2026-12-02

Run by the main session, alone, on the PR head `d547fa23` (`feat/v042-guard`, PR #132). It is section 6 of
`docs/plans/2026-12-02-second-subscription-guard-plan.md`. Counts, statuses, times and wording only: no address, no
Stripe id, no receipt text. All times are UTC.

**Result: S-a to S-e pass.** Nothing on production was read or changed.

## What ran, and on what

- **Server:** staging. `billing-checkout`, `stripe-webhook` and `billing-jobs` deployed together from `d547fa23`
  (16:16:47, 16:17:31, 16:18:02). No migration, no secret, not `account`.
- **App:** a dev build of `main` (the lane changes nothing under `app/` or `engine/`), copied to a scratch folder and
  pointed at staging. It opened at the profile picker; only "Create a new vault…" was pressed, and neither existing
  profile was opened. Driven through the DOM only. No synthetic keyboard or mouse input on the desktop.
- **Stripe:** the account's sandbox, test card only. Stripe's pages were filled in a headless browser the proof
  started and closed. Endpoint, cancel and resend acts were made with the Stripe CLI in test mode.
- **Accounts:** two scratch accounts, A and B, each made by the wizard's emailed code (two codes in the hour).
  The two-at-once checkout requests of S-b and S-c were sent from a script with each scratch account's own session,
  so no browser tab opened for them.
- **Tax:** the billing address was in Washington, so Stripe added sales tax (10.55%): $1.37 on $12.99 and $8.90 on
  $84.37.

## The cases

| Case | Result | What was seen |
|---|---|---|
| S-a, gap 2, through the wizard | pass | With the sandbox endpoint off (16:25:25 to 16:30:06), account A paid the wizard's 4-week page (trial, $0.00 due). Staging's row still said nothing. Two more presses (Every 4 weeks, then Yearly) each answered 409 in about half a second; the wizard showed "This account already has a subscription. Manage it in Settings, then Membership." and Stripe held no new page. After the endpoint was on again and the two events were resent: one subscription, the row `trialing`, `four_weekly`, period end 14 days out, and one "Your Knowlu free trial has started" mail. |
| S-b, gap 1 on a trial | pass | Account B, new, no Stripe customer. Two 4-week requests in the same instant (16:39:33.4 and 16:39:33.6) both answered 200 on the first try, and both pages were open at once on the one customer the account stored. Both were paid. The earlier subscription was kept (`trialing`); the later, made at 16:41:08, was marked `nothing_charged` and cancelled at 16:41:13. The row: `trialing`, on the kept one's period, stamped 16:41:13. One confirmation, one notice ("The cancelled one had not charged you anything."), no refund object. |
| S-c, gap 1 on a return | pass | Account A after its first subscription was cancelled. A 4-week and a yearly request in the same instant (16:34:57.6 and 16:34:57.7) both answered 200 on the first try; both pages were open at once. The 4-week page was paid first ($14.36), then the yearly ($93.27). The guard kept the 4-week one (`active`) and, for the yearly made at 16:36:43, refunded 9327 of 9327 at 16:36:48, marked it `refunded` and cancelled it at 16:36:50. **The tax came back with it:** the refund is the whole charge, $84.37 and the $8.90 of tax. The 4-week payment has no refund. The row: `active`, `four_weekly`, stamped 16:36:48. One confirmation ("Your Knowlu subscription has started", for the 4-week one), none for the yearly, and one notice. |
| S-d, redelivery | pass | All 12 events of S-b and S-c were resent. Each answered 200 in 0.16 to 0.35 s. Afterwards both rows, both accounts' subscription lists, the refund (one, 9327 of 9327) and the mail count were identical to before: no second refund, no second notice, no change to a row. |
| S-e, the logs | pass | 101 function log lines from the deploy to the end of S-d. None holds a Stripe id, a request path or an address. The guard's lines are the four quoted below. |

### S-c's notice, as it arrived

"Your account had two Knowlu subscriptions, started moments apart. You need only one, so we kept the one you started
first and cancelled the other straight away. Kept: Knowlu, Every 4 weeks, $12.99 every 4 weeks, plus tax where it
applies. Cancelled: Knowlu, Yearly, $84.37 once a year, plus tax where it applies. Its charge is refunded, to the card
or account you paid with. This refund is for our mistake. It is not a money-back refund. If you meant to keep the
other one, reply to this message and we will sort it out. To cancel, open Knowlu and go to Settings, then Membership,
then Manage subscription, or reply to this message and we will cancel it for you."

It carries the plan's 4.3 line ("This refund is for our mistake. It is not a money-back refund.").

## Each guard run's time (U9)

From staging's request log (`stripe-webhook`, status and run time):

| When | Status | Run time | What it was |
|---|---|---|---|
| 16:36:49.0 | 502 | 1.5 s | S-c: one of two deliveries that arrived together. Its refund call met Stripe's "key in use" answer (409), because the other delivery's run was making the same refund. Logged "the guard could not refund (409)". |
| 16:36:50.9 | 200 | 4.0 s | S-c: the run that refunded, marked and cancelled the yearly subscription. |
| 16:37:05.5 | 200 | 1.4 s | S-c: Stripe's redelivery of the event answered 502 above, 16 s later. Nothing more to do; recorded. |
| 16:41:14.2 | 200 | 2.6 s | S-b: first of two deliveries that arrived together. |
| 16:41:14.8 | 200 | 3.4 s | S-b: the second. |

The guard's log lines, with the account id shortened here:

```
16:36:49.002 stripe-webhook: checkout.session.completed: the guard could not refund (409)
16:36:50.243 stripe-webhook: <account>: a second subscription was cancelled (refunded)
16:41:13.883 stripe-webhook: <account>: a second subscription was cancelled (nothing_charged)
16:41:14.492 stripe-webhook: <account>: a second subscription was cancelled (nothing_charged)
```

From the later subscription being made to its cancel: 7 s in S-c, 5 s in S-b.

## What the proof settled

- **U5, after a Checkout completes:** the guard's list showed the just-paid subscription on its first read both
  times. No second confirmation was sent in either case, so the list did not lag (M9).
- **U12:** two requests in the same instant store one customer, and both pages are on it.
- **U1's open half:** a taxed Managed Payments charge is refunded whole through the API, tax included.

## Noted, none a failure

1. **The refund line could now say "in full".** The plan kept "in full" out of the notice unless S-c showed a taxed
   charge coming back whole. It did. The notice is true as it stands; changing the wording is left for the pre-pilot
   wording pass (`docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md`).
2. **One cancellation, two log lines (S-b).** Both deliveries' runs logged "a second subscription was cancelled".
   One subscription was cancelled and one notice was sent. Someone counting these lines counts runs, not
   cancellations; the README's "log lines to watch" could say so.
3. **A second, unused Stripe customer (S-b).** Stripe holds two customers for account B's address: each request
   made one before either was stored. The account stored one, both pages were on it, and the other holds nothing.
4. **The wizard after the refusal (S-a).** The sentence shows in the wizard's error line while "Waiting for the
   payment page in your browser…" stays under the buttons. Once the row was `trialing`, the next press moved the
   wizard on by itself and opened no page.
5. **No press in Settings,** as the plan says: the upgrade sheet is held back there, and the rejoin lane's section
   has not landed.

## After it

- **Stripe sandbox:** the endpoint is enabled. No live subscription is left: A's kept 4-week one and B's kept trial
  were cancelled by the CLI. Left behind: three test customers (A's, B's, and B's unused twin), five cancelled
  subscriptions, one refund of 9327, and A's 4-week test payment of 1436, not refunded.
- **Staging:** both scratch accounts were deleted through `DELETE /account` (each answered 200, `deleted: true`);
  no `accounts` row and no sign-in user is left for either. The three functions stay on `d547fa23`.
- **This machine:** the scratch app is stopped; the pending sign-in it kept is deleted; `profiles.json` is byte for
  byte what it was; no vault was made (neither wizard run was finished); there is no autostart entry; the headless
  browser and its folder are gone. The app's one real press opened Stripe's test page in the default browser; that
  tab may still be open and is finished.
- **Not run:** production. D and PP wait for Quinn's word (the plan's section 7).
