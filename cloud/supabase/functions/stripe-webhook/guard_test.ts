import { assert, assertEquals, assertRejects } from "@std/assert";
import { resolveCatalog, TERMS_VERSION, WORDS } from "../_shared/price_catalog.ts";
import {
  ENDED_STATUSES,
  type Failure,
  type GuardCalls,
  type GuardResult,
  GuardTransient,
  isEnded,
  LEFT,
  type Listed,
  listSubscriptions,
  refundKey,
  runGuard,
} from "./guard.ts";
import { GuardStripeError, type Outcome } from "./guard_stripe.ts";
import { entitlementFromSubscription } from "./handler.ts";
import { SubscriptionReadError } from "./subscription_read.ts";

// deno-lint-ignore no-explicit-any
type Json = any;

// Invented ids only: no real account, customer or payment.
const ACCOUNT = "00000000-0000-4000-8000-00000000000a";
const OTHER_ACCOUNT = "00000000-0000-4000-8000-00000000000b";
const CUSTOMER = "cus_T1";

/** A subscription as Stripe shows it, live and on this account unless `extra` says otherwise. */
function sub(id: string, created: number, extra: Record<string, unknown> = {}): Json {
  return {
    id,
    object: "subscription",
    status: "active",
    created,
    cancel_at_period_end: false,
    customer: CUSTOMER,
    metadata: { account_id: ACCOUNT },
    items: { data: [{ price: { id: "price_test_four_weekly" } }] },
    ...extra,
  };
}

interface Payment {
  amount: number;
  refunded: number;
}

/**
 * An invented Stripe, in memory. It keeps every call in `log`, in order, and answers from its maps.
 * `fail(name, ...)` queues what the next calls of that name do instead: an error is thrown; a
 * function is run first (it may change the world, then throw). `name` is a call name ("refund") or a
 * call name and an id ("fetch sub_A"), the second matched first.
 */
class World implements GuardCalls {
  log: string[] = [];
  listed: Json[] = [];
  fresh = new Map<string, Json>();
  invoices = new Map<string, Json[]>();
  paymentsOfInvoice = new Map<string, Json[]>();
  payments = new Map<string, Payment>();
  private failures = new Map<string, unknown[]>();

  constructor(...subs: Json[]) {
    for (const s of subs) this.add(s);
  }

  /** Listed and readable by id, the same object state in both. */
  add(s: Json): this {
    this.listed.push(structuredClone(s));
    this.fresh.set(s.id, structuredClone(s));
    return this;
  }

  /** A paid invoice of `subId` and the payment behind it. */
  paid(subId: string, invoiceId: string, paymentId: string, amount: number, refunded = 0): this {
    const list = this.invoices.get(subId) ?? [];
    list.push({
      id: invoiceId,
      object: "invoice",
      status: "paid",
      amount_paid: amount,
      parent: { subscription_details: { subscription: subId } },
    });
    this.invoices.set(subId, list);
    if (amount > 0) {
      this.paymentsOfInvoice.set(invoiceId, [
        {
          object: "invoice_payment",
          status: "paid",
          payment: { type: "payment_intent", payment_intent: paymentId },
        },
      ]);
      this.payments.set(paymentId, { amount, refunded });
    }
    return this;
  }

  fail(name: string, ...what: unknown[]): this {
    this.failures.set(name, [...(this.failures.get(name) ?? []), ...what]);
    return this;
  }

  private async take(name: string, id: string): Promise<void> {
    for (const key of [`${name} ${id}`, name]) {
      const queue = this.failures.get(key);
      if (queue && queue.length > 0) {
        const next = queue.shift();
        if (typeof next === "function") await next();
        else throw next;
        return;
      }
    }
  }

  async listSubscriptions(customerId: string): Promise<unknown> {
    this.log.push(`list ${customerId}`);
    await this.take("list", customerId);
    return { object: "list", data: structuredClone(this.listed), has_more: false };
  }

  async fetchSubscription(id: string): Promise<Json | null> {
    this.log.push(`fetch ${id}`);
    await this.take("fetch", id);
    const s = this.fresh.get(id);
    return s ? structuredClone(s) : null;
  }

  async paidInvoices(subscriptionId: string): Promise<unknown> {
    this.log.push(`invoices ${subscriptionId}`);
    await this.take("invoices", subscriptionId);
    return {
      object: "list",
      data: structuredClone(this.invoices.get(subscriptionId) ?? []),
      has_more: false,
    };
  }

  async invoicePayments(invoiceId: string): Promise<unknown> {
    this.log.push(`invoice payments ${invoiceId}`);
    await this.take("invoice payments", invoiceId);
    return {
      object: "list",
      data: structuredClone(this.paymentsOfInvoice.get(invoiceId) ?? []),
      has_more: false,
    };
  }

  async readPayment(paymentId: string): Promise<unknown> {
    this.log.push(`payment ${paymentId}`);
    await this.take("payment", paymentId);
    const p = this.payments.get(paymentId);
    if (!p) return null;
    return {
      id: paymentId,
      object: "payment_intent",
      latest_charge: { object: "charge", amount: p.amount, amount_refunded: p.refunded },
    };
  }

  async refund(paymentId: string, amount: number, key: string): Promise<void> {
    this.log.push(`refund ${paymentId} ${amount} ${key}`);
    await this.take("refund", paymentId);
    const p = this.payments.get(paymentId);
    // Stripe's cap (U3): never more than remains.
    if (!p || amount > p.amount - p.refunded) throw new GuardStripeError(400, null);
    p.refunded += amount;
  }

  async mark(subscriptionId: string, outcome: Outcome): Promise<void> {
    this.log.push(`mark ${subscriptionId} ${outcome}`);
    await this.take("mark", subscriptionId);
    const s = this.fresh.get(subscriptionId);
    if (s) s.metadata = { ...s.metadata, knowlu_duplicate: outcome };
  }

  async cancel(subscriptionId: string): Promise<void> {
    this.log.push(`cancel ${subscriptionId}`);
    await this.take("cancel", subscriptionId);
    const s = this.fresh.get(subscriptionId);
    // U11: a second DELETE is refused with `resource_missing`.
    if (!s || isEnded(s.status)) throw new GuardStripeError(404, "resource_missing");
    s.status = "canceled";
  }

  /** The calls that move money or change a subscription, in order. */
  writes(): string[] {
    return this.log.filter((l) => /^(refund|mark|cancel) /.test(l));
  }
}

/** The list, as the handler will read it, then the guard over it. */
async function guard(w: World): Promise<GuardResult> {
  const listed = await listSubscriptions(w, CUSTOMER);
  assert(listed.whole, "the invented list is whole");
  return await runGuard(ACCOUNT, listed.subscriptions, w);
}

function cancelledIds(r: GuardResult): string[] {
  return r.kind === "nothing" ? [] : r.duplicates.filter((d) => d.cancelled).map((d) => d.id);
}

function permutations<T>(xs: T[]): T[][] {
  if (xs.length <= 1) return [xs];
  return xs.flatMap((x, i) => permutations([...xs.slice(0, i), ...xs.slice(i + 1)]).map((p) => [x, ...p]));
}

const transient = () => [
  new GuardStripeError(503, null),
  new GuardStripeError(500, "api_error"),
  new GuardStripeError(429, "rate_limit"),
  new GuardStripeError("network", null),
];

Deno.test("one_live_subscription_is_never_touched", async () => {
  const w = new World(
    sub("sub_A", 200),
    sub("sub_Z", 100, { status: "canceled" }),
    sub("sub_Y", 150, { status: "incomplete_expired" }),
  );
  assertEquals(await guard(w), { kind: "nothing" });
  assertEquals(w.log, [`list ${CUSTOMER}`]);
});

Deno.test("the_earliest_is_kept_whatever_the_lists_order", async () => {
  for (const order of permutations([sub("sub_C", 300), sub("sub_A", 100), sub("sub_B", 200)])) {
    const w = new World(...order);
    const r = await guard(w);
    assert(r.kind === "done", JSON.stringify(r));
    assertEquals(r.kept.id, "sub_A");
    assertEquals(cancelledIds(r), ["sub_B", "sub_C"]);
    assert(!w.writes().some((l) => l.includes("sub_A")), w.log.join("\n"));
  }
});

Deno.test("a_tie_on_created_goes_to_the_smaller_id", async () => {
  for (const order of permutations([sub("sub_B", 100), sub("sub_A", 100)])) {
    const r = await guard(new World(...order));
    assert(r.kind === "done");
    assertEquals(r.kept.id, "sub_A");
    assertEquals(cancelledIds(r), ["sub_B"]);
  }
});

Deno.test("a_subscription_without_this_accounts_id_is_never_counted_or_cancelled", async () => {
  // Earlier than ours, live, on the same customer: one without any account id, one with another's.
  const strangers = [
    sub("sub_X", 50, { metadata: {} }),
    sub("sub_W", 60, { metadata: { account_id: OTHER_ACCOUNT } }),
    sub("sub_V", 70, { metadata: undefined }),
  ];
  const alone = new World(...strangers, sub("sub_A", 100));
  assertEquals(await guard(alone), { kind: "nothing" });
  assertEquals(alone.writes(), []);

  const two = new World(...strangers, sub("sub_A", 100), sub("sub_B", 200));
  const r = await guard(two);
  assert(r.kind === "done");
  assertEquals(r.kept.id, "sub_A");
  assertEquals(cancelledIds(r), ["sub_B"]);
  for (const s of ["sub_X", "sub_W", "sub_V"]) assert(!two.log.some((l) => l.includes(s)), s);
});

Deno.test("nothing_happens_unless_the_kept_one_is_active_or_trialing_and_not_cancelling", async () => {
  const cases: [Record<string, unknown>, string][] = [
    [{ status: "past_due" }, LEFT.notLive],
    [{ status: "unpaid" }, LEFT.notLive],
    [{ status: "incomplete" }, LEFT.notLive],
    [{ status: "paused" }, LEFT.notLive],
    [{ cancel_at_period_end: true }, LEFT.cancelling],
    [{ status: "trialing", cancel_at_period_end: true }, LEFT.cancelling],
  ];
  for (const [kept, reason] of cases) {
    const w = new World(sub("sub_A", 100, kept), sub("sub_B", 200));
    const r = await guard(w);
    assertEquals(r.kind, "left", JSON.stringify(kept));
    assert(r.kind === "left");
    assertEquals(r.reason, reason);
    assertEquals(r.duplicates, []);
    assertEquals(w.log, [`list ${CUSTOMER}`], JSON.stringify(kept));
  }
  // `trialing` is as good as `active`.
  const trial = await guard(new World(sub("sub_A", 100, { status: "trialing" }), sub("sub_B", 200)));
  assertEquals(cancelledIds(trial), ["sub_B"]);
});

Deno.test("a_kept_one_that_reads_ended_on_its_own_read_cancels_nothing", async () => {
  const cases: [Json | null, string, unknown][] = [
    [sub("sub_A", 100, { status: "canceled" }), LEFT.notLive, null],
    [sub("sub_A", 100, { status: "past_due" }), LEFT.notLive, null],
    [sub("sub_A", 100, { cancel_at_period_end: true }), LEFT.cancelling, null],
    [null, LEFT.refusedRead, { step: "re-read", what: 404, code: null }],
  ];
  for (const [read, reason, failure] of cases) {
    const w = new World(sub("sub_A", 100), sub("sub_B", 200));
    if (read === null) w.fresh.delete("sub_A");
    else w.fresh.set("sub_A", read);
    const r = await guard(w);
    assert(r.kind === "left", JSON.stringify(r));
    assertEquals(r.reason, reason);
    assertEquals(r.failure, failure);
    assertEquals(r.duplicates, []);
    assertEquals(w.log, [`list ${CUSTOMER}`, "fetch sub_A"]);
  }
});

Deno.test("a_duplicate_that_reads_ended_on_its_own_read_is_left_alone", async () => {
  for (const read of [{ status: "canceled" }, { status: "incomplete_expired" }, { metadata: {} }]) {
    const w = new World(sub("sub_A", 100), sub("sub_B", 200));
    w.fresh.set("sub_B", sub("sub_B", 200, read));
    const r = await guard(w);
    assert(r.kind === "done", JSON.stringify(read));
    assertEquals(r.duplicates, []);
    assertEquals(w.log, [`list ${CUSTOMER}`, "fetch sub_A", "fetch sub_B"]);
  }
  // Only that one: a later live duplicate is still cancelled.
  const w = new World(sub("sub_A", 100), sub("sub_B", 200), sub("sub_C", 300));
  w.fresh.set("sub_B", sub("sub_B", 200, { status: "canceled" }));
  assertEquals(cancelledIds(await guard(w)), ["sub_C"]);
  assert(!w.writes().some((l) => l.includes("sub_B")));
});

Deno.test("a_transient_reread_failure_is_502_and_a_definite_one_changes_nothing", async () => {
  const reads = (what: number | "network") => new SubscriptionReadError(what);
  for (const who of ["sub_A", "sub_B"]) {
    for (const e of [reads(503), reads(500), reads(429), reads("network")]) {
      const w = new World(sub("sub_A", 100), sub("sub_B", 200)).fail(`fetch ${who}`, e);
      const thrown = await assertRejects(() => guard(w), GuardTransient);
      assertEquals(thrown.failure, { step: "re-read", what: e.what, code: null });
      assertEquals(w.writes(), [], `${who} ${e.what}`);
    }
    for (const e of [reads(400), reads(403), reads(401)]) {
      const w = new World(sub("sub_A", 100), sub("sub_B", 200)).fail(`fetch ${who}`, e);
      const r = await guard(w);
      assert(r.kind === "left", `${who} ${e.what}`);
      assertEquals(r.reason, LEFT.refusedRead);
      assertEquals(r.failure, { step: "re-read", what: e.what, code: null });
      assertEquals(w.writes(), []);
    }
  }
  // A duplicate Stripe has no record of (404) is a definite answer too.
  const gone = new World(sub("sub_A", 100), sub("sub_B", 200));
  gone.fresh.delete("sub_B");
  const r = await guard(gone);
  assert(r.kind === "left");
  assertEquals(r.failure, { step: "re-read", what: 404, code: null });
  assertEquals(gone.writes(), []);
});

Deno.test("a_reread_that_answers_2xx_with_a_body_that_is_not_a_subscription_is_transient", async () => {
  // Plan 2.4 (a): `subscriptionReader` throws its 2xx status for such a body.
  for (const who of ["sub_A", "sub_B"]) {
    const w = new World(sub("sub_A", 100), sub("sub_B", 200)).fail(
      `fetch ${who}`,
      new SubscriptionReadError(200),
    );
    const thrown = await assertRejects(() => guard(w), GuardTransient);
    assertEquals(thrown.failure.what, 200);
    assertEquals(w.writes(), []);
  }
});

Deno.test("the_steps_run_reread_then_refund_then_mark_then_cancel", async () => {
  const w = new World(sub("sub_A", 100), sub("sub_B", 200)).paid("sub_B", "in_B1", "pi_B1", 1299);
  const r = await guard(w);
  assertEquals(w.log, [
    `list ${CUSTOMER}`,
    "fetch sub_A",
    "fetch sub_B",
    "invoices sub_B",
    "invoice payments in_B1",
    "payment pi_B1",
    "refund pi_B1 1299 knowlu_duplicate_pi_B1_1299",
    "mark sub_B refunded",
    "cancel sub_B",
  ]);
  assert(r.kind === "done");
  assertEquals(r.kept.id, "sub_A");
  assertEquals(r.duplicates, [{
    id: "sub_B",
    outcome: "refunded",
    refundRefused: null,
    markRefused: null,
    cancelled: true,
    cancelRefused: null,
  }]);
});

Deno.test("a_trial_duplicate_is_cancelled_with_nothing_refunded", async () => {
  const trialing = { status: "trialing" };
  const worlds = [
    // A trial: its first invoice is for nothing.
    new World(sub("sub_A", 100, trialing), sub("sub_B", 200, trialing)).paid("sub_B", "in_B1", "pi_B1", 0),
    // A 100% promotion code: active, and its invoice is for nothing.
    new World(sub("sub_A", 100), sub("sub_B", 200)).paid("sub_B", "in_B1", "pi_B1", 0),
    // No paid invoice at all.
    new World(sub("sub_A", 100, trialing), sub("sub_B", 200, trialing)),
  ];
  for (const w of worlds) {
    const r = await guard(w);
    assert(r.kind === "done");
    assertEquals(r.duplicates.map((d) => [d.id, d.outcome, d.cancelled]), [[
      "sub_B",
      "nothing_charged",
      true,
    ]]);
    assertEquals(w.writes(), ["mark sub_B nothing_charged", "cancel sub_B"]);
    assert(!w.log.some((l) => l.startsWith("payment ") || l.startsWith("invoice payments ")));
  }
});

Deno.test("a_paid_duplicate_is_refunded_once_per_payment", async () => {
  const two = () =>
    new World(sub("sub_A", 100), sub("sub_B", 200))
      .paid("sub_B", "in_B1", "pi_B1", 1299)
      .paid("sub_B", "in_B2", "pi_B2", 1299);
  const w = two();
  const r = await guard(w);
  assertEquals(w.writes(), [
    "refund pi_B1 1299 knowlu_duplicate_pi_B1_1299",
    "refund pi_B2 1299 knowlu_duplicate_pi_B2_1299",
    "mark sub_B refunded",
    "cancel sub_B",
  ]);
  assert(r.kind === "done");
  assertEquals(r.duplicates[0].outcome, "refunded");

  // A run that stops after sending a refund Stripe never received; the next run reads the same
  // remainder and sends the same key.
  const lost = two().fail("refund pi_B1", new GuardStripeError("network", null));
  await assertRejects(() => guard(lost), GuardTransient);
  await guard(lost);
  const keys = lost.log.filter((l) => l.startsWith("refund pi_B1"));
  assertEquals(keys, [
    "refund pi_B1 1299 knowlu_duplicate_pi_B1_1299",
    "refund pi_B1 1299 knowlu_duplicate_pi_B1_1299",
  ]);
  assertEquals(lost.payments.get("pi_B1"), { amount: 1299, refunded: 1299 });
  assertEquals(lost.payments.get("pi_B2"), { amount: 1299, refunded: 1299 });

  assertEquals(refundKey("pi_B1", 1299), "knowlu_duplicate_pi_B1_1299");
});

Deno.test("an_already_refunded_payment_is_not_refunded_again", async () => {
  const w = new World(sub("sub_A", 100), sub("sub_B", 200)).paid("sub_B", "in_B1", "pi_B1", 1299, 1299);
  const r = await guard(w);
  assertEquals(w.writes(), ["mark sub_B refunded", "cancel sub_B"]);
  assert(r.kind === "done");
  assertEquals(r.duplicates[0].outcome, "refunded");
});

Deno.test("a_partly_refunded_payment_gets_only_its_remainder", async () => {
  const w = new World(sub("sub_A", 100), sub("sub_B", 200)).paid("sub_B", "in_B1", "pi_B1", 8437, 2000);
  await guard(w);
  assertEquals(w.writes(), [
    "refund pi_B1 6437 knowlu_duplicate_pi_B1_6437",
    "mark sub_B refunded",
    "cancel sub_B",
  ]);
  assertEquals(w.payments.get("pi_B1"), { amount: 8437, refunded: 8437 });
});

Deno.test("a_transient_refund_failure_stops_before_the_mark", async () => {
  const errors = [
    ...transient(),
    // U3: the same key at once from two calls; Stripe documents it as a 409.
    new GuardStripeError(409, "idempotency_key_in_use"),
    new GuardStripeError(400, "idempotency_key_in_use"),
  ];
  for (const e of errors) {
    const w = new World(sub("sub_A", 100), sub("sub_B", 200)).paid("sub_B", "in_B1", "pi_B1", 1299).fail(
      "refund",
      e,
    );
    const thrown = await assertRejects(() => guard(w), GuardTransient);
    assertEquals(thrown.failure, { step: "refund", what: e.what, code: e.code });
    assertEquals(w.writes(), ["refund pi_B1 1299 knowlu_duplicate_pi_B1_1299"], `${e.what} ${e.code}`);
  }
});

Deno.test("a_definite_refund_refusal_is_read_again", async () => {
  // Refunded elsewhere between the read and the refund: nothing left on the read after.
  const elsewhere = new World(sub("sub_A", 100), sub("sub_B", 200)).paid("sub_B", "in_B1", "pi_B1", 1299);
  elsewhere.fail("refund", () => {
    elsewhere.payments.get("pi_B1")!.refunded = 1299;
    throw new GuardStripeError(400, "charge_already_refunded");
  });
  const r1 = await guard(elsewhere);
  assertEquals(elsewhere.log.slice(-5), [
    "payment pi_B1",
    "refund pi_B1 1299 knowlu_duplicate_pi_B1_1299",
    "payment pi_B1",
    "mark sub_B refunded",
    "cancel sub_B",
  ]);
  assert(r1.kind === "done");
  assertEquals(r1.duplicates[0].outcome, "refunded");
  assertEquals(r1.duplicates[0].refundRefused, {
    step: "refund",
    what: 400,
    code: "charge_already_refunded",
  });
  assertEquals(r1.duplicates[0].cancelled, true);

  // Disputed: refused, and the money is still there.
  const disputed = new World(sub("sub_A", 100), sub("sub_B", 200)).paid("sub_B", "in_B1", "pi_B1", 1299)
    .fail("refund", new GuardStripeError(400, "charge_disputed"));
  const r2 = await guard(disputed);
  assertEquals(disputed.writes(), [
    "refund pi_B1 1299 knowlu_duplicate_pi_B1_1299",
    "mark sub_B held",
    "cancel sub_B",
  ]);
  assert(r2.kind === "done");
  assertEquals(r2.duplicates[0].outcome, "held");
  assertEquals(r2.duplicates[0].refundRefused, { step: "refund", what: 400, code: "charge_disputed" });

  // A key without the refund right.
  const forbidden = new World(sub("sub_A", 100), sub("sub_B", 200)).paid("sub_B", "in_B1", "pi_B1", 1299)
    .fail("refund", new GuardStripeError(403, null));
  const r3 = await guard(forbidden);
  assert(r3.kind === "done");
  assertEquals(r3.duplicates[0].outcome, "held");
  assertEquals(forbidden.log.filter((l) => l.startsWith("refund ")).length, 1);
});

Deno.test("a_definite_payment_read_before_a_refund_changes_nothing_more", async () => {
  // Plan 2.4 (g), with the invoice reads beside it (note §5).
  const cases: [string, unknown, Json][] = [
    ["invoices", new GuardStripeError(403, null), { step: "read the invoices", what: 403, code: null }],
    ["invoice payments", new GuardStripeError(404, "resource_missing"), {
      step: "read the invoices",
      what: 404,
      code: "resource_missing",
    }],
    ["payment", new GuardStripeError(403, null), { step: "read the invoices", what: 403, code: null }],
    ["payment", new GuardStripeError("bad input", null), {
      step: "read the invoices",
      what: "bad input",
      code: null,
    }],
  ];
  for (const [call, e, failure] of cases) {
    const w = new World(sub("sub_A", 100), sub("sub_B", 200)).paid("sub_B", "in_B1", "pi_B1", 1299).fail(
      call,
      e,
    );
    const r = await guard(w);
    assert(r.kind === "left", call);
    assertEquals(r.reason, LEFT.refusedRead);
    assertEquals(r.failure, failure);
    assertEquals(r.duplicates, []);
    assertEquals(w.writes(), [], call);
  }
  // Transient, the same reads: 502 before the mark.
  for (const call of ["invoices", "invoice payments", "payment"]) {
    for (const e of transient()) {
      const w = new World(sub("sub_A", 100), sub("sub_B", 200)).paid("sub_B", "in_B1", "pi_B1", 1299).fail(
        call,
        e,
      );
      const thrown = await assertRejects(() => guard(w), GuardTransient);
      assertEquals(thrown.failure.step, "read the invoices");
      assertEquals(w.writes(), []);
    }
  }
});

Deno.test("a_paid_invoice_that_cannot_be_tied_to_a_refundable_payment_changes_nothing", async () => {
  const unreadable: Failure = { step: "read the invoices", what: "unreadable", code: null };
  const worlds: [string, World][] = [];
  const base = () => new World(sub("sub_A", 100), sub("sub_B", 200)).paid("sub_B", "in_B1", "pi_B1", 1299);
  let w = base();
  w.paymentsOfInvoice.set("in_B1", []);
  worlds.push(["no paid payment", w]);
  w = base();
  w.paymentsOfInvoice.set("in_B1", [{ status: "paid", payment: { type: "charge", charge: "ch_B1" } }]);
  worlds.push(["a payment of another kind", w]);
  w = base();
  w.invoices.get("sub_B")![0].parent.subscription_details.subscription = "sub_A";
  worlds.push(["an invoice of another subscription", w]);
  w = base();
  w.invoices.get("sub_B")![0].amount_paid = "1299";
  worlds.push(["an amount that is not a number", w]);
  w = base();
  w.payments.delete("pi_B1");
  worlds.push(["a payment that reads as nothing", w]);
  w = base();
  w.payments.set("pi_B1", { amount: 1299, refunded: 1300 });
  worlds.push(["more refunded than paid", w]);
  for (const [name, world] of worlds) {
    const r = await guard(world);
    assert(r.kind === "left", name);
    assertEquals(r.reason, LEFT.refusedRead, name);
    assertEquals(r.failure, unreadable, name);
    assertEquals(world.writes(), [], name);
  }
});

Deno.test("a_definite_payment_read_after_a_refused_refund_is_held_and_the_mark_and_cancel_go_ahead", async () => {
  const w = new World(sub("sub_A", 100), sub("sub_B", 200)).paid("sub_B", "in_B1", "pi_B1", 1299)
    .fail("refund", new GuardStripeError(400, "charge_disputed"))
    .fail("payment", () => undefined, new GuardStripeError(403, null));
  const r = await guard(w);
  assertEquals(w.writes(), [
    "refund pi_B1 1299 knowlu_duplicate_pi_B1_1299",
    "mark sub_B held",
    "cancel sub_B",
  ]);
  assert(r.kind === "done");
  assertEquals(r.duplicates[0].outcome, "held");
  assertEquals(r.duplicates[0].cancelled, true);

  // Transient, that read: 502 before the mark.
  const t = new World(sub("sub_A", 100), sub("sub_B", 200)).paid("sub_B", "in_B1", "pi_B1", 1299)
    .fail("refund", new GuardStripeError(400, "charge_disputed"))
    .fail("payment", () => undefined, new GuardStripeError(503, null));
  await assertRejects(() => guard(t), GuardTransient);
  assertEquals(t.writes(), ["refund pi_B1 1299 knowlu_duplicate_pi_B1_1299"]);
});

Deno.test("a_definite_mark_refusal_is_reported_and_the_cancel_still_runs", async () => {
  const w = new World(sub("sub_A", 100), sub("sub_B", 200)).paid("sub_B", "in_B1", "pi_B1", 1299)
    .fail("mark", new GuardStripeError(403, null));
  const r = await guard(w);
  assertEquals(w.writes(), [
    "refund pi_B1 1299 knowlu_duplicate_pi_B1_1299",
    "mark sub_B refunded",
    "cancel sub_B",
  ]);
  assert(r.kind === "done");
  assertEquals(r.duplicates, [{
    id: "sub_B",
    outcome: "refunded",
    refundRefused: null,
    markRefused: { step: "mark", what: 403, code: null },
    cancelled: true,
    cancelRefused: null,
  }]);
});

Deno.test("a_transient_mark_or_cancel_failure_is_502", async () => {
  for (const e of transient()) {
    const m = new World(sub("sub_A", 100), sub("sub_B", 200)).fail("mark", e);
    const thrown = await assertRejects(() => guard(m), GuardTransient);
    assertEquals(thrown.failure.step, "mark");
    assertEquals(m.writes(), ["mark sub_B nothing_charged"]);

    const c = new World(sub("sub_A", 100), sub("sub_B", 200)).fail("cancel", e);
    const t = await assertRejects(() => guard(c), GuardTransient);
    assertEquals(t.failure, { step: "cancel", what: e.what, code: e.code });
    // Read again after the refusal, and still live.
    assertEquals(c.log.slice(-2), ["cancel sub_B", "fetch sub_B"]);
  }
});

Deno.test("a_refused_cancel_on_a_subscription_that_has_ended_counts_as_done", async () => {
  // U11: the second DELETE of a cancelled subscription.
  const twice = new World(sub("sub_A", 100), sub("sub_B", 200)).fail("cancel", () => {
    twice.fresh.get("sub_B").status = "canceled";
  });
  const r = await guard(twice);
  assertEquals(twice.log.slice(-2), ["cancel sub_B", "fetch sub_B"]);
  assert(r.kind === "done");
  assertEquals(r.duplicates[0].cancelled, true);
  assertEquals(r.duplicates[0].cancelRefused, null);

  // A refusal whose answer was lost, the cancel landed all the same.
  const lost = new World(sub("sub_A", 100), sub("sub_B", 200)).fail("cancel", () => {
    lost.fresh.get("sub_B").status = "canceled";
    throw new GuardStripeError("network", null);
  });
  const r2 = await guard(lost);
  assert(r2.kind === "done");
  assertEquals(r2.duplicates[0].cancelled, true);
});

Deno.test("a_definite_cancel_refusal_is_left_by_hand_without_a_5xx", async () => {
  const w = new World(sub("sub_A", 100), sub("sub_B", 200)).fail("cancel", new GuardStripeError(403, null));
  const r = await guard(w);
  assert(r.kind === "done");
  assertEquals(r.duplicates, [{
    id: "sub_B",
    outcome: "nothing_charged",
    refundRefused: null,
    markRefused: null,
    cancelled: false,
    cancelRefused: { step: "cancel", what: 403, code: null },
  }]);
  // The read after it is definite too: still left by hand, never a 5xx.
  const both = new World(sub("sub_A", 100), sub("sub_B", 200))
    .fail("cancel", new GuardStripeError(403, null))
    .fail("fetch sub_B", () => undefined, new SubscriptionReadError(403));
  const r2 = await guard(both);
  assert(r2.kind === "done");
  assertEquals(r2.duplicates[0].cancelled, false);
  // A transient read after a definite refusal: 502, so the next delivery reads again.
  const flaky = new World(sub("sub_A", 100), sub("sub_B", 200))
    .fail("cancel", new GuardStripeError(403, null))
    .fail("fetch sub_B", () => undefined, new SubscriptionReadError(503));
  const thrown = await assertRejects(() => guard(flaky), GuardTransient);
  assertEquals(thrown.failure.step, "re-read");
});

Deno.test("a_list_that_is_not_whole_changes_nothing", async () => {
  const bodies: unknown[] = [
    null,
    [],
    "list",
    { object: "list", data: [], has_more: true },
    { object: "list", data: [] },
    { object: "list", data: {}, has_more: false },
    { object: "list", data: [null], has_more: false },
    { object: "list", data: [{ ...sub("sub_A", 1), id: "cus_A" }], has_more: false },
    { object: "list", data: [{ ...sub("sub_A", 1), id: 5 }], has_more: false },
    { object: "list", data: [{ ...sub("sub_A", 1), status: undefined }], has_more: false },
    { object: "list", data: [{ ...sub("sub_A", 1), created: "1" }], has_more: false },
  ];
  for (const body of bodies) {
    const calls = { ...new World(), listSubscriptions: () => Promise.resolve(body) } as unknown as GuardCalls;
    const got = await listSubscriptions(calls, CUSTOMER);
    assertEquals(got, { whole: false, reason: LEFT.notWhole, failure: null }, JSON.stringify(body));
  }
  // A definite refusal of the list: the same, with its status.
  const refused = new World(sub("sub_A", 100), sub("sub_B", 200)).fail(
    "list",
    new GuardStripeError(403, null),
  );
  assertEquals(await listSubscriptions(refused, CUSTOMER), {
    whole: false,
    reason: LEFT.refusedRead,
    failure: { step: "list", what: 403, code: null },
  });
  assertEquals(refused.log, [`list ${CUSTOMER}`]);
  // Transient: 502.
  for (const e of transient()) {
    const w = new World(sub("sub_A", 100), sub("sub_B", 200)).fail("list", e);
    const thrown = await assertRejects(() => listSubscriptions(w, CUSTOMER), GuardTransient);
    assertEquals(thrown.failure, { step: "list", what: e.what, code: e.code });
  }
});

Deno.test("three_live_cancels_the_two_later", async () => {
  const w = new World(sub("sub_A", 100), sub("sub_B", 200), sub("sub_C", 300))
    .paid("sub_B", "in_B1", "pi_B1", 1299)
    .paid("sub_C", "in_C1", "pi_C1", 8437);
  const r = await guard(w);
  assert(r.kind === "done");
  assertEquals(r.duplicates.map((d) => [d.id, d.outcome, d.cancelled]), [
    ["sub_B", "refunded", true],
    ["sub_C", "refunded", true],
  ]);
  assertEquals(w.writes(), [
    "refund pi_B1 1299 knowlu_duplicate_pi_B1_1299",
    "mark sub_B refunded",
    "cancel sub_B",
    "refund pi_C1 8437 knowlu_duplicate_pi_C1_8437",
    "mark sub_C refunded",
    "cancel sub_C",
  ]);
  assertEquals(w.fresh.get("sub_A").status, "active");
});

Deno.test("deliveries_that_see_different_lists_never_cancel_the_earliest", async () => {
  const all = [sub("sub_A", 100), sub("sub_B", 200), sub("sub_C", 300)];
  const subsets = [[0], [1], [2], [0, 1], [0, 2], [1, 2], [0, 1, 2]];
  for (const pick of subsets) {
    for (const order of permutations(pick.map((i) => all[i]))) {
      // A lagging list: it shows only some, but every one reads live by id.
      const w = new World(...all);
      w.listed = structuredClone(order);
      const r = await guard(w);
      assert(!cancelledIds(r).includes("sub_A"), JSON.stringify(order.map((s) => s.id)));
      assert(!w.writes().some((l) => l.includes("sub_A")));
      // What it does cancel is never the earliest it saw.
      const earliest = [...order].sort((a, b) => a.created - b.created)[0].id;
      assert(!cancelledIds(r).includes(earliest));
    }
  }
});

Deno.test("the_ended_statuses_are_the_ones_the_row_calls_canceled", async () => {
  assertEquals([...ENDED_STATUSES], ["canceled", "incomplete_expired"]);
  const catalog = resolveCatalog(
    { termsVersion: TERMS_VERSION, selling: [], kept: [], words: WORDS },
    () => undefined,
  );
  const statuses = [
    "active",
    "trialing",
    "past_due",
    "unpaid",
    "incomplete",
    "incomplete_expired",
    "canceled",
    "paused",
    "",
    "something_new",
  ];
  for (const status of statuses) {
    const row = entitlementFromSubscription({ status, items: { data: [] } }, catalog);
    assertEquals(isEnded(status), row.status === "canceled", status);
  }
  const text = await Deno.readTextFile(new URL("./guard.ts", import.meta.url));
  assert(!/from\s+"\.\/handler\.ts"/.test(text), "guard.ts does not import handler.ts");
  assert(!/console\./.test(text), "guard.ts logs nothing; the handler writes the one line");
});

Deno.test("a_listed_subscription_carries_what_the_handler_needs", async () => {
  const w = new World(sub("sub_A", 100, { status: "trialing", cancel_at_period_end: true }));
  const got = await listSubscriptions(w, CUSTOMER);
  assert(got.whole);
  const one: Listed = got.subscriptions[0];
  assertEquals(
    [one.id, one.status, one.created, one.accountId, one.cancelAtPeriodEnd],
    ["sub_A", "trialing", 100, ACCOUNT, true],
  );
  assertEquals(one.subscription.items.data[0].price.id, "price_test_four_weekly");
});
