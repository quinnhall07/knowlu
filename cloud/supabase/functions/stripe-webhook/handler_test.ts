import { assert, assertEquals } from "@std/assert";
import { hmacHex } from "../_shared/stripe.ts";
import {
  type CatalogDef,
  priceVariable,
  resolveCatalog,
  type ResolvedCatalog,
  TERMS_VERSION,
  WORDS,
} from "../_shared/price_catalog.ts";
import {
  accountIdFromEvent,
  chargeDate,
  type Deps,
  duplicateNotice,
  entitlementFromSubscription,
  handle,
  type Mail,
  subscribeConfirmation,
  trialReminder,
} from "./handler.ts";
import { type GuardStripe, GuardStripeError, MARK_KEY, type Outcome } from "./guard_stripe.ts";
import { SubscriptionReadError } from "./subscription_read.ts";

// deno-lint-ignore no-explicit-any
type Json = any;

const SECRET = "whsec_test_only_not_a_real_key";

// Every test builds its own catalog from a table here, through the catalog's resolve helper (note
// D13); none reads the real `SELLING`. One `KEPT` entry is the `stay` case: same key, other cents.
const TABLE: CatalogDef = {
  termsVersion: TERMS_VERSION,
  selling: [{ key: "yearly", cents: 8437 }, { key: "four_weekly", cents: 1299 }],
  kept: [{ key: "four_weekly", cents: 1199, rule: "stay" }],
  words: WORDS,
};
const YEARLY_ID = "price_test_yearly";
const FOUR_WEEKLY_ID = "price_test_four_weekly";
const KEPT_ID = "price_test_kept_four_weekly";

/** The test's invented environment: each entry's derived variable holds an invented id. */
function catalogOf(def: CatalogDef = TABLE, unset: string[] = []): ResolvedCatalog {
  const ids = new Map<string, string>([
    [priceVariable({ key: "yearly", cents: 8437 }), YEARLY_ID],
    [priceVariable({ key: "four_weekly", cents: 1299 }), FOUR_WEEKLY_ID],
    [priceVariable({ key: "four_weekly", cents: 1199 }), KEPT_ID],
  ]);
  // An invented entry at other cents takes the id of the same key's table entry, so the same Stripe
  // id can be made to mean another amount.
  for (const e of def.selling) {
    if (!ids.has(priceVariable(e))) {
      ids.set(priceVariable(e), e.key === "yearly" ? YEARLY_ID : FOUR_WEEKLY_ID);
    }
  }
  return resolveCatalog(def, (name) => (unset.includes(name) ? undefined : ids.get(name)));
}

/** Every test below that reaches the write path needs the same three no-op guards; this is the one
 * place their shape is written down. */
function noopGuards() {
  return {
    seenEvent: () => Promise.resolve(false),
    recordEvent: () => Promise.resolve(),
    currentUpdatedAt: () => Promise.resolve(null as string | null),
    accountExists: () => Promise.resolve(true),
  };
}

/** The catalog, and a mailer that must not be reached by any event but `trial_will_end`,
 * `checkout.session.completed` and a marked `customer.subscription.deleted` (no test using this helper
 * sends any of them). */
function billing(catalog: ResolvedCatalog = catalogOf()) {
  return {
    catalog,
    accountEmail: () => Promise.resolve("a@example.invalid" as string | null),
    sendEmail: (_m: Mail): Promise<void> => Promise.reject(new Error("no mail on this path")),
    ...guardDefaults(),
  };
}

/**
 * The guard's defaults for every test written before it (guard note §8): the stored customer is the one
 * `confirmSub` carries, Stripe lists one live subscription of the account, and the row names it. So
 * the guard finds nothing to do and G7 (f) never fires; an event whose subscription names no customer
 * is "another customer" (plan 2.4 b) and reaches no Stripe call. Any guard call past the list fails the
 * test. The listed id has Stripe's shape (the guard's list refuses any other), so it is not
 * `confirmSub`'s id: no test before the guard reads it.
 */
function guardDefaults() {
  const never = (): Promise<never> => Promise.reject(new Error("no guard call on this path"));
  return {
    accountCustomerId: () => Promise.resolve("cus_test_confirm" as string | null),
    currentSubscriptionId: () => Promise.resolve("sub_listedbydefault" as string | null),
    guard: {
      listSubscriptions: () =>
        Promise.resolve({
          object: "list",
          has_more: false,
          data: [{
            id: "sub_listedbydefault",
            object: "subscription",
            customer: "cus_test_confirm",
            metadata: { account_id: "acc-1" },
            status: "trialing",
            created: T,
            cancel_at_period_end: false,
          }],
        }),
      paidInvoices: never,
      invoicePayments: never,
      readPayment: never,
      refund: never,
      mark: never,
      cancel: never,
    },
  };
}

Deno.test("the_plan_comes_from_the_price_id", () => {
  const catalog = catalogOf();
  const sub = (id: string, recurring: Record<string, unknown>) => ({
    status: "active",
    items: { data: [{ current_period_end: 1_760_000_000, price: { id, recurring } }] },
  });
  // Both selling ids map to their keys.
  assertEquals(
    entitlementFromSubscription(sub(YEARLY_ID, { interval: "year", interval_count: 1 }), catalog).plan,
    "yearly",
  );
  assertEquals(
    entitlementFromSubscription(sub(FOUR_WEEKLY_ID, { interval: "week", interval_count: 4 }), catalog).plan,
    "four_weekly",
  );
  // (r4) A kept id, same key at other cents, maps to that key.
  assertEquals(
    entitlementFromSubscription(sub(KEPT_ID, { interval: "week", interval_count: 4 }), catalog).plan,
    "four_weekly",
  );
  // An unknown id gives null, whatever its cadence: the interval never decides the plan.
  assertEquals(
    entitlementFromSubscription(sub("price_unknown", { interval: "year", interval_count: 1 }), catalog).plan,
    null,
  );
  assertEquals(
    entitlementFromSubscription(sub("price_unknown", { interval: "week", interval_count: 4 }), catalog).plan,
    null,
  );
  assertEquals(
    entitlementFromSubscription(sub("price_unknown", { interval: "month", interval_count: 1 }), catalog).plan,
    null,
  );
  assertEquals(entitlementFromSubscription({ status: "active", items: { data: [] } }, catalog).plan, null);

  assertEquals(
    entitlementFromSubscription({
      status: "trialing",
      items: {
        data: [{
          current_period_end: 1_760_000_000,
          price: { id: FOUR_WEEKLY_ID, recurring: { interval: "week", interval_count: 4 } },
        }],
      },
    }, catalog),
    {
      plan: "four_weekly",
      status: "trialing",
      current_period_end: "2025-10-09T08:53:20.000Z",
      stripe_subscription_id: null,
      paused: false,
      started_at: null,
    },
  );
  // A paused collection leaves Stripe's own status `active`. The summer pause is gone (D10), but the
  // `paused` column and this field stay (dropping them needs a migration and buys nothing), so the
  // mapping is still pinned.
  assertEquals(
    entitlementFromSubscription({
      status: "active",
      id: "sub_1",
      pause_collection: { behavior: "void" },
      start_date: 1_700_000_000,
      items: {
        data: [{
          current_period_end: 1_760_000_000,
          price: { id: YEARLY_ID, recurring: { interval: "year", interval_count: 1 } },
        }],
      },
    }, catalog),
    {
      plan: "yearly",
      status: "active",
      current_period_end: "2025-10-09T08:53:20.000Z",
      stripe_subscription_id: "sub_1",
      paused: true,
      started_at: "2023-11-14T22:13:20.000Z",
    },
  );
  assertEquals(
    entitlementFromSubscription({ status: "unpaid", items: { data: [] } }, catalog).status,
    "past_due",
  );
  assertEquals(
    entitlementFromSubscription({ status: "incomplete_expired", items: { data: [] } }, catalog).status,
    "canceled",
  );
  assertEquals(
    entitlementFromSubscription({ status: "wat", items: { data: [] } }, catalog).status,
    "none",
  );
  // The pre-basil shape: `current_period_end` still lives on the Subscription itself, not the item.
  // An account whose events still carry it that way must keep working.
  assertEquals(
    entitlementFromSubscription({
      status: "active",
      current_period_end: 1_760_000_000,
      items: {
        data: [{ price: { id: FOUR_WEEKLY_ID, recurring: { interval: "week", interval_count: 4 } } }],
      },
    }, catalog).current_period_end,
    "2025-10-09T08:53:20.000Z",
  );
});

Deno.test("the account id comes from a subscription's own metadata, the basil invoice location, the older invoice location, the client reference, or nothing", () => {
  assertEquals(accountIdFromEvent({ data: { object: { metadata: { account_id: "acc-1" } } } }), "acc-1");
  assertEquals(
    accountIdFromEvent({
      data: { object: { parent: { subscription_details: { metadata: { account_id: "acc-2" } } } } },
    }),
    "acc-2",
  );
  assertEquals(
    accountIdFromEvent({ data: { object: { subscription_details: { metadata: { account_id: "acc-3" } } } } }),
    "acc-3",
  );
  assertEquals(accountIdFromEvent({ data: { object: { client_reference_id: "acc-4" } } }), "acc-4");
  assertEquals(accountIdFromEvent({ data: { object: {} } }), null);
});

Deno.test("an unsigned or badly signed webhook is 400 and writes nothing", async () => {
  let wrote = false;
  const body = JSON.stringify({ type: "customer.subscription.updated", data: { object: {} } });
  const res = await handle(
    new Request("http://127.0.0.1:1/", {
      method: "POST",
      body,
      headers: { "stripe-signature": "t=1,v1=deadbeef" },
    }),
    {
      secret: SECRET,
      nowSeconds: () => 1,
      ...noopGuards(),
      writeEntitlement: () => {
        wrote = true;
        return Promise.resolve();
      },
      ...billing(),
      fetchSubscription: () => Promise.resolve(null),
    },
  );
  assertEquals(res.status, 400);
  assert(!wrote, "a bad signature must never reach the write");
});

Deno.test("no stripe-signature header at all is 400 and writes nothing", async () => {
  let wrote = false;
  const body = JSON.stringify({ type: "customer.subscription.updated", data: { object: {} } });
  const res = await handle(
    new Request("http://127.0.0.1:1/", { method: "POST", body }),
    {
      secret: SECRET,
      nowSeconds: () => 1,
      ...noopGuards(),
      writeEntitlement: () => {
        wrote = true;
        return Promise.resolve();
      },
      ...billing(),
      fetchSubscription: () => Promise.resolve(null),
    },
  );
  assertEquals(res.status, 400);
  assertEquals(await res.json(), { error: "signature does not verify" });
  assert(!wrote, "no signature header must never reach the write");
});

Deno.test("a signed subscription event writes the entitlement, once, keyed to the account", async () => {
  const written: unknown[] = [];
  const event = {
    id: "evt_1",
    type: "customer.subscription.updated",
    created: 1_700_000_000,
    data: {
      object: {
        metadata: { account_id: "acc-1" },
        status: "active",
        items: {
          data: [{
            current_period_end: 1_760_000_000,
            price: { id: FOUR_WEEKLY_ID, recurring: { interval: "week", interval_count: 4 } },
          }],
        },
      },
    },
  };
  const body = JSON.stringify(event);
  const t = 1_700_000_000;
  const sig = await hmacHex(SECRET, `${t}.${body}`);
  const res = await handle(
    new Request("http://127.0.0.1:1/", {
      method: "POST",
      body,
      headers: { "stripe-signature": `t=${t},v1=${sig}` },
    }),
    {
      secret: SECRET,
      nowSeconds: () => t,
      ...noopGuards(),
      writeEntitlement: (accountId, row, updatedAt) => {
        written.push([accountId, row, updatedAt]);
        return Promise.resolve();
      },
      ...billing(),
      fetchSubscription: () => Promise.resolve(null),
    },
  );
  assertEquals(res.status, 200);
  assertEquals(written, [["acc-1", {
    plan: "four_weekly",
    status: "active",
    current_period_end: "2025-10-09T08:53:20.000Z",
    stripe_subscription_id: null,
    paused: false,
    started_at: null,
  }, "2023-11-14T22:13:20.000Z"]]);
});

Deno.test("under the pinned API version, current_period_end comes off the subscription item when the top-level field is absent", async () => {
  const written: unknown[] = [];
  const event = {
    id: "evt_2",
    type: "customer.subscription.updated",
    created: 1_700_000_000,
    data: {
      object: {
        metadata: { account_id: "acc-1" },
        status: "active",
        items: {
          data: [{
            current_period_end: 1_760_000_000,
            price: { id: FOUR_WEEKLY_ID, recurring: { interval: "week", interval_count: 4 } },
          }],
        },
      },
    },
  };
  const body = JSON.stringify(event);
  const t = 1_700_000_000;
  const sig = await hmacHex(SECRET, `${t}.${body}`);
  const res = await handle(
    new Request("http://127.0.0.1:1/", {
      method: "POST",
      body,
      headers: { "stripe-signature": `t=${t},v1=${sig}` },
    }),
    {
      secret: SECRET,
      nowSeconds: () => t,
      ...noopGuards(),
      writeEntitlement: (accountId, row, updatedAt) => {
        written.push([accountId, row, updatedAt]);
        return Promise.resolve();
      },
      ...billing(),
      fetchSubscription: () => Promise.resolve(null),
    },
  );
  assertEquals(res.status, 200);
  assertEquals(written, [["acc-1", {
    plan: "four_weekly",
    status: "active",
    current_period_end: "2025-10-09T08:53:20.000Z",
    stripe_subscription_id: null,
    paused: false,
    started_at: null,
  }, "2023-11-14T22:13:20.000Z"]]);
});

Deno.test("an event type we do not handle is 200 and a no-op — Stripe must not retry it forever", async () => {
  const body = JSON.stringify({ type: "customer.created", data: { object: {} } });
  const t = 1_700_000_000;
  const sig = await hmacHex(SECRET, `${t}.${body}`);
  let wrote = false;
  const res = await handle(
    new Request("http://127.0.0.1:1/", {
      method: "POST",
      body,
      headers: { "stripe-signature": `t=${t},v1=${sig}` },
    }),
    {
      secret: SECRET,
      nowSeconds: () => t,
      ...noopGuards(),
      writeEntitlement: () => {
        wrote = true;
        return Promise.resolve();
      },
      ...billing(),
      fetchSubscription: () => Promise.resolve(null),
    },
  );
  assertEquals(res.status, 200);
  assert(!wrote);
});

Deno.test("an event for an account that no longer exists is 200 and a no-op — DELETE /account must not leave a retry storm behind", async () => {
  const event = {
    id: "evt_gone_1",
    type: "customer.subscription.updated",
    created: 1_700_000_000,
    data: {
      object: {
        metadata: { account_id: "acc-deleted" },
        status: "active",
        items: {
          data: [{
            current_period_end: 1_760_000_000,
            price: { id: FOUR_WEEKLY_ID, recurring: { interval: "week", interval_count: 4 } },
          }],
        },
      },
    },
  };
  const body = JSON.stringify(event);
  const t = 1_700_000_000;
  const sig = await hmacHex(SECRET, `${t}.${body}`);
  let fetchedAny = false;
  let wrote = false;
  let recordedAny = false;
  const res = await handle(
    new Request("http://127.0.0.1:1/", {
      method: "POST",
      body,
      headers: { "stripe-signature": `t=${t},v1=${sig}` },
    }),
    {
      secret: SECRET,
      nowSeconds: () => t,
      seenEvent: () => Promise.resolve(false),
      recordEvent: () => {
        recordedAny = true;
        return Promise.resolve();
      },
      currentUpdatedAt: () => Promise.resolve(null),
      accountExists: () => Promise.resolve(false),
      writeEntitlement: () => {
        wrote = true;
        return Promise.resolve();
      },
      ...billing(),
      fetchSubscription: (id) => {
        fetchedAny = true;
        return Promise.resolve({ id });
      },
    },
  );
  assertEquals(res.status, 200);
  assertEquals(await res.clone().json(), { ignored: "no such account" });
  assert(!fetchedAny, "a deleted account must never reach fetchSubscription");
  assert(!wrote, "a deleted account must never reach writeEntitlement");
  assert(!recordedAny, "a deleted account must never reach recordEvent");
});

Deno.test("invoice.payment_failed under the pinned API version reaches fetchSubscription and writes", async () => {
  const fetched: string[] = [];
  const written: unknown[] = [];
  const event = {
    id: "evt_invoice_1",
    type: "invoice.payment_failed",
    created: 1_700_000_000,
    data: {
      object: {
        parent: {
          subscription_details: {
            subscription: "sub_9",
            metadata: { account_id: "acc-9" },
          },
        },
      },
    },
  };
  const body = JSON.stringify(event);
  const t = 1_700_000_000;
  const sig = await hmacHex(SECRET, `${t}.${body}`);
  const res = await handle(
    new Request("http://127.0.0.1:1/", {
      method: "POST",
      body,
      headers: { "stripe-signature": `t=${t},v1=${sig}` },
    }),
    {
      secret: SECRET,
      nowSeconds: () => t,
      ...noopGuards(),
      writeEntitlement: (accountId, row, updatedAt) => {
        written.push([accountId, row, updatedAt]);
        return Promise.resolve();
      },
      ...billing(),
      fetchSubscription: (id) => {
        fetched.push(id);
        return Promise.resolve({
          id: "sub_9",
          status: "past_due",
          items: {
            data: [{ price: { id: FOUR_WEEKLY_ID, recurring: { interval: "week", interval_count: 4 } } }],
          },
        });
      },
    },
  );
  assertEquals(res.status, 200);
  assertEquals(fetched, ["sub_9"]);
  assertEquals(written.length, 1);
  assertEquals((written[0] as [string, unknown, string])[0], "acc-9");
});

Deno.test("invoice.payment_failed carrying neither an account id nor a client reference is still ignored", async () => {
  let fetchedAny = false;
  let wrote = false;
  const event = {
    id: "evt_invoice_2",
    type: "invoice.payment_failed",
    created: 1_700_000_000,
    data: { object: {} },
  };
  const body = JSON.stringify(event);
  const t = 1_700_000_000;
  const sig = await hmacHex(SECRET, `${t}.${body}`);
  const res = await handle(
    new Request("http://127.0.0.1:1/", {
      method: "POST",
      body,
      headers: { "stripe-signature": `t=${t},v1=${sig}` },
    }),
    {
      secret: SECRET,
      nowSeconds: () => t,
      ...noopGuards(),
      writeEntitlement: () => {
        wrote = true;
        return Promise.resolve();
      },
      ...billing(),
      fetchSubscription: (id) => {
        fetchedAny = true;
        return Promise.resolve({ id });
      },
    },
  );
  assertEquals(res.status, 200);
  assertEquals(await res.clone().json(), { ignored: "no account id on the event" });
  assert(!fetchedAny, "no account id means no subscription fetch");
  assert(!wrote);
});

Deno.test("the same signed event twice writes once", async () => {
  const written: unknown[] = [];
  const seen = new Set<string>();
  const event = {
    id: "evt_dup_1",
    type: "customer.subscription.updated",
    created: 1_700_000_000,
    data: {
      object: {
        metadata: { account_id: "acc-1" },
        status: "active",
        items: {
          data: [{
            current_period_end: 1_760_000_000,
            price: { id: FOUR_WEEKLY_ID, recurring: { interval: "week", interval_count: 4 } },
          }],
        },
      },
    },
  };
  const body = JSON.stringify(event);
  const t = 1_700_000_000;
  const sig = await hmacHex(SECRET, `${t}.${body}`);
  const deps = {
    secret: SECRET,
    nowSeconds: () => t,
    seenEvent: (eventId: string) => Promise.resolve(seen.has(eventId)),
    recordEvent: (eventId: string) => {
      seen.add(eventId);
      return Promise.resolve();
    },
    currentUpdatedAt: () => Promise.resolve(null as string | null),
    accountExists: () => Promise.resolve(true),
    writeEntitlement: (accountId: string, row: unknown, updatedAt: string) => {
      written.push([accountId, row, updatedAt]);
      return Promise.resolve();
    },
    ...billing(),
    fetchSubscription: () => Promise.resolve(null),
  };
  const req = () =>
    new Request("http://127.0.0.1:1/", {
      method: "POST",
      body,
      headers: { "stripe-signature": `t=${t},v1=${sig}` },
    });
  const first = await handle(req(), deps);
  const second = await handle(req(), deps);
  assertEquals(first.status, 200);
  assertEquals(await first.clone().json(), { ok: true });
  assertEquals(second.status, 200);
  assertEquals(await second.clone().json(), { duplicate: "evt_dup_1" });
  assertEquals(written.length, 1, "a duplicate delivery must never write twice");
});

Deno.test("an event whose created precedes the row's updated_at writes nothing", async () => {
  let wrote = false;
  let recorded: [string, string, string] | null = null;
  const event = {
    id: "evt_stale_1",
    type: "customer.subscription.updated",
    // Older than the row's own updated_at below.
    created: 1_600_000_000,
    data: {
      object: {
        metadata: { account_id: "acc-1" },
        status: "active",
        items: {
          data: [{
            current_period_end: 1_760_000_000,
            price: { id: FOUR_WEEKLY_ID, recurring: { interval: "week", interval_count: 4 } },
          }],
        },
      },
    },
  };
  const body = JSON.stringify(event);
  const t = 1_700_000_000;
  const sig = await hmacHex(SECRET, `${t}.${body}`);
  const res = await handle(
    new Request("http://127.0.0.1:1/", {
      method: "POST",
      body,
      headers: { "stripe-signature": `t=${t},v1=${sig}` },
    }),
    {
      secret: SECRET,
      nowSeconds: () => t,
      seenEvent: () => Promise.resolve(false),
      recordEvent: (eventId, type, createdIso) => {
        recorded = [eventId, type, createdIso];
        return Promise.resolve();
      },
      // Newer than the event's `created` (1_600_000_000 -> 2020-09-13...): the row already moved on.
      // In PostgREST's own `timestamptz` text form (`+00:00`, not `.000Z`) — the shape the stale
      // guard must compare as an instant, not as a string.
      currentUpdatedAt: () => Promise.resolve("2025-01-01T00:00:00+00:00"),
      accountExists: () => Promise.resolve(true),
      writeEntitlement: () => {
        wrote = true;
        return Promise.resolve();
      },
      ...billing(),
      fetchSubscription: () => Promise.resolve(null),
    },
  );
  assertEquals(res.status, 200);
  assertEquals(await res.clone().json(), { stale: "evt_stale_1" });
  assert(!wrote, "a stale event must never overwrite newer state");
  assertEquals(recorded, ["evt_stale_1", "customer.subscription.updated", "2020-09-13T12:26:40.000Z"]);
});

Deno.test("an event whose created exactly equals the row's updated_at is also stale", async () => {
  let wrote = false;
  const event = {
    id: "evt_stale_2",
    type: "customer.subscription.updated",
    created: 1_700_000_000,
    data: {
      object: {
        metadata: { account_id: "acc-1" },
        status: "active",
        items: {
          data: [{
            current_period_end: 1_760_000_000,
            price: { id: FOUR_WEEKLY_ID, recurring: { interval: "week", interval_count: 4 } },
          }],
        },
      },
    },
  };
  const body = JSON.stringify(event);
  const t = 1_700_000_000;
  const sig = await hmacHex(SECRET, `${t}.${body}`);
  const res = await handle(
    new Request("http://127.0.0.1:1/", {
      method: "POST",
      body,
      headers: { "stripe-signature": `t=${t},v1=${sig}` },
    }),
    {
      secret: SECRET,
      nowSeconds: () => t,
      seenEvent: () => Promise.resolve(false),
      recordEvent: () => Promise.resolve(),
      // PostgREST's own text form of the SAME instant as the event's `created`
      // (1_700_000_000 -> 2023-11-14T22:13:20Z): `+00:00`, not `.000Z`. A byte-for-byte string
      // compare would call this NOT stale (`'+' < '.'`); comparing as instants correctly calls it
      // stale — the row is not older, so a late-arriving duplicate must not overwrite it.
      currentUpdatedAt: () => Promise.resolve("2023-11-14T22:13:20+00:00"),
      accountExists: () => Promise.resolve(true),
      writeEntitlement: () => {
        wrote = true;
        return Promise.resolve();
      },
      ...billing(),
      fetchSubscription: () => Promise.resolve(null),
    },
  );
  assertEquals(res.status, 200);
  assertEquals(await res.clone().json(), { stale: "evt_stale_2" });
  assert(!wrote);
});

// ---------------------------------------------------------------------------------------------
// v0.4.1: a missing price setting, and the trial reminder (note D2, D6).

const T = 1_800_000_000;
const DAY = 24 * 60 * 60;

async function signed(event: unknown): Promise<Request> {
  const body = JSON.stringify(event);
  const sig = await hmacHex(SECRET, `${T}.${body}`);
  return new Request("http://127.0.0.1:1/", {
    method: "POST",
    body,
    headers: { "stripe-signature": `t=${T},v1=${sig}` },
  });
}

interface Seen {
  mails: Mail[];
  recorded: string[];
  written: unknown[];
  emailsAskedFor: string[];
}

function trialDeps(over: Partial<Deps> = {}): { deps: Deps; seen: Seen } {
  const seen: Seen = { mails: [], recorded: [], written: [], emailsAskedFor: [] };
  const deps: Deps = {
    secret: SECRET,
    nowSeconds: () => T,
    seenEvent: () => Promise.resolve(false),
    recordEvent: (id) => (seen.recorded.push(id), Promise.resolve()),
    currentUpdatedAt: () => Promise.resolve(null),
    accountExists: () => Promise.resolve(true),
    writeEntitlement: (...a) => (seen.written.push(a), Promise.resolve()),
    fetchSubscription: () => Promise.resolve(null),
    catalog: catalogOf(),
    accountEmail: (id) => (seen.emailsAskedFor.push(id), Promise.resolve("a@example.invalid")),
    sendEmail: (m) => (seen.mails.push(m), Promise.resolve()),
    ...guardDefaults(),
    ...over,
  };
  return { deps, seen };
}

function trialEvent(sub: Record<string, unknown> = {}, price: Record<string, unknown> = {}) {
  return {
    id: "evt_trial_1",
    type: "customer.subscription.trial_will_end",
    created: T,
    data: {
      object: {
        id: "sub_1",
        object: "subscription",
        metadata: { account_id: "acc-1" },
        status: "trialing",
        cancel_at_period_end: false,
        trial_end: T + 3 * DAY,
        items: {
          data: [{
            current_period_end: T + 3 * DAY,
            price: {
              id: YEARLY_ID,
              unit_amount: 8437,
              currency: "usd",
              recurring: { interval: "year", interval_count: 1 },
              ...price,
            },
          }],
        },
        ...sub,
      },
    },
  };
}

/**
 * `fetchSubscription` answering, for the event's own subscription id, a copy of `sub` (the event's
 * object, by default): the reminder decides on this read, never on the event's copy (T1f). Every other
 * id answers `null`. `reads` collects the ids asked for.
 */
function readAs(sub: unknown, reads: string[] = []): Deps["fetchSubscription"] {
  return (id) => {
    reads.push(id);
    return Promise.resolve(id === "sub_1" ? structuredClone(sub) : null);
  };
}

Deno.test("a_missing_price_setting_matches_nothing", async () => {
  const unset = catalogOf(TABLE, [priceVariable({ key: "yearly", cents: 8437 })]);
  const sub = (id: string) => ({ status: "active", items: { data: [{ price: { id } }] } });
  assertEquals(unset.selling.find((e) => e.key === "yearly")?.priceId, null);
  assertEquals(
    entitlementFromSubscription(sub(YEARLY_ID), unset).plan,
    null,
    "the unset entry matches nothing",
  );
  assertEquals(
    entitlementFromSubscription(sub(FOUR_WEEKLY_ID), unset).plan,
    "four_weekly",
    "the others still map",
  );
  assertEquals(entitlementFromSubscription(sub(KEPT_ID), unset).plan, "four_weekly");
  assertEquals(entitlementFromSubscription(sub(""), unset).plan, null);
  // No event answers 500 for it: each is written with plan null, or reminded without plan words.
  for (
    const event of [
      {
        id: "evt_u1",
        type: "customer.subscription.updated",
        created: T,
        data: { object: { metadata: { account_id: "acc-1" }, ...sub(YEARLY_ID) } },
      },
      trialEvent(),
    ]
  ) {
    // The reminder reads the subscription: the read is the event's own copy.
    const { deps, seen } = trialDeps({ catalog: unset, fetchSubscription: readAs(trialEvent().data.object) });
    const res = await handle(await signed(event), deps);
    assertEquals(res.status, 200, event.type);
    if (event.type === "customer.subscription.updated") {
      assertEquals((seen.written[0] as [string, { plan: string | null }])[1].plan, null);
    } else {
      assertEquals(seen.mails.length, 1);
      assert(!seen.mails[0].text.includes("Yearly"), seen.mails[0].text);
    }
  }
});

Deno.test("trial_will_end_sends_one_reminder", async () => {
  const cases = [
    { price: {}, catalog: catalogOf(), plan: "Yearly", amount: "$84.37 once a year" },
    {
      price: { id: FOUR_WEEKLY_ID, unit_amount: 1299, recurring: { interval: "week", interval_count: 4 } },
      catalog: catalogOf(),
      plan: "Every 4 weeks",
      amount: "$12.99 every 4 weeks",
    },
    // (r4) An invented catalog entry at 1399 for that id: the words are the catalog's.
    {
      price: { id: FOUR_WEEKLY_ID, unit_amount: 1299, recurring: { interval: "week", interval_count: 4 } },
      catalog: catalogOf({
        ...TABLE,
        selling: [{ key: "yearly", cents: 8437 }, { key: "four_weekly", cents: 1399 }],
      }),
      plan: "Every 4 weeks",
      amount: "$13.99 every 4 weeks",
    },
  ];
  for (const c of cases) {
    const event = trialEvent({}, c.price);
    const { deps, seen } = trialDeps({ catalog: c.catalog, fetchSubscription: readAs(event.data.object) });
    const res = await handle(await signed(event), deps);
    assertEquals(res.status, 200, c.amount);
    assertEquals(seen.mails.length, 1, "one reminder");
    assertEquals(seen.emailsAskedFor, ["acc-1"], "the account's own address, by its id");
    const m = seen.mails[0];
    assertEquals(m.to, "a@example.invalid");
    assert(m.text.includes(c.plan), `the plan words: ${m.text}`);
    assert(m.text.includes(c.amount), `the amount: ${m.text}`);
    assert(m.text.includes("plus tax where it applies"), m.text);
    assert(m.text.includes(chargeDate(T + 3 * DAY)), `the UTC-10 date: ${m.text}`);
    assert(m.text.includes("Manage subscription"), m.text);
    assert(m.text.includes("Settings") && m.text.includes("Membership"), m.text);
    for (const never of ["in 3 days", "3 days", "per month", "a month"]) {
      assert(!`${m.subject}\n${m.text}`.includes(never), `never "${never}": ${m.text}`);
    }
    assertEquals(seen.recorded, ["evt_trial_1"], "the event is recorded");
    assertEquals(seen.written, [], "and no entitlement is written");
  }
});

Deno.test("an_unknown_price_still_gets_its_reminder", async () => {
  const event = trialEvent({}, {
    id: "price_unknown",
    unit_amount: 1500,
    recurring: { interval: "month", interval_count: 2 },
  });
  const { deps, seen } = trialDeps({ fetchSubscription: readAs(event.data.object) });
  const res = await handle(await signed(event), deps);
  assertEquals(res.status, 200);
  assertEquals(seen.mails.length, 1);
  const text = seen.mails[0].text;
  assert(text.includes("$15.00 every 2 months"), text);
  assert(text.includes("plus tax where it applies"), text);
  assert(!text.includes("Yearly") && !text.includes("Every 4 weeks"), `no plan words: ${text}`);
  assertEquals(seen.recorded, ["evt_trial_1"]);
});

Deno.test("no_reminder_for_a_subscription_that_will_not_charge", async () => {
  for (
    const [name, sub] of [
      ["set to cancel at period end", { cancel_at_period_end: true }],
      ["active, not trialing", { status: "active" }],
      ["canceled", { status: "canceled" }],
      ["a trial that already ended", { trial_end: T - 60 }],
      ["no trial end", { trial_end: null }],
    ] as const
  ) {
    // The event's copy and the read say the same: the read decides (T1f).
    const event = trialEvent(sub);
    const { deps, seen } = trialDeps({ fetchSubscription: readAs(event.data.object) });
    const res = await handle(await signed(event), deps);
    assertEquals(res.status, 200, name);
    assertEquals(seen.mails, [], `${name}: nothing sent`);
    assertEquals(seen.recorded, ["evt_trial_1"], `${name}: the event is recorded`);
    assertEquals(seen.written, [], name);
  }
});

Deno.test("a_failed_reminder_is_retried_by_stripe", async () => {
  const logged: string[] = [];
  const original = console.error;
  console.error = (...a: unknown[]) => void logged.push(a.map(String).join(" "));
  try {
    const { deps, seen } = trialDeps({
      fetchSubscription: readAs(trialEvent().data.object),
      sendEmail: () => Promise.reject(new Error("mail to a@example.invalid refused")),
    });
    const res = await handle(await signed(trialEvent()), deps);
    assertEquals(res.status, 502);
    assertEquals(seen.recorded, [], "nothing recorded, so Stripe's retry is not a duplicate");
    assertEquals(seen.written, []);
    assert(logged.length > 0, "the failure is logged");
    for (const l of logged) {
      assert(l.includes("acc-1"), `the log names the account id: ${l}`);
      assert(!l.includes("@"), `and never an address: ${l}`);
    }
  } finally {
    console.error = original;
  }
});

Deno.test("a_reminder_sent_but_not_recorded_is_not_retried", async () => {
  // The send succeeded and the record failed (a transient database error). A 5xx here would make Stripe
  // retry, `seenEvent` would still be false, and the student would get a second reminder: so 200.
  const logged: string[] = [];
  const original = console.error;
  console.error = (...a: unknown[]) => void logged.push(a.map(String).join(" "));
  try {
    const { deps, seen } = trialDeps({
      fetchSubscription: readAs(trialEvent().data.object),
      recordEvent: () => Promise.reject(new Error("database down for a@example.invalid")),
    });
    const res = await handle(await signed(trialEvent()), deps).catch((e) => e as Response);
    assertEquals(res.status, 200);
    assertEquals(seen.mails.length, 1, "one mail");
    assertEquals(seen.written, []);
    assert(logged.some((l) => l.includes("acc-1") && l.includes("not recorded")), logged.join(" | "));
    for (const l of logged) assert(!l.includes("@"), `the log holds no address: ${l}`);
  } finally {
    console.error = original;
  }
});

Deno.test("a_duplicate_trial_will_end_sends_nothing", async () => {
  const { deps, seen } = trialDeps({ seenEvent: () => Promise.resolve(true) });
  const res = await handle(await signed(trialEvent()), deps);
  assertEquals(res.status, 200);
  assertEquals(await res.json(), { duplicate: "evt_trial_1" });
  assertEquals(seen.mails, []);
  assertEquals(seen.emailsAskedFor, []);
});

Deno.test("the_date_is_never_later_than_the_students_own", () => {
  const at = (iso: string) => Date.parse(iso) / 1000;
  // Midday UTC: the same date everywhere in the fifty states.
  assertEquals(chargeDate(at("2026-12-15T12:00:00Z")), "Tuesday, December 15, 2026");
  // 05:00 UTC is still the 14th in Hawaii (UTC-10), so the mail says the 14th: one day before UTC.
  assertEquals(chargeDate(at("2026-12-15T05:00:00Z")), "Monday, December 14, 2026");
  // The edge: exactly 10:00 UTC is midnight in Hawaii, the 15th.
  assertEquals(chargeDate(at("2026-12-15T10:00:00Z")), "Tuesday, December 15, 2026");
  assertEquals(chargeDate(at("2026-12-15T09:59:59Z")), "Monday, December 14, 2026");
  assertEquals(chargeDate(at("2027-01-01T03:00:00Z")), "Thursday, December 31, 2026");
});

Deno.test("index.ts resolves the catalog with every variable optional and names the mail settings", async () => {
  const text = await Deno.readTextFile(new URL("./index.ts", import.meta.url));
  assert(/from "\.\.\/_shared\/price_catalog\.ts"/.test(text), "index.ts imports the catalog");
  assert(
    /resolveCatalog\(\s*CATALOG,\s*\(name\)\s*=>\s*Deno\.env\.get\(name\)\s*\)/.test(text),
    "the catalog is resolved through Deno.env.get, every variable optional",
  );
  assert(!/resolveCatalog\([^)]*\benv\(/.test(text), "never through the file's throwing env()");
  assert(!/STRIPE_PRICE_/.test(text), "no price variable is named here");
  for (const name of ["EMAIL_API_URL", "EMAIL_API_KEY", "EMAIL_FROM"]) {
    assert(text.includes(`"${name}"`), name);
  }
  assert(/\bcatalog[,:]/.test(text), "the catalog is handed to the handler");
  const m = text.match(/accountEmail: async \(accountId\) => \{[\s\S]*?\n {6}\},/);
  assert(m, "could not find accountEmail's body in index.ts");
  assert(m[0].includes('"accounts",'), m[0]);
  assert(m[0].includes("`id=eq.${encodeURIComponent(accountId)}&select=email&limit=1`"), m[0]);
});

// ---------------------------------------------------------------------------------------------
// The subscribe confirmation (note D6b): Knowlu's own email on `checkout.session.completed`.

Deno.test("the_trial_reminder_text_is_unchanged", () => {
  // Pinned whole before the plan words were shared with the confirmation: not a byte may move.
  const m = trialReminder(trialEvent().data.object, catalogOf(), "a@example.invalid");
  assertEquals(m, {
    to: "a@example.invalid",
    subject: "Your Knowlu free trial is ending",
    text: [
      "Your Knowlu free trial is ending.",
      "",
      `Your first charge is on ${chargeDate(T + 3 * DAY)}:`,
      "Knowlu, Yearly, $84.37 once a year, plus tax where it applies.",
      "It renews automatically until you cancel.",
      "",
      "To cancel before then, open Knowlu and go to Settings, then Membership, then",
      "Manage subscription, or reply to this message and we will cancel it for you.",
    ].join("\n"),
  });
});

const TRIAL_END = T + 14 * DAY;
const CANCEL_LINES = [
  "To cancel, open Knowlu and go to Settings, then Membership, then",
  "Manage subscription, or reply to this message and we will cancel it for you.",
];

/** A subscription as `fetchSubscription` returns it. Trialing on the yearly price by default. */
function confirmSub(over: Record<string, unknown> = {}, price: Record<string, unknown> = {}) {
  return {
    id: "sub_test_confirm",
    object: "subscription",
    customer: "cus_test_confirm",
    metadata: { account_id: "acc-1" },
    status: "trialing",
    trial_end: TRIAL_END,
    start_date: T,
    discounts: [],
    discount: null,
    items: {
      data: [{
        current_period_end: TRIAL_END,
        price: {
          id: YEARLY_ID,
          unit_amount: 8437,
          currency: "usd",
          recurring: { interval: "year", interval_count: 1 },
          ...price,
        },
      }],
    },
    ...over,
  };
}

const FOUR_WEEKLY_PRICE = {
  id: FOUR_WEEKLY_ID,
  unit_amount: 1299,
  recurring: { interval: "week", interval_count: 4 },
};

/** An active subscription: no trial, its period ending `endIn` seconds from T. */
function activeSub(endIn: number, price: Record<string, unknown> = {}) {
  const s = confirmSub({ status: "active", trial_end: null }, price);
  s.items.data[0].current_period_end = T + endIn;
  return s;
}

Deno.test("the_four_confirmation_texts", () => {
  const catalog = catalogOf();
  const cases: [string, unknown, Mail][] = [
    ["four_weekly, trialing", confirmSub({}, FOUR_WEEKLY_PRICE), {
      to: "a@example.invalid",
      subject: "Your Knowlu free trial has started",
      text: [
        "Your Knowlu free trial has started. Keep this message: it is your confirmation.",
        "",
        "Your plan: Knowlu, Every 4 weeks, $12.99 every 4 weeks, plus tax where it applies.",
        "Your first charge is on Thursday, January 28, 2027, when your free trial ends.",
        "It renews automatically until you cancel.",
        "",
        ...CANCEL_LINES,
      ].join("\n"),
    }],
    ["yearly, trialing", confirmSub(), {
      to: "a@example.invalid",
      subject: "Your Knowlu free trial has started",
      text: [
        "Your Knowlu free trial has started. Keep this message: it is your confirmation.",
        "",
        "Your plan: Knowlu, Yearly, $84.37 once a year, plus tax where it applies.",
        "Your first charge is on Thursday, January 28, 2027, when your free trial ends.",
        "It renews automatically until you cancel.",
        "30-day money-back guarantee on each yearly charge.",
        "",
        ...CANCEL_LINES,
      ].join("\n"),
    }],
    ["four_weekly, active", activeSub(28 * DAY, FOUR_WEEKLY_PRICE), {
      to: "a@example.invalid",
      subject: "Your Knowlu subscription has started",
      text: [
        "Your Knowlu subscription has started. Keep this message: it is your confirmation.",
        "",
        "Your plan: Knowlu, Every 4 weeks, $12.99 every 4 weeks, plus tax where it applies.",
        "Your next charge is on Thursday, February 11, 2027.",
        "It renews automatically until you cancel.",
        "",
        ...CANCEL_LINES,
      ].join("\n"),
    }],
    ["yearly, active", activeSub(365 * DAY), {
      to: "a@example.invalid",
      subject: "Your Knowlu subscription has started",
      text: [
        "Your Knowlu subscription has started. Keep this message: it is your confirmation.",
        "",
        "Your plan: Knowlu, Yearly, $84.37 once a year, plus tax where it applies.",
        "Your next charge is on Friday, January 14, 2028.",
        "It renews automatically until you cancel.",
        "30-day money-back guarantee on each yearly charge.",
        "",
        ...CANCEL_LINES,
      ].join("\n"),
    }],
  ];
  for (const [name, sub, want] of cases) {
    assertEquals(subscribeConfirmation(sub, catalog, "a@example.invalid"), want, name);
  }
  // The dates are the shared formatter's, in UTC-10.
  assertEquals(chargeDate(TRIAL_END), "Thursday, January 28, 2027");
  assertEquals(chargeDate(T + 28 * DAY), "Thursday, February 11, 2027");
  assertEquals(chargeDate(T + 365 * DAY), "Friday, January 14, 2028");
});

Deno.test("the_confirmation_takes_its_words_from_the_catalog", () => {
  const invented = catalogOf({
    ...TABLE,
    words: { tax: "and an invented levy", moneyBack: "An invented promise about yearly refunds" },
  });
  for (const sub of [confirmSub(), activeSub(365 * DAY)]) {
    const { text } = subscribeConfirmation(sub, invented, "a@example.invalid");
    assert(text.includes("Your plan: Knowlu, Yearly, $84.37 once a year, and an invented levy.\n"), text);
    assert(text.includes("\nAn invented promise about yearly refunds.\n"), text);
    assert(!text.includes(WORDS.tax), `not the real tax words: ${text}`);
    assert(!text.includes(WORDS.moneyBack), `not the real money-back words: ${text}`);
  }
  // An invented amount for the same id: the figure is the catalog's too.
  const dearer = catalogOf({
    ...TABLE,
    selling: [{ key: "yearly", cents: 9100 }, { key: "four_weekly", cents: 1299 }],
  });
  assert(
    subscribeConfirmation(confirmSub(), dearer, "a@example.invalid").text.includes("$91.00 once a year"),
  );
});

Deno.test("an_unknown_price_still_gets_its_confirmation_with_the_reminders_fallback_words", () => {
  const catalog = catalogOf();
  const unknown = confirmSub({}, {
    id: "price_unknown",
    unit_amount: 1500,
    recurring: { interval: "month", interval_count: 2 },
  });
  const m = subscribeConfirmation(unknown, catalog, "a@example.invalid");
  assert(m.text.includes("\nYour plan: Knowlu, $15.00 every 2 months, plus tax where it applies.\n"), m.text);
  assert(!m.text.includes(WORDS.moneyBack), `no money-back line without a yearly entry: ${m.text}`);
  assert(!m.text.includes("Yearly") && !m.text.includes("Every 4 weeks"), m.text);
  // The same words the reminder writes for the same price.
  assert(
    trialReminder(unknown, catalog, "a@example.invalid").text.includes("Knowlu, $15.00 every 2 months, "),
  );
  // A price that cannot be stated truthfully: the reminder's last fallback.
  const eur = confirmSub({}, { id: "price_unknown", currency: "eur" });
  assert(
    subscribeConfirmation(eur, catalog, "a@example.invalid").text.includes(
      "\nYour plan: Knowlu, at the price shown in Manage subscription, plus tax where it applies.\n",
    ),
  );
});

Deno.test("the_discount_line_comes_only_with_a_discount", () => {
  const line = "A promotion code applies to this subscription, so you are charged less than the price above.";
  const catalog = catalogOf();
  const shapes: [string, Record<string, unknown>, boolean][] = [
    ["a non-empty discounts array", { discounts: ["di_test_1"] }, true],
    ["a discount object", { discounts: undefined, discount: { id: "di_test_2", object: "discount" } }, true],
    ["an empty array and a null discount", { discounts: [], discount: null }, false],
    ["neither field", { discounts: undefined, discount: undefined }, false],
  ];
  for (const [name, over, present] of shapes) {
    for (const sub of [confirmSub(over), { ...activeSub(28 * DAY, FOUR_WEEKLY_PRICE), ...over }]) {
      const { text } = subscribeConfirmation(sub, catalog, "a@example.invalid");
      assertEquals(text.includes(line), present, `${name}: ${text}`);
      if (present) {
        // After the date line, before the renewal line.
        const lines = text.split("\n");
        const at = lines.indexOf(line);
        assert(lines[at - 1].includes("charge is on"), text);
        assertEquals(lines[at + 1], "It renews automatically until you cancel.");
      }
    }
  }
});

Deno.test("no_period_end_and_no_trial_means_no_date_line", () => {
  const sub = activeSub(28 * DAY, FOUR_WEEKLY_PRICE);
  delete (sub.items.data[0] as { current_period_end?: number }).current_period_end;
  assertEquals(
    subscribeConfirmation(sub, catalogOf(), "a@example.invalid").text,
    [
      "Your Knowlu subscription has started. Keep this message: it is your confirmation.",
      "",
      "Your plan: Knowlu, Every 4 weeks, $12.99 every 4 weeks, plus tax where it applies.",
      "It renews automatically until you cancel.",
      "",
      ...CANCEL_LINES,
    ].join("\n"),
  );
  // The pre-basil shape: the period end on the subscription itself is read, as the entitlement reads it.
  const older = { ...sub, current_period_end: T + 28 * DAY };
  assert(
    subscribeConfirmation(older, catalogOf(), "a@example.invalid").text.includes(
      "\nYour next charge is on Thursday, February 11, 2027.\n",
    ),
  );
});

function checkoutEvent(session: Record<string, unknown> = {}) {
  return {
    id: "evt_checkout_1",
    type: "checkout.session.completed",
    created: T,
    data: {
      object: {
        id: "cs_test_confirm",
        object: "checkout.session",
        mode: "subscription",
        client_reference_id: "acc-1",
        customer: "cus_test_confirm",
        subscription: "sub_test_confirm",
        ...session,
      },
    },
  };
}

/** `trialDeps`, with `fetchSubscription` answering `sub` for the event's id. */
function confirmDeps(sub: unknown, over: Partial<Deps> = {}) {
  return trialDeps({
    fetchSubscription: (id) => Promise.resolve(id === "sub_test_confirm" ? sub : null),
    ...over,
  });
}

Deno.test("checkout_completed_sends_one_confirmation_to_the_accounts_address", async () => {
  for (const sub of [confirmSub(), activeSub(28 * DAY, FOUR_WEEKLY_PRICE)]) {
    const { deps, seen } = confirmDeps(sub);
    const res = await handle(await signed(checkoutEvent()), deps);
    assertEquals(res.status, 200);
    assertEquals(await res.json(), { ok: true, confirmed: true });
    assertEquals(seen.emailsAskedFor, ["acc-1"], "the account's own address, by its id");
    assertEquals(seen.mails, [subscribeConfirmation(sub, deps.catalog, "a@example.invalid")]);
    assertEquals(seen.written.length, 1, "the entitlement is written, as before");
    assertEquals(seen.recorded, ["evt_checkout_1"]);
  }
  // A session that does not name its mode but carries a subscription is a subscription checkout.
  const { deps, seen } = confirmDeps(confirmSub());
  const res = await handle(await signed(checkoutEvent({ mode: undefined })), deps);
  assertEquals(await res.json(), { ok: true, confirmed: true });
  assertEquals(seen.mails.length, 1);
});

Deno.test("the_confirmation_does_not_wait_behind_the_stale_guard", async () => {
  // `customer.subscription.created` often lands first with the same timestamp: the entitlement write
  // is skipped, and the mail still goes.
  const { deps, seen } = confirmDeps(confirmSub(), {
    currentUpdatedAt: () => Promise.resolve(new Date(T * 1000).toISOString()),
  });
  const res = await handle(await signed(checkoutEvent()), deps);
  assertEquals(res.status, 200);
  assertEquals(await res.json(), { stale: "evt_checkout_1", confirmed: true });
  assertEquals(seen.written, [], "the stale write is still skipped");
  assertEquals(seen.mails.length, 1);
  assertEquals(seen.recorded, ["evt_checkout_1"]);
});

Deno.test("no_confirmation_for_a_subscription_that_has_not_started", async () => {
  for (const status of ["incomplete", "past_due", "canceled"]) {
    const { deps, seen } = confirmDeps(confirmSub({ status }));
    const res = await handle(await signed(checkoutEvent()), deps);
    assertEquals(res.status, 200, status);
    assertEquals(await res.json(), { ok: true, confirmed: false }, status);
    assertEquals(seen.mails, [], `${status}: nothing sent`);
    assertEquals(seen.written.length, 1, `${status}: the entitlement is written, as before`);
    assertEquals(seen.recorded, ["evt_checkout_1"], status);
  }
});

Deno.test("no_confirmation_without_an_address_or_for_a_payment_session", async () => {
  {
    const { deps, seen } = confirmDeps(confirmSub(), { accountEmail: () => Promise.resolve(null) });
    const res = await handle(await signed(checkoutEvent()), deps);
    assertEquals(res.status, 200);
    assertEquals(await res.json(), { ok: true, confirmed: false });
    assertEquals(seen.mails, []);
    assertEquals(seen.recorded, ["evt_checkout_1"]);
  }
  {
    const { deps, seen } = confirmDeps(confirmSub());
    const res = await handle(await signed(checkoutEvent({ mode: "payment" })), deps);
    assertEquals(res.status, 200);
    assertEquals(await res.json(), { ok: true, confirmed: false });
    assertEquals(seen.mails, [], "a payment session is not a subscription");
    assertEquals(seen.emailsAskedFor, []);
    assertEquals(seen.recorded, ["evt_checkout_1"], "and the event is still recorded");
  }
});

Deno.test("no_confirmation_on_any_other_event", async () => {
  const sub = { ...confirmSub(), metadata: { account_id: "acc-1" } };
  const events = [
    ...["created", "updated", "deleted"].map((t) => ({
      id: `evt_sub_${t}`,
      type: `customer.subscription.${t}`,
      created: T,
      data: { object: sub },
    })),
    {
      id: "evt_invoice_confirm",
      type: "invoice.payment_failed",
      created: T,
      data: {
        object: {
          parent: {
            subscription_details: { subscription: "sub_test_confirm", metadata: { account_id: "acc-1" } },
          },
        },
      },
    },
    trialEvent(),
  ];
  for (const event of events) {
    // The reminder reads its own subscription (T1f): for the trial event, the read is its trialing copy.
    const { deps, seen } = event.type === "customer.subscription.trial_will_end"
      ? confirmDeps(activeSub(28 * DAY), { fetchSubscription: readAs(trialEvent().data.object) })
      : confirmDeps(activeSub(28 * DAY));
    const res = await handle(await signed(event), deps);
    assertEquals(res.status, 200, event.type);
    const body = await res.json();
    assert(!("confirmed" in body), `${event.type}: ${JSON.stringify(body)}`);
    for (const m of seen.mails) {
      assert(!m.subject.includes("has started"), `${event.type} sent ${m.subject}`);
    }
    // Only the trial event mails at all, and that is the reminder.
    assertEquals(
      seen.mails.length,
      event.type === "customer.subscription.trial_will_end" ? 1 : 0,
      event.type,
    );
  }
});

Deno.test("a_duplicate_checkout_event_sends_nothing", async () => {
  const { deps, seen } = confirmDeps(confirmSub(), { seenEvent: () => Promise.resolve(true) });
  const res = await handle(await signed(checkoutEvent()), deps);
  assertEquals(res.status, 200);
  assertEquals(await res.json(), { duplicate: "evt_checkout_1" });
  assertEquals(seen.mails, []);
  assertEquals(seen.emailsAskedFor, []);
});

/** Captures `console.error` for `body`, and gives the lines back. */
async function logsOf(body: () => Promise<void>): Promise<string[]> {
  const logged: string[] = [];
  const original = console.error;
  console.error = (...a: unknown[]) => void logged.push(a.map(String).join(" "));
  try {
    await body();
  } finally {
    console.error = original;
  }
  return logged;
}

Deno.test("a_failed_confirmation_is_retried_by_stripe_and_sent_once", async () => {
  // One account's state across two deliveries of the same event: Stripe's retry after a 502.
  const recorded = new Set<string>();
  let updatedAt: string | null = null;
  let refuse = true;
  const sendsTried: number[] = [];
  const { deps, seen } = confirmDeps(confirmSub(), {
    seenEvent: (id) => Promise.resolve(recorded.has(id)),
    recordEvent: (id) => (recorded.add(id), seen.recorded.push(id), Promise.resolve()),
    currentUpdatedAt: () => Promise.resolve(updatedAt),
    writeEntitlement: (...a) => (updatedAt = a[2], seen.written.push(a), Promise.resolve()),
    sendEmail: (m) => {
      // The order of effects: the entitlement is written before the send is tried.
      sendsTried.push(seen.written.length);
      if (refuse) return Promise.reject(new Error("mail to a@example.invalid refused by the relay"));
      seen.mails.push(m);
      return Promise.resolve();
    },
  });
  const out: { first?: Response } = {};
  const logged = await logsOf(async () => {
    out.first = await handle(await signed(checkoutEvent()), deps);
  });
  assertEquals(out.first?.status, 502);
  assertEquals(seen.written.length, 1, "the entitlement was written");
  assertEquals(sendsTried, [1], "before the send was tried");
  assertEquals(seen.recorded, [], "nothing recorded, so Stripe's retry is not a duplicate");
  assertEquals(seen.mails, []);
  assertEquals(logged.length, 1, logged.join(" | "));
  assert(logged[0].includes("acc-1"), `the log names the account id: ${logged[0]}`);
  for (const never of ["@", "refused by the relay", "sub_", "cus_", "cs_", "evt_"]) {
    assert(!logged[0].includes(never), `never "${never}": ${logged[0]}`);
  }

  refuse = false;
  const second = await handle(await signed(checkoutEvent()), deps);
  assertEquals(second.status, 200);
  assertEquals(await second.json(), { stale: "evt_checkout_1", confirmed: true });
  assertEquals(seen.written.length, 1, "the retry's write is stale and skipped");
  assertEquals(seen.mails.length, 1, "sent once");
  assertEquals(sendsTried, [1, 1], "the retry tried once more, its write skipped as stale");
  assertEquals(seen.recorded, ["evt_checkout_1"]);

  const third = await handle(await signed(checkoutEvent()), deps);
  assertEquals(await third.json(), { duplicate: "evt_checkout_1" });
  assertEquals(seen.mails.length, 1, "and never again");
});

Deno.test("a_confirmation_sent_but_not_recorded_is_not_retried", async () => {
  const out: { res?: Response } = {};
  const { deps, seen } = confirmDeps(confirmSub(), {
    recordEvent: () => Promise.reject(new Error("database down for a@example.invalid")),
  });
  const logged = await logsOf(async () => {
    out.res = await handle(await signed(checkoutEvent()), deps);
  });
  assertEquals(out.res?.status, 200);
  assertEquals(await out.res?.json(), { ok: true, confirmed: true });
  assertEquals(seen.mails.length, 1, "one mail");
  assertEquals(logged.length, 1, logged.join(" | "));
  assert(logged[0].includes("acc-1") && logged[0].includes("not recorded"), logged[0]);
  for (const never of ["@", "database down", "sub_", "cus_", "cs_", "evt_"]) {
    assert(!logged[0].includes(never), `never "${never}": ${logged[0]}`);
  }
});

Deno.test("the_confirmation_holds_no_id", async () => {
  const subs = [
    confirmSub({ discounts: ["di_test_1"] }),
    activeSub(365 * DAY),
    confirmSub({}, FOUR_WEEKLY_PRICE),
    confirmSub({}, { id: "price_unknown" }),
  ];
  for (const sub of subs) {
    const { deps, seen } = confirmDeps(sub);
    await handle(await signed(checkoutEvent()), deps);
    assertEquals(seen.mails.length, 1);
    const all = `${seen.mails[0].subject}\n${seen.mails[0].text}`;
    for (const never of ["sub_", "cus_", "cs_", "price_", "di_", "evt_", "acc-1", "http", "14 days"]) {
      assert(!all.includes(never), `never "${never}": ${all}`);
    }
  }
});

// ---------------------------------------------------------------------------------------------
// Fix round 1: only Stripe's 404 is "no such subscription"; any other failed read is a 502.

function invoiceEvent() {
  return {
    id: "evt_invoice_read",
    type: "invoice.payment_failed",
    created: T,
    data: {
      object: {
        parent: {
          subscription_details: { subscription: "sub_test_confirm", metadata: { account_id: "acc-1" } },
        },
      },
    },
  };
}

Deno.test("a_404_on_the_subscription_read_is_ignored_as_before", async () => {
  for (const event of [checkoutEvent(), invoiceEvent()]) {
    const { deps, seen } = confirmDeps(null);
    const out: { res?: Response } = {};
    const logged = await logsOf(async () => {
      out.res = await handle(await signed(event), deps);
    });
    const res = out.res!;
    // One line, the function and the event type only: a 404 here usually means a key of the wrong
    // mode or account, which nothing else would show.
    assertEquals(logged, [`stripe-webhook: ${event.type}: Stripe has no such subscription`], event.type);
    for (const never of ["acc-1", "sub_", "cus_", "cs_", "evt_", "@"]) {
      assert(!logged[0].includes(never), `never "${never}": ${logged[0]}`);
    }
    assertEquals(res.status, 200, event.type);
    assertEquals(await res.json(), { ignored: `no subscription on ${event.type}` });
    assertEquals(seen.written, [], event.type);
    assertEquals(seen.mails, [], event.type);
    assertEquals(seen.recorded, [], `${event.type}: nothing recorded, as before`);
  }
});

Deno.test("a_failed_subscription_read_is_502_and_stripe_redelivers", async () => {
  const failures: [string, () => Promise<never>, string][] = [
    ["a 500", () => Promise.reject(new SubscriptionReadError(500)), "(500)"],
    ["a 429", () => Promise.reject(new SubscriptionReadError(429)), "(429)"],
    [
      "a network error",
      () =>
        Promise.reject(
          new TypeError(
            "error sending request for url (https://api.stripe.com/v1/subscriptions/sub_test_confirm)",
          ),
        ),
      "(network)",
    ],
  ];
  for (const event of [checkoutEvent(), invoiceEvent()]) {
    for (const [name, failing, named] of failures) {
      const recorded = new Set<string>();
      let readWorks = false;
      const { deps, seen } = confirmDeps(null, {
        seenEvent: (id) => Promise.resolve(recorded.has(id)),
        recordEvent: (id) => (recorded.add(id), seen.recorded.push(id), Promise.resolve()),
        fetchSubscription: (id) =>
          readWorks ? Promise.resolve(id === "sub_test_confirm" ? confirmSub() : null) : failing(),
      });
      const out: { res?: Response } = {};
      const logged = await logsOf(async () => {
        out.res = await handle(await signed(event), deps);
      });
      const at = `${event.type}, ${name}`;
      assertEquals(out.res?.status, 502, at);
      assertEquals(seen.written, [], `${at}: nothing written`);
      assertEquals(seen.mails, [], `${at}: nothing sent`);
      assertEquals(seen.emailsAskedFor, [], `${at}: no address read`);
      assertEquals(seen.recorded, [], `${at}: nothing recorded, so Stripe redelivers`);
      assertEquals(logged.length, 1, `${at}: ${logged.join(" | ")}`);
      assert(logged[0].startsWith("stripe-webhook: "), logged[0]);
      assert(logged[0].includes(event.type) && logged[0].includes(named), logged[0]);
      for (const never of ["acc-1", "sub_", "cus_", "cs_", "evt_", "@", "https", "error sending"]) {
        assert(!logged[0].includes(never), `${at}: never "${never}": ${logged[0]}`);
      }

      // Stripe's redelivery, with the read working again: written, mailed once (checkout only), recorded.
      readWorks = true;
      const again = await handle(await signed(event), deps);
      assertEquals(again.status, 200, at);
      assertEquals(seen.written.length, 1, `${at}: written on the redelivery`);
      assertEquals(seen.mails.length, event.type === "checkout.session.completed" ? 1 : 0, at);
      assertEquals(seen.recorded, [event.id], at);
      const third = await handle(await signed(event), deps);
      assertEquals(await third.json(), { duplicate: event.id }, at);
      assertEquals(
        seen.mails.length,
        event.type === "checkout.session.completed" ? 1 : 0,
        `${at}: never again`,
      );
    }
  }
});

// ---------------------------------------------------------------------------------------------
// T1f (the founder's word, 2026-11-28): the reminder decides on a fresh read of the subscription,
// never on the event's copy, and names a promotion code when one applies.

const PROMOTION =
  "A promotion code applies to this subscription, so you are charged less than the price above.";
const TRIAL_TYPE = "customer.subscription.trial_will_end";

/** The event's copy as the staging proof saw it: still `trialing`, the old trial end 14 days out. */
function staleTrialEvent() {
  return trialEvent({ trial_end: T + 14 * DAY });
}

Deno.test("a_trial_ended_by_hand_gets_no_reminder", async () => {
  // The proof's case: the event's copy says trialing, 14 days out; Stripe says active now, the trial
  // end in the past (the card was charged when the trial was ended).
  const reads: string[] = [];
  const now = { ...trialEvent().data.object, status: "active", trial_end: T - 60 };
  const { deps, seen } = trialDeps({ fetchSubscription: readAs(now, reads) });
  const res = await handle(await signed(staleTrialEvent()), deps);
  assertEquals(res.status, 200);
  assertEquals(await res.json(), { ignored: "no charge is coming" });
  assertEquals(reads, ["sub_1"], "the event's own subscription id is read");
  assertEquals(seen.mails, [], "nothing mailed");
  assertEquals(seen.recorded, ["evt_trial_1"], "the event is recorded");
  assertEquals(seen.written, []);
});

Deno.test("the_reminders_date_comes_from_the_read", async () => {
  const read = { ...trialEvent().data.object, trial_end: T + 5 * DAY };
  const { deps, seen } = trialDeps({ fetchSubscription: readAs(read) });
  const res = await handle(await signed(staleTrialEvent()), deps);
  assertEquals(res.status, 200);
  assertEquals(seen.mails.length, 1);
  const text = seen.mails[0].text;
  assert(text.includes(`Your first charge is on ${chargeDate(T + 5 * DAY)}:`), text);
  assert(!text.includes(chargeDate(T + 14 * DAY)), `never the event's date: ${text}`);
  // And the price is the read's too: the event's copy carries the yearly price, the read 4-weekly.
  const fourWeekly = trialEvent({}, FOUR_WEEKLY_PRICE).data.object;
  const second = trialDeps({ fetchSubscription: readAs(fourWeekly) });
  await handle(await signed(trialEvent()), second.deps);
  assertEquals(second.seen.mails.length, 1);
  assert(
    second.seen.mails[0].text.includes("Knowlu, Every 4 weeks, $12.99 every 4 weeks"),
    second.seen.mails[0].text,
  );
  assert(!second.seen.mails[0].text.includes("Yearly"), second.seen.mails[0].text);
});

Deno.test("no_reminder_within_the_hour_of_the_charge", async () => {
  for (
    const [ahead, mailed] of [[3599, false], [3600, true], [3601, true], [0, false], [1, false]] as const
  ) {
    const read = { ...trialEvent().data.object, trial_end: T + ahead };
    // The event's copy is three days out: only the read can put the charge within the hour.
    const { deps, seen } = trialDeps({ fetchSubscription: readAs(read) });
    const res = await handle(await signed(trialEvent()), deps);
    assertEquals(res.status, 200, `${ahead}s ahead`);
    assertEquals(seen.mails.length, mailed ? 1 : 0, `${ahead}s ahead`);
    assertEquals(seen.recorded, ["evt_trial_1"], `${ahead}s ahead: recorded`);
    if (mailed) assert(seen.mails[0].text.includes(chargeDate(T + ahead)), seen.mails[0].text);
  }
});

Deno.test("a_read_set_to_cancel_gets_no_reminder", async () => {
  const read = { ...trialEvent().data.object, cancel_at_period_end: true };
  const { deps, seen } = trialDeps({ fetchSubscription: readAs(read) });
  // The event's copy says it is not set to cancel.
  const res = await handle(await signed(trialEvent({ cancel_at_period_end: false })), deps);
  assertEquals(res.status, 200);
  assertEquals(seen.mails, []);
  assertEquals(seen.recorded, ["evt_trial_1"]);
  // And the other way: a read still trialing for a copy that says canceled is mailed.
  const back = trialDeps({ fetchSubscription: readAs(trialEvent().data.object) });
  await handle(await signed(trialEvent({ status: "canceled", cancel_at_period_end: true })), back.deps);
  assertEquals(back.seen.mails.length, 1, "the read decides, either way");
});

Deno.test("no_subscription_id_on_the_trial_event_reads_nothing", async () => {
  for (const id of [undefined, "", 42, null, { id: "sub_1" }]) {
    const reads: string[] = [];
    const { deps, seen } = trialDeps({ fetchSubscription: readAs(trialEvent().data.object, reads) });
    const out: { res?: Response } = {};
    const logged = await logsOf(async () => {
      out.res = await handle(await signed(trialEvent({ id })), deps);
    });
    const at = JSON.stringify(id) ?? "absent";
    assertEquals(out.res?.status, 200, at);
    assertEquals(await out.res?.json(), { ignored: `no subscription on ${TRIAL_TYPE}` }, at);
    assertEquals(reads, [], `${at}: nothing read`);
    assertEquals(seen.mails, [], `${at}: nothing mailed`);
    assertEquals(seen.emailsAskedFor, [], at);
    assertEquals(seen.recorded, ["evt_trial_1"], `${at}: recorded`);
    assertEquals(logged, [], at);
  }
});

Deno.test("a_404_on_the_reminders_read_is_recorded_and_ignored", async () => {
  const { deps, seen } = trialDeps({ fetchSubscription: () => Promise.resolve(null) });
  const out: { res?: Response } = {};
  const logged = await logsOf(async () => {
    out.res = await handle(await signed(trialEvent()), deps);
  });
  assertEquals(out.res?.status, 200);
  assertEquals(await out.res?.json(), { ignored: `no subscription on ${TRIAL_TYPE}` });
  assertEquals(logged, [`stripe-webhook: ${TRIAL_TYPE}: Stripe has no such subscription`]);
  for (const never of ["acc-1", "sub_", "evt_", "@"]) {
    assert(!logged[0].includes(never), `never "${never}": ${logged[0]}`);
  }
  assertEquals(seen.mails, []);
  assertEquals(seen.emailsAskedFor, []);
  assertEquals(seen.recorded, ["evt_trial_1"], "recorded: nothing to remind about");
  assertEquals(seen.written, []);
});

Deno.test("a_failed_reminder_read_is_502_and_stripe_redelivers", async () => {
  const failures: [string, () => Promise<never>, string][] = [
    ["a 500", () => Promise.reject(new SubscriptionReadError(500)), "(500)"],
    ["a 429", () => Promise.reject(new SubscriptionReadError(429)), "(429)"],
    [
      "a network error",
      () =>
        Promise.reject(
          new TypeError("error sending request for url (https://api.stripe.com/v1/subscriptions/sub_1)"),
        ),
      "(network)",
    ],
  ];
  for (const [name, failing, named] of failures) {
    const recorded = new Set<string>();
    let readWorks = false;
    const works = readAs(trialEvent().data.object);
    const { deps, seen } = trialDeps({
      seenEvent: (id) => Promise.resolve(recorded.has(id)),
      recordEvent: (id) => (recorded.add(id), seen.recorded.push(id), Promise.resolve()),
      fetchSubscription: (id) => readWorks ? works(id) : failing(),
    });
    const out: { res?: Response } = {};
    const logged = await logsOf(async () => {
      out.res = await handle(await signed(trialEvent()), deps);
    });
    assertEquals(out.res?.status, 502, name);
    assertEquals(seen.mails, [], `${name}: nothing mailed`);
    assertEquals(seen.emailsAskedFor, [], `${name}: no address read`);
    assertEquals(seen.recorded, [], `${name}: nothing recorded, so Stripe redelivers`);
    assertEquals(seen.written, [], name);
    assertEquals(
      logged,
      [`stripe-webhook: ${TRIAL_TYPE}: the subscription could not be read ${named}`],
      name,
    );
    for (const never of ["acc-1", "sub_", "evt_", "@", "https", "error sending"]) {
      assert(!logged[0].includes(never), `${name}: never "${never}": ${logged[0]}`);
    }

    // Stripe's redelivery, with the read working again: mailed once and recorded.
    readWorks = true;
    const again = await handle(await signed(trialEvent()), deps);
    assertEquals(again.status, 200, name);
    assertEquals(await again.json(), { reminded: true }, name);
    assertEquals(seen.mails.length, 1, `${name}: mailed on the redelivery`);
    assertEquals(seen.recorded, ["evt_trial_1"], name);
    const third = await handle(await signed(trialEvent()), deps);
    assertEquals(await third.json(), { duplicate: "evt_trial_1" }, name);
    assertEquals(seen.mails.length, 1, `${name}: never again`);
  }
});

Deno.test("the_reminder_names_a_promotion_code_from_the_read", async () => {
  const shapes: [string, Record<string, unknown>][] = [
    ["a non-empty discounts array", { discounts: ["di_test_1"] }],
    ["a discount object", { discount: { id: "di_test_2", object: "discount" } }],
  ];
  for (const [name, over] of shapes) {
    const read = { ...trialEvent().data.object, ...over };
    const { deps, seen } = trialDeps({ fetchSubscription: readAs(read) });
    const res = await handle(await signed(trialEvent()), deps);
    assertEquals(res.status, 200, name);
    assertEquals(seen.mails.length, 1, name);
    const text = seen.mails[0].text;
    assertEquals(
      text,
      [
        "Your Knowlu free trial is ending.",
        "",
        `Your first charge is on ${chargeDate(T + 3 * DAY)}:`,
        "Knowlu, Yearly, $84.37 once a year, plus tax where it applies.",
        PROMOTION,
        "It renews automatically until you cancel.",
        "",
        "To cancel before then, open Knowlu and go to Settings, then Membership, then",
        "Manage subscription, or reply to this message and we will cancel it for you.",
      ].join("\n"),
      name,
    );
    assert(!text.includes("di_"), `no id: ${text}`);
  }
  // Without a discount on the read, no line: an empty array and a null discount, or neither field.
  for (const over of [{ discounts: [], discount: null }, {}]) {
    const { deps, seen } = trialDeps({ fetchSubscription: readAs({ ...trialEvent().data.object, ...over }) });
    await handle(await signed(trialEvent()), deps);
    assertEquals(seen.mails.length, 1);
    assert(!seen.mails[0].text.includes("promotion code"), seen.mails[0].text);
    assertEquals(seen.mails[0], trialReminder(trialEvent().data.object, deps.catalog, "a@example.invalid"));
  }
  // A discount on the event's copy alone adds nothing: the read has none.
  for (const over of shapes.map(([, o]) => o)) {
    const { deps, seen } = trialDeps({ fetchSubscription: readAs(trialEvent().data.object) });
    await handle(await signed(trialEvent(over)), deps);
    assertEquals(seen.mails.length, 1);
    assert(!seen.mails[0].text.includes("promotion code"), seen.mails[0].text);
  }
});

Deno.test("the_promotion_sentence_is_one_constant_for_both_mails", async () => {
  const text = await Deno.readTextFile(new URL("./handler.ts", import.meta.url));
  assertEquals(text.split(PROMOTION).length - 1, 1, "the sentence is written once in handler.ts");
  const withCode = { ...trialEvent().data.object, discounts: ["di_test_1"] };
  assert(trialReminder(withCode, catalogOf(), "a@example.invalid").text.includes(`\n${PROMOTION}\n`));
  assert(subscribeConfirmation(withCode, catalogOf(), "a@example.invalid").text.includes(`\n${PROMOTION}\n`));
});

// ---------------------------------------------------------------------------------------------
// The second-subscription guard, T2a (guard note G4, G7, G10): the webhook calls the guard after its
// early exits, once the subscription is in hand, and the row follows the kept subscription.

const STORED = "cus_test_confirm";

/** A subscription of the account's as Stripe holds it: live, on the 4-week price, unless `over` says. */
function stripeSub(id: string, created: number, over: Record<string, unknown> = {}): Json {
  return {
    id,
    object: "subscription",
    customer: STORED,
    metadata: { account_id: "acc-1" },
    status: "active",
    created,
    start_date: created,
    cancel_at_period_end: false,
    items: {
      data: [{
        current_period_end: T + 28 * DAY,
        price: {
          id: FOUR_WEEKLY_ID,
          unit_amount: 1299,
          currency: "usd",
          recurring: { interval: "week", interval_count: 4 },
        },
      }],
    },
    ...over,
  };
}

/** A `customer.subscription.<kind>` event carrying `copy` as its object. */
function aboutSub(kind: string, copy: Json, created = T, id = "evt_guard_1") {
  return { id, type: `customer.subscription.${kind}`, created, data: { object: structuredClone(copy) } };
}

/**
 * An invented Stripe, in memory. `log` keeps every call in order, and the row writes join it (as
 * `write <id>`), so a test can read what happened before what. `fail(name, ...)` queues what the next
 * calls of that name throw instead ("list", "fetch", "fetch <id>", "refund", "mark", "cancel").
 * The list leaves cancelled subscriptions out, as Stripe's default list does; `listAs` makes it lag.
 */
class FakeStripe implements GuardStripe {
  log: string[] = [];
  subs = new Map<string, Json>();
  invoices = new Map<string, Json[]>();
  paymentOfInvoice = new Map<string, string>();
  payments = new Map<string, { amount: number; refunded: number }>();
  listAs: Json | null = null;
  onRead: (id: string) => void = () => {};
  private failures = new Map<string, unknown[]>();

  constructor(...subs: Json[]) {
    for (const s of subs) this.subs.set(s.id, structuredClone(s));
  }

  paid(subId: string, invoiceId: string, paymentId: string, amount: number): this {
    this.invoices.set(subId, [...(this.invoices.get(subId) ?? []), {
      id: invoiceId,
      object: "invoice",
      status: "paid",
      amount_paid: amount,
      parent: { subscription_details: { subscription: subId } },
    }]);
    this.paymentOfInvoice.set(invoiceId, paymentId);
    this.payments.set(paymentId, { amount, refunded: 0 });
    return this;
  }

  fail(name: string, ...what: unknown[]): this {
    this.failures.set(name, [...(this.failures.get(name) ?? []), ...what]);
    return this;
  }

  private take(...names: string[]): Promise<void> {
    for (const name of names) {
      const queue = this.failures.get(name);
      if (queue && queue.length > 0) return Promise.reject(queue.shift());
    }
    return Promise.resolve();
  }

  /** The webhook's `fetchSubscription`: `null` for an id Stripe does not hold. */
  async read(id: string): Promise<Json | null> {
    this.log.push(`fetch ${id}`);
    await this.take(`fetch ${id}`, "fetch");
    const s = this.subs.get(id);
    this.onRead(id);
    return s ? structuredClone(s) : null;
  }

  async listSubscriptions(customerId: string): Promise<unknown> {
    this.log.push("list");
    await this.take("list");
    if (this.listAs) return structuredClone(this.listAs);
    const data = [...this.subs.values()].filter((s) => s.customer === customerId && s.status !== "canceled");
    return { object: "list", has_more: false, data: structuredClone(data) };
  }

  async paidInvoices(subscriptionId: string): Promise<unknown> {
    this.log.push(`invoices ${subscriptionId}`);
    await this.take("invoices");
    return {
      object: "list",
      has_more: false,
      data: structuredClone(this.invoices.get(subscriptionId) ?? []),
    };
  }

  async invoicePayments(invoiceId: string): Promise<unknown> {
    this.log.push(`invoice payments ${invoiceId}`);
    await this.take("invoice payments");
    const payment = { type: "payment_intent", payment_intent: this.paymentOfInvoice.get(invoiceId) };
    return {
      object: "list",
      has_more: false,
      data: [{ object: "invoice_payment", status: "paid", payment }],
    };
  }

  async readPayment(paymentId: string): Promise<unknown> {
    this.log.push(`payment ${paymentId}`);
    await this.take("payment");
    const p = this.payments.get(paymentId)!;
    return {
      id: paymentId,
      object: "payment_intent",
      latest_charge: { amount: p.amount, amount_refunded: p.refunded },
    };
  }

  async refund(paymentId: string, amount: number, _key: string): Promise<void> {
    this.log.push(`refund ${paymentId} ${amount}`);
    await this.take("refund");
    this.payments.get(paymentId)!.refunded += amount;
  }

  async mark(subscriptionId: string, outcome: Outcome): Promise<void> {
    this.log.push(`mark ${subscriptionId} ${outcome}`);
    await this.take("mark");
    const s = this.subs.get(subscriptionId);
    s.metadata = { ...s.metadata, [MARK_KEY]: outcome };
  }

  async cancel(subscriptionId: string): Promise<void> {
    this.log.push(`cancel ${subscriptionId}`);
    await this.take("cancel");
    this.subs.get(subscriptionId).status = "canceled";
  }
}

/** The account's row, as the webhook's reads and writes see it. */
interface Row {
  sub: string | null;
  status: string | null;
  at: string | null;
}

const at = (seconds: number) => new Date(seconds * 1000).toISOString();

/** `trialDeps` over `stripe` and a live row: each write moves the row, and every read reads it. */
function guardDeps(
  stripe: FakeStripe,
  row: Row = { sub: null, status: null, at: null },
  over: Partial<Deps> = {},
) {
  const clock = { now: T };
  const { deps, seen } = trialDeps({
    nowSeconds: () => clock.now,
    currentUpdatedAt: () => Promise.resolve(row.at),
    currentSubscriptionId: () => Promise.resolve(row.sub),
    accountCustomerId: () => Promise.resolve(STORED),
    writeEntitlement: (accountId, w, updatedAt) => {
      seen.written.push([accountId, w, updatedAt]);
      stripe.log.push(`write ${w.stripe_subscription_id}`);
      row.sub = w.stripe_subscription_id;
      row.status = w.status;
      row.at = updatedAt;
      return Promise.resolve();
    },
    fetchSubscription: (id) => stripe.read(id),
    guard: stripe,
    ...over,
  });
  return { deps, seen, row, clock };
}

/** The row writes, as `[subscription id, status, stamp]`. */
function writes(seen: Seen): [string | null, string, string][] {
  return seen.written.map((w) => {
    const [, row, stamp] = w as [string, { stripe_subscription_id: string | null; status: string }, string];
    return [row.stripe_subscription_id, row.status, stamp];
  });
}

/** Handles `event` with `console.error` captured. */
async function run(event: unknown, deps: Deps): Promise<{ res: Response; logged: string[] }> {
  const out: { res?: Response } = {};
  const logged = await logsOf(async () => {
    out.res = await handle(await signed(event), deps);
  });
  return { res: out.res!, logged };
}

/** No Stripe id, request path, address or error text in any line (G10). */
function assertCleanLines(logged: string[]) {
  for (const l of logged) {
    assert(l.startsWith("stripe-webhook: "), l);
    for (const never of ["sub_", "cus_", "pi_", "in_", "evt_", "/v1/", "@", "https"]) {
      assert(!l.includes(never), `never "${never}": ${l}`);
    }
  }
}

const CANCELLED_LINE = (outcome: string) =>
  `stripe-webhook: acc-1: a second subscription was cancelled (${outcome})`;
const LEFT_LINE = (reason: string) =>
  `stripe-webhook: acc-1: two live subscriptions were left as they are (${reason})`;
const MARKED_B = { account_id: "acc-1", [MARK_KEY]: "refunded" };

Deno.test("a_second_live_subscription_is_cancelled_and_the_row_names_the_first", async () => {
  const cases: [string, Record<string, unknown>, number, Outcome][] = [
    ["a paid duplicate", { status: "active" }, 1299, "refunded"],
    ["a trial duplicate", { status: "trialing", trial_end: T + 14 * DAY }, 0, "nothing_charged"],
  ];
  for (const [name, over, charged, outcome] of cases) {
    const a = stripeSub("sub_A", T - 100, over);
    const b = stripeSub("sub_B", T - 50, over);
    const stripe = new FakeStripe(a, b);
    if (charged > 0) stripe.paid("sub_B", "in_B", "pi_B", charged);
    const { deps, seen, row } = guardDeps(stripe);
    const { res, logged } = await run(aboutSub("created", b), deps);
    assertEquals(res.status, 200, name);
    assertEquals(await res.json(), { ok: true }, name);
    assertEquals(stripe.subs.get("sub_B").status, "canceled", `${name}: the later one is cancelled`);
    assertEquals(stripe.subs.get("sub_B").metadata[MARK_KEY], outcome, `${name}: and marked`);
    assertEquals(stripe.subs.get("sub_A").status, over.status, `${name}: the first is untouched`);
    assertEquals(stripe.subs.get("sub_A").metadata[MARK_KEY], undefined, name);
    assertEquals(
      stripe.log.filter((l) => l.startsWith("refund")),
      charged > 0 ? [`refund pi_B ${charged}`] : [],
      `${name}: refunded once, or not at all`,
    );
    assertEquals(row.sub, "sub_A", `${name}: the row names the first`);
    assertEquals(row.status, over.status, name);
    assertEquals(writes(seen).at(-1)?.[0], "sub_A", name);
    assertEquals(seen.recorded, ["evt_guard_1"], name);
    assertEquals(logged, [CANCELLED_LINE(outcome)], name);
    assertCleanLines(logged);
  }
});

Deno.test("the_duplicates_cancel_never_marks_the_row_canceled", async () => {
  // The guard has cancelled B; its marked `updated` (from the mark) and `deleted` events follow.
  for (const lagging of [false, true]) {
    const a = stripeSub("sub_A", T - 100);
    const b = stripeSub("sub_B", T - 50, { status: "canceled", metadata: MARKED_B });
    const stripe = new FakeStripe(a, b);
    // A list that still shows B live, marked, as it was a moment before the cancel.
    if (lagging) stripe.listAs = { object: "list", has_more: false, data: [a, { ...b, status: "active" }] };
    const row: Row = { sub: "sub_A", status: "active", at: at(T) };
    const { deps, seen } = guardDeps(stripe, row);
    const events = [
      aboutSub("updated", { ...b, status: "active" }, T + 10, "evt_guard_u"),
      aboutSub("deleted", b, T + 20, "evt_guard_d"),
    ];
    for (const event of events) {
      const { res } = await run(event, deps);
      assertEquals(res.status, 200, `${event.type}, lagging ${lagging}`);
    }
    for (const [sub, status] of writes(seen)) {
      assertEquals(sub, "sub_A", `lagging ${lagging}: never the duplicate`);
      assertEquals(status, "active", `lagging ${lagging}: never canceled`);
    }
    if (!lagging) assertEquals(seen.written, [], "a marked event writes nothing");
    assertEquals(row.sub, "sub_A");
    assertEquals(row.status, "active");
    assertEquals(stripe.log.filter((l) => /^(refund|mark|cancel)/.test(l)), [], "nothing more to do");
  }
});

Deno.test("an_ended_subscription_does_not_overwrite_a_live_one", async () => {
  // A resubscriber: O was cancelled, N is live and the row names it; O's late `deleted` arrives.
  const o = stripeSub("sub_O", T - 1000, { status: "canceled" });
  const n = stripeSub("sub_N", T - 100);
  const stripe = new FakeStripe(o, n);
  const row: Row = { sub: "sub_N", status: "active", at: at(T - 50) };
  const { deps, seen } = guardDeps(stripe, row);
  const { res, logged } = await run(aboutSub("deleted", o), deps);
  assertEquals(res.status, 200);
  assertEquals(await res.json(), { ok: true });
  assertEquals(writes(seen), [["sub_N", "active", at(T)]], "written from N's own read");
  assertEquals(stripe.log, ["list", "fetch sub_N", "write sub_N"], "the list first, then N's read");
  assertEquals(row.status, "active");
  assertEquals(logged, []);
  assertEquals(seen.recorded, ["evt_guard_1"]);
});

Deno.test("the_row_prefers_a_live_subscription_the_cloud_works_for", async () => {
  // Two counted, the earlier `past_due`: not the clear case, so nothing is cancelled; the row is
  // written from the `active` one, on its own read.
  const o = stripeSub("sub_O", T - 1000, { status: "canceled" });
  const p = stripeSub("sub_P", T - 200, { status: "past_due" });
  const q = stripeSub("sub_Q", T - 100);
  {
    const stripe = new FakeStripe(o, p, q);
    const { deps, seen } = guardDeps(stripe);
    const { res, logged } = await run(aboutSub("deleted", o), deps);
    assertEquals(res.status, 200);
    assertEquals(writes(seen), [["sub_Q", "active", at(T)]]);
    assertEquals(logged, [LEFT_LINE("the first is not active or trialing on its own read")]);
    assertEquals(stripe.log.filter((l) => /^(refund|mark|cancel)/.test(l)), []);
  }
  {
    // The list still shows Q live; its own read shows it ended: the event's own copy, as today.
    const stripe = new FakeStripe(o, p, { ...q, status: "canceled" });
    stripe.listAs = { object: "list", has_more: false, data: [p, q] };
    const { deps, seen } = guardDeps(stripe);
    const { res } = await run(aboutSub("deleted", o), deps);
    assertEquals(res.status, 200);
    assertEquals(writes(seen), [["sub_O", "canceled", at(T)]], "the event's own copy");
    assert(stripe.log.includes("fetch sub_Q"), stripe.log.join(", "));
  }
});

Deno.test("the_guards_stamp_is_the_time_of_its_read_and_never_moves_backward", async () => {
  const a = stripeSub("sub_A", T - 100);
  const b = stripeSub("sub_B", T - 50);
  {
    // The kept one's read returns at T+7: the guard's write carries T+7, not the event's `created`.
    const stripe = new FakeStripe(a, b);
    const { deps, seen, clock } = guardDeps(stripe);
    stripe.onRead = (id) => {
      if (id === "sub_A") clock.now = T + 7;
    };
    const { res } = await run(aboutSub("created", b), deps);
    assertEquals(res.status, 200);
    assertEquals(writes(seen), [["sub_B", "active", at(T)], ["sub_A", "active", at(T + 7)]]);
    // An event older than the guard's read is stale after it: A's own event at T+5 writes nothing.
    const older = await run(aboutSub("updated", a, T + 5, "evt_guard_older"), deps);
    assertEquals(await older.res.json(), { stale: "evt_guard_older" });
    assertEquals(seen.written.length, 2, "nothing more written");
  }
  {
    // The row's own stamp is later than the guard's clock: the write keeps the row's stamp.
    const stripe = new FakeStripe(a, b);
    const row: Row = { sub: "sub_B", status: "active", at: at(T + 100) };
    const { deps, seen } = guardDeps(stripe, row);
    const { res } = await run(aboutSub("created", b), deps);
    assertEquals(await res.json(), { stale: "evt_guard_1" });
    assertEquals(writes(seen), [["sub_A", "active", at(T + 100)]], "never earlier than the row");
  }
});

Deno.test("a_late_copy_of_the_cancelled_duplicate_does_not_rewrite_the_row", async () => {
  const a = stripeSub("sub_A", T - 100);
  const b = stripeSub("sub_B", T - 50);
  const stripe = new FakeStripe(a, b);
  const { deps, seen, row, clock } = guardDeps(stripe);
  stripe.onRead = (id) => {
    if (id === "sub_A") clock.now = T + 7;
  };
  // A's late event triggers the guard, which cancels B and writes the row from A's read at T+7.
  const first = await run(aboutSub("updated", a, T, "evt_guard_a"), deps);
  assertEquals(first.res.status, 200);
  assertEquals(stripe.subs.get("sub_B").status, "canceled");
  assertEquals(row.sub, "sub_A");
  const before = seen.written.length;
  // B's `created` copy, made after A's event and before the guard's read, still live and unmarked.
  const late = await run(aboutSub("created", b, T + 3, "evt_guard_b"), deps);
  assertEquals(late.res.status, 200);
  assertEquals(await late.res.json(), { stale: "evt_guard_b" });
  assertEquals(seen.written.length, before, "it writes nothing");
  assertEquals(row.sub, "sub_A");
  assertEquals(row.status, "active");
});

Deno.test("a_row_left_on_a_cancelled_duplicate_is_moved_to_the_one_counted", async () => {
  const a = stripeSub("sub_A", T - 100);
  const b = stripeSub("sub_B", T - 50, { status: "canceled", metadata: MARKED_B });
  {
    // The race: a delivery about B wrote the row after the guard's write. A's stale event finds it.
    const stripe = new FakeStripe(a, b);
    const row: Row = { sub: "sub_B", status: "active", at: at(T + 50) };
    const { deps, seen } = guardDeps(stripe, row);
    const { res } = await run(aboutSub("updated", a, T, "evt_guard_a"), deps);
    assertEquals(await res.json(), { stale: "evt_guard_a" });
    assertEquals(writes(seen), [["sub_A", "active", at(T + 50)]], "from A's read, under the guard's stamp");
    assert(stripe.log.includes("fetch sub_A"), stripe.log.join(", "));
  }
  {
    // A row that already names A is not written, and A is not read.
    const stripe = new FakeStripe(a, b);
    const row: Row = { sub: "sub_A", status: "active", at: at(T + 50) };
    const { deps, seen } = guardDeps(stripe, row);
    await run(aboutSub("updated", a, T, "evt_guard_a"), deps);
    assertEquals(seen.written, []);
    assert(!stripe.log.includes("fetch sub_A"), stripe.log.join(", "));
  }
  {
    // The one counted carries the mark on its own read: never written.
    const marked = stripeSub("sub_X", T - 100, { metadata: { account_id: "acc-1", [MARK_KEY]: "held" } });
    const stripe = new FakeStripe(marked, b);
    const row: Row = { sub: "sub_B", status: "active", at: at(T + 50) };
    const { deps, seen } = guardDeps(stripe, row);
    await run(aboutSub("updated", marked, T, "evt_guard_x"), deps);
    assertEquals(seen.written, []);
    assertEquals(row.sub, "sub_B");
  }
});

Deno.test("a_definite_mark_refusal_still_cancels_and_is_left_for_a_by_hand_notice", async () => {
  const a = stripeSub("sub_A", T - 100);
  const b = stripeSub("sub_B", T - 50);
  const stripe = new FakeStripe(a, b).paid("sub_B", "in_B", "pi_B", 1299)
    .fail("mark", new GuardStripeError(403, null));
  const { deps, seen, row } = guardDeps(stripe);
  const { res, logged } = await run(aboutSub("created", b), deps);
  assertEquals(res.status, 200);
  assertEquals(stripe.log.filter((l) => l.startsWith("refund")), ["refund pi_B 1299"]);
  assertEquals(stripe.subs.get("sub_B").status, "canceled", "the cancel still goes");
  assertEquals(stripe.subs.get("sub_B").metadata[MARK_KEY], undefined, "unmarked");
  assertEquals(logged, [
    "stripe-webhook: customer.subscription.created: the guard could not mark (403)",
    CANCELLED_LINE("refunded"),
  ]);
  assertCleanLines(logged);
  assertEquals(row.sub, "sub_A");
  assertEquals(seen.recorded, ["evt_guard_1"]);
  // B's unmarked `deleted` follows: it sends no notice and does not write over A's row.
  const written = seen.written.length;
  const after = await run(aboutSub("deleted", stripe.subs.get("sub_B"), T + 10, "evt_guard_d"), deps);
  assertEquals(after.res.status, 200);
  assertEquals(seen.mails, [], "no notice");
  assertEquals(row.sub, "sub_A");
  assertEquals(row.status, "active");
  for (const [sub, status] of writes(seen).slice(written)) {
    assertEquals([sub, status], ["sub_A", "active"]);
  }
});

Deno.test("a_live_subscriptions_row_is_written_before_the_guard_list", async () => {
  const failures = [
    ["a 503", new GuardStripeError(503, null), "503"],
    ["a 429", new GuardStripeError(429, "rate_limit"), "429"],
    ["the network", new GuardStripeError("network", null), "network"],
  ] as const;
  for (const [name, failure, what] of failures) {
    const a = stripeSub("sub_A", T - 100);
    const b = stripeSub("sub_B", T - 50);
    const stripe = new FakeStripe(a, b).fail("list", failure);
    const { deps, seen } = guardDeps(stripe);
    const { res, logged } = await run(aboutSub("created", b), deps);
    assertEquals(res.status, 502, name);
    assertEquals(writes(seen), [["sub_B", "active", at(T)]], `${name}: the event's row is written`);
    assertEquals(stripe.log, ["write sub_B", "list"], `${name}: before the list`);
    assertEquals(seen.recorded, [], `${name}: nothing recorded, so Stripe redelivers`);
    assertEquals(stripe.subs.get("sub_B").status, "active", name);
    assertEquals(
      logged,
      [`stripe-webhook: customer.subscription.created: the guard could not list (${what})`],
      name,
    );
  }
});

Deno.test("a_definite_list_refusal_writes_the_row_logs_one_line_and_answers_200", async () => {
  const cases: [string, (s: FakeStripe) => void, string][] = [
    ["a 403", (s) => s.fail("list", new GuardStripeError(403, null)), "Stripe refused a read, 403"],
    [
      "a 404",
      (s) => s.fail("list", new GuardStripeError(404, "resource_missing")),
      "Stripe refused a read, 404",
    ],
    ["has_more", (s) => (s.listAs = { object: "list", has_more: true, data: [] }), "the list was not whole"],
    [
      "an item without a subscription id",
      (
        s,
      ) => (s.listAs = {
        object: "list",
        has_more: false,
        data: [{ id: "nope", status: "active", created: T }],
      }),
      "the list was not whole",
    ],
  ];
  for (const [name, setUp, reason] of cases) {
    const a = stripeSub("sub_A", T - 100);
    const b = stripeSub("sub_B", T - 50);
    const stripe = new FakeStripe(a, b);
    setUp(stripe);
    const { deps, seen } = guardDeps(stripe);
    const { res, logged } = await run(aboutSub("created", b), deps);
    assertEquals(res.status, 200, name);
    assertEquals(await res.json(), { ok: true }, name);
    assertEquals(writes(seen), [["sub_B", "active", at(T)]], name);
    assertEquals(seen.recorded, ["evt_guard_1"], name);
    assertEquals(logged, [LEFT_LINE(reason)], name);
    assertEquals(stripe.subs.get("sub_B").status, "active", `${name}: nothing cancelled`);
  }
});

Deno.test("an_ended_event_with_a_refused_list_writes_its_own_copy", async () => {
  const o = stripeSub("sub_O", T - 1000, { status: "canceled" });
  const n = stripeSub("sub_N", T - 100);
  {
    const stripe = new FakeStripe(o, n).fail("list", new GuardStripeError(403, null));
    const { deps, seen } = guardDeps(stripe);
    const { res, logged } = await run(aboutSub("deleted", o), deps);
    assertEquals(res.status, 200);
    assertEquals(writes(seen), [["sub_O", "canceled", at(T)]], "its own copy, as today");
    assertEquals(logged, [LEFT_LINE("Stripe refused a read, 403")]);
    assertEquals(seen.recorded, ["evt_guard_1"]);
  }
  {
    // A transient failure: 502 and nothing written.
    const stripe = new FakeStripe(o, n).fail("list", new GuardStripeError(500, null));
    const { deps, seen } = guardDeps(stripe);
    const { res, logged } = await run(aboutSub("deleted", o), deps);
    assertEquals(res.status, 502);
    assertEquals(seen.written, []);
    assertEquals(seen.recorded, []);
    assertEquals(logged, ["stripe-webhook: customer.subscription.deleted: the guard could not list (500)"]);
  }
});

Deno.test("the_guard_runs_on_a_stale_event", async () => {
  const a = stripeSub("sub_A", T - 100, { status: "trialing" });
  const b = stripeSub("sub_B", T - 50, { status: "trialing" });
  const stripe = new FakeStripe(a, b);
  const row: Row = { sub: "sub_A", status: "trialing", at: at(T + 100) };
  const { deps, seen } = guardDeps(stripe, row);
  const { res, logged } = await run(aboutSub("updated", a, T), deps);
  assertEquals(await res.json(), { stale: "evt_guard_1" });
  assertEquals(stripe.subs.get("sub_B").status, "canceled");
  assertEquals(stripe.subs.get("sub_B").metadata[MARK_KEY], "nothing_charged");
  assertEquals(writes(seen), [["sub_A", "trialing", at(T + 100)]]);
  assertEquals(logged, [CANCELLED_LINE("nothing_charged")]);
});

Deno.test("a_deleted_account_is_still_ignored_before_any_stripe_call", async () => {
  const a = stripeSub("sub_A", T - 100);
  const b = stripeSub("sub_B", T - 50);
  const stripe = new FakeStripe(a, b);
  const asked: string[] = [];
  const { deps, seen } = guardDeps(stripe, undefined, {
    accountExists: () => Promise.resolve(false),
    accountCustomerId: (id) => (asked.push(id), Promise.resolve(STORED)),
    currentSubscriptionId: (id) => (asked.push(id), Promise.resolve(null)),
  });
  const { res, logged } = await run(aboutSub("created", b), deps);
  assertEquals(await res.json(), { ignored: "no such account" });
  assertEquals(stripe.log, [], "no Stripe call");
  assertEquals(asked, [], "no read of the account's customer or row");
  assertEquals(seen.written, []);
  assertEquals(logged, []);
});

Deno.test("an_event_on_another_customer_changes_no_subscription", async () => {
  const cases: [string, Record<string, unknown>, string | null][] = [
    ["another customer", { customer: "cus_other" }, STORED],
    ["no customer on the subscription", { customer: undefined }, STORED],
    ["no customer stored for the account", {}, null],
  ];
  for (const [name, over, stored] of cases) {
    const a = stripeSub("sub_A", T - 100);
    const b = stripeSub("sub_B", T - 50);
    const stripe = new FakeStripe(a, b);
    const { deps, seen } = guardDeps(stripe, undefined, { accountCustomerId: () => Promise.resolve(stored) });
    const { res, logged } = await run(aboutSub("created", { ...b, ...over }), deps);
    assertEquals(res.status, 200, name);
    assertEquals(stripe.log, ["write sub_B"], `${name}: the event's own row, and no Stripe call`);
    assertEquals(stripe.subs.get("sub_B").status, "active", name);
    assertEquals(writes(seen).length, 1, name);
    assertEquals(logged, [LEFT_LINE("a subscription on another customer")], name);
  }
});

Deno.test("the_guards_refusals_are_lines_without_a_5xx", async () => {
  const a = stripeSub("sub_A", T - 100);
  const b = stripeSub("sub_B", T - 50);
  {
    // A definite refund refusal: read again, something remains, so `held`; the code is kept.
    const stripe = new FakeStripe(a, b).paid("sub_B", "in_B", "pi_B", 1299)
      .fail("refund", new GuardStripeError(400, "charge_disputed"));
    const { deps } = guardDeps(stripe);
    const { res, logged } = await run(aboutSub("created", b), deps);
    assertEquals(res.status, 200);
    assertEquals(logged, [
      "stripe-webhook: customer.subscription.created: the guard could not refund (400, charge_disputed)",
      CANCELLED_LINE("held"),
    ]);
    assertCleanLines(logged);
  }
  {
    // A definite cancel refusal, the subscription still live on its read: left for a by-hand fix.
    const stripe = new FakeStripe(a, b).fail("cancel", new GuardStripeError(400, "resource_missing"));
    const { deps, row } = guardDeps(stripe);
    const { res, logged } = await run(aboutSub("created", b), deps);
    assertEquals(res.status, 200);
    assertEquals(logged, [LEFT_LINE("the cancel was refused, 400")]);
    assertCleanLines(logged);
    assertEquals(row.sub, "sub_A", "the row still follows the kept one");
  }
  {
    // A transient one at any step: 502, the step and status only, nothing recorded.
    const stripe = new FakeStripe(a, b).fail("fetch sub_B", new SubscriptionReadError(503));
    const { deps, seen } = guardDeps(stripe);
    const { res, logged } = await run(aboutSub("created", b), deps);
    assertEquals(res.status, 502);
    assertEquals(seen.recorded, []);
    assertEquals(logged, [
      "stripe-webhook: customer.subscription.created: the guard could not re-read (503)",
    ]);
  }
});

Deno.test("index.ts reads the stored customer and the row's subscription by account id", async () => {
  const text = await Deno.readTextFile(new URL("./index.ts", import.meta.url));
  const customer = text.match(/accountCustomerId: async \(accountId\) => \{[\s\S]*?\n {6}\},/);
  assert(customer, "could not find accountCustomerId's body in index.ts");
  assert(customer[0].includes('"accounts",'), customer[0]);
  assert(
    customer[0].includes("`id=eq.${encodeURIComponent(accountId)}&select=stripe_customer_id&limit=1`"),
    customer[0],
  );
  const current = text.match(/currentSubscriptionId: async \(accountId\) => \{[\s\S]*?\n {6}\},/);
  assert(current, "could not find currentSubscriptionId's body in index.ts");
  assert(current[0].includes('"entitlements",'), current[0]);
  assert(
    current[0].includes("`account_id=eq.${encodeURIComponent(accountId)}&select=stripe_subscription_id`"),
    current[0],
  );
  // The guard's calls are its own requests, with the key the function already reads.
  assert(/guard: guardStripeFrom\(stripeKey, globalThis\.fetch\)/.test(text), "the guard's calls are wired");
  // `accountEmail`'s pin still holds: the email read is not folded into the customer read.
  const email = text.match(/accountEmail: async \(accountId\) => \{[\s\S]*?\n {6}\},/);
  assert(email && email[0].includes("`id=eq.${encodeURIComponent(accountId)}&select=email&limit=1`"));
});

// ---------------------------------------------------------------------------------------------
// The second-subscription guard, T2b (guard note G8): the order on each event, the skips, the
// duplicate notice and the cancel lines it shares with the confirmation.

const NOTICE_SUBJECT = "We cancelled a second Knowlu subscription";
const NOTICE_OPENING =
  "Your account had two Knowlu subscriptions, started moments apart. You need only one, " +
  "so we kept the one you started first and cancelled the other straight away.";
const NOTICE_REPLY = "If you meant to keep the other one, reply to this message and we will sort it out.";
const MONEY_LINES: Record<Outcome, string> = {
  nothing_charged: "The cancelled one had not charged you anything.",
  // G0 (U1) did not show the tax coming back, so the line does not say "in full" (G8, review M3).
  refunded: "Its charge is refunded, to the card or account you paid with.",
  held: "Its charge has not been refunded yet. Reply to this message and we will refund it.",
};
const OUR_MISTAKE = "This refund is for our mistake. It is not a money-back refund.";
const OUTCOMES: Outcome[] = ["nothing_charged", "refunded", "held"];

/** The yearly price's item, laid over a `stripeSub`. */
const YEARLY_ITEMS = {
  items: {
    data: [{
      current_period_end: T + 365 * DAY,
      price: {
        id: YEARLY_ID,
        unit_amount: 8437,
        currency: "usd",
        recurring: { interval: "year", interval_count: 1 },
      },
    }],
  },
};

/** A duplicate the guard has marked `outcome` and cancelled, as its `deleted` event carries it (U4). */
function markedSub(id: string, created: number, outcome: string, over: Record<string, unknown> = {}): Json {
  return stripeSub(id, created, {
    status: "canceled",
    metadata: { account_id: "acc-1", [MARK_KEY]: outcome },
    ...over,
  });
}

/** `guardDeps`, with every send and record joining `stripe.log` (as `send` and `record`). */
function loggedDeps(stripe: FakeStripe, row?: Row, over: Partial<Deps> = {}) {
  const out = guardDeps(stripe, row, over);
  const send = out.deps.sendEmail;
  const record = out.deps.recordEvent;
  out.deps.sendEmail = (m) => (stripe.log.push("send"), send(m));
  out.deps.recordEvent = (id, type, created) => (stripe.log.push("record"), record(id, type, created));
  return out;
}

const ROW_ON_A: () => Row = () => ({ sub: "sub_A", status: "active", at: at(T) });

Deno.test("a_guard_failure_on_checkout_completed_answers_502_before_any_send", async () => {
  // A's checkout completes while B, a later paid duplicate, is live: the guard runs before the mail.
  const failures: [string, string, unknown, string][] = [
    ["the list, a 503", "list", new GuardStripeError(503, null), "list (503)"],
    ["the re-read, a 500", "fetch sub_B", new SubscriptionReadError(500), "re-read (500)"],
    [
      "the refund, a key in use",
      "refund",
      new GuardStripeError(409, "idempotency_key_in_use"),
      "refund (409)",
    ],
    ["the mark, a 429", "mark", new GuardStripeError(429, "rate_limit"), "mark (429)"],
    ["the cancel, the network", "cancel", new GuardStripeError("network", null), "cancel (network)"],
  ];
  for (const [name, step, failure, line] of failures) {
    const a = stripeSub("sub_A", T - 100);
    const b = stripeSub("sub_B", T - 50);
    const stripe = new FakeStripe(a, b).paid("sub_B", "in_B", "pi_B", 1299).fail(step, failure);
    const recorded = new Set<string>();
    const { deps, seen } = loggedDeps(stripe, undefined, {
      seenEvent: (id) => Promise.resolve(recorded.has(id)),
      recordEvent: (id) => (recorded.add(id), seen.recorded.push(id), Promise.resolve()),
    });
    const event = checkoutEvent({ subscription: "sub_A" });
    const first = await run(event, deps);
    assertEquals(first.res.status, 502, name);
    assertEquals(writes(seen)[0]?.[0], "sub_A", `${name}: the row was written first`);
    assert(!stripe.log.includes("send"), `${name}: no send was tried: ${stripe.log.join(", ")}`);
    assertEquals(seen.mails, [], `${name}: nothing sent`);
    assertEquals(seen.recorded, [], `${name}: nothing recorded, so Stripe redelivers`);
    assertEquals(
      first.logged,
      [`stripe-webhook: checkout.session.completed: the guard could not ${line}`],
      name,
    );
    // Stripe redelivers: the guard finishes, then the confirmation, then the record, once.
    const second = await run(event, deps);
    assertEquals(second.res.status, 200, name);
    assertEquals(seen.mails.map((m) => m.subject), ["Your Knowlu subscription has started"], name);
    assertEquals(
      stripe.log.slice(stripe.log.lastIndexOf("cancel sub_B")),
      ["cancel sub_B", "write sub_A", "send", "record"],
      `${name}: the guard, the row, the confirmation, the record`,
    );
    assertEquals(stripe.subs.get("sub_B").status, "canceled", name);
    assertEquals(seen.recorded, ["evt_checkout_1"], name);
  }
});

Deno.test("no_confirmation_and_no_reminder_for_a_duplicate", async () => {
  {
    // B's own checkout: this run cancels B, so B gets no confirmation (D6b), though its read said active.
    const a = stripeSub("sub_A", T - 100);
    const b = stripeSub("sub_B", T - 50);
    const stripe = new FakeStripe(a, b).paid("sub_B", "in_B", "pi_B", 1299);
    const { deps, seen } = loggedDeps(stripe);
    const { res } = await run(checkoutEvent({ subscription: "sub_B" }), deps);
    assertEquals(res.status, 200);
    assertEquals(await res.json(), { ok: true, confirmed: false });
    assertEquals(stripe.subs.get("sub_B").status, "canceled");
    assertEquals(seen.mails, [], "no confirmation for the duplicate this run cancelled");
    assertEquals(seen.recorded, ["evt_checkout_1"]);
  }
  {
    // B carries the mark (an earlier run marked it and its cancel was refused) and this run's list is
    // not whole, so the guard leaves it: the mark alone skips the confirmation.
    const a = stripeSub("sub_A", T - 100);
    const b = stripeSub("sub_B", T - 50, { metadata: { account_id: "acc-1", [MARK_KEY]: "held" } });
    const stripe = new FakeStripe(a, b);
    stripe.listAs = { object: "list", has_more: true, data: [] };
    const { deps, seen } = loggedDeps(stripe);
    const { res } = await run(checkoutEvent({ subscription: "sub_B" }), deps);
    assertEquals(res.status, 200);
    assertEquals(await res.json(), { ok: true, confirmed: false });
    assertEquals(seen.mails, [], "no confirmation for a marked subscription");
    assertEquals(seen.recorded, ["evt_checkout_1"]);
  }
  {
    // A's own checkout: the kept one's confirmation goes as today, after the guard cancels B.
    const a = stripeSub("sub_A", T - 100);
    const b = stripeSub("sub_B", T - 50);
    const stripe = new FakeStripe(a, b);
    const { deps, seen } = loggedDeps(stripe);
    const { res } = await run(checkoutEvent({ subscription: "sub_A" }), deps);
    assertEquals(await res.json(), { ok: true, confirmed: true });
    assertEquals(seen.mails.map((m) => m.subject), ["Your Knowlu subscription has started"]);
    assertEquals(stripe.subs.get("sub_B").status, "canceled");
  }
  for (const outcome of OUTCOMES) {
    // The reminder: a fresh read carrying the mark is recorded and answered 200, with nothing sent.
    const marked = { ...trialEvent().data.object, metadata: { account_id: "acc-1", [MARK_KEY]: outcome } };
    const { deps, seen } = trialDeps({ fetchSubscription: readAs(marked) });
    const res = await handle(await signed(trialEvent()), deps);
    assertEquals(res.status, 200, outcome);
    assert("ignored" in await res.json(), outcome);
    assertEquals(seen.mails, [], `${outcome}: no reminder for a marked subscription`);
    assertEquals(seen.recorded, ["evt_trial_1"], outcome);
  }
  {
    // Unmarked, the same read is reminded, as today.
    const { deps, seen } = trialDeps({ fetchSubscription: readAs(trialEvent().data.object) });
    await handle(await signed(trialEvent()), deps);
    assertEquals(seen.mails.length, 1);
  }
});

Deno.test("a_duplicate_cancelled_by_a_concurrent_run_gets_no_confirmation", async () => {
  // Review M1: run Y, on B's checkout, reads B unmarked and live; run X, on another delivery, then
  // refunds, marks and cancels B, before Y lists. Y's whole list no longer shows B live, so Y reads B
  // again before any send: the mark (or an ended status) means no confirmation.
  const setUp = (afterX: (stripe: FakeStripe) => void = () => {}) => {
    const a = stripeSub("sub_A", T - 100);
    const b = stripeSub("sub_B", T - 50);
    const stripe = new FakeStripe(a, b).paid("sub_B", "in_B", "pi_B", 1299);
    const list = stripe.listSubscriptions.bind(stripe);
    stripe.listSubscriptions = (customerId: string) => {
      // X's run, between Y's read of B and Y's list.
      stripe.payments.get("pi_B")!.refunded = 1299;
      const s = stripe.subs.get("sub_B");
      s.metadata = { ...s.metadata, [MARK_KEY]: "refunded" };
      s.status = "canceled";
      afterX(stripe);
      return list(customerId);
    };
    return stripe;
  };
  {
    const stripe = setUp();
    const { deps, seen, row } = loggedDeps(stripe);
    const { res, logged } = await run(checkoutEvent({ subscription: "sub_B" }), deps);
    assertEquals(res.status, 200);
    assertEquals(await res.json(), { ok: true, confirmed: false });
    assertEquals(seen.mails, [], "no confirmation for the duplicate another run cancelled");
    assertEquals(seen.recorded, ["evt_checkout_1"]);
    assertEquals(stripe.log.filter((l) => l === "fetch sub_B").length, 2, `B is read again: ${stripe.log}`);
    assert(!stripe.log.some((l) => /^(refund|mark|cancel) /.test(l)), "this run moves no money");
    assertEquals(row.sub, "sub_A", "the row follows the kept one (G7 f)");
    assertEquals(logged, []);
  }
  {
    // A transient failure of that read answers 502 before any send, and nothing is recorded.
    const stripe = setUp((s) => s.fail("fetch sub_B", new SubscriptionReadError(503)));
    const { deps, seen } = loggedDeps(stripe);
    const { res, logged } = await run(checkoutEvent({ subscription: "sub_B" }), deps);
    assertEquals(res.status, 502);
    assert(!stripe.log.includes("send"), stripe.log.join(", "));
    assertEquals(seen.recorded, []);
    assertEquals(logged, ["stripe-webhook: checkout.session.completed: the guard could not re-read (503)"]);
  }
  {
    // A definite refusal of that read (a 4xx but a 429) is one line, and the confirmation goes: nothing
    // shows B is a duplicate, and a 502 would only be refused again on every redelivery.
    const stripe = setUp((s) => s.fail("fetch sub_B", new SubscriptionReadError(403)));
    const { deps, seen } = loggedDeps(stripe);
    const { res, logged } = await run(checkoutEvent({ subscription: "sub_B" }), deps);
    assertEquals(res.status, 200);
    assertEquals(await res.json(), { ok: true, confirmed: true });
    assertEquals(seen.mails.length, 1);
    assertEquals(seen.recorded, ["evt_checkout_1"]);
    assertEquals(logged, ["stripe-webhook: checkout.session.completed: the guard could not re-read (403)"]);
  }
  {
    // Not a race: the list lags and leaves B out while B still reads live and unmarked. B's own
    // confirmation still goes (the known limit of review M9, kept).
    const a = stripeSub("sub_A", T - 100);
    const b = stripeSub("sub_B", T - 50);
    const stripe = new FakeStripe(a, b);
    stripe.listAs = { object: "list", has_more: false, data: [a] };
    const { deps, seen } = loggedDeps(stripe);
    const { res } = await run(checkoutEvent({ subscription: "sub_B" }), deps);
    assertEquals(await res.json(), { ok: true, confirmed: true });
    assertEquals(seen.mails.length, 1);
  }
});

Deno.test("a_duplicate_marked_by_a_concurrent_run_gets_no_confirmation", async () => {
  // Review R2 item 2: run X has refunded and marked B but not yet cancelled it when run Y, on B's
  // checkout, lists. Y's list shows B live and marked; Y's guard stops on a definite refusal of A's
  // re-read, before it settles B. A marked one does not count as live, so Y reads B again before any
  // send, and the mark means no confirmation (X's cancel sends the duplicate notice).
  const a = stripeSub("sub_A", T - 100);
  const b = stripeSub("sub_B", T - 50);
  const stripe = new FakeStripe(a, b).paid("sub_B", "in_B", "pi_B", 1299);
  const list = stripe.listSubscriptions.bind(stripe);
  stripe.listSubscriptions = (customerId: string) => {
    // X's run, between Y's read of B and Y's list: refunded and marked, the cancel still to come.
    stripe.payments.get("pi_B")!.refunded = 1299;
    const s = stripe.subs.get("sub_B");
    s.metadata = { ...s.metadata, [MARK_KEY]: "refunded" };
    stripe.fail("fetch sub_A", new SubscriptionReadError(403));
    return list(customerId);
  };
  const { deps, seen } = loggedDeps(stripe);
  const { res, logged } = await run(checkoutEvent({ subscription: "sub_B" }), deps);
  assertEquals(res.status, 200);
  assertEquals(await res.json(), { ok: true, confirmed: false });
  assertEquals(seen.mails, [], "no confirmation for the duplicate another run marked");
  assertEquals(seen.recorded, ["evt_checkout_1"]);
  assertEquals(stripe.log.filter((l) => l === "fetch sub_B").length, 2, `B is read again: ${stripe.log}`);
  assert(!stripe.log.some((l) => /^(refund|mark|cancel) /.test(l)), "this run moves no money");
  assertEquals(stripe.subs.get("sub_B").status, "active", "the cancel is X's, still to come");
  assertEquals(logged, [LEFT_LINE("Stripe refused a read, 403")]);
  assertCleanLines(logged);
});

Deno.test("a_duplicate_the_list_showed_marked_gets_no_confirmation_when_its_re_read_is_refused", async () => {
  // Review N1: as R2 item 2, and B's own re-read is refused as well. The whole list has already shown B
  // carrying the mark, so the mark it showed decides: no confirmation (G8).
  const a = stripeSub("sub_A", T - 100);
  const b = stripeSub("sub_B", T - 50);
  const stripe = new FakeStripe(a, b).paid("sub_B", "in_B", "pi_B", 1299);
  const list = stripe.listSubscriptions.bind(stripe);
  stripe.listSubscriptions = (customerId: string) => {
    // X's run, between Y's read of B and Y's list: refunded and marked, the cancel still to come.
    stripe.payments.get("pi_B")!.refunded = 1299;
    const s = stripe.subs.get("sub_B");
    s.metadata = { ...s.metadata, [MARK_KEY]: "refunded" };
    stripe.fail("fetch sub_A", new SubscriptionReadError(403));
    stripe.fail("fetch sub_B", new SubscriptionReadError(403));
    return list(customerId);
  };
  const { deps, seen } = loggedDeps(stripe);
  const { res, logged } = await run(checkoutEvent({ subscription: "sub_B" }), deps);
  assertEquals(res.status, 200);
  assertEquals(await res.json(), { ok: true, confirmed: false });
  assertEquals(seen.mails, [], "no confirmation for a duplicate the list showed marked");
  assertEquals(seen.recorded, ["evt_checkout_1"]);
  assert(!stripe.log.some((l) => /^(refund|mark|cancel) /.test(l)), "this run moves no money");
  assertEquals(logged, [
    LEFT_LINE("Stripe refused a read, 403"),
    "stripe-webhook: checkout.session.completed: the guard could not re-read (403)",
  ]);
  assertCleanLines(logged);
});

Deno.test("the_notice_is_sent_once_on_the_marked_cancel", async () => {
  const a = stripeSub("sub_A", T - 100);
  const b = markedSub("sub_B", T - 50, "nothing_charged");
  const event = aboutSub("deleted", b, T + 20, "evt_guard_d");
  {
    // A failed send: 502 and nothing recorded; Stripe redelivers and the notice goes once.
    const stripe = new FakeStripe(a, b);
    const recorded = new Set<string>();
    let refuse = true;
    const { deps, seen } = loggedDeps(stripe, ROW_ON_A(), {
      seenEvent: (id) => Promise.resolve(recorded.has(id)),
      recordEvent: (id) => (recorded.add(id), seen.recorded.push(id), Promise.resolve()),
      sendEmail: (m) =>
        refuse
          ? Promise.reject(new Error("mail to a@example.invalid refused by the relay"))
          : (seen.mails.push(m), Promise.resolve()),
    });
    const first = await run(event, deps);
    assertEquals(first.res.status, 502);
    assertEquals(stripe.log, ["list", "send"], "the guard's list, then the send");
    assertEquals(seen.recorded, [], "nothing recorded, so Stripe redelivers");
    assertEquals(seen.mails, []);
    assertEquals(first.logged, ["stripe-webhook: acc-1: the duplicate notice could not be sent"]);
    assertCleanLines(first.logged);

    refuse = false;
    const second = await run(event, deps);
    assertEquals(second.res.status, 200);
    assertEquals(await second.res.json(), { ok: true });
    assertEquals(stripe.log.slice(2), ["list", "send", "record"], "the list, the notice, the record");
    assertEquals(seen.mails.length, 1, "sent once");
    assertEquals(seen.mails[0].to, "a@example.invalid", "to the account's own address");
    assertEquals(seen.mails[0].subject, NOTICE_SUBJECT);
    assertEquals(seen.recorded, ["evt_guard_d"]);
    assertEquals(seen.written, [], "a marked event writes no row");

    const third = await run(event, deps);
    assertEquals(await third.res.json(), { duplicate: "evt_guard_d" });
    assertEquals(seen.mails.length, 1, "and never again");
  }
  {
    // A failed record after a send: one line, the account id only, and 200, or Stripe mails twice.
    const stripe = new FakeStripe(a, b);
    const { deps, seen } = guardDeps(stripe, ROW_ON_A(), {
      recordEvent: () => Promise.reject(new Error("database down for a@example.invalid")),
    });
    const { res, logged } = await run(event, deps);
    assertEquals(res.status, 200);
    assertEquals(seen.mails.length, 1);
    assertEquals(logged, ["stripe-webhook: acc-1: the duplicate notice was sent but not recorded"]);
    assertCleanLines(logged);
  }
  {
    // It does not wait behind the stale check.
    const stripe = new FakeStripe(a, b);
    const { deps, seen } = guardDeps(stripe, { sub: "sub_A", status: "active", at: at(T + 100) });
    const { res } = await run(event, deps);
    assertEquals(await res.json(), { stale: "evt_guard_d" });
    assertEquals(seen.mails.map((m) => m.subject), [NOTICE_SUBJECT]);
  }
  {
    // No address on the account: nothing sent, recorded, 200.
    const stripe = new FakeStripe(a, b);
    const { deps, seen } = guardDeps(stripe, ROW_ON_A(), { accountEmail: () => Promise.resolve(null) });
    const { res } = await run(event, deps);
    assertEquals(res.status, 200);
    assertEquals(seen.mails, []);
    assertEquals(seen.recorded, ["evt_guard_d"]);
  }
  {
    // An unmarked cancel sends nothing, and a deleted account's event is ignored before any of it.
    const unmarked = stripeSub("sub_B", T - 50, { status: "canceled" });
    const stripe = new FakeStripe(a, unmarked);
    const { deps, seen } = guardDeps(stripe, ROW_ON_A());
    await run(aboutSub("deleted", unmarked, T + 20, "evt_guard_d"), deps);
    assertEquals(seen.mails, [], "no notice without the mark");
    const gone = guardDeps(new FakeStripe(a, b), ROW_ON_A(), { accountExists: () => Promise.resolve(false) });
    const { res } = await run(event, gone.deps);
    assertEquals(await res.json(), { ignored: "no such account" });
    assertEquals(gone.seen.mails, []);
  }
});

Deno.test("the_notice_texts_whole", async () => {
  // Invented tax and money-back words: the notice takes the catalog's tax words, never its money-back.
  const levy = catalogOf({
    ...TABLE,
    words: { tax: "and an invented levy", moneyBack: "An invented promise about yearly refunds" },
  });
  const kept = stripeSub("sub_A", T - 100);
  const keptLine = "Kept: Knowlu, Every 4 weeks, $12.99 every 4 weeks, and an invented levy.";
  const yearly = "Cancelled: Knowlu, Yearly, $84.37 once a year, and an invented levy.";
  const fourWeekly = "Cancelled: Knowlu, Every 4 weeks, $12.99 every 4 weeks, and an invented levy.";
  const whole = (lines: string[]) =>
    [NOTICE_OPENING, "", ...lines, "", NOTICE_REPLY, "", ...CANCEL_LINES].join("\n");
  const cases: [string, Json, Json | null, string[]][] = [];
  for (const outcome of OUTCOMES) {
    for (const withKept of [true, false]) {
      const head = withKept ? [keptLine] : [];
      const mistake = outcome === "refunded" ? [OUR_MISTAKE] : [];
      cases.push([
        `yearly, ${outcome}, kept line ${withKept}`,
        markedSub("sub_B", T - 50, outcome, YEARLY_ITEMS),
        withKept ? kept : null,
        [...head, yearly, MONEY_LINES[outcome], ...mistake],
      ]);
      cases.push([
        `4-week, ${outcome}, kept line ${withKept}`,
        markedSub("sub_B", T - 50, outcome),
        withKept ? kept : null,
        [...head, fourWeekly, MONEY_LINES[outcome]],
      ]);
    }
  }
  for (const [name, cancelled, k, lines] of cases) {
    const mail = duplicateNotice(cancelled, k, levy, "a@example.invalid");
    assertEquals(mail, { to: "a@example.invalid", subject: NOTICE_SUBJECT, text: whole(lines) }, name);
    assert(!mail.text.includes(WORDS.tax), `${name}: not the real tax words`);
    assert(!mail.text.includes("An invented promise"), `${name}: never the money-back words`);
  }
  // A mark of a value the guard never writes: no money line is guessed.
  assertEquals(
    duplicateNotice(markedSub("sub_B", T - 50, "something_else"), kept, levy, "a@example.invalid").text,
    whole([keptLine, fourWeekly]),
  );

  // Through the webhook: the Kept line is the kept one in the guard's list, only while it is live there.
  const lists: [string, (s: FakeStripe) => void, boolean][] = [
    ["a whole list", () => {}, true],
    [
      "a list that still shows the duplicate",
      (s) => (s.listAs = {
        object: "list",
        has_more: false,
        data: [kept, { ...markedSub("sub_B", T - 50, "refunded", YEARLY_ITEMS), status: "active" }],
      }),
      true,
    ],
    ["a refused list", (s) => s.fail("list", new GuardStripeError(403, null)), false],
    ["a list that is not whole", (s) => (s.listAs = { object: "list", has_more: true, data: [] }), false],
    [
      "the kept one ended in the list",
      (s) => (s.listAs = { object: "list", has_more: false, data: [{ ...kept, status: "canceled" }] }),
      false,
    ],
  ];
  for (const [name, setUp, withKept] of lists) {
    const b = markedSub("sub_B", T - 50, "refunded", YEARLY_ITEMS);
    const stripe = new FakeStripe(kept, b);
    setUp(stripe);
    const { deps, seen } = guardDeps(stripe, ROW_ON_A(), { catalog: levy });
    const { res } = await run(aboutSub("deleted", b, T + 20, "evt_guard_d"), deps);
    assertEquals(res.status, 200, name);
    assertEquals(seen.mails.length, 1, name);
    assertEquals(
      seen.mails[0].text,
      whole([...(withKept ? [keptLine] : []), yearly, MONEY_LINES.refunded, OUR_MISTAKE]),
      name,
    );
  }
});

Deno.test("the_cancel_lines_are_one_constant_for_the_confirmation_and_the_notice", async () => {
  const text = await Deno.readTextFile(new URL("./handler.ts", import.meta.url));
  assertEquals(
    text.split(CANCEL_LINES[0]).length - 1,
    1,
    "the pair's first line is written once in handler.ts",
  );
  // The second line is also the reminder's own pair's, which stays as it is: twice, never more.
  assertEquals(text.split(CANCEL_LINES[1]).length - 1, 2, "the constant's and the reminder's");
  const pair = `\n\n${CANCEL_LINES.join("\n")}`;
  const catalog = catalogOf();
  assert(subscribeConfirmation(confirmSub(), catalog, "a@example.invalid").text.endsWith(pair));
  for (const outcome of OUTCOMES) {
    const notice = duplicateNotice(
      markedSub("sub_B", T - 50, outcome),
      stripeSub("sub_A", T - 100),
      catalog,
      "a",
    );
    assert(notice.text.endsWith(pair), notice.text);
  }
  const reminder = trialReminder(trialEvent().data.object, catalog, "a@example.invalid").text;
  assert(!reminder.includes(CANCEL_LINES[0]), "the reminder keeps its own lines");
});

Deno.test("the_notice_holds_no_id", async () => {
  for (const outcome of OUTCOMES) {
    for (const items of [{}, YEARLY_ITEMS]) {
      const b = markedSub("sub_B", T - 50, outcome, { discounts: ["di_test_1"], ...items });
      const stripe = new FakeStripe(stripeSub("sub_A", T - 100), b).paid("sub_B", "in_B", "pi_B", 1299);
      const { deps, seen } = guardDeps(stripe, ROW_ON_A());
      await run(aboutSub("deleted", b, T + 20, "evt_guard_d"), deps);
      assertEquals(seen.mails.length, 1, outcome);
      const all = `${seen.mails[0].subject}\n${seen.mails[0].text}`;
      const nevers = ["sub_", "cus_", "pi_", "in_", "price_", "di_", "evt_", "acc-1", "http", "@", "onthly"];
      for (const never of [...nevers, MARK_KEY, "nothing_charged"]) {
        assert(!all.includes(never), `${outcome}: never "${never}": ${all}`);
      }
    }
  }
});
