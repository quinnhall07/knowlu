# M-03/M-04: the engine's tests on a macOS job (one-page Contract plan, v0.4.3's T16)

**Status:** r3, 2026-12-02. **Review of record:** `docs/reports/2026-12-02-v043-m03-plan-review.md`, 2026-12-02 (FAIL,
every fix stated; applied below, one review, no re-review). Earlier reads inside the v0.4.3 set:
`docs/reports/2026-12-01-v043-review.md` and `docs/reports/2026-12-01-v043-rereview.md` (PASS), 2026-12-01.
- **Changed 2026-12-02: this plan no longer waits on draft A.** It said (r2, 2026-12-01): "Waits on draft A
  (`docs/specs/2026-12-01-amendment-draft-a-mac.md`, unsigned). No line of Mac work comes before it is signed
  (constraint 10, roadmap `:552-554`), and this plan's review of record follows the signature." Quinn answered on
  2026-12-02: "Build on my rulings, sign later (Recommended)", whose description read: "v0.4.4's sign-in panel and the
  Mac work are built and merged on what you have already ruled. Both amendment texts are written and signed in the
  pre-pilot pass." So the PR merges to `main` on green CI and passing reviews, ahead of v0.4.4's T10c (the parent's
  §4); if T10c is ready first, T10c carries this plan as written here.
- **Parent:** `docs/specs/2026-12-01-v043-shown-design.md`, D12.
- **Why Contract:** one comparison is a sync test, on the contract list (roadmap `:1235`). No fixture is touched (draft A, U5).
- **No student sees it**, so there is no live proof; the PR says so.

## The exact change

1. **The byte comparisons learn the local line ending, inside the test only.** On Windows the expected bytes are the
   fixture's (or today's literal) bytes, exactly as now; elsewhere each `\r\n` becomes `\n` in memory. The comparison
   stays byte for byte, so Windows is as strong as today and a Mac proves the writer used `pystr::NEWLINE`
   (`engine/src/pystr.rs:20`).
   - `engine/src/calfeed.rs:2499-2500`, the snapshot against `calendar-snapshot-gcal.md`. Its tail asserts
     (`:2517-2518`) keep 561 bytes and 9 CRLF pairs on Windows; elsewhere 552 bytes and no `\r` byte
     (`if cfg!(windows) { (561, 9) } else { (552, 0) }`).
   - `engine/src/eventroster.rs:978-979`, the roster against `vault-full/state/events.md`.
   - `engine/tests/sync_replay.rs:149-151`, the restored notes against the source notes `copy_tree` copied from
     `vault-full` (`:137`). On the contract list.
   - `engine/src/completion.rs:989-993` and `:1218-1222`: the precondition and the expected bytes use
     `crate::pystr::NEWLINE` (`format!("{nl}status: active{nl}")` replaced by `format!("{nl}status: done{nl}")`); the
     note comes from `write::create`, which writes `NEWLINE`. The same bytes on Windows.
   - The diagnostic loops that split on `"\r\n"` (`calfeed.rs:2507`, `eventroster.rs:983`) split on `pystr::NEWLINE`.
2. **What cannot run, or would warn, off Windows is compiled only on Windows.** `cfg`, never `#[ignore]`: the three
   tests ignored by design stay three (`CLAUDE.md`, "Gates").
   - `engine/tests/starvation.rs`: `#![cfg(windows)]` (its PowerShell call at `:35` serves all four tests).
   - `engine/tests/workflows.rs`: `#[cfg(windows)]` on the two privacy-guard tests (`:397`, `:431`) and their helpers,
     `privacy_guard`, `Tree` and its `impl Drop` (`:365-370`), `tree`, `MAIL_MARKERS`. `root()` stays used (`:549`).
   - `engine/src/childproc.rs:43`: the test module becomes `#[cfg(all(test, windows))]` (its one test is
     `#[cfg(windows)]`, `:52`, so `use super::*` is unused elsewhere).
   - `engine/src/coursework.rs`: `#[cfg_attr(not(windows), allow(dead_code))]`, as `:754` already has, on each item
     whose only non-test caller is `cfg(windows)` (`collect_cloud` `:1052`, `discover_json` `:1602`): `:912`, `:925`,
     `:945`, `:976`, `:1127`, `:1265`, `:1544`, `:1572`. Attributes only; v0.4.4's T4b removes them with its `cfg`s.
3. **A new job, `test-macos`, in `.github/workflows/ci.yml`.**
   - `runs-on: macos-latest`, no self-hosted switch (the switch's runner is Windows, `ci.yml:15-24`); `needs: changes`;
     `if: ${{ !cancelled() }}`; `timeout-minutes: 60`, as `test` has (`:78`).
   - **Why the floating image (r1 M9):** draft A names it (`:174`), and it mirrors the Windows `test` job
     (`windows-latest`, `:75`). While the job is not required, a new image that breaks it stops no merge. v0.4.4, which
     makes it required (roadmap `:1260`), decides whether to pin it.
   - Steps, in `cloud-rls`'s shape (`workflows.rs:459-470`): the no-op echo keyed on
     `needs.changes.outputs.code == 'false'`, then each step below with exactly one `if:` keyed on `!= 'false'`:
     1. `actions/checkout` at `:83`'s SHA, `with: { persist-credentials: false }` (`zizmor`, `security.yml:19-31`);
     2. the `dtolnay/rust-toolchain` line copied whole from `:86`, its `# zizmor: ignore[ref-version-mismatch]`
        comment included, `with: { toolchain: "1.98.0" }`;
     3. `Swatinem/rust-cache` at `:102`'s SHA;
     4. `shell: bash`: `set +e; cargo test -p knowlu-engine --no-fail-fast 2>&1 | tee test.log; code=${PIPESTATUS[0]};
        if grep -E '^warning:' test.log; then exit 1; fi; exit $code`. `RUSTFLAGS: "-D warnings"` (`:12-13`) covers
        rustc only; the grep catches cargo's and the linker's lines, as the Windows job does (`:116-127`).
   - **Not required yet.** Branch protection is unchanged; requiring it is M-04's second step, in v0.4.4.
4. **A pin in `engine/tests/workflows.rs`**, with `cloud-rls`'s assertions (`:456-474`). `test-macos`:
   - exists; has `    needs: changes`; exactly one `runs-on:`, equal to `    runs-on: macos-latest`;
   - its only job-level `if:` is `${{ !cancelled() }}`; the first step is the no-op keyed on `== 'false'`, and every
     later step has exactly one `if:`, keyed on `needs.changes.outputs.code != 'false'`; no `== 'true'` or `!= 'true'`;
   - runs `cargo test -p knowlu-engine`; its checkout carries `persist-credentials: false`;
   - never reads `CI_SELF_HOSTED`; names no `secrets.`.

   Every new `uses:` is already held to a SHA pin (`:46-55`). `job_block`'s needle for `test` does not match `test-macos`.

## Files, and who builds them

| File | Contract list? | Change | Built by, reviewed by |
|---|---|---|---|
| `engine/tests/sync_replay.rs` | **yes** (a sync test) | the comparison only | `contract-engineer` (Opus 5.5, xhigh); `contract-reviewer` (Opus 5.5, xhigh) |
| `engine/src/calfeed.rs`, `eventroster.rs` | no, but each test module calls itself an oracle and guards a frozen reference | test modules only | `contract-engineer`; `contract-reviewer` |
| `engine/src/completion.rs` | no | test module only | `implementer` (Opus 5.5, medium); `reviewer` (Opus 5.5, high) |
| `engine/src/childproc.rs`, `coursework.rs` | no | a `cfg` on a test module; attributes only | `implementer`; `reviewer` |
| `engine/tests/starvation.rs`, `workflows.rs` | no | the Windows gates; the new pin, test first | `implementer`; `reviewer` |
| `.github/workflows/ci.yml` | no | the new job | `implementer`; `reviewer` |
| `engine/tests/fixtures/**` | yes | **unchanged, never re-encoded** (draft A, U5) | — |
| `engine/src/pystr.rs`, `sync.rs` | yes | **unchanged** (C3 needs no code; C4 holds today) | — |

The two tasks touch disjoint files, run in parallel and ship as one PR; nothing is built on Fable. The macOS job is
proven by its first CI run on the PR, which the main session reads. The `calfeed` and `eventroster` modules call
themselves oracles (`calfeed.rs:2464`, `eventroster.rs:870`) and `CLAUDE.md`'s list names "the oracle/sync/entitlement
tests", so `contract-engineer` builds all three comparisons and `contract-reviewer` checks that each Windows branch
still compares the raw fixture (the controller's call, 2026-12-02: the review's first split). The v0.4.4 plan's T10c text (`:709-711`) follows this split.

## The test first

1. The new pin fails with no job, then passes once the job is added.
2. **On Windows:** the workspace passes with 0 warnings; the comparisons still compare raw fixture bytes; ignored stays 3.
3. **On macOS:** the job's first run on the PR is the count of what fails. It passes, or a stop condition applies.

## Fidelity ledger

| Source | What it says | This plan |
|---|---|---|
| Ruling 19 (roadmap `:102-104`); constraint 10 (`:552-554`), as Quinn's answer of 2026-12-02 applies it | The Mac is approved; Mac work is built on the rulings and draft A is signed in the pre-pilot pass | Starts now; no signature is waited for |
| Draft A, C3 (`:125-128`; the amendment's (5), `:235-238`), unsigned | "Each note, config file and journal or ledger line Knowlu writes takes the line ending of the system that writes it: CRLF on Windows, LF on a Mac. … The engine reads either" | On a Mac each comparison expects LF: the restored and `completion.rs` notes by C3; the snapshot and roster, which C3 does not name, by what `pystr::write_text` does (`calfeed.rs:912`, `eventroster.rs:243`). See "Before the pilot" |
| Draft A, U5; roadmap `:1055` | References keep their bytes; tests deal with line endings inside the test | Fixtures untouched; the conversion is in memory |
| Draft A, §5 (`:174-178`); roadmap `:1240` | `macos-latest`, not yet required; `contract-engineer` writes the test, `contract-reviewer` reviews | The same for the contract-list file; the rest goes to `implementer` by `CLAUDE.md`'s map |
| Roadmap `:1055`, `:1235`; constraint 11 (`:555-557`) | Three byte comparisons, three PowerShell tests, Contract; no CI job builds off Windows | Changes 1 to 3; reading found five more items (changes 1 and 2) |
| `CLAUDE.md`, "Gates" | Three tests ignored by design; 0 warnings | `cfg`, never `#[ignore]`; `-D warnings` plus the grep |

## Stop conditions

- **A fixture would change**, or a test would need one re-encoded. Stop.
- **The engine does not compile on macOS** without a source change outside these files, other than a
  `cfg_attr(not(windows), allow(dead_code))` on an item whose only non-test caller is `cfg(windows)`. Stop: that is
  v0.4.4's seams (roadmap `:1056`), and the plan is redone.
- **A test not named here fails on the first macOS run.** Stop and list it; it is not gated or loosened in this PR
  without a new plan. A first-run oracle failure from `read_dir` order is an engine determinism bug and stops here too.
- **A Windows comparison would get weaker.** Stop.

## Not verified

- **Whether these are the only failures.** Reading found two tests (`completion.rs`), one test module (`childproc.rs`)
  and the dead code in `coursework.rs`, now in changes 1 and 2. The full list is known after the first macOS run.
- **Whether the engine compiles on macOS.** `wincred.rs` is gated as a whole file (draft A `:192-193`); C1's list is by
  reading. `PostCourseworkResult` (`coursework.rs:968`) and `FetchedSource`'s variants are reached only from allowed
  items, which rustc treats as live; unverified off Windows. The first run settles it.
- **`read_dir` order.** APFS does not list a folder in name order, NTFS does. The paths read sort (`models.rs:279`,
  `ids.rs:128`, `grades.rs:396`; `judge.rs:391` builds a `BTreeMap`); the 124 calls were not all audited.
- **Temp folders.** `.cargo/config.toml`'s `TMP`/`TEMP` do not apply on macOS, which reads `TMPDIR`; scratch folders
  land in the system temp folder, which is harmless.
- **`set +e` in step 4.** GitHub runs `shell: bash` as `bash -eo pipefail` (GitHub's documentation, not this repo), so
  without it a failing `cargo test` exits before the grep runs.
- **`macos-latest` minutes.** Free while the repository is public; if it turns private, ask Quinn before the job runs on
  every push.

## Before the pilot

- Re-read when draft A is signed (nothing waits for it): this plan makes `state/calendar.md` and `state/events.md` take
  the writing system's line ending, which C3 does not name yet (`docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md`,
  "Draft A, C3: the open wording finding"); if the signed C3 says otherwise, change 1's first two tests are re-checked.

## Reviews: what was done

- **r1 and re-review (2026-12-01):** M9 not applied (the floating image, reason in change 3); W6 and N3 applied.
- **Review of record (2026-12-02):** C1, I1 to I3, I6, M1 to M4 applied as worded, with two corrections against the
  code. M1's step gets `set +e` (above). M2's "each step keyed on `!= 'false'`" keeps `cloud-rls`'s first no-op step
  keyed on `== 'false'`, as its pin asserts (`workflows.rs:464`). I4 applied in this file. I5: the author applied the
  alternative the dispatch stated (`sync_replay.rs` alone with `contract-engineer`); the controller then took the
  review's first split, all three comparisons to `contract-engineer` (table above). `implementer` at medium, per the
  dispatch (`CLAUDE.md`'s map gives it high).
- **Not this file's to change:** C1's line for the v0.4.4 plan's file order (`:211`: "v0.4.3's T16 (attributes only)"
  first); I4's edit to the parked note's section 4 (`:116`); M5's "T16 waits for draft A" lines (shown design, HANDOFF,
  parked note, roadmap, sources spec). They go to a `docs-keeper` pass citing Quinn's answer. The site-environment
  plan's Task 1 also edits `workflows.rs`: the PR that merges second rebases and keeps both pins.

## Questions that are Quinn's

None. Draft A's questions, C3's wording among them, are on the pre-pilot list.
