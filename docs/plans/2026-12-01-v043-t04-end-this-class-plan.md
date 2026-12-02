# T-04 "End this class": one-page Contract plan (v0.4.3)

**Review status, 2026-12-01.** Round 1: `docs/reports/2026-12-01-v043-review.md`. Re-review:
`docs/reports/2026-12-01-v043-rereview.md`, verdict PASS. Open items applied as worded after the re-review; not reviewed
again.

**Status:** draft r2, 2026-12-01, after review r1 (`docs/reports/2026-12-01-v043-review.md`). Its review of record
follows draft D's signature, because it rests on ruling 18, which is only in the ledger so far (constraint 8, roadmap
`:547-549`). If draft D is signed too late for v0.4.3, this plan ships in the release the parent's §4 names: v0.4.4,
failing that v0.4.6.

**Parent:** `docs/specs/2026-12-01-v043-shown-design.md`, D9. Line numbers in `engine/src/surface.rs` are origin/main
`bf0e0ffb`'s (the parent's header says how they were read).

**Why Contract:** `status: archived` on a class note is vault format from the day it is first written (draft D's D1;
roadmap `:1231`). The plan edits no contract-list file.

## The exact change

1. **The class's id reaches the page.** `CourseEntry` (`engine/src/surface.rs:2309-2325`) gains `id: Option<String>`,
   taken from the note's `id:` (`course_…`, `engine/src/ids.rs:27`) and skipped when absent.
   - It is filled in `courses()` (`:2353-2370`).
   - The page needs it to call `set_fields`, and a slug is never an object id (`app/static/js/pages/classes.js:15`).
   - The page draws "End this class" only for an entry with an id. A class note made by hand has none until the next
     `rank` gives it one (`ensure_ids`, `engine/src/cli.rs:467`).
2. **A value check.** A new function, `commitments::check_course_status(vault, target, value)`, placed beside
   `check_console_edit` (`engine/src/commitments.rs:3656-3683`).
   - It applies when the target note, resolved (`ids::resolve_target`, `ids.rs:270-283`) and then made canonical with
     `ids::resolve_lenient` (`pub(crate)`, `ids.rs:218`), sits directly in the vault's own `courses/` folder,
     whatever its `id:` says. Then the value must be the string `active` or `archived`. Anything else is refused by
     name, and nothing is written.
   - Why the real folder and not the id: a hand-made class note has no id until `rank` runs, and would otherwise take
     any word (review X6). Why not the path's text: `resolve_target` keeps `..` (the review M1 comment at
     `commitments.rs:3664-3665`), so `tasks/../courses/x.md` must be caught by where the file is, not how it is named.
   - Notes other than class notes behave exactly as today.
3. **One call.** `set_fields_inner` (`app/src/commands.rs:213-233`) calls the check when the field is `status`, next to
   the null check at `:223`.
4. **The bytes, which this plan pins.** No new code path:
   - `literal_for` passes `archived` through unchanged (`commands.rs:205-211`). `write_literals` then replaces the one
     `status:` line (`engine/src/write.rs:284-445`), writing the journal record first and the note second
     (`:396-403`).
   - The note line is `status: archived`, **without quotes**.
   - The record is `op: set`, `field: status`, `old: "active"`, `new: "archived"`. The actor is the vault's human token,
     with `via: dashboard` (`commands.rs:161-165`).
   - Undo writes `status: active` the same way. On the wizard's class note, which holds `status: active` unquoted
     (`app/src/scaffold.rs:836`), that gives back the original bytes.
   - On a note with no `status:` line, ending adds the line and the record's `old` is null (`write.rs:315-357`). Undo
     then leaves `status: active`, a line the note did not have, which reads the same: absent and `active` both mean
     current (`commitments.rs:852`, `:867-870`). A note with `status: "active"` comes back unquoted (review M4, X8).
   - **Why without quotes:**
     - It is what every class note the wizard writes already holds (through `yamlemit::safe_dump_block`), and what
       every status the console writes looks like (`commands.rs:152` does not quote `status`).
     - The journal records the same parsed word either way (`write.rs:314`, `:357`).
     - An amendment card writes `status: "archived"` with quotes (`engine/src/approvals.rs:551`, `:567-574`). That form
       stays valid, is read the same way, and is not touched here.
5. **The control** (`app/static/js/pages/class.js`, on `bf0e0ffb`, which already has v0.4.2's `0684df3a`).
   - A current class's page gets "End this class". A one-line confirm says what stays: "Its 3 open tasks stay on your
     list."
   - The class then sits under Not current (`classes.js:4-5`), and Undo is in the toast.
   - A class under Not current gets "Make current", which writes `status: active`.

**Not in this plan, and unchanged by design** (the new-semester core's, v0.4.6; draft D §5). These readers ignore
`status`, so an ended class keeps them as it was:
- What happens to the class's tasks (Question 1). The leftover card is the core's (T-08, roadmap `:1365`; draft D, D3).
- Feed items: `ingest` and `coursework` place items by `config/ingest.yaml`'s `course_map`, not by class status
  (`engine/src/ingest.rs:270-286`, `:1253-1257`), so an ended class can still receive a feed item.
- Grades: `course_refs` and `course_grades` read every class note (`engine/src/grades.rs:405-415`, `:771-780`), so an
  ended class's grades still show.
- `judge`: it still knows the slug (`engine/src/judge.rs:422-427`).
- The code table reads ended notes too (`commitments.rs:686-765`; draft D §5).
- Our mail service takes the code of every synced class note, with no status test
  (`cloud/supabase/functions/mail-process/index.ts:157-171`), so mail can still be matched to an ended class.
- Class commitments keep their meetings until their own `until:`; ending them with the class is T-13 (`:1363`).
- `term:` (draft D, D2).

## Files

| File | On the contract list? | What happens to it |
|---|---|---|
| `engine/src/surface.rs` | no | edited: `CourseEntry.id` |
| `engine/src/commitments.rs` | no | edited: `check_course_status` |
| `app/src/commands.rs` | no | edited: one call |
| `app/static/js/pages/class.js` | no | edited: the control |
| `app/tests/commands.rs`, `app/tests/ui_classes.rs` | no | edited: tests |
| `engine/src/write.rs`, `journal.rs`, `yamlemit.rs`, `provenance.rs` | yes | **unchanged**: the write path, the record's shape, the quoting, and the actor test |
| `engine/src/ids.rs` | yes | **unchanged**: `resolve_target` and `resolve_lenient` are called, not edited |
| `engine/src/approvals.rs`, `sync.rs` | yes | **unchanged**: the amendment card, and what syncs (a class note already syncs, because `courses` is a note folder: `ids.rs:23-24`) |
| `engine/tests/fixtures/**`, and the oracle and sync tests | yes | **unchanged**, and must pass |

## The tests, written first and seen to fail

1. **Ending a class** (`app/tests/commands.rs`), on a class note as the wizard writes it: an `id: course_…` line and
   `status: active` unquoted (`scaffold.rs:831-842`). The note at `commands.rs:881` has no `id:`, so the test's note
   adds one.
   - After `set_fields` with `{"status": "archived"}`, the note's bytes equal the original with exactly one line
     changed, to `status: archived`, and CRLF is kept.
   - The newest journal record has `op` set, `field` status, `old` "active", `new` "archived", the vault's human actor,
     and `via` dashboard.
2. **Undo.** On that note, setting `active` gives back the original bytes exactly.
3. **A class note with no status line.** Ending adds `status: archived` (record `old` null); Undo leaves
   `status: active`; both before and after read as current in `courses()` and `active_courses`.
4. **Refusals write nothing**, neither to the note nor to the journal.
   - These are refused on a class note: `"done"`, `""`, `null` and `3`.
   - They are refused on a class note with no `id:`, addressed by its path, and on one addressed as
     `tasks/../courses/<file>.md`.
   - A task can still be set to `"done"`, as today.
5. **Readers.** `status: "archived"` (quoted, as a card writes it) and `status: archived` both read as not current, in
   `courses()` and in `active_courses` (`commitments.rs:855-883`).
6. **The read model.** `CourseEntry` carries the note's id when it has one. `courses_ordered_by_title_slotted_by_slug`
   (`surface.rs:5757-5774`) keeps its key set, because its notes have no id. `surface_oracle.rs`'s three tests pass
   unchanged.
7. **The UI** (`ui_classes.rs`). The class page draws the control with the class's id, and none for an entry with no
   id. After ending, Classes lists the class under Not current.
8. **Done.** An ended class never appears in Done, because the closed list holds tasks only (`surface.rs:1876-1889`).

## Who builds and who reviews

- **Steps 1 to 4** (engine and command): built by `contract-engineer` (Opus 5.5, xhigh), as roadmap `:1240` assigns.
- **Step 5** (the control): built by `console-ui` (Opus 5.5, high).
- **Review:** `contract-reviewer` (Opus 5.5, xhigh) reads the whole diff, and `reviewer` (Opus 5.5, high) reads the
  page.
- **The live run:** the main session runs it (the note's §6, step 3).

## Fidelity ledger

Draft D is `docs/specs/2026-12-01-amendment-draft-d-new-semester.md` (worktree `draft-d`, r3 after its re-review,
unsigned).

| Source | What it says | This plan |
|---|---|---|
| Ruling 18 (ledger 08:44, round 4, item (3); roadmap `:97-101`) | Quinn's words: "Approve all five (Recommended)", approving the planner's Q13-Q17. The controller's record of what those are: "classes stay in courses/ marked ended … the status word is archived" (draft D §1 keeps the two apart, its row 18) | The note stays in `courses/`, and the line is `status: archived` |
| Draft D, D1 (unsigned) | "keeps its note in `courses/`, with `status: archived`. That word is vault format … never renamed." | The same word, with a byte test (test 1), and nothing that can rename it |
| Draft D, D3 (unsigned, `:64-67`) | "From v0.4.6 on, an ended class's leftover tasks are offered on a review card, however the class was ended" | Until then the tasks stay (Question 1); the card is the core's (T-08) |
| Draft D, §5 | The bytes, a value check, the undo, an `id` on the class entry, and the Done list | Change 4; tests 1 to 4; change 1; test 8 |
| Draft D, U6 | No frozen reference moves | Test 6 |
| Roadmap `:1231`, `:1240`, `:1242` | Contract and one page; `contract-engineer`; the live proof shows "a class ended and shown under Not current" | This plan; the builders above; the note's §6 |
| Term inventory, smallest slice (`term-rollover.md:48`) | The `id`, the control, and `set_fields` with `status: archived` | The same |
| Plan ruling Q2-c (`commitments.rs:852`) | An absent status or `active` means current | Unchanged |

## Stop conditions

- **A reference test fails** (any frozen or read-model reference): stop. The change is wrong.
- **The bytes are wrong:** the line is not exactly `status: archived`, or Undo does not give back the wizard's note's
  original bytes. Stop.
- **A contract-list file needs an edit:** stop and re-plan.
- **Draft D is not signed:** do not start. If D1 is signed with a different word, re-plan.
- **A reader of `status` treats an archived class as anything but not current:** `courses()`, `active_courses`, or the
  page's Current and Not current groups. Stop and report. The readers listed above as unchanged by design are not this
  condition (review M3).

## Review r1: what was done

- **M3, X5:** the stop condition covers the readers of `status` only; ingest, coursework, grades, judge, the code table
  and the mail service are listed as unchanged by design.
- **M4, X8:** change 4 and tests 2 and 3 say what Undo gives back for each form of the status line.
- **M10:** the ledger cites draft D's path.
- **X6:** the check goes by the note's real folder, so a class note with no `id:` is covered; test 1's note carries an
  id; the page shows no control for an entry with none.
- **X9:** the ledger labels Quinn's words and the controller's record apart.
- **W1:** line numbers are `bf0e0ffb`'s; the wait on v0.4.2's Done fix is gone, because it is merged.

### Cross-document read

- **No release for a late signature** (Important) applied: the status line names where this plan ships if draft D is
  signed late, as the parent's §4 rules. The parent's §6 step 3 runs in that release.

## Re-review: what was done

The re-review (`docs/reports/2026-12-01-v043-rereview.md`, PASS) found nothing new in this plan. Applied with it:
- **Draft D's D3, quoted as it now reads** (as the re-review's N3 has draft A's C3 re-quoted, after both drafts applied
  their own re-reviews): Question 1 and a ledger row quote D3's leftover sentence. D1's quote in the ledger still
  matches D1's words.
- **For Quinn:** the re-review's fifth decision is Question 1 below, which keeps its number because draft D's D1 and
  v0.4.6's design (its A9) cite it. It is the parent note's Question 5 too.
- The questions now come last. Roles were already on the 2026-12-01 map.

## Questions that are Quinn's

1. **What happens to the open tasks of a class the student ends by hand?** Draft D's D3 reads "From v0.4.6 on, an ended
   class's leftover tasks are offered on a review card, however the class was ended" (draft D `:65-66`), and its D1
   leaves the weeks before v0.4.6 to this question (`:51-52`).
   - **Recommendation:** they stay on the list, and the confirm says how many.
   - **Why:** Knowlu changes nothing the student has not confirmed, and the core's leftover card (T-08) offers them
     from v0.4.6.
