FAIL

# Review, round 1 of 2: v0.4.12, the syllabus (the plan, re-cut)

**Document:** `docs/plans/2026-12-02-v0412-syllabus-recut-plan.md` on `docs/v0412-syllabus-recut` (untracked, 960 lines).
**Mode:** spec/plan. **Reviewed:** 2026-12-03. **Result:** FAIL, 0 critical, 13 important, 5 minor.
Nothing was edited. Every cite below was read in this worktree unless it says otherwise.

The engine half's facts are sound: of some sixty cites opened, every code cite was exact (list at the end). The
failures are in three places: where the plan's "Now" lines were written without the old briefs (§16 item 1), the UI
half's fit with what the read model carries and with the v0.4.0 mockup, and the two forward questions (credits,
weighted grade), whose recommendations rest on claims the signed spec does not support.

## What passed

- **The cap, with its test named.** Ledger row 10 ties "15 new proposals a day, overflow snoozed, `defer_over_budget`
  untouched and first" to T4d and T4d'a and to T4dt group B's sum-of-15 cases; stop 5 backs it. The hook's place
  (`cli.rs:493`, `:502-503`) is as cited. No new task files a card of its own.
- **Contract-list ownership.** `approvals.rs` and `sync.rs` are edited once, by T4e (`contract-engineer`,
  `contract-reviewer`); the sync test file by P2; the page's bump (§15) is `contract-engineer`'s. No other task names a
  contract-list file, and stop 4 holds it.
- **Frozen references.** No task writes under `engine/tests/fixtures/`; T1 and T15t put made-up inputs outside it; the
  `syllabi` region and the late group are left out when empty (`surface.rs:2436-2445` is the pattern, as cited).
- **No real data.** T1, T7a, S1, S3, P10, stop 9 and ledger row 8 all hold "made-up only".
- **The steers.** No task waits on an account count, a notice or wording; no task edits `site/`; §15 is the "Before
  the pilot" list; tags, production, the spend path (P8) and `CLAUDE.md` wait for Quinn (§14).
- **`rank` and `judge`.** `rank` calls no model in any task; the filer reads only the state file; L1 reads only the
  class note's confirmed rule, by Quinn's ruling of 2026-10-23 (`onboarding-redesign-draft.md:618-639`, as cited).
- **No pre-written code.** The plan specifies and holds tasks to about 120 source lines (stop 7).

## Important

**I1. T5 moves the syllabus pass to the end of `judge`, against the signed spec and the old brief.**
*Where:* §1 F5, §3 T5 "Now" ("the pass joins `enrich`'s order after the existing passes and takes what is left of
the budget"). *Conflicts with:* spec §4.3, `2026-10-05-syllabus-class-times-design.md:444-446` ("after the enrichment
batch and before the events pass, at most 8 courses a run"); old plan T5, `:1912` ("The pass sits after enrichment and
before events"). The plan says it did not read that brief (§16 item 1). *If executed:* a slot with a mail and rules
backlog spends its time budget (`enrich.rs:377-380`) before the syllabus pass runs; a file added that morning stays
`pending` slot after slot and its exam card is filed late or not before the exam. The "8 courses a run" bound is not
carried at all. *Fix:* restore the signed position and the bound, or state the change as a decision with its reason.

**I2. T6a's migration is not named, and its word lists are not stated; the old brief's rule is now destructive.**
*Where:* §3 T6a. *Conflicts with:* old plan `:1966-1970` (file `<stamp>_judge_syllabus.sql`; "every
`kind in ('task', 'event', 'email')` check gains `'syllabus'`"), which D1 says still stands;
`20261002000200_mail.sql:195-203`, where `models`, `usage_daily` and `judgments` now hold six kinds;
`migrations_test.ts:3409`, which pins that list. *If executed:* a migration written from the old brief re-issues
`usage_daily_kind_check` with four words. On staging, where `mail_claim` rows exist, the `add constraint` fails at P8's
push; on an empty database it succeeds and every mail claim reads `capped` (`mail.sql:192-194` says so). *Fix:* name
the file; list each constraint with its full new word list (the three six-word ones gain `syllabus`; say which of the
other four are widened and that `judge_allowances.kind` is not, `20261020000200_event_allowance.sql:22`); say it only
adds; name the `migrations_test.ts` cases that move.

**I3. U1 draws values no task puts in the read model.**
*Where:* §4 U1 ("the weights, the scale, the late rule ... as the class note holds them", "no value drawn from the
extraction"). *Conflicts with:* spec §4.8 `:832` (the `syllabi` region is read from `state/syllabi/` only); T17 is
"in the spec's shape"; `CourseEntry` (`surface.rs:2309-2325`) carries no `grade_weights`, `grade_scale` or
`late_policy`. *If executed:* U1's test stages a field the engine never emits, passes, and the shipped row is empty;
P10 step 5 fails. On a second desktop (the note synced, no `state/syllabi/`, spec `:891-896`) the row says "Add
syllabus" above weights the student already confirmed. *Fix:* one engine task that adds the confirmed fields to the
read model, skipped when absent so the three references hold, reviewed as every `surface.rs` diff is.

**I4. U2's five states are not the region's five.**
*Where:* §4 U2; §11 step 4. *Conflicts with:* spec §4.8 `:841-842`: `items` is "every item not filed", with states
`later`, `duplicate`, `needs-date`, `feed-differs`, `past`. U2 lists "on the calendar" and "waiting in Decisions",
which are filed items the region leaves out, and drops `duplicate` and `feed-differs` (Q22's notice, "Knowlu uses
Blackboard's date", spec `:707-710`). *If executed:* either T17 quietly grows fields the signed shape does not have,
or U2 cannot show an accepted exam and the live proof's step 4 fails; a date the school system disagrees with is shown
with no notice. Also, U2 says it "adds to" a row v0.4.6's C15b makes; C15b puts "Final" on the class's standing and
makes no Dates row (`v046 plan:806`), so "Needs: C15b merged" is a false dependency. *Fix:* say where each state comes
from (the region, or a join the page does over `commitments` and `approvals` already in `state`), carry all five of
the spec's codes, and drop the C15b line.

**I5. The v0.4.0 mockup decides the six-row class page, and the plan did not open it.**
*Where:* §16 item 11 (`unverified`), question 4, D5, U1, U3. *Conflicts with:* the mockup the v0.4.3 spec cites on
`main` (`2026-12-01-v043-shown-design.md:106`): `.superpowers/design/website/app/classes/js/class.js` in the main
checkout (untracked there, absent from this worktree). It fixes three columns, `[['due','dates'], ['grade'],
['teach','meets','syllabus','sources']]` (`:28-37`); Dates as the next four, label, date and time (`:39`, `:768-781`);
the Syllabus row as the file with Open and Replace, then Late and Dropped, and "Add file" when there is none
(`:798-828`); weights beside each category in Grade (`:695-701`); "Add syllabus" under "Needed on the rest" when there
is no figure (`:705-710`). *If executed:* question 4 asks Quinn to choose a layout they have already been shown, and
recommends a different one (one grid, six sections in a row; weights and scale on the Syllabus row); `console-ui`
builds new design. *Fix:* read it, take it as the design, and put only the departures to Quinn (the Instructor line,
the page buttons and the document viewer are not in this plan; say so).

**I6. W1 moves the class's grade onto weights, which the roadmap does not scope and the signed spec defers.**
*Where:* D6, §4 W1 ("the class's grade is computed on the weighted basis"), question 2. *Conflicts with:* roadmap
`:617`, `:1566-1567` ("Needed on the rest" and category shares, with weights); spec Q26 as signed, `:1171`,
`:1251-1252`, and non-goal `:197-198` (the weighted ring waits for the GPA phase, with "its own honesty test");
grades spec G2, `2026-09-29-grades-design.md:18` (the school's Overall Grade first; weights replace only the second
basis). *If executed:* `course_grade` (`grades.rs:307-311`) gains a basis whose order is unstated; an implementer may
put Knowlu's weighted figure above the school's posted Overall Grade, and a student sees a letter their gradebook does
not show. *Fix:* hold W1 to the two things the roadmap names, state that the figure and its basis order do not change,
and if the figure is meant to move, ask that as its own question ahead of question 2.

**I7. The credits recommendation rests on a claim the screen contradicts.**
*Where:* §5 reason 3 ("It sends nothing more ... a number it already sees"), question 1. *Conflicts with:* spec §4.2
`:377` (the identity part keeps "the line or lines carrying the course code, the section label and the term");
`:401-404` (identity is never sent alone; a syllabus the rules settle makes no call). *If executed:* Quinn says yes on
"nothing more is sent"; the credits line is not in the excerpt, so the model returns nothing or reads "3" out of a
course number, and the card proposes it; or T2b is widened to keep credit lines, which is new text leaving the device
that no one ruled on. A syllabus settled by rules never gets credits at all. *Fix:* correct the claim; say whether
credits are read by rule on the device (no model, nothing more sent) or by widening the identity part; add T2b to
§5's two lists. Then state what §5 leaves open on the contract side: whether `credits` enters the hash in
`syllabus:<slug>:grading:<hash>` (spec `:803-809`), how G7 and G10 treat it, and its validity rule.

**I8. Three feature tasks are labelled `integrator`, and two `implementer` tasks run at `high` outside the map.**
*Where:* T4a, T4f, T10b; L1, G1; T15t, T16t. *Conflicts with:* `.claude/agents/integrator.md:12-18` ("Do not use ...
to write features"; its tools have no Write); `CLAUDE.md:149-150` and `implementer.md:7-8` (effort changes at dispatch
only under the failed-attempts rule); the standing map in the plan's own header. *If executed:* T10b, which creates
`app/src/syllabus_link.rs` and its scripts, goes to an agent that cannot write a new file and whose brief forbids the
work. The labels are carried from October, when the roster differed. T15t and T16t share a label with T15 and T16
(`implementer`); the old plan gives both to `test-writer` (`:1923`, `:1933`). *Fix:* `implementer` for T4a, T4f and
T10b, each with its reason for `high` stated against `CLAUDE.md:142-143`; the same for L1 and G1, or leave them at
medium; `test-writer` on T15t and T16t.

**I9. §7's shared-file list misses files the lanes ahead edit.**
*Where:* §7 table and "Files this plan shares". *Conflicts with:* v0.4.6 C8, which rewrites `Heuristics::load`
(`v046 plan:594`), the function T4g edits, and edits `cloudmodel.rs` (`:602`, T5's file); v0.4.6 C5 and C6 and
v0.4.8 E-2 and E-3 in `cli.rs`, C5 at `:937` inside `commitment_passes` (`v048 plan:315`), where T4a and T4c edit;
v0.4.3 T15 and v0.4.6 C0, C4, C5 in `commitments.rs` (`v048 plan:314`); `engine/src/main.rs` (v0.4.8, then T2c, T5,
T15); `app/src/lms_link.rs` (v0.4.6 C12, C13, `:673-706`, then T9); `app/src/scaffold.rs` (v0.4.6 C11, `:643-653`,
then T8b, T10a). *If executed:* T4g is rebased believing nothing is beneath it; C8 has narrowed the key set to current
classes, and a blind merge re-admits an ended class's weights to the prompt. §7 also says the filer skips an archived
class "as `commitments::active_courses` reads `status`"; after v0.4.6 the rule for a current class is
`classes::current_slugs`. *Fix:* complete the list from the four plans' own file tables; name which rule the filer
and `syllabus-add` use for "a current class".

**I10. Q-K is built on with no answer on record, and the spec amendment it needs is in no task.**
*Where:* D3, §16 item 9, question 8's last sentence, F1. *Conflicts with:* old plan `:667-678` (Q-K is Quinn's and
changes nine places in the signed spec), `:765-771` (the dated block lands "in T0, or in a one-commit docs follow-up"),
ledger row `:2491`. F1 closes T0. The spec still reads "A plain `judge` run in the slot runs the syllabus pass"
(`:444`) and lists five item codes where the plan builds six (`:880`; old plan `:758-761`). *If executed:* the signed
design and the code disagree on when a syllabus leaves the device, and v0.4.14's and v0.4.15's planners read the
spec. Folding Q-K into question 8 ties it to a different decision: a "no" on tagging reads as a "no" on the gate.
*Fix:* Q-K as its own question (recommend yes) unless the answer is found; the amendment block (Q-K's nine places and
place 10's changes from Quinn's four rulings of 2026-10-19 and 2026-10-20) as a `docs-keeper` task listed in §14
item 4 or §15.

**I11. Question 8 does not show Quinn their own answer of the same day.**
*Where:* D3, §15 item 1, question 8. *Conflicts with:* `docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md:27-28`,
Quinn on B2's question 6: "Yes, with its own release (Recommended)"; the question it answers,
`2026-12-01-v042-privacy-bump-b2-design.md:497-503` ("the syllabus release must move the version ... The syllabus
release brings its own bump"). The plan restates this as "its own page change" and recommends tagging without it.
*If executed:* Quinn answers question 8 without seeing that "yes" reverses that answer. v0.4.12 then ships reading
syllabi while `site/privacy.html:68` says it does not, `:235` says such a change is "never a smaller change", and
`engine/tests/site.rs:343-355` requires both sentences; an account that accepted version 2026-11-21 is `Accepted` at
the gate, so P3 passes `--syllabus` for it. *Fix:* quote the answer verbatim in question 8, say plainly that the
recommendation changes when it is carried out, and say who can hold a production account before the pilot. The steer
may well cover it; that is Quinn's to say, with both sentences in view.

**I12. L1's tests do not prove the deadline half, and two of its cases contradict each other.**
*Where:* §8 L1t, L1. *Conflicts with:* the deadline-ordering spec `:129` (a late item inside an open window takes the
window's close as its deadline) and its example (a), `:272-275`; L1 names `deadline` (`ranking.rs:174-176`) as its
place, and L1t has no case that fails if `deadline` is left alone. Also spec §16.3 `:1676` (with `accepted: false`,
"no other key") against guard 2, "the due time plus the grace hours" (`onboarding-redesign-draft.md:627-628`): L1t's
"not accepted, past due plus grace" needs a rule that L1t's "does not read whole" case says opens no window.
*If executed:* L1 hides past-window work and leaves in-window late work as "overdue, no window"; all eight cases pass.
*Fix:* add example (a) as a case; say that a not-accepted rule closes at the due time, since it can carry no grace.

**I13. No test is named for the class note's bytes.**
*Where:* §7 "What the grading card writes into v0.4.6's note"; §10. *Conflicts with:* the roadmap's reason for
Contract, `:1582` ("class-note frontmatter"); the old plan's pins of the exact line (`:1575`, `:1590`), which predate
v0.4.6's note (`v046 plan:209-217`: `term`, `ends`, the body section). *If executed:* a grading card approved on a
v0.4.6 note emits a multi-line mapping, or lands a line inside the body, and nothing fails. *Fix:* one ledger row
and one named test: on a note of v0.4.6's exact bytes, an approved card adds each field as one single-line,
key-sorted flow mapping after the last frontmatter line, and every other byte is unchanged; the same for `credits:`
if question 1 is yes, with its form fixed (3, or 3.0).

## Minor

**M1. The fourth steer is cited to a place that does not hold it.** The header gives all four as "verbatim
(`HANDOFF.md:24-29`)"; those lines hold three. The Fable sentence is in no file in this worktree. That it covers
*delegated* agents is the planner's reading: `CLAUDE.md:122-124` makes the main session the only Fable agent and
`:155` makes any other Quinn's call. The dispatch for this review says nothing delegated runs on Fable; Quinn's
sentence is the later word, so this is not held against the plan. Mark the reading as a reading, and put it to Quinn
in one line (below).

**M2. `backup.rs` has a second pin.** T2c names `:314-325`; `:334-337` also pins the length at 11 and three index
positions, and `:326` pins the tail as `["state", "config", "profile"]`. Say where `syllabi` sits.

**M3. Three `unverified` items can be closed now.** Item 2: no test reads `tier`; the word appears in
`commitments.rs` only at `:1499-1539` and nowhere under `engine/tests/` in that sense, so T4a's renumbering trips no
pin. Item 7: Must do is `pages/home.js`, the list is `pages/tasks.js`, and `set_fields` (`app/src/commands.rs:213-233`)
already writes `due` and `status` through `write::write_literals` with `console_ctx`. Item 11: I5.

**M4. PR-2's close and five app tasks have no entries of their own.** T14b, P9, T13 and P10 appear only in §9's
table. T8b, T9, T10a to T10c and P3 name no files; the old briefs do (`:2150-2212`). T9 should say `capture_syllabi`
goes in the wizard's `generate_handler!` list only (spec `:268`), since D11 holds the console caller for v0.4.15.

**M5. Question 6 and §16 item 9.** The search this review ran found no answer to the expired-history option in
`HANDOFF.md`, the cloud design or `docs/notes/`. The conditional wording can go; ask it plainly.

## For Quinn, when the plan's questions are put

These are not open findings; they are how three of the plan's questions should read once fixed.

1. **Fable this week.** Does "use more Fable" cover dispatched agents, or the main session only? *Recommend:* yes for
   the pieces the plan lists (its reviews, `planner` and `debugger`, the grade-share note, the contract pieces),
   through Sunday 2026-12-06, recorded in `HANDOFF.md`.
2. **The tag and the page** (I11). *Recommend:* merge on review as the steer says; tag v0.4.12 before the page change
   only if no one but Quinn can hold a production account until the pilot; otherwise the tag waits for the page.
3. **The grade figure** (I6). *Recommend:* weights change "Needed on the rest" and the category shares in this
   release; the figure itself stays the school's, or points, until v0.4.18's design.

## Cites checked

Exact: roadmap `:617`, `:631-635`, `:535-541`, `:73-81`, `:1561-1587`, `:1713-1725`, `:2257`; `HANDOFF.md:24-29`
(three steers) and `:477`; cloud design `:1575`; `commitments.rs:1475-1484`, `:1502-1521`, `:1538-1540`, `:1569-1584`;
`cloudmodel.rs:394-403`; `approvals.rs:43-55`, `:1858`, `:1903`, `:1948`, `:2607`; `sync.rs:365`, `:2036`;
`cli.rs:486-503`, `:888-964`, `:942`, `:957-958`; `main.rs:179-200`; `ranking.rs:170-176`; `grades.rs:271-286`,
`:289-319`; `judge.rs:35`, `:373`, `:410`; `backup.rs:20`, `:314-325`; `ingest.rs:766`, `:929`, `:960`;
`surface.rs:2309`, `:2343`, `:2434-2445`; `judge_validate.ts:21`; `judge_caps.ts:70`; `mail.sql:197-203`;
`scheduler.rs:58`, `:769-773`, `:978-979`; `account.rs:25`; `onboarding.rs:272`; `lms_link.rs:706`;
`scaffold.rs:51-74`; `class.js:23`, `:34-44`, `:152-161`, `:245-260`; `deck.js:72`, `:101-105`; `weeksetup.js:27-29`,
`:83`; `ui_week.rs:108`; `wizard.js:762`; `handler_lists.rs:98-110`; `site/privacy.html:68`, `:119`;
`site.rs:343-355`; v0.4.0 design `:94`, `:101`, `:112-135`; v0.4.3 spec `:82-124`, `:340-348`; v0.4.4 plan
`:232-233`, `:636-649`; v0.4.6 plan `:209-218`, `:510`, `:1130`; v0.4.7 plan `:908`; v0.4.8 plan `:38-39`, `:316`;
onboarding draft `:618-639`; deadline spec `:639-642`; `VISION.md:88-93`, `:134-139`; spec `:360-406`, `:792-819`,
`:1516-1517`, `:1671-1694`, `:1732-1740`, `:1810-1813`.
Wrong or misread: `HANDOFF.md:24-29` for the fourth steer (M1); v0.4.6 plan `:798-816` as a Dates row (I4).
Not found, as the plan says: `approvals::amendment_is_stale` (§16 item 6).

## Round 2

Round 2 checks I1 to I13 and M1 to M5 against the revised plan and that the fixes broke nothing that passed. It does
not reopen the sections listed under "What passed".
