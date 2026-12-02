import { assert, assertEquals, assertRejects } from "@std/assert";
import { STRIPE_API_VERSION } from "../_shared/stripe.ts";
import { GuardStripeError, guardStripeFrom } from "./guard_stripe.ts";

const KEY = "test-only-not-a-key";

/** One request as the fake `fetch` saw it. No socket is opened. */
interface Asked {
  url: string;
  method: string;
  headers: Headers;
  body: string | null;
}

function fakeFetch(answer: () => Response | Promise<Response>) {
  const asked: Asked[] = [];
  const impl: typeof fetch = (input, init) => {
    asked.push({
      url: String(input),
      method: init?.method ?? "GET",
      headers: new Headers(init?.headers),
      body: init?.body == null ? null : String(init.body),
    });
    return Promise.resolve(answer());
  };
  return { impl, asked };
}

const json = (status: number, body: unknown) =>
  new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });

/** Captures `console.error` and `console.log` for `body`, and gives the lines back. */
async function logsOf(body: () => Promise<void>): Promise<string[]> {
  const logged: string[] = [];
  const error = console.error;
  const log = console.log;
  console.error = (...a: unknown[]) => void logged.push(a.map(String).join(" "));
  console.log = (...a: unknown[]) => void logged.push(a.map(String).join(" "));
  try {
    await body();
  } finally {
    console.error = error;
    console.log = log;
  }
  return logged;
}

type Call = (g: ReturnType<typeof guardStripeFrom>) => Promise<unknown>;

/** Every call the guard makes, with well-shaped invented ids. */
const CALLS: [string, Call][] = [
  ["list", (g) => g.listSubscriptions("cus_A1")],
  ["invoices", (g) => g.paidInvoices("sub_A1")],
  ["invoice payments", (g) => g.invoicePayments("in_A1")],
  ["payment", (g) => g.readPayment("pi_A1")],
  ["refund", (g) => g.refund("pi_A1", 1299, "knowlu_duplicate_pi_A1_1299")],
  ["mark", (g) => g.mark("sub_A1", "refunded")],
  ["cancel", (g) => g.cancel("sub_A1")],
];

Deno.test("each_call_has_its_path_and_method_and_the_cancel_is_a_delete", async () => {
  const { impl, asked } = fakeFetch(() => json(200, { object: "list", data: [], has_more: false }));
  const g = guardStripeFrom(KEY, impl);
  for (const [, call] of CALLS) await call(g);
  const seen = asked.map((a) => [a.method, a.url, a.body]);
  assertEquals(seen, [
    ["GET", "https://api.stripe.com/v1/subscriptions?customer=cus_A1&limit=100", null],
    ["GET", "https://api.stripe.com/v1/invoices?subscription=sub_A1&status=paid&limit=100", null],
    ["GET", "https://api.stripe.com/v1/invoice_payments?invoice=in_A1&limit=100", null],
    ["GET", "https://api.stripe.com/v1/payment_intents/pi_A1?expand%5B%5D=latest_charge", null],
    ["POST", "https://api.stripe.com/v1/refunds", "payment_intent=pi_A1&amount=1299"],
    ["POST", "https://api.stripe.com/v1/subscriptions/sub_A1", "metadata%5Bknowlu_duplicate%5D=refunded"],
    ["DELETE", "https://api.stripe.com/v1/subscriptions/sub_A1?invoice_now=false&prorate=false", null],
  ]);
  for (const a of asked.filter((a) => a.method === "POST")) {
    assertEquals(a.headers.get("content-type"), "application/x-www-form-urlencoded", a.url);
  }
});

Deno.test("every_call_sends_the_pinned_version_and_the_key", async () => {
  const { impl, asked } = fakeFetch(() => json(200, {}));
  const g = guardStripeFrom(KEY, impl);
  for (const [, call] of CALLS) await call(g);
  assertEquals(asked.length, CALLS.length);
  for (const a of asked) {
    assertEquals(a.headers.get("stripe-version"), STRIPE_API_VERSION, a.url);
    assertEquals(a.headers.get("authorization"), `Bearer ${KEY}`, a.url);
  }
});

Deno.test("the_idempotency_key_goes_on_the_refund_only", async () => {
  const { impl, asked } = fakeFetch(() => json(200, {}));
  const g = guardStripeFrom(KEY, impl);
  for (const [, call] of CALLS) await call(g);
  for (const a of asked) {
    const want = a.url.endsWith("/v1/refunds") ? "knowlu_duplicate_pi_A1_1299" : null;
    assertEquals(a.headers.get("idempotency-key"), want, `${a.method} ${a.url}`);
  }
});

Deno.test("a_read_gives_the_body_on_a_2xx_and_null_when_it_is_not_json", async () => {
  const body = { object: "list", data: [{ id: "sub_A1" }], has_more: false };
  assertEquals(
    await guardStripeFrom(KEY, fakeFetch(() => json(200, body)).impl).listSubscriptions("cus_A1"),
    body,
  );
  const html = () => new Response("<html>not json</html>", { status: 200 });
  const g = guardStripeFrom(KEY, fakeFetch(html).impl);
  assertEquals(await g.listSubscriptions("cus_A1"), null);
  assertEquals(await g.paidInvoices("sub_A1"), null);
  assertEquals(await g.invoicePayments("in_A1"), null);
  assertEquals(await g.readPayment("pi_A1"), null);
});

Deno.test("a_write_that_answers_2xx_resolves", async () => {
  const g = guardStripeFrom(
    KEY,
    fakeFetch(() => new Response("<html>not json</html>", { status: 200 })).impl,
  );
  assertEquals(await g.refund("pi_A1", 5, "knowlu_duplicate_pi_A1_5"), undefined);
  assertEquals(await g.mark("sub_A1", "held"), undefined);
  assertEquals(await g.cancel("sub_A1"), undefined);
});

Deno.test("a_refusal_throws_only_a_status_and_a_code_and_logs_nothing", async () => {
  for (const status of [400, 402, 403, 404, 409, 429, 500, 503]) {
    for (const [name, call] of CALLS) {
      const answer = () =>
        json(status, {
          error: {
            code: "charge_disputed",
            type: "invalid_request_error",
            message: "No such thing: 'sub_A1' for a@example.invalid at /v1/subscriptions/sub_A1",
          },
        });
      let e: GuardStripeError | null = null;
      const lines = await logsOf(async () => {
        e = await assertRejects(() => call(guardStripeFrom(KEY, fakeFetch(answer).impl)), GuardStripeError);
      });
      assertEquals(lines, [], `${name} ${status}`);
      const got = e as unknown as GuardStripeError;
      assertEquals(got.what, status, name);
      assertEquals(got.code, "charge_disputed", name);
      for (const never of ["sub_", "cus_", "pi_", "in_", "@", "/v1", "example", "No such"]) {
        assert(!got.message.includes(never), `${name}: ${got.message}`);
      }
    }
  }
});

Deno.test("a_refusal_without_stripes_json_has_no_code", async () => {
  for (
    const answer of [() => new Response("bad gateway", { status: 502 }), () => json(400, { error: "x" })]
  ) {
    const e = await assertRejects(
      () => guardStripeFrom(KEY, fakeFetch(answer).impl).cancel("sub_A1"),
      GuardStripeError,
    );
    assertEquals(e.code, null);
  }
});

Deno.test("a_code_that_is_not_lower_case_words_and_underscores_is_dropped", async () => {
  const cases: [unknown, string | null][] = [
    ["idempotency_key_in_use", "idempotency_key_in_use"],
    ["resource_missing", "resource_missing"],
    ["charge_already_refunded", "charge_already_refunded"],
    ["Resource_Missing", null],
    ["sub_A1B2", null],
    ["pi_3abc", null],
    ["a@example.invalid", null],
    ["two words", null],
    ["_leading", null],
    ["trailing_", null],
    ["a".repeat(65), null],
    [5, null],
    [null, null],
  ];
  for (const [code, want] of cases) {
    const answer = () => json(409, { error: { code } });
    const e = await assertRejects(
      () => guardStripeFrom(KEY, fakeFetch(answer).impl).refund("pi_A1", 5, "knowlu_duplicate_pi_A1_5"),
      GuardStripeError,
    );
    assertEquals(e.code, want, String(code));
  }
});

Deno.test("a_network_error_throws_network_and_names_no_url", async () => {
  for (const [name, call] of CALLS) {
    const impl: typeof fetch = () =>
      Promise.reject(
        new TypeError("error sending request for url (https://api.stripe.com/v1/subscriptions/sub_A1)"),
      );
    let e: GuardStripeError | null = null;
    const lines = await logsOf(async () => {
      e = await assertRejects(() => call(guardStripeFrom(KEY, impl)), GuardStripeError);
    });
    assertEquals(lines, [], name);
    const got = e as unknown as GuardStripeError;
    assertEquals(got.what, "network", name);
    assertEquals(got.code, null, name);
    assert(!got.message.includes("sub_") && !got.message.includes("https"), got.message);
  }
});

Deno.test("an_id_of_the_wrong_shape_of_each_kind_is_refused_before_any_request", async () => {
  const bad = [
    "",
    "sub_",
    "sub_A1/../x",
    "sub_A1?x=1",
    "sub_A_1",
    "sub_A1 ",
    "cus_A1",
    "in_A1",
    "pi_A1",
    "x",
  ];
  const kinds: [string, (g: ReturnType<typeof guardStripeFrom>, id: string) => Promise<unknown>, string][] = [
    ["customer", (g, id) => g.listSubscriptions(id), "cus_A1"],
    ["subscription (invoices)", (g, id) => g.paidInvoices(id), "sub_A1"],
    ["invoice", (g, id) => g.invoicePayments(id), "in_A1"],
    ["payment (read)", (g, id) => g.readPayment(id), "pi_A1"],
    ["payment (refund)", (g, id) => g.refund(id, 5, "knowlu_duplicate_pi_A1_5"), "pi_A1"],
    ["subscription (mark)", (g, id) => g.mark(id, "held"), "sub_A1"],
    ["subscription (cancel)", (g, id) => g.cancel(id), "sub_A1"],
  ];
  for (const [kind, call, good] of kinds) {
    // The shape the kind accepts, with its prefix swapped in, is still refused when it is another kind's.
    const tried = bad.filter((id) => id !== good).concat([good.replace(/^[a-z]+_/, "xx_")]);
    for (const id of tried) {
      const { impl, asked } = fakeFetch(() => json(200, {}));
      const e = await assertRejects(() => call(guardStripeFrom(KEY, impl), id), GuardStripeError);
      assertEquals(asked.length, 0, `${kind}: ${JSON.stringify(id)}`);
      assertEquals(e.what, "bad input", kind);
      assert(!e.message.includes(id) || id === "", e.message);
    }
  }
});

Deno.test("a_refund_of_a_bad_amount_or_key_and_a_mark_of_another_value_are_refused_before_any_request", async () => {
  const tries: Call[] = [
    (g) => g.refund("pi_A1", 0, "knowlu_duplicate_pi_A1_0"),
    (g) => g.refund("pi_A1", -5, "knowlu_duplicate_pi_A1_5"),
    (g) => g.refund("pi_A1", 1.5, "knowlu_duplicate_pi_A1_1"),
    (g) => g.refund("pi_A1", Number.NaN, "knowlu_duplicate_pi_A1_1"),
    (g) => g.refund("pi_A1", 5, ""),
    (g) => g.refund("pi_A1", 5, "key with\nnewline"),
    (g) => g.refund("pi_A1", 5, "k".repeat(256)),
    (g) => g.mark("sub_A1", "cancelled" as unknown as "held"),
  ];
  for (const call of tries) {
    const { impl, asked } = fakeFetch(() => json(200, {}));
    const e = await assertRejects(() => call(guardStripeFrom(KEY, impl)), GuardStripeError);
    assertEquals(asked.length, 0);
    assertEquals(e.what, "bad input");
  }
});

Deno.test("guard_stripe_makes_its_own_requests_and_imports_neither_shared_helper", async () => {
  const text = await Deno.readTextFile(new URL("./guard_stripe.ts", import.meta.url));
  for (const helper of ["stripePostFrom", "stripeGetFrom", "../account/"]) {
    assert(!text.includes(helper), `guard_stripe.ts names ${helper}`);
  }
  assert(/import\s*\{[^}]*STRIPE_API_VERSION[^}]*\}\s*from\s*"\.\.\/_shared\/stripe\.ts"/.test(text));
  assert(!/console\./.test(text), "guard_stripe.ts logs nothing");
});
