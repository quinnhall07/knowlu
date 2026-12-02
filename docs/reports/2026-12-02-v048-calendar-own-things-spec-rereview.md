PASS

# Re-review: v0.4.8 spec, "the Calendar: add your own things, fix a class's time" (round 2 of 2)

- Document: `docs/specs/2026-12-02-calendar-own-things-design.md` (untracked, worktree `v048-spec`, cut from origin/main `d3374b64`).
- Round 1: `docs/reports/2026-12-02-v048-calendar-own-things-spec-review.md`.
- Mode: spec review, round 2 (the last). No code diff was reviewed. Branch code was checked on `origin/feat/o3-long-onboarding` with `git show`.
- Verdict: **PASS, with five fixes the plan must carry.** All fourteen round-1 findings are closed. The revision itself introduced one Important finding (R2-1): it puts D2's rule into `--skip`'s check, but leaves D2 in a later task. There are four Minor findings. None of the five reopens a design decision. Each one changes how tasks are cut, or adds a test row or a sentence, so the planner fixes them in the plan's fidelity ledger. Quinn's decisions are the spec's own §12 questions (below).

## Round-1 findings: all closed

| Finding | Closed by | Checked |
|---|---|---|
| I1: the calendar's own event stays busy at the old hour | D2's third bullet drops timed events at a removed source's instance spans. D5 makes the instance span the twin for an edited note. Test 14 checks that `free_blocks`, `free_blocks_to_midnight` and `events_on` are clear at the old hour. §8 step 3 checks it live. | `weekcal.rs:405-414`, `:438-440`, `surface.rs:1241-1248` (`the_day` draws from `l.cal.events_on`) |
| I2: a second "No" exits 2 | D5 step 2 and §4 return `declined: null` at exit 0 before any note, date or event check. Test 6 covers it, including a re-run after the date has passed. | `create_marker_as` `:4344-4346` |
| I3: the carry is three commits per half | D1, E-1, A-1 and tests 1 and 19 name all six commits. Test 46 is two functions in `app/tests/commands.rs`, and its count moves from 15 to 16. | `git log 3de33f9c^..88f36279`: files per commit as D1 says; `6a0a2eae` asserts `EDITABLE.len() == 15` |
| I4: the rule `--add` and `--skip` contradict | Asked now as Q3. D-2 merges before E-2. A fallback is named (§4). | CLAUDE.md's `commitments` line |
| I5: no plan or fidelity ledger, and test gaps | The header requires a plan with a ledger. Tests 4 and 7 add a bad `config/actor.yaml`. Test 6 adds an optional note. Test 7 adds `ids::is_id`. Test 20 adds no tmp file after exit 2. | `ids.rs:29-31` |
| M1: an overnight "No" | Recorded as a known limit in D6. D11 lists the fix. | |
| M2: deletes without the sync lock | D4 takes `hold_sync_lock` for a path under `commitments/`. Covered in §4, A-2, test 21 and §10 item 10. | `week.rs:122-133` already returns `SYNC_RUNNING`; making the const `pub(crate)` is harmless but not needed |
| M3: `--actor` beside `--add` | `clap` refuses the pair (D3, §4). Test 18 covers it. | `main.rs:710-718` |
| M4: the literal-address shape in D12 | It is now the fourth shape. The failed-save path and "a vault with no account" are defined. | `scaffold.rs:536-557`, `:617-651` |
| M5: §10 items 6 and 7 | `new_term.rs` is named. The link not syncing is a known limit. | `ids.rs:23-24`; new-semester spec `:931` |
| M6: `surface.rs` for E-4 | Named as conditional, with an oracle run if E-4 touches it. | |
| M7: X-1 red across two merges | The test is split into 18a with E-2 and 18b with E-3. | |
| M8: the design brief cited as if in the repo | Now "the Calendar's design brief (a private paper)", and listed under Authority. | |
| M9: Q1 and undo | Q1 now says Undo does not hand the field back. | `journal.rs:416-422` |

## The dispatch's checks

All of these hold:
- **Cards and the series file stay local.** `LOCAL_CARD_KINDS`, `local_card_note` and the series file are untouched. Both tripwires (`commitments.rs:6103-6111`, `:6113-6135`) need no edit. C-1 adds only a test case.
- **Adding a test case cannot trip the tripwire.** `sync_rs_keeps_cards_local` (`:6046-6071`) scans only for a code read of `commitments::LOCAL_CARD_KINDS` and for one `#[test]` name.
- **Only confirmed notes and decline markers sync.** `--add` writes `status: confirmed`, and its kind is one of `CONSOLE_KINDS`, never a local card kind. `--skip` writes `create_marker_as`'s four fields.
- **No key collision.** Every key the engine mints carries a prefix:
  - `gcal-series:` and `ics-series:` (`calfeed.rs:620-625`, `commitments.rs:1831`);
  - `registrar:` (`registrar.rs:270`);
  - `card:` (`commitments.rs:3432`);
  - `window:` and `window` (`:2466-2469`).

  No `one:` literal exists in `engine/src`. The two `one:` forms are disjoint, because `ID_RE` requires the shape `cmt_` plus ten hex digits.
- **Exits.**
  - With no write flag, `commitments` still always exits 0.
  - `--confirm` is untouched.
  - `--add` and `--skip` write as the student through `write::create`, journal first, and exit 2 with nothing written.
  - The CLAUDE.md line changes only on Q3's yes, before E-2 merges.
- **An agent's change is a check card, never an amend.** No amend path is added. A note with no key is watched by no agent. D2 counts only a human `set` (`journal.rs:416-422`).
- **`commands.rs` computes nothing.** It gains two literal routes, one engine check and a lock.
- **The carried code is named file by file.** E-1 carries `engine/src/commitments.rs`. A-1 carries `app/src/commands.rs` and `app/tests/commands.rs`. The two review reports stay on the branch. Nothing is designed twice.
- **Contract-list files.** The only one touched is `engine/src/sync.rs`, a test-only edit, which C-1 gives to `contract-engineer` at xhigh with contract-reviewer review (CR). Nothing touches `write.rs`, `journal.rs`, `ids.rs`, `approvals.rs`, `account.rs` or the fixtures. A-3 calls `account::session_target` but does not edit `account.rs`.
- **Private papers.** No path, `.superpowers`, `.impeccable`, `brief-calendar` or `salvage-map` appears (grep). The design brief is named only as a private paper.
- **Quinn's rulings and steer.**
  - D12 applies "v0.4.8 (Recommended)" (`new-semester-core-design.md:1230`) as given.
  - Q1 re-signs A19, which roadmap §5.14 (`:1415-1417`) asks for, so it is not a re-ask.
  - No terms or privacy text is edited.
  - §11 is the "Before the pilot" list, and its three privacy lines check out (`site/privacy.html:63`, `:80`, `:82`).
  - Nothing waits on accounts.
  - Q3 asks about a rule, not the product, which is legitimate because rule changes wait for Quinn's word.
- **No new design.** Every piece comes from roadmap §5.14, the write-path brief's slices 2 and 3, H-24, or D12, which Quinn placed here. The `one:at:` form is gated on Q2. The spec departs from the brief twice, each time with its reason:
  - Undo writes first, following VISION commitment 5 (`VISION.md:44`).
  - The `at` key holds no title hash, following data minimisation (`VISION.md:188`).
- **Roles.** All sixteen tasks match the dispatch's map. No delegated task runs on Fable. P-1 is the main session's.

### Citations spot-checked this round (all accurate unless named in a finding)

- **`commitments.rs`:**
  - functions: `:111-133` spans, `:204` parse_entry, `:327-338`, `:1386` WHERE_MAX, `:3646`, `:3650-3651`, `:3778-3786`, `:4014-4020`, `:4301-4305`, `:4344-4346`, `:4486-4514`, `:4813`, `:5181`, `:5259-5279` (rows carry `id`), `:8531`;
  - tripwires and tests: `:6103-6135`, `:8977`, `:9315`;
  - `:1516-1521` (registrar `instances: false`), `:2670-2678`.
- **`weekcal.rs`:** `:28-37`, `:192-203`, `:307-334`, `:405-414`, `:425`, `:436-440`, `:448-459`.
- **Other engine files:**
  - `surface.rs`: `:240-244`, `:1241-1248`, `:2492`;
  - `cli.rs:632`;
  - `eventaccept.rs:202-225`;
  - `ids.rs:23-31`;
  - `journal.rs:416-422`;
  - engine `main.rs`: `:77-110`, `:540`, `:710-718`;
  - `registrar.rs`: `:389`, `:1061`;
  - `approvals.rs:5772`;
  - `sync.rs:2717-2738`.
- **App:**
  - `week.rs`: `:17-26`, `:73-118`, `:81`, `:101`, `:122`;
  - `commands.rs`: `:149`, `:185-200`, `:193`, `:333-335`;
  - `scaffold.rs`: `:536-557`, `:617-651`;
  - `lms_link.rs`: `:801-805`, `:835`, `:858`, `:883-885`;
  - `account.rs`: `:107`, `:1031`;
  - `onboarding.rs:446-448`;
  - `state.rs:9-14`;
  - `ui_shell.rs`: `:237-245`, `:300` (73), `:495`;
  - app `main.rs`: `:181`, `:270`;
  - `data.js:30`;
  - `calendar.js`: `:30`, `:216-217`, `:263`, `:374`;
  - `calendar_data.js`: `:50`, `:84`;
  - `home_aside.js:256-293`.
- **Docs:**
  - roadmap: `:613`, `:1410-1435`, `:1417`, `:1427`;
  - phase-2 spec: `:52-84`;
  - new-semester spec: `:931`, `:1220-1230`;
  - `engine-commands.md:137-152`;
  - VISION: `:36-51`, `:141-146`, `:188`.
- **Branch (origin):**
  - `commitments.rs`: `:4104`, `:4131-4141`, `:11766-11798`;
  - `commands.rs`: `:151`, `:229`.

## Important

### R2-1. `--skip` needs D2 and the skip effect, but E-3 lands before E-4, which builds both

- **Where:** §9, the E-3 and E-4 rows and the waves table (wave 3: "E-3 (with 18b), then E-4"). The conflict is with D5's step 3 and §4's `--skip` "Reads".
- **What conflicts:**
  - **`--skip` reads D2's rule, which E-4 builds.** The round-1 revision made `--skip` check the meeting "under D2's rule". §4 says `--skip` reads the series file and the journal "(D2's rule, …)". But the D2 function (the filtered instances map) is E-4's work, and E-4 is ordered after E-3.
  - **Test 11's skip half needs E-4's code.** E-3 is assigned it. It asserts that `commitment_busy_on` and `WeekCalendar::for_vault` give the same busy time with a skipped date. `WeekCalendar`'s skip (`active_spans` emitting nothing, `CommitmentSpan.id`) is E-4's work.
  - **Test 16 is in E-4's file, not E-3's.** E-3 is assigned test 16, `an_at_skip_frees_exactly_that_event`. §7 lists it under `engine/src/weekcal.rs`, which is not in E-3's files, and the event drop it tests is E-4's. §9's "files that force an order" gives `weekcal.rs` to W-1, then E-4.
- **Scenario:**
  1. E-3 is dispatched as written.
  2. Its `--skip` checks the meeting against the unfiltered map, so for a student-edited series class it refuses a No at the new hour with "the note does not meet that date" (exit 2).
  3. Test 11's skip half and test 16 fail on E-3's branch, so the PR is red under merge-on-green.
  4. Or the implementer edits `weekcal.rs` outside its lane, ahead of E-4.
- **Fix (in the plan):** cut E-4 in two.
  - **E-4a, before E-3:** the D2 function and its event drop, and the `for_vault_with_warnings` wiring. Tests 11 (D2 half) and 14.
  - **E-3:** the keys, `--skip` using E-4a's map, `commitment_busy_on`'s skip, and `skipped`. Tests 6-8, 10 and 18b.
  - **E-4b, after E-3:** `CommitmentSpan.id`, the `active_spans` skip and the twin and `at` event drops. Tests 11 (skip half), 12, 13 and 16.
  - The ledger then maps each test to the task that makes it pass.

## Minor

### R2-2. The `one:` key's canonical text is not stated, and step 2 runs before any format check

- **Where:** D5, "The command", step 1 ("The key is built from the input alone"), and §4's exit-2 list.
- **Problem:**
  - Step 1 checks only the form and `ids::is_id`. Nothing says that `date`, `start` and `end` are parsed and the key is written from the parsed values (`YYYY-MM-DD`, zero-padded `HH:MM`).
  - §4's exit-2 list has no row for a date or time in another form.
  - The key is a synced byte contract, so its exact text matters on every computer.
- **Scenario:**
  1. The page (or a later caller) sends `{"at": {"date": "2026-12-09", "start": "18:00:00", "end": "20:00:00"}}`.
  2. Step 4 parses the times and finds the event.
  3. The marker is written with `source_uid: one:at:2026-12-09T18:00:00-20:00:00`.
  4. `WeekCalendar`'s match on the `at` key does not recognise it, so the No reports success and frees nothing.
  5. A second No sent as `18:00` writes a second marker for the same event, because step 2's "already declined" test compares text.
- **Fix:**
  - Step 1 parses `date` as a civil date and each time as `HH:MM`, and refuses any other text at exit 2.
  - The key is formatted from the parsed values, and step 2 runs on that key.
  - Test 7 gains rows for a non-padded time, seconds and a malformed date. Test 6 pins that a re-sent equal value finds the existing key.

### R2-3. The carried cherry-picks will meet v0.4.3's T-04 in the same two regions

- **Where:** §9, E-1 and A-1 ("the context matches"), and "Files that force an order".
- **Conflicts with:** v0.4.3's T-04 plan (`docs/plans/2026-12-01-v043-t04-end-this-class-plan.md:26-37`). It adds `check_course_status` beside `check_console_edit` (`commitments.rs:3656-3683`) and a `status` call in `set_fields_inner` (`commands.rs:213-233`). T-04 is not on origin/main yet (grep). It lands before v0.4.8 is dispatched, so "the context matches" is true today but not at dispatch.
- **Scenario:**
  1. A-1 cherry-picks `2c0875a9` after T-04 merges and gets a conflict in `set_fields_inner`.
  2. An implementer at medium effort resolves it, in a file the spec calls carried unchanged.
  3. A resolution that drops T-04's `status` check passes test 46 and fails only T-04's own tests. If those are not run on the branch, a class note takes any `status` word.
- **Fix:**
  - Add a cross-release row to "Files that force an order": `commitments.rs` (the console-edit region) and `commands.rs` (`set_fields_inner`) go after v0.4.3's T-04.
  - Say that a conflicted pick keeps both changes, and that its resolution is named in the PR for contract-reviewer.

### R2-4. Test 3 does not pin the body for a student-added `kind: event`, the one case the existing branch order gets wrong

- **Where:** D3, "The body needs one new branch", and §7 test 3.
- **Conflicts with:** `create_confirmed_as` tests `p.kind == "event"` before any key test (`commitments.rs:4490-4494`). D3 rightly says the empty-key test comes first, but test 3 pins only `kind: work`.
- **Scenario:**
  1. U-1's "once" Add, from an uncovered calendar event, sends `kind: event`. That is a likely choice, and it is the shape `eventaccept.rs:215-225` writes.
  2. E-2 adds the empty-key branch after the `event` test.
  3. The note reads "You accepted this from your campus events.", and every test still passes.
- **Fix:** test 3 gains a row in which `--add` with `kind: event` writes "You added this yourself."

### R2-5. Two statements about the world have moved since the worktree was cut

- **A-3's wait is longer than D12 says.**
  - D12 says A-3 waits on v0.4.6's `relink_school_calendar`, and the roadmap has v0.4.6 depend on v0.4.4.
  - origin/main (`5ca43c5a`, after this worktree's base) adds a 2026-12-02 marker to v0.4.4's row: "Sign in again", "Add a source" and v0.4.4's release wait for draft C, which is parked.
  - P-1 needs "everything" (wave 6).
  - **Scenario:** every other v0.4.8 piece merges, but the live proof, and so the readiness claim, waits on a parked draft, even though D12 holds no other piece.
  - **Fix:** P-1 runs steps 1-6, 8 and 9 once the rest merges, and runs step 7 when A-3 lands. Say that D12 never holds the other pieces. This is decided here as low-stakes. The tag stays on Quinn's word in any case.
- **§9's sentence about CLAUDE.md is false in this worktree.** §9 says "CLAUDE.md's table does not show that change yet". But the worktree's `CLAUDE.md:131` and `:135` already give `implementer` Opus at medium and `docs-keeper` Sonnet at high. Only the main checkout's working tree is stale. **Fix:** delete the sentence, or say "the main checkout's CLAUDE.md".

## For Quinn

No third round. The five fixes above go into the plan; none needs Quinn. Quinn's decisions are the spec's own three questions, and this review agrees with each recommendation:

1. **Q1: keep a student's edit to a class's days, times and room (re-signing A19, plus the room).** Recommend: **yes.** The judge-once rule already makes the edit hold. Undo does not hand the field back, and Q1 now says so.
2. **Q2: "No" to an event from your own calendar that no commitment covers.** Recommend: **yes.** The key holds a date and two times and never the title, so nothing about what the event is reaches the account.
3. **Q3 (a rule): CLAUDE.md's `commitments` line names `--add` and `--skip`.** Recommend: **yes, before E-2 merges.** With a no, the fallback in §4 (`add` and `skip` inside `--confirm`'s input) changes only the flag.
