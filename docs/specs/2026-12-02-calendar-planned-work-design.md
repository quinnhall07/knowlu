# v0.4.9: the Calendar and Home — planned work

**Status:** both rounds of review applied (2026-12-03; `docs/reports/2026-12-02-v049-planned-work-spec-review.md`,
then `docs/reports/2026-12-02-v049-planned-work-spec-rereview.md`, the last). What each round changed is §13 and §14.
Nothing is built. Nine questions for Quinn, in §12: four are the roadmap's own (the reading of ruling 45, its two
open questions, the resize reading), four are product choices the rulings do not settle, and one is a rule yes/no.

**Size: Contract** (roadmap §4, `docs/plans/2026-11-21-v04x-to-v050-roadmap.md:614`; §5.15, `:1437-1499`). Three things
make it Contract:
- a new line in a task's frontmatter, `planned`, which is a vault byte format and syncs;
- a gate in the write path and at sync's pull, in three contract-list files (`engine/src/write.rs`,
  `engine/src/provenance.rs`, `engine/src/sync.rs`), so that no agent can ever set that line (D2);
- a new read-model region, carried so the three `surface-today` references stay byte-identical (D6).

No `cloud/` change, no migration, no money step. Nothing touches production except the live proof, which runs on
staging.

**A plan follows before any task.** As Contract work, this spec is followed by a plan in `docs/plans/` with a fidelity
ledger (CLAUDE.md, "Workflow"; roadmap §5.15, "A spec and a plan", `:1491`). The ledger maps every decision (D1-D12), every exit
in §4 and every item in §6 to a task and a test. §9 is that plan's outline, not the dispatch list.

**What it builds** (roadmap `:614`: F-01, F-02, F-05, F-06, F-07, and two of H-24's follow-ups):
- F-01, F-02: put a task into a free window on the Calendar, move it, and (ruling 35) resize it.
- F-05: check a task off on its planned block.
- F-06: Home's "Add to today".
- F-07: a free window's "Add to calendar", on a suggestion.
- What Knowlu recommends for today's free time is shown as a suggestion and never placed for the student (ruling 45).
- H-24: `rank` takes its day from the vault's time zone, and `surface --now` parses as strictly as `rank --now`.

**Authority.** The cloud design (`docs/specs/2026-09-09-knowlu-cloud-design.md`) wins where documents disagree. Then:
- Quinn's rulings 32, 35 and 45 (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:150-151`, `:161-165`, `:201-205`).
  Ruling 45 is quoted whole in D5.
- `VISION.md`: same input, same order (`:28-29`); a hard commitment is never overlapped, a soft one may be and says so
  (`:36-39`); a change the student starts acts at once, with undo (`:40-51`); the calendar holds "commitments, events,
  planned work and free time" and never edits the student's other calendars (`:141-146`).
- The roadmap §5.15, and its §3 constraints 2, 6 and 12 (`:515-516`, `:529-534`, `:558-559`).
- The v0.4.8 spec, `docs/specs/2026-12-02-calendar-own-things-design.md`: its D9 (write at once, undo through the
  engine) and its D11 (`:470-471`), which leaves everything in this document to v0.4.9.

**Citations.** Every `path:line` is in this worktree (`v049-spec`, cut from origin/main on 2026-12-02). Code from the
lanes still on branches (v0.4.3, v0.4.4, v0.4.6, v0.4.7, v0.4.8) was not read; those lanes are cited by their spec
and plan on main, and every such dependency is named again in §10.

**The landing order this spec assumes.** v0.4.3, v0.4.4, v0.4.6, v0.4.7 and v0.4.8 reach `main` before the pieces of
this release that share their files, in whatever order they pass review. This release takes its turn after them on:
- `engine/src/surface.rs`: after v0.4.3's T1, T3, T8, T11 and T15, v0.4.6's C14 and v0.4.7's T6
  (`docs/plans/2026-12-02-v048-calendar-own-things-plan.md:316`; `docs/plans/2026-12-02-v047-open-on-a-task-plan.md:280`).
  v0.4.12 queues behind this release on the same file (roadmap `:617`).
- `app/static/js/pages/calendar.js`, `calendar_data.js`, `css/calendar.css`, `app/tests/ui_calendar.rs`: after v0.4.3's
  T2, then v0.4.8's U-1 (v0.4.8 plan `:320`).
- `engine/src/weekcal.rs`: after v0.4.8's W-1, E-4a and E-4b (v0.4.8 plan `:298`). `engine/src/commitments.rs`: after
  v0.4.8's E-1, E-2, E-4a, E-3 and E-4b (`:296`). In practice both arrive together: every v0.4.8 task but W-1 reaches
  `main` in one lane PR (v0.4.8 plan P1, `:148-155`).
- `engine/src/sync.rs` (contract list): G-2 and v0.4.8's C-1 (its test module; v0.4.8 plan `:290-291`, `:313`) edit
  it. Whichever lands second rebases on the other, and `contract-reviewer` reads the merged file.
- `engine/src/cli.rs`: v0.4.3's T8 (one call in `rank`), v0.4.6's C5 and C6, and v0.4.8's E-2 and E-3 (v0.4.8 plan
  `:249`, `:297`, `:315`). `engine/src/main.rs`: v0.4.8's E-2 and E-3 (`:297`, `:315`). Rebases, not dependencies.
- `app/src/commands.rs` and `app/tests/commands.rs`: v0.4.8's A-1 and A-2, v0.4.3's T15 and T12, v0.4.4's T10b and
  v0.4.6's C13 (v0.4.8 plan `:318-319`). A rebase.
- `engine/src/lib.rs`: v0.4.4's T0, v0.4.6's C0 and v0.4.7's T2 each add a `mod` line (v0.4.7 plan `:281`). A
  one-line rebase.
- `app/src/main.rs:270`, `app/tests/ui_shell.rs:300`, `app/tests/handler_lists.rs`, `app/static/js/data.js:30`: after
  whichever of v0.4.3's T12, v0.4.4's T7, v0.4.6's C13, v0.4.7's T7 and v0.4.8's A-2 and A-3 are on `main`; a rebase
  and a recount, not a dependency (v0.4.8 plan `:302-308`; v0.4.7 plan `:282`).

Each of these is set out file by file, with what this release's task does, in §9's "Files other releases change".
What this release needs from v0.4.8, and what can be built before v0.4.8 merges, is in §9.

**Quinn's steers of 2026-12-02 apply** (`HANDOFF.md:23-91`). Nothing waits on accounts. No terms, privacy or wording
edits: what this release makes stale is listed once, in §11, and blocks no build. Finished work merges to `main` on
green CI and a passing review. Every tag, production step, money change and CLAUDE.md rule change still waits for
Quinn's word, and each such step is marked in §9.

## 1. What a student gets

On the Calendar:

1. **Suggestions, as text.** Inside today's free windows, the Calendar lists what Knowlu recommends: a title and a
   length, under the word "Suggested". A suggestion is a line of text in the window. It is not a block, it has no
   start time, and nothing is saved for it. Each line has one control, "Add to calendar".
2. **Place.** "Add to calendar" on a suggestion, or dragging a task from the Due lane onto open time (or, without a
   pointer, its row's "Plan…", D9, Q9), makes a planned block: that task, at that time, for that long. The block is
   saved at once. Undo takes it back.
3. **Move.** Drag a planned block to another time or another day.
4. **Resize.** Drag a planned block's lower edge. This changes how long the student plans to spend. It never changes
   the task's estimate.
5. **Check off.** A planned block carries the same check control every task row has. Checking it marks the task done,
   with Undo, exactly as on Home and Tasks.
6. **Refusals say why.** A block cannot go over a hard commitment (a class, a shift), cannot be placed wholly in the
   past, and cannot be made for a task that is done. The block snaps back and one line says why. Over a soft
   commitment the block is allowed, and says which commitment it overlaps.
7. **Only planned blocks move.** A class or an event from a calendar still cannot be dragged or resized. A commitment
   the student added changes its times through v0.4.8's edit, not by dragging (D9).

On Home:

8. **"Add to today"** on a task row. Knowlu picks the time: the window the task was suggested for, or the first free
   time left today. The block appears in Home's day schedule at its time, with its check, and on the Calendar
   (D8); it can be moved on the Calendar; Undo takes it back.
9. **"Add to calendar"** on a suggestion in the Free time panel. The same act as item 2.
10. **Free time is honest.** Time the student planned comes out of today's free time. A task the student planned is no
    longer suggested. Nothing else on the page reorders.

Everywhere:

11. **It stays as left.** Close the app, open it: every planned block is where the student put it. On a second
    computer on the same account, the same blocks appear after a sync.
12. **Knowlu never plans for the student.** No run, no agent and no update ever writes, moves or clears a planned
    block. The only thing that changes one is the student's own act (D2 proves it with a gate and a test).

Underneath, without a control: on a laptop whose clock zone differs from the vault's, `rank` and the console now agree
on what day it is (D11), and `surface --now` refuses the same malformed values `rank --now` refuses (D12).

## 2. Decisions

Each decision says what is decided, why, and what is recommended. Rulings 32, 35 and 45 are Quinn's and are recorded
here, not re-asked. Where a decision rests on a reading of a ruling, §12 asks Quinn to confirm the reading.

**D1. `planned` is one line in a task's frontmatter: a start and a length.** (Ruling 32: "Yes: one field, Knowlu's
calendar only", roadmap `:150-151`.)
- **Decided, the bytes:**

  ```
  planned: {minutes: 90, start: '2026-12-09T14:00'}
  ```

  - `start` is vault-local wall time, `YYYY-MM-DDTHH:MM`, zero-padded, parsed strictly. It carries no offset and no
    zone name. The zone is the vault's (`engine/src/cli.rs:122-130`), exactly as for `due`.
  - `minutes` is a whole number from 15 to 1440. The block may not run past the midnight that ends its start date.
  - The day is the date in `start`. One block sits on one day.
  - Cleared is `planned: null`.
  - A task holds at most one block. Placing it again moves it. (A product choice; Q5.)
- **Decided, how it is written:** by `write::write_literals`, with the literal made by `write::to_literal` from the
  mapping (`engine/src/write.rs:225-242`, which calls `yamlemit::safe_dump_flow`; keys come out sorted,
  `engine/src/yamlemit.rs:198-200`). The journal record goes first (`write.rs:396-399`), then one line of the note is
  replaced (`:400-403`). The note is never parsed and re-dumped. Sending the value the note already holds writes no
  record and no byte (`:317-320`).
- **The quoting.** Inside a flow mapping a string holding `:` cannot be plain (`yamlemit.rs:742`), so `start` is
  single-quoted, as the `at:` inside `judgment` is (`engine/src/provenance.rs:304`). Two emitter tests already pin
  the same shape: a quoted time and sorted keys in a flow mapping (`yamlemit.rs:1169-1178`), and a quoted date
  beside plain values (`:1199-1204`). The exact bytes above are still `unverified` until test 1 pins them through
  the real writer (§10 item 1).
- **Strict means the shape, not only the parse.** `rank --now` parses with `%Y-%m-%dT%H:%M`, which also accepts
  `2026-8-28T9:00` (`engine/src/cli.rs:1640-1643`). `planned` is stored bytes, so one block must have one
  spelling: `start` is checked as four digits, two, two, `T`, two, two, and only then parsed. A request's `start`
  (§4) is checked the same way.
- **Why one mapping and not two fields.** Ruling 32 says one field. One line also means one journal record per move
  or resize, so one Undo and one unit for sync to reconcile. Two fields could be left half-written or half-merged.
- **Why `minutes` and not an end time.** A block can never end before it starts, a resize changes one number, and
  there is no overnight case to define.
- **Why no zone in the value.** `due` has none. A second way of writing a time in the same note would be a second rule
  for every reader.
- **A value typed by hand that does not parse** is read as "no plan" by every reader. Knowlu never repairs or clears
  it, because that would be Knowlu writing `planned` (D2). The student's next placement overwrites it. This release
  adds no warning for it: the only channel would be a run-record line, and run records are a contract. Decided here.
  It also never hides the task: a bad numeric field makes a whole note unreadable today
  (`engine/src/models.rs:214-218`), and `planned` does not join that rule (test 2).
- **Three lists it stays out of**, each pinned by a test: `EDITABLE` (`app/src/commands.rs:149`), so `set_fields`
  refuses it by name (`:217`); `AMENDABLE_FIELDS` (`engine/src/approvals.rs:43-53`), so no card can propose it; the
  judged fields (`engine/src/provenance.rs:52-59`).
- **Recommend:** as decided.

**D2. Only the student sets `planned`, and the write path itself refuses anyone else.** (Ruling 45: "Keep what the
student placed"; roadmap `:1449-1450`: "Knowlu never sets `planned`: no agent actor writes it".)
- **Decided:** a gate in the write path and one check at sync's pull, in three contract-list files, made by
  `contract-engineer` and read by `contract-reviewer`:
  - `engine/src/provenance.rs` gains a list of student-only fields beside `is_agent` (`:82-84`). It holds one name,
    `planned`.
  - `engine/src/write.rs`: `write_literals` (`:284`) refuses, before any journal record, a literal for a student-only
    field when the actor is an agent (`agent:` prefix) or a `system:` actor. `create` (`:463`) refuses the same
    actors a new note whose frontmatter holds a `planned` that is not null. `reassert` (`:548-575`) refuses the same
    actors a student-only field: it appends a `set` record under its caller's actor and has no gate of its own today
    (`:556` is `human_gate` only). Its one caller, the deck rejecting a sync card (`engine/src/approvals.rs:1510`),
    can never name `planned`, which no card carries (D10), so the check costs nothing and closes the last door. The
    refusal is a named error, and nothing is written.
  - **One exception, and it is exact:** the actor `sync::ACTOR` (`engine/src/sync.rs:197`). Sync puts a pulled field
    into the note through `write_literals` under its own actor (`sync.rs:2052`, `:2062-2072`). That write copies a
    record the student made on their other computer; its journal record is an echo that never leaves the device
    (`:2063-2068`). Without the exception a planned block could never reach a second desktop (D10). The exception
    lives in `write.rs`, inside the gate's one check, and names the constant, never a second copy of the string. It is
    G-1's, with the gate (§9).
  - `engine/src/sync.rs`, **so the exception can only ever copy a student's record:** a pulled `set` record for a
    student-only field, or a pulled `create` record whose `new` holds one that is not null, is refused before it
    reaches the journal when its `actor` is not a human token (`journal::is_human`, `engine/src/journal.rs:141-143`).
    The check sits beside `record_is_foreign_actor` (`sync.rs:540`), which already refuses a pulled record under
    `sync::ACTOR` before the journal on both pull paths: at `:988-989` in `materialise` and at `:1791-1795` in
    `apply`, each right after `record_is_well_formed` (`:848-877`, called at `:984` and `:1786`). The new check
    follows the same shape: a warning line, a `continue`, and on the live pull one more `refused`. Without it the
    sentence below would rest on what another computer chose to send.
  - Three paths carry a note's whole text, with the line inside it, and no record: a restore
    (`sync.rs:1089`, in `materialise`, `:980`), a note new to a desktop on a live pull (`:2347-2351`, the
    `create_new` write in `apply`'s note loop, `:2234`), and the replacement of a provably untouched seed
    (`:1925`, the pre-pass at `:1895-1937`). That text is the account's copy of a note the student's own writes
    produced; nothing is decided there.
- **So the rule, stated exactly:** every `set` or `create` record in a journal that names `planned` (a `set` whose
  `field` is `planned`, or a `create` whose `new` holds a `planned` that is not null) is either the student's (the
  vault's own token, `engine/src/journal.rs:184`), or sync's echo of a student's `set` pulled from the account. One
  other record may name it: an `op: supersede` under `system:reconcile` (`engine/src/reconcile.rs:155`), which keeps
  the losing value when both desktops set the field before syncing (D10; `sync.rs:2055-2061`). It decides nothing:
  it records which of two student writes lost, it is appended by `ledger.append`, not through the gate, and it
  never leaves the device (`sync.rs:646-654`). On a vault that has never pulled a `planned` record, every `set` and
  `create` that names it is the student's. The roadmap's live proof (`:1495-1496`) checks exactly that.
- **Why a gate, and not only a test of today's callers.** A test of today's agents says nothing about the next one.
  The gate is structural, as `human_gate` already is for a wrong human token (`write.rs:101-114`). Today nothing
  restricts which field an agent may set (`write_literals` has no per-field list, `:284-445`), and judge-once guards
  only the judged fields (`:322-350`).
- **Why this is worth three contract-list edits.** The alternative keeps the files untouched and relies on review. The
  ruling is a promise to the student that Knowlu will not plan their day; a promise that one new `write` call could
  break in silence is the kind the contract list exists for.
- **Where the gate sits, and what is below it.** The gate covers `write_literals`, `create` and `reassert`, the
  three `write.rs` functions that journal a field. Below them is raw surgery: `ingest::update_frontmatter_fields`
  is `pub` (`engine/src/ingest.rs:118`) and writes a line with no record and no gate. That level is held by
  CLAUDE.md's "every note write goes through `write`", not by this gate. Its non-test callers today are three:
  `write_literals` itself (`engine/src/write.rs:402`), `passes::verify_tail` (`engine/src/passes.rs:234`) and
  `ids::ensure_ids` (`engine/src/ids.rs:160`, which writes `id` only). Test 8's scan fails if a fourth appears.
- **What the gate does not cover, and why that is right.** A student who edits `planned:` in a text editor is
  journaled as the student by `passes::detect_external` (`engine/src/passes.rs:259-362`): it is their hand.
  `passes::verify_tail` (`:184-244`) re-applies an already-journaled write and adds no record.
- **The tests that prove it** (§7, tests 5-10): an agent `write set … planned=…` is refused with the note's bytes and
  the journal's bytes unchanged, for each of the thirteen `agent:` actor constants the crate declares besides
  `sync::ACTOR`, plus one made-up name (the gate is a prefix test, so a later actor needs no new row); the same for
  `system:`; sync's echo is allowed; a tripwire that `sync::ACTOR` is the actor of a write context only inside
  `sync.rs`, and that raw surgery gains no caller; a whole slot run on a vault with planned work adds no `planned`
  record; and a pulled `planned` record made by an agent is refused before the journal.
- **Recommend:** as decided.

**D3. One engine entry point, `planned`, makes every placement, and every refusal is the engine's.**
- **Decided:** a new module `engine/src/planned.rs` holds the grammar, the checks and one function that applies a
  request. Two callers:
  - the subcommand `knowlu-engine planned --vault <v> --set <file> [--now YYYY-MM-DDTHH:MM] [--via dashboard]`, for
    tests, the live proof and anyone at a terminal (§4);
  - one new console command, `plan_task`, in `app/src/commands.rs`. It calls the same function in-process inside
    `mutate` (`:185-200`), as `remove_lane_date_inner` calls its engine function (`:340-345`), with
    `console_ctx(vault)` (`:161-165`). It passes the page's request through untouched and returns the engine's
    answer. `commands.rs` computes nothing and refuses nothing of its own.
- **Four requests** (shapes in §4): place at an exact time (this is also move and resize: each sends the whole value);
  place for today, engine picks the time (Home's "Add to today"); place a suggestion (a free window's "Add to
  calendar"); clear.
- **The refusals, in this order, each a named line, each leaving no note byte and no journal record:**
  1. The request does not parse, has an unknown key, or mixes two forms.
  2. `config/actor.yaml` is bad (the existing named error, `journal.rs:184`).
  3. The target is not an active task under `tasks/`. A done or archived task is refused.
  4. The value is malformed: a `start` that is not strict `YYYY-MM-DDTHH:MM`, `minutes` outside 15-1440, or a block
     that runs past midnight.
  5. The block is already over: its end is at or before now. (A block that began a few minutes ago and ends later is
     allowed; the student is saying "I am doing this now".) One exception keeps Undo honest: a value equal to the one
     the note held just before the student's last `planned` write, read from the journal, is always allowed back.
  6. The block overlaps a hard commitment on that date: a confirmed note with `level: hard`, or a class from the week
     template. A meeting the student said No to in v0.4.8 is not busy and does not refuse.
- **Allowed, and said:** over a soft commitment the write goes through and the answer names what it overlaps
  (`VISION.md:36-39`). An optional commitment is never busy (`engine/src/commitments.rs:109-133`). An event from a
  calendar that no commitment covers does not refuse. Two planned blocks may overlap; the Calendar already lays
  overlapping things side by side (`app/static/js/pages/calendar.js:221-232`).
- **A block after the task's due date is allowed.** Overdue work is exactly what a student places.
- **Never gated by entitlement.** It is a write of the student's own, like `write` (CLAUDE.md, "The engine gates
  itself").
- **No sync run lock**, the same as `set_fields` today (`commands.rs:185-200`). The lock refuses without waiting
  (`app/src/week.rs:122-133`), so taking it would make a drag fail whenever a slot's sync is running. The known gap
  this leaves is v0.4.8's §10 item 10 (`docs/specs/2026-12-02-calendar-own-things-design.md:953-958`); it gets one
  fix for both, outside this release.
- **Why the hard check needs v0.4.8.** A commitment span carries no level today
  (`engine/src/weekcal.rs:28-37`); v0.4.8's E-4b edits the same struct and makes a skipped meeting not busy (v0.4.8
  plan `:285`, `:317`). The hard check is built on that (§9, task W-2).
- **Why a subcommand as well as the app command.** Every other write the app makes can be driven from the engine's
  command line, which is how the tests and the live proof check it without a window.
- **Recommend:** as decided. The names `planned` and `plan_task` are working names; the plan may change them.

**D4. Placed work takes its window out of today's free time and its task out of the suggestions. Nothing else moves.**
(Roadmap `:1459-1460`.)
- **Decided, "in effect":** a `planned` value is in effect when it parses, its task is active, and its date is today
  or later. It is judged by date, never by the minute.
- **Decided, the rule, in the fitting of today's work** (`engine/src/ranking.rs:331-404`):
  1. Every block in effect dated today is cut out of today's free blocks before anything is fitted. A piece left
     shorter than the calendar's minimum block is dropped, as it is today (`engine/src/weekcal.rs:400-403`).
  2. A must-do task planned today reserves only what its block does not already cover: its need (`:344-348`) minus
     the block's hours, never below zero.
  3. A block planned today for a task that is not must-do spends the day's effort budget by its length, as a
     recurring item does (`:352-355`).
  4. A task with a value in effect, today or on a later day, is left out of the list the suggestions are drawn from
     (`rest`, `:340`). It is never suggested while its block is ahead.
  5. `the_day.open_hours` is worked out from the cut blocks:
     `round1(Σ hours of today's free blocks after the cut and the minimum filter − the recurring hours)`, floored at
     0, as `surface.rs:1286` does today from `capacity(today)`, which is that same sum before any cut
     (`engine/src/weekcal.rs:461-463`). So a leftover piece dropped for being under the minimum counts as taken out:
     it was never free time the page could show. With no block in effect today the sum is `capacity(today)` and the
     value is today's.
- **Decided, what does not change:** pressure, slack, capacity, the must-do split (`:284-296`), the deadline order
  and its timeline (`plan_at`, `:185-249`). A task's place in the order is the same with or without a block.
- **Why the order does not move.** `planned` says when the student means to work, not whether the work fits. If a
  block changed capacity it would change slack, flip tasks in and out of Must do, and reorder the page because the
  student dragged something. That is Knowlu fitting work around the student's plan, which ruling 45 turns down.
- **Why by date.** `rank --today` runs with no moment (`engine/src/cli.rs:1632-1633`). A rule by the minute would
  give `today.md` and the console different suggestions from the same vault. The cost: a block that ended an hour
  ago, unchecked, keeps its task out of today's suggestions until tomorrow. The block itself is still on the
  Calendar, unchecked, in the student's sight.
- **Deterministic.** The inputs are the vault's notes and the day. No clock beyond the day, no model. The same vault
  with the same `planned` values gives the same suggestions (roadmap `:1497-1498`).
- **Where it is wired.** The fitting gains a variant that takes the day's placed blocks; the present function calls
  it with none, so its other callers and the golden test (`ranking.rs:446-461`) see no change. Three callers pass the
  blocks: the console's load (`engine/src/surface.rs:258`), `rank` for `today.md` (`cli.rs:641`), and the "what
  moved" line (`engine/src/commitments.rs:5498-5512`), so all three count the same suggestions.
- **`today.md` keeps its format.** Its Recommended list follows the same rule. It gains no planned-work section in
  this release (§10 item 6).
- **Recommend:** as decided.

**D5. What Knowlu recommends is shown as a suggestion: from the existing fitting, written nowhere, never a block.**
- **The ruling, whole** (ruling 45, roadmap `:201-205`): "I don't want to fit work into free time. It should be shown
  what's recommended on the app's calendar, but we shouldn't be adding that into the calendar. Keep what the student
  placed in the Knowlu calendar."
- **The reading this spec builds on** (the controller's, roadmap `:1443-1445`; Q1 asks Quinn to confirm it):
  recommended work is shown on the app's calendar as a suggestion and never added as a block; only work the student
  placed is kept, in `planned`.
- **Decided, the source:** the engine's fitting of today's work (`engine/src/ranking.rs:331-404`), as D4 changes it.
  It already reaches both pages: each of today's free blocks carries its `takes`
  (`engine/src/surface.rs:1191-1208`), which Home's Free time panel draws
  (`app/static/js/pages/home_aside.js:198-214`), and Home's Recommended rows are the same takes in rank order
  (`surface.rs:1102-1127`). A take keeps a title and hours. It gains no id, no start and no end (roadmap
  `:1456-1458`). (Q2 asks whether the fitting stays.)
- **Decided, written nowhere:** `surface` never writes, and no run stores a take. A suggestion exists only in the
  answer to a poll and is worked out again at the next one.
- **Decided, drawn so it cannot be taken for a block.** Four properties, each pinned by a page test (§7, test 30):
  1. A suggestion is a line of text listed at the top of a free window, in the engine's order. No time positions it
     or sizes it. It shows a title and a length ("45 min"), never a start or an end.
  2. It carries the word "Suggested" and exactly one control, "Add to calendar".
  3. It has its own class name and shares none with a planned block: no class-colour fill, no check control, no
     drag, no resize handle.
  4. Today only. The engine fits today alone, so no other day shows one.
- **"Do today" items are not drawn on the Calendar**, as blocks or as suggestions (roadmap `:1456-1457`,
  `:1491-1493`). They get "Add to today" on Home (D8).
- **The words** "Suggested", "Add to calendar" and "Add to today" are working words. Final wording is in the
  pre-pilot pass (§11).
- **Recommend:** as decided, on Q1-Q3.

**D6. The read model gains one region, `planned`, omitted when empty. No reference is regenerated.**
- **Decided:** `State` (`engine/src/surface.rs:2406-2449`) gains `planned`, a list with
  `#[serde(skip_serializing_if = "Vec::is_empty")]`, built on every view.
  - A row: `id`, `title`, `course` (left out when the task has none, as a closed row does, `:1862-1865`), `date`,
    `start` and `end` (`HH:MM`), `minutes`, `status` and `progress_pct`, and `over` (the titles of soft commitments
    it overlaps, ordered by the commitment's start that day, then by title; left out when empty). The order is fixed
    so `revision` and every byte comparison never depend on how the commitments were iterated.
  - `status` and `progress_pct` are named as a task row names them (`:742`, `:747`). The shared check control reads
    exactly `id`, `course`, `status`, `progress_pct` and `title` from the row it is given
    (`app/static/js/kit.js:107-112`), and its Undo puts back the progress the row carried (`:216`, `:228`). A row
    with only a done flag would make Undo reset a half-finished task to 0.
  - Listed: every active task whose `planned` parses, on any date, past dates included. Also each done task still on
    the closed-this-week list (`:1891-1900`) whose `planned` parses and whose date is today or earlier.
  - Order: date, then start, then id.
- **Why the three references stay byte-identical.** No fixture vault holds the field: a search of
  `engine/tests/fixtures/**` for `planned` finds nothing. So the region is empty and omitted on every view, the way
  `courses` and `grades` are (`:2439-2445`; constraint 6, roadmap `:531-533`). With no block today, D4's fitting is
  today's fitting, so `the_day`, `recommended` and every other region keep their bytes. The proof is
  `engine/tests/surface_oracle.rs`'s three tests (`:38-40`), green and unedited.
- **Why every view and not only the horizon views.** The roadmap's first choice was horizon-only (`:1474-1476`). Home
  polls the today view (`app/static/js/router.js:24-25`, `:52`) and must show a block the student has just added
  from Home. Constraint 6 allows either way of keeping the bytes; omit-when-empty is the one Home can use.
- **What changes for a vault that has a block today, and only for such a vault:**
  - `the_day`'s free blocks are the cut ones, and their `takes` are fitted after the cut (`:1191-1208`);
  - `the_day.open_hours` (`:1286`) is worked out from the cut blocks (D4 rule 5);
  - `recommended.rows` no longer holds a planned task;
  - the planning-window preview lists the cut takes. `preview_window` builds the today view through the same load
    (`app/src/week.rs:41-49`; `engine/src/surface.rs:2463-2487`, which calls `load_at`), and its page lists the
    takes of every block in that state (`app/static/js/carried/week.js:141-142`). So a task planned today or later
    leaves that list too, as it leaves Home's and the Calendar's suggestions. `week.js` needs no edit, and no task
    edits it.
- **What keeps its shape:** `TakeView` (`:1152-1157`), `DayBlock` (`:1158-1167`) and `Row` (`:730-763`). A planned
  block is **not** added to `the_day.blocks`. Three page scripts read that array, and each picks by kind name or
  reads only takes: Home keeps `class` and `busy` for its schedule (`app/static/js/pages/home_aside.js:158`,
  `:181`) and `free` for Free time (`:211`); the Calendar keeps `busy` (`app/static/js/pages/calendar_data.js:91`);
  the preview lists takes (`week.js:142`). A block of a fourth kind would be dropped by Home and the Calendar without
  a word, and would still move Home's now mark, which reads `d.blocks[0].start` whatever its kind
  (`home_aside.js:175`). A region of its own is drawn only where a page asks for it: on the Calendar (K-1) and in
  Home's schedule (D8, K-2).
- **Suggestions need no new region:** they are `the_day`'s takes. A take has no id, so a free window's "Add to
  calendar" names it by window, position and title, and the engine finds the task (D8).
- **The alternative, turned down:** give `TakeView` an `id` and regenerate all three references in a commit that
  says why. Their rule allows it, and the roadmap keeps it as the fallback "if the page cannot be built that way"
  (`:1477-1478`). The page can be built without it, so nothing is regenerated.
- **Cost.** The region rides every poll and enters `revision` (`:2547-2558`), so a placement repaints the open
  pages, which is wanted. It holds at most one row per task.
- **Recommend:** as decided.

**D7. After the student sets it, Knowlu never changes `planned`. Readers stop counting it when it no longer applies.**
- **Check-off on a block (F-05).** The block carries the shared control, `KnowluKit.checkHtml`
  (`app/static/js/kit.js:107-112`). Its one handler (`:113-126`) sends `set_fields {progress: 100, status: "done"}`
  with the Done/Undo toast (`:215-226`), as everywhere else. No new write exists for it.
- **When the task is done** (by the student here, on another computer, or by completion detection): the `planned`
  line stays in the note. The block is drawn done for as long as the task is on the closed-this-week list, seven
  days (`surface.rs:1891`, `:1901`), then is no longer drawn. A done task is not active, so its block takes nothing
  out of free time (D4).
- **A done block offers only its check.** It has no drag and no resize handle, and its side panel shows its time as
  text with the check: no start or length field and no "Remove from calendar". Refusal 3 refuses every request on a
  task that is not active, a clear included, so any of those controls would only ever fail. Un-checking re-opens the
  task, and the block is editable again. *Why not allow a clear on a done task instead:* its Undo would put the
  value back, which is a placement on a done task, so refusal 3 would need a second exception for Undo's sake. A
  done block costs nothing, and it leaves the Calendar after seven days. Decided here (§12).
- **Done before the block's day:** a done task's block dated after today is not listed (D6). If the student re-opens
  the task, the block is back, because the line never left.
- **When the due date passes:** nothing changes. The block stays; the task is overdue by the usual rules.
- **When the day ends and the task is not done:** the block stays on its day, now in the past, and is drawn as past.
  From the next day the value is no longer in effect (D4), so the task may be suggested again. The student can drag
  the old block forward, which is a move, or leave it.
- **When the task is archived or deleted:** the block is no longer drawn. The line stays in the archived note.
- **Undo.** Every place, move, resize and clear shows the kit's toast with Undo (`kit.js:74-96`), v0.4.8's D9
  pattern. Undo sends the previous value back through the same command (the page keeps the row it held, §4), or clears
  when there was none. D3's exception lets a value that is now in the past come back.
- **Why Knowlu never clears a stale line.** Clearing is a write, and any write of `planned` by Knowlu breaks D2. The
  student can hold one rule: only I change my plan. A stale line costs nothing, because every reader ignores a
  value that is not in effect.
- **Recommend:** as decided.

**D8. Home's "Add to today" and a free window's "Add to calendar": the student presses, the engine picks the spot.**
- **"Add to today" (F-06)** sits on a task row in Do today and in Recommended, and is absent on a task already
  planned today. A task whose block is on a later day keeps the button (only a Do today row can be one, since D4
  rule 4 keeps such a task out of Recommended). A task holds one block (D1, Q5), so the press moves that block to
  today; the toast names the move ("Moved from Thu 14:00 · Undo"), from the row the page held, and Undo sends that
  row back (D7). Q8 asks Quinn. It sends "this task, today". The engine picks by the rules below. Every time is a
  vault-local wall time on today's date, and every length is whole minutes.
  1. **Now, on the quarter hour.** `nowQ` is now with its seconds dropped, raised to the next :00, :15, :30 or :45;
     a minute already on one stays (14:10 gives 14:15; 14:15 stays 14:15). The free blocks are today's after D4's
     cut and the minimum filter, in order, and the fitting is D4's over those blocks, the same one the page shows.
  2. **The task has a take in today's fitting.** Let `W` be the free block at the take's `block_index`. What was
     spent of `W` before this take is `W.hours − take.block_before` (`engine/src/ranking.rs:363`, `:395`):
     the must-do hours, recurring hours and earlier takes in `W`, front to back, as `consume` and the takes loop
     spend it (`:299-308`, `:344-355`, `:358-390`). That many hours, times 60, rounded to the nearest whole minute,
     then raised to a multiple of 5 (one already on a multiple stays), is the offset. The start is
     `max(W.start + offset, nowQ)`. The end is `min(start + len(take.hours), W.end)`. If the end is at least 15
     minutes after the start, that is the block. If not, rule 3 decides.
  3. **Otherwise** (a must-do task, one the fitting did not reach, or rule 2 left under 15 minutes). The length `L`
     is `len` of the remaining hours capped by the task's session slice when it has one (`slice_hours`, as at
     `:369-371`), or 45 minutes when no estimate is left (remaining hours 0;
     `MIN_SESSION_HOURS`, `:20`). For each free block `B` in order: the start is `max(B.start, nowQ)` and the end is
     `min(start + L, B.end)`. The first `B` that leaves at least 15 minutes gives the block.
  4. **`len(h)`**, the one rounding: `h × 60`, rounded to the nearest whole minute, then to the nearest multiple of
     5, never under 15. Whole minutes never fall halfway between two multiples of 5 (0 to 2 round down, 3 and 4
     round up), so no tie rule is needed. A two-decimal hour value is a multiple of 0.6 minutes, which is why the
     whole minute comes first: 1.29 h is 77.4 minutes, 77, then 75.
  5. **Nothing fits.** If no block leaves 15 minutes, or `nowQ` reaches midnight, the request is refused by name
     ("no free time is left today") and nothing is written.
  - *Worked example, rule 2* (test 21): `W` is 13:00-17:00 (4.00 h). A must-do task spent 1.00 h of it and an
    earlier take 1.50 h, so `block_before` is 1.50 and the offset is 150 minutes: 15:30. Now is 14:10, so `nowQ` is
    14:15. The start is `max(15:30, 14:15)` = 15:30. The take is 1.50 h, so `len` is 90 and the end is 17:00: the
    block is 15:30 for 90 minutes. At 16:40 (`nowQ` 16:45) the same take gives 16:45 for 15 minutes. At 16:50 (`nowQ`
    17:00) it leaves 0 minutes, and rule 3 decides.
  - *Worked example, rule 3* (test 21): a must-do task with 2.00 h left and a 1.50 h slice, so `L` is 90. Free
    blocks 09:00-09:50 and 15:00-18:00, now 08:05 (`nowQ` 08:15). The first block gives 09:00 for 50 minutes. At
    09:35 (`nowQ` 09:45) the first leaves 5 minutes, so the second gives 15:00 for 90 minutes.
- **"Add to calendar" (F-07)** sits on each suggestion, on Home's Free time panel and on the Calendar. It sends "the
  take at this position in the window that starts at this time, with this title". The engine runs the same fitting,
  finds that take, checks the title, and places it by rule 2, with rule 3 when rule 2 leaves under 15 minutes. If
  the suggestions changed since the page was drawn, it is refused by name; the answer carries the fresh state
  (`app/src/commands.rs:182-200`) and the page redraws.
- **A drag from the Calendar's Due lane** sends the task and the start it was dropped on, with no length, on any
  date, inside or outside a free window or the planning-day window.
  - If the start lies inside a hard commitment on that date, refusal 6 applies (D3).
  - Otherwise the length is rule 3's `L`, and the end is
    `min(start + L, the start of the next hard commitment that date after start, midnight)`. A soft commitment, an
    event from a calendar and another planned block do not shorten it; a soft overlap is named in `over` (D3).
  - If that leaves under 15 minutes, the request is refused by name ("fewer than 15 minutes before <title> at
    HH:MM", or "before midnight") and nothing is written (§4).
  - The other refusals of D3 apply as to any placement.
  - *Worked examples* (test 23), with `L` 90: a drop at 15:00 on a later date with a hard class at 16:00 gives 15:00
    for 60 minutes; a drop at 15:50 there is refused, 10 minutes before the class; a drop at 23:30 gives 30 minutes,
    ending at midnight; a drop at 14:00 over a soft 14:00-15:00 gives 90 minutes, with that commitment in `over`.
- **Where Home shows a planned block.** Home's day schedule lists today's rows of the `planned` region (those whose
  `date` is today) beside its classes and busy blocks, in start order. A row shows the title and its time, the titles
  in its `over` when it has any (D3, "Allowed, and said"), and carries the shared check (`KnowluKit.checkHtml`, `app/static/js/kit.js:107-112`); a done task's row is drawn done. The
  schedule's "N earlier" fold, its past and next marks and its now mark count a planned row as they count a class or
  busy block (`home_aside.js:156-192`). Home offers no drag, resize or Remove: moving is the Calendar's. *Why:* §1
  item 8 promises the student sees the block, and Home's day schedule is where a student reads today's times. A toast
  alone would leave a gap in the schedule where the work is. Decided here (§12).
- **Why the engine picks, not the page.** `commands.rs` computes nothing, and Home's script says the same of itself
  (`app/static/js/pages/home.js:3`). A spot worked out in a page could not be tested against the vault or refused
  by the engine.
- **Why this is still the student's act.** Nothing is placed without the press (roadmap `:1466-1467`). The write is
  journaled as the student's, the block can be moved at once, and Undo takes it back. (Q3 asks Quinn to confirm
  "Add to calendar" stays; Q6 asks about the spot.)
- **Recommend:** as decided.

**D9. Move and resize change `planned` and nothing else. Only planned blocks can be dragged.** (Ruling 35: resizing a
Calendar block is in v0.5.0, roadmap `:161-165`; the reading at `:1482-1486`, which Q4 asks Quinn to confirm.)
- **Move (F-01):** the same length at a new start, on the same day or another. One write of the whole value.
- **Resize (F-02):** the same start with a new length. One write of the whole value.
- **Resize never touches the task's estimate.** `effort_hours` is a judged field (`engine/src/provenance.rs:52-59`). A
  resize that rewrote it would be journaled as the student setting the estimate, and judge-once would then freeze
  it against every later judgment (`engine/src/write.rs:322-350`). How long the student plans to sit down today and
  how much work the task holds are two different facts.
- **A commitment the student made** changes its days and times through v0.4.8's edit, on the Calendar's own side
  panel: v0.4.8's spec gives "Details of any commitment" an edit of days, start, end and room
  (`docs/specs/2026-12-02-calendar-own-things-design.md:402`), and its plan puts days and times on the Calendar's
  panel (U-1), not in the Details drawer (v0.4.8 plan P5, `docs/plans/2026-12-02-v048-calendar-own-things-plan.md:174-178`).
  This release gives it no drag handle. *Why:* most
  commitments repeat, and dragging one Tuesday's shift would rewrite every Tuesday. The roadmap's words ("changes
  its end time through v0.4.8's edit", `:1485`) allow either reading; Q4 names this one.
- **A class or event that came from a source** cannot be moved or resized. It is corrected through v0.4.8's "change a
  class's time".
- **Every drag has a path without a pointer.** A planned block opens the Calendar's side panel
  (`app/static/js/pages/calendar.js:378-385`) with its start, its length, "Remove from calendar" (a clear) and the
  check. A Due-lane row of an active task (today a check and a title button, `calendar.js:195-196`) gains a "Plan…"
  control that opens the same panel with a start (day and time) and a length; it sends §4's first shape, or its
  second when the length is left empty, so the engine sets the length as for a drop (D8). Those fields send the same
  request a drag sends. *Why:* a keyboard user can do everything, and the live proof can run without any pointer
  event. A done task's block offers only the check (D7), and a done task's Due-lane row has no "Plan…". Q9 asks
  Quinn whether "Plan…" stays; without it, this promise narrows to moving a block already placed.
- **The page snaps a drag to 15 minutes.** The engine accepts any whole minute (D1); the snap is the pointer's, not a
  rule about the vault.
- **The read-only pin is rewritten, not deleted.** `calendar_is_read_only` (`app/tests/ui_calendar.rs:119-145`) bans
  drag, resize and editing. v0.4.8 renames it `calendar_writes_only_through_its_commands` and keeps those bans
  (v0.4.8 plan `:96-98`, `:181-185`). This release adds `plan_task` to the commands that test allows, and lifts
  exactly these, saying so in the test: `pointermove` and `setPointerCapture` in the scripts; `ns-resize`,
  `cursor: grab`, `is-ghost` and `is-mov` in the stylesheet. It keeps `mousemove`, `dragstart`, `draggable` and
  `contenteditable` banned, and adds a pin that the pointer handlers attach only to a planned block of an active
  task and to a Due-lane row.
- **Recommend:** as decided.

**D10. `planned` syncs like any other task field. Two desktops: the later write wins and the other is kept in the
journal.**
- **Decided:** nothing new is built for sync. The student's `set` record and the note travel as every task field
  does. `planned` is a plain field name, which the record check accepts (`engine/src/sync.rs:848-877`).
- **On the second desktop** the pulled record is appended to the journal as it was made, and the value is put into
  the note by `write_literals` under `sync::ACTOR`, which leaves an echo record that is never pushed
  (`sync.rs:2052`, `:2062-2072`). D2's exception is what lets that write through.
- **When both desktops set it before syncing:** the later write wins on both. Because `planned` is not a field a card
  can carry (`sync.rs:2036`; `engine/src/approvals.rs:43-53`), no card is filed. The desktop whose own write was
  earlier takes the later value, and its run names it: "both machines set `planned`; the later write won and the
  other is in the journal" (`sync.rs:2043-2047`). The desktop whose own write was later keeps its value and prints
  no line. That follows from `apply` calling `reconcile::resolve` with the roles reversed (`sync.rs:1939`, `:2021`:
  this desktop's note and records as upstream, the pulled records as local), so the "local" write that wins at
  `reconcile.rs:147-152` and enters `resolution.apply` is the pulled one. Each desktop keeps the losing value as a
  superseded record (`sync.rs:2055-2061`; `reconcile.rs:154-163` makes one on every conflict, whichever side wins).
- **Why no card.** A card asks the student to choose between two values some time later. For a block of time on a
  day that may already have passed, the later act is the answer, and the student can drag it again.
- **It must never join `AMENDABLE_FIELDS`.** That list is what lets an agent propose a value. A test pins it (§7,
  test 3).
- **Two desktops in different time zones.** `start` is wall time in the vault's zone, and the zone lives in
  `config/ingest.yaml` (`engine/src/cli.rs:122-130`), which is not a synced note folder
  (`engine/src/ids.rs:23-24`). So each desktop reads the block at the same wall time in its own vault's zone, as it
  already reads `due`. Decided: no change in this release.
- **No `cloud/` change and no migration.** The server checks a record's keys, `op` and `actor`
  (`cloud/supabase/functions/_shared/sync_rows.ts:59`, `:90-92`); no per-field list was found (`unverified` beyond
  those lines, §10 item 4).
- **What leaves the device:** the times a student planned to work on a task now go to their account with the task
  note. §11 lists the sentences this bears on.
- **Recommend:** as decided.

**D11. H-24, the zone split: `rank` takes its day from the vault's zone.**
- **Found.** In `rank`'s run, the moment comes from the vault's zone and the day from the machine's
  (`engine/src/cli.rs:436-437`):

  ```
  let now = local_now(vault);
  let system_today = Timestamp::now().to_zoned(TimeZone::system()).date();
  ```

  `local_now` reads the vault's zone (`:155-157`, `:122-130`). With no `--today` and no `--now`, `rank_clock` returns
  that day and that moment together (`:1634-1635`). When the two zones are on different dates (near midnight, or a
  laptop carried to another zone), the moment is not on the day. The deadline order then turns itself off for the
  run (`docs/plans/2026-10-24-evening-ranking-plan.md:107-111`, where this was ruled a follow-up), and `today.md` is
  written for a different date than the console shows, because `surface` already takes its day from the vault's
  zone (`engine/src/main.rs:493-503`).
- **Decided, the fix:** the default day is the date of `now`, the vault-zone wall clock. One line: `run` passes
  `now.date()` where it passes `system_today`, and `rank_clock` keeps its signature, so
  `rank_clock_resolves_the_day_and_the_moment` (`:1627-1652`) keeps its assertions. `--today` and `--now` behave as
  before. After it, `cli.rs`'s non-test code names `TimeZone::system()` nowhere (`:437` is its one use today).
- **Decided, a seam for the test.** `local_now` (`:155-157`) gains a sibling that takes the instant, so the wall
  clock of a vault can be read at a fixed moment: `wall_at(vault, instant)`, a working name, with `local_now(vault)`
  as `wall_at(vault, Timestamp::now())`. Test 27 drives the seam with one instant and two vault zones, and never
  changes the machine's zone, which is read once for the whole process and would race every other test.
- **Found beside it, and not fixed here.** The follow-ups this release carries are the E1 row's (`HANDOFF.md:304`:
  the zone split and aligning `surface --now`'s parse), which the roadmap files as H-24 (`:614`, `:1487`, `:2048`).
  They name `rank`'s day and `surface --now` only. Other commands also take
  a day from the machine's zone through `jiff::Zoned::now()`: `coursework` (`engine/src/coursework.rs:401`,
  `:1914`), `judge`'s enrich pass (`engine/src/enrich.rs:424`, `:587`, `:1027`), `ingest`
  (`engine/src/ingest.rs:778`) and the day a proposal card is dated (`engine/src/write.rs:427`, a contract-list
  file). None of them reads `planned`, so none can disagree with D4. They are listed for Quinn's follow-up list
  (§10 item 8), not changed in this release.
- **Also changed, words only:** the help text for `rank --today` and `surface --today` ("the system date",
  `main.rs:30`, `:60`) and the reference's "else the machine's date" (`docs/reference/engine-commands.md:15`).
- **Why it rides here.** D4 judges a planned block by the day. If `rank` and `surface` can disagree on the day, they
  disagree on which blocks are in effect.
- **Recommend:** as decided.

**D12. H-24, the `--now` parse: `surface --now` is as strict as `rank --now`.**
- **Found.** `rank --now` parses with one exact format, `%Y-%m-%dT%H:%M` (`engine/src/cli.rs:340`), refuses a bare
  date, a bare time, seconds, a space for the `T` and words (`:1645-1649`), and exits 2 with "--now must look like
  YYYY-MM-DDTHH:MM" (`:109-111`, `:95`; pinned by `engine/tests/evening_rank.rs:104`). `surface --now` parses with
  the date library's general reader (`engine/src/main.rs:497`):

  ```
  n.parse::<jiff::civil::DateTime>().and_then(|d| d.to_zoned(tz.clone()))
  ```

  A value that reader refuses already exits 2, with a different line ("bad --now", same line of `main.rs`). Exactly
  which extra forms it accepts was not run (`unverified`, §10 item 9). Its help line already promises the strict
  form (`main.rs:63`).
- **Decided, the fix:** one parser, taken out of `rank_clock`, used by `rank --now`, `surface --now` and the new
  `planned --now`. A value it refuses exits 2 with `rank`'s line, before anything is read. The five forms `rank`'s
  test refuses (`cli.rs:1645`) are refused by `surface` too, and the single-digit form `rank` accepts (`:1640-1643`)
  is accepted by both.
- **Who it could break: nobody found.** Every caller in the repository already passes the strict form
  (`engine/tests/surface_oracle.rs:17`, `engine/tests/named_issues.rs:18`,
  `engine/tests/deadline_order_oracle.rs:85`, `engine/tests/evening_rank.rs:115`,
  `scripts/ui-fixture/make_base_courses.py:44`). The app passes no `--now`; it builds state in-process
  (`app/src/commands.rs:27-30`). The references' own recipe uses the strict form
  (`engine/tests/surface_oracle.rs:10`), so they are untouched.
- **Recommend:** as decided.

## 3. Vault bytes

**The one new line**, in a note under `tasks/` (a made-up task):

```
---
id: task_0a1b2c3d4e
title: "Problem set 4"
course: cs-100
due: 2026-12-11T23:59
effort_hours: 3.0
status: active
progress: 0
planned: {minutes: 90, start: '2026-12-09T14:00'}
---
```

- **Placed:** the line is added last, just above the closing `---`. That is the existing surgery's rule for a key the
  note does not hold yet (`engine/src/ingest.rs:109-112`), and test 1 pins it.
- **Moved or resized:** that one line is replaced. No other byte of the note changes.
- **Cleared:** the line reads `planned: null`. It is not removed.
- **Done, overdue, day over:** the line is untouched (D7).

**The journal record** is the ordinary `set` record `write_literals` makes (`engine/src/write.rs:353-360`): `op: set`,
`field: planned`, the note's `id` and path, `old` and `new` as JSON (`null` or `{"minutes": 90, "start":
"2026-12-09T14:00"}`), `actor` the vault's own token, `via: dashboard`. It is written through `ledger::dumps_value`
like every record. No new `op`, no new `via`, no new actor (`engine/src/journal.rs:30`, `:34`).

**What gains nothing:** `state/` (no new file; `today.md` keeps its format), `state/calendar-series.json`,
`commitments/`, `approvals/` (no card kind), run records, ledgers. No new folder.

**Existing vaults:** a task with no `planned` line reads exactly as before. There is no migration and no backfill.

## 4. Commands

### `knowlu-engine planned`

```
knowlu-engine planned --vault <v> --set <file> [--now YYYY-MM-DDTHH:MM] [--via dashboard]
```

- **`--set <file>`** is a JSON object in exactly one of five shapes (D3's four requests; the first comes with a
  length or without one). `task` is a task's `id`.

  | Request | Shape | Used by |
  |---|---|---|
  | Place at a time | `{"task": "<id>", "start": "YYYY-MM-DDTHH:MM", "minutes": n}` | drop, move, resize, the panel's fields, Undo |
  | Place at a time, engine sets the length | `{"task": "<id>", "start": "YYYY-MM-DDTHH:MM"}` | a drag from the Due lane, or its "Plan…" with no length (D8, D9) |
  | Place today, engine picks | `{"task": "<id>", "fit": "today"}` | Home's "Add to today" (D8) |
  | Place a suggestion | `{"take": {"window": "HH:MM", "index": n, "title": "…"}}` | a free window's "Add to calendar" (D8) |
  | Clear | `{"task": "<id>", "clear": true}` | "Remove from calendar", Undo of a first placement |

  `window` is the free window's start as the read model gives it (`engine/src/surface.rs:1196`); `index` counts that
  window's takes from 0.
- **`--now`** pins the clock for the "already over" check and for "today". Strict, D12's parser. Without it, the
  vault's wall clock (`engine/src/cli.rs:155-157`). There is no `--today`: the day is `--now`'s date.
- **`--via`** defaults to `dashboard`, from `journal::VIAS`.
- **No `--actor`.** The writer is always the vault's own token (`engine/src/journal.rs:184`). `clap` refuses the
  flag, as v0.4.8's `--add` and `--skip` do.
- **Reads:** the request; `config/actor.yaml`; the task's note; `commitments/`, the week template and the
  planning-day note for the hard check; the journal for the Undo exception (D3); and, for the two requests where
  the engine picks, what `surface` loads to fit today (`surface.rs:232-267`). The cut of today's placed blocks
  reaches that fitting through `load_at` (`:258`) only once S-1 lands, so `planned.rs` computes no fitting of its
  own and N-2 merges after S-1 (§9).
- **Writes:** at most one journal record and one line of one note, through `write_literals`, journal first.
- **Prints** one JSON object through `ledger::dumps_value`:

  ```
  {"changed": true, "id": "task_0a1b2c3d4e", "over": [], "path": "tasks/problem-set-4.md", "planned": {"minutes": 90, "start": "2026-12-09T14:00"}, "was": null}
  ```

  `over` names each soft commitment the block overlaps, ordered by the commitment's start that day, then by title
  (D6). `was` is the value before this write. `changed` is false, and nothing was written, when the note already
  held the value.
- **Exits:**

  | Exit | When | Written |
  |---|---|---|
  | 0 | placed, moved, resized, cleared, or nothing to do | one record and one line, or nothing |
  | 2 | the request file is missing, is not JSON, has an unknown key or mixes shapes | nothing |
  | 2 | `--now` is not strict `YYYY-MM-DDTHH:MM` (D12's line) | nothing |
  | 2 | `config/actor.yaml` is bad (the reader's named line) | nothing |
  | 2 | `task` is not an id, or names no note | nothing |
  | 2 | the note is not an active task under `tasks/` ("is done", "is not a task") | nothing |
  | 2 | `start` or `minutes` is malformed, or the block runs past midnight | nothing |
  | 2 | the block is already over (its end is at or before now), and it is not the Undo value | nothing |
  | 2 | the block overlaps a hard commitment; the line names the commitment and its times | nothing |
  | 2 | a start sent with no length leaves fewer than 15 minutes before the next hard commitment or midnight (D8); the line names which | nothing |
  | 2 | `fit: today` and no free time is left today | nothing |
  | 2 | `take` names a suggestion that is no longer there, or whose title differs | nothing |
  | 1 | the write itself failed: a locked or unreadable note, a full disk, a note the write path cannot edit; the line is `write`'s own error | at most one journal record and no note byte (below) |

  Each refusal is one line on stderr, `knowlu-engine: planned: <reason>`. "Nothing" means no note byte and no
  journal record; test 12 compares both trees before and after, for every exit-2 row.
- **Never:** a network call, a model call, an entitlement gate, a second note touched.
- **A write failure exits 1,** as `RunError::Io` does (`engine/src/cli.rs:95-96`), with `write`'s error as the line.
  A failure before the journal (the note cannot be read or edited) writes nothing. A failure after it (the record
  is appended, then the note's line cannot be written, `engine/src/write.rs:396-403`) leaves one record and no note
  byte, and the next `rank` run's `passes::verify_tail` re-applies it without a new record
  (`engine/src/passes.rs:184-244`, run at `cli.rs:469`). The page shows the line, and its state still shows the old
  value until then.

### `plan_task` (the app)

- One new command beside `set_fields` in `app/src/commands.rs`, taking `view` and the request object. It runs
  `planned`'s function inside `mutate` (`:185-200`) with `console_ctx(vault)` and the vault's `now` (`:19-25`), and
  returns `mutate`'s answer: `{ok, error, state}`. A refusal is `ok: false` with the engine's line as `error` and the
  current state (`:182-184`), so the page snaps the block back and shows the line with the kit's refusal
  (`app/static/js/kit.js:59-62`).
- It adds no check of its own. It does not read the request's fields.
- It joins `run_console`'s handler list (`app/src/main.rs:270`), `VIEWED` (`app/static/js/data.js:30`), the console
  count (`app/tests/ui_shell.rs:300`; 73 on main today, recounted by script at merge) and a `handler_lists.rs` test
  that it is in the console list and not the wizard's.
- For Undo the page keeps the row it held before the write (from the `planned` region) and sends that value back,
  or a clear when there was none.

### Unchanged commands

- `set_fields` still refuses `planned` (it is not in `EDITABLE`). Check-off is still `set_fields`.
- `surface` still never writes. Its `--now` is stricter (D12).
- `rank` gains no flag. Its default day changes zone (D11), and its Recommended list follows D4.
- `write set` at a terminal can set `planned` as the vault's human, as it can set any field; as an agent it is
  refused (D2). It runs none of D3's checks, which is why the app never uses it for this.
- `sync`, `judge`, `coursework`, `grades`, `ingest`, `commitments`: no change.

### Reference docs and CLAUDE.md

- `docs/reference/engine-commands.md`: the `planned` entry; `rank`'s day (`:15`); `surface --now` (`:130-135`).
- `docs/reference/app.md`: `plan_task`, and the handler counts recounted.
- `docs/surface/anatomy.md`: the `planned` region, and what D4 changes in `the_day` and `recommended`.
- `CLAUDE.md`: one invariant line for `planned`. **A rule change: it waits for Quinn's word** (Q7). Until then the
  rule lives in this spec and in D2's tests, and no build waits for the line.

## 5. Read model and references

**One new field on `surface::State`: `planned`** (D6). Built on every view, left out of the JSON when empty.

| Key | Value | Notes |
|---|---|---|
| `id` | the task's `id` | what `plan_task` and the check control send |
| `title` | the task's title | as a task row carries it |
| `course` | the task's `course` | left out when the task has none |
| `date` | `YYYY-MM-DD` | the block's day |
| `start`, `end` | `HH:MM` | `end` is `start` plus `minutes`; `24:00` is never produced, because a block ending at midnight reads `00:00` with `minutes` saying how long (the page sizes a block from `start` and `minutes`) |
| `minutes` | whole number | 15 to 1440 |
| `status` | `active` or `done` | the row's name for it (`engine/src/surface.rs:747`) |
| `progress_pct` | whole number | the row's name for it (`:742`) |
| `over` | titles of soft commitments it overlaps | ordered by the commitment's start, then title; left out when empty |

- **Suggestions have no field of their own.** They are the takes each of today's free blocks already carries
  (`surface.rs:1201-1206`), and Home's Recommended rows are the same takes (`:1105-1121`). Neither shape changes.
- **What moves, and only for a vault with a block in effect today** (D4, D6):
  - `the_day.blocks`: the free blocks are the cut ones. No block of a new kind is added.
  - `the_day.open_hours`: today it is the day's capacity less the recurring commitments (`:1286`). It is worked out
    from the cut blocks, a dropped leftover counting as taken out (D4 rule 5). Home's Free time line reads it
    (`app/static/js/pages/home_aside.js:212`).
  - `recommended.rows`: a task with a block in effect, today or later, is not among them.
- **What does not move, for any vault:** `must_do`, `list`, `meter`, `verdict`, `gauge`, `ahead`,
  `recommended.spare_hours` (`:1124`) and every row's `start_by` and `slack_days`. Capacity, slack and the order are
  the same with or without a block (D4).
- **`revision`** covers the new field (`:2547-2558`), so a placement repaints the open pages.

**Why this is not the roadmap's first choice, and why nothing is regenerated.**
- The roadmap's first choice is a region carried only by the horizon views (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:1474-1476`).
  Its constraint 6 names two ways to keep the references' bytes: a region never emitted on the today view, or one
  left out when empty (`:529-534`). v0.4.3's `calendar_events` takes the first, because only the Calendar reads it
  (`docs/specs/2026-12-01-v043-shown-design.md:58-63`).
- `planned` takes the second, because Home reads it and Home polls the today view
  (`app/static/js/router.js:24-25`, `:52`). A horizon-only region would leave Home unable to show a block the
  student had just added from Home, or to hide "Add to today" on a task already planned.
- So the page can be built without the roadmap's fallback, and no reference is regenerated.

**The three read-model references: byte-identical, files unedited.**
- No fixture vault holds a `planned` line, so the field is empty and left out on all three.
- With no block in effect the fitting is today's fitting (D4, test 17), so every other region keeps its bytes.
- The references' own recipe passes `--today` and a strict `--now` (`engine/tests/surface_oracle.rs:10`,
  `:16-17`), so neither D11 nor D12 reaches them.
- The proof is `surface_oracle.rs:38-40`, green and unedited, in every task that touches `surface.rs`,
  `ranking.rs`, `weekcal.rs`, `commitments.rs`, `models.rs` or `cli.rs`.

**The eight Python-written references: untouched, never regenerated.**
- `golden-today-s1.md` and `golden-today-full.md` reach the fitting through `rank`
  (`engine/src/cli.rs:641`; `engine/src/render.rs:483`). No fixture task is planned, and the golden harness
  pins `--today` (`docs/reference/engine-commands.md:15-16`), so neither D4 nor D11 moves a byte.
- The other six pin formats this release does not write.
- No task edits anything under `engine/tests/fixtures/**`. A test that needs a planned task builds its vault in a
  temp folder.

**Not changed:** the `your_week` answer the Calendar already reads (`app/static/js/pages/calendar.js:1-18`), which
v0.4.8 extends and this release only reads; v0.4.3's `calendar_events`; `state/today.md`'s format
(`engine/src/render.rs:483`).

**Docs:** `docs/surface/anatomy.md` gains the region as a new section after the last region section on `main` when
D-1 runs, numbered after it (§3.17, COURSES, `:527`, is the last today; v0.4.3's T17 adds a region before this
release's docs land), and its §3.7 (`:214`) says what a block does to the day's free blocks and to `open_hours`
(task D-1; §9, "Files other releases change").

## 6. What must not break

The first four are the roadmap's (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:1497-1498`). The rest are
CLAUDE.md's invariants as this release meets them.

1. **Knowlu never sets `planned`.** No agent actor and no `system:` actor writes it; sync copies only a student's
   record; no run turns a suggestion into a block (D2; tests 5-10).
2. **`rank` calls no model and stays deterministic.** The same vault with the same `planned` values gives the same
   order and the same suggestions. `planned.rs` and the fitting read the vault's notes and the day, and nothing
   else: no clock finer than the day, no network, nothing model-shaped (D4; tests 17-20).
   `engine/tests/no_local_runtime.rs` and `engine/tests/dependency_boundary.rs` pass unchanged.
3. **The order does not move.** A block changes free time and the suggestions. It never changes pressure, slack,
   the Must do split or the deadline order (D4; test 19).
4. **The Python-written references are untouched,** and the three read-model references stay byte-identical with
   their files unedited (§5; test 26). Nothing under `engine/tests/fixtures/**` is edited or re-encoded.
5. **Journal first, one line, one emitter.** Every `planned` write is `write_literals`: the record, then one line.
   No note is parsed and re-dumped. The literal comes from `write::to_literal`, so `yamlemit.rs` stays the one
   emitter and gains nothing. The value is a single-line flow mapping, as `judgment` is.
6. **Journal, run records and ledgers keep their contracts.** No new `op`, no new `via`, no new actor
   (`engine/src/journal.rs:30`, `:34`). No run record or ledger line gains a key. Every JSON line the new command
   prints goes through `ledger::dumps_value`.
7. **Judge once.** `planned` is not a judged field and never joins `AMENDABLE_FIELDS`. A resize never writes
   `effort_hours`, so no estimate is frozen by a drag (D9). No card kind is added, and the 15-a-day cap is not
   touched.
8. **`app/src/commands.rs` computes nothing.** `plan_task` passes the request through and returns the engine's
   answer. Every refusal is the engine's line (D3; test 29). It goes in `run_console`'s list, never the wizard's.
9. **`surface` never writes.** `build_state_never_writes` (`engine/src/surface.rs:3782`) passes unchanged. A
   suggestion is in a poll's answer and nowhere on disk.
10. **Exit and gate contracts.** `coursework`, `coursework-discover`, `judge` and `sync` still always exit 0.
    `commitments` is unchanged. `rank`, `surface` and `write` are still never gated, and the new command is not
    gated either. It exits 0, 1 on an I/O failure, or 2 with nothing written (§4; test 12).
11. **Commitments stay as v0.4.8 leaves them.** A planned block is a line on a task. It is never a note in
    `commitments/`, never a proposal card and never in `state/calendar-series.json`. The two tripwires in
    `commitments.rs` (`:6103`, `:6114`) pass unchanged. The reserved commitment kind `task-block`
    (`engine/src/commitments.rs:67`, `:3651`; `docs/specs/2026-09-23-commitment-model-design.md:91`) is not used:
    ruling 32 put planned work in one task field, so nothing here writes a `task-block` note.
12. **No single-user assumption.** The writer is the vault's own token from `config/actor.yaml`; the zone is the
    vault's. Nothing names a vault, a profile, a school or a person. Every example in this document is made up.
13. **Nothing leaves Knowlu's own calendar.** No write to the student's Google, Outlook or school calendar (ruling
    32; `VISION.md:141-146`). No new network call anywhere.
14. **The shared check stays the one place a task is marked done** (`app/static/js/kit.js:208-233`). A block draws
    the control and writes nothing of its own.
15. **Desktop safety.** The live proof drives the DOM only: no synthetic keyboard or mouse input, screenshots by
    window handle, a scratch profile on a scratch vault.
16. **Every gate holds:** `cargo build --workspace` and `cargo test --workspace`, dev profile, 0 warnings (the one
    `.rsrc` line accepted), the three `#[ignore]` tests still three, the eol check, SHA-pinned actions, LF line
    endings in every new file.

## 7. Tests

Each is written before its code (TDD). All data is made up: no real class, school, person or schedule. A test that
needs a vault builds it in a temp folder. No test leaves the machine.

**The field, in the new `engine/src/planned.rs`** (D1):

1. `a_placement_is_one_record_then_one_line`. Through the real writer, as the vault's own token:
   - the note gains exactly `planned: {minutes: 90, start: '2026-12-09T14:00'}`, as the last frontmatter line, and
     no other byte changes;
   - the journal's `set` record is appended first, with `field: planned`, `old: null`, the `new` of §3, the vault's
     token and `via: dashboard`;
   - a move and a resize each replace that one line and add one record; a clear writes `planned: null`;
   - sending the value the note holds adds no record and changes no byte.
2. `the_grammar_is_strict_and_the_reader_is_lenient`.
   - Refused as a value to write: seconds, a space for the `T`, an offset or `Z`, `2026-12-9T14:00`, `14:0`,
     `minutes` of 14, 1441, 90.5 or `"90"`, a block running past midnight, a missing key, an extra key.
   - Read as "no plan", with the task still loaded and still ranked: each of the same shapes typed into a note by
     hand, a bare string, a list, `planned: null`, and no line at all.
3. `planned_is_on_none_of_the_three_lists`. It is not in `approvals::AMENDABLE_FIELDS`, not in
   `provenance::JUDGED_FIELDS_TASK`, and (app half, with test 29) not in `EDITABLE`. The assertions live outside the
   contract-list files; they only read the constants.
4. `in_effect_is_by_date`. In effect: an active task with a block today (even one that ended an hour ago) or on a
   later day. Not in effect: yesterday's block, a done task's block, an archived task's, a malformed value.

**The gate, in the contract-list files** (D2; `contract-engineer` writes them, `contract-reviewer` reads them):

5. `no_agent_can_set_planned`, in `write.rs`. Every `agent:` actor constant the crate declares today except
   `sync::ACTOR`, thirteen: `commitments::CARD_ACTOR` (`engine/src/commitments.rs:2863`); `agent:approvals`
   (`approvals::default_ctx`, `engine/src/approvals.rs:36`; also `cli.rs:451` and `commitments.rs:3899`);
   `completion::ACTOR` (`engine/src/completion.rs:50`); `coursework::MAP_ACTOR` (`engine/src/coursework.rs:1025`);
   `enrich::ACTOR`, `GMAIL_ACTOR`, `RULES_ACTOR` and `LABELS_ACTOR` (`engine/src/enrich.rs:53`, `:542`, `:995`,
   `:1147`); `eventledger::CARRY_ACTOR` (`engine/src/eventledger.rs:132`); `events::ACTOR`
   (`engine/src/events.rs:363`); `grades::ACTOR` (`engine/src/grades.rs:333`); `mail::MAIL_ACTOR`
   (`engine/src/mail.rs:44`); `registrar::ACTOR` (`engine/src/registrar.rs:39`). Plus one made-up `agent:` name,
   because the gate is a prefix test, as `is_agent` is: other `agent:` literals in the crate, and any actor added
   later, are held by the prefix, not by a row. For each:
   - `write_literals` with a `planned` literal is the named error, and the note's bytes and the journal folder's
     bytes are unchanged;
   - a batch that sets `planned` beside another field writes neither;
   - `create` with a note text holding a `planned` that is not null is refused, and no file appears; the same text
     with `planned: null` or no line is created as before;
   - `reassert` of `planned` is refused, and the journal folder's bytes are unchanged.
6. `no_system_actor_can_set_planned`. The same for `system:idfix` (`engine/src/cli.rs:460`), `system:expiry`
   (`engine/src/info.rs:209`, used at `:216`), `system:migration` (an old vault's migration actor, which
   `engine/src/passes.rs:264` still reads; the crate writes it only in tests, such as `cli.rs:1761`) and one made-up
   `system:` name.
7. `sync_may_echo_a_students_planned`, in `write.rs` (G-1, with the exception). Under `sync::ACTOR` the write
   passes and leaves one record under that actor. That the echo is never pushed is test 34's.
8. `only_sync_writes_as_the_sync_actor`. A scan of the non-test code of `engine/src` and `app/src`:
   - outside `sync.rs`, neither `sync::ACTOR` nor the literal `"agent:knowlu.sync"` is the actor argument of a
     `WriteContext {`, a `WriteContext::new(` or a `with_actor(`. So the exception cannot be borrowed. The scan
     looks only at those three constructions, so a comment that names the actor, such as `approvals.rs:1472`'s, is
     never a hit;
   - `ingest::update_frontmatter_fields` is called from exactly three places, `write.rs`, `passes.rs` and `ids.rs`
     (`engine/src/write.rs:402`, `engine/src/passes.rs:234`, `engine/src/ids.rs:160`), so raw surgery below the
     gate gains no caller unseen (D2).
9. `a_whole_slot_adds_no_planned_record`, in the new `engine/tests/planned.rs`. A scratch vault with one placed
   task and at least one suggestion on the day. The six slot commands run twice as the real binary, in slot order,
   with no account and no network. What each does on such a vault is for the plan to confirm (`unverified`, §10
   item 7); `rank` runs in full either way. Afterwards the journal's `planned` records are exactly the ones
   the test wrote as the student, every `planned:` line is byte-identical, and no task that was only suggested has
   gained one.
10. `a_pulled_planned_record_from_an_agent_is_refused`, in `sync.rs`. A pulled `set` of `planned`, and a pulled
    `create` whose `new` holds a `planned` that is not null, whose actor is an agent or `system:`, is refused before
    the journal on the live pull and on a restore, with a warning line, as `record_is_foreign_actor`'s refusals are;
    the same records under `student`, and under the legacy token, are accepted.

**The command, as the real binary, in `engine/tests/planned.rs`** (D3, §4; written first by `test-writer`):

11. `planned_places_moves_resizes_and_clears`. Each of §4's five request shapes at exit 0, with `--now` pinned: the
    printed object's keys and values, `was`, `changed`, and the note's line.
12. `every_refusal_writes_nothing`. One row per exit-2 line of §4's table. Before and after each: the vault's file
    list, every note's bytes and every journal file's bytes are identical, and stderr carries the named line.
13. `planned_takes_no_actor_and_no_today`. `clap` refuses `--actor` and `--today` before any read.

**The checks, in `planned.rs`** (D3):

14. `a_block_over_a_hard_commitment_is_refused`. Refused: over a confirmed `level: hard` note; over a class from
    the week template; over a hard note on a date inside its `from` and `until`. Allowed: over that hard note on a
    date outside them; over a soft
    note, with its title in `over`; over an optional note, with nothing in `over`; over a calendar event no
    commitment covers; over another planned block; over a hard note's meeting the student said No to (v0.4.8); a
    block that only touches a hard commitment's start or end.
15. `a_block_already_over_is_refused_except_as_undo`. End at or before now: refused. Began ten minutes ago, ends
    later: allowed. The value the note held before the student's last `planned` write: allowed back even when it
    is now in the past; any other past value: refused.
16. `only_an_active_task_can_be_planned`. Refused by name: a done task, a note in `archive/`, a commitment, an
    approval card, a course note, an unknown id, a path instead of an id.

**The fitting, in `engine/src/ranking.rs`** (D4):

17. `with_no_block_the_fitting_is_todays`. On the three fixture vaults, read in place, the new variant with no
    blocks returns exactly what `designate_today_explained` returns today.
    `designate_today_reproduces_the_golden_recommendations` (`ranking.rs:446-461`) passes unedited.
18. `a_block_today_takes_its_window_and_its_task`.
    - the block's span is gone from the free blocks; a leftover under the calendar's minimum is dropped;
    - a must-do task with a 60-minute block reserves its need less one hour, and never less than zero;
    - a block for a task that is not must-do spends the budget by its length;
    - the planned task has no take, whether its block is today or next week;
    - yesterday's block changes nothing.
19. `planned_never_moves_the_order`. `rank` and `plan_at`'s order, `slack_days`, `partition_must_do` and
    `capacity` are identical with and without `planned` values, and two runs over the same vault give the same
    takes.
20. `the_three_callers_count_the_same_suggestions`. For one vault with a block today: the takes in `surface`'s
    answer, the Recommended lines of `state/today.md`, and the plan `moved` compares are the same tasks and hours.

**The engine picks the spot, in `planned.rs`** (D8):

21. `add_to_today_picks_by_rule`. D8's rules 1-5 as arithmetic, one case per rule, and both worked examples of D8
    as written: 15:30 for 90 minutes; 16:45 for 15 minutes; rule 3 at `nowQ` 17:00; 09:00 for 50 minutes; 15:00 for
    90 minutes. Also: `nowQ` from 14:10 is 14:15 and from 14:15 is 14:15; `len(1.29)` is 75 and `len(0.10)` is 15;
    an offset that is a multiple of 5 stays; 45 minutes with no estimate left; refused by name with no free time
    left, and when `nowQ` reaches midnight.
22. `a_suggestion_is_placed_by_window_position_and_title`. The right take is found; a changed position or title
    is refused by name and nothing is written.
23. `a_start_without_a_length_gets_one`. D8's Due-lane rule, with its four worked examples as written: 15:00 for 60
    minutes before a hard class at 16:00; 15:50 refused by name, nothing written; 23:30 for 30 minutes; 14:00 for
    90 minutes over a soft commitment, named in `over`. Also: a start inside a hard commitment is refusal 6; a drop
    on a later date, outside the planning-day window, is clipped only by hard commitments and midnight.

**The read model, in `engine/src/surface.rs`** (D6, §5):

24. `planned_lists_what_the_calendar_draws`. Rows for active tasks on past, present and later dates; a done task
    inside the closed week whose block is today or earlier; none for a done task's later block, an archived task
    or a malformed value. Order is date, start, id. `over` names the soft overlaps, by the commitment's start, then
    title (two soft commitments given in the opposite order come out the same). With no row the key is absent from
    the JSON, on the today view and on `all`.
25. `a_block_today_shows_in_the_day_and_nowhere_else`. The free blocks are the cut ones; `open_hours` is D4 rule 5's
    sum, with a dropped leftover counted as taken out; `recommended.rows` drops the planned task; a preview
    (`build_state_preview`) with the vault's own window gives the same free blocks and takes; `the_day.blocks` holds
    no new `kind`; `must_do`, `list` and `meter` are byte-equal to the same vault without the line.
26. The whole workspace: `surface_oracle.rs`'s three tests and `build_state_never_writes` pass with no fixture and
    no reference edited.

**H-24** (D11, D12):

27. `rank_takes_its_day_from_the_vaults_zone`, in `engine/src/cli.rs`, through D11's seam. One fixed instant,
    2026-12-09T11:00Z, and two temp vaults whose `config/ingest.yaml` names zones 26 hours apart:
    `Pacific/Kiritimati` (UTC+14) reads 2026-12-10T01:00 and `Etc/GMT+12` (UTC−12) reads 2026-12-08T23:00. For each,
    the day `run` would pass to `rank_clock` is the wall's date, and `rank_clock` with no `--today` and no `--now`
    gives that date and a moment on it. No test changes the machine's zone. A scan of `cli.rs`'s non-test code finds
    no `TimeZone::system()`, so `run` cannot take its day from the machine again.
    `rank_clock_resolves_the_day_and_the_moment` (`cli.rs:1627-1652`) and `local_now_uses_the_configured_timezone`
    (`:1773-1780`) keep their assertions. That `TimeZone::get` knows the two names is `unverified`;
    `America/Chicago` resolves on Windows today (`:1777`), and any two zones 26 hours apart serve.
28. `surface_now_is_as_strict_as_rank_now`, as the real binary. `surface --now` refuses the five forms
    `cli.rs:1645` lists, at exit 2, with "--now must look like YYYY-MM-DDTHH:MM", and prints nothing on stdout; it
    accepts `2026-8-28T9:00` as `rank` does. `rank_refuses_a_bad_now_with_exit_2`
    (`engine/tests/evening_rank.rs:97-108`) passes unedited.

**The app** (D3, §4):

29. In `app/tests/commands.rs`: `plan_task` passes each request shape through and returns `{ok, error, state}`; a
    refusal is `ok: false` with the engine's own line, a state that is not null, and no byte written; `set_fields`
    with `planned` answers "planned is not editable". In `app/tests/handler_lists.rs`: `plan_task` is in the
    console list and not the wizard's. In `app/tests/ui_shell.rs`: the console count, recounted by script, with its
    reason; pin 11 picks up `VIEWED` by itself (`:237-245`).

**The pages** (D5, D7, D8, D9):

30. `a_suggestion_cannot_be_taken_for_a_block`, in `app/tests/ui_calendar.rs` and `app/tests/ui_home_aside.rs`.
    D5's four properties: text in the window with a title and a length and no start; the word "Suggested" and one
    control; a class name of its own, with no check, no drag and no resize handle; today's column only.
31. In `ui_calendar.rs`: a planned block is drawn from `S.planned` with `KnowluKit.checkHtml`; the page sends
    `plan_task` and no other new command; the pointer handlers attach only to a planned block of an active task
    and a Due-lane row; a commitment block, a calendar event and a done task's block have neither handle; the side
    panel offers start, length, "Remove from calendar" and the check on an active task's block, and only the time
    as text and the check on a done task's block (D7); a Due-lane row of an active task carries "Plan…", which
    opens the panel with a start and a length and sends `plan_task` with §4's first shape, or its second when the
    length is empty, and a done task's row has none (D9, Q9); a block whose row has `over` shows those titles, and
    a row without `over` shows nothing extra (D3); a refusal redraws from the answer's state and shows the
    engine's line; the rewritten pin of D9.
32. In `app/tests/ui_home.rs` and `ui_home_aside.rs`: "Add to today" is on Do today and Recommended rows and
    absent on a task with a block today; "Add to calendar" is on each take in Free time; both send `plan_task`;
    Home's day schedule draws each of today's `S.planned` rows beside classes and busy blocks, in start order, with
    its title, its time and `KnowluKit.checkHtml`, drawn done for a done task, and counted by the "N earlier" fold
    and the past, next and now marks as a class is (D8); a schedule row with `over` shows those titles, and one
    without `over` shows nothing extra (D3); a row dated another day is not drawn; Home offers no drag, resize or
    Remove; Home still sends no other write of its own.
33. Undo, split as test 30 is. Every toast is the kit's (`app/static/js/kit.js:74-96`).
    - `calendar_undo_sends_the_value_before`, in `app/tests/ui_calendar.rs` (K-1): after a drop, a "Plan…" or a
      suggestion's "Add to calendar", Undo sends a clear, or the row the page held when the task had one; after a
      move or a resize, the row the page held; after "Remove from calendar", the row the page held.
    - `add_to_today_undo_sends_the_value_before`, in `app/tests/ui_home.rs` (K-2): after "Add to today" on a task
      with no block, Undo sends a clear; on a task whose block was on a later day, the toast names the move
      ("Moved from Thu 14:00") and Undo sends that row back (D8, Q8).
    - `add_to_calendar_undo_sends_the_value_before`, in `app/tests/ui_home_aside.rs` (K-2): after Free time's "Add
      to calendar", Undo sends a clear, or the row the page held when the task had one.

**Sync, in the contract-list sync tests** (D10; `contract-engineer`):

34. `planned_travels_like_any_field`, in `engine/tests/sync_contract.rs`. Set on desktop A, pulled on B: B's line is
    byte-equal to A's and B's journal holds A's record and one echo. Set on both before syncing, A first and B a
    minute later, then A syncs, B syncs, A syncs: both end with B's value and no card is filed. B's run, whose own
    write is the later one, keeps B's value and prints no conflict line. A's second run, whose own write lost, takes
    B's value and prints "both machines set `planned`; the later write won and the other is in the journal" (D10:
    `resolve`'s roles are reversed in `apply`, `sync.rs:1939`, `:2021`). Each journal gains the losing value as a
    superseded record. B's next push sends neither its echo under `sync::ACTOR` nor the superseded record (the
    filters at `sync.rs:645` and `:654`).

## 8. The live proof

The main session runs it on staging: a dev build, two scratch profiles on scratch vaults
(`scripts\scratch-vault.ps1`), one staging account, driven through the DOM only. No subagent holds a session. It is
the roadmap's proof (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:1494-1496`), with a second desktop added for D10.

On profile A:

1. Open the Calendar. Today's free windows list suggestions under "Suggested". Read the vault: no note holds a
   `planned` line, and the journal holds no `planned` record.
2. Press "Add to calendar" on a suggestion. A block appears at a time inside that window. The suggestion is gone from
   the list, and Home's free time for today has dropped by the block's length.
3. Move the block: open it, change its start in the side panel. The block is at the new time.
4. Resize it: change its length in the panel. The block is longer. The task's estimate on its Details is unchanged.
5. Try to put it over a class. It is refused, the block stays where it was, and one line names the class.
6. Check the block off. It draws done. Undo, then check it again.
7. On Home, press "Add to today" on a task. A block appears in Home's day schedule at the time the engine picked,
   with its check, and on the Calendar at the same time. Press Undo on a second one and see it gone from both.
8. Close the app and open it. Every block is where it was left.
9. Run two slots. Then read the journal: every `planned` record carries the vault's own token and matches a press
   made above. A task that was only suggested has no `planned` line.

Then sync, and on profile B (same account, second scratch vault), sync:

10. B shows the same blocks at the same times. Its journal holds A's records, and one echo under the sync actor for
    each field it applied.
11. Move a block on B, sync both: A shows the move.

**What the proof cannot do, said plainly.** A real pointer drag is synthetic input, which this desktop does not
allow. Steps 3 and 4 use the side panel, which sends the same request a drag sends (D9). The drag handlers are held
by the page tests (test 31). If Quinn wants a drag seen by eye before the tag, that is a minute of theirs at the
checkpoint; the PR says which was done.

The PR says what was run and what was seen. Afterwards both scratch profiles are removed (profile, vault,
credentials, autostart). Production is not touched.

## 9. Tasks

This is the outline the plan (see the header) turns into dispatches; the plan's fidelity ledger is what a reviewer
checks against. Task names are this release's own. A task of another release is always written with its release
("v0.4.8's U-1").

**Models and effort.** The table gives the standing map (`CLAUDE.md:128-136`). Every task that changes code ends with
`reviewer` (Opus 5.5, high) on its diff. `contract-reviewer` (Opus 5.5, xhigh) also reads every diff marked CR.
Models: the table; any exception is the main session's, on Quinn's word (`CLAUDE.md:122`, `:155`).

| Task | Agent, model, effort | Files | What, and why this agent |
|---|---|---|---|
| **G-1** | `contract-engineer`, Opus 5.5 xhigh | `engine/src/provenance.rs`, `engine/src/write.rs` | D2's list, gate and exception: `write_literals`, `create` and `reassert`, with `sync::ACTOR` let through by name. Tests 5-7. Only `contract-engineer` edits these files. CR. |
| **G-2** | `contract-engineer`, Opus 5.5 xhigh | `engine/src/sync.rs`, `engine/tests/sync_contract.rs` | D2's pull check, beside `record_is_foreign_actor`; D10's proof. Tests 8, 10 and 34. After G-1. Rebases on v0.4.8's C-1, or C-1 on it, whichever lands second; `contract-reviewer` reads the merged file. CR. |
| **N-1** | `implementer`, Opus 5.5 medium | new `engine/src/planned.rs`, `engine/src/lib.rs` (the `mod` line), `engine/src/models.rs` if the plan puts the parsed value on `Task` (§10 item 3) | D1: the grammar, the lenient reader, "in effect", the literal through `write::to_literal`. Tests 1-4. Specified, checked by its tests. CR for test 1, the new vault bytes. |
| **H-1** | `implementer`, Opus 5.5 medium | `engine/src/cli.rs` (`rank_clock`'s caller, `:436-437`; `local_now` and its seam, `:155-157`), `engine/src/main.rs` (`:30`, `:60`, `:63`, `:497`) | D11 and D12: the one-line day, the seam, the one parser. Tests 27-28. Small and specified. |
| **F-1** | `implementer`, Opus 5.5 medium | `engine/src/ranking.rs`, `engine/src/planned.rs` (the cut) | D4: the fitting's variant, and one function that cuts placed blocks out of a day's free blocks. Tests 17-19. After N-1. |
| **X-1** | `test-writer`, Opus 5.5 high | new `engine/tests/planned.rs` | Tests 9 and 11-13, written first from §4. They fail until N-2 lands, and are committed on N-2's branch. |
| **S-1** | `implementer`, Opus 5.5 medium | `engine/src/surface.rs` | D6, and D4's wiring for the console: the load reads `planned` once (no second pass over `tasks/`), passes the blocks to the fitting (`:258`), `the_day` uses the cut blocks (`:1191`) and D4 rule 5's `open_hours` (`:1286`), and `State` gains the region. Tests 24-26. After N-1, F-1 and W-2 (its `over` reads W-2's soft spans), and in its turn on this file. May be written against W-2's signature earlier; merges after W-2. CR: the oracle freezes its output. |
| **W-2** | `implementer`, Opus 5.5 medium | `engine/src/weekcal.rs`, `engine/src/commitments.rs` (`Commitments::spans` only) | The hard and soft spans on a date, built on v0.4.8's E-4b (a span's level, the skip). Test 14's reader. **After v0.4.8's E-4b is on `main`.** CR. |
| **N-2** | `implementer`, Opus 5.5 medium | `engine/src/planned.rs`, `engine/src/main.rs`, `engine/src/cli.rs` | D3 and D8: the request, the checks in order, the engine's pick, the subcommand. Tests 11-16 and 21-23. After N-1, F-1, H-1, W-2 and S-1: the pick reads today's fitting through `load_at` (`surface.rs:258`), which S-1 makes cut out the placed blocks, so tests 21 and 22 pin the cut values from the start and `planned.rs` holds no copy of the cut's wiring. |
| **F-2** | `implementer`, Opus 5.5 medium | `engine/src/cli.rs` (`:636-641`), `engine/src/commitments.rs` (`plan_parts`, `:5498-5512`) | D4's wiring for `rank` and for "what moved". Test 20. After S-1 and v0.4.8's E-4b. CR: `today.md` is a golden output. |
| **B-1** | `implementer`, Opus 5.5 medium | `app/src/commands.rs`, `app/src/main.rs` (`:270`), `app/static/js/data.js` (the `VIEWED` line only), `app/tests/commands.rs`, `app/tests/handler_lists.rs`, `app/tests/ui_shell.rs` (the count) | `plan_task`. Test 29. One task holds every pin that moves with `main.rs`. After N-2. |
| **K-1** | `console-ui`, Opus 5.5 high | `app/static/js/pages/calendar.js`, `calendar_data.js`, `app/static/css/calendar.css`, `app/tests/ui_calendar.rs` | D5, D7, D9 on the Calendar: suggestions, the planned block with the check and its `over`, drag and resize, the panel's fields, the Due lane's "Plan…", Undo, the rewritten pin. Tests 30 (its half), 31, 33 (its `ui_calendar.rs` half). **After v0.4.8's U-1 is on `main`**, and after S-1 and B-1. |
| **K-2** | `console-ui`, Opus 5.5 high | `app/static/js/pages/home.js`, `home_aside.js`, `app/static/css/home.css`, `home_aside.css`, `app/tests/ui_home.rs`, `ui_home_aside.rs` | D8 on Home: "Add to today" (and its move toast), "Add to calendar" on a take, the word "Suggested", today's planned blocks in the day schedule with the check and their `over`, Undo. Tests 30 (its half), 32, 33 (its `ui_home.rs` and `ui_home_aside.rs` parts). After S-1 and B-1. Not after K-1: no shared file. |
| **D-1** | `docs-keeper`, Sonnet 5.5 high | `docs/reference/engine-commands.md`, `docs/reference/app.md`, `docs/surface/anatomy.md`, `HANDOFF.md` | §4's and §5's doc lines; the E1 row's two follow-ups (`HANDOFF.md:304`, H-24 in the roadmap) marked closed. After the code merges. |
| **D-2** | main session | `CLAUDE.md` | One invariant line for `planned`. **Waits for Quinn's word** (Q7). Applied to the main checkout by hand after review. No build waits for it. |
| **I-1** | `integrator`, Opus 5.5 high | none | The merge train, in wave order, each PR on green CI and reviewer PASS. |
| **L-1** | main session | none | §8's live proof, on staging. |

`app/static/js/kit.js` is used as it is (`checkHtml`, `toast`, `refusal`) and is not edited.
`app/static/js/carried/week.js` is not edited either: its preview list (`:141-142`) follows D4 through
`preview_window`'s state (D6).

**Waves:**

| Wave | Tasks, in parallel | Needs |
|---|---|---|
| 1 | G-1, N-1, H-1, X-1 | nothing on a branch. Buildable today, before v0.4.8 merges. |
| 2 | G-2, F-1 | G-1 (and G-2's turn on `sync.rs` beside v0.4.8's C-1, below); N-1. Buildable before v0.4.8 merges. |
| 3 | W-2 | v0.4.8's W-1, E-4a and E-4b on `main`. |
| 4 | S-1, then N-2 (with X-1) and F-2 | W-2 for both S-1 and N-2: S-1's `over` reads W-2's soft spans, and N-2's hard check is W-2's. S-1 also needs N-1, F-1 and its turn on `surface.rs`; N-2 needs S-1 (its pick reads `load_at`'s cut fitting), N-1, F-1 and H-1; F-2 needs S-1. S-1 and N-2 may be written and reviewed earlier, S-1 against W-2's signature and N-2 on S-1's branch; S-1 merges after W-2 and N-2 after S-1, so `main` never holds an `over` worked out from every span, a `planned` command without the hard check, or a pick over the uncut fitting. |
| 5 | B-1, then K-2 | N-2; S-1 |
| 6 | K-1 | v0.4.8's U-1 on `main`; S-1; B-1 |
| 7 | D-1, I-1, L-1 | all code merged |

*Why S-1 waits for W-2 rather than splitting* (the review's route (b), not (a)): nothing downstream of S-1 can merge
before v0.4.8 anyway. F-2 needs v0.4.8's E-4b, and K-1 and K-2 need B-1, which needs N-2, which needs W-2 and S-1.
Waiting keeps S-1 to one trip on `surface.rs`, a file with a queue before and after it. Since round 2, N-2 waits for
S-1, so S-1 is on the critical path; both are written and reviewed before W-2 lands, so the wait is one merge, not
one review.

**What this release needs from v0.4.8:**
- E-4b's change to a commitment span (an id, and a skipped meeting not busy; v0.4.8 plan `:252`, `:317`), for the
  hard check (W-2) and so that a meeting the student said No to never refuses a block.
- E-4a's and E-4b's edits to `commitments.rs`, and W-1's to `weekcal.rs`, on `main` before W-2 and F-2 touch those
  files.
- U-1's Calendar page (Add, Details, the side panel, the renamed pin), which K-1 builds on.
- Its D9 Undo pattern, which D7 reuses.

**What can be built before v0.4.8 merges:** G-1, G-2, N-1, H-1, F-1 and X-1 in full. S-1 and N-2 can be written and
reviewed. That is the field, the gate, the fitting rule and both H-24 fixes: everything but the hard check, the read
model's merge, the two wirings beside v0.4.8's code, the app command and the pages.

**Files that force an order inside this release:**
- `engine/src/planned.rs`: N-1, then F-1, then N-2.
- `engine/src/cli.rs`: H-1, then N-2, then F-2. `engine/src/main.rs`: H-1, then N-2.
- `engine/src/write.rs` and `provenance.rs`: G-1 only. `engine/src/sync.rs`: G-2 only, after G-1.
- `engine/src/commitments.rs` and `weekcal.rs`: W-2, then F-2.

**Files other releases change.** As in v0.4.8's plan (`:306-320`): whichever side reaches `main` second rebases on the
other, keeps both changes and names the resolution in its PR. The console count (`app/tests/ui_shell.rs:300`) is
recounted by script at every rebase, never by hand.

| Task | File here | The other releases' tasks on it | What this task does |
|---|---|---|---|
| G-2 | `engine/src/sync.rs` (contract list): the pull check in `materialise` (`:984-995`) and `apply` (`:1786-1802`), and tests 8 and 10 | v0.4.8's C-1, its test module (v0.4.8 plan `:290-291`, `:313`, `:331`), starting today. v0.4.4's T4b and v0.4.6's C3 and C5 name it unchanged (`:313`). v0.4.12 edits it after this release (roadmap `:617`) | **rebase**, whichever of G-2 and C-1 lands first; `contract-reviewer` reads the merged file, not only G-2's diff |
| H-1 | `engine/src/cli.rs` (`:155-157`, `:436-437`, inside `run_with_at`, `:423`) | v0.4.3's T8 (one call in `rank`); v0.4.6's C5 (`:937`, `:1127`) and C6 (`:625-633`); v0.4.8's E-2 and E-3 (`commitments_add`, `commitments_skip`; v0.4.8 plan `:249`, `:297`, `:315`) | rebase: other hunks of the same function or file |
| N-2 | `engine/src/cli.rs` (the subcommand's runner) | as H-1 | rebase |
| F-2 | `engine/src/cli.rs` (`:636-641`, where `today.md`'s Recommended list is fitted) | as H-1. C6's `:625-633` sits just above, inside the function T8 edits | rebase; F-2's PR names how its hunk sits beside T8's and C6's, and runs the two golden tests (`golden-today-s1.md`, `golden-today-full.md`) and test 20 on the merged file |
| H-1, N-2 | `engine/src/main.rs` (`:30`, `:60`, `:63`, `:497`; one subcommand) | v0.4.8's E-2 and E-3 (two subcommands; v0.4.8 plan `:297`, `:315`) | rebase |
| N-1 | `engine/src/lib.rs` (one `mod` line) | v0.4.4's T0 (after `:61`), v0.4.6's C0, v0.4.7's T2 (after `:88`; v0.4.7 plan `:281`) | one-line rebase |
| S-1 | `engine/src/surface.rs` | v0.4.3's T1, T3, T8, T11 and T15; v0.4.6's C14; v0.4.7's T6 (v0.4.8 plan `:316`; v0.4.7 plan `:280`); v0.4.8's E-4a only if its P9 limit is passed (`:316`). v0.4.12 follows this release (roadmap `:617`) | **follows** whichever of those are on `main`; each rebase runs `surface_oracle.rs` |
| W-2, F-2 | `engine/src/weekcal.rs`, `engine/src/commitments.rs` | `weekcal.rs`: v0.4.8's W-1, E-4a, E-4b (`:298`). `commitments.rs`: v0.4.8's E-1, E-2, E-4a, E-3, E-4b (`:296`), and v0.4.3's T15 and v0.4.6's C0, C4, C5 in other hunks (`:314`) | **follows v0.4.8** (W-2 builds on E-4b's span); a rebase on the others |
| B-1 | `app/src/commands.rs` (a new function beside `set_fields`), `app/tests/commands.rs` | v0.4.8's A-1 (`:149`, `:213-233`) and A-2 (`:333-335`); v0.4.3's T15 and T12; v0.4.4's T10b; v0.4.6's C13 (v0.4.8 plan `:318-319`) | rebase: a new function, and `EDITABLE` (`:149`) is read, not edited |
| B-1 | `app/src/main.rs:270`, `app/tests/ui_shell.rs:300`, `app/tests/handler_lists.rs`, `app/static/js/data.js:30` | v0.4.3's T12, v0.4.4's T7, v0.4.6's C13, v0.4.7's T7, v0.4.8's A-2 and A-3 (v0.4.8 plan `:302-308`, `:319`, `:321`; v0.4.7 plan `:282`) | rebase and recount |
| K-1 | `pages/calendar.js`, `pages/calendar_data.js`, `css/calendar.css`, `app/tests/ui_calendar.rs` | v0.4.3's T2, then v0.4.8's U-1 (v0.4.8 plan `:320`) | **follows U-1** |
| D-1 | `docs/surface/anatomy.md`, `docs/reference/app.md`, `docs/reference/engine-commands.md`, `HANDOFF.md` | v0.4.3's T17 (the three reference docs: anatomy's regions, a new one among them, and `app.md`'s handler counts; `docs/specs/2026-12-01-v043-shown-design.md:361`); v0.4.4's T11 (`app.md`, `engine-commands.md`, `HANDOFF.md`; `docs/plans/2026-12-02-v044-sources-in-the-console-plan.md:736-749`); v0.4.6's C17 (all four; `docs/plans/2026-12-02-v046-new-semester-core-plan.md:845-857`); v0.4.7's T10 (the three reference docs; v0.4.7 plan `:796-815`) and its `HANDOFF.md` entry after its merge (`:829`); v0.4.8's D-1 (`engine-commands.md`, `app.md`, `HANDOFF.md`; v0.4.8 plan `:324`) | **rebase**, last: the `planned` region goes after the last region section on `main`, numbered after it; `app.md`'s handler counts are recounted by script on the merged file; `HANDOFF.md` gains its entries beside the others' and rewrites none |

**The contract list, file by file:**

| File | This release |
|---|---|
| `engine/src/provenance.rs` | **changed** by `contract-engineer` (G-1): the student-only list |
| `engine/src/write.rs` | **changed** by `contract-engineer` (G-1): the gate in `write_literals`, `create` and `reassert`, the `sync::ACTOR` exception, tests 5-7 |
| `engine/src/sync.rs` | **changed** by `contract-engineer` (G-2): the pull check, tests 8 and 10; rebased with v0.4.8's C-1 |
| `engine/tests/sync_contract.rs` | **changed** by `contract-engineer` (G-2): test 34 added, nothing edited |
| `engine/src/journal.rs` | unchanged; read (`is_human`, `read_human_actor`, `VIAS`) |
| `engine/src/yamlemit.rs`, `yaml.rs` | unchanged; the literal comes through `write::to_literal`, and a flow mapping already reads back, as `judgment` does |
| `engine/src/approvals.rs` | unchanged; test 3 reads `AMENDABLE_FIELDS` from outside |
| `engine/src/ledger.rs`, `pystr.rs`, `ids.rs` | unchanged; used as they are |
| `engine/src/reconcile.rs` | unchanged; its `supersede` record may name `planned` (D2) |
| `engine/src/entitle.rs`, `wincred.rs` | unchanged, not reached |
| `app/src/credentials.rs`, `account.rs`, `updates.rs` | unchanged, not reached |
| `engine/tests/oracle.rs`, `surface_oracle.rs`, `sync_replay.rs`, the entitlement tests | unchanged, and green |
| `engine/tests/fixtures/**` | unchanged; never edited, never re-encoded |

**What waits for Quinn's word:**
- **The v0.4.9 tag.** Every tag is asked of Quinn.
- **D-2, the CLAUDE.md line** (a rule change; Q7).
- **Q1-Q4 before the pages merge.** K-1 and K-2 draw what Q1-Q3 confirm, and K-1's handles follow Q4. G-1, G-2, H-1
  and F-1 rest on rulings 32 and 45 as written and wait for no answer.
- **Q5 before N-1 merges.** One block per task is the field's shape; a different answer changes the bytes.
- **Q6 before N-2 merges.** A different answer changes the request and the pages, never the field.
- **Q8 before K-2 merges, Q9 before K-1 merges.** A different answer changes only a page: Q8's hides "Add to today"
  on a row whose task has a later block; Q9's drops "Plan…" and narrows D9's promise. Never the field or the engine.
- Nothing here moves money, touches production or changes signed text. The live proof runs on staging. No site
  deploy is part of this release.

## 10. Unverified

The reviewer starts here. Each item says what was not confirmed and how the plan confirms it.

1. **The exact bytes of the `planned` line.** Reasoned from the emitter's rules and two of its tests (D1), not run.
   *Check:* test 1, through the real writer, is N-1's first test. If the bytes differ from D1's, the spec's bytes are
   wrong, not the emitter: `yamlemit.rs` is not changed to fit.
2. **Code on branches.** Nothing from v0.4.3, v0.4.4, v0.4.6, v0.4.7 or v0.4.8 was read as code; each is cited by
   its spec and plan on `main`. This spec rests on: a commitment span's id and the skip (v0.4.8's E-4b); the renamed
   Calendar pin and the side panel (v0.4.8's U-1); `calendar_events` being horizon-only (v0.4.3's T1); v0.4.7's T6
   adding a field to `Row`. *Check:* the plan re-reads each on `main` as it lands, before the task that needs it.
3. **Where the parsed value lives.** `Task` has no such field (`engine/src/models.rs:164-180`), and `rank` loads
   tasks without their frontmatter (`engine/src/cli.rs:636`). The plan chooses between a field on `Task` and a list
   read beside it. Either must be lenient (D1) and must not read `tasks/` a second time per poll. How many `Task {…}`
   literals a new field would touch was not counted.
4. **The server's record check.** `sync_rows.ts` was read at `:59` and `:90-92` only. No per-field allow-list was
   found; the rest of `cloud/` was not searched. *Check:* `cloud-engineer` or `explorer` greps `cloud/` for a field
   list before G-2 merges; test 34 proves the desktop half either way.
5. **The exit a write failure maps to** in the new command. Decided in round 1: exit 1, as `RunError::Io`
   (`engine/src/cli.rs:95-96`), with at most one record left for `verify_tail` (§4). Not confirmed: which `WriteError`
   variants arise before the journal append and which after it. *Check:* N-2 names each variant's side of
   `write.rs:396-403` in its report.
6. **`today.md` gains no planned-work section.** A choice, not a finding: the golden files freeze its format, and no
   ruling asks for one. If Quinn wants planned work listed there, it is a later lane with its own golden rule.
7. **What each slot command does on a temp vault with no account** (test 9). CLAUDE.md gives the exits; which
   commands reach a network call first was not traced. *Check:* the plan names, per command, the flag or the missing
   config that keeps it on the machine. A test never leaves the machine.
8. **Other days taken from the machine's zone.** `coursework.rs:401`, `:1914`; `enrich.rs:424`, `:587`, `:1027`;
   `ingest.rs:778`; `write.rs:427`. Listed for Quinn's follow-up list, not changed (D11). Whether any is wrong in
   practice was not judged.
9. **Which extra `--now` forms `surface` accepts today** (D12). The general reader was not run. *Check:* test 28's
   five forms fail before H-1 and pass after; that is the proof either way.
10. **The Undo exception's journal read** (D3, refusal 5). The value before the student's last `planned` write is
    read from the journal; how far back that read goes, and its cost on a large journal, were not measured. *Check:*
    N-2 reads the note's own records only and reports the cost, as v0.4.8's E-4a does for its read.
11. **The pull check and a restore** (D2). `record_is_well_formed` and `record_is_foreign_actor` run on both pull
    paths (`sync.rs:984`, `:988-989`; `:1786`, `:1795`), each refusing with a `continue` before the journal; that a
    refused record cannot leave a restore half-applied was reasoned from that shape, not tested. *Check:* test 10's
    restore half.
12. **The console's handler count at merge.** 73 on `main` today (`app/tests/ui_shell.rs:300`); four unmerged lanes
    move it. *Check:* B-1 recounts by script and quotes the number it found.
13. **The Calendar's design brief.** The roadmap cites a private brief (`:1453-1458`) that is not in this worktree.
    This spec builds on the roadmap's account of it only.
14. **`load_at` as the engine's pick's source.** It is public (`engine/src/surface.rs:232`), but whether calling it
    from `planned.rs` pulls in more than the pick needs was not measured. *Check:* N-2 reports the cost of one
    "Add to today".

## 11. Before the pilot

Parked for the one pre-pilot pass (Quinn, 2026-12-02; `HANDOFF.md:23-91`). Nothing here blocks a build, and no task
in §9 edits `site/` or any signed text.

1. **The privacy page.** The times a student plans to work on a task now travel to their account inside the task
   note. `site/privacy.html:52` and `:79-80` (the "Your tasks and notes" entry, whose sentence is at `:80`) already
   say tasks and notes are kept in the account, so this is likely
   covered; the pass confirms it and decides whether planned times deserve their own words.
2. **The words on the pages:** "Suggested", "Add to calendar", "Add to today", "Remove from calendar", "Plan…",
   "Moved from …", and each refusal line the engine prints (§4). They are working words until the pass.
3. **The promise, if Quinn wants it said to students:** "Knowlu never plans your day for you." D2 makes it true;
   whether the site or the app says it is a wording choice for the pass.

## 12. Questions for Quinn

Nine, each with one recommendation. Rulings 32, 35 and 45 are not re-asked; Q1-Q4 ask only whether they were read
right. Q8 and Q9 came from the second review; the spec is built on their recommendations until Quinn answers.

1. **Is this the right reading of ruling 45?** Recommended work is shown on the app's calendar as a suggestion and
   is never added as a block; only work you placed yourself is kept, in `planned` (D5; roadmap `:1443-1445`).
   *Recommend: yes.* Everything in this spec is built on it.
2. **Does the engine's fitting stay as the source of the suggestion?** That is: suggestions are shown inside today's
   free windows, on Home and on the Calendar, as text with a length and no start time. The other reading of "I don't
   want to fit work into free time" removes the windows and leaves one list of recommended work (roadmap
   `:1462-1465`). *Recommend: it stays.* It is already on Home today, nothing is written for it, and removing it
   changes all three read-model references.
3. **Does a free window's "Add to calendar" stay?** *Recommend: yes.* A button the student presses is the student
   placing work; the write is journaled as theirs and Undo takes it back (D8; roadmap `:1466-1467`).
4. **Is this the right reading of resize?** Resizing a planned block changes how long you plan to spend and never the
   task's estimate. A commitment you made changes its times on the Calendar's side panel, through v0.4.8's edit,
   with no drag handle. A class or event
   from a source cannot be resized (D9; roadmap `:1482-1486`). *Recommend: yes, all three.* The one part that is this
   spec's own is "no drag handle on a commitment you made": most repeat, so a drag on one day would change every
   week.
5. **One planned block per task, or several?** *Recommend: one.* It is what "one field" says most plainly, and it
   keeps one line, one Undo and one thing to sync. A long task worked over three evenings is re-placed each day. If
   students ask for several, that is a later change to the field with its own spec.
6. **When you press "Add to today", does Knowlu pick the time, or ask?** *Recommend: Knowlu picks* the window the
   task was suggested for, or the first free time left, and shows Undo; you can move it at once on the Calendar
   (D8). Asking for a time on every press makes the button slower than dragging.
7. **May CLAUDE.md gain one invariant line?** "Only the student sets `planned`; the write path refuses any agent or
   `system:` actor, and sync copies only a student's record." *Recommend: yes.* It is a rule change, so it waits for
   your word; no build waits for it.
8. **When a task already has a block on a later day, what does "Add to today" do?** *Recommend: the button stays and
   moves that block to today, and the toast names the move ("Moved from Thu 14:00 · Undo")* (D8). Pressing it is
   your act, one block per task (Q5) leaves nothing else it could do, and hiding it would leave a must-do task with
   no one-press way onto today.
9. **Should a task in the Calendar's Due lane be placeable without a pointer, through a "Plan…" control that opens
   the side panel with a start and a length?** *Recommend: yes* (D9). Without it, a student who does not use a
   pointer can place work only today or into a suggestion's window, never on a day and time they choose.

**Not asked, decided here, and yours to overturn at the checkpoint:**
- A block over a soft commitment is allowed and names it; over a hard one it is refused (D3; `VISION.md:36-39`).
- A block may sit after the task's due date (D3).
- Knowlu never clears a stale `planned` line, even when the task is done (D7).
- `today.md` gains no planned-work section (§10 item 6).
- The gate also refuses a pulled `planned` record that an agent made (D2). This is the planner's addition to the
  roadmap's "no agent actor writes it"; it adds `sync.rs` to the contract-list files changed.
- A block that has already begun may still be placed, if it ends after now (D3, refusal 5): the student is
  saying "I am doing this now". This relaxes the roadmap's "a placement … before now is refused by the engine"
  (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:1480`), which would refuse it. Only a block that has wholly ended
  is refused, except as Undo's value.
- Home's day schedule shows today's planned blocks beside classes and busy blocks, with the check, and offers no
  drag, resize or Remove there (D8).
- A done task's block offers only its check: no move, resize or Remove until the task is re-opened (D7).
- The engine's pick is D8's arithmetic: quarter-hour `nowQ`, a take's place in its window from what was spent before
  it, lengths to the nearest 5 minutes, and the first free block that leaves 15 minutes.

## 13. What round 1 changed

Against `docs/reports/2026-12-02-v049-planned-work-spec-review.md` and the round-1 fact-check. One line per finding.

- **I1** (Fable this week): §9's "Fable, this week" paragraph, quote and bullets deleted; one line says models are
  the table's, any exception the main session's on Quinn's word.
- **I2** (four shared files): the header and §9's new "Files other releases change" table name `sync.rs` (G-2 and
  v0.4.8's C-1, whichever lands second rebases, `contract-reviewer` reads the merged file), `cli.rs`, `main.rs`,
  `commands.rs` with its test, and `lib.rs`, each with the other lanes' tasks and rebase or dependency.
- **I3** (S-1 before W-2): route (b). S-1 moves to wave 4 after W-2, beside N-2; "built in full before v0.4.8" no
  longer lists it; the waves are renumbered, with the reason.
- **I4** (where Home shows a block): D8 decides Home's day schedule lists today's `planned` rows with the check;
  §1 item 8, K-2, test 32, live-proof step 7 and §12's decided list follow.
- **I5** (D8 not exact): D8's rules are arithmetic (`nowQ`, the offset from `block_before`, `len`, rule 3's first
  block, the Due-lane clip to the next hard commitment or midnight with a named refusal), with worked examples in
  tests 21 and 23; D4 rule 5 fixes `open_hours`, a dropped leftover counting as taken out.
- **M1**: N-1 dropped from "wait for no answer".
- **M2**: a write failure exits 1 as `RunError::Io`, with at most one record that `verify_tail` heals; §4 gains the
  row, §6 item 10 reads "0, 1 or 2", §10 item 5 narrowed.
- **M3**: D2's rule is stated over `set` and `create` records; `supersede` is named as allowed; `reassert` is
  gated; the pull check also covers a pulled `create`.
- **M4**: D2 names the gate's boundary and the three raw-surgery callers; test 8's scan fails on a fourth.
- **M5**: the "before now" relaxation is in §12's decided list.
- **M6**: tests 5 and 6 enumerate the thirteen agent constants and the real `system:` writers, each cited.
- **M7**: test 8 scans only actor arguments of `WriteContext {`, `WriteContext::new(` and `with_actor(`.
- **M8**: the exception and test 7 are G-1's; G-2 keeps the pull check and tests 8, 10, 34; test 34 checks the echo
  is not pushed.
- **M9**: `over` is ordered by the commitment's start, then title (D6, §4, §5, test 24).
- **M10**: a done block offers only its check, no Remove (D7, D9, test 31, §12).
- **M11**: test 27 drives a `wall_at` seam with a fixed instant and two vault zones; no `TZ` route.
- **Fact 1** (fourth kind "drawn as an event"): D6 now says both pages filter by kind and would drop it, with the
  now-mark side effect at `home_aside.js:175`.
- **Fact 2** (`sync.rs:1925`): D2 cites the new-note write at `:2347-2351`, the restore at `:1089` and the seed
  pre-pass at `:1925` for what it is.
- **Fact 3** (test 6 cites): corrected to `cli.rs:460` (`idfix`), `info.rs:209` (`expiry`) and `migration` as an
  old vault's actor.
- **Fact 4** ("every agent actor" vs four): test 5 lists all thirteen besides `sync::ACTOR`.
- **Fact 5** (`main.rs:497` quote): `tz.clone()`.
- **Fact 6** (header leaves out A-3): added, and v0.4.7's T7 too (v0.4.7 plan `:282`), found while fixing it.
- **Fact 7** (`commitments.rs` tasks): the header names E-1, E-2, E-4a, E-3 and E-4b, and notes P1's one lane PR.
- **Fact 8** (H-24 in `HANDOFF.md`): D11 and D-1 cite the E1 row at `HANDOFF.md:304` and the roadmap's H-24 ids.
- **Fact 9** (`approvals.rs:30`, `privacy.html:79`): `:36` (and `cli.rs:451`, `commitments.rs:3899`); `:79-80`.
- **Missing 1** (`record_is_foreign_actor`): D2's pull check sits beside it, at `:540`, `:988-989` and `:1795`;
  §10 item 11 cites both.
- **Missing 2** (`week.js`): D6 names it as a third reader that follows D4 with no edit; test 25 checks the preview;
  §9 says no task edits it.
- **Missing 3** (D9's v0.4.8 cite): now the v0.4.8 spec's `:402` and plan P5 (`:174-178`), the Calendar's side
  panel; Q4 reworded to match.

## 14. What round 2 changed

Against `docs/reports/2026-12-02-v049-planned-work-spec-rereview.md`. Round 2 was the last review; what it left open
is Q8 and Q9 in §12. One line per finding.

- **R2-M1** (N-2 before S-1): N-2 now merges after S-1 (§9's N-2 row, wave 4 and the paragraph under the waves;
  §4 "Reads"), so the pick reads S-1's cut through `load_at` and `planned.rs` holds no fourth fitting.
- **R2-M2** (which desktop prints the conflict line): applied with the sides corrected. `apply` passes the pulled
  records to `reconcile::resolve` as "local" (`sync.rs:1939`, `:2021`), so the desktop whose own write was earlier
  prints the line and takes the later value; the later one keeps its value with no line. D10 and test 34 say so.
- **R2-M3** (`over` on the pages): tests 31 and 32 pin that a row with `over` shows its titles and one without shows
  nothing extra; D8 says Home's schedule row shows them.
- **R2-M4** (test 33 claimed twice): split into three named tests, one in `ui_calendar.rs` (K-1) and two in
  `ui_home.rs` and `ui_home_aside.rs` (K-2).
- **R2-M5** (docs shared with other lanes): D-1's three docs and `HANDOFF.md` join "Files other releases change" as a
  rebase; §5 says "after the last region section on `main`".
- **R2-M6** (two implicit behaviours): built on the review's recommendations and asked as Q8 ("Add to today" moves a
  later block, and the toast names the move; D8, test 33) and Q9 (a Due-lane row's "Plan…"; §1 item 2, §4, D9,
  test 31); §9 says which merge each blocks, and §11 lists the two new working words.
