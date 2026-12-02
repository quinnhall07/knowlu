PASS

# Re-review (round 2 of 2): judge auth outage, `fix/v042-judge-auth-outage`

Diff: `git diff origin/main...HEAD` (de975cfe, 187f597b, fa50855a). No file on the contract list is touched: `cloudmodel.rs` and `enrich.rs` are not on it, and `cloud/` does not change.

## Round 1 findings

- **I1: closed.** `engine/src/cloudmodel.rs:1414-1429` adds `the_auth_outage_sentence_is_the_clouds`. It reads `CARGO_MANIFEST_DIR/../cloud/supabase/functions/_shared/db.ts` from the repository, with no network. It finds the line that starts `export const AUTH_UNAVAILABLE =` and asserts the trimmed line equals `export const AUTH_UNAVAILABLE = "{AUTH_UNAVAILABLE_DETAIL}";`. The failure message is "the auth outage sentence drifted from db.ts". At HEAD, `db.ts:107` reads exactly `export const AUTH_UNAVAILABLE = "the session could not be checked; try again";` and `cloudmodel.rs:207` holds the same sentence, so the test passes for the right reason. If either side is reworded, the strings no longer match and the test fails. If the constant is renamed or moved, `expect` panics, so no change goes unnoticed. `lines()` plus `trim()` also absorbs CRLF, so line endings cannot turn the test red.
- **M1: closed.** `cloudmodel.rs:1069` now says "a 429 or any other 5xx sets nothing". `enrich.rs:366-367` now names the auth service's 503 as the exception, worded as the review asked.

## The fixer's extra change

- `cloudmodel.rs:473-474`: the doc comment on `verdict_of` now lists the auth service's 503 among the replies that stop every path. That matches `CloudError::fatal` at `cloudmodel.rs:244-247`. It is a comment-only edit and is correct.

## Checks repeated on the new commits

1. Single-user assumptions: none. The committed review report names no vault, machine, account or credential.
2. Frozen references: none touched.
3. Engine invariants: unchanged. The new code is a test that only reads a file.
4. App invariants: `app/` is not touched.
5. Cloud: not touched.
6. Gates: the diff has no CRLF. No new `#[ignore]`. The fixer reports `cargo test --workspace` at 3460 passed, 3 ignored, and only the accepted `.rsrc` warning. I ran no cargo, by role.
7. Privacy: no new data class, no token, and no student content in the code or in the report.

Nothing new found.

## Still open (nothing blocking)

- **No live run.** Staging cannot produce an auth outage on demand. Recommendation: the PR body should say so, and should cite the loopback tests (probe stops after one request; any other 503 stays per-item) as the evidence.
- **No warning on the cloud side.** `db.ts:106` has no comment naming the engine as a consumer. Recommendation: leave it out of this PR. The tripwire catches any drift at `cargo test`. If wanted, add a one-line comment in a later `cloud-engineer` change.
- **A stale comment, left as is.** The "Red today: … only a 401, 402 or 403" doc comment on `out_of_credit_stops_the_event_pass_and_keeps_the_uid_retryable` records what the code did when that test was written. Recommendation: leave it, as the fixer did.
- **No ledger line.** Recommendation: the controller decides whether the v0.4.2 ledger records this fix. No owner decision is needed.
