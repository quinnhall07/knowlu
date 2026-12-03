PASS

# Re-review: v0.4.9 spec, "the Calendar and Home: planned work" (round 2 of 2)

- Document: `docs/specs/2026-12-02-calendar-planned-work-design.md` (untracked, worktree `v049-spec`, cut from origin/main `98d918b9`).
- Mode: spec review, round 2, the last. No code diff was reviewed. The lanes on branches (v0.4.3, v0.4.4, v0.4.6, v0.4.7, v0.4.8) were checked against their specs and plans on main, as the spec cites them.
- Round 1: `docs/reports/2026-12-02-v049-planned-work-spec-review.md` (FAIL, 5 Important, 11 Minor).
- Verdict: **PASS.** All sixteen round-1 findings are closed, and the fixes broke nothing I could test against the code. Round 2 found no Critical or Important finding. Six Minor findings follow. Four are execution details the plan can fix without a design pass. Two are small product choices, and they go to Quinn below. The spec's own seven questions (§12) stand as written.

## Round-1 findings: all closed

| Finding | Closed by | Checked |
|---|---|---|
| I1, the Fable paragraph | §9 `:1065-1067`: "Models: the table; any exception is the main session's, on Quinn's word". The word "Fable" now appears only in §13. | Every row of the task table matches the dispatch's map and `CLAUDE.md:128-136`. No delegated task runs on Fable. |
| I2, the four shared files | Header `:44-64`. §9's "Files other releases change" table, `:1128-1144`. | `sync.rs` with C-1 (v0.4.8 plan `:290-291`, `:313`, `:331`). `cli.rs` with T8, C5, C6, E-2 and E-3 (`:249`, `:297`, `:315`). `main.rs` (`:297`). `commands.rs` (`:318-319`). `lib.rs` (v0.4.7 plan `:281`; `lib.rs:61`, `:88`). Each is named as a rebase, and `contract-reviewer` reads the merged `sync.rs`. No other lane edits `write.rs`, `provenance.rs` or `ranking.rs` (grep of the 12-01 and 12-02 plans). |
| I3, S-1 before W-2 | Route (b): S-1 goes to wave 4, after W-2 (`:1077`, `:1100`, `:1105-1108`). "Built in full" no longer lists it (`:1118`). | `Commitments::spans` has no level on main (`commitments.rs:109-133`). v0.4.8's E-4b adds only `id` (v0.4.8 plan `:252`), so W-2 is the one that adds the level, and S-1 waits for it. |
| I4, where Home shows a block | D8 `:460-466`; §1 item 8; K-2; test 32; live proof step 7; §12. | Home filters `the_day.blocks` by kind (`home_aside.js:158`, `:181`, `:211`), so a separate `planned` region drawn beside them is the right route. |
| I5, D8 not exact | D8 rules 1-5 and the Due-lane clip, written as arithmetic with worked examples (`:414-459`). D4 rule 5 (`:280-285`). | I recomputed every worked example. Rule 2: 15:30 for 90 min, 16:45 for 15 min, then rule 3 at 17:00. Rule 3: 09:00 for 50 min, 15:00 for 90 min. Due lane: 60 min, refused, 30 min, 90 min. `len(1.29)` = 75, `len(0.10)` = 15. All match the stated rules. `W.hours − block_before` is the hours spent in `W` before the take (`ranking.rs:363`, `:389-395`). Rounding to whole minutes first absorbs float noise. |
| M1 | `:1167-1168` no longer lists N-1. | ✓ |
| M2 | Exit-1 row in §4 (`:683`, `:688-693`); §6 item 10; §10 item 5. | `RunError::Io` is exit 1 (`cli.rs:95-96`). `verify_tail` runs at `cli.rs:469`. |
| M3 | D2 `:194-201`; `reassert` is gated (`:170-173`); the pull check covers `create`. | `reassert` calls only `human_gate` (`write.rs:556`). Its one caller is `approvals.rs:1510`. The supersede actor is `reconcile.rs:155`, and the push filter is `sync.rs:654`. |
| M4 | D2 `:209-214`; test 8's second bullet. | The three callers: `write.rs:402`, `passes.rs:234`, `ids.rs:160`. |
| M5 | §12 `:1273-1276`. | ✓ |
| M6 | Tests 5 and 6 (`:863-882`). | All thirteen `agent:` constants are where cited. `system:migration` is written only in test code: `cli.rs:1761` is under `#[cfg(test)]` (`:1259`), and `registrar/apply_support.rs` is test-only. |
| M7 | Test 8 scans only actor arguments (`:886-889`). | `approvals.rs:1472` is a doc comment and is no longer a hit. |
| M8 | G-1 owns the exception and test 7 (`:1071`). G-2 owns tests 8, 10 and 34 (`:1072`, `:1152`). | ✓ |
| M9 | `over` is ordered by start, then title (D6, §4, §5, test 24). | ✓ |
| M10 | D7 `:389-394`: a done block offers only its check. Pinned in test 31. | ✓ |
| M11 | D11's `wall_at` seam and test 27. The machine's zone is never changed. | `local_now` is at `cli.rs:155`, and `TimeZone::system()` is used only at `:437`. |

## What holds in round 2 (checked, no finding)

- **Exact enough to build.** The bytes, the grammar (strict shape, then parse), the five request shapes, the twelve exit-2 rows, the exit-1 row and the refusal order (D3 1-6) are all given. Each is mapped to a test.
- **Only the student writes `planned`.** The gate in `write_literals`, `create` and `reassert` lets the field through for a human token only, and for `sync::ACTOR` by name. `human_gate` already refuses any other human-looking actor (`write.rs:101-114`). The pull check sits beside `record_is_foreign_actor` on both pull paths (`sync.rs:984-995`, `:1786-1802`). Tests 5, 6, 9 and 10 fail if an agent or `system:` actor writes the field.
- **`rank` is deterministic and calls no model.** D4 reads notes and the day only. The fitting's variant leaves `designate_today_explained` and its golden test unedited. `plan_parts` (`commitments.rs:5498-5512`) is wired as the third caller.
- **References.** No fixture holds `planned`. The region is omitted when empty, and the oracle's recipe pins `--today` and a strict `--now`. Nothing is regenerated, and no Python-written reference is touched.
- **Sync and two desktops are decided.** No card. The later write wins, and the loser is kept as a local supersede record (`sync.rs:645-654`). Zone reading is per vault. No `cloud/` change.
- **v0.4.8 agreement.** Names, files and order match v0.4.8's plan: U-1, E-4b, C-1, P1's single lane PR, the renamed pin, and the console count of 73 (`ui_shell.rs:300`).
- **Quinn's word.** Rulings 32, 35 and 45 are applied as given, and none is re-asked. Q1-Q4 are the roadmap's own open readings (roadmap `:1443-1445`, `:1462-1467`, `:1482-1486`). Q5 and Q6 are product questions, and Q7 is a rule change. §11 is headed "Before the pilot" and blocks no build. The tag and the CLAUDE.md line wait for Quinn.

### Citations spot-checked this round (60+; accurate unless a finding says otherwise)

- **`sync.rs`:** `:197`, `:538-542`, `:640-656`, `:984-995`, `:1089`, `:1786-1802`, `:1895`, `:1925`, `:2030-2072`, `:2234`, `:2347-2351`.
- **Other engine files:**
  - `reconcile.rs`: `:147-163`.
  - `write.rs`: `:101-114`, `:400-403`, `:463`, `:548-558`.
  - `ingest.rs`: `:109-112`, `:118`.
  - `passes.rs`: `:234`, `:264`, `:383`.
  - `ids.rs`: `:160`.
  - `cli.rs`: `:95-96`, `:155`, `:423`, `:436-437`, `:451`, `:460`, `:469`, `:1259`, `:1627-1652`, `:1773-1780`.
  - `main.rs`: `:493-503`.
  - `commitments.rs`: `:109-133`, `:2863`, `:3899`, `:5498-5512`.
  - Agent constants: `completion.rs:50`, `coursework.rs:1025`, `enrich.rs:53`, `:542`, `:995`, `:1147`, `eventledger.rs:132`, `events.rs:363`, `grades.rs:333`, `mail.rs:44`, `registrar.rs:39`, `info.rs:209`, `:216`.
  - `ranking.rs`: `:284-296`, `:299-308`, `:340-404`.
  - `surface.rs`: `:232`, `:258`, `:1102-1127`, `:1191-1208`, `:1280-1286`.
  - `weekcal.rs`: `:28-37`, `:398-403`, `:461-463`.
  - `provenance.rs`: `:52-59`, `:82-84`.
  - `approvals.rs`: `:36`, `:43-53`, `:1472`, `:1510`.
  - `journal.rs`: `:141-143`, `:184`.
- **App:**
  - Rust: `commands.rs:149`, `:182-200`; `week.rs:41-49`.
  - Scripts: `home_aside.js:156-214`; `kit.js:59-62`, `:208-233`; `week.js:138-143`; `calendar.js:2`, `:7`, `:187-195`.
  - Tests: `ui_shell.rs:237-245`, `:300`; `ui_calendar.rs:119-145`.
- **Docs:**
  - v0.4.8 plan: `:148-155`, `:174-178`, `:249`, `:252`, `:285`, `:289-298`, `:302-321`, `:331`.
  - v0.4.8 spec: `:402`, `:953-958`.
  - v0.4.7 plan: `:278-283`.
  - Roadmap: `:617`, `:1437-1499`, `:2048`.
  - `HANDOFF.md`: `:23-30`, `:304`.
  - `site/privacy.html`: `:52`, `:79-80`.
  - `docs/surface/anatomy.md`: §3.7 at `:214`, §3.17.
  - `docs/reference/engine-commands.md`: `:15`, `:130-135`.
  - `CLAUDE.md`: `:120-136`, `:155`.
- **Loose but harmless:** v0.4.8 plan `:285` is a wave row, not E-4b's content (`:252` and `:317` carry it).

## Minor

### R2-M1. N-2's pick needs S-1's cut, but the waves do not order N-2 after S-1
- **Where:** §9, wave 4 (`:1100`), where N-2 "needs N-1, F-1 and H-1". §4, "Reads": "what `surface` loads to fit today (`surface.rs:232-267`)". D8 rule 1: "the fitting is D4's … the same one the page shows".
- **Conflicts with:** `load_at` builds the takes at `surface.rs:258`. S-1 is the task that makes `load_at` pass the placed blocks. D4's "Where it is wired" names three callers that pass the blocks, and `planned.rs` is not one of them.
- **Failure scenario:** N-2 is reviewed and merges before S-1, which wave 4 allows. Test 21 and test 22 then run on a vault that already has a block today. Either they pin values from the uncut fitting, and those flip when S-1 lands, or N-2 copies the cut into `planned.rs`. That makes a fourth place where today's fitting is computed, and test 20 does not cover it.
- **Fix (for the plan):** N-2 merges after S-1. The other route is to name `planned.rs` as a fourth caller of F-1's variant and add it to test 20. Prefer the first, because N-2 already calls `load_at`.

### R2-M2. Test 34's conflict line is printed on one desktop only, and the test does not say which
- **Where:** D10 `:514-517`; test 34 ("the run says 'both machines set `planned`…'").
- **Conflicts with:** `sync.rs:2039-2047` pushes the warning only for a field in `resolution.apply`. `reconcile::resolve` puts a conflicted field there only when the local write wins (`reconcile.rs:147-152`).
- **Failure scenario:** `contract-engineer` sets the field on A, then later on B, and asserts the line in A's run. A's own write is the earlier one, so A's run prints nothing and the test is red, though the engine is right.
- **Fix (for the plan):** test 34 states that the run of the desktop whose own write is later prints the line, and that the other desktop's run takes the winning value without one.

### R2-M3. "Says which commitment it overlaps" has no page test
- **Where:** §1 item 6; D3 "Allowed, and said"; tests 31 and 32; live proof §8.
- **Conflicts with:** `VISION.md:36-39` (a soft commitment "may be [overlapped] and says so"). The engine half is pinned by tests 14, 23 and 24. No page test checks that the Calendar or Home draws a row's `over`, and no live-proof step places a block over a soft commitment.
- **Failure scenario:** K-1 draws the block and drops `over`, and every test is green. The student places study time over their soft club meeting, and nothing on the page says so.
- **Fix (for the plan):** test 31 (and test 32 for Home's schedule) pins that a row with `over` shows its titles, and that a row without it shows nothing extra.

### R2-M4. Test 33 has no file, and both K-1 and K-2 claim it
- **Where:** §7 test 33; §9, K-1 and K-2 (both list "33").
- **Failure scenario:** two `console-ui` tasks run in parallel (K-2 is "not after K-1") and each writes `undo_sends_the_value_before`. The result is either two tests with one name in two files, or each task assumes the other covered Home's "Add to today" Undo and neither does.
- **Fix (for the plan):** split test 33 as test 30 is split. Move, resize and clear go in `ui_calendar.rs` (K-1). "Add to today" and "Add to calendar" go in `ui_home.rs` or `ui_home_aside.rs` (K-2).

### R2-M5. D-1's doc files are not in "Files other releases change"
- **Where:** §5 "Docs" (`:785-786`: "a new section after its §3.17"); §9 D-1.
- **Conflicts with:** v0.4.3's T17 also edits `docs/surface/anatomy.md`, and it adds "the new region" (v0.4.3 note, T17 row). It also edits `docs/reference/app.md` and `engine-commands.md`, and recounts the handler counts.
- **Failure scenario:** T17 lands first and adds `calendar_events` as §3.18. D-1 then adds `planned` as a second §3.18, or recounts handlers from a stale base.
- **Fix (for the plan):** add D-1's three docs and `HANDOFF.md` to the table as a rebase. Write "after the last region section on `main`", not "after §3.17".

### R2-M6. Two behaviours the spec leaves implicit (decisions, below)
- **(a) "Add to today" on a task that already has a block on a later day.** D8 says the button is "absent on a task already planned today". D4 rule 4 removes a task planned later from Recommended, but a must-do row in Do today still carries the button. With one block per task (D1, Q5), pressing it moves the later block to today. *Scenario:* the student planned a problem set for Thursday at 14:00. It turns must-do and shows in Do today. They press "Add to today", and Thursday's block is gone. Only the toast's Undo says so.
- **(b) "A keyboard user can do everything"** (D9 `:494`). That covers a planned block, through the side panel. It does not cover placing a Due-lane task at a chosen day and time: the only pointer-free placements are today (Home) and a suggestion's window. *Scenario:* a keyboard user cannot put Friday's task on Wednesday at 15:00.

## For Quinn

These are product decisions. Each has a recommendation, and none blocks a build before K-1 and K-2. The spec's Q1-Q7 (§12) are still Quinn's as written. The four Minor findings R2-M1 to R2-M5 (less M6) are execution details, and the planner fixes them in the plan without asking.

1. **When a task already has a block on a later day, what does "Add to today" do?** *Recommend:* it stays and moves the block to today. The toast names the move, for example "Moved from Thu 14:00 · Undo". Pressing it is the student's act, and one block per task (Q5) means a second block cannot exist. Hiding the button would leave a must-do task with no one-press way onto today.
2. **Should a task in the Calendar's Due lane be placeable without a pointer?** *Recommend:* yes. Give a Due-lane row a "Plan…" control that opens the side panel with start and length fields. It sends the same request a drop sends (§4's first or second shape). The live proof can then place a Due-lane task through the DOM too. The other route is to narrow D9's sentence to "every planned block can be moved without a pointer".
