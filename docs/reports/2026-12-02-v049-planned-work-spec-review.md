FAIL

# Review: v0.4.9 spec, "the Calendar and Home: planned work" (round 1 of 2)

- Document: `docs/specs/2026-12-02-calendar-planned-work-design.md` (untracked, worktree `v049-spec`, cut from origin/main `98d918b9`).
- Mode: spec review, round 1. No code diff was reviewed. Branch code (v0.4.3, v0.4.4, v0.4.6, v0.4.7, v0.4.8) was not read. Those lanes were checked against their plans on main, as the spec cites them.
- Verdict: **FAIL.** The design is sound. It applies rulings 32, 35 and 45 as given, and it keeps every engine invariant I could test against the code. But five Important findings need a revision before the plan is written. Three are about execution order, file collisions and one undecided behaviour. One is a model steer that contradicts the role map. There is no Critical finding. Eleven findings are Minor.

## What holds (checked, no finding)

- **Only a student's act writes `planned`, and a named test fails if an agent writes it.** Today nothing restricts which field an agent may set. `write_literals` has no per-field list (`write.rs:284-445`), and judge-once only guards the judged fields (`:322-350`). D2's gate is therefore a real addition. Test 5, `no_agent_can_set_planned`, and test 6 fail if an `agent:` or `system:` actor writes the field. Test 9 runs a whole slot and fails if any step writes it. Test 10 refuses a pulled record from an agent. The sync exception is narrow: sync's context is built only inside `sync.rs` (`:1153`, `:2582`), and `apply` asserts it (`:1764`).
- **Journal first, one line, one emitter.** `to_literal` sends a mapping to `yamlemit::safe_dump_flow` (`write.rs:225-242`), which sorts keys (`yamlemit.rs:198-200`). Any `:` forces quoting (`:742`). The journal is written first (`write.rs:396-399`) and the note second (`:400-403`). A no-op writes nothing (`:317`). Sync's apply re-emits a pulled value through the same `to_literal` (`sync.rs:2052`), so desktop B's line comes out byte-equal to A's, as test 34 claims.
- **`rank` stays deterministic and calls no model.** D4 reads notes and the day only. With no block in effect, the fitting is today's (`ranking.rs:331-404`). The golden test `ranking.rs:446-461` is unedited.
- **References.** No file under `engine/tests/fixtures/**` contains `planned` (grep). The three oracle tests (`surface_oracle.rs:38-40`) pin `--today` and a strict `--now` (`:16-17`, `:22`), so neither D11 nor D12 reaches them. The golden harness pins `--today`. Omit-when-empty is constraint 6's second form (roadmap `:529-534`). No reference is regenerated, and no task edits a Python-written reference.
- **Refusals live in the engine.** `plan_task` calls one engine function inside `mutate` (`commands.rs:185-200`), as `remove_lane_date_inner` does (`:340-345`). `mutate` already returns `{ok, error, state}` on a refusal.
- **Sync and the server.** The server checks a record's keys, `op` and `actor` only (`sync_rows.ts:57-93`). Its `keep` column keeps every non-agent `set` (`20260912000300_sync_plaintext.sql:65-70`). No field list exists to update. `config/` is not a note folder (`ids.rs:23-24`), so D10's time-zone reading holds.
- **Unchanged contracts.** No new `op`, `via` or actor (`journal.rs:30`, `:34`). No card kind is added. `AMENDABLE_FIELDS` (`approvals.rs:43-53`) and `EDITABLE` (`commands.rs:149`) do not include `planned`, and test 3 and test 29 pin both. Nothing new reaches `commitments/`, `state/calendar-series.json` or the two tripwires (`commitments.rs:6103`, `:6114`).
- **Rulings and questions.** Ruling 45 is quoted whole and matches roadmap `:201-205`. Q1 is legitimate: the roadmap itself marks the reading "for the Calendar spec to confirm with Quinn" (`:202-205`, `:1443-1445`). Q2 and Q3 are the roadmap's two open questions (`:1462-1467`). Q4 confirms the planner's resize reading (`:1482-1486`). Q5 and Q6 are product questions. Q7 is a rule change, and only Quinn can make one. None re-asks ruling 32, 35 or 45.
- **Steer of 2026-12-02.** Nothing waits on accounts. No terms, privacy or wording edit. §11 is headed "Before the pilot" and blocks no build. Tags, the CLAUDE.md line and production are marked as Quinn's.
- **v0.4.8 agreement on names.** `calendar_writes_only_through_its_commands` (v0.4.8 plan `:181-185`), U-1's four files (`:320`), E-4b's span id (`:252`) and the console count of 73 (`ui_shell.rs:300`) all match. The ban list D9 lifts is exactly the one on main (`ui_calendar.rs:131`, `:140`).
- **Roles.** Every task in the table matches the dispatch's map: `implementer` at medium, `test-writer` and `console-ui` at high, `contract-engineer` at xhigh, `docs-keeper` on Sonnet high. The table itself is not the issue. The paragraph above it is (I1).

### Citations spot-checked (44; accurate unless a finding says otherwise)

`write.rs` `:101-114`, `:225-242`, `:284`, `:317`, `:353-360`, `:396-403`, `:427`, `:463`. `provenance.rs` `:52-59`, `:82-84`, `:304`. `journal.rs` `:30`, `:34`, `:141-143`, `:184`. `sync.rs` `:197`, `:848-877`, `:984`, `:1786`, `:1089`, `:1925`, `:2036`, `:2046`, `:2052`, `:2055`, `:2069` (cited as `:2062-2072`). `models.rs:164-180`, `:214-218`. `ranking.rs:20`, `:331-404`, `:340`, `:446-461`. `surface.rs` `:232`, `:258`, `:742`, `:747`, `:1102-1127`, `:1191-1208`, `:1286`, `:1891`, `:1901`, `:2406`, `:2439`, `:2547`, `:3782`. `cli.rs` `:95`, `:109-111`, `:122-130`, `:155-157`, `:340`, `:436-437`, `:460`, `:636`, `:641`, `:1632-1649`. `main.rs` `:30`, `:60`, `:63`, `:497`. `weekcal.rs:28-37`, `:400-403`. `commitments.rs` `:67`, `:109-133`, `:3651`, `:5498-5512`. `commands.rs` `:19-25`, `:149`, `:161-165`, `:182-200`. `week.rs:122-133`. `kit.js:107-126`, `:208-230`. `home_aside.js:156-214`. `router.js:24-25`, `:52`. `calendar.js:221-232`, `:378-385`. `calendar_data.js:88-94`. `HANDOFF.md:304` (H-24's two follow-ups are in the D1 row). Roadmap `:150-151`, `:161-165`, `:201-205`, `:529-534`, `:614`, `:1437-1499`. v0.4.8 plan `:96-98`, `:181-185`, `:252`, `:285`, `:296-298`, `:302-308`, `:316-317`, `:320`. v0.4.8 spec `:470-471`, `:953-958`. v0.4.7 plan `:280`. `CLAUDE.md:122`, `:128-136`, `:155`. Wrong or loose: `approvals.rs:30`, `cli.rs:1479` and `cli.rs:1761` (M6).

## Important

### I1. "Fable, this week" sends delegated work to Fable, against the role map

- **Where:** §9, the paragraph "Fable, this week" and its four bullets.
- **Conflicts with:**
  - The dispatch's role map: "Nothing delegated runs on Fable"; `planner` is Opus 5.5 at xhigh and `reviewer` is Opus 5.5 at high.
  - `CLAUDE.md:122` ("The main session is the only Fable agent") and `:155` ("Fable for any delegated agent, [is] Quinn's call").
  - The previous Calendar review, which passed v0.4.8 partly because "No delegated task runs on Fable" (`docs/reports/2026-12-02-v048-calendar-own-things-spec-review.md`, "Roles").
- **Problem:** the quote "Use more fable for the rest of this week" (Quinn, 2026-12-03) appears nowhere in the repository: not in `HANDOFF.md`, `docs/reports/`, `docs/plans/` or `.claude/` (grep). The spec builds a dispatch rule on that quote, "through Sunday 2026-12-06, the main session may dispatch an agent on Fable 5.2". It then names the plan, both reviews, G-1, G-2, their `contract-reviewer` reads, F-1 and `debugger` as Fable candidates. A spec outlives a four-day window. The plan's own dispatch lines are where models are chosen.
- **Failure scenario:** the planner writes the plan on Monday 2026-12-07 from this spec. The plan copies "G-1 … on Fable", which the reader can no longer date. A contract-list diff is then made on a model the role map forbids. Or the controller enforces the dispatch map, and the spec and the dispatch disagree in writing.
- **Fix:** delete the paragraph and its bullets from §9 and keep the table. If Quinn did say it, record the quote, its date and its source in `HANDOFF.md` or the release's progress file, where a time-limited steer belongs, and let the main session apply it when dispatching. The spec should say only "models: the table; any exception is the main session's, on Quinn's word".

### I2. The landing order leaves out four shared files, one of them on the contract list

- **Where:** header, "The landing order this spec assumes"; §9, "Files that force an order" and the waves table.
- **Conflicts with:**
  - **`engine/src/sync.rs` (contract list).** v0.4.8's C-1 edits it (its test module, v0.4.8 plan `:291`, `:313`, `:331`), and C-1 "starts today" (`:289-292`). This spec's G-2 edits the same file in wave 2, "buildable before v0.4.8 merges", and names no order against C-1.
  - **`engine/src/cli.rs`.** v0.4.3's T8 adds "one call in `rank`", and v0.4.6's C5 (`:937`, `:1127`) and C6 (`:625-633`) edit it (v0.4.8 plan `:315`). v0.4.8's E-2 and E-3 add `commitments_add` and `commitments_skip` there (`:249`, `:297`). This spec's H-1 edits `:436-437` in wave 1 and F-2 edits `:636-641`, which sits right after C6's `:625-633` and inside the function T8 edits.
  - **`engine/src/main.rs`.** v0.4.8's E-2 and E-3 edit it (`:297`), and so do H-1 and N-2.
  - **`app/src/commands.rs` and `app/tests/commands.rs`.** v0.4.8's A-1 (`:149`, `:213-233`), v0.4.3's T15 and T12, v0.4.4's T10b and v0.4.6's C13 all edit them (v0.4.8 plan `:318`). B-1 edits both.
  - `engine/src/lib.rs`: v0.4.4's T0, v0.4.6's C0 and v0.4.7's T2 each add a `mod` line (v0.4.7 plan `:281`). N-1 adds one too. This is a one-line rebase.
- **Failure scenario:** G-2 is dispatched in wave 2 while v0.4.8's C-1 is under review. Two lanes then edit one contract-list file at once, and neither `contract-reviewer` read covers the merged result. Separately, F-2 is written against today's `cli.rs:636-641` and then hits T8's and C6's hunks in `rank` with no stated resolution. That is the exact place where `today.md`'s Recommended list is made.
- **Fix:** add the four files to the header list and to "Files that force an order", in the form v0.4.8's plan uses (`:310-320`). For each file, name the tasks of each other lane and say whether it is a rebase or a dependency. For `sync.rs`, say that G-2 rebases on C-1 whichever lands first, and that `contract-reviewer` reads the merged file.

### I3. S-1 needs W-2's soft spans for `over`, but is scheduled before v0.4.8

- **Where:** §9, S-1 (wave 3, "Does not need v0.4.8"), "What can be built before v0.4.8 merges: … S-1 in full"; D6's row key `over`; §7, test 24 ("`over` names the soft overlaps").
- **Conflicts with:** D3's own premise. "A commitment span carries no level today" (`weekcal.rs:28-37`). `Commitments::spans` returns hard and soft notes together with nothing to tell them apart (`commitments.rs:109-133`). The level is added by W-2, which comes after v0.4.8's E-4b (wave 4). A meeting the student said No to is not busy until E-4b.
- **Failure scenario:** S-1 is built in wave 3 as written. It cannot tell a soft span from a hard one, so either test 24 is red or `over` is computed from every span. In the second case, a block that sits on a skipped meeting, or that is refused at write time for a hard overlap, still lists the commitment as "overlaps". The read model is then frozen in that form until W-2 lands and S-1 is reopened. `surface.rs` is a file with a queue, so reopening it means a second trip behind v0.4.3, v0.4.6, v0.4.7 and v0.4.12.
- **Fix:** take one of two routes. (a) Split S-1: S-1a is the region without `over`, in wave 3. S-1b adds `over` after W-2 and in its turn on `surface.rs`. (b) Move S-1 to after W-2 and remove it from "built in full before v0.4.8". Say which one, and correct the waves and §9's "What can be built" line to match.

### I4. No decision says where Home shows a planned block

- **Where:** §1 items 8 and 10; D6 ("Home … must show a block the student has just added from Home"); §9, K-2; §7, test 32.
- **Conflicts with:** Home's day schedule draws only `class` and `busy` blocks (`home_aside.js:156-158`, `:178-182`), and D6 adds no new kind to `the_day.blocks`. K-2's scope covers "Add to today", "Add to calendar", "Suggested" and Undo. No item draws the `planned` region on Home, and test 32 does not pin it.
- **Failure scenario:** the student presses "Add to today" on Home. The take disappears from Free time, the free window shrinks and "N free" drops. But nothing on Home shows the block or its time. The schedule has a gap where the block is. The student cannot tell from Home when Knowlu put the work, which breaks §1 item 8 ("The block appears") and D6's own reason for carrying the region on every view. The live proof, step 7, checks the block "on the Calendar", so it would pass anyway.
- **Fix:** decide what Home draws. The likely answer is that the schedule lists today's planned blocks from `S.planned`, beside classes and busy blocks, with the shared check. Then add that to K-2 and pin it in test 32. If the decision is that Home shows nothing beyond the toast, say so in D8, and say what "The block appears" means.

### I5. D8's engine pick is not exact enough to build without a second design pass

- **Where:** D8 rules 1-4, "A drag from the Calendar's Due lane"; §7, tests 21 and 23; §5, `open_hours`.
- **Conflicts with:** the brief's bar ("every decision is exact enough to build"). Also `designate_today_explained`, where must-do work reserves block space front to back before any take is placed (`ranking.rs:342-349`), and takes record only hours and a block index, with no offset (`:384-392`).
- **Four open points, each of which changes bytes in `planned`:**
  1. **Rule 2's start.** "Inside that take's window, after the takes listed before it" does not say whether to count from the window's start or from now (rule 1). It also does not say whether the must-do hours already consumed in that window come first. *Scenario:* window 13:00-17:00, now 14:10, one earlier take of 1.5 h, and a must-do that consumed 1 h of the same window. The candidates are 14:30, 15:30, 15:45 and 16:30. Two implementers pick two of them, and test 21, written first by `test-writer`, pins a third.
  2. **Rounding.** "Rounded to 5 minutes" names no mode. A take of `round2` hours such as 1.29 h (77.4 min) gives 75 rounding to nearest and 80 rounding up. The rule also does not say whether a `now` that falls exactly on a quarter hour stays put.
  3. **Due-lane drop.** "Clipped to the window's end" assumes the drop landed in a free window. The spec allows a drop over a soft commitment (D3), outside the planning-day window, or on a later day. In each of those cases there is no window, or no defined way to find one. It is also unsaid what happens when clipping to a hard commitment leaves less than 15 minutes: refuse (with which §4 line?) or start somewhere else.
  4. **`open_hours`.** "Falls by the hours the cut took out" does not say whether a leftover piece dropped for being under the calendar minimum (`weekcal.rs:400-403`) counts as taken out.
- **Fix:** write each rule as arithmetic: the window's effective start as `max(window start + must-do consumed + earlier takes, now rounded up to :00/:15/:30/:45, a time already on a quarter staying)`; rounding to the nearest 5 minutes with halves rounded up (or whichever is chosen); for a drop outside a free window, the length is `min(rules 3-4 length, time to the next hard commitment, time to midnight)`; under 15 minutes is refused with a named §4 row; and dropped leftovers count, or do not. Add one worked example per rule to test 21 and test 23.

## Minor

### M1. N-1 both waits for no answer and waits for Q5
§9, "What waits for Quinn's word". The rule list says "G-1, G-2, N-1, H-1 and F-1 … wait for no answer", and the next bullet says "Q5 before N-1 merges". *Scenario:* the integrator merges N-1 on green CI because of the first sentence, then Quinn answers "several" to Q5 and the field's bytes change after merge. *Fix:* drop N-1 from the first sentence.

### M2. The exit for a write failure is open, and §6 item 10 contradicts it
§4 leaves "a write failure … the plan cites the exit" `unverified`. §6 item 10 says "It exits 0 or 2, and on 2 it has written nothing". `write_literals` appends the journal record before the surgery (`write.rs:396-403`). *Scenario:* the journal append succeeds and the note write fails because the file is locked by an editor. One record now exists, and the exit is neither 0 nor "2, nothing written". *Fix:* decide that an I/O failure exits 1 as `RunError::Io` does (`cli.rs:95-96`), with the `write` error's line. Reword §6 item 10 to "0, 1 on an I/O failure, or 2 with nothing written". Add the row to §4's table.

### M3. D2's "every `planned` record" rule leaves out two record sources
D2, "So the rule, stated exactly". (a) After a two-desktop conflict (D10, test 34), the losing value is kept as an `op: supersede` record under `system:reconcile` (`sync.rs:646-648`, `:2055-2061`). That record carries `field: planned`, so it is neither the student's nor sync's echo. (b) `write::reassert` (`write.rs:548-575`) appends a `set` record under the caller's actor and has no gate. Today its only caller is approvals, with the deck's human context (`approvals.rs:1510`). *Scenario:* someone later turns the rule into a whole-journal assertion. It fails on test 34's own vault. *Fix:* state the rule as "every `set` or `create` record that names `planned`", name `supersede` as allowed, and either gate `reassert` the same way or say why it needs no gate.

### M4. The gate's boundary is not named: raw surgery sits below it
D2, "Why a gate". `ingest::update_frontmatter_fields` is `pub` (`ingest.rs:118`). Today it is called outside `write.rs` by `passes::verify_tail` (`passes.rs:234`) and `ids::ensure_ids` (`ids.rs:160`). *Scenario:* a later agent module calls it with `("planned", …)`. No gate runs and no record is written. Test 9 notices only if that module runs in a slot on test 9's vault. *Fix:* say in D2 that the gate covers `write_literals` and `create`, and that raw surgery is held by CLAUDE.md's "every note write goes through `write`". Extend test 8's scan so it fails if a new non-test caller of `update_frontmatter_fields` appears outside the three present ones.

### M5. Refusal 5 relaxes the roadmap's "before now" without saying so
D3 refusal 5 allows a block that began before now and ends later. The roadmap says "A placement over a hard commitment, or before now, is refused by the engine" (`:1480`). The relaxation is reasonable ("I am doing this now"). But the spec presents it as decided, not as a change to the roadmap. *Fix:* add it to §12's "Not asked, decided here, and yours to overturn".

### M6. Test 5's and test 6's actor citations, and "every agent actor"
D2 says test 5 runs "for every agent actor the crate names". Test 5 names four. A grep finds about twenty distinct `agent:` literals in non-test code, among them `agent:knowlu.mail`, `agent:knowlu.registrar`, `agent:events`, `agent:rank` and `agent:ingest.blackboard`. `approvals.rs:30` is a doc comment; the context is built at `:36`. For test 6, `cli.rs:1479` and `:1761` are inside the test module (`#[cfg(test)]` at `:1259`), and `system:expiry`'s real writer is `info.rs:209`. *Fix:* reword D2 to "the four the crate writes tasks as, plus a made-up one (the gate is a prefix test)", and correct the three citations.

### M7. Test 8's literal ban fails on main as written
Test 8 says "the literal `agent:knowlu.sync` appears in no non-test code" outside `sync.rs`. But `approvals.rs:1472` holds it in a doc comment, in non-test code. *Scenario:* `contract-engineer` writes the scan as specified, and it is red before any change. *Fix:* say that comments are skipped, or ban only the constant inside `WriteContext {`, `WriteContext::new(` and `with_actor(`.

### M8. The sync exception's owner is unclear between G-1 and G-2
D2 puts the exception in `write.rs`'s gate ("The exception names the constant"). But §9 gives "D2's exception" to G-2, whose files are `sync.rs` and `sync_contract.rs`, and the contract-list table says G-2 changes "the exception's name" in `sync.rs`. *Scenario:* G-1 ships a gate with no exception, as its tests 5-6 allow. G-2 then has to edit `write.rs`, a contract-list file that is not in its task. *Fix:* give the exception and test 7 to G-1. G-2 keeps the pull check, test 8, test 10 and test 34.

### M9. `over` has no order
D6's row, §4's printed `over` and test 24 say what `over` holds but not in what order. *Scenario:* a block overlaps two soft commitments. `revision` (`surface.rs:2547`) and the oracle-style comparisons then depend on how the commitments were iterated. *Fix:* order `over` by the commitment's start, then title.

### M10. "Remove from calendar" on a done block is refused
D9's side panel offers "Remove from calendar" on every planned block. D7 draws a done task's block for seven days. Refusal 3 refuses any request, a clear included, on a task that is not active. *Scenario:* the student checks off a block, then opens it and presses Remove. The engine answers "is done" and the block stays. *Fix:* either allow a clear on a done task (it is the student removing their own line, and no reader counts it) or hide Remove on a done block. Pin whichever is chosen in test 16 or test 31.

### M11. Test 27 cannot control the machine's zone as placed
Test 27 sits in `cli.rs` and needs "the vault's zone a day ahead of the machine's". `TimeZone::system()` is read for the whole process (`cli.rs:437`), and changing it inside a unit test races every other test. *Fix:* give `rank`'s run a seam that takes the default day from `now` (the D11 fix), and test that seam. Or run the binary as a child with its own `TZ` and two zones 26 hours apart (for example `Etc/GMT+12` and `Pacific/Kiritimati`), so the dates always differ. Whether jiff reads `TZ` on Windows is `unverified`, so the plan must confirm it before choosing the second route.

## For the plan (no finding, carried)

- §10's fourteen `unverified` items are each given a check. Items 3, 7 and 14 are the ones a task can stall on. The plan should place each check before the task that needs it.
- The in-process race between `plan_task` and a slot's `sync` child is the same known gap as v0.4.8 §10 item 10. `verify_tail` (`passes.rs:184-244`) re-applies a journaled write that lost the race. The plan should cite that recovery when it carries the gap forward.
