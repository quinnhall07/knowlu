# M-03/M-04: the engine's tests on a macOS job (one-page Contract plan, v0.4.3)

**Review status, 2026-12-01.** Round 1: `docs/reports/2026-12-01-v043-review.md`. Re-review:
`docs/reports/2026-12-01-v043-rereview.md`, verdict PASS. Open items applied as worded after the re-review; not reviewed
again.

**Status:** draft r2, 2026-12-01, after review r1 (`docs/reports/2026-12-01-v043-review.md`).
- **Waits on draft A** (`docs/specs/2026-12-01-amendment-draft-a-mac.md`, worktree `draft-a`, unsigned). No line of Mac work comes before it is signed (constraint 10, roadmap `:552-554`), and this plan's review of record follows the signature (constraint 8, `:547-549`). If draft A is signed too late for v0.4.3, this plan's PR ships in the first release to tag after the signature, ahead of v0.4.4's T10c (the parent's §4).
  - **Changed 2026-12-02:** this no longer holds. Asked which holds for the two unsigned amendment drafts, A (the Mac) and C (school sign-in): Quinn, 2026-12-02: "Build on my rulings, sign later (Recommended)", whose description read: "v0.4.4's sign-in panel and the Mac work are built and merged on what you have already ruled. Both amendment texts are written and signed in the pre-pilot pass." So this plan is built on Quinn's rulings and does not wait for draft A's signature, which is in the pre-pilot pass. It still needs its one review before it is built.
- **Parent:** `docs/specs/2026-12-01-v043-shown-design.md`, D12.
- **Why Contract:** one of the three byte comparisons is a sync test, and the sync tests are on the contract list (roadmap `:1235`). No fixture is touched (draft A, U5).
- **No student sees it**, so there is no live proof; the PR says so.

## The exact change

1. **Three byte comparisons learn the local line ending, inside the test only.**
   - The three:
     - `engine/src/calfeed.rs:2499-2500`: the written snapshot against `calendar-snapshot-gcal.md`.
     - `engine/src/eventroster.rs:978-979`: the written roster against `vault-full/state/events.md`.
     - `engine/tests/sync_replay.rs:149-151`: the restored notes against the source notes, which `copy_tree` copied byte for byte from `vault-full` (`:137`). This one is on the contract list.
   - **The rule.** On Windows the expected bytes are the fixture's bytes, as today. Elsewhere they are the fixture's bytes with each `\r\n` turned into `\n` in memory.
   - The comparison stays byte for byte, so:
     - on Windows each test is exactly as strong as today;
     - on a Mac it proves the writer used its own ending, `pystr::NEWLINE` (`engine/src/pystr.rs:20`). Draft A's C3 now reads "Each note, config file and journal or ledger line Knowlu writes takes the line ending of the system that writes it: CRLF on Windows, LF on a Mac." (`docs/specs/2026-12-01-amendment-draft-a-mac.md:125-126`, and its amendment's (5), `:235-236`; worktree `draft-a`, r2 after its re-review, unsigned). The restored notes in `sync_replay.rs` are notes, under that sentence. The snapshot (`state/calendar.md`, `calfeed.rs:1118`) and the roster (`state/events.md`) are generated markdown under `state/`, which C3 names in neither that sentence nor its sentence on generated JSON. Both are written through `pystr::write_text` (`calfeed.rs:912`, `eventroster.rs:243`), so they take the system's ending, and these two comparisons pin what the code does. If draft A is signed with other words for those two files, change 1 is re-checked against them.
   - The diagnostic loops that split on `"\r\n"` (`calfeed.rs:2507`, `eventroster.rs:983`) split on `pystr::NEWLINE` instead, so a failure on a Mac still names its line.
2. **The three PowerShell call sites run only on Windows.**
   - `engine/tests/starvation.rs:35` serves all four of that file's tests. The file gets `#![cfg(windows)]`.
   - `engine/tests/workflows.rs:352` and `:436` serve the two privacy-guard tests (`:397`, `:431`). Those tests get `#[cfg(windows)]`, and so does every helper that would otherwise go unused off Windows (`privacy_guard`, `Tree`, `tree`, `MAIL_MARKERS`), so neither system warns.
   - **`cfg`, not `#[ignore]`:** the three tests ignored by design stay three (`CLAUDE.md`, under "Gates").
3. **A new job, `test-macos`, in `.github/workflows/ci.yml`.**
   - It runs on `runs-on: macos-latest`, with no self-hosted switch (the switch's runner is Windows: `ci.yml:15-24`).
   - **Why the floating image (review M9):** it is the image draft A names (draft A `:174`), and it mirrors the Windows
     `test` job it shadows, which runs on `windows-latest` (`ci.yml:75`). Only `cloud-rls` and `site` pin an image
     (`ubuntu-24.04`, `ci.yml:297`, `site.yml:44`; pinned by `workflows.rs:475`). While the job is not required, a new
     image that breaks it stops no merge, and it shows the break early. v0.4.4, which makes the job required
     (`:1260`), decides whether to pin it then.
   - It has the required jobs' shape, which `workflows.rs:295-318` pins:
     - `needs: changes`;
     - `if: ${{ !cancelled() }}`;
     - every step keyed on `needs.changes.outputs.code != 'false'`.
   - Steps:
     1. checkout;
     2. `dtolnay/rust-toolchain`, at `ci.yml:86`'s SHA, with toolchain `1.98.0`;
     3. `Swatinem/rust-cache`, at `:102`'s SHA;
     4. `cargo test -p knowlu-engine --no-fail-fast`.
   - The workflow-wide `RUSTFLAGS: "-D warnings"` (`:12-13`) applies, so 0 warnings holds on macOS too.
   - **Not required yet.** Branch protection is unchanged; requiring the job is M-04's second step, in v0.4.4 (`:1260`).
4. **A pin in `engine/tests/workflows.rs`.** The test checks that the `test-macos` job:
   - exists;
   - runs on `macos-latest`, so a change to the image is a deliberate edit to this test;
   - runs `cargo test -p knowlu-engine`;
   - never reads `CI_SELF_HOSTED`;
   - names no `secrets.`;
   - has the `changes` shape.

   Every new `uses:` is held to a SHA pin by `:46-55` already.

## Files

| File | On the contract list? | What happens to it |
|---|---|---|
| `engine/tests/sync_replay.rs` | **yes** (a sync test) | edited: the comparison only |
| `engine/src/calfeed.rs`, `engine/src/eventroster.rs` | no | edited: their test modules only |
| `engine/tests/starvation.rs`, `engine/tests/workflows.rs` | no | edited: the Windows gates, and the new pin |
| `.github/workflows/ci.yml` | no | edited: the new job |
| `engine/tests/fixtures/**` | yes | **unchanged, never re-encoded** (draft A, U5) |
| `engine/src/pystr.rs` | yes | **unchanged**: C3 needs no code |
| `engine/src/sync.rs` | yes | **unchanged**: C4 holds today |
| `.gitattributes` | no | unchanged: the fixtures stay `-text` |

## The test first

1. The new pin in `workflows.rs` fails with no job, then passes once the job is added.
2. **On Windows:**
   - the workspace passes with 0 warnings;
   - the three comparisons still compare raw fixture bytes;
   - the ignored count stays 3.
3. **On macOS:** the job's first run on the PR is the count of what fails. It passes, or one of the stop conditions below applies.

## Who builds and who reviews

- **The sources assign:** `planner` (Opus 5.5, xhigh) writes this plan, `contract-engineer` (Opus 5.5, xhigh) writes
  the test, and `contract-reviewer` (Opus 5.5, xhigh) reviews (draft A `:174-178`; roadmap `:1240`, "M-03's test").
- **This plan's choice:** `contract-engineer` also builds the rest of the one PR: the `cfg` gates, the `ci.yml` job and
  its pin. The sources do not assign those. Why one builder: they are a few dozen lines that exist only to run the
  test, and the three comparisons guard two of the eight frozen references and a sync test, so the PR's risk is the
  contract-list half.
- **Reviews the whole diff:** `contract-reviewer` (Opus 5.5, xhigh).

## Fidelity ledger

| Source | What it says | This plan |
|---|---|---|
| Ruling 19 (roadmap `:102-104`); constraint 10 | The Mac is approved; its sentence is signed before any work | Starts only after draft A is signed *(Changed 2026-12-02: not so; it starts after this plan's one review, with draft A signed in the pre-pilot pass)* |
| Draft A, C3 (`:125-128`; the amendment's (5), `:235-238`) | "Each note, config file and journal or ledger line Knowlu writes takes the line ending of the system that writes it: CRLF on Windows, LF on a Mac. … The engine reads either" | On a Mac, each comparison expects LF: the restored notes by C3's first sentence; the snapshot and the roster, which C3 does not name, by what `pystr::write_text` does (change 1) |
| Draft A, U5; roadmap `:1055` | References keep their bytes and are never re-encoded; tests deal with line endings inside the test | Fixtures untouched; the conversion is in memory |
| Draft A, §5 (`:174-178`) | `macos-latest`, not yet required; a one-page Contract plan; `planner` writes the plan, `contract-engineer` writes the test, `contract-reviewer` reviews | The same; the rest of the PR is this plan's choice ("Who builds") |
| Roadmap `:1055`, `:1235` | Three byte comparisons, three PowerShell tests; Contract because of the sync test | Changes 1 and 2; this plan |
| Constraint 11 (`:555-557`) | No CI job builds anything off Windows today | The new job |
| `CLAUDE.md`, under "Gates" | Three tests ignored by design; 0 warnings | `cfg`, never `#[ignore]`; `RUSTFLAGS` applies |

## Stop conditions

- **A fixture would change:** any fixture byte would change, or a test would need a fixture re-encoded. Stop.
- **The engine does not compile on macOS** without a source change outside these test files. Stop: that is v0.4.4's seams (`:1056`), and the plan is redone.
- **A test not named here fails on the first macOS run.** Stop and list it. It is not gated or loosened in this PR without a new plan.
- **A Windows comparison would get weaker.** Stop.
- **Draft A is not signed.** Do not start. *(Changed 2026-12-02: this stop condition no longer holds; Quinn's answer in the status block sets the signature in the pre-pilot pass. Do not start before this plan's one review.)*

## Not verified

- **Whether these six call sites are the only failures.** I read each one, and each is as described above, but the full list is known only after the first macOS run (stop condition 3).
- **Whether the engine compiles on macOS today.** `wincred.rs` is gated to Windows as a whole file (draft A `:192-193`). The first run settles it.
- **What `macos-latest` minutes cost.** They should be free while the repository is public. If it turns private, ask Quinn before the job runs on every push.

## Review r1: what was done

- **M9** not applied as worded: the job keeps `macos-latest`, and change 3 says why. The repository does not always pin
  hosted images (the Windows test job runs on `windows-latest`, `ci.yml:75`). The pin test asserts the image, so a
  change is deliberate.
- **W6** applied: "Who builds" and the ledger say what draft A §5 and roadmap `:1240` assign, and that the rest of the
  PR going to `contract-engineer` is this plan's choice, with its reason.

### Cross-document read

- **No release for a late signature** (Important) applied: the status line names where this plan's PR ships if draft A
  is signed late, as the parent's §4 rules.
- **Draft A's C3** (Important): not changed. The three comparisons check whole-file writes, which C3 covers as it
  stands and as the read asks draft A to scope it, so change 1 and the ledger's quote hold. (Draft A has since changed
  C3; the re-review's N3, below, supersedes this.)

## Re-review: what was done

- **N3** applied as worded: change 1 and the ledger quote draft A's C3 as it reads after draft A's re-review
  (`:125-128`; the amendment's (5), `:235-238`). The citations of draft A move with it: §5 is `:174-178`, its
  `macos-latest` is `:174`, and the `wincred` line is `:192-193`. Reading the new words against the three comparisons
  found one gap, now said in change 1: C3 names notes, config files, journal or ledger lines and generated JSON, but
  not generated markdown under `state/`, which two of the comparisons check. Whether C3 should name it is draft A's.
- Nothing else changed. Roles were already on the 2026-12-01 map. The questions section is new, and last.

## Questions that are Quinn's

None of this plan's own. It waits on draft A's signature, and the questions about draft A are draft A's. *(Changed 2026-12-02: it no longer waits on the signature; see the status block.)*
