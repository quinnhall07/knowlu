/**
 * The second-subscription guard (guard note G4 to G6, G10, G11), pure over injected calls. It decides
 * which of an account's subscriptions is kept, confirms the decision on fresh reads, and for each
 * later one refunds what it charged, marks it and cancels it at once. It logs nothing and writes no
 * row: the handler writes the one line (G10) and the row (G7) from what this returns.
 *
 * - **Counted** (G5): a listed subscription whose `metadata.account_id` is the account and whose status
 *   has not ended. Nothing else is ever touched.
 * - **Kept** (G5, Q1): the earliest `created`, a tie to the smaller id, whatever the plan or status.
 *   Neither field ever changes, so every delivery keeps the same one, and the earliest counted one is
 *   never cancelled by any delivery (H).
 * - **The clear case** (G5): two or more counted, and the kept one `active` or `trialing` and not set
 *   to cancel, on the list and again on its own read. Otherwise everything is left as it is.
 * - **Each duplicate, in order** (G6): its own read (still live, still this account's), then a refund of
 *   what remains on every payment behind a paid invoice above nothing, then the mark, then the cancel.
 *
 * **One failure rule** (G4): a transient failure (the network, a 5xx, a 429, and on the refund Stripe's
 * "key in use") throws a `GuardTransient`, before the next step, so the handler answers 502 and Stripe
 * redelivers; every step is safe to repeat. A definite one (any other 4xx, or an answer that cannot be
 * read) on a read stops the run with nothing more changed; on a write G6 says what follows.
 */
import { GuardStripeError, type Outcome } from "./guard_stripe.ts";
import { SubscriptionReadError } from "./subscription_read.ts";

// deno-lint-ignore no-explicit-any
type Json = any;

/** The ended statuses, written once for the webhook (G11): the two the row maps to `canceled`. */
export const ENDED_STATUSES: readonly string[] = ["canceled", "incomplete_expired"];

export function isEnded(status: unknown): boolean {
  return typeof status === "string" && ENDED_STATUSES.includes(status);
}

/** The step a failure happened at, in G10's words. A payment read is part of reading the invoices. */
export type Step = "list" | "re-read" | "read the invoices" | "refund" | "mark" | "cancel";

/** A failed call: its step, the HTTP status (or "network", "bad input", "unreadable"), Stripe's code. */
export interface Failure {
  step: Step;
  what: number | "network" | "bad input" | "unreadable";
  code: string | null;
}

/** A failure that may clear: the handler answers 502, records nothing, and Stripe redelivers. */
export class GuardTransient extends Error {
  constructor(readonly failure: Failure) {
    super(`the guard could not ${failure.step} (${failure.what})`);
    this.name = "GuardTransient";
  }
}

/** Why two live subscriptions were left as they are (G10's reasons, word for word). */
export const LEFT = {
  notLive: "the first is not active or trialing on its own read",
  cancelling: "the first is set to cancel",
  anotherCustomer: "a subscription on another customer",
  notWhole: "the list was not whole",
  refusedRead: "Stripe refused a read",
  cancelRefused: "the cancel was refused",
} as const;
export type LeaveReason = typeof LEFT[keyof typeof LEFT];

/** The Stripe calls the guard makes. `fetchSubscription` is the webhook's strict read. */
export interface GuardCalls {
  listSubscriptions(customerId: string): Promise<unknown>;
  /** `null` on a 404; throws a `SubscriptionReadError` on anything else that is not a subscription. */
  fetchSubscription(id: string): Promise<Json | null>;
  paidInvoices(subscriptionId: string): Promise<unknown>;
  invoicePayments(invoiceId: string): Promise<unknown>;
  readPayment(paymentId: string): Promise<unknown>;
  refund(paymentId: string, amount: number, idempotencyKey: string): Promise<void>;
  mark(subscriptionId: string, outcome: Outcome): Promise<void>;
  cancel(subscriptionId: string): Promise<void>;
}

/** One item of the customer's list, as the guard reads it, with the item itself (U6: it carries the
 * first item's price and period end, for the notice's Kept line). */
export interface Listed {
  id: string;
  status: string;
  created: number;
  accountId: string | null;
  cancelAtPeriodEnd: boolean;
  subscription: Json;
}

export type ListResult =
  | { whole: true; subscriptions: Listed[] }
  | { whole: false; reason: LeaveReason; failure: Failure | null };

/** What happened to one duplicate. A definite refusal is kept for the handler's line. */
export interface DuplicateReport {
  id: string;
  outcome: Outcome;
  refundRefused: Failure | null;
  markRefused: Failure | null;
  cancelled: boolean;
  cancelRefused: Failure | null;
}

export type GuardResult =
  /** Fewer than two counted: nothing to do. */
  | { kind: "nothing" }
  /** Left as they are from here on; `duplicates` are those already handled in this run. */
  | {
    kind: "left";
    reason: LeaveReason;
    failure: Failure | null;
    kept: Json | null;
    duplicates: DuplicateReport[];
  }
  /** The clear case, carried out. `kept` is the kept one's fresh read (G7 c). */
  | { kind: "done"; kept: Json; duplicates: DuplicateReport[] };

const SUBSCRIPTION_ID = /^sub_[A-Za-z0-9]+$/;

function isObject(v: unknown): v is Record<string, Json> {
  return typeof v === "object" && v !== null && !Array.isArray(v);
}

function isAmount(v: unknown): v is number {
  return typeof v === "number" && Number.isSafeInteger(v) && v >= 0;
}

/** Transient or definite, by G4's rule. */
function classify(e: unknown, step: Step): { transient: boolean; failure: Failure } {
  if (e instanceof GuardStripeError) {
    const failure: Failure = { step, what: e.what, code: e.code };
    if (e.what === "network") return { transient: true, failure };
    if (e.what === "bad input") return { transient: false, failure };
    // U3: the same key at once from two calls; the one that loses reads nothing left on redelivery.
    if (step === "refund" && e.code === "idempotency_key_in_use") return { transient: true, failure };
    return { transient: !definiteStatus(e.what), failure };
  }
  if (e instanceof SubscriptionReadError) {
    const failure: Failure = { step, what: e.what, code: null };
    // A 2xx whose body is not a subscription is transient (plan 2.4 a), as today's handler answers it.
    return { transient: e.what === "network" || !definiteStatus(e.what), failure };
  }
  // Not a refusal of Stripe's: never named, and retried.
  return { transient: true, failure: { step, what: "network", code: null } };
}

/** Any 4xx but a 429. */
function definiteStatus(status: number): boolean {
  return status >= 400 && status < 500 && status !== 429;
}

/**
 * The customer's list (G4). Not whole when the body is not a list, `has_more` is not `false`, or an
 * item lacks a subscription-shaped id, a string status or a numeric `created` (the delete's rule). A
 * definite refusal is a reason to leave; a transient one throws.
 */
export async function listSubscriptions(calls: GuardCalls, customerId: string): Promise<ListResult> {
  let body: unknown;
  try {
    body = await calls.listSubscriptions(customerId);
  } catch (e) {
    const { transient, failure } = classify(e, "list");
    if (transient) throw new GuardTransient(failure);
    return { whole: false, reason: LEFT.refusedRead, failure };
  }
  const notWhole: ListResult = { whole: false, reason: LEFT.notWhole, failure: null };
  if (!isObject(body) || !Array.isArray(body.data) || body.has_more !== false) return notWhole;
  const subscriptions: Listed[] = [];
  for (const item of body.data) {
    if (
      !isObject(item) || typeof item.id !== "string" || !SUBSCRIPTION_ID.test(item.id) ||
      typeof item.status !== "string" || typeof item.created !== "number" || !Number.isFinite(item.created)
    ) {
      return notWhole;
    }
    const accountId = item.metadata?.account_id;
    subscriptions.push({
      id: item.id,
      status: item.status,
      created: item.created,
      accountId: typeof accountId === "string" ? accountId : null,
      cancelAtPeriodEnd: item.cancel_at_period_end === true,
      subscription: item,
    });
  }
  return { whole: true, subscriptions };
}

/** G5's counted ones, earliest first (`created`, then the smaller id): the first is the kept one. */
export function countedOf(listed: Listed[], accountId: string): Listed[] {
  return listed
    .filter((s) => s.accountId === accountId && !isEnded(s.status))
    .sort((a, b) => a.created - b.created || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0));
}

/** The refund's idempotency key: the payment and the remainder, so a changed remainder is a new key. */
export function refundKey(paymentId: string, remainder: number): string {
  return `knowlu_duplicate_${paymentId}_${remainder}`;
}

/** Why the kept one is not in the clear state, or `null` when it is. */
function notClear(status: unknown, cancelling: boolean): LeaveReason | null {
  if (status !== "active" && status !== "trialing") return LEFT.notLive;
  return cancelling ? LEFT.cancelling : null;
}

/** A stop with nothing more changed: a definite read refusal, or an answer that cannot be read. */
class Stop {
  constructor(readonly reason: LeaveReason, readonly failure: Failure) {}
}

const unreadable = (): Stop =>
  new Stop(LEFT.refusedRead, { step: "read the invoices", what: "unreadable", code: null });

/** One call of a read; transient throws, definite is a `Stop`. */
async function reading<T>(step: Step, run: () => Promise<T>): Promise<T> {
  try {
    return await run();
  } catch (e) {
    const { transient, failure } = classify(e, step);
    if (transient) throw new GuardTransient(failure);
    throw new Stop(LEFT.refusedRead, failure);
  }
}

/** A list body's items, or a `Stop` when it is not a whole list. */
function itemsOf(body: unknown): Json[] {
  if (!isObject(body) || !Array.isArray(body.data) || body.has_more !== false) throw unreadable();
  return body.data;
}

/**
 * The payments behind the duplicate's paid invoices above nothing (G0: through the invoice's
 * payments, each a payment intent), and whether any invoice was above nothing. An invoice that names
 * another subscription, or one above nothing that cannot be tied to a payment intent, stops the run.
 */
async function paymentsOf(
  calls: GuardCalls,
  subscriptionId: string,
): Promise<{ charged: boolean; ids: string[] }> {
  const invoices = itemsOf(await reading("read the invoices", () => calls.paidInvoices(subscriptionId)));
  const ids: string[] = [];
  let charged = false;
  for (const invoice of invoices) {
    const owner = invoice?.parent?.subscription_details?.subscription ?? invoice?.subscription;
    if (!isObject(invoice) || typeof invoice.id !== "string" || owner !== subscriptionId) throw unreadable();
    if (!isAmount(invoice.amount_paid)) throw unreadable();
    if (invoice.amount_paid === 0) continue;
    charged = true;
    const payments = itemsOf(await reading("read the invoices", () => calls.invoicePayments(invoice.id)));
    let tied = false;
    for (const p of payments) {
      if (!isObject(p)) throw unreadable();
      if (p.status !== "paid") continue;
      if (p.payment?.type !== "payment_intent" || typeof p.payment?.payment_intent !== "string") {
        throw unreadable();
      }
      tied = true;
      if (!ids.includes(p.payment.payment_intent)) ids.push(p.payment.payment_intent);
    }
    if (!tied) throw unreadable();
  }
  return { charged, ids };
}

/** What remains of a payment: its latest charge's amount less what is refunded, or a `Stop`. */
async function remainderOf(calls: GuardCalls, paymentId: string): Promise<number> {
  const body = await reading("read the invoices", () => calls.readPayment(paymentId));
  const charge = isObject(body) ? body.latest_charge : null;
  if (!isObject(charge) || !isAmount(charge.amount) || !isAmount(charge.amount_refunded)) throw unreadable();
  if (charge.amount_refunded > charge.amount) throw unreadable();
  return charge.amount - charge.amount_refunded;
}

/**
 * G6 step 1, one payment: `true` when nothing of it remains afterwards. The remainder is read just
 * before and refunded under its key; a definite refusal reads the payment again, and no further refund
 * of it is tried.
 */
async function refundPayment(
  calls: GuardCalls,
  paymentId: string,
  report: DuplicateReport,
): Promise<boolean> {
  const remainder = await remainderOf(calls, paymentId);
  if (remainder === 0) return true;
  try {
    await calls.refund(paymentId, remainder, refundKey(paymentId, remainder));
    return true;
  } catch (e) {
    const { transient, failure } = classify(e, "refund");
    if (transient) throw new GuardTransient(failure);
    report.refundRefused ??= failure;
  }
  // Read again (plan 2.4 g): a definite refusal of this read, or an answer it cannot read, shows nothing
  // came back, so the payment is held; a transient one throws.
  try {
    return (await remainderOf(calls, paymentId)) === 0;
  } catch (e) {
    if (e instanceof Stop) return false;
    throw e;
  }
}

/** G6 for one duplicate: refund, mark, cancel. */
async function settle(calls: GuardCalls, subscriptionId: string): Promise<DuplicateReport> {
  const report: DuplicateReport = {
    id: subscriptionId,
    outcome: "nothing_charged",
    refundRefused: null,
    markRefused: null,
    cancelled: false,
    cancelRefused: null,
  };
  // Every invoice read before any refund; each payment's remainder is read just before its own refund
  // (G6), so a refused payment read after an earlier refund stops the run with that refund kept, for
  // the by-hand fix.
  const { charged, ids } = await paymentsOf(calls, subscriptionId);
  let held = false;
  for (const id of ids) {
    if (!(await refundPayment(calls, id, report))) held = true;
  }
  report.outcome = !charged ? "nothing_charged" : held ? "held" : "refunded";

  try {
    await calls.mark(subscriptionId, report.outcome);
  } catch (e) {
    const { transient, failure } = classify(e, "mark");
    if (transient) throw new GuardTransient(failure);
    // Q7: recorded, and the cancel still goes ahead, so the duplicate charges nothing more.
    report.markRefused = failure;
  }

  try {
    await calls.cancel(subscriptionId);
    report.cancelled = true;
    return report;
  } catch (e) {
    const refusal = classify(e, "cancel");
    // Read again: ended means done (U11: a second cancel is refused, the subscription reads canceled).
    let after: Json | null = null;
    try {
      after = await calls.fetchSubscription(subscriptionId);
    } catch (readError) {
      const read = classify(readError, "re-read");
      if (read.transient) throw new GuardTransient(read.failure);
    }
    if (isEnded(after?.status)) {
      report.cancelled = true;
      return report;
    }
    if (refusal.transient) throw new GuardTransient(refusal.failure);
    report.cancelRefused = refusal.failure;
    return report;
  }
}

/**
 * The guard over one whole list (G5, G6). The choice of the kept one is made once, from the list,
 * and never redone after a read: a read can only stop the guard, never point it at another one.
 */
export async function runGuard(accountId: string, listed: Listed[], calls: GuardCalls): Promise<GuardResult> {
  const counted = countedOf(listed, accountId);
  if (counted.length < 2) return { kind: "nothing" };
  const [first, ...later] = counted;
  const onList = notClear(first.status, first.cancelAtPeriodEnd);
  if (onList) return { kind: "left", reason: onList, failure: null, kept: null, duplicates: [] };

  const duplicates: DuplicateReport[] = [];
  let kept: Json | null = null;
  try {
    kept = await reading("re-read", () => calls.fetchSubscription(first.id));
    if (kept === null) throw new Stop(LEFT.refusedRead, { step: "re-read", what: 404, code: null });
    const onRead = notClear(kept.status, kept.cancel_at_period_end === true);
    if (onRead) return { kind: "left", reason: onRead, failure: null, kept: null, duplicates: [] };

    for (const duplicate of later) {
      const fresh = await reading("re-read", () => calls.fetchSubscription(duplicate.id));
      if (fresh === null) throw new Stop(LEFT.refusedRead, { step: "re-read", what: 404, code: null });
      // Ended, or no longer this account's, on its own read: left alone.
      if (isEnded(fresh.status) || fresh.metadata?.account_id !== accountId) continue;
      duplicates.push(await settle(calls, duplicate.id));
    }
  } catch (e) {
    if (e instanceof Stop) return { kind: "left", reason: e.reason, failure: e.failure, kept, duplicates };
    throw e;
  }
  return { kind: "done", kept, duplicates };
}
