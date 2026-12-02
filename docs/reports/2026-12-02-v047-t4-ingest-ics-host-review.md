PASS

# Review: T4, the school's host in /ingest-ics's reply (feat/v047-ingest-ics-host)

**Verdict:** PASS_WITH_FIXES. There is one minor finding and nothing important.

**Base:** origin/main `bad3939d`. **Diff:** `git diff origin/main...HEAD`, two commits, two files, +111 −0.
- `63be8eea` test(ingest-ics): adds five tests in `handler_test.ts` (only that file).
- `ef291666` feat(ingest-ics): adds `feedHost`, the 200 reply's `feed_host` and the file comment's line in `handler.ts` (only that file).

## Does it do what the plan decides, and no more?

The plan is §4 T4, P2 and P14; the spec is D7.
- `feed_host` is the stored URL's hostname, lowercased by hand (`handler.ts:64-71`).
- It is worked out after the fetch and after the `BEGIN:VCALENDAR` check (`:95`), in a `try` of its own. It never throws: `toLowerCase` on a string cannot throw, and `new URL` failures are caught. An empty hostname counts as no host.
- The field is added only to the 200 reply, and only when there is a host (`:99`).
- The 405, the 404, both 502s and the 500 are byte-for-byte unchanged. The 500's log line still names only the error's constructor.
- The file comment gains exactly one line (`:7`).
- `index.ts`, the engine and every other function are untouched, as T4's "Files" requires.

## Secrecy of the stored address

**What leaves the server.** Only `URL.hostname`, lowercased, and only in the 200 body. WHATWG `hostname` never includes:
- userinfo,
- the port,
- the path,
- the query,
- the fragment.

A backslash-userinfo trick such as `https://a\@b/` still parses to a hostname only. No new log line, error body or status is added. A malformed address gives no field, not an error, so its text never reaches an error message.

**Before and after the guard.** The host is taken from the stored address, not from a redirect hop. This matches D7. Production's `guardedFetch` (https on port 443, public hostnames only) runs before the host is read. So a stored address the guard refuses gives today's 502, with no host.

**Privacy page.** Spec §11 already covers `site/privacy.html:82`: the host goes to the student's own device, not into a log. No new data class goes to a third party.

## An engine that does not know the field

`cloudmodel::fetch_ics` (`engine/src/cloudmodel.rs:1145-1159`):
- reads `ics` and `past_due_uids` by key from a `serde_json::Value`;
- does not use `deny_unknown_fields`;
- ignores any other key.

`engine/tests/cloud_contract.rs`'s fake replies are not affected. The app does not parse this reply itself (`app/src/scheduler.rs` only mentions it in a comment). An older engine therefore works exactly as it does today.

## Would each test fail without its code?

| Test | Fails without the code? |
|---|---|
| 1. host only | Yes: no `feed_host` before the change |
| 2. query, port, credentials | Yes, through `feed_host`. Its `:443` probe does not tell `host` from `hostname` (M1) |
| 3. uppercase host | Yes |
| 4. 404 and 502s carry none | Passed before the change; a regression guard the plan asks for |
| 5. no usable host | Guards the `try` and the empty-host check. Without the `try`, `"not a url at all"` reaches the outer catch and answers 500. Without the empty check, `data:text/calendar,x` gives `feed_host: ""` |

The existing first test's `secret-capability` assertion still holds.

## Gates (run here, ingest-ics only, no cargo)

- `deno check`: exit 0.
- `deno lint`: exit 0.
- `deno fmt --check`: clean.
- `deno test` with CI's permissions and config: 13 passed, 0 failed.

## Repository rules

- LF endings: both files are `i/lf w/lf`, and the diff has no CR.
- No contract-list file is edited.
- Nothing under `engine/tests/fixtures/` is edited, and no frozen reference is regenerated (`blackboard.ics` is only read).
- No single-user assumption: the test hosts are `*.example.invalid`, and the host comes from each account's own stored feed.
- Nothing a student sees gets worse: every existing reply is unchanged, and the new field is extra.

## Findings

**M1 (minor).** `cloud/supabase/functions/ingest-ics/handler_test.ts:179` and `:183`.
- **Problem.** Port 443 is https's default, so `URL.host` also drops it. The `":443"` probe passes whether `feedHost` reads `.hostname` or `.host`.
- **Failure scenario.** A later swap to `.host` stays green. A feed on a non-default port (e.g. `:8443`) would then send `feed_host: "lms.school.edu:8443"`. That is a part of the address beyond the host, against D7. The engine's D5 host rule would also refuse it, so the school host is never recorded, and every feed task shows "doesn't know your school's site" with no error to explain it.
- **Fix.** Store `https://user:pass-secret@lms.example.invalid:8443/feed/f.ics?token=tok-secret#frag` and probe `":8443"` instead of `":443"`. Confirm the test goes red with `.host`, then restore `.hostname`.
