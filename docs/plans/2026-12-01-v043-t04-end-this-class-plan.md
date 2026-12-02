# T-04 "End this class": one-page Contract plan (v0.4.3)

**Changed 2026-12-02.** Was: draft r2 of 2026-12-01, reviewed that day (`docs/reports/2026-12-01-v043-review.md`; re-review
`docs/reports/2026-12-01-v043-rereview.md`, PASS), its review of record waiting on draft D's signature, shipping in v0.4.4
or v0.4.6 if that came late. Now: its review of record is `docs/reports/2026-12-02-v043-t04-plan-review.md` (2026-12-02,
PASS with fixes, applied here as worded and not reviewed again), and it is built on `feat/v043-rest` (`72ffa989`:
origin/main with `feat/v043-read-model` and `feat/v043-records-settings` merged). Lines were read at `dbfd8606`, which
adds only documents to it.

**Status:** r3, 2026-12-02. Draft D is signed: Amendment 2026-11-21d, signed by Quinn on 2026-12-02
(`docs/specs/2026-09-09-knowlu-cloud-design.md:1556-1573`; `HANDOFF.md:57-58`), so ruling 18's word is signed text (D1,
`:1565`). Review of record: `docs/reports/2026-12-02-v043-t04-plan-review.md`. T15 is built after the parent's two
task groups (parent §4, its 2026-12-02 paragraph), merges on green CI and passing reviews, and ships in the next tag.

**Parent:** `docs/specs/2026-12-01-v043-shown-design.md`, D9. Line numbers are those of the v0.4.3 integration base
(`dbfd8606`: origin/main plus `feat/v043-read-model` and `feat/v043-records-settings`, which carry T1, T3, T4, T8, T11, T12).

**Why Contract:** `status: archived` on a class note is vault format from the day it is first written (Amendment
2026-11-21d (1), cloud design `:1565`; roadmap `:1231`). The plan edits no contract-list file.

**Open tasks.** Quinn, 2026-12-02, on what ending a class does to its open tasks: "Yes, they stay (Recommended)". Nothing
here moves, closes or hides a task.

## The exact change

1. **The class's id reaches the page.** Tests first: 6, with its `id: physics` case.
   - `CourseEntry` (`engine/src/surface.rs:2371-2387`) gains `id: Option<String>`, taken from the note's `id:` only when
     `ids::is_id` holds (`engine/src/ids.rs:29`, as `engine/src/write.rs:304` reads a note's id), and skipped otherwise.
     It is serialised only when present; the doc comment (`surface.rs:2367-2369`) gains "except `id`, skipped when
     absent, so a note with none keeps today's key set". T17's §3.17 rewrite of `docs/surface/anatomy.md` names it.
   - It is filled in `courses()`'s entry build (`surface.rs:2414-2428`). T8's slot pass beside it (`:2432-2451`) is
     not touched.
   - The page needs it to call `set_fields`; a slug is never an object id (`app/static/js/pages/classes.js:15`). A
     class note made by hand has no id until the next `rank` gives it one (`ensure_ids`, `engine/src/cli.rs:467`), and
     the page draws no control for it until then.
2. **A value check.** Tests first: 4 and 5.
   - A new `commitments::check_course_status(vault, target, value)`, beside `check_console_edit`
     (`engine/src/commitments.rs:3656-3683`). It applies when the target, resolved (`ids::resolve_target`,
     `ids.rs:270-283`) and made canonical (`ids::resolve_lenient`, `pub(crate)`, `ids.rs:218`), is a file directly in
     the vault's own `courses/` folder, whatever its `id:` says. `courses/sub/x.md` is not a class note, as `courses()`
     reads only direct children (`surface.rs:2472-2479`).
   - Then the value must be the string `active` or `archived`. Anything else is refused as
     `status on a class can only be "active" or "archived", not {value}`, with `{value}` the JSON the page sent, and
     nothing is written. If `resolve_target` fails, the check returns `Ok(())`, so the existing error for an unknown id
     is unchanged.
   - Why the real folder and not the id: a hand-made class note has no id until `rank` runs, and would otherwise take
     any word (review X6). Why not the path's text: `resolve_target` keeps `..` (`commitments.rs:3664-3665`), so
     `tasks/../courses/x.md` is caught by where the file is. Notes other than class notes behave exactly as today.
3. **One call.** Tests first: 1 to 4, 10 and 11. `set_fields_inner` (`app/src/commands.rs:213-233`) calls the check
   when the field is `status`, after the null check at `:223` (which already refuses `null`).
4. **The bytes, which this plan pins.** Tests first: 1 to 3, 9 and 10. No new code path:
   - `literal_for` passes `archived` through unchanged (`commands.rs:205-211`). `console_ctx` reads the actor first,
     and a bad `config/actor.yaml` is its named line with nothing written (`commands.rs:157-164`; `write_literals`'
     `human_gate`, `write.rs:292`, is the second gate). `write_literals` (`write.rs:284-445`) then writes the journal
     record and replaces the one `status:` line (`:396-403`).
   - The note line is `status: archived`, **without quotes**. The record is `op: set`, `field: status`,
     `old: "active"`, `new: "archived"`, with the vault's human token and `via: dashboard` (`commands.rs:161-165`).
   - Undo writes `status: active` the same way; on the wizard's note (`status: active` unquoted,
     `app/src/scaffold.rs:836`) that gives back the original bytes. On a note with no `status:` line, ending adds one
     (`old` null, `write.rs:315-357`) and Undo leaves `status: active`, which reads the same (`commitments.rs:852`,
     `:867-870`). A quoted `status: "active"` comes back unquoted (review M4, X8).
   - A second End on an archived class is a no-op: no record, no byte, `ok: true` (F4, `write.rs:317-320`).
   - **Why without quotes:** every class note the wizard writes already holds it (`yamlemit::safe_dump_block`), and
     the console writes no status quoted (`commands.rs:152`). The journal records the same parsed word either way
     (`write.rs:314`, `:357`). An amendment card's `status: "archived"` (`engine/src/approvals.rs:551`, `:567-574`)
     stays valid, reads the same, and is not touched.
5. **The control** (`app/static/js/pages/class.js`, after T4's code on the integration base). Tests first: 7, and the
   live proof.
   - A current class's page gets "End this class", with a one-line confirm that says what stays: "Its 3 open tasks
     stay on your list.", "Its 1 open task stays on your list." for one, and no sentence for none. The count is the
     rows the page's Due section already lists (`dueRows`, `class.js:225-239`, the filter at `:231`). Quinn,
     2026-12-02: "Yes, they stay (Recommended)".
   - A class that is not current shows only "Make current", which writes `status: active`. Both toasts offer Undo,
     unless the state the call returns shows the entry's status unchanged (a no-op), when no Undo is offered.
   - The control is disabled while its call is in flight. The id rides a `data-course-id` attribute, never `data-id`,
     so `KnowluKit.watchSeen` (`app/static/js/kit.js:146-151`) sends no `object_seen` for it.
   - The class then sits under Not current (`classes.js:4-5`, `:101-102`).

**Not in this plan, and unchanged by design** (the new-semester core's, v0.4.6; draft D §5). These readers ignore
`status`, so an ended class keeps them as it was:
- What happens to the class's tasks: they stay on the list (Question 1, Quinn 2026-12-02). The leftover card is the core's (T-08, roadmap `:1365`; Amendment 2026-11-21d (3)).
- Feed items: `ingest` and `coursework` place items by `config/ingest.yaml`'s `course_map`, not by class status
  (`engine/src/ingest.rs:291-307`, `:1321-1325`), so an ended class can still receive a feed item.
- Grades: `course_refs` and `course_grades` read every class note (`engine/src/grades.rs:525-535`, `:898-907`), so an
  ended class's grades still show.
- `judge`: it still knows the slug (`engine/src/judge.rs:422-427`).
- The code table reads ended notes too (`commitments.rs:707-782`; draft D §5).
- Our mail service takes the code of every synced class note, with no status test
  (`cloud/supabase/functions/mail-process/index.ts:157-171`), so mail can still be matched to an ended class.
- Class commitments keep their meetings until their own `until:`; ending them with the class is T-13 (`:1363`).
- `term:` (Amendment 2026-11-21d (2)).
- Class colours (T8): an ended class keeps its own slot and the order file holds `create` records only
  (`surface.rs:2395-2403`, `:2509-2511`), so ending a class or making it current moves no colour in a vault of sixteen
  classes or fewer; T8's tests pin the rest. Test 9 pins it through this write.

## Files

| File | On the contract list? | What happens to it |
|---|---|---|
| `engine/src/surface.rs` | no | edited: `CourseEntry.id`; unit tests 3, 5, 6, 9 |
| `engine/src/commitments.rs` | no | edited: `check_course_status`; unit tests 3, 4, 5 |
| `app/src/commands.rs` | no | edited: one call |
| `app/static/js/pages/class.js` | no | edited: the control |
| `app/tests/commands.rs`, `app/tests/ui_classes.rs` | no | edited: tests |
| `engine/src/write.rs`, `journal.rs`, `yamlemit.rs`, `provenance.rs` | yes | **unchanged**: the write path, the record's shape, the quoting, and the actor test |
| `engine/src/ids.rs` | yes | **unchanged**: `is_id`, `resolve_target` and `resolve_lenient` are called, not edited |
| `engine/src/approvals.rs`, `sync.rs` | yes | **unchanged**: the amendment card, and what syncs (a class note already syncs, because `courses` is a note folder: `ids.rs:23-24`) |
| `engine/tests/fixtures/**`, and the oracle and sync tests | yes | **unchanged**, and must pass |

**Collisions.** T12 is already on the base, so T15's `commands.rs` and `app/tests/commands.rs` edits follow it with no
rebase. T15 adds no Tauri command: no `generate_handler!` list, `handler_lists.rs` or `ui_shell.rs` count moves.
v0.4.8's E-1 and A-1 (`set_fields_inner`, `check_console_edit`; their plan is not on this base, `unverified`) rebase on
T15. v0.4.4's T9a on `class.js` follows T15. v0.4.6's C4, C5, C14, C15a and C15b rebase on T15 (its A1, A2, A8, A9).

## The tests, written first and seen to fail

1. **Ending a class** (`app/tests/commands.rs`), on a class note as the wizard writes it: an `id: course_…` line and
   `status: active` unquoted (`scaffold.rs:831-842`). The note at `app/tests/commands.rs:882` has no `id:`, so the
   test's note adds one. After `set_fields` with `{"status": "archived"}`, the bytes equal the original with exactly one
   line changed, to `status: archived`, CRLF kept; the newest record has `op` set, `field` status, `old` "active",
   `new` "archived", the vault's human actor and `via` dashboard.
2. **Undo** (same file). On that note, setting `active` gives back the original bytes exactly.
3. **No status line.** In `app/tests/commands.rs`: ending adds `status: archived` (record `old` null) and Undo leaves
   `status: active`. Both forms read as current in `courses()` (`surface.rs` unit tests) and in `active_courses`
   (`commitments.rs` unit tests; it is private, `commitments.rs:855`).
4. **Refusals write nothing**, to the note or the journal (`app/tests/commands.rs`). On a class note `"done"`, `""` and
   `3` are refused with the words of step 2, the envelope `ok: false` with that error and the current `state`; `null`
   keeps its own error (`:223`). The same on a class note with no `id:` addressed by its path, and on one addressed as
   `tasks/../courses/<file>.md`. A task can still be set to `"done"`. In `commitments.rs` unit tests:
   `check_course_status` passes `"done"` for `courses/sub/x.md`, which is not a class note.
5. **Readers.** `status: "archived"` (quoted, as a card writes it) and `status: archived` both read as not current, in
   `courses()` (`surface.rs` unit tests) and `active_courses` (`commitments.rs:855-883`, its unit tests).
6. **The read model** (`surface.rs` unit tests). `CourseEntry` carries the note's id when `ids::is_id` holds; an entry
   whose `id:` is not an opaque id (`id: physics`) carries no `id`. `courses_ordered_by_title_slotted_by_slug`
   (`surface.rs:6086-6103`) keeps its key set, because its notes have no id. `surface_oracle.rs`'s three tests pass
   unchanged.
7. **The UI** (`ui_classes.rs`, which pins source text, `:12-14`). `class.js` draws the control only for an entry with
   an `id`, calls `set_fields` with `{status: "archived"}` and `{status: "active"}` on that id, and carries the id in
   `data-course-id`, never `data-id`. "Listed under Not current after ending" is the live proof's.
8. **Done.** An ended class never appears in Done, because the closed list holds tasks only (`closed_task`,
   `surface.rs:1918-1931`).
9. **Colours** (`surface.rs` unit tests). On a three-class vault with `state/course-order.json` written by
   `write_course_order` (`surface.rs:2539`), ending one class through `write::write_literals` with a
   `console_ctx`-shaped context leaves the order file's bytes unchanged after a second `write_course_order`, and every
   entry's `slot` unchanged; "Make current" leaves both unchanged again.
10. **Second click** (`app/tests/commands.rs`). `archived` on an archived class writes no record and no byte and returns
    `ok: true`.
11. **A bad `config/actor.yaml`** (`app/tests/commands.rs`). End is refused with the reader's named line
    (`journal::read_human_actor`, through `console_ctx`, `commands.rs:157-164`), and nothing is written.

**The live proof** (the main session, the parent's §6 step 3, scratch profile and vault): end a class, see it under Not
current and gone from the sidebar (`app/static/js/shell.js:60`) and Home's domain row (`app/static/js/pages/home.js:98`);
after the toast has gone, Make current brings it back to all three, with its colour unchanged.

## Who builds and who reviews

- **Steps 1 to 4** (engine and command): `contract-engineer` (Opus 5.5, xhigh), as roadmap `:1240` assigns.
- **Step 5** (the control): `console-ui` (Opus 5.5, high).
- **Review:** `contract-reviewer` (Opus 5.5, xhigh) reads the whole diff, and `reviewer` (Opus 5.5, high) reads the page.
- **The live run:** the main session (the parent's §6, step 3).

## Fidelity ledger

The signed text is Amendment 2026-11-21d (`docs/specs/2026-09-09-knowlu-cloud-design.md:1556-1573`, signed 2026-12-02).
Draft D (`docs/specs/2026-12-01-amendment-draft-d-new-semester.md`, r3) is the draft as it stood; its §5 and U6 are its reasoning, not signed words.

| Source | What it says | This plan |
|---|---|---|
| Ruling 18 (ledger 08:44, round 4, item (3); roadmap `:97-101`) | Quinn's words: "Approve all five (Recommended)", approving the planner's Q13-Q17. The controller's record of what those are: "classes stay in courses/ marked ended … the status word is archived" (draft D §1 keeps the two apart, its row 18) | The note stays in `courses/`, and the line is `status: archived` |
| Amendment 2026-11-21d (1), D1 (signed; cloud design `:1565`) | "keeps its note in `courses/`, with `status: archived`. That word is vault format … never renamed." | The same word, with a byte test (test 1), and nothing that can rename it |
| Amendment 2026-11-21d (3), D3 (signed; cloud design `:1569`) | "From v0.4.6 on, an ended class's leftover tasks are offered on a review card, however the class was ended" | Until then the tasks stay (Question 1, answered 2026-12-02); the card is the core's (T-08) |
| Draft D, §5 | The bytes, a value check, the undo, an `id` on the class entry, and the Done list | Change 4; tests 1 to 4; change 1; test 8 |
| Draft D, U6 | No frozen reference moves | Test 6 |
| Roadmap `:1231`, `:1240`, `:1242` | Contract and one page; `contract-engineer`; the live proof shows "a class ended and shown under Not current" | This plan; the builders above; the live proof |
| Term inventory (private, beside the ledger: `term-rollover.md:48`), smallest slice | The `id`, the control, and `set_fields` with `status: archived` | The same |
| Plan ruling Q2-c (`commitments.rs:852`) | An absent status or `active` means current | Unchanged |

## Stop conditions

- **A reference test fails** (any frozen or read-model reference): stop. The change is wrong.
- **The bytes are wrong:** the line is not exactly `status: archived`, or Undo does not give back the wizard's note's
  original bytes. Stop.
- **A contract-list file needs an edit:** stop and re-plan.
- **The signed word is not `archived`:** D1 is signed with `archived` (cloud design `:1565`). If a later signed amendment changes it, stop and re-plan.
- **A reader of `status` treats an archived class as anything but not current:** `courses()`, `active_courses`, the
  page's Current and Not current groups, the sidebar (`shell.js:60`) and Home's domain row (`home.js:98`), the last
  three through `KnowluCourses.active` (`app/static/js/fmt.js:118-122`). Stop and report. The readers listed as
  unchanged by design are not this condition (review M3).
- **A colour moves** when a class is ended or made current, in a vault of sixteen classes or fewer. Stop and report.

## Reviews

- **2026-12-01, round 1 and re-review (PASS):** M3, X5 (the stop condition covers `status` readers only), M4, X8 (what
  Undo gives back for each form), M10 (draft D's path), X6 (the check goes by the real folder), X9 (Quinn's words and
  the controller's record apart), W1 (v0.4.2's Done fix merged), and the cross-document item (where the plan ships if
  draft D were signed late). Superseded 2026-12-02: draft D is signed, and the status line says where T15 ships.
- **2026-12-02, review of record** (`docs/reports/2026-12-02-v043-t04-plan-review.md`): I1 to I4 and M1 to M9, and
  section 8's replacements, applied as worded. M7's two cites into this plan sit in the v0.4.6 plan, which this pass
  does not edit.

## Before the pilot

None found. The signed D1 and D3 match this plan, and `site/` says nothing about ending a class.

## Questions that are Quinn's

1. **What happens to the open tasks of a class the student ends by hand?** Amendment 2026-11-21d (3) reads "From v0.4.6
   on, an ended class's leftover tasks are offered on a review card, however the class was ended" (cloud design `:1569`);
   until v0.4.6, this question decides.
   - **Quinn, 2026-12-02:** "Yes, they stay (Recommended)" (the parent's Question 5). They stay on the list, and the
     confirm says how many.
   - **Why:** Knowlu changes nothing the student has not confirmed, and the core's leftover card (T-08) offers them from v0.4.6.
