import { assertEquals } from "@std/assert";
import { asResponse, fail, json, methodNotAllowed, readJson, readJsonObject, subPath } from "./http.ts";

Deno.test("json() sets the status, the body and one content type", async () => {
  const r = json(200, { a: 1 });
  assertEquals(r.status, 200);
  assertEquals(r.headers.get("content-type"), "application/json; charset=utf-8");
  assertEquals(await r.json(), { a: 1 });
});

Deno.test("fail() is a body with an error key, never a bare string", async () => {
  const r = fail(402, "this account has no active subscription");
  assertEquals(r.status, 402);
  assertEquals(await r.json(), { error: "this account has no active subscription" });
});

Deno.test("methodNotAllowed() names what is allowed, in the body and in the header", async () => {
  const r = methodNotAllowed(["GET", "PUT"]);
  assertEquals(r.status, 405);
  assertEquals(r.headers.get("allow"), "GET, PUT");
  assertEquals(await r.json(), { error: "method not allowed; use GET, PUT" });
});

Deno.test("subPath() strips the /functions/v1/<name> prefix so one function can route", () => {
  assertEquals(subPath("https://x.supabase.co/functions/v1/account", "account"), "/");
  assertEquals(subPath("https://x.supabase.co/functions/v1/account/export", "account"), "/export");
  assertEquals(subPath("https://x.supabase.co/functions/v1/account/sources?a=1", "account"), "/sources");
  // A request that does not carry the prefix at all (a direct invoke in a test) still routes.
  assertEquals(subPath("http://127.0.0.1:9999/sources", "account"), "/sources");
});

Deno.test("readJson() refuses a body over the limit rather than parsing it", async () => {
  const big = new Request("http://127.0.0.1:1/", {
    method: "POST",
    body: JSON.stringify({ s: "x".repeat(50) }),
  });
  try {
    await readJson(big, 16);
    throw new Error("readJson accepted a body over the limit");
  } catch (e) {
    if (!(e instanceof Response)) throw e;
    assertEquals(e.status, 413);
  }
});

Deno.test("readJson() refuses a body that is not JSON with 400, not 500", async () => {
  const bad = new Request("http://127.0.0.1:1/", { method: "POST", body: "{oh no" });
  try {
    await readJson(bad);
    throw new Error("readJson accepted a body that is not JSON");
  } catch (e) {
    if (!(e instanceof Response)) throw e;
    assertEquals(e.status, 400);
  }
});

Deno.test("readJsonObject() refuses JSON that is not an object with 400, and passes an object through", async () => {
  const post = (body: string) => new Request("http://127.0.0.1:1/", { method: "POST", body });
  for (const body of ["null", "[]", "[{}]", '"text"', "5", "true"]) {
    try {
      await readJsonObject(post(body));
      throw new Error(`readJsonObject accepted ${body}`);
    } catch (e) {
      if (!(e instanceof Response)) throw e;
      assertEquals(e.status, 400, body);
      assertEquals(await e.json(), { error: "body must be a JSON object" }, body);
    }
  }
  // A route with a bad-request sentence of its own passes it, and that is the refusal's text.
  for (const body of ["null", "[]", "5"]) {
    try {
      await readJsonObject(post(body), undefined, "an issue report needs a sentence about what went wrong");
      throw new Error(`readJsonObject accepted ${body}`);
    } catch (e) {
      if (!(e instanceof Response)) throw e;
      assertEquals(e.status, 400, body);
      assertEquals(await e.json(), { error: "an issue report needs a sentence about what went wrong" }, body);
    }
  }
  assertEquals(await readJsonObject(post('{"a":1}')), { a: 1 });
  assertEquals(await readJsonObject(post("{}")), {});
  // `readJson`'s own refusals are unchanged: 400 for text that is not JSON, 413 over the cap.
  const refusals = [["{oh no", 1 << 20, 400], ['{"s":"xxxxxxxxxxxxxxxxxxxx"}', 16, 413]] as const;
  for (const [body, limit, status] of refusals) {
    try {
      await readJsonObject(post(body), limit);
      throw new Error(`readJsonObject accepted ${body}`);
    } catch (e) {
      if (!(e instanceof Response)) throw e;
      assertEquals(e.status, status, body);
    }
  }
});

Deno.test("asResponse() passes a thrown Response through and hides anything else", async () => {
  const thrown = fail(401, "no bearer token");
  assertEquals(asResponse(thrown), thrown);
  const hidden = asResponse(new Error("connection string: postgres://user:pw@host/db"));
  assertEquals(hidden.status, 500);
  assertEquals(await hidden.json(), { error: "internal error" });
});

Deno.test("asResponse() logs an unhandled error by its name, never its message", async () => {
  // v0.4.2, finding 9 of the S1 report: a network error's message names the URL, and a URL can
  // name a Stripe event, price or subscription id; a parse error's quotes the body it choked on.
  const logged: string[] = [];
  const original = console.error;
  console.error = (...a: unknown[]) => void logged.push(a.map(String).join(" "));
  let res: Response;
  try {
    res = asResponse(
      new TypeError(
        "error sending request for url (https://x.supabase.co/rest/v1/webhook_events?event_id=eq.evt_1Invented)",
      ),
    );
  } finally {
    console.error = original;
  }
  assertEquals(res.status, 500);
  assertEquals(await res.json(), { error: "internal error" });
  assertEquals(logged, ["unhandled: TypeError"]);
  for (const l of logged) assertEquals(l.includes("evt_") || l.includes("://"), false, l);
});
