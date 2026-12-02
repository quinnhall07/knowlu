/**
 * **The only writer of `entitlements`** (spec §5.1). Nothing else in this codebase may write that
 * table, and no client can: RLS grants `select` and nothing more, and only the service role — which
 * this function holds and no browser does — bypasses it.
 *
 * The raw body is read as text and verified *before* it is parsed. Parsing first would mean acting
 * on a shape an attacker chose.
 *
 * The plan comes from the price id, through the price catalog (v0.4.1 note D2, D13): never from the
 * interval, because after a price change two prices share one key and one cadence. It also sends the
 * emails Stripe does not: the confirmation when someone subscribes (D6b), on
 * `checkout.session.completed`; the reminder before a trial's first charge (D6), on
 * `customer.subscription.trial_will_end`, which writes no entitlement; and the notice that the
 * second-subscription guard cancelled a duplicate (guard note G8), on that duplicate's marked
 * `customer.subscription.deleted`. A duplicate gets neither the confirmation nor the reminder.
 */
import { EntitlementStatus } from "../_shared/entitlement.ts";
import { fail, json, methodNotAllowed } from "../_shared/http.ts";
import { verifyStripeSignature } from "../_shared/stripe.ts";
import { readFailure, SubscriptionReadError } from "./subscription_read.ts";
import {
  countedOf,
  type Failure,
  type GuardCalls,
  GuardTransient,
  isEnded,
  type LeaveReason,
  LEFT,
  listSubscriptions,
  runGuard,
} from "./guard.ts";
import { type GuardStripe, MARK_KEY, type Outcome } from "./guard_stripe.ts";
import {
  lookupPrice,
  type PlanKey,
  priceText,
  type ResolvedCatalog,
  type ResolvedEntry,
  unknownPriceText,
} from "../_shared/price_catalog.ts";

// deno-lint-ignore no-explicit-any
type Json = any;

export interface EntitlementWrite {
  plan: string | null;
  status: EntitlementStatus;
  current_period_end: string | null;
  stripe_subscription_id: string | null;
  paused: boolean;
  started_at: string | null;
}

export interface Deps {
  secret: string;
  nowSeconds: () => number;
  seenEvent: (eventId: string) => Promise<boolean>;
  recordEvent: (eventId: string, type: string, createdIso: string) => Promise<void>;
  /**
   * `entitlements.updated_at` for this account, or null. An event's own write carries the EVENT's
   * `created`; a guard write (guard note G7 d) carries the function's own clock, taken when the read
   * it is written from returned, and never earlier than the row's stamp before it.
   */
  currentUpdatedAt: (accountId: string) => Promise<string | null>;
  /** `entitlements.stripe_subscription_id` for this account, or null (guard note G7 f). */
  currentSubscriptionId: (accountId: string) => Promise<string | null>;
  /** `accounts.stripe_customer_id` for this account, or null: whose subscriptions the guard lists (G4). */
  accountCustomerId: (accountId: string) => Promise<string | null>;
  /** The second-subscription guard's own Stripe calls (`guard_stripe.ts`); its re-reads are
   * `fetchSubscription`. */
  guard: GuardStripe;
  /**
   * `true` when `accounts.id` still has a row. `DELETE /account` can leave Stripe still sending
   * events for a customer we no longer know: `customer.subscription.updated` fires immediately from
   * the `cancel_at_period_end` write, and `customer.subscription.deleted` follows at period end.
   * Without this check `writeEntitlement` would upsert into `entitlements` against a foreign key that
   * no longer resolves — a 502 Stripe retries for days and can eventually disable the endpoint.
   */
  accountExists: (accountId: string) => Promise<boolean>;
  writeEntitlement: (accountId: string, row: EntitlementWrite, updatedAt: string) => Promise<void>;
  /**
   * `checkout.session.completed` and `invoice.payment_failed` carry a subscription id, not the
   * subscription; `trial_will_end` carries a copy that can be stale, so the reminder reads afresh by
   * the copy's id (D6, changed 2026-11-28). `null` means Stripe answered 404 (no such subscription),
   * which the handler logs by event type and ignores; a throw means the read failed (another status,
   * the network, a body whose `object` is not "subscription"), and the handler answers 502 so Stripe
   * redelivers. A `SubscriptionReadError` names the status for the log.
   */
  fetchSubscription: (id: string) => Promise<Json | null>;
  /** The price catalog, every variable optional: an unset one matches no id, never a 500 (D2). */
  catalog: ResolvedCatalog;
  /** `accounts.email` for this account: the confirmation (D6b), the reminder (D6) and the duplicate
   * notice (guard note G8) go only to the account's own address. */
  accountEmail: (accountId: string) => Promise<string | null>;
  sendEmail: (m: Mail) => Promise<void>;
}

export interface Mail {
  to: string;
  subject: string;
  text: string;
}

const WEEKDAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS = [
  "January",
  "February",
  "March",
  "April",
  "May",
  "June",
  "July",
  "August",
  "September",
  "October",
  "November",
  "December",
];

/**
 * The date of a charge, written in UTC-10 (Hawaii), the westernmost of the fifty states: never later
 * than the date the student sees anywhere in them, so a student who cancels by it is never late.
 * No time zone is assumed beyond that bound.
 */
export function chargeDate(seconds: number): string {
  const d = new Date((seconds - 10 * 60 * 60) * 1000);
  return `${WEEKDAYS[d.getUTCDay()]}, ${MONTHS[d.getUTCMonth()]} ${d.getUTCDate()}, ${d.getUTCFullYear()}`;
}

/** The plan's words, as Settings writes them (D9). Cadence only, never a price. */
const PLAN_WORDS: Record<PlanKey, string> = { yearly: "Yearly", four_weekly: "Every 4 weeks" };

/**
 * D6: the plan words and the amount from the catalog entry the price id matches; for an id the
 * catalog lacks, no plan words and the subscription's own price (as read from Stripe, for both mails),
 * through the same formatter. A price that cannot be stated truthfully (not US dollars, say) is not
 * guessed. Both mails (D6, D6b) say it this way, so they cannot drift apart. `entry` is the matched
 * catalog entry, or `null`.
 */
function planWords(sub: Json, catalog: ResolvedCatalog): { what: string; entry: ResolvedEntry | null } {
  const price = sub?.items?.data?.[0]?.price ?? {};
  const entry = typeof price?.id === "string" ? lookupPrice(catalog, price.id) : null;
  const known = entry ? `Knowlu, ${PLAN_WORDS[entry.key]}, ${priceText(entry)}` : null;
  const stated = unknownPriceText({
    cents: price?.unit_amount,
    currency: String(price?.currency ?? ""),
    interval: String(price?.recurring?.interval ?? ""),
    count: price?.recurring?.interval_count ?? 1,
  });
  const what = known ?? (stated ? `Knowlu, ${stated}` : "Knowlu, at the price shown in Manage subscription");
  return { what, entry };
}

/**
 * The period end in seconds, or `null`. **The period end moved.** In Stripe API `2025-03-31.basil`
 * `current_period_end` left the Subscription for each item; `_shared/stripe.ts` pins that version,
 * and the item is read first so the field is found on either shape rather than becoming a silent
 * `null`.
 */
function periodEndSeconds(sub: Json): number | null {
  const item = sub?.items?.data?.[0] ?? null;
  if (typeof item?.current_period_end === "number") return item.current_period_end;
  return typeof sub?.current_period_end === "number" ? sub.current_period_end : null;
}

/**
 * The one sentence both mails (D6, D6b) add when a promotion code applies: the price they state is the
 * plan's list price, and a subscriber with a code is charged less.
 */
const PROMOTION_LINE =
  "A promotion code applies to this subscription, so you are charged less than the price above.";

/**
 * `true` when the subscription carries a discount: `discounts` a non-empty array (the pinned API
 * version's shape, an array of ids), or the older `discount` a non-null object.
 */
function discounted(sub: Json): boolean {
  return (Array.isArray(sub?.discounts) && sub.discounts.length > 0) ||
    (typeof sub?.discount === "object" && sub.discount !== null);
}

/**
 * D6: the reminder before a trial's first charge, built from the subscription as just read from
 * Stripe (never the event's copy). The promotion line comes only with a discount; without one the
 * text is the reminder's original, byte for byte.
 */
export function trialReminder(sub: Json, catalog: ResolvedCatalog, to: string): Mail {
  const { what } = planWords(sub, catalog);
  const lines: (string | null)[] = [
    "Your Knowlu free trial is ending.",
    "",
    `Your first charge is on ${chargeDate(sub.trial_end)}:`,
    `${what}, ${catalog.words.tax}.`,
    discounted(sub) ? PROMOTION_LINE : null,
    "It renews automatically until you cancel.",
    "",
    // "Manage subscription" on one line: it is the button's exact name.
    "To cancel before then, open Knowlu and go to Settings, then Membership, then",
    "Manage subscription, or reply to this message and we will cancel it for you.",
  ];
  return {
    to,
    subject: "Your Knowlu free trial is ending",
    text: lines.filter((l) => l !== null).join("\n"),
  };
}

/**
 * How to cancel, in the confirmation (D6b) and the duplicate notice (guard note G8), written once: the
 * reminder's wording without "before then", which the reminder keeps; "Manage subscription" on one
 * line, as there.
 */
const CANCEL_LINES: readonly string[] = [
  "To cancel, open Knowlu and go to Settings, then Membership, then",
  "Manage subscription, or reply to this message and we will cancel it for you.",
];

/**
 * D6b: the confirmation the terms promise when someone subscribes: the plan, the price, how often it
 * renews and how to cancel. The plan and price are `planWords`, the tax phrase and the money-back
 * sentence the catalog's own words. The date is the first charge when trialing, else the period end
 * read as the entitlement reads it; with neither, no date line, never a guessed one. No id, no link.
 */
export function subscribeConfirmation(sub: Json, catalog: ResolvedCatalog, to: string): Mail {
  const { what, entry } = planWords(sub, catalog);
  const trial = sub?.status === "trialing" && typeof sub?.trial_end === "number";
  const started = trial ? "Your Knowlu free trial has started" : "Your Knowlu subscription has started";
  const end = periodEndSeconds(sub);
  const dateLine = trial
    ? `Your first charge is on ${chargeDate(sub.trial_end)}, when your free trial ends.`
    : (end === null ? null : `Your next charge is on ${chargeDate(end)}.`);
  const lines: (string | null)[] = [
    `${started}. Keep this message: it is your confirmation.`,
    "",
    `Your plan: ${what}, ${catalog.words.tax}.`,
    dateLine,
    discounted(sub) ? PROMOTION_LINE : null,
    "It renews automatically until you cancel.",
    entry?.key === "yearly" ? `${catalog.words.moneyBack}.` : null,
    "",
    ...CANCEL_LINES,
  ];
  return { to, subject: started, text: lines.filter((l) => l !== null).join("\n") };
}

/**
 * The notice's money line, from the duplicate's mark (guard note G8). The G0 sandbox read (U1) did not
 * show a refund made through the API returning tax, so `refunded` does not say "in full" (review M3).
 */
const MONEY_LINES: Record<Outcome, string> = {
  nothing_charged: "The cancelled one had not charged you anything.",
  refunded: "Its charge is refunded, to the card or account you paid with.",
  held: "Its charge has not been refunded yet. Reply to this message and we will refund it.",
};

/**
 * Guard note G8: the notice that a second subscription was cancelled, built from the duplicate as its
 * `customer.subscription.deleted` carries it (the mark included, U4) and the kept one as the guard's
 * list shows it (U6), or `null`, which leaves the Kept line out. The plan lines are `planWords` with the
 * catalog's tax words, as the confirmation's is. A mark of a value the guard never writes gets no money
 * line rather than a guessed one. The refund of a yearly duplicate is Knowlu's error, never the
 * money-back (Quinn, 2026-12-02), and its line says so. No id, no link.
 */
export function duplicateNotice(
  cancelled: Json,
  kept: Json | null,
  catalog: ResolvedCatalog,
  to: string,
): Mail {
  const tax = catalog.words.tax;
  const gone = planWords(cancelled, catalog);
  const mark = cancelled?.metadata?.[MARK_KEY];
  const money = typeof mark === "string" && Object.hasOwn(MONEY_LINES, mark)
    ? MONEY_LINES[mark as Outcome]
    : null;
  const lines: (string | null)[] = [
    "Your account had two Knowlu subscriptions, started moments apart. You need only one, so we kept the " +
    "one you started first and cancelled the other straight away.",
    "",
    kept ? `Kept: ${planWords(kept, catalog).what}, ${tax}.` : null,
    `Cancelled: ${gone.what}, ${tax}.`,
    money,
    gone.entry?.key === "yearly" && mark === "refunded"
      ? "This refund is for our mistake. It is not a money-back refund."
      : null,
    "",
    "If you meant to keep the other one, reply to this message and we will sort it out.",
    "",
    ...CANCEL_LINES,
  ];
  return {
    to,
    subject: "We cancelled a second Knowlu subscription",
    text: lines.filter((l) => l !== null).join("\n"),
  };
}

/** Stripe's status vocabulary is longer than ours; this is the whole of the mapping. */
function statusOf(stripeStatus: string): EntitlementStatus {
  switch (stripeStatus) {
    case "active":
      return "active";
    case "trialing":
      return "trialing";
    case "past_due":
    case "unpaid":
    case "incomplete":
      return "past_due";
    case "canceled":
    case "incomplete_expired":
      return "canceled";
    default:
      return "none";
  }
}

export function entitlementFromSubscription(sub: Json, catalog: ResolvedCatalog): EntitlementWrite {
  const item = sub?.items?.data?.[0] ?? null;
  // D2: the price id, looked up among the catalog's selling and kept entries. Any other id is
  // `null`, which `billing-jobs` never mails a guessed price for.
  const priceId = item?.price?.id;
  const plan = typeof priceId === "string" ? lookupPrice(catalog, priceId)?.key ?? null : null;
  // The item's period end first, the subscription's as the fallback (`periodEndSeconds`).
  const endSeconds = periodEndSeconds(sub);
  const end = endSeconds === null ? null : new Date(endSeconds * 1000).toISOString();
  const started = typeof sub?.start_date === "number" ? new Date(sub.start_date * 1000).toISOString() : null;
  return {
    plan,
    status: statusOf(String(sub?.status ?? "")),
    current_period_end: end,
    stripe_subscription_id: typeof sub?.id === "string" ? sub.id : null,
    // A `pause_collection` window leaves Stripe's status `active`. The summer pause is gone (D10);
    // the column stays, because dropping it needs a migration and buys nothing.
    paused: !!sub?.pause_collection,
    started_at: started,
  };
}

export function accountIdFromEvent(event: Json): string | null {
  const o = event?.data?.object ?? {};
  // In order: a subscription's own metadata, an invoice's parent.subscription_details.metadata under
  // the pinned `2025-03-31.basil` API version (invoice metadata is the invoice's own and is empty),
  // the pre-basil subscription_details.metadata location, then Checkout's client_reference_id.
  return o?.metadata?.account_id ?? o?.parent?.subscription_details?.metadata?.account_id ??
    o?.subscription_details?.metadata?.account_id ?? o?.client_reference_id ?? null;
}

const TRIAL_WILL_END = "customer.subscription.trial_will_end";
const CHECKOUT_COMPLETED = "checkout.session.completed";
const SUBSCRIPTION_DELETED = "customer.subscription.deleted";

const SUBSCRIPTION_EVENTS = new Set([
  "customer.subscription.created",
  "customer.subscription.updated",
  "customer.subscription.deleted",
]);

export async function handle(req: Request, deps: Deps): Promise<Response> {
  if (req.method !== "POST") return methodNotAllowed(["POST"]);
  const raw = await req.text();
  const header = req.headers.get("stripe-signature") ?? "";
  if (!await verifyStripeSignature(raw, header, deps.secret, deps.nowSeconds())) {
    return fail(400, "signature does not verify");
  }
  let event: Json;
  try {
    event = JSON.parse(raw);
  } catch {
    return fail(400, "body is not JSON");
  }

  const type = String(event?.type ?? "");
  // Every other event is acknowledged and dropped. A 4xx here makes Stripe retry for days, which
  // turns one unhandled type into a permanent alarm about nothing.
  if (
    !SUBSCRIPTION_EVENTS.has(type) && type !== CHECKOUT_COMPLETED &&
    type !== "invoice.payment_failed" && type !== TRIAL_WILL_END
  ) {
    return json(200, { ignored: type });
  }

  const eventId = String(event?.id ?? "");
  if (!eventId) return fail(400, "the event has no id");
  if (await deps.seenEvent(eventId)) return json(200, { duplicate: eventId });
  const createdIso = new Date((Number(event?.created) || deps.nowSeconds()) * 1000).toISOString();

  const accountId = accountIdFromEvent(event);
  if (!accountId) return json(200, { ignored: "no account id on the event" });
  // A deleted account: nothing left to write against, and nothing to retry — acknowledge and drop.
  if (!(await deps.accountExists(accountId))) return json(200, { ignored: "no such account" });

  if (type === TRIAL_WILL_END) {
    return await remindBeforeFirstCharge(event, eventId, accountId, createdIso, deps);
  }

  let sub: Json | null = null;
  let fetchId: unknown = null;
  if (SUBSCRIPTION_EVENTS.has(type)) {
    sub = event.data.object;
  } else if (type === CHECKOUT_COMPLETED) {
    fetchId = event?.data?.object?.subscription;
  } else if (type === "invoice.payment_failed") {
    // Under the pinned `2025-03-31.basil` API version, an Invoice's subscription moved to
    // `parent.subscription_details.subscription`; the pre-basil `subscription` field is the fallback.
    fetchId = event?.data?.object?.parent?.subscription_details?.subscription ??
      event?.data?.object?.subscription;
  }
  if (typeof fetchId === "string") {
    try {
      sub = await deps.fetchSubscription(fetchId);
    } catch (e) {
      // Not "no subscription": a read that failed. 502 and nothing recorded, so Stripe redelivers and
      // neither the write nor the confirmation is lost to a short outage. The type and the status
      // (or "network") only: no id, no address, no error text.
      console.error(`stripe-webhook: ${type}: the subscription could not be read (${readFailure(e)})`);
      return fail(502, "the subscription could not be read");
    }
  }
  if (typeof fetchId === "string" && !sub) {
    // Stripe keeps cancelled subscriptions readable, so a 404 for one an event names usually means a key
    // of the wrong mode or account: one line, so that shows. The type only: no id, no account id.
    console.error(`stripe-webhook: ${type}: Stripe has no such subscription`);
  }
  if (!sub) return json(200, { ignored: `no subscription on ${type}` });

  // A late event must not resurrect a state a later one already replaced. Compared as INSTANTS, not
  // strings: `createdIso` is `toISOString()` (`…:00.000Z`) but PostgREST's own `timestamptz` text
  // (`…:00+00:00`, and not necessarily UTC if the database's `TimeZone` is ever anything else) sorts
  // differently byte for byte — `'+'` sorts before `'.'`, so a string compare never calls an event
  // stale even when its `created` exactly equals the row's `updated_at`. A parse failure on either
  // side is treated as "not stale" — a row we cannot date does not get to block a write.
  const seen = await deps.currentUpdatedAt(accountId);
  const seenMs = seen === null ? NaN : Date.parse(seen);
  const createdMs = Date.parse(createdIso);
  const stale = Number.isFinite(seenMs) && Number.isFinite(createdMs) && seenMs >= createdMs;
  // Guard note G7: a subscription carrying the guard's mark never writes the row (a); an ended one
  // writes only after the guard's list shows no live one to write instead (b); a live one is written
  // first, exactly as before, so an honest subscriber's access never waits on the guard (e).
  const marked = carriesMark(sub);
  const ended = isEnded(sub?.status);
  const writeOwn = () =>
    deps.writeEntitlement(accountId, entitlementFromSubscription(sub, deps.catalog), createdIso);
  let rowMs = Number.isFinite(seenMs) ? seenMs : -Infinity;
  if (!stale && !marked && !ended) {
    await writeOwn();
    rowMs = Math.max(rowMs, createdMs);
  }
  // G8's order: the row, the guard, then the event's mail, then the record. A guard failure that
  // answers 502 comes before any send.
  let guarded: GuardSeen;
  try {
    guarded = await guardAndRow(
      { type, accountId, sub, rowMs, ownCopyDue: !stale && !marked && ended, writeOwn },
      deps,
    );
  } catch (e) {
    if (!(e instanceof GuardTransient)) throw e;
    // G4: a failure that may clear. Nothing recorded, so Stripe redelivers; the step and the status
    // (or "network") only.
    console.error(`stripe-webhook: ${type}: the guard could not ${e.failure.step} (${e.failure.what})`);
    return fail(502, "the account's subscriptions could not be checked");
  }
  const body = stale ? { stale: eventId } : { ok: true };
  if (type === CHECKOUT_COMPLETED) {
    // G8: a subscription carrying the mark, or one this run settled, gets no confirmation.
    let duplicate = marked || (typeof sub?.id === "string" && guarded.settled.has(sub.id));
    // Review M1: another delivery's guard can mark and cancel this subscription between this run's read
    // and its list. A whole list that no longer shows it live means a read again before any send: the
    // mark or an ended status is a duplicate. Under list lag it still reads live, and its confirmation
    // still goes (review M9's known limit).
    if (!duplicate && guarded.live && typeof sub?.id === "string" && !guarded.live.has(sub.id)) {
      let again: Json | null = null;
      try {
        again = await deps.fetchSubscription(sub.id);
      } catch (e) {
        const what = e instanceof SubscriptionReadError ? e.what : "network";
        console.error(`stripe-webhook: ${type}: the guard could not re-read (${what})`);
        if (typeof what !== "number" || !(what >= 400 && what < 500 && what !== 429)) {
          return fail(502, "the account's subscriptions could not be checked");
        }
      }
      // Review N1: a re-read refused or answered 404 falls back on the mark the whole list showed.
      duplicate = again !== null
        ? (carriesMark(again) || isEnded(again?.status))
        : (guarded.markedOnList?.has(sub.id) ?? false);
    }
    return await confirmSubscription(
      event?.data?.object,
      sub,
      duplicate,
      eventId,
      accountId,
      createdIso,
      body,
      deps,
    );
  }
  if (type === SUBSCRIPTION_DELETED && marked) {
    return await noticeDuplicate(sub, guarded.kept, eventId, accountId, createdIso, body, deps);
  }
  await deps.recordEvent(eventId, type, createdIso);
  return json(200, body);
}

/** `true` when the subscription carries the guard's mark (guard note G6 step 2). */
function carriesMark(sub: Json): boolean {
  const mark = sub?.metadata?.[MARK_KEY];
  return typeof mark === "string" && mark !== "";
}

interface GuardRun {
  type: string;
  accountId: string;
  /** The event's subscription, as the event carries it or as just read. */
  sub: Json;
  /** The row's stamp in milliseconds after the event's own write, or `-Infinity` for no row. */
  rowMs: number;
  /** G7 (b): an ended, unmarked event that passed the stale check, whose own copy is not yet written. */
  ownCopyDue: boolean;
  writeOwn: () => Promise<void>;
}

/**
 * What a guard run leaves for the event's mail (G8). `kept` is the kept one as the guard's list shows
 * it, for the notice's Kept line: the earliest counted one without the mark, or `null` when the list
 * did not run, was refused or not whole, or shows none of the account's live. `settled` holds the
 * duplicates this run marked or cancelled, which get no confirmation. `live` holds the ids a whole list
 * showed not ended and without the mark, or `null` when the list did not run, was refused or not whole
 * (review M1; a marked one is left out so its checkout reads it again, review R2 item 2). `markedOnList`
 * holds the ids that whole list showed carrying the mark, `null` wherever `live` is: a checkout whose
 * re-read is refused or answers 404 is still a duplicate when the list showed it marked (review N1).
 */
interface GuardSeen {
  kept: Json | null;
  settled: Set<string>;
  live: Set<string> | null;
  markedOnList: Set<string> | null;
}

/** A failure the handler logs as "left as they are": the reason, then the status when there is one. */
function leftLine(accountId: string, reason: LeaveReason, failure: Failure | null): string {
  const what = failure ? `, ${failure.what}` : "";
  return `stripe-webhook: ${accountId}: two live subscriptions were left as they are (${reason}${what})`;
}

/**
 * The second-subscription guard, on every event that can write the row (guard note G4), and the row
 * rules that follow it (G7 b, c, d, f). Called after the event's own live write and before its mail. A
 * transient failure throws a `GuardTransient` for the 502; a definite one, or a list that is not whole,
 * leaves every subscription as it is, writes the event's own copy where (b) is due, and logs one line.
 *
 * Every row write here comes from a fresh read by id, never from a list or the event, and never from
 * a subscription carrying the mark; it is stamped with the function's own clock as that read returned,
 * never earlier than the row's stamp (G7 d), so every event made before the read is stale after it.
 *
 * The lines (G10) name the account id, the event type, a step, a status and Stripe's error code, never
 * a Stripe id, a path or an address.
 */
async function guardAndRow(run: GuardRun, deps: Deps): Promise<GuardSeen> {
  const { type, accountId } = run;
  const unlisted: GuardSeen = { kept: null, settled: new Set(), live: null, markedOnList: null };
  const left = (reason: LeaveReason, failure: Failure | null = null) =>
    console.error(leftLine(accountId, reason, failure));

  // When each read by id returned, on the function's clock: the stamp of a write made from it.
  const readAt = new Map<string, number>();
  const fetchSubscription = async (id: string): Promise<Json | null> => {
    const read = await deps.fetchSubscription(id);
    readAt.set(id, deps.nowSeconds());
    return read;
  };
  const calls: GuardCalls = {
    listSubscriptions: (customerId) => deps.guard.listSubscriptions(customerId),
    fetchSubscription,
    paidInvoices: (id) => deps.guard.paidInvoices(id),
    invoicePayments: (id) => deps.guard.invoicePayments(id),
    readPayment: (id) => deps.guard.readPayment(id),
    refund: (id, amount, key) => deps.guard.refund(id, amount, key),
    mark: (id, outcome) => deps.guard.mark(id, outcome),
    cancel: (id) => deps.guard.cancel(id),
  };

  /** G7 (d): a write from a fresh read, only while it reads live and carries no mark. */
  const writeFrom = async (read: Json | null): Promise<boolean> => {
    if (!read || typeof read.id !== "string" || isEnded(read.status) || carriesMark(read)) return false;
    const stampMs = Math.max((readAt.get(read.id) ?? deps.nowSeconds()) * 1000, run.rowMs);
    await deps.writeEntitlement(
      accountId,
      entitlementFromSubscription(read, deps.catalog),
      new Date(stampMs).toISOString(),
    );
    return true;
  };

  /** A re-read for a row write: a definite refusal (a 404 included) is a line and `null`. */
  const readAgain = async (id: string): Promise<Json | null> => {
    let read: Json | null;
    try {
      read = await fetchSubscription(id);
    } catch (e) {
      const what = e instanceof SubscriptionReadError ? e.what : "network";
      const failure: Failure = { step: "re-read", what, code: null };
      if (typeof what === "number" && what >= 400 && what < 500 && what !== 429) {
        left(LEFT.refusedRead, failure);
        return null;
      }
      throw new GuardTransient(failure);
    }
    if (read === null) left(LEFT.refusedRead, { step: "re-read", what: 404, code: null });
    return read;
  };

  // G4: whose subscriptions. None stored, or the event's subscription on another customer (an absent
  // `customer` included, plan 2.4 b): nothing is done to any subscription.
  const stored = await deps.accountCustomerId(accountId);
  if (!stored || run.sub?.customer !== stored) {
    left(LEFT.anotherCustomer);
    if (run.ownCopyDue) await run.writeOwn();
    return unlisted;
  }

  const list = await listSubscriptions(calls, stored);
  if (!list.whole) {
    left(list.reason, list.failure);
    if (run.ownCopyDue) await run.writeOwn();
    return unlisted;
  }
  const counted = countedOf(list.subscriptions, accountId);
  const seen: GuardSeen = {
    kept: counted.find((s) => !carriesMark(s.subscription))?.subscription ?? null,
    settled: new Set(),
    live: new Set(
      list.subscriptions.filter((s) => !isEnded(s.status) && !carriesMark(s.subscription)).map((s) => s.id),
    ),
    markedOnList: new Set(list.subscriptions.filter((s) => carriesMark(s.subscription)).map((s) => s.id)),
  };
  const result = await runGuard(accountId, list.subscriptions, calls);

  if (result.kind !== "nothing") {
    for (const d of result.duplicates) {
      // Marked (its mark not refused) or cancelled: the guard has seen it as a duplicate.
      if (d.cancelled || d.markRefused === null) seen.settled.add(d.id);
      if (d.refundRefused) {
        const code = d.refundRefused.code ? `, ${d.refundRefused.code}` : "";
        console.error(`stripe-webhook: ${type}: the guard could not refund (${d.refundRefused.what}${code})`);
      }
      if (d.markRefused) {
        console.error(`stripe-webhook: ${type}: the guard could not mark (${d.markRefused.what})`);
      }
      if (d.cancelled) {
        console.error(`stripe-webhook: ${accountId}: a second subscription was cancelled (${d.outcome})`);
      } else if (d.cancelRefused) {
        left(LEFT.cancelRefused, d.cancelRefused);
      }
    }
    if (result.kind === "left") left(result.reason, result.failure);

    // G7 (c): the kept one, confirmed on its own read, once the guard has acted on what it read.
    const acted = result.kind === "done" || result.duplicates.some((d) => d.cancelled);
    if (result.kept && acted) {
      await writeFrom(result.kept);
      return seen;
    }
    // A refused read changes nothing more: the event's own copy where it is due, as before (G4).
    if (result.kind === "left" && result.failure) {
      if (run.ownCopyDue) await run.writeOwn();
      return seen;
    }
  }

  // G7 (b): an ended event does not write over a live subscription. The earliest counted one the cloud
  // works for, or else the earliest counted, is read again and written from that read if it reads live.
  if (run.ownCopyDue) {
    const target = counted.find((s) => s.status === "active" || s.status === "trialing") ?? counted[0];
    if (!target || !(await writeFrom(await readAgain(target.id)))) await run.writeOwn();
    return seen;
  }

  // G7 (f): one counted, and the row names another (a delivery that wrote after the guard): the row
  // moves to the counted one, from its own read.
  if (counted.length === 1 && (await deps.currentSubscriptionId(accountId)) !== counted[0].id) {
    await writeFrom(await readAgain(counted[0].id));
  }
  return seen;
}

/**
 * D6b: one confirmation per subscription checkout whose subscription is `trialing` or `active`, to
 * the account's own address. It does not wait behind the stale guard, which guards the entitlement
 * write only: `customer.subscription.created` often lands first with the same or a later timestamp.
 * A failed send answers 502 and records nothing, so Stripe retries; the retry's write is stale and
 * skipped, and the mail goes. After a send nothing answers 5xx, or the retry would mail twice.
 *
 * `duplicate` (guard note G8): the subscription carries the guard's mark, or this run settled it; it
 * gets no confirmation, though its read, made before the guard ran, may still say it started.
 */
async function confirmSubscription(
  session: Json,
  sub: Json,
  duplicate: boolean,
  eventId: string,
  accountId: string,
  createdIso: string,
  body: Record<string, unknown>,
  deps: Deps,
): Promise<Response> {
  const mode = session?.mode;
  const subscriptionCheckout = mode === "subscription" ||
    (mode == null && typeof session?.subscription === "string");
  const started = sub?.status === "trialing" || sub?.status === "active";
  const to = subscriptionCheckout && started && !duplicate ? await deps.accountEmail(accountId) : null;
  if (!to) {
    await deps.recordEvent(eventId, CHECKOUT_COMPLETED, createdIso);
    return json(200, { ...body, confirmed: false });
  }
  try {
    await deps.sendEmail(subscribeConfirmation(sub, deps.catalog, to));
  } catch {
    // The account id only: never the address, the error (which can echo it) or an id of Stripe's.
    console.error(`stripe-webhook: ${accountId}: the subscribe confirmation could not be sent`);
    return fail(502, "the subscribe confirmation could not be sent");
  }
  try {
    await deps.recordEvent(eventId, CHECKOUT_COMPLETED, createdIso);
  } catch {
    console.error(`stripe-webhook: ${accountId}: the confirmation was sent but not recorded`);
  }
  return json(200, { ...body, confirmed: true });
}

/**
 * Guard note G8: one notice per marked `customer.subscription.deleted`, to the account's own address,
 * after the guard's list (which gives the Kept line) and before the record, under D6b's rules. It does
 * not wait behind the stale guard. A failed send answers 502 and records nothing, so Stripe redelivers
 * and the notice goes once; after a send nothing answers 5xx, and a record that fails is logged (the
 * account id only) and answered 200. No address: recorded, nothing sent. The body is the event's own.
 */
async function noticeDuplicate(
  sub: Json,
  kept: Json | null,
  eventId: string,
  accountId: string,
  createdIso: string,
  body: Record<string, unknown>,
  deps: Deps,
): Promise<Response> {
  const to = await deps.accountEmail(accountId);
  if (!to) {
    await deps.recordEvent(eventId, SUBSCRIPTION_DELETED, createdIso);
    return json(200, body);
  }
  try {
    await deps.sendEmail(duplicateNotice(sub, kept, deps.catalog, to));
  } catch {
    // The account id only: never the address, the error (which can echo it) or an id of Stripe's.
    console.error(`stripe-webhook: ${accountId}: the duplicate notice could not be sent`);
    return fail(502, "the duplicate notice could not be sent");
  }
  try {
    await deps.recordEvent(eventId, SUBSCRIPTION_DELETED, createdIso);
  } catch {
    console.error(`stripe-webhook: ${accountId}: the duplicate notice was sent but not recorded`);
  }
  return json(200, body);
}

/** A reminder that arrives within the hour of the charge reminds nobody (D6, changed 2026-11-28). */
const REMINDER_LEAD_SECONDS = 60 * 60;

/**
 * D6: one reminder before a trial's first charge. **It decides on a fresh read of the subscription,
 * never on the event's copy** (changed 2026-11-28): a trial ended by hand from the Dashboard or the
 * CLI sends `trial_will_end` at once, and the event's copy still says `trialing` with the old trial
 * end, so trusting it mailed a future date for a card already charged. Every decision and every word
 * (the status, the cancel flag, the trial end, the price, the discount) comes from the read.
 *
 * No subscription id on the event, or a 404, is nothing to remind about: recorded, 200. A read that
 * fails answers 502 and records nothing, so Stripe redelivers. Sent only while the read says trialing,
 * not set to cancel, and the trial ends at least an hour from now; otherwise recorded and 200. A failed
 * send answers 502 and records nothing, so Stripe retries. Writes no entitlement.
 */
async function remindBeforeFirstCharge(
  event: Json,
  eventId: string,
  accountId: string,
  createdIso: string,
  deps: Deps,
): Promise<Response> {
  const id = event?.data?.object?.id;
  if (typeof id !== "string" || id === "") {
    await deps.recordEvent(eventId, TRIAL_WILL_END, createdIso);
    return json(200, { ignored: `no subscription on ${TRIAL_WILL_END}` });
  }
  let sub: Json | null;
  try {
    sub = await deps.fetchSubscription(id);
  } catch (e) {
    // As for the two other events that read: the type and the status (or "network") only, no id, no
    // address, no error text. 502 and nothing recorded, so Stripe redelivers and the reminder is not lost.
    console.error(
      `stripe-webhook: ${TRIAL_WILL_END}: the subscription could not be read (${readFailure(e)})`,
    );
    return fail(502, "the subscription could not be read");
  }
  if (!sub) {
    // The same one line as the other reads' 404: the type only.
    console.error(`stripe-webhook: ${TRIAL_WILL_END}: Stripe has no such subscription`);
    await deps.recordEvent(eventId, TRIAL_WILL_END, createdIso);
    return json(200, { ignored: `no subscription on ${TRIAL_WILL_END}` });
  }
  if (carriesMark(sub)) {
    // Guard note G8: a second subscription the guard has marked gets no reminder.
    await deps.recordEvent(eventId, TRIAL_WILL_END, createdIso);
    return json(200, { ignored: "a second subscription" });
  }
  if (sub.status !== "trialing" || sub.cancel_at_period_end === true || typeof sub.trial_end !== "number") {
    await deps.recordEvent(eventId, TRIAL_WILL_END, createdIso);
    return json(200, { ignored: "no charge is coming" });
  }
  const ahead = sub.trial_end - deps.nowSeconds();
  if (ahead < REMINDER_LEAD_SECONDS) {
    // Past, or within the hour: a trial being ended now can still read as trialing for a moment.
    await deps.recordEvent(eventId, TRIAL_WILL_END, createdIso);
    return json(200, { ignored: ahead > 0 ? "the charge is within the hour" : "no charge is coming" });
  }
  const to = await deps.accountEmail(accountId);
  if (!to) {
    await deps.recordEvent(eventId, TRIAL_WILL_END, createdIso);
    return json(200, { ignored: "no address for the account" });
  }
  try {
    await deps.sendEmail(trialReminder(sub, deps.catalog, to));
  } catch {
    // The account id only: never the address, the error (which can echo it) or a token.
    console.error(`stripe-webhook: ${accountId}: the trial reminder could not be sent`);
    return fail(502, "the trial reminder could not be sent");
  }
  // Sent: from here nothing may answer 5xx, or Stripe retries, `seenEvent` is still false, and the
  // student gets a second reminder. A record that fails is logged (the account id only) and dropped.
  try {
    await deps.recordEvent(eventId, TRIAL_WILL_END, createdIso);
  } catch {
    console.error(`stripe-webhook: ${accountId}: the reminder was sent but not recorded`);
  }
  return json(200, { reminded: true });
}
