PASS

# Review: fix/v042-judge-auth-outage (de975cfe) against origin/main (bf0e0ffb)

Verdict: PASS_WITH_FIXES. The change does what was asked and nothing more. Two small follow-ups are listed below: a drift tripwire (I1) and two stale comments (M1).

## Scope

- `git diff --stat origin/main...HEAD`: one file, `engine/src/cloudmodel.rs` (+141 / -10). It is not on the contract list. Nothing under `engine/tests/fixtures/` changed, no frozen reference changed, and no `surface-today-*.json` changed.
- `git diff --check` is clean. The committed file has no CR bytes, so it is LF.
- No single-user assumption: no vault, machine, account or credential is named. The test token is the existing `jwt-not-a-secret`.

## What was checked

- **Exact match, 503 only.** `fatal()` (cloudmodel.rs:246-247) and `label()` (cloudmodel.rs:230) both require `code: 503` and `detail == AUTH_UNAVAILABLE_DETAIL`. `detail` is the reply's `error` field, scrubbed and clipped to 200 characters (cloudmodel.rs:314-318). The 43-character sentence passes through both unchanged.
- **The wire matches.** The cloud side is `db.ts:107 AUTH_UNAVAILABLE` → `fail(503, …)` → `http.ts:18-19 {error: message}`. `judge-rules` (the probe) uses `requireActiveEntitlement`, which calls `authGetUser`, and its handler passes a thrown `Response` straight through (`judge-rules/handler.ts:37`). So the probe really does see this body during an auth outage.
- **Any other 503 is unchanged.** The unit table covers an empty body, other text, the sentence truncated, the sentence capitalised, Gmail's not-configured 503, and the sentence on a 500. `cloud_contract.rs:206` and `:1441` (a 503 with a different body) still read the reply as not fatal.
- **The run-fatal path is the existing one.** The probe's `Err(e) if e.fatal()` (cloudmodel.rs:1073) and the per-item `call` (cloudmodel.rs:527-529, short-circuit at :513) pick it up with no change. `enrich::run_lines_with`'s `ProbeOutcome::Fatal` arm (enrich.rs:388-396) prints `judge: the service answered <label>; nothing was sent` and runs no events, Gmail, mail, rules or labels pass. This is the same as for 401/402/403.
- **Exit code and vault writes.** `judge` still exits 0; the end-to-end test asserts `code == 0`. On this path the vault gets exactly what the 401 path already gives it: tier 1 written through `write` with the service marked missing (`Missing::Service`). There is no new write path. The scratch vault in the test is empty, so the test proves the request count and the line, not the tier-1 write. That is acceptable because the path is shared with the existing 401 tests.
- **Rank never reaches a model.** Nothing in `rank`'s reach changed. `fatal()` and `label()` are read only by `CloudModel`, `enrich` and `mail::asks`.
- **Effects on other callers.**
  - `mail/asks.rs:37`: `batch_refusal` covers 4xx only, so a 503 already ended the asking. Only the reason text changes, to "the session could not be checked".
  - `sync` maps errors to its own `SyncError` labels.
  - `ingest` (`ingest.rs:1313`) uses an empty-detail 503 and is unaffected.
  - No app code matches on "the service refused" from the engine.
- **Each new test fails without its code.** Read against the diff: without the `fatal()` change, the probe returns `None`, the second item sends a request, and the arm takes `Clear` and makes several requests. Each test's assertion targets one of those. This is consistent with the author's red run (0 passed, 4 failed).
- **Tests stay on the machine.** Every test binds `127.0.0.1:0` (`counting_loopback_codes`, cloudmodel.rs:1296).
- **Student-visible.** During an auth outage a slot now makes one request and prints one honest line. Before, it made one request per item plus every later pass, each answered "the service refused". Nothing gets worse. The trade-off is the same as for transport failures: a brief auth blip on the probe skips that slot's network passes until the next slot.

## Findings

### I1: the engine's copy of the sentence can drift from the cloud's silently
- **Where:** `engine/src/cloudmodel.rs:204-207`, matched against `cloud/supabase/functions/_shared/db.ts:107`.
- **Rule:** the dispatch's drift check. The fix depends on matching another file's exact bytes.
- **Problem:** the only link between the two is a comment on the Rust side. `db_test.ts` asserts against the TypeScript constant itself, so rewording it keeps every Deno test green. The new Rust tests compare against the Rust constant, so they stay green too.
- **Failure scenario:** a cloud PR changes `AUTH_UNAVAILABLE` to "the session could not be verified; try again". Every suite passes. At the next auth outage, every slot again sends one request per item plus every later pass, which is the incident this branch closes, and nothing reports it.
- **Fix:** add a tripwire in `cloudmodel.rs`'s test module, following the existing precedent at `engine/src/mail/asks.rs:134-141`. The test reads `env!("CARGO_MANIFEST_DIR")/../cloud/supabase/functions/_shared/db.ts`, finds the line whose trimmed start is `export const AUTH_UNAVAILABLE =`, and asserts it equals `format!("export const AUTH_UNAVAILABLE = \"{AUTH_UNAVAILABLE_DETAIL}\";")`, with the message "the auth outage sentence drifted from db.ts". It reads a repository file only, with no network. It passes on first run because it is a guard, not new behaviour. Optional: on `db.ts:106` add "engine/src/cloudmodel.rs matches this byte for byte (AUTH_UNAVAILABLE_DETAIL)". That is a `cloud/` edit, so it belongs to cloud-engineer or a separate small change.

### M1: two comments still say every 5xx is per-item
- **Where:** `engine/src/cloudmodel.rs:1069` ("a 429 or a 5xx sets nothing") and `engine/src/enrich.rs:366-367` ("A 429 or a 5xx stays per-item").
- **Rule:** the comments no longer describe the code. The diff updated the sibling comments at :1036 and :1039 but not these two.
- **Failure scenario:** a later reader trusts the comment over `fatal()` and adds a separate 503 branch in `probe_outcome` or `enrich`. That reopens the per-item behaviour for the auth outage, or makes it fatal twice.
- **Fix:**
  - cloudmodel.rs:1069: change "a 429 or a 5xx sets nothing" to "a 429 or any other 5xx sets nothing".
  - enrich.rs:366-367: change "A 429 or a 5xx stays per-item" to "A 429 or a 5xx (other than the auth service's 503, which `CloudError::fatal` reads as a session problem) stays per-item".

## Not verified here

- No live run against staging. The author holds no session and neither does this review. The change is a judge-arm outcome, so the controller's run would need an auth outage, which staging cannot produce on demand. The PR should say so.
- `cargo test` was not run in this review. Test totals are as the author reported them.
