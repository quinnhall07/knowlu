import { assert, assertEquals } from "@std/assert";
import { requireUser } from "./auth.ts";
import { AUTH_UNAVAILABLE, authGetUser, Rest, restSelectAll } from "./db.ts";

/** `config.toml` sets `max_rows = 1000`: PostgREST silently caps any single `select` there, so the
 * one paging helper in this codebase is the one place that matters. */
Deno.test("restSelectAll pages past PostgREST's row cap until a short page ends it", async () => {
  const requests: { url: string; offset: string | null }[] = [];
  const pageSizes = [1000, 1000, 3];
  let call = 0;

  const rest: Rest = {
    url: "https://example.invalid",
    serviceKey: "test-service-key",
    fetch: (input: string | URL | Request) => {
      const url = new URL(String(input));
      requests.push({ url: url.pathname, offset: url.searchParams.get("offset") });
      const n = pageSizes[call];
      call++;
      const rows = Array.from({ length: n }, (_, i) => ({ id: `row-${requests.length}-${i}` }));
      return Promise.resolve(new Response(JSON.stringify(rows), { status: 200 }));
    },
  };

  const rows = await restSelectAll<{ id: string }>(rest, "billing_subscribers", "select=*&order=account_id");

  assertEquals(requests.map((r) => r.offset), ["0", "1000", "2000"]);
  assertEquals(rows.length, 2003);
});

Deno.test("a single short page makes exactly one request", async () => {
  const offsets: (string | null)[] = [];
  const rest: Rest = {
    url: "https://example.invalid",
    serviceKey: "test-service-key",
    fetch: (input: string | URL | Request) => {
      const url = new URL(String(input));
      offsets.push(url.searchParams.get("offset"));
      return Promise.resolve(new Response(JSON.stringify([{ id: "only" }]), { status: 200 }));
    },
  };

  const rows = await restSelectAll<{ id: string }>(rest, "billing_subscribers", "select=*&order=account_id");

  assertEquals(offsets, ["0"]);
  assertEquals(rows, [{ id: "only" }]);
});

// ---- H-11: `authGetUser` tells "this token is not valid" from "the auth service could not say" ----
//
// GoTrue's `GET /auth/v1/user` answers 401 for a missing or unusable bearer and 403 (`bad_jwt`,
// `user_not_found`, `session_not_found`) for a token that does not verify, has expired, or names a
// user or session that no longer exists. Those two, and only those, are "signed out". A 5xx, a 429,
// a network error, a timeout or a 2xx with no user in it is the service failing, and the function
// answers 503 so the desktop keeps its session and its cached entitlement.

const TOKEN = "header.payload.signature-under-test";

/** A `Rest` whose one reply is `reply`; records what was asked. */
function authRest(reply: () => Promise<Response>, seen: { url?: string; auth?: string } = {}): Rest {
  return {
    url: "https://example.invalid",
    serviceKey: "test-service-key",
    fetch: (input: string | URL | Request, init?: RequestInit) => {
      seen.url = String(input);
      seen.auth = new Headers(init?.headers).get("authorization") ?? undefined;
      return reply();
    },
  };
}

/** Runs `f` with `console.error` captured; hands back what was logged. */
async function capturingLogs(f: () => Promise<void>): Promise<string[]> {
  const logged: string[] = [];
  const original = console.error;
  console.error = (...a: unknown[]) => void logged.push(a.map(String).join(" "));
  try {
    await f();
  } finally {
    console.error = original;
  }
  return logged;
}

/** `authGetUser` must throw a 503 `Response` with the plain body, carrying nothing from upstream. */
async function assertUnavailable(rest: Rest, timeoutMs?: number): Promise<string[]> {
  return await capturingLogs(async () => {
    try {
      await authGetUser(rest, TOKEN, timeoutMs);
      throw new Error("authGetUser answered where it should have thrown a 503");
    } catch (e) {
      if (!(e instanceof Response)) throw e;
      assertEquals(e.status, 503);
      assertEquals(await e.json(), { error: AUTH_UNAVAILABLE });
    }
  });
}

Deno.test("authGetUser asks /auth/v1/user with the caller's token and hands back the user", async () => {
  const seen: { url?: string; auth?: string } = {};
  const rest = authRest(
    () => Promise.resolve(Response.json({ id: "acc-1", email: "a@example.invalid", aud: "authenticated" })),
    seen,
  );
  assertEquals(await authGetUser(rest, TOKEN), { id: "acc-1", email: "a@example.invalid" });
  assertEquals(seen.url, "https://example.invalid/auth/v1/user");
  assertEquals(seen.auth, `Bearer ${TOKEN}`);
});

Deno.test("authGetUser reads a user with no email as email null", async () => {
  const rest = authRest(() => Promise.resolve(Response.json({ id: "acc-1" })));
  assertEquals(await authGetUser(rest, TOKEN), { id: "acc-1", email: null });
});

Deno.test("a 401 from GoTrue is a token that is not valid: null, so requireUser answers 401", async () => {
  const rest = authRest(() =>
    Promise.resolve(Response.json({ code: 401, error_code: "no_authorization", msg: "x" }, { status: 401 }))
  );
  assertEquals(await authGetUser(rest, TOKEN), null);
});

Deno.test("a 403 from GoTrue (bad_jwt, user_not_found, session_not_found) is not valid either", async () => {
  for (const code of ["bad_jwt", "user_not_found", "session_not_found"]) {
    const rest = authRest(() =>
      Promise.resolve(Response.json({ code: 403, error_code: code, msg: "x" }, { status: 403 }))
    );
    assertEquals(await authGetUser(rest, TOKEN), null, code);
  }
});

Deno.test("a 5xx or a 429 from GoTrue is the service failing: 503, never a signed-out answer", async () => {
  for (const status of [500, 502, 503, 504, 429]) {
    const upstream = `upstream detail ${status} echoing ${TOKEN}`;
    const rest = authRest(() => Promise.resolve(new Response(upstream, { status })));
    const logged = await assertUnavailable(rest);
    assert(logged.some((l) => l.includes(String(status))), `the status is logged for ${status}`);
    assert(
      !logged.some((l) => l.includes(TOKEN) || l.includes("upstream detail")),
      "no token, no upstream body",
    );
  }
});

Deno.test("any other status GoTrue does not use for a bad token is a 503 too (404, 400, 3xx)", async () => {
  for (const status of [400, 404, 422, 302]) {
    const rest = authRest(() => Promise.resolve(new Response("nope", { status })));
    await assertUnavailable(rest);
  }
});

Deno.test("a network error reaching GoTrue is a 503", async () => {
  const rest = authRest(() => Promise.reject(new TypeError(`connection refused while sending ${TOKEN}`)));
  const logged = await assertUnavailable(rest);
  assert(!logged.some((l) => l.includes(TOKEN)), "the error's message is never logged");
});

Deno.test("a GoTrue that does not answer in time is a 503, and the request is aborted", async () => {
  let aborted = false;
  const rest: Rest = {
    url: "https://example.invalid",
    serviceKey: "test-service-key",
    fetch: (_input: string | URL | Request, init?: RequestInit) =>
      new Promise<Response>((_resolve, reject) => {
        const signal = init?.signal;
        if (!signal) return reject(new Error("authGetUser sent no abort signal"));
        signal.addEventListener("abort", () => {
          aborted = true;
          reject(new DOMException("aborted", "AbortError"));
        });
      }),
  };
  const logged = await assertUnavailable(rest, 5);
  assert(aborted, "the hung request was aborted");
  assert(logged.some((l) => l.includes("timed out")), "a timeout is named as one");
});

Deno.test("a 2xx with no user in it, or one that is not JSON, is a 503, not a signed-out answer", async () => {
  for (const body of ["{}", '{"id":""}', '{"id":42}', "null", "<html>gateway</html>"]) {
    const rest = authRest(() => Promise.resolve(new Response(body, { status: 200 })));
    await assertUnavailable(rest);
  }
});

Deno.test("requireUser passes the 503 through unchanged, so every function answers it", async () => {
  const rest = authRest(() => Promise.resolve(new Response("down", { status: 502 })));
  const req = new Request("http://127.0.0.1:1/", { headers: { authorization: `Bearer ${TOKEN}` } });
  await capturingLogs(async () => {
    try {
      await requireUser(req, (t) => authGetUser(rest, t));
      throw new Error("requireUser accepted a request whose session could not be checked");
    } catch (e) {
      if (!(e instanceof Response)) throw e;
      assertEquals(e.status, 503);
      assertEquals(await e.json(), { error: AUTH_UNAVAILABLE });
    }
  });
});

Deno.test("requireUser still answers 401 when GoTrue says the token is not valid", async () => {
  const rest = authRest(() => Promise.resolve(new Response("{}", { status: 403 })));
  const req = new Request("http://127.0.0.1:1/", { headers: { authorization: `Bearer ${TOKEN}` } });
  try {
    await requireUser(req, (t) => authGetUser(rest, t));
    throw new Error("requireUser accepted a token GoTrue refused");
  } catch (e) {
    if (!(e instanceof Response)) throw e;
    assertEquals(e.status, 401);
    assertEquals(await e.json(), { error: "the session is not valid" });
  }
});
