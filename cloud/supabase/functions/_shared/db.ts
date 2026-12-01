/**
 * Postgres and Auth over `fetch`, against Supabase's own REST and Auth APIs. **No SDK**: the whole
 * of what this codebase needs is six calls, and depending on `supabase-js` would put a registry
 * fetch in front of `deno check` and a moving surface under every handler.
 *
 * `fetch` is a field on `Rest`, not the global, so every test injects its own and no test in this
 * codebase can reach the network.
 */
import { AuthedUser } from "./auth.ts";
import { fail } from "./http.ts";

export interface Rest {
  /** `https://<ref>.supabase.co` — no trailing slash. */
  url: string;
  /** The service-role key. Bypasses RLS: this is the only writer any table has. */
  serviceKey: string;
  fetch: typeof fetch;
}

function headers(rest: Rest, extra: Record<string, string> = {}): Record<string, string> {
  return {
    apikey: rest.serviceKey,
    authorization: `Bearer ${rest.serviceKey}`,
    "content-type": "application/json",
    ...extra,
  };
}

async function ok(res: Response, what: string): Promise<void> {
  if (res.ok) return;
  // R-C1-59 (M8): the upstream body can echo an offending value (a caller's IP-ish header on a
  // `consents` constraint failure, an object id on a `telemetry_events` one) — it never reaches the
  // CALLER, which is the promise this makes and keeps (`fail(502, …)` below carries no body of its
  // own). It is kept in the function LOG on purpose: nothing here is another user's data, and a 502
  // with no detail anywhere is not one this on-call can debug.
  console.error(`${what}: ${res.status} ${await res.text()}`);
  throw fail(502, `${what} failed`);
}

/** `query` is a PostgREST query string without the leading `?`, e.g. `account_id=eq.<id>&select=*`. */
export async function restSelect<T>(rest: Rest, table: string, query: string): Promise<T[]> {
  const res = await rest.fetch(`${rest.url}/rest/v1/${table}?${query}`, { headers: headers(rest) });
  await ok(res, `select ${table}`);
  return await res.json() as T[];
}

/**
 * `restSelect`, but past PostgREST's own row cap (`config.toml`'s `max_rows`, 1000 in this project):
 * one project-wide setting a single `select` cannot see past, silently. Pages by `limit`/`offset`
 * until a page comes back shorter than `pageSize`, which is also how the last page is recognised
 * with no separate count call.
 *
 * **The caller's `query` must carry its own `order=`.** `offset` paging is only stable over a
 * deterministically ordered result; without one, PostgREST is free to hand back the same row twice
 * across two pages, or skip one, as the underlying scan plan shifts between requests.
 */
export async function restSelectAll<T>(
  rest: Rest,
  table: string,
  query: string,
  pageSize = 1000,
): Promise<T[]> {
  const out: T[] = [];
  for (let offset = 0;; offset += pageSize) {
    const page = await restSelect<T>(rest, table, `${query}&limit=${pageSize}&offset=${offset}`);
    out.push(...page);
    if (page.length < pageSize) return out;
  }
}

export async function restUpsert(
  rest: Rest,
  table: string,
  rows: unknown[],
  onConflict?: string,
): Promise<void> {
  const q = onConflict ? `?on_conflict=${onConflict}` : "";
  const res = await rest.fetch(`${rest.url}/rest/v1/${table}${q}`, {
    method: "POST",
    headers: headers(rest, { prefer: "resolution=merge-duplicates,return=minimal" }),
    body: JSON.stringify(rows),
  });
  await ok(res, `upsert ${table}`);
}

export async function restPatch(rest: Rest, table: string, query: string, patch: unknown): Promise<void> {
  const res = await rest.fetch(`${rest.url}/rest/v1/${table}?${query}`, {
    method: "PATCH",
    headers: headers(rest, { prefer: "return=minimal" }),
    body: JSON.stringify(patch),
  });
  await ok(res, `patch ${table}`);
}

export async function restDelete(rest: Rest, table: string, query: string): Promise<void> {
  const res = await rest.fetch(`${rest.url}/rest/v1/${table}?${query}`, {
    method: "DELETE",
    headers: headers(rest, { prefer: "return=minimal" }),
  });
  await ok(res, `delete ${table}`);
}

/** How long `authGetUser` waits for GoTrue, body included, before it calls the check failed. */
export const AUTH_TIMEOUT_MS = 10_000;

/** The one body of the 503 `authGetUser` throws. Fixed: nothing from upstream reaches the caller. */
export const AUTH_UNAVAILABLE = "the session could not be checked; try again";

/** Logs why (a status, an error's class or a fixed phrase; never a message, body or token), then the 503. */
function authUnavailable(why: string): Response {
  console.error(`auth user check: ${why}`);
  return fail(503, AUTH_UNAVAILABLE);
}

/**
 * The auth error codes that mean "this token is not valid", on a 401 or 403 from `/auth/v1/user`:
 * `no_authorization` (401, no usable bearer), `bad_jwt` (the signature does not verify or the token
 * has expired), `user_not_found`, `session_not_found` (signed out or revoked), `session_expired` and
 * `user_banned`. A 400 is signed out only with `bad_jwt` (a signed token whose `sub` is not a UUID).
 */
const SIGNED_OUT_CODES = new Set([
  "no_authorization",
  "bad_jwt",
  "user_not_found",
  "session_not_found",
  "session_expired",
  "user_banned",
]);

/**
 * The auth server's error code on a refusal, or `null` when it carries none. Every GoTrue error
 * names one: the `x-sb-error-code` header, `error_code` in the older body shape
 * (`{code:403,error_code,msg}`), or a string `code` in the 2024-01-01 shape (`{code,message}`). The
 * API gateway's and a WAF's refusals carry none. Reads the body under the caller's timer.
 */
async function authErrorCode(res: Response): Promise<string | null> {
  const header = res.headers.get("x-sb-error-code");
  if (header) {
    await res.body?.cancel().catch(() => {});
    return header;
  }
  let body: unknown;
  try {
    body = JSON.parse(await res.text());
  } catch {
    return null;
  }
  if (typeof body !== "object" || body === null) return null;
  const { error_code, code } = body as { error_code?: unknown; code?: unknown };
  if (typeof error_code === "string") return error_code;
  if (typeof code === "string") return code;
  return null;
}

/**
 * GoTrue's `/auth/v1/user` with the caller's own token: this is what verifies a session.
 *
 * **Three answers (H-11).** The user, for a 2xx carrying one. `null`, meaning "this token is not
 * valid", only for a **401 or 403 whose auth error code is one of `SIGNED_OUT_CODES`**, or a **400
 * `bad_jwt`**: the status alone is not enough, because the API gateway answers 401 with no code
 * for a wrong, rotated or disabled service key, and a WAF can answer 403, and neither says anything
 * about the student's token. Everything else **throws a 503 `Response`** (`AUTH_UNAVAILABLE`): a
 * 401/403/400 without such a code, a 5xx, a 429, any other status, a network error, no answer
 * within `timeoutMs`, or a 2xx with no user in it. Those say nothing about the token, and reading
 * them as `null` would tell the desktop its session was revoked when the service only stumbled.
 * `requireUser` lets the throw pass, so every function answers it as it answers its other thrown
 * `Response`s.
 */
export async function authGetUser(
  rest: Rest,
  token: string,
  timeoutMs: number = AUTH_TIMEOUT_MS,
): Promise<AuthedUser | null> {
  const ctl = new AbortController();
  const timer = setTimeout(() => ctl.abort(), timeoutMs);
  try {
    let res: Response;
    try {
      res = await rest.fetch(`${rest.url}/auth/v1/user`, {
        headers: { apikey: rest.serviceKey, authorization: `Bearer ${token}` },
        signal: ctl.signal,
      });
    } catch (e) {
      throw authUnavailable(ctl.signal.aborted ? "timed out" : e instanceof Error ? e.name : "unknown error");
    }
    if (res.status === 400 || res.status === 401 || res.status === 403) {
      const code = await authErrorCode(res);
      const signedOut = code !== null && SIGNED_OUT_CODES.has(code) &&
        (res.status !== 400 || code === "bad_jwt");
      if (signedOut) return null;
      throw authUnavailable(
        ctl.signal.aborted ? "timed out" : `HTTP ${res.status} without a signed-out auth error code`,
      );
    }
    if (!res.ok) {
      await res.body?.cancel().catch(() => {});
      throw authUnavailable(`HTTP ${res.status}`);
    }
    let body: unknown;
    try {
      body = await res.json();
    } catch {
      throw authUnavailable(ctl.signal.aborted ? "timed out" : "a reply that is not JSON");
    }
    const user = (body ?? {}) as { id?: unknown; email?: unknown };
    if (typeof user.id !== "string" || user.id === "") throw authUnavailable("a reply with no user");
    return { id: user.id, email: typeof user.email === "string" ? user.email : null };
  } finally {
    clearTimeout(timer);
  }
}

export async function authDeleteUser(rest: Rest, id: string): Promise<void> {
  const res = await rest.fetch(`${rest.url}/auth/v1/admin/users/${id}`, {
    method: "DELETE",
    headers: headers(rest),
  });
  await ok(res, "delete auth user");
}

/** The one place an `index.ts` builds a `Rest` from the platform's own variables. */
export function restFromEnv(): Rest {
  const url = Deno.env.get("SUPABASE_URL");
  const serviceKey = Deno.env.get("SUPABASE_SERVICE_ROLE_KEY");
  if (!url || !serviceKey) throw fail(500, "the function is not configured");
  return { url: url.replace(/\/+$/, ""), serviceKey, fetch: globalThis.fetch };
}
