FAIL

# Amendment draft A, the Mac: re-review (round 2 of 2)

Document: `docs/specs/2026-12-01-amendment-draft-a-mac.md` (r2), worktree `draft-a`. Round 1:
`docs/reports/2026-12-01-draft-a-review.md`. Code read at `d550ea45`; crate sources at the `Cargo.lock` pins.
This is the last round. What is still open goes to Quinn as decisions, under "For Quinn".

The dispatch asked for a "Re-review" section appended to round 1's file. Reviews never write over an earlier
report, so this round is its own file, at the path the draft's §6 block already names (`...-draft-a-review-r2.md`).

## Re-review

### Round 1 findings

| ID | Status | Checked against |
|---|---|---|
| I1 | Closed | §6 (1) is the wording round 1 asked for and keeps "no web app and no mobile app, and nothing building toward either". §1 records that ruling 19 keeps the clause. |
| I2 | Closed | (3) to (6) are word for word the bold sentences of C1 to C4. "When the other lines change" names its lines. The Authority line names the draft by path, and both review slots are filled. Not applying the review's sample timing follows roadmap `:2434`, which puts the lines at v0.4.23. That is correct. |
| M1 | Closed | U5 matches `git ls-files --eol`: four `i/crlf` markdown references, four `i/none` JSON references. Each `surface-today-*.json` has exactly 1 CR and 1 LF. |
| M2 | Closed | C3 is now per file and gives the mixed-vault case. See N1 for a new problem with the first sentence's scope. |
| M3 | Closed | C4 covers sync only. Checked: `sync.rs:724`, `:746-748` (`read_text`, then a hash over that text), `:677` (`dumps_value`, no terminator), `write.rs:723-726` (`body_digest`), `sync.rs:1089-1095`, `:2342-2346`, `:1124-1127`, `:1555-1559` (the seed hashes raw bytes). The scope note cites `report.rs:201-216`, which is accurate. |
| M4 | Closed | §2 cites `9f593aa2` (PR #90) and the legal amendment's `:50`. |
| M5 | Closed | Searching `site/privacy.html` for Windows, Credential Manager, DPAPI or PC finds exactly `:60, :65, :66, :80, :84, :106, :217, :227`. `:244` already says "Windows and Mac". The pins are right: `site.rs:225` pins `:80`, and `:385-387` pins `:227`. |
| M6 | Closed | U6 quotes the cloud design `:681-683` and `:750-752`, and both quotes are verbatim. |
| M7 | Closed | §5 gives the plan to `planner`, the test to `contract-engineer` and the review to `contract-reviewer`, which matches roadmap `:1239-1240`. |
| M8 | Closed in substance | Q1 now recommends the roadmap's timing and cites `VISION.md:4`. The `:1509-1512` precedent was read and supports it. Q2 gives no date and cites ruling 47 (`:211-213`). The draft is still longer than a page. The author says why, and no decision is hidden by the length. |

### Cross-document changes asked of draft A

- **C3 against v0.4.3's D6 and v0.4.4's D4.2: closed for draft A.** (5) now separates "writes whole" from "a one-line
  edit made in place". It places a note write under the first sentence (`ingest.rs:118-125` reads through
  `read_text` and writes the whole file through `write_text`, `pystr.rs:84-98`), v0.4.4's Add under the same sentence,
  and F-23's times edit under the second. That matches v0.4.3's D6 (`v043-note`, `:192-198`). v0.4.4's D4.2 is
  consistent with the first sentence: an LF config on Windows comes back CRLF.
- **§5 against v0.4.4's D12 and Q2: closed.** The bullet is outside the block.

### Re-reading the changed sections against the code

These citations were checked and hold:
- `pystr.rs:20`, `:22-28`, `:84-98`; `ledger.rs:38-46`; `eventledger.rs:683-686`; `journal.rs:74-82`, `:230`, `:288`; and `scaffold.rs:727-730`.
- S7's `onboarding.rs:548`, `state.rs:285-288`, `main.rs:124` and `:129`, and `commands.rs:702-706`. The r2 note is right that `:705` only names the variable.
- C1's `webview_window.rs:1129-1140`, `app.rs:452-455`, `wry .../wkwebview/mod.rs:221-243` and `tauri-utils config.rs:633`, `:691-692`.
- The cloud design `:30`, `:67`, `:100`, `:184-185`, `:444`, `:499`, `:554`, `:798`, `:1234`, `:1509-1512`.
- `VISION.md:4`, `:119`, `:150-152`, `:156-158`, `:185-187`.
- Roadmap `:87`, `:211-213`, `:512-514`, `:628`, `:1235-1240`, `:1257-1262`, `:2423-2425`, `:2434`.

The revision introduced one new problem.

**N1 (Important). C3 and §6 (5): the first sentence's "each vault file Knowlu writes whole" is false today for
generated `state/` files, yet C3 says "this is what the engine already does, so it needs no code".**
- `state/grades.json` is written whole as `format!("{}\n", dumps_value(..))` through `std::fs::write`
  (`engine/src/grades.rs:584`). So is `state/mail-resolve-held.json` (`engine/src/mail/held.rs:26`, `:76`). Both are
  LF on Windows.
- `state/calendar-series.json` and `state/plan.json` go through `write_state_file` (`engine/src/commitments.rs:2230-2234`,
  `:2224`, `:5383`), and `state/.journal-index.json` through `passes.rs:171`. Each is raw `fs::write` of bytes that
  `pystr::NEWLINE` never touches.
- Sync's rollback rewrites a file's earlier bytes exactly (`sync.rs:1303`). That is neither "the system's ending" nor
  "a one-line edit in place".
- `state/` is inside the vault folder (`app/src/scaffold.rs:734`). Round 1's M2 wording, "each file is written with...",
  had the same flaw. r2's "writes whole" makes the overreach explicit.

*Scenario:* Quinn signs (5) as worded. At v0.4.23, M-09's round-trip test is written from the signed words, as
"every file Knowlu writes whole is CRLF on Windows", and it fails on `state/grades.json`. Or a `contract-reviewer`
treats `grades.rs:584` as breaking the authority, and someone changes the bytes of a generated state file that no
rule needed changed.

*Fix,* a few words, applied at signing:
- (5): "Each note, config file and journal or ledger line Knowlu writes takes the line ending of the system that
  writes it: CRLF on Windows, LF on a Mac. A one-line edit made in place keeps that line's own ending and every
  other byte. Generated JSON under `state/` is written the same on both systems. The engine reads either, and the
  same text on either system is the same note."
- C3's evidence: cite `grades.rs:584` and `commitments.rs:2230-2234`.

**Cross-document note (Minor, not draft A's to change).** The other two documents still quote C3's r1 words and line
numbers:
- v0.4.3's D6 (`v043-note`, `:195-197`) quotes "Each vault file is written with the line ending of the system that
  writes it" at `:119-121` and `:216-217`. It is now `:119-121` with new words, and the block's (5) is at `:225-227`.
- v0.4.4's D4.2 (`v044-spec`, `:370-371`) quotes the same old words.
- v0.4.4's D12 (`:925`) cites draft A `:161-167` for §5, which is now `:163-176`.

*Scenario:* a reader of v0.4.3 or v0.4.4 checks a sentence that draft A no longer contains. *Fix:* each document
quotes the signed (5) once Quinn signs, with N1's wording if it is taken.

## Still open

- **N1** (Important): the scope of the first sentence of (5) and C3. This is Quinn's decision below.
- **Cross-document quotes** (Minor): v0.4.3's D6, v0.4.4's D4.2 and D12 re-quote draft A after signing.

## For Quinn

1. **(5)'s scope.** Recommend signing (5) with N1's wording: notes, config and journal or ledger lines take the
   system's ending, and generated `state/` JSON is the same on both systems. *Why:* that is what the engine does today
   (`grades.rs:584`, `commitments.rs:2234`), so the signed rule stays true with no code.
2. **C1 to C4.** Recommend signing all four, with C3 as in 1. *Why:* each is checked against the code or the pinned
   crates, and C4's gap does no harm (`sync.rs:1094-1095` hashes the read-back text).
3. **Question 1, when `VISION.md` and `CLAUDE.md` change.** Recommend v0.4.23, each line in the PR that makes it
   stale, as the draft says. *Why:* `VISION.md:4` says the file states what holds now, and until then the app is
   Windows-only. The markers point readers to the amendment meanwhile.
4. **Question 2, a Mac-only pilot applicant.** Recommend the draft's answer: the Mac build is not ready, and no date
   until the pace check after the sixth release. *Why:* ruling 14 sets no fixed date, and v0.4.23 is 23rd of 24.
