import { assert, assertEquals } from "@std/assert";
import {
  formEncode,
  hmacHex,
  parseStripeSignature,
  STRIPE_API_VERSION,
  stripeGetFrom,
  stripePostFrom,
  verifyStripeSignature,
} from "./stripe.ts";

Deno.test("formEncode drops nullish values and escapes the bracket keys Stripe uses", () => {
  assertEquals(
    formEncode({
      "line_items[0][price]": "price_1",
      "line_items[0][quantity]": 1,
      mode: "subscription",
      nope: undefined,
      alsono: null,
    }),
    "line_items%5B0%5D%5Bprice%5D=price_1&line_items%5B0%5D%5Bquantity%5D=1&mode=subscription",
  );
  assertEquals(formEncode({ "automatic_tax[enabled]": true }), "automatic_tax%5Benabled%5D=true");
});

Deno.test("parseStripeSignature reads the timestamp and every v1 signature", () => {
  assertEquals(parseStripeSignature("t=1700000000,v1=aaa,v1=bbb,v0=zzz"), {
    t: 1700000000,
    v1: ["aaa", "bbb"],
  });
  assertEquals(parseStripeSignature("v1=aaa"), null);
  assertEquals(parseStripeSignature("t=notanumber,v1=aaa"), null);
  assertEquals(parseStripeSignature(""), null);
});

Deno.test("a signature Stripe would have made verifies, and one byte off does not", async () => {
  // The secret here is a literal invented for this test and is not a credential of any account.
  const secret = "whsec_test_only_not_a_real_key";
  const payload = '{"id":"evt_1","type":"customer.subscription.updated"}';
  const t = 1_700_000_000;
  const sig = await hmacHex(secret, `${t}.${payload}`);
  assert(await verifyStripeSignature(payload, `t=${t},v1=${sig}`, secret, t + 10));
  assert(!await verifyStripeSignature(payload + " ", `t=${t},v1=${sig}`, secret, t + 10), "payload changed");
  assert(
    !await verifyStripeSignature(payload, `t=${t},v1=${sig.slice(0, -1)}0`, secret, t + 10),
    "signature changed",
  );
  assert(!await verifyStripeSignature(payload, `t=${t},v1=${sig}`, secret, t + 400), "outside the tolerance");
  assert(!await verifyStripeSignature(payload, `t=${t},v1=${sig}`, "another_secret", t + 10), "wrong secret");
});

Deno.test("every Stripe call carries the API version this code parses", async () => {
  // P2 sets the WEBHOOK ENDPOINT's version, which governs the event payloads Stripe pushes. This is
  // the other half: the calls we make ourselves. The GET matters most — its body is what
  // `entitlementFromSubscription` reads, and unversioned it comes back under the account's own
  // default, where `current_period_end` is on neither shape the handler looks at.
  const seen: Array<[string, Headers]> = [];
  const fake: typeof fetch = (input, init) => {
    seen.push([String(input), new Headers(init?.headers)]);
    return Promise.resolve(
      new Response(JSON.stringify({ id: "sub_1" }), {
        status: 200,
        headers: { "content-type": "application/json" },
      }),
    );
  };
  // Not a credential of any account: `sk_test_` plus words, never sent anywhere by this test.
  const key = "sk_test_not_a_real_key";
  await stripePostFrom(key, fake)("/v1/customers", { email: "a@example.invalid" });
  await stripeGetFrom(key, fake)("/v1/subscriptions/sub_1");
  assertEquals(seen.length, 2);
  for (const [url, headers] of seen) {
    assertEquals(headers.get("stripe-version"), STRIPE_API_VERSION, url);
  }
  assertEquals(seen[1][0], "https://api.stripe.com/v1/subscriptions/sub_1");
});

// v0.4.2, finding 9 of the S1 report: a refused POST is logged as T1d logs one (the operation's fixed
// name, the status, Stripe's error code and type), never with the path, an id, an email or the key.

const INVENTED_SUB = "sub_1InventedForTests";
const INVENTED_CUS = "cus_1InventedForTests";
const INVENTED_SESSION = "cs_test_1InventedForTests";
const INVENTED_EMAIL = "someone@example.invalid";
const NOT_A_KEY = "sk_test_not_a_real_key";

/** Every `console` line written while `run` runs; the console is restored afterwards. */
async function captureLogs(run: () => Promise<unknown>): Promise<string[]> {
  const lines: string[] = [];
  const saved = { log: console.log, warn: console.warn, error: console.error, info: console.info };
  const keep = (...a: unknown[]) => void lines.push(a.map(String).join(" "));
  console.log =
    console.warn =
    console.error =
    console.info =
      keep;
  try {
    await run();
  } finally {
    Object.assign(console, saved);
  }
  return lines;
}

/** A fake `fetch` that refuses every call with `status` and `body` (a string is sent raw). */
function refusing(status: number, body: unknown): typeof fetch {
  return () =>
    Promise.resolve(
      new Response(typeof body === "string" ? body : JSON.stringify(body), {
        status,
        headers: { "content-type": "application/json" },
      }),
    );
}

/** Stripe's shape of a refusal whose message and param echo ids and an email, as Stripe's can. */
const REFUSAL = {
  error: {
    code: "resource_missing",
    type: "invalid_request_error",
    param: "customer",
    message: `No such customer: '${INVENTED_CUS}' (${INVENTED_EMAIL}) on ${INVENTED_SUB}`,
    request_log_url: `https://dashboard.stripe.com/test/logs/req_1Invented?t=1`,
  },
};

/** POSTs `path` over a refusing fetch, expects the unchanged 502, and returns the log lines. */
async function refusedPost(path: string, status: number, body: unknown): Promise<string[]> {
  let thrown: unknown = null;
  const lines = await captureLogs(async () => {
    try {
      await stripePostFrom(NOT_A_KEY, refusing(status, body))(path, { email: INVENTED_EMAIL });
    } catch (e) {
      thrown = e;
    }
  });
  assert(thrown instanceof Response, `${path}: expected a thrown Response, got ${String(thrown)}`);
  assertEquals(thrown.status, 502, path);
  assertEquals(await thrown.json(), { error: "the payment provider refused the request" }, path);
  return lines;
}

function assertNoIdentifiers(lines: string[], label: string) {
  for (const line of lines) {
    for (const bad of [INVENTED_SUB, INVENTED_CUS, INVENTED_SESSION, INVENTED_EMAIL, NOT_A_KEY]) {
      assert(!line.includes(bad), `${label}: a log line carries ${bad}: ${line}`);
    }
    assert(!line.includes("/v1/"), `${label}: a log line carries the request path: ${line}`);
    assert(!line.includes("req_"), `${label}: a log line carries Stripe's request id: ${line}`);
    assert(!line.includes("@"), `${label}: a log line carries an address: ${line}`);
  }
}

Deno.test("a refused POST is logged by the operation's fixed name, the status, and Stripe's code and type", async () => {
  const cases: Array<[string, string]> = [
    [`/v1/subscriptions/${INVENTED_SUB}`, "a subscription update"],
    [`/v1/checkout/sessions/${INVENTED_SESSION}/expire`, "a checkout session expire"],
    ["/v1/customers", "the customer create"],
    ["/v1/checkout/sessions", "the checkout session create"],
    ["/v1/billing_portal/sessions", "the portal session create"],
    // A path this code has no name for yet is still logged without it.
    [`/v1/invoices/in_1InventedForTests/pay?customer=${INVENTED_CUS}`, "a Stripe write"],
  ];
  for (const [path, name] of cases) {
    const lines = await refusedPost(path, 400, REFUSAL);
    assertEquals(
      lines,
      [`stripe: ${name} answered 400 (code resource_missing, type invalid_request_error)`],
      path,
    );
    assertNoIdentifiers(lines, path);
  }
});

Deno.test("a refused POST logs a code or type that is not a plain word as '?', and a missing one as none", async () => {
  const cases: Array<[string, unknown, string]> = [
    ["no error object", { message: `about ${INVENTED_SUB}` }, "(code none, type none)"],
    ["a JSON null body", null, "(code none, type none)"],
    ["a JSON array body", [INVENTED_SUB], "(code none, type none)"],
    [
      "a type with no code",
      { error: { type: "api_error", message: INVENTED_EMAIL } },
      "(code none, type api_error)",
    ],
    [
      "a code and type that carry an id and an address",
      { error: { code: `${INVENTED_CUS} ${INVENTED_EMAIL}`, type: `bad ${INVENTED_SUB}` } },
      "(code ?, type ?)",
    ],
    [
      "a code shaped like an id",
      { error: { code: INVENTED_SUB, type: "card_error" } },
      "(code ?, type card_error)",
    ],
    [
      "a code that is not a string",
      { error: { code: 42, type: { nested: INVENTED_SUB } } },
      "(code ?, type ?)",
    ],
    [
      "an over-long code",
      { error: { code: "a".repeat(65), type: "card_error" } },
      "(code ?, type card_error)",
    ],
  ];
  for (const [label, body, tail] of cases) {
    const lines = await refusedPost(`/v1/subscriptions/${INVENTED_SUB}`, 402, body);
    assertEquals(lines, [`stripe: a subscription update answered 402 ${tail}`], label);
    assertNoIdentifiers(lines, label);
  }
});

Deno.test("an accepted POST logs nothing and answers Stripe's body as before", async () => {
  let body: Record<string, unknown> | null = null;
  const lines = await captureLogs(async () => {
    body = await stripePostFrom(
      NOT_A_KEY,
      () => Promise.resolve(new Response(JSON.stringify({ id: INVENTED_SUB }), { status: 200 })),
    )(
      `/v1/subscriptions/${INVENTED_SUB}`,
      {},
    );
  });
  assertEquals(body, { id: INVENTED_SUB });
  assertEquals(lines, []);
});
