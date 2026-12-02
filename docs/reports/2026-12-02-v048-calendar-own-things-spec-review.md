FAIL

# Review: v0.4.8 spec, "the Calendar: add your own things, fix a class's time" (round 1 of 2)

- Document: `docs/specs/2026-12-02-calendar-own-things-design.md` (untracked, worktree `v048-spec`, cut from origin/main `d3374b64`).
- Mode: spec review, round 1. No code diff was reviewed.
- Branch code was checked against `origin/feat/o3-long-onboarding` (`5ad4319f`) with `git show`, not against the on-disk worktree.
- Verdict: **FAIL.** The design is sound and fits the roadmap, VISION and the commitment model. But five Important findings need a revision before any task is dispatched. There is no Critical finding. Nine findings are Minor.

## What holds (checked, no finding)

- **Proposal cards and the series file stay on the device.** `LOCAL_CARD_KINDS`, `local_card_note` and `state/calendar-series.json` are not touched. The two tripwires (`sync_keeps_every_local_card_kind_local`, `commitments.rs:6103-6111`; `the_servers_note_path_rules_name_every_note_folder`, `:6113-6135`) need no change. The server's rule is path-only: `NOTE_PATH_RE` (`sync_rows.ts:29`) and the latest migration (`20260929000100_…grades.sql:28`). A `one:` marker has the path shape markers already use (`commitments/declined-<10 hex>.md`, `marker_stem`, `:4301-4305`).
- **Only confirmed notes and markers sync.** `--add` writes `status: confirmed`, and `--skip` writes `create_marker_as`'s four fields (`:4338-4357`). `sync.rs:2730-2734` already pins that a marker is not a local card. Test 17 extends it, and `contract-engineer` writes it (C-1, xhigh, CR).
- **The `one:` key cannot collide with a series key.** Every existing key starts `gcal-series:`, `ics-series:`, `registrar:`, `card:`, or is the window or ask marker. No `"one:` literal exists in `engine/src`. The nine readers of `Commitments.declined` that D5 lists (`:2677`, `:2744`, `:3507`, `:3638`, `:4051`, `:4933`, `:4960`, `:5125`, `:5146`) all test exact membership. I grepped and found no other reader in `engine/src` or `app/src`. The two `one:` forms are distinct, because `ID_RE` is `^(task|appr|…|cmt|grade)_[0-9a-f]{10}$` (`ids.rs:26-27`).
- **Exit codes.** `commitments` with no write flag is unchanged and still exits 0. `--confirm` is untouched. `--add` and `--skip` copy `--confirm`'s rule: journal first through `write::create`, exit 2 with nothing written. But see I2 and I4.
- **An agent's change is a check card.** `registrar_changes` (`commitments.rs:3809-3822`) and `detect_changes` (`:4065-4066`, `:4127-4144`) consult `is_human_set` for `meets`, `where` and `until`. The registrar matches notes by `source_uid` only (`registrar.rs:389`), so a note with no key that `--add` writes is never touched by an agent. No `amend` path is added.
- **`commands.rs` computes nothing.** It gains only an engine literal call for `where` and a call to an engine delete check. Both validations live in the engine.
- **D2 works on a second computer.** `sync` appends a pulled record verbatim, keeping its human actor (`sync.rs:629-640`), so `human_edited` finds computer A's `set` in computer B's journal.
- **Frozen references.** None of `vault-s1`, `vault-s1-migrated` or `vault-full` has a `commitments/` folder. None of their templates has an inverted class (17:00–18:15 is late, not inverted). D7 and D10's claims hold.
- **Private papers.** The spec never cites either paper by path. It never names `.superpowers`, `brief-calendar` or `salvage-map`.
- **Roles** match the dispatch's map on all sixteen tasks. No delegated task runs on Fable. A-3 is `implementer` at high because a capability URL could leak.
- **Quinn's rulings.** D12 applies "v0.4.8 (Recommended)" (`new-semester-core-design.md:1230`) as given and does not re-ask it. Q1 is legitimate: A19 is signed only on the branch, and no line on main records it (grep). Q2 is new. The Calendar's design brief puts its engine work to the owner, so it is not a ruling. Both questions are about the product.
- **Steer of 2026-12-02.** Nothing waits on accounts. No terms or privacy text is edited. §11 lists `site/privacy.html:63` and `:80` correctly; I checked both sentences.

### Citations spot-checked (37, all accurate unless noted)

`commitments.rs` `:3646` CONSOLE_FIELDS, `:1386` WHERE_MAX, `:3784-3786` is_human_set, `:4449-4514` create_confirmed_as (field order matches §3), `:4501-4506` body fall-through and key omission, `:4813`/`:5181` the only empty-key callers (I grepped every `create_confirmed*` call), `:4344-4346` Ok(None), `:4301-4305`, `:204` parse_entry, `:5278` source_uid in the overview, `:3650-3651` CONSOLE_KINDS, `:8531-8558` commitment_busy_on (production code, not cfg(test)), `:1516-1521` registrar `instances: false`. `weekcal.rs` `:28-37`, `:192-203`, `:253-265`, `:272-275`, `:307-334`, `:356-377`, `:405-414`, `:425`, `:436`, `:1423`, `:1446`, `:1478`. `instances_map`'s only production caller is `weekcal.rs:201`, and `conflicts` is test-only (grep). `app/src/commands.rs` `:149`, `:161-165`, `:185-200`, `:205-211`, `:333-335`. `week.rs` `:17-26`, `:73-118`. `main.rs` (app) `:181`/`:270`. `ui_shell.rs` `:237-245`, `:300` (73). `data.js:30`. `lms_link.rs` `:801-805`, `:835`, `:858-876`. `account.rs:107`, `:1031`. `scaffold.rs:536-557`, `:629-651`. Engine `main.rs:77-85`, `:540`. Roadmap `:613`, `:1410-1435`. Deadline spec `:161-174`, `:653-656`. Phase-2 spec `:66-70`, `:80-84`. VISION `:40-51`, `:141-146`, `:188`.

Branch (origin): `commitments.rs:4104` CONSOLE_FIELDS, `:4133` MEETS_MSG, `:11767` test 45 with eleven refusals; `commands.rs:151` EDITABLE, `:229` answer_literal. All match D1, so §10 item 1's citations no longer need `unverified`. Two citations are imprecise; see I3.

## Important

### I1. D2 leaves the calendar's own event busy at the old hour

- **Where:** §2 D2, with §7 test 14 and §8 step 3.
- **Conflicts with:**
  - `weekcal.rs:405-414`: `free_blocks` subtracts every timed event.
  - `weekcal.rs:438-440`: `free_blocks_to_midnight` does the same.
  - `surface.rs:1244`: `the_day` draws an event as its own `busy` block unless its span equals a commitment's span.
  - `calendar_data.js:84-94`: `unconfirmed()` turns a `busy` block that no commitment covers into the dashed "is this yours?" block.
  - D5's own reasoning: "Without this, a Google class would stay busy through its own event".
- **Scenario:**
  1. A `gcal-series:` note, CS 100, meets Mon/Wed 09:00–09:50. The student moves it to 10:00–10:50 in Details.
  2. D2 removes the horizon entry, so 10:00–10:50 is busy. That part works.
  3. But `state/calendar.md` still holds Monday's "CS 100" event at 09:00–09:50, because the student's Google calendar did not move.
  4. Free time loses both hours. Home's day draws a "CS 100" busy block at 9:00 and the class at 10:00. Today's Calendar shows a dashed "is this yours?" at 9:00 for the student's own class.
  5. Live-proof step 3 ("that day's free time follows") fails.
- **The same gap reaches D5.** D5 drops the "twin" whose span equals `commitment_busy_on`'s answer. For an edited note, that answer is the new `meets` time. So "No" on an edited Google class still leaves its 09:00 event busy.
- **Fix:**
  - When the D2 function removes a note's horizon entry, also drop each timed event whose date and exact span equal one of that source's instances. This is the twin rule D5 already uses, applied in `for_vault_with_warnings`.
  - D5's twin for an edited note is then the instance span, not `meets`.
  - Test 14 should assert that 09:00–09:50 is free in `free_blocks` and `free_blocks_to_midnight`, and that `the_day` draws nothing there.

### I2. A second "No" to the same meeting exits 2, not 0

- **Where:** §2 D5 ("The command") and §4's exit-2 list, against §7 test 6.
- **Conflicts with:** D5 says `commitment_busy_on` "returns nothing for a skipped `(id, date)`". The same section validates "the note meets on that date … (`commitment_busy_on` is not empty)". It then promises that a second No is a no-op at exit 0 via `create_marker_as`'s `Ok(None)` (`commitments.rs:4344-4346`).
- **Scenario:**
  1. The page is stale, or computer B already synced the marker. The student presses No again.
  2. The skip-aware `commitment_busy_on` returns empty, so `--skip` refuses with "the note does not meet that date" and exits 2.
  3. The page shows an error for an action that already happened.
  4. Test 6 fails, or the implementer picks an order the spec never stated.
- **Fix:** in D5 and §4, say that `--skip` first returns `declined: null` at exit 0 when the key is already in `declined`. Only then does it check the meeting, against the skip-blind answer, the same "before the skip" answer D5 uses for the twin.

### I3. The carried code is named as one commit per half, but it is three commits each

- **Where:** §2 D1 ("What the branch has"), §7 tests 1 and 19, §9 E-1 and A-1, §10 items 1-2.
- **What the branch holds** (`git log 3de33f9c^..88f36279` on origin):
  - **Engine (three commits):**
    - `3de33f9c`: test 45, red.
    - `47a6df88`: `check_console_edit`'s `meets` branch.
    - `d14e0fcb`: review fixes. It removes the dead empty-days check and adds the exact-line assertion D1 quotes, `"[{days: [wed, mon], end: '10:15', …}]"`.
  - **App (three commits):**
    - `6a0a2eae`: test 46, which is two functions in `app/tests/commands.rs`.
    - `2c0875a9`: `EDITABLE` and `set_fields_inner`.
    - `88f36279`: a doc comment.
  - Test 45 is the engine test (the spec's test 1), not an app test. D1 calls tests 45 and 46 "two app tests"; that is wrong.
- **Scenario:**
  - E-1 is told to "cherry-pick the branch's engine commit". It takes `47a6df88` alone. Test 1 does not exist, and the pinned line D1 quotes is never asserted.
  - A-1 takes `2c0875a9` alone, so test 46 is lost.
  - If A-1 also takes `6a0a2eae`, then adding `where` fails test 46's `assert_eq!(knowlu::commands::EDITABLE.len(), 15)`. The implementer then edits a carried test that the spec calls "carried unchanged".
- **Fix:**
  - Name the six commits by task: E-1 gets `3de33f9c`, `47a6df88` and `d14e0fcb`, the engine file only, with the reports left to the record. A-1 gets `6a0a2eae`, `2c0875a9` and `88f36279`.
  - Settle §10 item 2: the file is `app/tests/commands.rs`, and the tests are `set_fields_writes_one_canonical_meets_line_as_the_student` and `set_fields_refuses_a_bad_or_misplaced_meets_and_writes_nothing`.
  - Say that test 46's count assertion moves to 16, with `where` as the reason.
  - Rewrite test 19 as "test 46 (two functions), plus the same pair for `where`".
  - Drop `unverified` from item 1: the citations match origin. The patch context matches main (`CONSOLE_FIELDS` still at `:3646`, `EDITABLE` at `:149`), but whether the picks apply cleanly is still for E-1 to confirm.

### I4. The rule `--add` and `--skip` contradict is changed last, after the code merges

- **Where:** §4 "Reference docs", §9 D-2, and the waves table (wave 6, "on Quinn's word").
- **Conflicts with:**
  - CLAUDE.md: "`commitments` without `--confirm` or `--registrar` always exits 0".
  - The dispatch: rule changes wait for Quinn's word.
- **Scenario:**
  1. E-2 merges in wave 2. From then until wave 6, main ships `commitments --add`, which exits 2 on bad input, against the rule file's literal text.
  2. `reviewer` and `contract-reviewer` apply CLAUDE.md to E-3 and A-2 and either fail them or wave the rule through.
  3. An agent may "fix" `--add` to exit 0.
  4. If Quinn declines the edit in wave 6, the release is already built on it, and the spec names no fallback.
- **Fix:**
  - Get Quinn's word on the one-line rule edit before E-2 merges, and hold E-2 until then. It can be a yes/no beside Q1 and Q2, marked as a rule, not a product question.
  - Or name the fallback now. For example, carry `add` and `skip` inside `--confirm`'s JSON input, which the existing rule already covers.
  - Recommend: ask now.

### I5. A Contract-size spec with no plan step and no fidelity ledger, and with test gaps

- **Where:** the header ("Size: Contract"), and §9 used as the dispatch list.
- **Conflicts with:**
  - CLAUDE.md's Contract workflow: spec, then a plan with a fidelity ledger, then execution with review checkpoints.
  - Roadmap §5.14: "Documents. A spec … and a plan" (`:1430`).
- **Requirements with no test today:**
  - §4: a bad `config/actor.yaml` exits 2. It is missing from the tables in tests 4 and 7.
  - D5: an optional note's meeting can be skipped.
  - D5: a note id must be a real id. The spec says only "has an `id`", while `load` accepts any `id:` text. It should require `ids::is_id`.
  - §6.4: "no `tmp` leftovers on exit 2". Test 20 covers only the success path.
- **Scenario:** §9 is dispatched as it stands. A requirement in the gaps above ships untested, and the reviewer has no ledger to check against.
- **Fix:**
  - Say that a plan with a fidelity ledger follows before the first task. The ledger maps every D, every §4 exit and every §6 item to a task and a test.
  - Add the four test rows above.

## Minor

### M1. "No" to one night of an overnight shift frees the wrong half

- **Where:** D5 with D6.
- **Scenario:**
  1. Fri and Sat nights, 22:00–02:00, are stored as `fri,sat 22:00–23:59` plus `sat,sun 00:00–02:00`.
  2. "No" to Friday frees Fri 22:00–23:59 but leaves Sat 00:00–02:00 busy.
  3. "No" to Saturday frees Sat 00:00–02:00, which is Friday's shift, along with Saturday's start.
- **Effect:** the plan rarely notices, because the window starts in the morning. The Calendar draws it wrongly.
- **Fix:** record this as a known limit in D6 and D11, decided here.

### M2. Undo and Remove write `commitments/` without the sync run lock

- **Where:** D3 ("Why a child process"), D4, D9, §10 item 10.
- **Conflicts with:** D3's own reasoning. A write in `commitments/` takes the sync run lock (`week.rs:100-118`). Undo of Add, Undo of No and Remove all go through `delete_note`, which takes only `mutate` (`commands.rs:185-200`). Item 10 names `set_fields` only.
- **Scenario:** the slot's sync child is mid-push when Undo moves the new note to `archive/`.
- **Fix:** extend item 10 to `delete_note` on `commitments/`, or route those deletes under the lock.

### M3. `--actor` lets `--add` write as an agent

- **Where:** D3, §4.
- **Conflicts with:** `human_or_vaults` (`engine/src/main.rs:710-718`) passes any `--actor` value through.
- **Scenario:**
  1. `--add --actor agent:x` writes a note with no key, created by an agent.
  2. `journal.human_set` counts only a human `create`, so D3's "judge-once freezes every field" no longer holds.
  3. "Writes as the student" is false.
- **Fix:** take no `--actor` on `--add` or `--skip`, or refuse an `agent:` value at exit 2 before any write. Add the case to test 18.

### M4. D12's `calendars:` patch misses the literal-address shape and contradicts itself

- **Where:** D12 step 3.
- **Conflicts with:** `scaffold.rs:538-540` (a vault with no account) and `restore_capability_url` (`:629-651`, the fallback when the save fails at setup). Both leave `ics_url: <https literal>` in the vault.
- **Scenario:**
  1. Such a student later signs in and pastes a new address.
  2. The account save succeeds, but the patch refuses the shape.
  3. The engine keeps fetching the old literal address, which stays in the vault, while the reply says the new one is saved.
- **The contradiction:** "a vault with no account writes the address itself" sits beside "signed out, it refuses … and writes nothing".
- **Fix:**
  - Add the shape. After a successful save, a literal `personal` entry becomes `'cloud:personal'`, so the capability URL leaves the vault. When the save fails, the entry gets the new literal.
  - Say what "a vault with no account" means while the student is signed in.

### M5. §10 items 6 and 7 can be settled now

- **Item 6:** v0.4.6's C13 puts `relink_school_calendar` in a new `app/src/new_term.rs` (`docs/specs/2026-12-01-new-semester-core-design.md:931`). That is not a contract-list file, so A-3 can name it.
- **Item 7:**
  - `config/` does not sync: it is not in `NOTE_FOLDERS` (`ids.rs:23-24`).
  - `sync.rs` has no settings or `ingest.yaml` path.
  - The two-desktop design's shared-settings rows (`2026-09-25-two-desktop-design.md:481-484`) are not built. No `device.yaml` exists in `engine/src` or `app/src`.
  - So a link added after setup is read only on the computer that added it.
- **Fix:** state this as a known limit in D12 (it is low-stakes, so decide it). Make §1's "Everything syncs" say that it covers commitments, not the calendar link.

### M6. E-4 may edit `surface.rs`, but its file list omits it

- **Where:** §9 E-4, D2 "Cost", §5 last bullet.
- **Scenario:** pointing v0.4.3's `calendar_events` at `l.cal`, or passing `surface.rs:2492`'s journal in, edits `engine/src/surface.rs`. That file is outside E-4's declared files and collides with whichever lane holds it.
- **Fix:** name `surface.rs` as conditional in E-4, and require the oracle run when E-4 touches it.

### M7. X-1's test is red across two merges

- **Where:** §9 X-1 and the waves.
- **Scenario:** test 18 covers both `--add` and `--skip`. E-2 and E-3 merge separately on green CI. Whichever PR carries the file first is red.
- **Fix:** split test 18 into an `--add` half that lands with E-2 and a `--skip` half that lands with E-3.

### M8. The Calendar's design brief is cited as if it were in the repo

- **Where:** D8 ("its decision 14"), D9, §10 item 11.
- **Problem:** the brief is an untracked private paper, not in this worktree. "The Calendar brief" reads like "the Calendar write-path brief", so a reader cannot tell which document is meant or check decision 14.
- **Fix:** call it "the Calendar's design brief (a private paper)" everywhere, the way the spec treats the other two papers.

### M9. Q1 does not tell Quinn that an undone edit still freezes the field

- **Where:** §12 Q1, against D2's "Known edge" and D9.
- **Conflicts with:** `journal.rs:416-422`, where `human_edited` counts any human `set`, including the Undo.
- **Scenario:**
  1. Quinn answers yes, expecting Undo to put the class back under calendar control.
  2. A student mis-taps a time, undoes it, and silently stops getting that class's time changes. `detect_changes` skips the field (`commitments.rs:4065`), and no card is filed.
- **Fix:** add one sentence to Q1: "Undoing the edit does not hand the field back to the calendar."
