/**
 * The second-subscription guard's Stripe calls (guard note G6, G11), each its own request: the
 * customer's subscription list, a duplicate's paid invoices and the payments behind them, a payment
 * read, the refund, the metadata mark and the immediate cancel. Every call sends the key and the
 * pinned `Stripe-Version`; only the refund sends an idempotency key.
 *
 * Why not the shared helpers: one turns every refusal into a single 502 with no status, and the guard
 * must tell a transient refusal from a definite one (G4); it also writes its own log line, and these
 * calls log nothing (G10). Neither has a `DELETE` nor sends an idempotency key.
 *
 * **Nothing is logged here.** A refusal throws a `GuardStripeError` carrying the HTTP status (or
 * "network"), and Stripe's `error.code` only when it is lower-case words and underscores, as Stripe's
 * codes are and an id never is. Stripe's body can echo an address and names the ids it refused, and a
 * network error's message names the URL, which names an id: neither reaches the error. The handler
 * writes the one line (G10).
 *
 * Every id is checked against the guard's own shapes before it goes into a path, a query or a form,
 * and a value that fails is thrown as "bad input" before any request.
 *
 * Paths and parameters are the G0 sandbox read's (2026-12-02, API `2025-03-31.basil`): a paid invoice
 * names no payment itself, `GET /v1/invoice_payments?invoice=` does, and the payment intent's
 * `latest_charge` gives what was paid and what is refunded; a refund is `POST /v1/refunds` with
 * `payment_intent`; `DELETE /v1/subscriptions/<id>` with `invoice_now=false` and `prorate=false`
 * makes no invoice and no proration.
 */
import { formEncode, STRIPE_API_VERSION } from "../_shared/stripe.ts";

/** The one metadata key the guard writes on a duplicate (G6 step 2). */
export const MARK_KEY = "knowlu_duplicate";

/** What happened to a duplicate's money: the mark's three values (G6). */
export type Outcome = "nothing_charged" | "refunded" | "held";
const OUTCOMES: readonly Outcome[] = ["nothing_charged", "refunded", "held"];

/** The guard's own id shapes (G11; not the delete's, which would tie the deploys to `account/`). */
const SUBSCRIPTION_ID = /^sub_[A-Za-z0-9]+$/;
const CUSTOMER_ID = /^cus_[A-Za-z0-9]+$/;
const INVOICE_ID = /^in_[A-Za-z0-9]+$/;
/** G0: a paid invoice's payment is a payment intent. */
const PAYMENT_ID = /^pi_[A-Za-z0-9]+$/;
/** Stripe accepts up to 255 characters; the guard's keys are letters, digits and underscores. */
const IDEMPOTENCY_KEY = /^[A-Za-z0-9_]{1,255}$/;
/** Stripe's codes are lower-case words joined by `_`. Anything else could carry what Stripe echoed. */
const STRIPE_CODE = /^[a-z]+(?:_[a-z]+)*$/;

const API = "https://api.stripe.com";
const LIST_LIMIT = 100;

export class GuardStripeError extends Error {
  constructor(readonly what: number | "network" | "bad input", readonly code: string | null) {
    super(`the payment provider call failed (${what}${code ? `, ${code}` : ""})`);
    this.name = "GuardStripeError";
  }
}

/** Stripe's `error.code`, kept only when it has Stripe's shape. The body is never read further. */
function codeOf(text: string): string | null {
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return null;
  }
  const error = typeof parsed === "object" && parsed !== null ? (parsed as { error?: unknown }).error : null;
  const code = typeof error === "object" && error !== null ? (error as { code?: unknown }).code : null;
  return typeof code === "string" && code.length <= 64 && STRIPE_CODE.test(code) ? code : null;
}

function checked(id: string, shape: RegExp): string {
  if (typeof id !== "string" || !shape.test(id)) throw new GuardStripeError("bad input", null);
  return id;
}

export interface GuardStripe {
  /** The customer's subscriptions in Stripe's default list (ended ones left out), at most 100. */
  listSubscriptions(customerId: string): Promise<unknown>;
  /** The subscription's paid invoices, at most 100. */
  paidInvoices(subscriptionId: string): Promise<unknown>;
  /** The payments of one invoice, at most 100. */
  invoicePayments(invoiceId: string): Promise<unknown>;
  /** The payment intent, with its latest charge expanded. */
  readPayment(paymentId: string): Promise<unknown>;
  refund(paymentId: string, amount: number, idempotencyKey: string): Promise<void>;
  mark(subscriptionId: string, outcome: Outcome): Promise<void>;
  cancel(subscriptionId: string): Promise<void>;
}

/**
 * The calls over `fetchImpl`. A read answers Stripe's JSON on a 2xx, or `null` when a 2xx body is not
 * JSON; a write answers nothing on a 2xx. Anything else throws a `GuardStripeError`.
 */
export function guardStripeFrom(secret: string, fetchImpl: typeof fetch): GuardStripe {
  async function call(
    method: "GET" | "POST" | "DELETE",
    path: string,
    form: Record<string, string | number> | null,
    idempotencyKey: string | null,
  ): Promise<Response> {
    const headers: Record<string, string> = {
      authorization: `Bearer ${secret}`,
      "stripe-version": STRIPE_API_VERSION,
    };
    if (form) headers["content-type"] = "application/x-www-form-urlencoded";
    if (idempotencyKey) headers["idempotency-key"] = idempotencyKey;
    let res: Response;
    try {
      res = await fetchImpl(`${API}${path}`, { method, headers, body: form ? formEncode(form) : undefined });
    } catch {
      // The error's message names the URL, and the URL names an id: it is dropped.
      throw new GuardStripeError("network", null);
    }
    if (res.ok) return res;
    const text = await res.text().catch(() => "");
    throw new GuardStripeError(res.status, codeOf(text));
  }

  async function read(path: string): Promise<unknown> {
    const res = await call("GET", path, null, null);
    const text = await res.text().catch(() => "");
    try {
      return JSON.parse(text);
    } catch {
      return null;
    }
  }

  async function write(
    method: "POST" | "DELETE",
    path: string,
    form: Record<string, string | number> | null,
    idempotencyKey: string | null,
  ): Promise<void> {
    const res = await call(method, path, form, idempotencyKey);
    await res.body?.cancel();
  }

  // Each call is `async`, so a value refused before any request is a rejection, as a refusal is.
  return {
    listSubscriptions: async (customerId) => {
      const id = checked(customerId, CUSTOMER_ID);
      return await read(`/v1/subscriptions?customer=${id}&limit=${LIST_LIMIT}`);
    },
    paidInvoices: async (subscriptionId) => {
      const id = checked(subscriptionId, SUBSCRIPTION_ID);
      return await read(`/v1/invoices?subscription=${id}&status=paid&limit=${LIST_LIMIT}`);
    },
    invoicePayments: async (invoiceId) => {
      const id = checked(invoiceId, INVOICE_ID);
      return await read(`/v1/invoice_payments?invoice=${id}&limit=${LIST_LIMIT}`);
    },
    readPayment: async (paymentId) => {
      const id = checked(paymentId, PAYMENT_ID);
      return await read(`/v1/payment_intents/${id}?expand%5B%5D=latest_charge`);
    },
    refund: async (paymentId, amount, idempotencyKey) => {
      const id = checked(paymentId, PAYMENT_ID);
      if (!Number.isSafeInteger(amount) || amount <= 0) throw new GuardStripeError("bad input", null);
      if (typeof idempotencyKey !== "string" || !IDEMPOTENCY_KEY.test(idempotencyKey)) {
        throw new GuardStripeError("bad input", null);
      }
      await write("POST", "/v1/refunds", { payment_intent: id, amount }, idempotencyKey);
    },
    mark: async (subscriptionId, outcome) => {
      const id = checked(subscriptionId, SUBSCRIPTION_ID);
      if (!OUTCOMES.includes(outcome)) throw new GuardStripeError("bad input", null);
      // Stripe merges metadata: only this key is written, `account_id` is untouched.
      await write("POST", `/v1/subscriptions/${id}`, { [`metadata[${MARK_KEY}]`]: outcome }, null);
    },
    cancel: async (subscriptionId) => {
      const id = checked(subscriptionId, SUBSCRIPTION_ID);
      // No idempotency key: a repeat is made safe by the read after a refusal (G6 step 3, U11).
      await write("DELETE", `/v1/subscriptions/${id}?invoice_now=false&prorate=false`, null, null);
    },
  };
}
