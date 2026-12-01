/** Who is calling. Verification is injected, so every handler test runs with no network. */
import { fail } from "./http.ts";

export interface AuthedUser {
  id: string;
  email: string | null;
}

/**
 * The user, or `null` when the token is not valid. May **throw a `Response`** instead (production's
 * `authGetUser` throws a 503 when the auth service cannot say either way); `requireUser` lets it pass.
 */
export type VerifyToken = (token: string) => Promise<AuthedUser | null>;

/** `Authorization: Bearer <token>`, case-insensitive on both the header and the scheme. */
export function parseBearer(req: Request): string | null {
  const h = req.headers.get("authorization");
  if (!h) return null;
  const m = /^bearer\s+(\S+)\s*$/i.exec(h.trim());
  return m ? m[1] : null;
}

/**
 * **Throws a `Response`** rather than returning an error (see `_shared/http.ts`): 401 when there is no
 * bearer token or the verifier says it is not valid, and whatever the verifier itself throws, unchanged
 * (a 503 when the auth service could not check the session, which must never read as signed out).
 */
export async function requireUser(req: Request, verify: VerifyToken): Promise<AuthedUser> {
  const token = parseBearer(req);
  if (!token) throw fail(401, "no bearer token");
  const user = await verify(token);
  if (!user) throw fail(401, "the session is not valid");
  return user;
}
