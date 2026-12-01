PASS WITH FIXES

# Review: HANDOFF.md shortened (branch docs/handoff-shorter, 2142c77b on origin/main 76cdf932)

One round, spec/plan mode, docs-only diff. Read: `git diff origin/main...HEAD`, the new
`docs/reports/2026-12-01-handoff-history.md`, HANDOFF.md as it now stands, and the places named below.

**Scope and losslessness, re-checked.** `git diff --stat`: 2 files, HANDOFF.md (146 removed) and the new
report (155 added). No contract-list file, no `CLAUDE.md`, `VISION.md`, spec or plan. Of the 146 removed
lines, 143 are present byte for byte in the report; the other 3 are replaced in place. HANDOFF.md gains
5 lines, not 3: the header clause, the two italic "Moved" markers (lines 173 and 246), and two in-line
pointers (lines 548 and 563). The report has 0 CR bytes.

## Important

**I1. Six sentences in HANDOFF.md still send the reader to §1 for text that is now in the report.**
A session that follows any of them finds nothing in §1 and cannot tell whether the record was lost.
- `HANDOFF.md:318`: "item 3's staging gate passed 2026-09-30 (§1, §2)". The gate record (smokes S1 to
  S8) was in the C3′ block, and §2 never held it. Replace "(§1, §2)" with "(the C3′ record,
  `docs/reports/2026-12-01-handoff-history.md`)".
- `HANDOFF.md:594`: "(they forward, §1)". Replace with "(they forward; the C1 record,
  `docs/reports/2026-12-01-handoff-history.md`)".
- `HANDOFF.md:622`: "proven on staging (§1)". Replace "(§1)" with "(the C1 record,
  `docs/reports/2026-12-01-handoff-history.md`)".
- `HANDOFF.md:623`: "(§1's first ▶ block)". This was already wrong before the move, because the first ▶
  in §1 is the v0.4.1 line. Replace with "(the C3′ record, `docs/reports/2026-12-01-handoff-history.md`)".
- `HANDOFF.md:626`: "the live cycle is in §1". Replace with "the live cycle is in the C2 record,
  `docs/reports/2026-12-01-handoff-history.md`".
- `HANDOFF.md:627`: "(§1)". Replace with "(the C2 record, `docs/reports/2026-12-01-handoff-history.md`)".

Checked and not dangling: `:592` (the 42-of-42 read is still at `:136`), `:593` (the record's C1b row is
§4's `:618`), and the moved text's own "the v0.4.1 bullet above" (the report's line 6 pins it to 76cdf932).

**I2. `HANDOFF.md:177`, "The table below is the 2026-09-29 record."** The table below is now the
session-5 table of 2026-10-18, so a reader takes that table for the 09-29 record. Replace the sentence
with: "The 2026-09-29 table that followed is in `docs/reports/2026-12-01-handoff-history.md`."

**I3. `HANDOFF.md:132-135` still lists the shortening as due, and it quotes a ruling this diff does not
fully follow.** The bullet reads "both are now due ... the C0 to C3 history and the 09-29 and 10-18
tables move". After this PR merges, a new session reads it as open work. It either moves the 10-18
table, which this diff kept on purpose, or it does the move a second time. Append after "...to a dated
file in `docs/reports/`.":
" **Done 2026-12-01 for the C-series record and the 2026-09-29 tables**
(`docs/reports/2026-12-01-handoff-history.md`). The 2026-10-18 table stays while its L1, L5 and L11 T6
rows are open (see For Quinn)."

**I4. A dated obligation now lives only in the report.** The report's line 44 says: refresh
`_shared/tlds.ts` quarterly, next by **2027-02-10**. That cadence is in no file a session reads.
`cloud/supabase/functions/_shared/tlds.ts:18` carries only the version. The prompt-injection plan
recommends a refresh cadence (`docs/plans/2026-11-09-prompt-injection-suite-plan.md:693`), and its
fidelity row 7 requires "HANDOFF names a quarterly refresh (T10)" (`:929`). This diff breaks that row:
if no session reads the report, the snapshot goes stale and new TLDs fall outside the output policy. The
same paragraph's neighbour holds the output-policy boundary times (production 2026-11-10T18:31:55Z to
18:32:43Z). Those times appear nowhere else under `docs/`, and they are the only way to tell judgments
apart across the boundary, because `grammar_version` did not move (plan `:544`). Insert in §5, after the
Stripe bullet (`HANDOFF.md:654`):
"- **`_shared/tlds.ts` is a snapshot** (IANA version 2026110900): refresh it quarterly, next by
  2027-02-10, as a dated edit of the data and its version line, then re-run `output_policy_test.ts`.
  The output-policy boundary (PR #74) and its deploy times are in
  `docs/reports/2026-12-01-handoff-history.md`."

## Minor

**M1. The controller rules and the docs-only push rule left with block B** (report lines 141-155).
Parts of them are still stated in HANDOFF.md: trailers at §5 `:647`, nothing pre-authorised at `:570`,
lane merges at `:183`. The standing rule "`main` may be pushed without asking when it holds only docs
commits" is now stated nowhere in the repository. Insert in §5, after the Commits bullet (`:648`):
"- The controller rules of 2026-09-09 (docs-only pushes to `main` need no go; the controller watches CI
  runs for its implementers) are in `docs/reports/2026-12-01-handoff-history.md`, second heading."

**M2. The report's header does not fully describe its contents.** The second heading
(`docs/reports/2026-12-01-handoff-history.md:89`) names the table, the counts and the streams table. It
leaves out the paragraphs on shared files, rulings of record and controller rules. Replace line 89 with:
"## From section 2: the lane table of 2026-09-29, the counts, the C-series and J streams table, shared
files, rulings of record and controller rules". After line 4, add one line:
"The session-5 table of 2026-10-18 and the lanes paragraph of 2026-09-30 stayed in HANDOFF.md." Lines 5
and 6 are accurate as written.

**M3. `HANDOFF.md:555`, "Production has none of it yet (§4)."** This was already stale before the diff.
The moved block carried its correction ("the 2026-11-21 read found all 42 migrations applied"), so
HANDOFF.md now keeps only the stale claim. Replace with "Production has all of it since the 2026-11-21
read (§1)."

**M4. The header's list of refreshed lines** (`HANDOFF.md:4-9`) still names "the counts", "the
production line" and "the C1 block's dated note", all of which are now in the report. It is a dated log,
and the new clause at `:15` says what moved. No fix is needed.

## The moved facts (check 2)

| Fact in block A or B | Still stated where a session reads |
|---|---|
| Output-policy boundary, PR #74 | Q6 only, at plan `:544`/`:825`. The times are nowhere else (I4). |
| `tlds.ts` refresh cadence | Nowhere (I4). |
| Empty eval suite, R-C2-E12 | `HANDOFF.md:628-629` |
| Do not build, run or edit in `quinn-ops` | `HANDOFF.md:636` |
| Sync limits (200 MiB, 400 days) | `HANDOFF.md:632`, `site/privacy.html`, migrations `20260912000100`-`000300` |
| Tooling | `docs/reference/toolchain.md:11` (Rust 1.98, WinLibs), `:50` and `cloud/supabase/README.md:229-231` (`--workdir cloud`), README `:139` (`--use-api`). The Deno and CLI version numbers are not binding. |
| "Production was at C1 level" | Superseded by `HANDOFF.md:136` and `:592` |
| No self-hosted runner while the repo is public | `docs/reference/app.md:296-299`, `HANDOFF.md:604` |
| Never link a checkout to production | `cloud/supabase/README.md:19-20` |
| `SESSION_REFRESH_LOCK`, the 45-minute floor, `seed-hashes.json` | In code: `app/src/account.rs`, `engine/src/sync.rs` |

## Checks 4 and 5

- **Public repository and the two overriding rules:** none of the 5 added lines, and none of the report's
  6 header lines, holds an absolute local path, an account or customer id, or an email address. The
  project refs, the `%LOCALAPPDATA%` paths and the mail mentions in the body were moved as they were. No
  fixture is touched and no single-user assumption is added. `CLAUDE.md`, `VISION.md`, the specs and the
  plans are untouched.
- **Block C spot check against `git log origin/main`:** all three rows I checked read as open but are merged.
  - L0 Email: merged in PR #42 (`6fd44ecb`).
  - L5a: merged in PR #19 (`f78a38ff`).
  - O1: merged in PR #64 (`1d3c467a`); its row still says "not pushed".
  - Also merged: L3 #47, L11 #48, L8 #51, L4 #55, L7 #56, E1 #65, D1 #67.
  - Still open: L1, the M365 backfill (no merge); L5, the syllabus read (only the docs PR #46); and L11's
    T6 (no commit found).
  - So the header's "each still names open work" holds for only about 3 of the table's 19 rows. Keeping
    the block is still right for this PR: `HANDOFF.md:201` (the 2026-10-16 signature paragraph) is cited
    by the authority lines of two signed amendments and must stay in HANDOFF.md. On `HANDOFF.md:15`,
    replace "since each still names open work" with "since its L1, L5 and L11 T6 rows are still open and
    the signed amendments cite its 2026-10-16 paragraph".

## For Quinn

1. **Your ruling of 2026-11-30 moves "the 09-29 and 10-18 tables". This diff keeps the 10-18 table.**
   Recommendation: accept that for this PR. Move the 16 closed rows of the 10-18 table to the same
   report in the next docs batch, and keep L1, L5, L11 T6 and the 2026-10-16 paragraph in HANDOFF.md.

## Verdict

**PASS WITH FIXES:** I1 (six pointers), I2, I3 and I4 before merge. M1 to M3 are recommended. M4 needs
no change.
