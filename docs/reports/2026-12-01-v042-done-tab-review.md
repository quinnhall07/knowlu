PASS

# v0.4.2 Done tab (S-02, H-13, F-19): pre-push review

- Branch `fix/v042-done-tab`, worktree `.claude/worktrees/v042-done`, diff `origin/main...HEAD`, 5 commits
  (`6ac5d975` engine, `e0eb6f7c` anatomy, `c3ad5bd8` tasks, `0684df3a` class page, `89f77269` ui-fixture t10).
- Plan: roadmap section 5.8 (v0.4.2), size Small.
- Verdict: PASS_WITH_FIXES. There are four minor findings and nothing important. Each one closes with a small, specified change.
- Not run here: cargo and the t10 Playwright check. This reviewer's Bash is limited to git diff, log and show.
  Before the push, the controller runs `cargo test --workspace` (0 warnings) and `python scripts/ui-fixture/checks/t10.py`, and also `t10.py --make` followed by `git diff --exit-code scripts/ui-fixture/envelopes` to prove the envelopes regenerate byte for byte.

## Gates and scope

- **No contract-list file is in the diff.** The 13 files are surface.rs, anatomy.md, three css files, kit.js, class.js, tasks.js,
  ui_classes.rs, ui_tasks.rs, t10.py and the two t10 envelopes. `surface.rs` is not on the contract list.
- **Nothing under `engine/tests/fixtures/` changed**, and neither did `engine/tests/surface_oracle.rs`. The three `surface-today-*.json`
  references each carry `"closed_this_week": []`, so the new row shape cannot reach them. The roadmap's "no reference changes" holds.
- **LF endings:** `git ls-files --eol` reports i/lf w/lf on all 13 files, and `git diff --check` is clean.
- **Single-user assumptions:** none. The test data is invented (PHY 101, ENG 102, ABC 101, `task_a1b2...`), and no path, account or
  credential is named.
- **No chip, ring or badge was added.** The done mark is the kit's existing check SVG (`CHECK_SVG`, kit.js:38), drawn filled. It moved
  from tasks.js's private `DONE_MARK` into `KnowluKit.doneMarkHtml`, and `.tk-done` became `.ck-done`. No `tk-done` or `DONE_MARK` reference is left.

## Engine half

**(1) No writes, and deterministic.** `closed_task` makes only reads: `Task::from_file_with_meta` and `ids::kind_for`, which is pure.
The undo check still uses `ids::read_meta`. The order comes from the journal's sorted read, and `moved_to`, `by_path` and
`completion_closes` are BTree collections, so the same input gives the same output.

**(3) The author's four decisions: could a student see a wrong Done list?**

- *A missing or unreadable note gets no row.* This is what the open list does: `load_task_notes` skips the same notes and names them in
  `list.unreadable`. Scenario: a student breaks a done task's YAML by hand. The task leaves Done, and the unreadable line above the list
  names it. That is not a wrong list. A note removed in Explorer also drops out, which is right, because nothing is left to show.
- *Re-opened means a later status-to-active record, or a `tasks/` note that reads active now.* This matches the open list's own
  rule (`models.rs:311/326`, `status == "active"`, with absent `status` defaulting to `active`), so a task is never in both Open and Done
  and never in neither. There is one case worth knowing about, and it is correct. Coursework can set `progress: 100` while `status` stays `active` (zyBooks
  percent). That task now shows once, in Open at 100%, instead of in both tabs. It joins Done when the completion agent writes
  `status: done`. Undo writes `set_fields {status: active}`, which is a re-open record, so the row leaves at once (tested).
- *Nothing in `archive/` counts as open, so a task deleted while still active is listed.* A student can see a misleading row here.
  If they delete a task they added by mistake (Details > Delete, `commands.rs:334` -> `write::delete`), it appears under Done this
  week as "You", now with its real title. The same happens on a device that settles a sync tombstone, or after a restore archives
  local notes. This was already true before the branch, when the row showed the file stem. The branch keeps it on purpose, and anatomy now says so.
  It is not a finding. It is listed under For Quinn below.
- *`path` and `undo` keep their old meaning.* `path` is still the row key (the first close's path). `undo` is still read at that key, so a
  moved or deleted note offers no Undo, as before.

**(4) The three changed tests**

- `closed_this_week_reads_the_journal_and_marks_who`: the `approvals/c.md` row is gone, which is the behaviour S-02 asks for. However,
  that row was the **only** test of the `system` mark, so the mark is now untested. See M2.
- `closed_this_week_flags_undo_only_for_a_live_completion_close`: row `d` (a completion close whose note now reads `active`) is no longer
  listed, so its `undo: false` assertion went away. That is the re-open rule the task asks for, and `a_reopened_task_is_not_listed`
  covers it directly. This is not a weakened test.
- `a_student_action_reads_as_me_and_you`: only setup changed. It now writes the three notes the records name, and its expectations are unchanged.

**(5) The new tests fail without the behaviour.** On the old code, `closed_rows_are_tasks_only_each_with_its_title_and_class` would list
the approval cards and commitments and use stem titles. `a_reopened_task_is_not_listed` would list A, B, C, D in first-close order. `a_closed_task_that_moved_is_one_row_read_where_it_lives` would give three rows and stem titles. The two UI tests assert
`classHtml(k)`, `doneMarkHtml` and `doneRows`, none of which existed before.

**anatomy.md §3.13 against the code:** it matches, except for the order sentence (M1) and the `id` wording (M3). The `system` mark is emitted but
§3.13 lists only me, agent and lapsed, and `lapsed` is never emitted. Both of those were already true before the branch, and the doc comment says so.

## UI half

- **(6)** `keepClosed` reads only `CLS`, `DUE`, `Q`, `k.title` and `k.course` (through `slugOf` and `classWords`). `closedHtml` reads `mark`, `id`, `undo`, `course`,
  `title` and `when`. Neither reads `path` or `status`, and `done_lists_the_closed_list_as_it_comes` enforces that. Every engine string is escaped:
  `h(k.title)`, `h(KnowluFmt.done(k.when))`, `h(who)`, and in `classHtml` `h(entry.title || entry.slug)` / `h(r.course)` plus `encodeURIComponent` on the href. The slot class is escaped in `doneMarkHtml` and `doneRowHtml`. The order is never re-sorted.
- **(7)** `class.js:227-231` `doneRows` uses Due's own rule, character for character (`class.js:200-201`):
  `KnowluCourses.match(course)`, then `entry.slug === SLUG`, otherwise `course != null && course === SLUG`.
- **(8)** `doneRowHtml` is an `li` holding a `span` mark, a `span` name and a `span` date. It has no `data-id`, `data-open`, `data-det` or button, the test enforces that, and the
  t10 probe checks `controls == 0` and `data-id == null` in the DOM.
- **(9)** The envelopes look rebuilt, not hand-edited. Besides the titles and `course`, both `revision` hashes changed (`e75df63b1737` ->
  `bcb1e9659d66`, `72b249876d19` -> `0d09c8ebd2c8`). A hand edit could not produce those. The rest agrees with the new `t10_tasks`: the
  approval card is created then deleted (`pending: 0`), and task 403 ends at `progress: 0` and `active`, unchanged in `list.rows`. The byte-for-byte proof is the
  `--make` re-run above.
- **(10)** No grade ring. The class page gains a heading and a plain list.

## Findings

### M1 — the order is each note's first close, but the docs say latest close (minor)

- **Where:** `engine/src/surface.rs:1949-1951` (`if !by_path.contains_key(&path) { order.push(...) }`). The docs that claim otherwise are
  `docs/surface/anatomy.md:428-429` ("in the order of each note's latest close"), the doc comment at `surface.rs:1890-1891`,
  `app/static/js/pages/tasks.js:6`, `app/static/js/pages/class.js:102` and `app/tests/ui_tasks.rs:236`.
- **Problem:** a row keeps the position of its first close since the last re-open, but `when` is overwritten by each later close.
- **Scenario:** Monday the student ticks A. Tuesday they tick B. Wednesday they delete A from Details. Done shows A ("Done Wed") above B
  ("Done Tue"). The rows are out of date order, and the class page's list has the same order.
- **Fix:** make the code do what the docs say, which is the intent of `a_reopened_task_is_not_listed`. Replace lines 1949-1951 with
  `order.retain(|p| *p != path); order.push(path.clone());`. A single write that closes on two fields still makes one row at one position. Add a test: A
  closes at 10:00, B at 11:00, A is deleted at 12:00, and the result is `[B, A]`. The three references have empty closed lists, so nothing else moves.

### M2 — the `system` mark lost its only test (minor)

- **Where:** `engine/src/surface.rs:3189`, `:3217-3219` and `:3230`.
- **Problem:** the approval card closed by `system:approvals` was the only test of `mark == "system"`. No other test asserts it (grep for
  `"system")` finds none).
- **Scenario:** a later edit to the mark ladder at `surface.rs:1948` turns a `system:*` close into "me". The Done tab then says "You"
  for work the system did, and no test fails.
- **Fix:** turn `c` into a task. Write `tasks/c.md` with `status: done`, and make record `c` a `set` of `status` to `done` by `system:approvals` at 17:00.
  Expect `[("tasks/a.md","me"), ("tasks/b.md","agent"), ("tasks/c.md","system")]`. `closed_rows_are_tasks_only_each_with_its_title_and_class` already proves that approval cards are excluded.

### M3 — a closed row's `id` is described wrongly (minor)

- **Where:** `docs/surface/anatomy.md:438` ("`id` (the closing record's, or `null`)") and `app/tests/ui_classes.rs:208-209`
  ("A close's id is a journal record's, never a note's").
- **Problem:** a journal record's `id` field *is* the note's `id:`. Records carry no id of their own (`journal.rs:293`;
  `write.rs:594-595` for `delete`). The UI author read the fixture correctly.
- **Scenario:** a later author trusts the comment, adds a "look up the note for this close" step, or removes the Done row's `data-id`
  as if it were not a note id. Undo, which posts this id to `set_fields`, depends on it being the note's id.
- **Fix:** in anatomy, write "`id` (the note's `id:`, as the closing record carries it; `null` when the note had none)". In ui_classes.rs:208, write "A close's
  id is its note's, but the class page's done list is read-only: the row carries no data-id, so it opens nothing and is never observed
  (I9)." Optionally, add the same sentence as a doc comment on `Closed::id`.

### M4 — a new task made at a moved row's old path inherits that row (minor)

- **Where:** `engine/src/surface.rs:1926` and `:1939-1943`, with `:1985`.
- **Problem:** `moved_to` is keyed by the old path. A different note later created at that path keeps writing to the old row's key, and
  the row is still read at the old note's new location.
- **Scenario:** Monday the student ticks "Read ch 3" (`tasks/read-ch-3.md`) and then deletes it, so it moves to `archive/read-ch-3.md`. Tuesday they
  add a new "Read ch 3" for another class, which gets the same free slug, and tick it. Done shows one row that carries the archived note's title and class, not two rows.
  If they then re-open the new task, the old one also leaves Done. Before the branch the two also merged into one row, so this only makes it a little more visible.
- **Fix:** at the top of the loop, add `if op == "create" { if let Some(to) = moved_to.remove(at) { if let Some(row) = by_path.remove(at) { by_path.insert(to.clone(), row); for p in order.iter_mut() { if *p == at { *p = to.clone(); } } if completion_closes.remove(at) { completion_closes.insert(to.clone()); } } } }`.
  This re-keys the old row under where its note lives, and the new note starts clean at `at`. Add a test for close, delete, create at the same path, close, and expect two rows with the right titles.

## Answers

**(a) Is a closed row's id the closing record's or the note's?** Both, because they are the same value. The engine copies the closing record's
`id` field (`surface.rs:1960`). Every `write` path fills that field with the note's frontmatter `id:` (`journal.rs:293`, `write.rs:594-595/622-623`). Records have no id of their own.
`app/tests/commands.rs:414` already asserts that a row's `id` equals the list row's note id after a check-off, and the regenerated envelope shows
`task_a1b2c3d402`. Undo on Tasks > Done is correct. `data-undo-close="h(k.id)"` posts `set_fields {id, fields: {status: "active"}}`
(`tasks.js:222-224`), which resolves the note by id. Undo is drawn only when `k.undo && k.id`, and `undo` is true only while the note still reads `done` at its
original path, so the id always names a live note. The wording fix is M3.

**(b) Where do "You / Knowlu / Lapsed" go?** Neither anatomy nor a signed spec decides it. Anatomy §3.13 says only that the row answers "did I do it or did
the system?" and lists the marks. The v0.4.0 design note §Tasks (`docs/specs/2026-11-17-v0.4.0-new-ui-design.md:271-275`) fixes the columns:
check, Task, Class, Due, Estimate. The who-mark had been sitting in the Class column. Now that a close carries its class, the column has to hold the class, so moving the mark beside the date is
console-ui's call inside that note. The unsigned 10-23 direction briefs say only "each with who closed it". Recommendation: accept it as is.

**(c) Does a spec decide the heading "Done this week"?** No. The roadmap says "Due with its done list" (`roadmap:358`), the Tasks tab says "Done", and the
read model and anatomy heading are `closed_this_week` / "CLOSED THIS WEEK". The heading follows anatomy's own name. One caveat: the window is
the last 7 days, not the calendar week, so on a Monday it lists last Tuesday's closes. Recommendation: keep it. Change it to "Done" only if Quinn wants it to
match the tab word.

## Notes, not findings

- Anatomy says a closed row is "never ... a course". `kind_for` decides a course by its folder, so a course note deleted into `archive/` would read
  as a task. Nothing in `engine/src` or `app/src` deletes a course note today, so this cannot happen now. If it ever matters, `closed_task` can also check
  `kind_for` on the row key's path.
- HANDOFF.md:157 still lists the Done tab under "Small items for a point release". That is docs-keeper's update after the merge.
- Roadmap 5.8's live proof ("The Done tab on a scratch vault with a re-opened task") is the controller's step before the PR is called ready.

## For Quinn

- **Deleted is not done.** A task the student deletes, or one archived by a sync tombstone or a restore, is listed under Done this week
  with their mark and now its real title. This was true before the branch, and the author kept it deliberately. Recommendation: keep it for v0.4.2
  (honest about what left the list, and no reference change). Consider dropping `op: delete` of a still-`active` task from the closed list in a later release,
  if the "Done" heading should mean finished.
