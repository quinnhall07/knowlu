# v0.4.12: the syllabus (the plan, re-cut)

**Date:** 2026-12-02. **Status:** draft, both rounds of review applied on 2026-12-03. Round 1
(`docs/reports/2026-12-02-v0412-syllabus-recut-review.md`) was FAIL; §18 says what changed. Round 2
(`docs/reports/2026-12-02-v0412-syllabus-recut-rereview.md`) was PASS with fixes; §19 says what changed. Round 2 was
the last review; what is still open is §17's questions for Quinn (`CLAUDE.md`, "Workflow"). Written by `planner` on
`docs/v0412-syllabus-recut` (cut from `origin/main`). Nothing here is built.

**Size: Contract**, as the roadmap gives it (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:1582`): `approvals.rs`,
`sync.rs`, class-note frontmatter and a migration. So this plan carries a fidelity ledger (§10), review checkpoints
(§14), `contract-reviewer` on every contract-list diff, and a live run of the student journey before a PR is called
ready (§11).

**What it carries out.** The roadmap's §5.18 (`:1561-1587`) and its row (`:617`). The design is the signed syllabus
spec, `docs/specs/2026-10-05-syllabus-class-times-design.md` ("the spec"; signed 2026-10-19, `:1-7`). The first plan
is `docs/plans/2026-10-19-l5-syllabus-class-times-plan.md` ("the old plan"; passed its last review at r10c, `:1-33`).
The roadmap says why a re-cut is needed: "The plan's UI tasks target a file v0.4.0 deleted, so the plan is re-cut: the
engine half stands, the UI half is rewritten for the new pages" (`:1573-1575`).

**How to read this beside the old plan.** Task ids are kept (T1 to T18, P0 to P10), so each old brief is still found
by its heading and each row of the old fidelity ledger (old plan §9, `:2450-2535`) still names its task. This plan
says, task by task, what holds, what changed underneath, and what the task is now. New tasks are W (weighted grade),
L (late window), U (pages) and G (grade share in the order). **Every `path:line` inside an old brief is from
2026-10-19 and is stale;** a builder finds the place again by name and cites what it finds.

**Where code is cited.** Every `path:line` below was read in this worktree (`origin/main` code) unless marked
otherwise. Anything not confirmed is marked `unverified` and listed in §16 with the check that settles it.

**What was read, and what was not.** Read in full: the spec; the roadmap sections cited; the old plan's header, facts,
open questions, conflict map, task table (`:849-920`), the app and page briefs (`:2127-2252`), checkpoints and fidelity
ledger. **Not read: the old plan's engine and cloud briefs (`:922-2126`) and its review-round tables (`:2540` on).**
The file is larger than one read allows. Each engine task below is checked against today's code from the task table,
the spec and the ledger, not from its brief. The reviewer should start there (§16 item 1).
**Round 1 read these old briefs, and the tasks that rest on them now follow them:** Q-J, Q-K and Q48 (`:662-776`), the
start of P2 (`:1567-1599`), T5 to T16 (`:1908-1941`), T17 to T16s (`:1948-1960`), T6a and the start of T6b
(`:1964-1994`), T7a and T7b (`:2030-2077`), and P1 to P10 (`:2255-2334`). The other engine briefs are still unread
(§16 item 1). Round 1 also read the v0.4.0 class-page mockup,
`.superpowers/design/website/app/classes/js/class.js` in the main checkout (untracked there, absent from this worktree;
read to `:1044` of 1,296 lines, which covers every section's drawing; the rest is event handling).

**Quinn's steers of 2026-12-02,** verbatim (`HANDOFF.md:25-27`, three of them):
- "It should be noted; nothing we do waits on accounts. There are no users UNTIL the pilot, so our focus should be
  implementing fast."
- "In fact, going forward, can we just forget about terms of service, privacy policy, and specific wording? I just want
  to make the product how I want and make it well. Then, before the pilot, we can work out what needs to be updated."
- Asked whether finished work waits for a release. Quinn, 2026-12-02: "Merge as it passes, tag later (Recommended)"

**A fourth steer is in no file in this worktree.** It reached this plan's author as Quinn's request relayed with the
dispatch, and it is quoted from there: "Use more fable for the rest of this week; I have a fable reset I want to use".
`HANDOFF.md` does not hold it (a search for "fable" there finds nothing). When it is recorded, `HANDOFF.md` §1 is the
place (question 10).

How this plan applies them: no task waits for an account count, a notice period or the wording of signed or published
text. No task edits `site/terms.html` or `site/privacy.html`; §15 lists what this release makes stale. Finished work
merges on green CI and a passing review. Every tag, production step, money change and `CLAUDE.md` rule change still
waits for Quinn's word (§14).

**Who runs what.** The standing map, used in every task row below:

| Agent | Model, effort |
|---|---|
| `planner`, `debugger` | Opus 5.5, xhigh |
| `contract-engineer`, `contract-reviewer` | Opus 5.5, xhigh |
| `implementer` | Opus 5.5, medium; `high` only where a silent error could leak a credential or move money, and each such task says which: T9, T10b |
| `test-writer`, `console-ui`, `reviewer`, `cloud-engineer`, `integrator` | Opus 5.5, high |
| `researcher` | Sonnet 5.5, high (Opus 5.5, high when a money, legal, privacy or contract-list decision rests on it) |
| `docs-keeper` | Sonnet 5.5, high |
| `explorer`, `mechanical` | Sonnet 5.5, medium |

**This week only (through Sunday 2026-12-06): a reading, not a ruling.** `CLAUDE.md` makes Fable for a delegated agent
Quinn's call (`:155`). The fourth steer says "use more fable"; it does not say whether that covers dispatched agents or
the main session only. **That it covers dispatched agents is the planner's reading**, and the review's own dispatch
said nothing delegated runs on Fable. So it is question 10, and until Quinn answers, every dispatch from this plan
uses the standing map above. If the answer is yes, the pieces recommended for Fable 5.2 at `high` this week are, in this
order: any `planner` or `debugger` dispatch; the grade-share design note (G0, §8); and, if they
start this week, the contract pieces T4e, P2 and T4a with its review R1. Everything else stays on the map. From Monday
the map stands again with no edit to any file. Most of this build will be dispatched after the week ends, so the task
rows carry the standing map.

## 0. In one page

**What ships.** A student adds a syllabus file to a class, or Knowlu finds one in the school's system at sign-in.
Knowlu reads it on the device, sends at most 13,500 screened characters to the cloud once, and proposes what it found
as cards: exam dates, the grade weights with the scale and the late rule. Nothing is written to a class note until the
student approves a card. Class times found in a syllabus fill a class the calendar did not cover. The class page gains
its Syllabus and Dates rows, and the Grade row starts using the confirmed weights.

**What is new since the old plan** (§1 has the cites):
1. Almost every wait in the old plan is over. The registrar's table, the mail window, the privacy gate and the judge
   pipeline it waited for are all on `main`. The lanes ahead are now v0.4.3, v0.4.4, v0.4.6, v0.4.7, v0.4.8 and
   v0.4.9 (§7).
2. The page the old UI tasks edit is gone. The UI half is rewritten as eight page tasks on today's files, to the
   v0.4.0 mockup of the class page (§4).
3. Four pieces were added by the roadmap after the spec was signed: weights in "Needed on the rest" and in the
   category shares (F-12, F-13), the late window in the order (H-24's hook), grade share in the order (H-24's second
   follow-up) and the credits question (§5, §8). The first and third need a design choice the spec left for later.
   Each is a question for Quinn with a recommendation (§17), and no task that rests on one starts before its answer.
4. The privacy page carries three of the spec's four syllabus statements that apply to this release (§6.1 items 2,
   3 and 5), not item 4, and it also says Knowlu does not read syllabi "in this version" (F1). Under the steers the
   page is not touched here. §15 says what must change before the pilot, and question 8 asks about the tag.

**The shape.** Two PRs, as before. PR-1 is the engine and the cloud; it shows a student nothing and opens a spend
path, so its merge takes Quinn's word. PR-2 is the read model, the app and the pages. Waves 0 to 10 (§9). Fifty-odd tasks,
most of them small; the contract-list work is one commit by `contract-engineer` (T4e) and one test file (P2).

**What Quinn is asked** (§17): ten questions. Three hold work back: the credits field (question 1; it changes the
contract commit), what the weights may change and when they apply (questions 2 and 3; they hold W1 and U3), and
whether the syllabus pass runs only when asked (question 9, the old plan's Q-K; it holds T5t, T5 and P3).

## 1. What the reading found: what changed underneath since 2026-10-19

**Nothing syllabus-shaped is built.** There is no `engine/src/syllabus.rs`, no `syllabus_cards.rs`, no
`app/src/syllabus*.rs`, no `/judge-syllabus` function (the judge functions are `judge-email`, `judge-event`,
`judge-rules`, `judge-task`). Code that expects the lane is in place: the series table's comment "L5 adds one
`syllabus:` row and its two keep-alive arms" (`engine/src/commitments.rs:1514-1515`), the cap list's comment naming
"L5's `/judge-syllabus`" (`engine/src/cloudmodel.rs:400-402`), and `pick_file` kept in both handler lists for the
syllabus offer (`app/tests/handler_lists.rs:99`).

**F1. Two docs tasks are done; the page is not.** `VISION.md` describes the syllabus read (`:88-93`) and lists it as
decided (`:250`), so T0's `VISION.md` half is done. The terms first-read exists
(`docs/notes/2026-10-20-simple-syllabus-terms-first-read.md`), so T18 is closed. **T12 is not met.** Spec §6.1 lists
the statements the page must carry; items 2 to 5 apply to any release from a `main` carrying this lane's app surfaces
(spec `:977-979`). `site/privacy.html` carries items 2, 3 and 5 only (`:68`, `:118`, `:119`; the B2 design read the
same, `docs/specs/2026-12-01-v042-privacy-bump-b2-design.md:497-501`). **Item 4 is not on the page:** what is kept
with the account once the student approves, and what a pending suggestion carries (spec `:965-971`). So spec Q42's
gate, that no student-facing task merges before the page carries them, is not met. Under the steers this plan does
not touch the page and does not hold PR-2 for it; item 4 joins §15 item 1, and question 8 puts the gap to Quinn. The
spec amendment the old plan put in T0 (Q-K's places and place 10) is a separate docs task now, T0a (§14 item 4).

**F2. The registrar's table is on `main`, with tiers as a number column.** `SOURCES` is four rows of
`Source { calendar, uid, tier, keep_alive, instances, holds_per_kind, lands }` (`commitments.rs:1502-1521`): registrar
tier 0, Google tier 1, named feeds and the default tier 2. `precedence` reads the tier (`:1538-1540`), and
`instances_map` filters on the table's `instances` column (`:1569-1584`). The old `SERIES_KEY_PREFIXES` is gone. This
settles the spec's open fact "a number column or row order" (spec §14): it is a number, so T4a renumbers Google to 2
and the two tier-2 rows to 3. **No test pins a tier number, so the spec's Q48 stop is not triggered.** A search of
`engine/` for the word finds the `Source` tier only in the struct and its rows (`:1499-1520`) and in `precedence`
(`:1537-1539`); `Source` is a private struct, and nothing under `engine/tests/` reads it. So T4a's renumbering trips
no pin (§16 item 2, settled).

**F3. The contract-list places are as the old plan assumed, with new line numbers.** `AMENDABLE_FIELDS` is nine fields
(`engine/src/approvals.rs:43-53`), pinned by `amendable_fields_is_exactly_the_nine` (`:2607`); `AMENDABLE_FOLDERS` is
`tasks` and `courses` (`:55`). `withdraw_stale` (`:1858-1898`) and `withdraw_asks` (`:1903-1942`) are the two
producers of `Withdrawal { withdrawn, pending, warnings }` (`:1948-1952`), the models for `withdraw_syllabus`. In
`sync.rs`, `cardable` is one closure over `AMENDABLE_FIELDS` (`engine/src/sync.rs:2036`) with the last-write-wins
warning beside it (`:2046`); there is no `LAST_WRITE_WINS_FIELDS` yet. `is_note_path` is at `:365`.

**F4. The `rank` hook's place moved, not its shape.** `defer_over_budget` (`engine/src/cli.rs:486-492`),
`process_approvals` (`:493`), then `remaining_budget` (`:502-503`). The syllabus filer still goes between `:493` and
`:502`, so the events and commitment passes size from a count that includes its cards (old ledger row r7 M-1).
`commitment_passes` is `:888-964`; its first-day rule (no proposal card on `vault_day == 1`) is `:942`, and the ask
budget is `:958`. **These lines move before this plan's tasks reach them:** v0.4.6's C5 edits `:937` and `:1127`
(v0.4.6 plan `:534`) and its C6 edits `run_with` at `:625-633` and `CommitmentPasses` (`:554-563`), and v0.4.8's E-2
and E-3 edit `cli.rs` (v0.4.8 plan `:315`). T4a, T4c and T4d'a find each place again by name (`process_approvals`,
`remaining_budget`, `commitment_passes`, `vault_day`, `asks_wait_for_registrar`) and cite what they find (§7).

**F5. `judge` has no `--only` and no `--syllabus`.** Its flags are `--vault`, `--via`, `--run-id`, `--log-dir`,
`--limit` (`engine/src/main.rs:179-200`). Both flags are new in T5. Inside `judge`, past the probe, six passes run in
this order, each taking what is left of the slot's time budget: the enrichment batch (`engine/src/enrich.rs:400`), the
events pass `judge_roster` (`:415-427`), `pull_gmail` (`:435-436`), `mail::pull_mail` (`:441-442`), `pull_rules`
(`:451-452`) and the label report `report_labels` (`:458-459`). (The comment at `:377-379` names only four of them.)
**The signed place for the syllabus pass is between the first two:** "after the enrichment batch and before the events
pass ..., at most 8 courses a run, on the same budget" (spec §4.3, `:444-446`; old plan T5, `:1911-1912`). So it goes
after `:400` and before `:415`. The three judge paths and the per-path cap memory are at `cloudmodel.rs:394-396`,
`:443-446`, `:492-495`.

**F6. The cloud has been widened once already, and that is the model.** `Kind` is `"task" | "event" | "email"`
(`cloud/supabase/functions/_shared/judge_validate.ts:21`); `DAILY_CAP` is `{ task: 60, event: 80, email: 120 }`
(`judge_caps.ts:70`). The kind checks sit in `20260911000100_judgment_service.sql` (`:39`, `:70`, `:103`, `:113`,
`:155`) and `20260911000700_eval.sql` (`:9`, `:31`); the mail lane widened three of them in
`20261002000200_mail.sql:197-203`. The newest migration on `main` is `20261111000100_client_table_rights.sql`.

**F7. The privacy gate is on `main`, and it holds `judge` back only on a definite "older".** The slot refreshes the
gate once when it is not `Accepted`, and only `Older` turns `sync`, the captures, mail and `judge` into named skips
(`app/src/scheduler.rs:769-773`, `:913-990`; the judge skip is `:978-979`). `PRIVACY_VERSION` is `"2026-11-21"`
(`app/src/account.rs:25`). The old plan's P3 builds on exactly this.

**F8. The pages are new files.** `app/static/` holds `js/pages/*.js` and `js/carried/*.js`; there is no `console.js`.
The class page is `app/static/js/pages/class.js`: three sections, Due, Grade and Meets (`:34-44`), in three columns
from 1000px (`:23`), with the grade breakdown in the right panel (`:152-161`). Meets is drawn from `your_week` alone:
`meetsOf` reads `week.commitments` and `week.office_hours` (`:245-255`), and `meetHtml` prints the engine's own `when`
and `where` (`:256-260`). `app/tests/ui_classes.rs:96-110` pins that, and forbids the page a meeting label of its own
(`:107-109`). The page draws no standing and no dates today. The first-day sheet is `js/carried/weeksetup.js`; its
uncovered-class line is `:83`,
pinned by `app/tests/ui_week.rs:108`. The deck is `js/carried/deck.js`; it already renders an amendment's changes
(`:101-105`) and picks button words by card kind (`:72`). The wizard calls `capture_courses` at `js/wizard.js:762`.
The v0.4.0 design cut the Syllabus and Dates rows because "L5 not merged; no source" (
`docs/specs/2026-11-17-v0.4.0-new-ui-design.md:101`) and rules that a missing piece is never shown as "coming"
(`:92-94`).

**F9. Two things the old plan needed are already dependencies.** `zip` is in the engine (`engine/Cargo.toml:54`), so
reading a DOCX needs no new crate. `ring` is there (`:42`), for the file's SHA. A PDF crate is still new (T3).

**F10. The read model's pattern for a new region is set.** A region that most vaults lack is left out when empty, so
the three surface references stay byte-identical (`engine/src/surface.rs:2436-2445`, for `courses` and `grades`). The
`syllabi` region follows it. `CourseEntry` is `:2309-2325` and `courses()` is `:2343-2391`; v0.4.6 adds `term` and
`ends` there (§7).

**F11. `rank` reads no class note today.** `engine/src/ranking.rs` has no read of `courses/` or of `late_policy`. Its
one deadline rule is `deadline` (`:174-176`: a task's `due` if it is still ahead), and its comment says "This is the
one place O6's late-window close goes" and what that close does: "a late item whose window closes after `m` returns
that close here" (`:170-173`). There, the close becomes the item's deadline and keeps it in the order; that is the
deadline-ordering spec's "late, window open" row (`docs/specs/2026-10-24-deadline-ordering-formula.md:129`). Quinn's
ruling (F14) adds the other half, which the comment does not describe: past a closed window the task leaves the order
for its own group. L1 (§8) does both. The late window brings the first class-note read into `rank`'s inputs.

**F12. The grade code has the slots.** `letter(pct: f64) -> &'static str` uses a fixed default scale of eleven floors
(`engine/src/grades.rs:271-286`), and `CourseGrade.letter` is `Option<&'static str>` (`:711`). `course_grade` has
three bases in a fixed order, the school's overall, then points, then none (`:307-311`). `judge` reads each class's
weights from the note body's `## Grade weights` section, up to 600 characters (`engine/src/judge.rs:35`, `:410`).
**Every class note the wizard seeds already has that section, with one placeholder line**: "Fill this in from your
syllabus — Knowlu uses it to decide what matters." (`app/src/scaffold.rs:839`). So today `judge` is sent that sentence
as each class's weights. v0.4.3 adds the points halves of F-12 and F-13 on top (§7); `reach` and `categories` are not
on `main`.

**F13. The roadmap adds two weighted pieces; it does not move the grade figure.** The roadmap's row and section name
"'Needed on the rest' and category shares with weights (F-12's and F-13's weighted halves)" (`:617`, `:1566-1567`).
The signed spec keeps the figure's basis: "the weighted ring (G2) waits for the GPA phase", with "its own honesty test
('points so far' never quietly becoming a weighted guess)" (Q26, `:1171`, `:1251-1252`; non-goal `:197-198`; §4.7 "The
ring's basis, later", `:819`), and the grades spec's G2 puts the school's Overall Grade first
(`docs/specs/2026-09-29-grades-design.md:18`). The roadmap is later than the spec for the two pieces it names, and
only for those. So W1 computes the two pieces, the figure and its basis order do not change, and matching gradebook
categories to syllabus categories, which the spec said needs "its own design" (`:198`), is §2's D6 and D7 and Quinn's
questions 2 and 3.

**F14. The spec and a later ruling disagree on the late rule in the order, and the ruling is later.** The spec's Q34
says `rank` does not read `late_policy` (`:1800-1805`). Quinn reopened it on 2026-10-23: past its late window a task
leaves Today for a small group, "Late window closed", archived only by the student's tap
(`docs/specs/2026-10-23-onboarding-redesign-draft.md:618-639`). That is H-24's hook (§8).

**F15. The step-1 rule was reworded.** The cloud design's Amendment 2026-11-21d, signed 2026-12-02, item (6): step 1
"runs only inside the wizard's sign-in, or the same sign-in when the app adds a term's classes, right after
`capture_courses`; no use of the kept grades profile" (`docs/specs/2026-09-09-knowlu-cloud-design.md:1575`).

**F16. The v0.4.0 mockup already fixes the class page with these rows** (the file the v0.4.3 spec cites,
`docs/specs/2026-12-01-v043-shown-design.md:106`; path and how much was read are in the header). Three columns:
`[['due','dates'], ['grade'], ['teach','meets','syllabus','sources']]` (`:28-37`). Dates is the next four ahead, each a
label, a date and a time, and a date before today leaves the list (`:39`, `:185-190`, `:768-781`). The Syllabus row is
the file's name and the day it was added with **Open** and **Replace**, then a **Late** line and a **Dropped** line,
and **Add file** when there is none (`:798-828`); "weights and scale are in Grade" (`:798`). Grade shows each
category's weight beside its score (`:695-701`) and, where there is no "Needed" figure, **Add syllabus** (`:705-710`).
Office hours sit in an **Instructor** section, apart from Meets (`:503`, `:511`, `:753-766`). Lines carry a "p. N"
button that opens the syllabus at that page in a document viewer (`:782-787`, `:819`).

**F17. What the read model carries today for a class's syllabus rows.**
- `CourseEntry` is slug, title, name, status, slot, standing and codes (`surface.rs:2309-2325`). It carries no
  `grade_weights`, `grade_scale` or `late_policy`.
- A pending card is in `decisions.cards` with its `kind`, `source_uid`, `target` and frontmatter `changes`
  (`surface.rs:1488-1515`, `:1676-1695`). A card snoozed to a later day is counted and left out (`:1605-1611`), so a
  card held to day 2 on the vault's first day is not there until day 2. `Card` has three date fields,
  `first_proposed_at`, `expires` and `snooze_until` (`:1494`, `:1498-1499`), and none for the item's or exam's own
  date outside `changes`.
- `your_week`'s `commitments` is every confirmed note but the planning day, each with `kind`, `title`, `course`, the
  engine's `when` (`meets_label`), `where`, `from`, `until` and `source_uid` (`commitments.rs:5198-5200`,
  `:5261-5281`). It is not limited to this week. `meets_label` is private (`:3008`).
- The spec's `syllabi` region is read "from `state/syllabi/` only" and lists "every item not filed" (spec `:832`,
  `:841-843`). Its `office_hours` entries are days, start, end and `where`, with no `when` (`:840`). Its `grading` is
  "the values read", not what the student confirmed (`:844`). It carries the copy's `source` but not the file's name
  or the day it was added (`:836-846`), though the state file holds both (`:870`, `:875`). A second desktop has no
  `state/syllabi/` (`:891-896`).
- A filed item is not in the region. An approved assignment or quiz is a task, so it is in the class page's Due. An
  accepted exam is a one-off `exam` commitment (spec `:723-728`), so it is in `your_week.commitments` with its `from`
  date, the engine's `when` and its `source_uid`.

## 2. The plan's decisions

Each is the planner's, with its reason. One marked **(Quinn)** is a product or layout choice: the plan states a
recommendation and builds nothing on it until Quinn answers (§17).

**D1. The old plan stays the record of how; this plan is the dispatch list.** Task ids are kept and each old brief is
extracted by its heading. *Reason:* thirteen rounds, twelve reviews (r1 to r10b) and one ruling of Quinn's, settled
the card rules (G2, G5 to G11), the budget arithmetic and the sync cases (old plan §10, Rounds 1 to 13, `:2541-2781`). Rewriting them would reopen them. What this plan replaces is the old plan's waits (§1), its page
tasks (§4) and its line numbers.

**D2. Two PRs, as before.** PR-1: engine and cloud. PR-2: read model, app, pages. *Reason:* PR-1 opens a spend path
and needs Quinn's word (old plan Q-J); it touches no `surface.rs` (old ledger, `:2465`), so it does not wait in the
`surface.rs` queue behind v0.4.9, and PR-2 does.

**D3. The privacy gate is built as designed; the page is not touched.** The engine reads syllabi only under
`judge --syllabus` or `judge --only syllabus` (old plan Q-K, T5), and the slot passes `--syllabus` only when the
account's gate is `Accepted` (P3, on F7's code). The old plan's P1 (the page's bump, `PRIVACY_VERSION`, the pins)
moves to §15, "Before the pilot". *Reason:* the steers park privacy text until one pre-pilot pass, and Quinn already
ruled that the syllabus brings its own page change (`docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md:27-28`).
With the gate built now, that later change is a page, a constant and its pins, with no engine or scheduler work. What
this leaves is in §15 and question 8. **Two limits, said plainly.** First, the gate holds nothing back until the page's
version moves: an account that accepted version 2026-11-21 reads `Accepted`, so P3 passes `--syllabus` for it. Between
PR-2's merge and the page change, the page is what is wrong, not the gate. Second, the "only when asked" rule is the
old plan's Q-K, which is Quinn's and changes nine places in the signed spec (old plan `:667-699`); no answer is on
record, so it is question 9, its own question, and T5t, T5 and P3 do not start before it. The spec text that records
it is T0a's (§14 item 4).

**D4. An existing vault needs no migration.** `syllabus-add` creates `syllabi/` and `state/syllabi/` when they are
missing; `scaffold.rs` creates `syllabi/` for a new vault (T8b). *Reason:* rule 1. A vault made before this release
must work with no hand edit. `ids::NOTE_FOLDERS` is not touched, because `syllabi/` holds no notes (old ledger,
`:2528`).

**D5. The Syllabus row is the one home of adding a syllabus on the class page.** It is the mockup's "Add file" (F16).
It also appears where the spec signed it: the first-day sheet and the "when does this class meet?" card. It is not
added to Settings, Sources, and the mockup's second "Add syllabus", under "Needed on the rest", is not built (D14,
departure 4). *Reason:* a syllabus belongs to one class, and Sources lists sign-ins (v0.4.4). One home keeps the page
honest about where a file went.

**D6. The weights change two things and never the grade figure; they apply all or nothing, by exact category name.
(Quinn, question 2.)** With confirmed weights, W1 changes "Needed on the rest" and each category's share, the two
pieces the roadmap names (F13). The class's figure, its letter and its basis are exactly what they are today: the
school's Overall Grade first, then points, then none (`grades.rs:307-311`). W1 adds no basis and reorders none. The
engine applies the weights only when every scored gradebook category matches exactly one syllabus category by name
(case, spaces and a trailing "s" ignored) and the weights add to 100, give or take 1. Otherwise both pieces are what
v0.4.3 computes from points, and the read model carries one reason code the page words ("weights not applied: no
match for Labs"). No guessing, no partial weighting, no matching screen in this release. *Reason:* the signed spec
holds the figure for the GPA phase with its own honesty test (F13), and a student must never see a letter their
gradebook does not show. A wrong weighted figure is worse than a points figure labelled as such, and Quinn's Q-B
reason applies: "making the student check their grades to confirm which is correct defeats the purpose of us showing
them their grades" (old plan, `:2499`). *The cost, for Quinn to see:* a class can show a points figure beside a
"Needed" line worked out by weight, so the line's caption must say which it is (§15 item 6). Whether the figure itself
should move is not asked here; it is v0.4.18's design.

**D7. "Needed on the rest", with weights, means one average over everything not yet scored. (Quinn, question 3.)** For
each target letter: the average the student needs on all unscored work, each category counted at its weight; a
category with no scores yet counts wholly as "the rest". It is the same sentence v0.4.3 shows from points
(`docs/specs/2026-12-01-v043-shown-design.md:82-111`), worked out by weight, with the floors from the confirmed
`grade_scale` when there is one and the default scale when not (F12). It is computed where v0.4.3 computes `reach`
today (basis points, `:83-85`) and nowhere new. *Reason:* one number a student can act on, and the live proof needs it
to move when the weights are confirmed (roadmap `:1583-1584`).

**D8. Credits ride the grading card if Quinn says yes, and are read by a rule on the device. (Quinn, question 1.)**
§5.

**D9. The late window: `today.md` gains no new group.** A task past its late window leaves `rank`'s list and Must do
(Quinn's ruling, F14), and the console shows the "Late window closed" group from the read model. `today.md` simply
does not list it. *Reason:* a new section in `today.md` is a vault byte format, and the ruling asks for the group
where the student acts on it, with its two buttons. The task note itself is untouched, so nothing is hidden from the
vault.

**D10. Grade share in the order gets its own one-page note, and the tag does not wait for it. (Quinn, question 5.)**
§8.

**D11. Step 1 runs in the wizard's sign-in here; the new-term sign-in gets it in v0.4.15.** *Reason:* F15 allows both
places, v0.4.6's plan says "Syllabi are v0.4.15's" (`docs/plans/2026-12-02-v046-new-semester-core-plan.md:1130`), and
the roadmap gives v0.4.15 the new classes' syllabi (`:1650-1660`). `capture_syllabi` is written so that second caller
needs no change to it.

**D12. Draft wording ships; the words are settled before the pilot.** Every new string is the spec's draft wording
(spec §8's table, `:1018-1089`) or this plan's. *Reason:* the second steer. The old plan's "Quinn words every new
string" (`:2223-2224`) becomes one list in §15.

**D13. The school's syllabus host is built and left off.** T10a to T10c build the window and the in-page read with
every school's `syllabus_host` set to `None`; the old T10d (switching one school on) leaves this plan for v0.4.14,
which switches hosts on per school as data (roadmap `:1579-1581`, `:1630-1648`). The connect control is never drawn
for a school with no host, so nothing is shown as "coming" (F8). *Reason:* roadmap constraint 7 (`:535-541`) and
Quinn's ruling 11, "Build and ship regardless" (`:81`).

**D14. The class page is built to the v0.4.0 mockup; only the departures go to Quinn (question 4).** F16 is the
design: Dates under Due in the left column, Syllabus under Meets in the right one, weights beside each category in
Grade. *Reason:* Quinn has already been shown this page, so a new layout would be new design. **Where Sources sits is
v0.4.4's, not this plan's.** The mockup puts Sources last in the right column, under Syllabus (F16). v0.4.4's T9a puts
its Sources row "beside Grade (`class.js:77-80`)" (`docs/plans/2026-12-02-v044-sources-in-the-console-plan.md:643`);
`class.js:77-80` is the Grade body's pointer to Settings > Sources, and v0.4.4's spec fixes no column (D6.3,
`docs/specs/2026-12-01-sources-in-the-console-design.md:674-677`). U1 reads `class.js` as T9a merged it, puts
Syllabus directly under Meets, and does not move Sources; if T9a's row is not in the right column, that is departure
6 below. **How a builder sees the mockup.** The file is untracked in the main checkout and absent from every worktree,
so a `console-ui` builder cannot open it. The main session quotes, in each U-task's dispatch, the mockup functions that
task follows, by name (`COLS`, `datesAhead`, `bodyDates`, `bodySyllabus`, and the Grade categories and "Needed on the
rest" block); nothing from `.superpowers/` is copied into a worktree or committed. The things the mockup has that this
plan does not build, each because it has no source or no opener here, never because it is "coming":
1. The **Instructor** section. Office hours stay in Meets, where today's page already puts them (F8).
2. The **"p. N" page buttons and the document viewer**, and so **Open**. The syllabus read keeps no page numbers, and
   opening a student's file is an opener, which v0.4.7's allow-list owns (roadmap `:612`). The row shows the file's
   name, the day it was added, and **Replace**.
3. The **Dropped** line. The signed read has no drop rule: its policies are late work, makeup and attendance (spec
   §16.2, `:1664-1667`).
4. **Add syllabus under "Needed on the rest".** By D7 a syllabus never brings a "Needed" figure where points gave
   none, so the button would promise one. v0.4.3 left it out for the same reason
   (`docs/specs/2026-12-01-v043-shown-design.md:105-107`).
5. A **place of its own for the confirmed scale.** In the mockup it is read in the document viewer. Here it acts
   through the letters (T4g) and is drawn nowhere new.
6. **Sources under Syllabus,** if v0.4.4's T9a put the Sources row elsewhere (above). Moving it would edit v0.4.4's
   markup for a reason that is v0.4.4's to weigh.
7. **Paste and typed times inline on the first-day sheet.** The sheet is pinned "nothing typed"
   (`app/tests/ui_week.rs:100`: `weeksetup.js` may hold no `type="text"` and no `<textarea>`). So the sheet offers a
   file pick only; paste is on the class page's Syllabus row (U1); and typed times take spec Q27's own fallback (b),
   the ask card's fields (spec `:1172`), not its inline row (a) (U5).
The mockup also draws no state for a file still being read, a file that could not be read, values waiting on a card, a
held school-host copy, or pasted text, and no credits line. Those are this plan's, each one quiet line in the Syllabus
row (U1). Nor does it draw U1's policies panel (policies and their quotes in the right panel, this desktop only), or
U2's rows per code (`later`, `feed-differs` with both dates and Q22's notice, an item dated today), its one count line
(`duplicate`, `needs-date`, `past`) or its "N waiting in Decisions" line. These are additions too; question 4 lists
them, and T14b checks the departures and these additions as built, and no other.

**D15. What a class page shows as the student's own comes from what the student confirmed, and the engine does the
join.** A new task, T17c, puts the class note's confirmed `grade_weights`, `grade_scale` and `late_policy` (and
`credits`, question 1) on `CourseEntry`, each skipped when the note has none. The `syllabi` region stays what the spec
signed: what was read on this desktop. *Reason:* F17. Without it U1 has nothing to draw once a card is approved, and a
second desktop, which gets the note by sync and has no `state/syllabi/`, would say "Add file" above a late rule the
student already confirmed. The page filters by class and sorts by date, as it does today; it computes nothing.

**D16. The engine words an office-hours time, not the page; the region names the file.** T17 adds one key, `when`, to
each `office_hours` entry of the `syllabi` region, built by `commitments::meets_label`, the function that words every
commitment's `when` (F17). It also adds two keys to each entry, `file` (the copy's name) and `added` (its vault-local
date), read from the state file, which holds both (spec `:870`, `:875`). *Reason:* `ui_classes.rs:107-109` forbids
`class.js` a meeting label of its own, and that rule is right: one wording of a time. The mockup's Syllabus row is the
file's name and the day it was added (F16), and without the two keys U1 would draw values no task supplies (F17).
*The cost:* the signed shape gains three keys (spec `:836-840`), and the region otherwise carries "codes and values,
never row text" (`:833`); the amendment block records them (§14 item 4).

## 3. The engine half, task by task (PR-1)

For each task: **Holds** (what the old task still is), **Underneath** (what changed since 2026-10-19), **Now** (the
task as it stands), then files, the test written first, builder and reviewer. "Old brief" means the old plan's brief
under the same task id, found by heading; its behaviour stands unless **Now** says otherwise. No task here edits
`surface.rs`, a page, or a file under `engine/tests/fixtures/`.

### Before the build

- **S1 (main session, with Quinn at the machine).** *Holds:* the spike that shows what a student's own sign-in to the
  school system exposes for a class's syllabus (spec §3.1). *Underneath:* F15 fixes where step 1 may run. No S1 note
  is on `main` (`unverified` that none exists elsewhere, §16 item 3). `HANDOFF.md` says nothing about the syllabus
  spikes: its one "S1-S3" line (`:476-478`) is the email-forwarding lane's T18. The old plan gives the spike to the
  main session with Quinn (`:860`), and that stands. *Now:* unchanged. It gates only T9 and U6. Real pages and files
  stay outside the working tree and are deleted after (spec Q14; old ledger `:2474`).
- **S3 (main session, with Quinn).** The in-page read of the school's syllabus host (spec §15.7). Gates T10t to T10c
  only. Same handling rule.
- **P0 (main session).** *Now:* cut `feat/v0412-syllabus-engine` from `main` once the lanes in §7's "before PR-1" list
  have merged; start the ledger; record the baseline (`cargo test --workspace`, 0 warnings); re-find every place §1
  cites and note any that moved; settle §16's items 4 and 5 by reading; read each wave-1 brief of the old plan by its
  heading against its entry here (§16 item 1). The
  old P0's fourteen items about #19, L3, L4, L6, L7 and L8 are closed by §1.

### Reading a file

- **T1 (`test-writer`; `reviewer`).** *Holds.* Failing tests for text extraction, the five-part screen and
  `syllabus-add`. *Now:* adds two cases: a vault with no `syllabi/` folder (D4), and, if question 1 is yes, the
  `credits` key in the version 1 state file and the credits rule's cases (§5: one value found, two different values,
  a range, none, a course number that is not a credit count, and a syllabus the rules settle with no call). *Files:*
  `engine/tests/syllabus.rs` (new), synthetic inputs under a
  new test-data folder outside `engine/tests/fixtures/` (that tree is contract list). No real syllabus, ever.
- **T2a (`implementer`; `reviewer`).** *Holds.* Text from DOCX, HTML and TXT, table rows kept in order. *Underneath:*
  `zip` is already a dependency (F9). *Files:* `engine/src/syllabus.rs` (new), `engine/src/lib.rs`. *Test first:*
  T1's extraction cases.
- **T2b (`implementer`; `reviewer`).** *Holds.* The screen: five parts with their bounds (identity 400, meetings
  1,600, schedule 7,000, grading 3,000, policies 1,500; 13,500 in all; spec §4.2, `:360-406`). *Now:* the identity
  part's comparison reads the class note's `term:` where the spec compares a term, once v0.4.6 writes that field
  (§7); `unverified` what the spec compared against on 2026-10-19 (§16 item 4). If question 1 is yes, T2b also holds
  the credits rule (§5): a rule over the extracted text on the device, which adds nothing to any part and sends
  nothing. *Test first:* T1's bound and clip cases, and its credits cases.
- **T2c (`implementer`; `reviewer`).** *Holds.* `syllabus-add` in its four forms (spec §4.1, `:295-358`), the state
  file `state/syllabi/<slug>.json` (version 1, a byte contract) and its one writer, written beside and renamed; the
  six item codes. All JSON through `ledger::dumps_value`. *Underneath:* `BACKUP_FOLDERS` is eleven folders, the eight
  note folders and then `state`, `config`, `profile` (`engine/src/backup.rs:20-25`), and **three tests pin it**:
  the subset check (`:311-316`), which does not move;
  `backup_folders_is_every_note_folder_in_order_then_the_three_it_also_owns` (`:318-328`), which pins the length as
  the note folders plus three (`:324`) and the tail as exactly `["state", "config", "profile"]` (`:326`); and
  `backup_folders_has_eleven_entries_with_commitments_then_grades_before_state` (`:330-338`), which pins the length at
  11 and the folders at indexes 6, 7 and 8. v0.4.3's T7 edits the same file. *Now:* `syllabi` goes **last, after
  `profile`**, so the array is twelve. That moves the fewest pins: the two length lines (plus four; 12) and the tail
  line (four folders, `syllabi` last); the three index lines hold as they are. Both tests are renamed in the same
  commit, since their names carry the counts, with the reason in the message. Rebased over T7. D4's folder creation.
  *Files:* `engine/src/syllabus.rs`, `engine/src/main.rs` (the command), `engine/src/backup.rs`. *Test first:* T1's
  byte case and empty-outcomes case; the two backup pins, moved first and seen to fail.
- **T3 (`implementer`; `reviewer`).** *Holds.* Choose a PDF text crate, prove it on the toolchain, measure the size,
  keep table rows in order. *Now:* unchanged. No OpenSSL, nothing that pulls `tauri`
  (`engine/tests/dependency_boundary.rs`). A crate that cannot meet that is a stop (§12).

### Class times into commitments

- **T4t (`test-writer`; `reviewer`).** *Holds.* Failing tests for the `syllabus:` source, asserting order between
  sources and never a tier number. *Underneath:* v0.4.8 lets a student change a class's days, times and room and keep
  their version (`docs/plans/2026-12-02-v048-calendar-own-things-plan.md:38-39`). *Now:* add one parity case: a class
  the student edited that way is never proposed back over by a syllabus series, as a `google:` twin is not (old
  ledger `:2527`).
- **T4a (`implementer`; R1 by `reviewer`).** *Holds.* One `syllabus:` row; registrar over syllabus over
  Google and named feeds; the two keep-alive arms; the usable-meetings read; the ended stamp; syllabus series kept out
  of `instances_map`; the note's body line. *Underneath:* F2. *Now:* the row is `tier: 1`, Google becomes 2, the two
  tier-2 rows become 3; `KeepAlive` gains its arms (`commitments.rs:1475-1484`); `instances: false`. It rebases after
  v0.4.6's C0, C4, C5 and C6 and v0.4.8's E-1 to E-3, which edit `commitments.rs` and `cli.rs` (§7), and finds
  `commitment_passes` again by name (F4). *Why `implementer`, at `medium`:* it is a feature, so not `integrator`'s
  (`.claude/agents/integrator.md:12-15`), and the map gives `high` only where a credential or money is at risk, which
  is not so here. It writes the ended stamp and the body line on confirmed class notes beside the registrar's arms, and
  a silent error would end a class that is still meeting, wrong bytes in the student's vault (old plan `:869`), so
  T4t's cases and R1 are the check. *Files:* `engine/src/commitments.rs`, the call in
  `engine/src/cli.rs` (`commitment_passes`, `:888-964` today). *Test first:* T4t. *Stop:* a registrar test that pins a
  tier number (spec Q48).
- **T4b (`implementer`; `reviewer`).** *Holds.* Section match; a `contested` class through `--json`. Unchanged.
- **T4c (`implementer`; `reviewer`).** *Holds.* The bounded wait before an ask card (`SYLLABUS_WAIT_DAYS`).
  *Underneath:* the registrar's wait is the model, `asks_wait_for_registrar` at `cli.rs:957` today (it moves with the
  `cli.rs` edits F4 names). Unchanged otherwise.

### Cards, the contract commit, adoption

- **T4dt (`test-writer`; `reviewer`).** *Holds.* The filer's cases in the old plan's three groups (A, B, C),
  including the sum-of-15 cases. *Now:* group B's hook cases cite `cli.rs:493` and `:502-503` (F4); if question 1 is
  yes, the grading cases carry `credits` as a fourth field; if question 6 changes, one case in group C.
- **T4d (`implementer`; `reviewer`).** *Holds.* `syllabus_cards.rs` as a pure plan (`read_inputs`, `plan`) and then
  its writes; actor `agent:knowlu.syllabus`; at most the smaller of the day's 8 and what is left of the 15, counted
  on the charge day; the inclusive horizon (14 days, an exam 21). Unchanged. *Files:* `engine/src/syllabus_cards.rs`
  (new).
- **T4e (`contract-engineer`; `contract-reviewer`). One commit.** *Holds.* In `approvals.rs`: the `syllabus-exam`
  card arm, the new amendable fields, `withdraw_syllabus` with its caller-built reason, the finishing arm. In
  `sync.rs`: `LAST_WRITE_WINS_FIELDS` and the `cardable` exclusion (Quinn's Q-B ruling). `eventaccept.rs` for the
  exam note's `where`. *Underneath:* F3; v0.4.6 edits `approvals.rs` first (its plan, `:510`), and v0.4.7 rules that
  `link` never joins `AMENDABLE_FIELDS` (`docs/plans/2026-12-02-v047-open-on-a-task-plan.md:908`). *Now:* the nine
  become twelve (`grade_weights`, `grade_scale`, `late_policy`), or thirteen with `credits` (question 1); the pin at
  `approvals.rs:2607` is renamed and moved in the same commit; `LAST_WRITE_WINS_FIELDS` holds exactly the new fields;
  rebased over v0.4.6's hunk. No task after T4e edits `approvals.rs` (old ledger `:2503`). *Test first:* in-module
  cases for the widened set, key-sorted compare (G6) and `withdraw_syllabus`; the red run without `sync.rs`'s lines;
  and **the class note's bytes** (ledger row 41), one named case,
  `an_approved_grading_card_adds_one_line_per_field_to_a_v046_class_note`. Its input is a class note of v0.4.6's
  exact bytes (`title`, `name`, `slug`, `code`, `status: active`, `term`, `ends`, the closing `---`, then the body's
  `## Grade weights` section with its placeholder line; v0.4.6 plan `:209-217`). Approving a grading card that carries
  all three fields adds each as one line, `<field>: {…}`, a single-line flow mapping with its keys sorted as
  `yamlemit::safe_dump_flow` emits it (`yamlemit.rs:198-199`), inserted after the last frontmatter line and before the
  closing `---` (the surgery's rule, `ingest.rs:79`, `:109-111`), in one order the case pins; every other byte of the
  note, the body section and its placeholder line included, is unchanged, and the journal's record comes first. If
  question 1 is yes, the same case covers `credits:`, whose form is fixed as a bare number: `credits: 3` for a whole
  number (never `3.0`), `credits: 1.5` for a half.
- **T4d'a (`implementer`; `reviewer`).** *Holds.* The hook in `rank`: plan, withdraw, write, the pending count, the
  run line, the listing into the state file. *Now:* between `cli.rs:493` and `:502` (F4). *Test first:* T4dt's
  byte-identical case and group B.
- **T4d'c (`implementer`; `reviewer`)** and **T4d'b (`implementer`; `reviewer`).** *Hold.* The item rules and the
  grading rules (G7, G8, G10, G11, the twin, the survivor order). Unchanged, apart from `credits` in T4d'b's field
  set if question 1 is yes.
- **P2 (`contract-engineer`; `contract-reviewer`).** *Holds.* The sync pins: `is_note_path` refuses `syllabi/` paths;
  the new fields stay last-write-wins with the warning and no card; the two-desktop card cases. *Underneath:*
  `engine/tests/sync_contract.rs:2437` and `sync_replay.rs:494` already read the class note's grade-weights text.
  *Now:* unchanged in substance; the existing sync tests and both tripwires stay unedited.
- **T4ft (`test-writer`; `reviewer`), T4f (`implementer`; `reviewer`).** *Holds.* When the school system
  later lists work the student already approved from the syllabus, `ingest` adopts that task instead of making a
  second one, and never moves a due date the student set. *Underneath:* `ingest` now runs after `grades` in the slot
  (Quinn, 2026-10-23), and turned-in work is handled two ways. On a **first** ingest only, an item that joins a
  turned-in grade row is written into `archive/` as `imported-done` (`sync_tasks_with_grades`,
  `engine/src/ingest.rs:762-764`, `:901-905`; its create is `:929`). On **every** ingest, after the sync, an existing
  task joined to a turned-in row is marked done by `mark_gradebook_done` (`:633-651`), which finds the task by the
  feed's uid (`existing_by_uid`, `:649`). The task create is `:960`. v0.4.3's T5 and T9, v0.4.6's C7 (a new argument to
  `sync_tasks_with_grades`, v0.4.6 plan `:576`) and v0.4.7's T3 edit this file (§7). *Now:* the adoption branch sits in
  `sync_tasks_with_grades` ahead of both creates (`:929`, `:960`), so an item that adopts a syllabus task is never also
  imported into `archive/` or created a second time. T4ft adds one case: a syllabus-made task whose feed item the
  gradebook shows turned in is adopted (its `source_uid` becomes the feed's) and is then marked done by
  `mark_gradebook_done` in the same run, the existing rule for a task that already exists; it is never reopened and
  never doubled. **T4f does not edit `engine/src/links.rs`,** which v0.4.7 puts on the contract list (v0.4.7 plan
  `:36-37`, `:89-90`). The adopted task gets its `link` from v0.4.7's backfill on the next ingest: its `source_uid` is
  now the feed's, so `ingest`'s update branch finds it and writes the feed's link (v0.4.7 plan `:489-493`); that
  backfill leaves a done or archived note alone (`:521-522`), so a task adopted and marked done in one run gets none.
  *Why `implementer`, at `medium`:* a feature, so not `integrator`'s (`integrator.md:12-15`), and no credential or
  money is at risk. A misfire would re-key the wrong task's `source_uid`, wrong bytes in a note on the frozen
  references' path (old plan `:881`), so T4ft's cases and `reviewer` are the check. Rebased over those lanes.
- **T4g (`implementer`; `reviewer`).** *Holds.* Confirmed weights reach `judge`; `letter` uses the confirmed scale.
  *Underneath:* F12; v0.4.3's T3 adds `reach` with target letters on the default scale; v0.4.6's C8 rewrites
  `Heuristics::load` to read `classes::course_map` and keep only `classes::current_slugs` (v0.4.6 plan `:594`). *Now:*
  after C8, `Heuristics::load` (`judge.rs:373-420` today) prefers the note's confirmed `grade_weights` and falls back
  to the body section, and keeps C8's filter, so an ended class's weights never reach the prompt; the confirmed
  `grade_scale` reaches `letter` and v0.4.3's `reach`, which today return fixed text (`grades.rs:271`, `:711`). After
  v0.4.3's T3 and v0.4.6's C8 and C9. *Test first:* a class with a confirmed scale gets its letters from it; a class
  without is byte-identical to before; an ended class's confirmed weights are not in the prompt.

### The judge pass and the cloud

- **T5t (`test-writer`), T5 (`implementer`; `reviewer`). Wait for question 9, which also says what they build on a
  no.** *Holds.* The syllabus pass runs only
  under `--syllabus` or `--only syllabus`; a plain `judge` sends nothing and never reads `state/syllabi/`; `judge`
  still always exits 0. *Underneath:* F5; v0.4.6's C21 edits `enrich.rs` (`gmail_note_text`, a different hunk; v0.4.6
  plan `:896`, `:907`), and v0.4.4's T4b, v0.4.6's C8 and v0.4.7's T3 edit `cloudmodel.rs` (§7). *Now:* both flags are
  new on `Judge` (`main.rs:179-200`). The pass sits where the signed spec puts it (spec §4.3, `:444-446`; old brief
  T5): after the enrichment batch (`enrich.rs:400`) and before the events pass (`judge_roster`, `:415-427`), **at
  most 8 courses a run, on the same budget**: it takes what the enrichment batch left of the arm's time
  (`:377-380`), and the events, Gmail, mail, rules and label passes take what it leaves. Under `--only syllabus` the
  probe and the pass run and nothing else. `/judge-syllabus` stays off the batch-ending list, so a capped syllabus
  call never ends the task batch (`cloudmodel.rs:400-402`). *Files:* `engine/src/enrich.rs`, `cloudmodel.rs`,
  `main.rs`. *Test first:* T5t's cases (old brief), and two more: nine pending courses send eight and leave the ninth
  `pending` for the next run; under `--syllabus`, a recording model sees the syllabus calls before the first
  `/judge-event` call.
- **T15t (`test-writer`), T15 (`implementer`; `reviewer`).** *Holds.* The engine side of the school-host source: its
  `source` value, the match, the held form, the replacement rule. Unchanged. If question 1 is yes, this source fills
  `credits` from the host's structured field with no model call (spec `:1516-1517`).
- **T16t (`test-writer`), T16 (`implementer`; `reviewer`).** *Holds.* The policies part, `late_policy`, quotes kept
  local and never on a card. Unchanged. The value's shape is what L1 reads (§8).
- **T6a (`cloud-engineer`; `reviewer`).** *Holds.* `Kind` gains `syllabus`; `DAILY_CAP.syllabus` is 20 (spec Q41);
  the kind-widening migration; the models row; the rule-promotion functions leave `syllabus` out (old brief).
  *Underneath:* F6. *Now:*
  - **The migration** is a new file, `<stamp>_judge_syllabus.sql` (old brief), its stamp taken at the rebase, later
    than every migration then on `main`. The old plan's shared stamp rule (M1 to M8) named lanes that have merged;
    whether it still applies is `unverified` (§16 item 5). **It only adds:** each check below is dropped and re-added
    under its default name with every word it had plus `syllabus`, never fewer, as the mail lane did
    (`20261002000200_mail.sql:188-203`), and one `models` row is inserted with `on conflict (kind) do nothing`. It
    drops no table, column, row or function. **The old brief's rule, "every `kind in ('task', 'event', 'email')`
    check gains `'syllabus'`", must not be written from its words:** three of those checks now hold six words, and
    re-issuing them with four would refuse every mail claim (`mail.sql:192-194`). The checks, each with its full new
    list:
    - `models_kind_check`, `usage_daily_kind_check`, `judgments_kind_check` (last issued at `mail.sql:195-203`):
      `('task', 'event', 'email', 'mail_claim', 'mail_resolve', 'mail_digest', 'syllabus')`;
    - `corrections_judgment_kind_check` (`20260911000100_judgment_service.sql:103`), `rules_kind_check` (`:113`),
      `eval_cases_kind_check` and `eval_runs_kind_check` (`20260911000700_eval.sql:9`, `:31`): widened, as the old
      brief widens all seven, to `('task', 'event', 'email', 'syllabus')`; they still refuse every mail kind;
    - **not widened:** `judge_allowances.kind`, which stays `('event')`
      (`20261020000200_event_allowance.sql:22`; L3's Q-F, old brief).
  - **The cloud tests that move with it,** each in the same commit, with the reason in the message:
    - `_shared/judge_caps_test.ts:11` and `:24-25`, which pin `DAILY_CAP` to exactly `{ task: 60, event: 80, email:
      120 }` and its keys to `["email", "event", "task"]`: they gain `syllabus: 20` and the fourth key;
      `_shared/judge_pipeline_test.ts:423-425`, which asserts each of the three caps, gains the fourth;
    - `migrations/migrations_test.ts`: `models_usage_daily_and_judgments_accept_the_three_mail_kinds`
      (`:1847-1857`), whose "last definition is the mail migration" and exact word list both change, re-pointed at
      the syllabus file with the seven words and its drop-before-add check kept;
      `corrections_rules_and_both_eval_tables_still_refuse_mail_kinds` (`:1867-1889`), whose four exact lists
      (`DEVICE_KINDS`, `:1789`) gain `syllabus` while its no-mail-kind loop (`:1882-1888`) holds unchanged; and the
      usage kinds list at `:3409`, which mirrors `usage_daily_kind_check` by its comment (its test reads it only to
      check its own case rows, `:3427`, so it does not fail; it gains `syllabus` to stay true). If the promotion
      functions must be re-issued to pass over `syllabus`,
      `promote_rules_and_the_corrections_backfill_pass_over_forward_judgments` (`:1903-1923`), which expects their
      last definition in the mail migration, moves too, keeping its `'forward'` filter: `unverified` until T6a reads
      `promote_rules` and `backfill_correction_judgments` as they stand (§16 item 5).
    - **The model-pin tests,** which know six kinds: `PinKind` and `PIN_KINDS` (`migrations_test.ts:1253-1255`), the
      kind list in `lastModelPinBlocks`' regex (`:1273-1274`) and in `currentMaxTokens`' seed regex (`:1983`) each
      gain `syllabus`. With that, the every-file total at `:2049`, an exact object, gains `syllabus` and the new row's
      `max_tokens`, which pins it. One new case, in the form of the mail kinds' (`:1942-1961`): the syllabus migration
      inserts one `models` row with `on conflict (kind) do nothing`, pins it by its own `update` with `since =
      current_date`, every key in `PIN_KEYS` (`:1925`: provider, model, precision, both prices, sampling, route) is
      read, and the pin is marked provisional in a SQL comment. T7b's pin, if the eval picks another model, is a later
      one-statement migration that moves this case's values in the same commit.
    - **No telemetry label on a syllabus judgment.** `JUDGMENT_KINDS` stays `["task", "event", "email"]`
      (`telemetry/handler.ts:55`), as it stayed when the three mail kinds were added, so a label naming `syllabus` is
      refused with a 400 (`:308-309`); one refusal case is added beside `handler_test.ts:483`'s. *Reason:* the syllabus
      arm keeps every syllabus-derived value out of `judgments.fields` (T6b) and the promotion functions pass over
      `syllabus` (this task's *Holds*), so a label would feed a path the syllabus never enters, and grades "never
      enter telemetry" (`VISION.md:138-139`).
  - **The staging push is the main session's, at P8 only.**
- **T6b (`cloud-engineer`; `reviewer`).** *Holds.* Prompt, schema, validator, bounds, the route; the `syllabus` arm
  that keeps every syllabus-derived value out of `judgments.fields`. *Now:* unchanged. Credits are never the model's,
  whatever question 1's answer (§5), so the schema gains nothing.
- **T7a (`cloud-engineer`; `reviewer`), T7b (main session).** *Holds.* The eval harness with synthetic seeds and a
  pass bar per part; the off-repo real-seed reader with its consent check; the real-seed run that picks the pinned
  model. *Now:* see question 7 for what happens if no consented real syllabus is on hand.

### PR-1's close

- **T14a (`reviewer`, plus `contract-reviewer` over T4e and P2).** Whole-branch review. Report in `docs/reports/`.
- **P8 (main session). Waits for Quinn's word.** Green CI on the rebased head, the dry run, the staging push of the
  migration and functions, the merge. It opens a spend path (the new judge kind), so it does not merge on review
  alone.

## 4. The UI half, rewritten for today's pages (PR-2)

The old plan's T11a to T11f edit `app/static/console.js`, which no longer exists (F8). They are replaced by U1 to U8
below. The read model and app tasks keep their ids. Where each old page task went: T11a and T11d to U5; T11b to U2
and U7 (its "Schedule view's course entry" is today's class page); T11c to U6; T11e to U4; T11f to U1, U4, U7 and U8.
U3 is new (the weighted Grade row). Rules for every page task, from the v0.4.0 design
(`docs/specs/2026-11-17-v0.4.0-new-ui-design.md:112-135`): each page renders its own markup; nothing edits
`index.html`; calls go through `KnowluData.call`; a piece with no data is absent, never "coming". Each page task
reuses what `class.js` already uses: the `cp-sec`, `cp-line`, `cp-nm`, `cp-fig` and `cp-body` section pattern
(`:34-44`), `KnowluPanel` for detail (`:152-161`), `KnowluFmt` for dates and grades, `KnowluKit.toast`, `refusal` and
the owed lock, `KnowluCourses` for the class and its colour. No new component is introduced. Each page task's checks
go in a new test file, as v0.4.4 does (`docs/plans/2026-12-02-v044-sources-in-the-console-plan.md:151`).

### The read model

- **T17t (`test-writer`), T17 (`implementer`; `contract-reviewer`).** *Holds.* The `syllabi` region in `surface`, in
  the spec's shape (§4.8, `:821-847`): per class, the file's state and outcome code, office hours, each item with its
  code, notices, and the held version if there is one. *Underneath:* F10. *Now:* the region is left out when no class
  has a syllabus, so the three surface references stay byte-identical; each entry also carries D16's three keys
  (`file`, `added`, and `when` on each office-hours entry); it is built after v0.4.6's C14, v0.4.7's T6 and v0.4.9 in
  the `surface.rs` queue (§7). Reviewed by `contract-reviewer`, as every `surface.rs` diff is in the lanes now
  building (`docs/specs/2026-12-01-v043-shown-design.md:340-341`). `surface` still never writes. *Test first:* the
  region on a scratch vault; the three references unchanged; an item dated today reads as due today, never past (old
  ledger `:2520`).
- **T17c (`implementer`; `contract-reviewer`). New: the confirmed values on the class's entry (D15).** *Behaviour:*
  `CourseEntry` (`surface.rs:2309-2325` today) gains `grade_weights`, `grade_scale` and `late_policy`, and `credits`
  if question 1 is yes, each read from the class note's frontmatter as the note holds it (a mapping becomes a JSON
  object, as a card's `changes` does, `:1689-1691`) and each skipped when the note has none, as v0.4.6's `term` and
  `ends` are (v0.4.6 plan `:765`). The three mapping fields are also skipped when the value is not a mapping;
  `credits` is not a mapping, so it is skipped unless it is a bare number in T4e's form (0.5 to 12 in halves,
  `credits: 3`, `credits: 1.5`), and is carried as a JSON number. So the three surface references stay byte-identical,
  and a second desktop, which has the note by sync and no `state/syllabi/`, carries what the student confirmed.
  `surface` still never writes. *Files:* `engine/src/surface.rs` (`CourseEntry`, `courses()`). After T17 and v0.4.6's
  C14. *Test first (in T17t's file):* a note with all three fields serialises all three; a note with none serialises
  none; a note whose `late_policy` is not a mapping serialises no `late_policy`; if question 1 is yes, a note with
  `credits: 3` serialises the number 3, and one whose `credits` is not a number in that form serialises none; the
  oracle's three tests unchanged.
- **T16s (`implementer`; `contract-reviewer`).** *Holds.* Policies and quotes in the region; the late note on a
  past-due row. Unchanged; after T17c.
- **W1t (`test-writer`), W1 (`implementer`; `contract-reviewer`). New. Waits for questions 2 and 3.** The weighted
  halves of F-12 and F-13 in the engine, and nothing else (D6, F13). *Behaviour (D6, D7):* when a class has confirmed
  `grade_weights` and every scored category matches, each category row carries its weight and its share, and "needed
  on the rest" is computed by weight for the same target letters v0.4.3 shows. **The class's figure, its letter and its
  basis do not change:** the school's Overall Grade first, then points, then none, in that order
  (`grades.rs:307-311`); W1 adds no basis and reorders none. When the weights cannot be applied, everything is exactly
  what v0.4.3 computes, plus one reason code. A class with no confirmed weights is byte-identical to before.
  *Files:* `engine/src/grades.rs`, the one call in `surface.rs`. After v0.4.3's T3, v0.4.6's C9 and T4g. *Test
  first:* (1) weights apply: each category carries its weight and share and "needed" is by weight, while the class's
  `pct`, `letter` and `basis` are byte-identical to the same class without weights; (2) weights cannot apply:
  v0.4.3's output plus the reason code; (3) no confirmed weights: byte-identical; a weights set that adds to 97; a
  category named "Lab" against "Labs"; a category with a weight and no scores; a class whose school posts an Overall
  Grade keeps it as the figure; the frozen references and the three surface references unchanged.

### The app

- **T8a (`implementer`; `reviewer`).** *Holds.* `syllabus_add` (a picked file, or pasted text written to the profile's
  staging folder and deleted), `syllabus_status`, `syllabus_settle_held`, and the short chain after an add
  (`judge --only syllabus`, then `commitments`, then `rank`) under `Scheduler.running`
  (`app/src/scheduler.rs:56-58`), with one gate case per privacy state as the old brief lists them. *Underneath:*
  v0.4.4's T7 takes the same hold for its own add; the console command list is `app/src/main.rs:270`, and its pinned
  count moves with v0.4.3, v0.4.4 and v0.4.6 (§7). *Now:* unchanged in behaviour; the count is recounted at the
  rebase, never quoted from this plan. Every vault effect goes through the engine; `commands.rs` gains nothing.
  *Files:* `app/src/syllabus.rs` (new), `app/src/lib.rs`, `app/src/main.rs`, `app/tests/syllabus.rs` (new),
  `app/tests/handler_lists.rs`, `app/tests/ui_shell.rs` (the count).
- **T8b (`implementer`; `reviewer`).** *Holds.* `pick_file` takes a list of file types, callers unchanged (today it
  takes one, `app/src/onboarding.rs:272`); at the wizard's Finish, files found in step 1 are handed to
  `syllabus-add --source lms` for classes still listed and the rest are deleted unread; a one-hour sweep of the
  staging folder; `syllabi/` created with a new vault. Unchanged. *Files* (old brief): `app/src/onboarding.rs`,
  `app/src/scaffold.rs` (the `syllabi/` folder at creation), `app/tests/onboarding.rs`. After v0.4.4's T6 and v0.4.6's
  C11 in both files (§7).
- **T9 (`implementer`, at `high`; `reviewer`).** *Holds.* `capture_syllabi(unitid, courses)`: at most 3 files and 10 MB
  a class, a time limit per class, files written to staging only, one outcome per class, a link behind another
  sign-in recorded and never opened (spec Q44). *Underneath:* F15; `capture_courses` is `app/src/lms_link.rs:706`;
  v0.4.6's C12 and C13 edit `lms_link.rs` first (v0.4.6 plan `:673-681`, `:704-731`). *Now:* runs right after
  `capture_courses` in the same sign-in window and nowhere else (D11). `capture_syllabi` goes in the wizard's
  `generate_handler!` list only, the one that holds `capture_courses` (`app/src/main.rs:181`), never the console's
  (`:270`), since its console caller is v0.4.15's (spec §3.1, `:268`; D11). At `high`: it runs inside the student's
  signed-in school session, where a silent error could leak that session, which is a credential. Needs S1's note. Tests serve
  themselves on `127.0.0.1:0`. *Files* (old brief): `app/src/lms_link.rs`, `app/tests/lms_link.rs`, the one line in
  `app/src/main.rs:181`, `app/tests/handler_lists.rs` (recounted by script).
- **T10t (`test-writer`), T10a (`implementer`), T10b (`implementer`, at `high`; `reviewer`), T10c (`implementer`).**
  *Hold.* The school-host window and its in-page read, built with every school's host `None` (D13). *Underneath:*
  `Curated` has `unitid`, `lms_host`, `lms_kind` and `registrar` (`app/src/scaffold.rs:51-74`); the mail window's
  runner, whose seam T10t fakes, is on `main` (`app/src/mail/runner.rs`). *Now:* unchanged; T10d is not in this plan.
  Need S3. *Files* (old briefs): T10t `app/tests/syllabus_link.rs` (new); T10a `app/src/scaffold.rs` and
  `app/src/syllabus_link.rs` (new, the pure half: `syllabus_host` and `syllabus_kind`, `None` on every row, the host
  checks, the script list); T10b `app/src/syllabus_link.rs` (the window) and `app/assets/syllabus/*.js` (new; the old
  brief's path, and `app/assets/` does not exist today, so T10b creates it or, if the app bundles scripts elsewhere by
  now, uses that place and says so); T10c `app/src/main.rs` (`syllabus_connect` and
  `syllabus_connect_status` in the console list, `:270`, and the window's data-folder wipe on `Destroyed` and at exit,
  beside the `lms-signin` wipe), `app/tests/handler_lists.rs`, `app/tests/ui_shell.rs` (the count, by script).
  *Why T10b is `implementer` at `high`:* it creates new files and is a feature, which `integrator` may not take (its
  tools have no Write, and its brief forbids features, `integrator.md:12-18`); and it is at `high` because it runs a
  compiled-in script inside the student's signed-in session on the school's syllabus host, where a silent error could
  leak that session, which is a credential.
- **P3 (`implementer`; `reviewer`). Waits for question 9, which also says what happens to it on a no.** *Holds.* The slot's `judge` gets `--syllabus` only when
  the gate is `Accepted`; six test cases. *Underneath:* F7, which is the code the old brief describes. *Now:*
  unchanged. *Files* (old brief): `app/src/scheduler.rs` (the one decision where the slot builds `judge`'s argv),
  `app/tests/syllabus_slot.rs` (new). `app/tests/scheduler.rs` stays green and unedited.

### The pages

Every control that starts a syllabus read joins the owed lock (one line, disabled) while a privacy update is owed;
looking at what is already there stays live. All strings are draft (D12).

- **U1. The class page's Syllabus row (F-09, F-11).** `console-ui`; `reviewer`. *Files:* `js/pages/class.js`, the
  class page's stylesheet only if needed, `app/tests/ui_class_syllabus.rs` (new). *Behaviour:* the mockup's Syllabus
  section (F16, D14), one more section in the page's pattern, directly under Meets. Each line names where it comes
  from; the page computes nothing:
  - No file on this desktop (no `syllabi` entry for the class): **Add file** (pick a file, or paste).
  - A file: its name and the day it was added (the entry's `file` and `added`, D16) and **Replace**. While it is
    read, the state; if it could not be read, the named outcome (the entry's `status` and `steps`).
  - The **Late** line: `CourseEntry.late_policy` (T17c), which is what the student confirmed, never the region's
    `policies`, which is what was read. Credits on one line from `CourseEntry.credits`, if question 1 is yes.
    Weights show in Grade (U3); the scale is drawn nowhere new (D14 item 5).
  - A grading card still waiting: a pending card in `decisions.cards` whose `target` is this class's note and whose
    `source_uid` starts `syllabus:<slug>:grading:` (F17) reads "waiting in Decisions" with a link, never as a fact.
  - Policies and their quotes open in the right panel (the entry's `policies`, this desktop only). A held school-host
    version offers the choice between the two (the entry's `held`).
  - On a second desktop (no `state/syllabi/`, spec `:891-896`): **Add file** above the Late line the student
    confirmed.
  *Needs:* T17, T17c, T16s, T8a. *Test first:* each state from a staged read model; a staged region with a late rule
  and a `CourseEntry` with none draws no Late line, and the reverse draws it; the second-desktop case; the add
  controls in the owed set.
- **U2. The class page's Dates row (F-10).** `console-ui`; `reviewer`. *Files:* `class.js`, the same test file.
  *Behaviour:* the mockup's Dates (F16): under Due, the next four dated things of this class, each a label, a date and
  a time, in date order, a date before today left out (the mockup's decision 11, its `:185-190`). Each comes from one of three places, and
  the page works out no date of its own:
  - **The `syllabi` region's `items` for this class (T17): every item not filed, with all five of the spec's codes**
    (spec `:841-842`). `later` is a row ("later; proposed two weeks ahead"). `feed-differs` is a row with both dates
    and Q22's notice that Knowlu uses the school system's date (spec `:707-710`). **`duplicate` is never a row:** the
    item matched a note already in `tasks/` or `archive/` or a pending card (spec `:699-706`), which Due or Decisions
    already shows, so a row would repeat it; it is counted in one line under the four, as the spec's own line counts
    duplicates ("Blackboard already has 6 of these", spec `:1050`). `needs-date` has no date to place, so it is
    counted in the same line. `past` is left out as a row, since a date before today leaves the list, and counted in
    the same line; an item dated today, which the file may code `past`, is a row that reads "today" (old ledger
    `:2520`).
  - **Accepted exams:** entries of `your_week.commitments` (already read by the page, F8) whose `kind` is `exam`,
    whose `course` is this class and whose `source_uid` is the item's `syllabus:` key (spec `:723-728`), with their
    `from` date and the engine's `when` (F17); each reads "on the calendar".
  - **Pending exam and item cards:** cards in `S.decisions.cards` (as `carried/deck.js:38` reads it) whose
    `source_uid` starts `syllabus:<slug>:` but not `syllabus:<slug>:grading:` (F17).
    `Card` carries no field for the item's own date outside `changes`, so these are not dated rows: one line counts
    them, "N waiting in Decisions", with a link.
  An approved assignment or quiz is a task and already shows in Due, so Dates does not repeat it. *Needs:* T17.
  *Test first:* each of the five codes from a staged region, a `duplicate` counted and drawn as no row; an accepted
  exam from a staged `your_week`; the pending
  count from a staged `decisions`; a past item absent as a row and counted; an item dated today reads "today"; a
  fifth upcoming date left out.
- **U3. The class page's Grade row with weights (F-12 and F-13, weighted halves).** `console-ui`; `reviewer`.
  *Files:* `class.js`, the same test file. *Behaviour:* on v0.4.3's T4 markup, each category shows its weight beside
  its average, and "Needed on the rest" reads from the weighted figures. When the engine could not apply the weights,
  the row is v0.4.3's, plus the one line saying why. *Needs:* W1; v0.4.3's T4 merged. *Test first:* weighted,
  unweighted and not-applied, each from a staged read model.
- **U4. The deck.** `console-ui`; `reviewer`. *Files:* `js/carried/deck.js`, `app/tests/ui_deck_syllabus.rs` (new).
  *Behaviour:* a `syllabus-exam` card reads as an event card with Accept and Decline, as the two event kinds do
  (`deck.js:72`); a grading card shows the weights, scale and late rule it would set, one line each, through the
  amendment rendering that exists (`:101-105`); the syllabus's own words beside a grading card come from the local
  read model and are never part of the card. *Needs:* T4e, T17. After v0.4.6's C15b in this file.
- **U5. The first-day sheet.** `console-ui`; `reviewer`. *Files:* `js/carried/weeksetup.js`, `app/tests/ui_week.rs`.
  *Behaviour:* a "Your syllabi" section with each class's step-1 outcome and the offer to add a file; the
  uncovered-class line (`weeksetup.js:83`) points at it, and its pin (`ui_week.rs:108`) changes in the same commit
  with the reason; a class the calendar and the syllabus disagree on is not preset. **The sheet stays "nothing
  typed"** (`app/tests/ui_week.rs:100`: no `type="text"` and no `<textarea>` anywhere in `weeksetup.js`), and that pin
  is not edited. So the sheet's offer is a file pick only (`pick_file` opens the system's dialog, no field on the
  page); paste is on the class page's Syllabus row (U1), which the offer links to; and Offer C takes spec Q27's own
  fallback (b), not its inline typed row (a) (spec `:1172`): the line keeps saying Knowlu will ask, and the ask card's
  fields, which exist today, take the times (D14 item 7; question 4). Finish keeps waiting on anything in flight
  (`:27-29`). *Needs:* T17, T8a. *Test first:* the section from a staged read model; the moved `:108` pin; `:100`
  green and unedited.
- **U6. The wizard.** `console-ui`; `reviewer`. *Files:* `js/wizard.js`, `app/tests/ui_wizard.rs`. *Behaviour:* one
  call to `capture_syllabi` after `capture_courses` (`wizard.js:762`), with its own outcome line; a failure there
  never blocks the wizard. *Needs:* T9. Kept as small as it can be: v0.5.0 replaces the wizard, and the engine side
  is what carries over (§8).
- **U7. Meets, the ask card and the host control.** `console-ui`; `reviewer`. *Files:* `class.js`, `deck.js`, the two
  new test files. *Behaviour:* office hours from the syllabus appear in Meets through the existing rows
  (`class.js:245-260`); the "when does this class meet?" card offers "Add file" (D5) and says when a read is pending;
  the connect control for the school's syllabus host is drawn only where a host is set, which is nowhere until
  v0.4.14. *Needs:* T17, T10c.
- **U8. "Late window closed".** `console-ui`; `reviewer`. *Files:* `js/pages/home.js`, which draws Must do as "Do
  today" from `S.must_do.groups` (`:7`, `:228`, `:246`), `js/pages/tasks.js`, which draws the list from `S.list.rows`
  (`:3`), and a new test file. *Behaviour:* §8's group with its two buttons, and the late note on a past-due row.
  **Archive** calls `delete_note`, the drawer's Archive today (`app/src/commands.rs:333-335`, `:542`;
  `carried/details.js:167`, `:465`). **Still doing it** calls `set_fields` with `due`, which `EDITABLE` allows
  (`commands.rs:149`) and which writes through `write::write_literals` with `console_ctx`, as the student
  (`:213-233`). No new command (§16 item 7, re-checked after v0.4.3's T15 and v0.4.8's A-1). *Test first* gains one
  case: "Still doing it" on a past-due task of an archived class writes `due` as the student. *Needs:* L1, T16s.

### PR-2's close

- **T14b (`reviewer`; `contract-reviewer` over every `surface.rs` diff and L1's change to `rank`).** Whole-branch
  review of PR-2, as the old brief (`:2310-2316`) less its P1 lines, since P1 is §15's: every new handler in the
  right list and the counts recounted by script; the `syllabus-signin` window never a kept profile; no page text in an
  error or a log; every school's host `None`; no path runs `judge --syllabus` or `--only syllabus` except under
  `Accepted` (P3, T8a); D14's departures and additions as built, and no other; no diff under `site/`. Report in `docs/reports/`.
- **P9 (main session).** Gate, PR, CI, and the merge on green CI and T14b's PASS, which needs no ask (§14). PR-2
  carries no migration.
- **T13 (`docs-keeper`).** From the merged code, never this plan's words: `docs/reference/engine-commands.md`
  (`syllabus-add`'s four forms, the held renderings, `judge --syllabus` and `--only syllabus`, `contested`, the new
  card kind, the new amendable fields, `rank`'s new step), `docs/reference/app.md` (the commands, counts by script, the
  staging folder, `syllabi/`, the school-host window), `docs/surface/anatomy.md` (the `syllabi` region, `CourseEntry`'s
  new fields, the weighted pieces, the late group), `HANDOFF.md`, `cloud/supabase/README.md` (old brief `:2322-2328`).
- **P10 (main session).** The live proof, §11.

## 5. The forward question: credits and the grade scale

**What v0.4.18 needs.** Each class's credits and grade scale. Its own order for credits starts with the syllabus,
"if v0.4.12's re-cut records them", and its letters and points come from the syllabus's scale (roadmap `:1713-1753`;
the question as the roadmap's ledger puts it, `:2257`).

**The scale is already recorded.** `grade_scale` is one of the three fields the signed design puts on the class note
through the grading card (spec §4.7, `:792-819`; old ledger `:2498`). T4e and T4g carry it. Nothing to decide.

**Credits are not.** The spec chose not to read credit hours (Q36, `:1810-1813`; §16.6, `:1732-1740`; non-goals
`:193-212`). So recording them now changes a signed answer, and that is Quinn's (question 1).

**Recommendation: record credits now, read by a rule on the device.** One optional number, `credits`, found by a
deterministic rule over the file's extracted text (T2b), never by the model; kept in the state file; proposed on the
same grading card; and written to the class note as `credits:` only when the student approves. **Why a rule and not
the model.** The excerpt's identity part keeps only "the line or lines carrying the course code, the section label and
the term" (spec `:377`), so a credits line is usually not in it; and identity is never sent alone, so a syllabus the
rules settle makes no call at all (`:401-404`). Asking the model would either return nothing, or read "3" out of a
course number, or need the identity part widened to keep credit lines, which is new text leaving the device that no
one has ruled on. The rule sends nothing. Reasons for recording them now:
1. Every file a new class-note field must touch is already open in this release: the screen's rules (T2b), the
   version 1 state file (T2c), the grading card's field set (T4d, T4d'b), `AMENDABLE_FIELDS` and the last-write-wins
   list (T4e), the sync pins (P2). Adding the field later reopens each one: a second contract commit and a state-file
   version 2.
2. It adds no card. Credits ride the one grading card a class already gets, so the day's 15 and the syllabus's 8 are
   untouched.
3. It sends nothing more. The rule runs on the device over text that never leaves it whole; no part of the excerpt
   gains a line, the schema and the eval (T6b, T7a) are untouched, and a syllabus the rules settle with no call gets
   its credits the same way. Where the school's syllabus host is the source, the number is a structured field read
   with no model at all (spec `:1516-1517`).
4. A wrong number is cheap to catch: the student sees it on the card before it is written, and it is one of the
   last-write-wins fields, so it never becomes a second card.

**The rule** (T2b; T1's cases): one number stated as the class's credits or credit hours, from 0.5 to 12 in halves,
found once or found more than once with the same value, is read; two different values, a range ("3-4 credits"), a
number that is part of a course code or section, or none, give no value. No value means the field is absent.

**What the contract side must say** (T4d'b, T4e, P2), each because credits becomes one more field of the grading
card:
- **The key.** `credits` enters the hash in `syllabus:<slug>:grading:<hash>` with the other three fields' canonical
  values (spec `:803-809`), so a changed credits value is a changed set and a rejected set is never proposed again.
- **G7 (answered).** A pending grading card any of whose fields, `credits` included, the note no longer holds at the
  card's `from` is withdrawn as answered, as for the other three.
- **G10 (only what differs).** A card carries `credits` only when the note does not already hold that value; a note
  that holds every field the card would carry gets no card.
- **Validity.** `apply_amendment` accepts `credits` only as a bare number from 0.5 to 12 in halves, written as T4e's
  note-bytes case fixes it (`credits: 3`, `credits: 1.5`).

**What it costs.** One more rule with its cases, and one more line on the grading card. If the syllabus does not
state credits plainly, the field is absent and v0.4.18 falls back to its next source.

**If Quinn says no.** Nothing in this plan changes except that `credits` is dropped from the tasks listed next, and
v0.4.18 starts its credits order at its second source.

**Where it lands, if yes.** T1 (the rule's cases), T2b (the rule), T2c (the state file key), T4dt (the grading cases'
fourth field), T4d and T4d'b (the card's field set, the hash, G7, G10), T4e (the thirteenth amendable field, in
`LAST_WRITE_WINS_FIELDS`, its validity, the note-bytes case), P2 (one more field in the last-write-wins cases), T15
(the structured source), T17c (on `CourseEntry`), U1 (one line on the Syllabus row), U4 (one line on the card). Not
T6b or T7a. No GPA and no use of the number in this release; that is v0.4.18. T4e's commit message names the spec
answer it changes.

## 6. The sources

Roadmap constraint 7 (`:535-541`) and §5.18 (`:1579-1581`): two sources ship; a third is built and left off.

| Source | Ships here | How | Tasks |
|---|---|---|---|
| A file the student adds | yes | Pick a file or paste text, from the class page, the first-day sheet or the ask card; `syllabus-add` copies it to `syllabi/<slug>.<ext>`, which is backed up and never synced | T2a to T2c, T3, T8a, T8b, U1, U5, U7 |
| A syllabus found in the school's system | yes, where S1 shows it can be found | Inside the wizard's sign-in, right after the class list is read, `capture_syllabi` saves what each class exposes to a staging folder; Finish hands over the ones for classes still listed | S1, T9, T8b, U6 |
| The school's syllabus host | built, off | The window and in-page read exist; every school's host is `None`; v0.4.14 sets one per school, as data | S3, T10t to T10c, T15, U7 |

**Decisions that hold from Quinn's rulings.** Ruling 7: "we should automatically look for recommended accounts to set
up when we look through their blackboard and their syllabi." Ruling 8: "We'll also need simplesyllabus connected too.
Let's see if we can automatically get that using the blackboard login." Ruling 11, on the school's syllabus system:
"Build and ship regardless" (roadmap `:73-76`, `:81`). The terms first-read found a clause against automated access
without written permission (`docs/notes/2026-10-20-simple-syllabus-terms-first-read.md:28-31`). Ruling 11 was made
with that on record, so this plan builds the read and does not re-ask; whether to switch a school on is v0.4.14's
step and Quinn's word there.

**What ruling 7 asks of this release: nothing new.** Looking for the sites a class uses is v0.4.14's piece. It reads
"what it already reads of the school's system and the syllabi, by rule against the site table" (roadmap
`:1636-1638`, `:2152`). What it needs from here is what this release already keeps on the device: the student's copy
in `syllabi/` and T2a's text extraction as a function it can call. The spec's read does not record site names, and
this plan adds no such field. T2a keeps the extraction callable from outside `syllabus-add` for that reason.

**Rules every source keeps.** Portal credentials never leave the device. The original file never syncs. At most
13,500 screened characters of a syllabus go to the cloud, once per file version. A link behind a second sign-in is
recorded and never opened. No host is learned from a page (spec Q44; old ledger `:2532`).

## 7. What is underneath, and the landing order assumed

**The order assumed.** v0.4.3, v0.4.4, v0.4.6, v0.4.7, v0.4.8, v0.4.9 land before PR-2. The roadmap fixes this
release behind v0.4.9 for the `surface.rs` queue (`:617`) and lets neighbours of different tracks swap (`:631-635`).
**PR-1 needs less:** it touches no `surface.rs` and no page, so it may be cut once the "before PR-1" lanes below are
on `main`. No v0.4.9 spec or plan exists on `main` yet, so what v0.4.9 changes in `surface.rs` and `ranking.rs` is
`unverified` (§16 item 8).

| Lane | What it puts underneath | Where it says so | Which task meets it | Before |
|---|---|---|---|---|
| v0.4.3 | F-12 from points: `CourseGrade` gains `reach` (remaining, missed, target letters, secured), on the default scale. F-13 without weights: `categories`. "Weights are v0.4.12's" | `docs/specs/2026-12-01-v043-shown-design.md:82-124`; T3 edits `grades.rs` and one call in `surface.rs`, T4 edits `pages/class.js` (`:347-348`) | T4g, W1, U3 | PR-1 (T4g) |
| v0.4.3 | The class note's `status: archived` (T-04, "end this class"); export in `backup.rs` (T7); `ingest.rs` (T5, T9); five console commands (T12); `check_course_status` in `commitments.rs` (T15) | the same spec, `:349-359` | T2c, T4f, T8a, T4a | PR-1 |
| v0.4.4 | A Sources row on the class page, "beside Grade" (T9a); the add-a-source hold on `Scheduler.running` and the console list (T7); `scaffold.rs` and `onboarding.rs` (T6); `main.rs:124` (T10b); `cloudmodel.rs` (T4b) | `docs/plans/2026-12-02-v044-sources-in-the-console-plan.md:220-233`, `:636-649`; `cloudmodel.rs` per the v0.4.7 plan `:276` | U1 (Sources' place, D14), T8a (the hold, the list), T8b, T10a, T5 | PR-1 (T5) |
| v0.4.6 | The class note's field order: title, name, slug, code, `status: active`, `term`, `ends`; the body's `## Grade weights` section (C2a, C11). `CourseEntry` gains `term` and `ends` (C14). "A current class" is `classes::current_slugs` (C2b). Edits to `approvals.rs` and `commitments.rs` (C0, C4, C5), `cli.rs` (C5, C6), `ingest.rs` (C7), `judge.rs`'s `Heuristics::load` and `cloudmodel.rs` (C8), `grades.rs` (C9), `scaffold.rs` (C11), `lms_link.rs` (C12, C13), the console list (C13), `enrich.rs` (C21), `deck.js` and an ended class's "Final" in `class.js` (C15b) | `docs/plans/2026-12-02-v046-new-semester-core-plan.md:209-218`, `:226`, `:285-297`, `:510-617`, `:640-816`, `:884-910` | T4e (rebased over its hunk), T4a, T4c, T4d'a (`cli.rs`), T4f, T4g (after C8), T5, W1, T2b (`term`), T8b, T9, T17, T17c, U1 (`class.js`), U4 (`deck.js`) | PR-1 |
| v0.4.7 | `link` on a task, written at ingest; never an amendable field. Edits to `ingest.rs` and `cloudmodel.rs` (T3), `surface.rs` (T6), the console list, `app/src/lib.rs` and the handler tests (T7) | `docs/plans/2026-12-02-v047-open-on-a-task-plan.md:258-260`, `:275-283`, `:908` | T4e, T4f, T5, T17, T8a | PR-1 |
| v0.4.8 | A student's own calendar things; a class's time changed by hand and kept. Edits to `commitments.rs` (E-1 to E-4b), `cli.rs` and `engine/src/main.rs` (E-2, E-3), the console list (A-2, A-3), `scaffold.rs` (A-3); `surface.rs` only if its P9 limit is passed (E-4a) | `docs/plans/2026-12-02-v048-calendar-own-things-plan.md:38-39`, `:314-321` | T4t, T4a, T4c, T4d'a, T2c, T5, T15, T8a, T8b, T10a | PR-1 |
| v0.4.9 | Placed work, a `planned` task field, a read-model region; two fixes in `rank` and `surface` | roadmap `:614`, `:1487` | T17, L1 | PR-2 |

**What the grading card writes into v0.4.6's note.** The new fields are added as new frontmatter lines by `write`'s
single-line surgery, after whatever lines the note has. No note is re-dumped, the field order v0.4.6 writes is not
disturbed, and the body's `## Grade weights` section and its placeholder line are left as they are; T4g reads the
confirmed field first and the body section second.

**"A current class."** After v0.4.6 the rule is `classes::current_slugs` (its C2b, v0.4.6 plan `:226`; the rule
`judge` keeps after C8, `:594`; v0.4.6 spec D5.5, `docs/specs/2026-12-01-new-semester-core-design.md:612-615`). The
filer and `syllabus-add` use it to skip a class that is archived or has ended, not `commitments::active_courses`
(`commitments.rs:855`), which is private and reads only `status`.

**Files this plan shares with those lanes, and the order in each** (from the four plans' own file tables: v0.4.4 plan
`:212-237`; v0.4.6 plan `:285-304`; v0.4.7 plan `:257-286`; v0.4.8 plan `:300-325`; and the v0.4.3 spec `:345-363`
as those tables cite it). Each lane's tasks on a file land in its own order; this plan's come last.
- `engine/src/approvals.rs`: v0.4.6's C5, then T4e. Nothing after.
- `engine/src/commitments.rs`: v0.4.3's T15; v0.4.6's C0, C4, C5; v0.4.8's E-1, E-2, E-3, E-4a, E-4b; then T4a, T4b,
  T4c.
- `engine/src/cli.rs`: v0.4.3's T8 (one call in `rank`); v0.4.6's C5 (`:937`, `:1127`) and C6 (`run_with`,
  `CommitmentPasses`); v0.4.8's E-2, E-3; then T4a, T4c, T4d'a, L1's caller. These move F4's lines.
- `engine/src/main.rs`: v0.4.8's E-2, E-3; then T2c, T5, T15.
- `engine/src/lib.rs`: v0.4.4's T0; v0.4.6's C0; v0.4.7's T2; then T2a (and T4d's module line).
- `engine/src/grades.rs`: v0.4.3's T3; v0.4.6's C9; then T4g (PR-1), then W1 (PR-2).
- `engine/src/judge.rs`: v0.4.6's C8, which rewrites `Heuristics::load`; then T4g, which keeps C8's current-class
  filter (a blind merge would re-admit an ended class's weights to the prompt).
- `engine/src/cloudmodel.rs`: v0.4.4's T4b; v0.4.6's C8; v0.4.7's T3; then T5.
- `engine/src/enrich.rs`: v0.4.6's C21 (`gmail_note_text`); then T5 (the judge arm, a different hunk).
- `engine/src/ingest.rs`: v0.4.3's T9, then T5; v0.4.6's C7; v0.4.7's T3; then T4f.
- `engine/src/backup.rs`: v0.4.3's T7, then T2c.
- `engine/src/surface.rs`: v0.4.3's T1, T3, T8, T11, T15; v0.4.6's C14; v0.4.7's T6; v0.4.8's E-4a only if it passes
  its P9 limit; v0.4.9; then T17, T17c, T16s, W1's call, L1.
- `engine/src/ranking.rs`: v0.4.9, then L1, then G1.
- `app/src/main.rs` (the shell list `:181` and the console list `:270`), `app/tests/ui_shell.rs` (the console count)
  and `app/tests/handler_lists.rs`: v0.4.3's T12; v0.4.4's T7 and T10b (`main.rs:124`); v0.4.6's C13; v0.4.7's T7;
  v0.4.8's A-2 and A-3; then T8a, T9 (the shell list), T10c. Every count is recounted by script at each rebase.
- `app/src/lib.rs`: v0.4.4's T4a and T7; v0.4.6's C13; v0.4.7's T7; then T8a.
- `app/src/lms_link.rs`: v0.4.6's C12, then C13; then T9.
- `app/src/scaffold.rs`: v0.4.4's T6; v0.4.6's C11; v0.4.8's A-3; then T8b, T10a.
- `app/src/onboarding.rs`: v0.4.4's T6; then T8b.
- `app/static/js/pages/class.js`: v0.4.3's T4 and T15, v0.4.4's T9a, v0.4.6's C15b, then U1, U2, U3, U7 in that order.
- `app/static/js/carried/deck.js`: v0.4.6's C15b, then U4, U7.

`integrator` merges at each of these; a hunk on the contract list or in a migration goes to `contract-engineer` or
`cloud-engineer` with both sides quoted (`integrator.md:13-15`). A lane ahead that is still open when its file is
needed holds only the tasks on that file.

## 8. Onboarding's engine side, the first-install feedback, and H-24's two follow-ups

The roadmap lists four pieces beside the lane itself (`:1567-1570`, `:2012`, `:2048`).

### O-12: the engine half of onboarding's syllabus step

Onboarding's step 9 is "Syllabi" (`docs/specs/2026-10-23-onboarding-redesign-draft.md:152`), and its page is v0.5.0's.
What v0.5.0 needs from here, so that it changes no engine code:
1. A way to hand over files found at sign-in: `syllabus-add --source lms` (T2c) and the Finish hand-over (T8b).
2. A per-class outcome it can show without reading a file: `syllabus_status` (T8a) and the `syllabi` region (T17).
3. Class times a syllabus found, confirmable on the first-day sheet with the calendar's, outside the day's card cap
   as that sheet already is (`cli.rs:942`; onboarding spec `:930`): T4a, T4b, U5.
4. The same capture callable from a second sign-in (D11): T9.

No task is added for O-12. Each of the four is a task above, and T14b checks the four against this list.

### O-41: class times and late-work rules from syllabi

From the first-install feedback: class times "should be based off of syllabi"
(`docs/notes/2026-10-22-first-install-feedback.md:20`), and "We should be accounting whether or not late work is
worth submitting via syllabi" (`:58-59`). Class times: T4t, T4a, T4b, T4c, U5, U7. The late rule as a confirmed
field: T16, T4e (`late_policy`), U1, U4. The late rule acting on the order: L1 and U8, next.

### H-24's hook: the late window (L1)

**The ruling** (Quinn, 2026-10-23; onboarding spec `:618-639`), in three guards:
1. Only a rule the student confirmed. `rank` reads `late_policy` only from the class note. No model at rank time.
2. The window. For a past-due task of a class with a whole rule: not accepted late closes the window at the due time;
   accepted late closes it at the due time plus the rule's last day (plus grace); with no last day the window stays
   open. **The two signed texts differ on the first case, and this plan follows both as written.** The ruling says
   `accepted: false` closes at "the due time plus `grace_hours`" (onboarding spec `:627-628`). The field's own rule,
   signed earlier, says that with `false` the rule carries "no other key" (spec §16.3, `:1676`), so a valid
   not-accepted rule never has `grace_hours`, and its window closes at the due time. Letting such a rule carry grace
   hours would change §16.3's validity rule; no one has asked for that, so it is not done here, and T0a records the
   reading (§14 item 4).
3. What closing does. Inside the window the task stays Must do with its label. Past it, the task leaves Today's list
   and Must do and waits in "Late window closed", with **Archive** and **Still doing it**. Nothing is archived
   automatically. "Still doing it" asks for a date and sets it as the task's `due`, as the student, through `write`;
   a due the student set by hand is never hidden again (spec §16.3, `:1671-1694`).

- **L1t (`test-writer`; `reviewer`).** *Files:* `engine/tests/late_window.rs` (new), on a scratch vault built in the
  test. *Cases:* (1) no class has a `late_policy`: `rank`'s output and `today.md` are byte-identical to before, and
  the eight frozen references and three surface references do not change; (2) not accepted, an hour past due: gone
  from the list and Must do, present in the group (no grace, guard 2); (3) accepted with a last day, inside the
  window: Must do with its label; (4) the same, past the last day: the group; (5) accepted with no last day: stays;
  (6) a due the journal shows the student set: stays, whatever the rule; (7) a rule that does not read whole: no
  window, the task stays as "late, no window"; (8) the same input twice gives the same order; (9) **the deadline
  half**, the deadline-ordering spec's example (a) (`docs/specs/2026-10-24-deadline-ordering-formula.md:272-275`):
  Friday 23:00, A (0.5h) and B (0.25h) due 23:59, a 2h late lab whose confirmed window closes Wednesday, pressure
  putting the lab first; with that moment the order is A, B, lab. Case 9 fails if `deadline` is left alone, since the
  lab would then be "late, no window" and lead.
- **L1 (`implementer`; `contract-reviewer`).** *Behaviour:* both halves. Inside an open window, `deadline` returns the
  window's close (the deadline spec's "late, window open" row, `:129`; the comment at `ranking.rs:170-173`), so the
  task stays in the order held to that close. Past a closed window, the task leaves `rank`'s list and Must do for the
  group (Quinn's ruling, F14); that half is new, and the comment does not describe it (F11). *Files:*
  `engine/src/ranking.rs` (`deadline`, `:174-176`), the caller in `engine/src/cli.rs` that hands `rank` each class's
  confirmed rule (F11: `rank` reads no class note today), `engine/src/surface.rs` (the group, left out when empty).
  `today.md` gains nothing (D9). It runs at `medium`, the map's level: none of `CLAUDE.md:142-143`'s tests holds,
  since `rank` writes no note here and the group hides nothing from the vault (D9); L1t and `contract-reviewer` are
  the check. `contract-reviewer` because it changes `rank`'s order and `surface.rs`. After T4e, T16 and v0.4.9.
- **U8** (§4) draws the group. Both buttons call commands that exist: Archive is `delete_note`, Still doing it is
  `set_fields` with `due` (§16 item 7, re-checked after T15 and A-1). `commands.rs` gains nothing.

**Must not break here:** `rank` never calls a model; `rank` reads only what a student confirmed; a misread rule can
move a task out of the order but never closes, archives or deletes it.

### H-24's second follow-up: grade share in the order (G0, G1)

**What exists.** `VISION.md:134-139`: "Grades may raise the priority of a slipping class's work a little, weighted by
each category's share of the grade and fading as the grade recovers; they never dominate the order". The
deadline-ordering spec left it out: weighting by grade share "needs confirmed syllabus weights and its own spec"
(`docs/specs/2026-10-24-deadline-ordering-formula.md:639-642`). The onboarding spec set aside one neighbour of it,
using weights to decide whether late work is "worth it", as later work (`:641-643`). No rule for "a little" has been
written or signed.

**So it is a design choice, and this plan does not make it.** It dispatches the note that does:
- **G0 (`planner`).** A one-page design note in `docs/specs/`: the rule, each decision with its reason, the tests.
  It must hold these, which are already decided: only weights the student confirmed (`rank` reads only what the student
  confirmed or `judge` wrote, ledger row 18); no model; the same input gives the same order; it raises a slipping class's work only "a little",
  weighted by each category's share, fading as the grade recovers, and it never dominates the order
  (`VISION.md:136-138`); a vault with no confirmed weights ranks byte-identically, so no frozen reference moves. Two
  points are **not** decided, and the note asks each with its recommendation; Quinn decides them when the note comes:
  - *May grade share move a task ahead of one with an earlier deadline?* `VISION.md` says "a little" and "never
    dominate"; it does not rule this out. *Recommend:* yes, but never so far that the earlier task could no longer be
    done by its own deadline; the note shows worked orders for this and for a tie-break-only rule, so the choice is
    between two concrete rules.
  - *Does it act only where W1 applies the weights (D6's all-or-nothing match)?* That rests on question 2, which is
    not answered. *Recommend:* yes, the same match as D6, so weights the class page says were not applied never act
    in the order either; if question 2's answer differs, the note follows it.
  One review, one re-review, then Quinn.
- **G1t (`test-writer`), G1 (`implementer`; `contract-reviewer`).** Built from the note, in `engine/src/ranking.rs`,
  after L1 and W1. At `medium`, as L1 and for its reason; the note's tests and `contract-reviewer` are the check.

**The tag does not wait for G1 (D10, question 5).** *Reason:* everything else in this release is specified and
signed; this one piece is not, and it changes the order every student sees. If G0 is signed before PR-2's review, G1
rides PR-2. If not, it lands as its own small PR on top, and the roadmap's row is met then.

## 9. Waves

Builders and reviewers are in §3, §4 and §8, with the model each runs on in the header's table. The rule for every
wave: the test is written and seen to fail before the code it checks; two builders never hold the same file; at most
four builds run at once on the laptop; anything `implementer`, `test-writer`, `console-ui`, `mechanical` or
`docs-keeper` changed is reviewed before a push.

| Wave | Tasks | Together or in order | Opens when |
|---|---|---|---|
| 0. Answers and spikes | Questions 1, 2, 3, 6 and 9 answered; S1, S3; G0 written; T0a drafted | independent of each other | now. Question 1 holds T1, T4dt and T4e. Questions 2 and 3 hold only W1 and U3. Question 9 holds only T5t, T5 and P3. S1 holds only T9 and U6. S3 holds only T10t to T10c |
| 1. PR-1's tests | P0; then T1, T4t, T4dt, T4ft, T5t, T15t, T16t, each a new file; T6a | all together after P0 (T5t after question 9) | the "before PR-1" lanes of §7 are on `main` |
| 2. Reading a file | T2a, then T2b beside T3, then T2c | in order | T1 red |
| 3. Class times | T4a, R1, T4b, then T4c beside T4d | in order | T4t red, T2c |
| 4. The contract commit | T4e, T4d'a, T4d'c, T4d'b, P2 | strictly in order | T4d; v0.4.6's `approvals.rs` hunk on `main` |
| 5. The rest of the engine, and the cloud | T4f, T4g and T5 together; then T15; then T16. Beside them: T6b, T7a, T7b | two lines side by side | T4e (T4g, T16), T2c and question 9 (T5), T6a (T6b) |
| 6. PR-1 closes | T14a, then P8 | in order | every PR-1 task green. **P8 waits for Quinn's word** |
| 7. PR-2's engine | T17t, T17, T17c, T16s; W1t, W1; L1t, L1 | one at a time in `surface.rs`: T17, T17c, T16s, W1, L1 | P8; v0.4.9 on `main`; questions 2 and 3 for W1 |
| 8. The app | T8a beside T8b; T9; T10t, T10a, T10b, T10c; P3 | T8a and T8b together, the rest in order | P8; S1 for T9; S3 for T10t; question 9 for P3 |
| 9. The pages | U1, U2, U3, U7 (one file, in order); U4; U5; U6; U8 | `class.js` in order; the other files beside it | each task's "Needs" |
| 10. Close | T14b, P9, then T13 (docs) beside P10 (the live proof); G1 if G0 is signed | in order | every PR-2 task green |

**What each wave leaves.** After wave 6, `main` can read a syllabus from the command line and file its cards, and no
student sees anything new, because nothing calls `syllabus-add` and the slot passes no `--syllabus`. After wave 10,
the journey in §11 works.

**Checkpoints for review** (each lands a report in `docs/reports/`): this plan's review and re-review; R1 (T4a);
`contract-reviewer` on T4e and on P2; T14a (PR-1, whole branch); `contract-reviewer` on each `surface.rs` diff; T14b
(PR-2, whole branch). T13 by `docs-keeper`: `docs/reference/engine-commands.md` (`syllabus-add`, `judge`'s two flags,
`rank`'s new step), `docs/reference/app.md` (the commands, the window, the counts recounted), `docs/surface/anatomy.md`
(the `syllabi` region, the weighted grade, the late group), `HANDOFF.md`, `cloud/supabase/README.md`.

## 10. Fidelity ledger

**The old ledger stands.** Rows `:2457-2534` of the old plan's §9 each tie a signed decision to a task id and a proof,
and the task ids are kept. This table gives every row that is new, changed or closed, and repeats the ones a reviewer
most needs in view. Where a row here and a row there disagree, this one is later.

| # | Source | Decision | Task | Test or proof |
|---|---|---|---|---|
| 1 | Roadmap `:1573-1575` | The engine half stands; the UI half is rewritten for the new pages | §3; §4's U1 to U8 | T14a and T14b read each task against this plan |
| 2 | Spec §4.4, Q6 | Registrar over syllabus over Google and named feeds; `syllabus:` its own tier; every pair keeps its order | T4a | T4t's order cases (never a number); R1 |
| 3 | Spec Q48 | Stop if a registrar test pins a tier number | P0, T4a | §12 stop 2 |
| 4 | Spec E5 | Syllabus series stay out of `instances_map` | T4a | T4t's "blocks time by `meets`" case |
| 5 | Spec §4.4, §4.5; v0.4.8 Q1 | A field the student set by hand is never proposed back over | T4a | T4t's parity cases, with the one added for a class edited in its Details |
| 6 | Spec §4.2 | At most 13,500 screened characters, in five bounded parts | T2b | T1's bound and clip cases |
| 7 | Spec Q8 | The original is backed up to the student's folder and never synced; `NOTE_FOLDERS` untouched | T2c, T8b, P2 | the backup pin (twelve folders); P2's `is_note_path` case |
| 8 | Spec Q14 | A real syllabus is never committed, never in a test, spec or report | S1, S3, T1, T7a, T7b | synthetic inputs only; T7a's refusals; T7b's clean working tree |
| 9 | Spec Q41 | The filer's 8 a day in order; 20 judge calls a day; no allowance | T4d, T6a | T4dt's order case; the caps test |
| 10 | `CLAUDE.md`; spec §16.8 | 15 new proposals a day, overflow snoozed, `defer_over_budget` untouched and first | T4d, T4d'a | T4dt group B's sum-of-15 cases |
| 11 | Spec Q25, Q34 | One grading card per class, carrying weights, scale and late rule | T4d, T4e, T16 | T4dt's grading cases; T16t |
| 12 | Quinn's Q-B ruling, 2026-10-19 | The grading fields are last-write-wins across desktops, with sync's warning and never a card: "making the student check their grades to confirm which is correct defeats the purpose of us showing them their grades" | T4e (both files, one commit), P2 | P2's last-write-wins cases; the red run without `sync.rs`'s lines; `contract-reviewer` PASS |
| 13 | Quinn's simplification, 2026-10-19 | G2, G5 to G10: one pending grading card a class, filed once per key, withdrawn when answered, replaced only on a new file, carrying only what differs | T4d, T4e, T4d'a, T4d'c, T4d'b, P2 | T4dt's ten cases; P2's cases (a) to (j) |
| 14 | Quinn's I-3 ruling, 2026-10-20 | G11: a pending card the current syllabus no longer supports is withdrawn quietly, nothing re-filed | T4d'c, T4d'b | T4dt cases 6, 7, 8, 10; P2 (f), (h), (i) |
| 15 | Spec Q20, Q46 | The exam card syncs and carries `where`, 80 characters | T4e | T4dt's synced-field reads |
| 16 | Old plan r6 I-1 | No task after T4e edits `approvals.rs` | §7's file order | T14a's contract check |
| 17 | `CLAUDE.md` | `LOCAL_CARD_KINDS` never sync; both tripwires untouched | all | both tripwires green and unedited |
| 18 | `CLAUDE.md`, decision 11 | `rank` never calls a model and reads only what the student confirmed or `judge` wrote | T4d, T4d'a, L1, G1 | T4dt and L1t run `rank` with no network; the filer reads only the state file |
| 19 | `CLAUDE.md` | Judge once: an agent never re-sets a field the student set | T4d, T4f, T16, L1 | T4dt's amend cases; T4ft's hand-set due; L1t's hand-set due |
| 20 | `CLAUDE.md` | Every note write through `write`, journal first; JSON through `ledger::dumps_value` | T2c, T4d, T4e, T4f | T1's byte case; T4dt's journal reads |
| 21 | `CLAUDE.md` | `judge` always exits 0; `surface` never writes | T5, T17 | T5t; T17t |
| 22 | Old plan Q-K (question 9) | A plain `judge` reads no syllabus; the slot passes `--syllabus` only under an accepted privacy version; the pass sits after enrichment and before events, at most 8 courses a run | T5, P3, T8a; T0a | question 9's answer recorded first; T5t's plain, no-folder, nine-course and order cases; P3's six; T8a's gate cases |
| 23 | Spec Q17 | The chain after an add takes `Scheduler.running` | T8a | T8a's slot-held cases |
| 24 | Cloud design, Amendment 2026-11-21d (6) | Step 1 runs only in the wizard's sign-in, right after the class list, never from the kept grades profile | T9, U6 (D11) | T9's test that nothing else calls it; U6's one call site |
| 25 | Roadmap constraint 7; rulings 8 and 11 | The school's syllabus host is built here and switched on per school, as data, in v0.4.14 | T10a to T10c (D13) | T10t: every school's host is `None`; U7: no control drawn without a host |
| 26 | Spec Q39 | One school's host only after the spike, the terms read and the page | leaves this plan | v0.4.14's step, with Quinn's word |
| 27 | Spec Q42 | No student-facing task merges before the page carries the spec's statements | not met; set aside for merges by the steer, put to Quinn for the tag (question 8); §15 item 1 | the page carries §6.1 items 2, 3 and 5 (`site/privacy.html:68`, `:118`, `:119`), not item 4 (spec `:965-971`) (F1) |
| 28 | Old plan Q-A; Quinn 2026-12-02 on B2's question 6 | The page stops saying "not in this version" in the syllabus's own page change | §15 | not built here (D3) |
| 29 | Roadmap `:617` over spec Q26 | Weighted "Needed on the rest" and category shares ship here; the class's figure, letter and basis do not change | W1, U3 | W1t, case (1) among them; question 2 and 3's answers recorded first |
| 30 | Roadmap `:1575-1577` over spec Q36 | Whether credits are recorded is decided here | §5; T4e and the tasks §5 lists | question 1's answer recorded first; T4e's pin (twelve or thirteen) |
| 31 | Quinn's Q6 ruling, 2026-10-23, over spec Q34; deadline spec `:129` | Inside an open late window the close is the task's deadline; past it the task leaves Today for "Late window closed"; three guards; a not-accepted rule closes at the due time | L1, U8 | L1t's nine cases, case 9 the deadline half |
| 32 | `VISION.md:134-139`; deadline spec Q9 | Grade share may raise a slipping class's work a little; needs its own note | G0, G1 | the note's tests |
| 33 | Roadmap constraint 6; `CLAUDE.md` rule 2 | No frozen reference regenerated; a new region is left out when empty | every engine task; T17, W1, L1 | the fixtures diff is empty; the surface oracle green and unedited |
| 34 | `CLAUDE.md` rule 1 | No single-user assumption; a vault made before this release needs no hand edit | D4, T10a | T1's no-folder case; every host `None` |
| 35 | v0.4.0 design `:92-94`, `:112-135` | Nothing shown as "coming"; each page draws its own markup | U1 to U8 | each page test; no edit to `index.html` |
| 36 | Old plan r10b M-3 | An item dated today reads as due today, never past | T17, U2 | T17t; U2's case |
| 37 | Money (old plan Q-J) | A new spend path needs Quinn's word | P8 | Quinn's answer in the ledger before the push |
| 38 | Steers of 2026-12-02 | Nothing waits on accounts or wording; the page is not touched | D3, D12, §15 | no diff under `site/` |
| 39 | Roadmap `:1583-1584` | The live proof | P10 | §11 |
| 40 | Old plan rows on L3, L4, L6, L7, #19 and the `console.js` queue | closed: that work is on `main`. The migration stamp rule and L8 are §16 item 5 | §1 | P0's re-read |
| 41 | Roadmap `:1582` (class-note frontmatter is why this is Contract); spec §4.7 `:797-799`, §16.3 `:1673-1675` | An approved grading card adds each field as one single-line, key-sorted flow mapping after the last frontmatter line of v0.4.6's note, and changes no other byte | T4e | `an_approved_grading_card_adds_one_line_per_field_to_a_v046_class_note`; `credits:` in it if question 1 is yes |
| 42 | D15; spec §5 "A second desktop" `:891-896` | What the class page shows as the student's own comes from the class note, on every desktop; the region stays what was read here | T17c, U1 | T17t's T17c cases; U1's second-desktop case |
| 43 | Spec §6.1 item 4; T12 | The page's missing item 4 is §15's, not built here | §15 item 1 | no diff under `site/` |
| 44 | Migrations `mail.sql:192-203` | T6a's migration only adds: the three six-word checks gain `syllabus`, the four device-only checks gain it, `judge_allowances.kind` does not | T6a | the moved `migrations_test.ts` cases; `judge_caps_test.ts` and `judge_pipeline_test.ts` |

## 11. The live proof (P10)

The roadmap's, word for word: "On a scratch vault: add a syllabus file; confirm an exam date, the weights and the
late rule from cards; the class page's rows fill; the grade needed changes with the weights." (`:1583-1584`)

Run by the main session, in a scratch profile, against staging, driven through the DOM. No subagent holds a session;
no synthetic keyboard or mouse input; screenshots by window handle only.

**The vault is made up from end to end.** `scripts\scratch-vault.ps1` is not used: it only copies an existing vault
(`-Source` is required, `:5-6`) and leaves out `grades/` and `commitments/` (`:10`). No copy of any real vault is used.
The main session builds the vault outside the repository: made-up classes in `courses/`, each with a made-up code and
term; made-up `grades/` notes, written by the engine's own `grades` command from a made-up capture bundle
(`engine/src/main.rs:147-157`), whose category names match the made-up syllabus's, so D6 applies the weights; step
7's past-due task; and a made-up syllabus file carrying the made-up class's code and term, so T2b's identity part
matches, kept outside the tree with the bundle. The app opens it with `--vault` (`app/src/main.rs:94`). How a hand-built vault gets its
`config/actor.yaml` and profile, or whether it must be made through setup first and then given these notes, is
`unverified` (§16 item 14). **The PR text and the checkpoint screenshots (§14) name no real class, grade or
schedule;** the figures the PR records at steps 1 and 6 are the made-up class's.

1. Open a class with gradebook scores and no syllabus. The Syllabus row offers "Add file"; the Grade row shows
   v0.4.3's points figures. Note "Needed on the rest".
2. Add the file. The row shows it being read, then read. Nothing on the class note has changed yet.
3. In Decisions: one exam card and one grading card for the class. The day's count of new proposals is still 15 or
   fewer.
4. Accept the exam. It is on the Calendar and in the class's Dates row as "on the calendar".
5. Approve the grading card. The Syllabus row shows the Late line (the weights show in Grade, step 6, and the scale
   in the letters, D14); the class note gained one line per field and nothing else; the journal shows the write as the
   approval, with the card's record first.
6. The Grade row now shows each category's weight, and "Needed on the rest" has changed from step 1's figure.
7. The scratch vault is built with one past-due task of that class whose due date a reader set, not the student (a
   due the student set is never hidden), far enough back to be past the confirmed late window. After the next `rank`
   it is out of Must do and in "Late window closed". "Still doing it" with a new date puts it back, and it stays.
8. Run a slot with the privacy gate not accepted (a scratch account state): the `judge` step carries no `--syllabus`
   and a newly added file stays pending. Accept, run again: it is read.
9. A second desktop of the same account (a second scratch profile): the exam and the class note's new fields arrive
   by sync; the original file and `state/syllabi/` do not.
10. Remove the scratch profile, vault, credentials and autostart.

The PR says what was run and what was seen at each step. The two things no proof here covers are said in the PR as
such: step 1 against a real school sign-in (needs S1 and Quinn at the machine), and the school's syllabus host (off
until v0.4.14).

## 12. Stop conditions

A builder that meets one of these stops and reports; it does not work around it.

1. Any diff under `engine/tests/fixtures/`, or one of the three `surface-today-*.json` references changing.
2. A registrar test that pins a tier number (spec Q48). The renumbering in T4a is then Quinn's and the
   `contract-reviewer`'s to look at before any test is edited.
3. An existing sync test or either tripwire needing an edit to pass.
4. A task other than T4e or P2 needing to edit a contract-list file, the list as the lanes ahead leave it (v0.4.4 adds
   `engine/src/credstore.rs` and `engine/tests/site_table.rs`, its plan `:75`; v0.4.7 adds `engine/src/links.rs` and
   `engine/tests/task_links.rs`, its plan `:36-37`). T4e needing a second commit to `approvals.rs` after it has merged.
5. A syllabus card that would take a day past 15 new proposals, in any test.
6. `rank` reaching the network or a model, or reading `state/syllabi/` for anything but the filer's inputs.
7. A task's source change passing about 120 lines, tests excluded. The main session splits it (old plan, `:851-853`).
8. A PDF crate that needs OpenSSL, pulls `tauri`, or does not build on the toolchain in `docs/reference/toolchain.md`.
9. A real syllabus, a real class, a real grade or a real person's name appearing in the working tree, a PR's text or a
   checkpoint screenshot.
10. S1 or S3 showing the read is not possible as designed. Then that source ships off and the PR says so; the file
    source does not wait for it.
11. W1 or U3 started before questions 2 and 3 are answered; any task carrying `credits` started before question 1;
    T5t, T5 or P3 started before question 9.
12. A lane ahead (§7) changing a file in a way this plan did not expect. `integrator` reports the hunk before
    rebasing over it.

## 13. What must not break

The roadmap's three (`:1585-1586`):
- "Approvals stay capped at 15 new proposals a day, overflow snoozed."
- "An agent never re-sets a field the student set."
- "Judgment stays in `judge`, and `rank` reads only what it wrote."

And from `CLAUDE.md` and the spec, each with the place this plan could break it:
- Every vault write goes through `write`, journal first; no note is parsed and re-dumped (T4e, T4f, the cards).
- `coursework`, `coursework-discover`, `judge` and `sync` always exit 0 (T5: a capped, unsigned or offline syllabus
  pass is a named line).
- `surface` never writes (T17, W1, L1).
- Commitment proposals, local card kinds and `state/calendar-series.json` never leave the device (T4a; P2).
- The original syllabus and `state/syllabi/` never sync; only a confirmed note does (P2).
- Portal credentials never leave the device; the sign-in windows' data is wiped as the existing windows' is (T9,
  T10b, T10c).
- A slot is still `sync → coursework → grades → ingest → judge → rank`; the syllabus pass is inside `judge` (P3).
- The eight frozen references and the three surface references (stop 1).
- 0 warnings; tests never leave the machine; LF everywhere, `.ps1` files CRLF; no OpenSSL.
- What a student with no syllabus sees is unchanged everywhere: the same order, the same grade, the same pages.

## 14. What waits for Quinn's word, and the checkpoints

**Waits for Quinn's word.** Nothing below is done on a review alone.
1. **P8, PR-1's merge and its staging push.** It adds a judge kind, which is a new way to spend on the model
   provider. *Money.*
2. **Any production step:** the migration and the functions on production, and the tag `v0.4.12`. *Production, a
   release.* Releases are CI-only, on the tag.
3. **The answers to §17's questions,** above all 1 (it changes a signed answer in the spec), 5, 8 and 9.
4. **T0a (`docs-keeper`; `reviewer`): the spec amendment.** The old plan put this block in its T0, or in a one-commit
   docs follow-up if T0 had landed (old plan `:764-771`); T0 is done (F1), so it is this task. One dated block at the
   top of the spec, in the form of its "Amendment 2026-10-18" block, with each place edited in place, re-found by
   quoted text:
   - Q-K's nine places (old plan `:679-699`), if question 9 is yes;
   - place 10's twelve changes, from Quinn's rulings of 2026-10-19 (Q-B, the simplification) and 2026-10-20 (I-3,
     G10), which need no new answer (old plan `:700-763`), among them `past` joining §5's item codes (spec `:880`),
     which this plan builds as six;
   - Q36, if question 1 is yes;
   - that Q26 and Q34 were overtaken by later rulings (F13, F14), and L1's reading of guard 2 (a not-accepted rule
     closes at the due time, §8);
   - D16's three keys in the `syllabi` region.
   It lands as a docs PR before T14a, so v0.4.14's and v0.4.15's planners read a spec that matches the code. *Signed
   text:* Quinn signs it. As with Drafts A and C under the steer, the signature may wait for the pre-pilot pass (§15
   item 8), and no build task waits for it; the Q-K places wait only for question 9's answer.
5. **Everything in §15.** *Signed and published text.*
6. **S1 and S3,** which need Quinn's sign-ins at the machine.
7. **No `CLAUDE.md` change is made by this plan.** Two lines there will be stale after it merges: the engine
   invariants' list of agent actors gains `agent:knowlu.syllabus`, and the command contracts gain `syllabus-add`.
   `docs-keeper` drafts both for Quinn; neither is applied without their word. *A rule.*

**Merges without asking,** on green CI and a passing review: PR-2, G1's PR, and docs.

**Checkpoints where Quinn is shown something:** the answers (wave 0); R1's report; `contract-reviewer`'s report on
T4e; T14a before P8; the weighted Grade row and the six-row class page as screenshots before T14b; the live proof.

## 15. Before the pilot

Nothing here blocks a build, a merge or a task in this plan. All of it is settled in the one pre-pilot pass.

1. **The privacy page says Knowlu does not read syllabi "in this version".** `site/privacy.html:68` carries the
   parenthesis "(Knowlu does not read syllabi in this version; the app will say when it does.)", and
   `engine/tests/site.rs:343-355` pins it together with the page's own rule that reading syllabi "is never a smaller
   change" (`privacy.html:235`). Once PR-2 merges, a build from `main` reads syllabi and that sentence is untrue for
   it. **The page also lacks spec §6.1's item 4** (what is kept with the account once approved, and what a pending
   suggestion carries, spec `:965-971`), which applies to this release (`:977-979`) and which spec Q42 made a merge
   gate (F1). The change is the old plan's P1, with item 4 added: the page, `PRIVACY_VERSION`
   (`app/src/account.rs:25`), the in-app list of what changed, and the pins, in one commit by `contract-engineer`,
   reviewed by `contract-reviewer`, read by Quinn. Quinn
   has ruled it comes as the syllabus's own page change
   (`docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md:27-28`;
   `docs/specs/2026-12-01-v042-privacy-bump-b2-design.md:495-502`). **It must land before any pilot student
   installs.** Because the gate is built (D3), every account is asked to accept the new page before its next syllabus
   read.
2. **"The app will say when it does."** The page promises it. The in-app notice is the gate's panel entry, part of
   the same commit as item 1.
3. **Credits,** if question 1 is yes: the page's list of what is read from a syllabus gains one item.
4. **The late window:** whether the page or the terms should say that Knowlu may move work out of Today under a rule
   the student confirmed. A lawyer's-packet question, not a build one.
5. **The school's syllabus host:** the vendor's terms stay on record for the lawyer's packet (roadmap `:1639-1640`).
   Nothing is switched on here.
6. **Every new string.** Draft wording ships (D12). The list for the wording pass: the Syllabus row's states and
   outcome lines (spec §8's table, `:1018-1089`); the Dates row's lines (the five codes, "on the calendar", the
   waiting count, Q22's notice); "weights not applied" and its reasons;
   "Needed on the rest" with weights; the exam card and the grading card; the first-day sheet's "Your syllabi"
   section and its changed uncovered-class line; the wizard's outcome line; the ask card's offer; "Late window
   closed", "Archive", "Still doing it" and its one question; the slot's skipped-syllabus line; the two waiting
   outcomes in T8a.
7. **The real-seed eval,** if question 7 leaves it for later: run it and confirm the pinned model before the pilot.
8. **T0a's signature,** if Quinn has not signed the spec amendment sooner (§14 item 4).

## 16. Not verified

Each with the check that settles it. The reviewer should start at item 1.

1. **The old plan's engine and cloud briefs (`:922-2126`) were not read** for this re-cut (the file is too large for
   one read; the header, facts, questions, conflict map, task table, app and page briefs, checkpoints and ledger
   were). §3's "Holds" lines come from the task table, the spec and the ledger. *Check:* read each brief by heading
   against its §3 entry before that task is dispatched; P0 does this for wave 1.
2. **Settled.** No test pins a tier number: in `commitments.rs` the word appears only in `Source`, its rows and
   `precedence` (`:1499-1539`), and nothing under `engine/tests/` reads `Source`, a private struct (F2).
3. Whether an S1 or S3 note exists off `main`. `HANDOFF.md` says nothing about the syllabus spikes: its one "S1-S3"
   line (`:476-478`, "T18 needs Quinn: the sign-ins at the machine (S1-S3)") is the email-forwarding lane's T18.
   *Check:* ask the main session; look under `.superpowers/`.
4. What the spec's identity part compared a syllabus's term against on 2026-10-19, and whether v0.4.6's `term:` is
   the right source now. *Check:* spec §4.2 beside v0.4.6's plan `:209-218`. P0.
5. Whether the old plan's migration stamp rule (M1 to M8) and its L8 dependency still apply, and whether a lane now
   building adds a migration ahead of T6a; and whether `promote_rules` and `backfill_correction_judgments` must be
   re-issued to pass over `syllabus` (T6a). *Check:* `cloud/supabase/README.md`, each open plan, and the two functions'
   last definitions in `cloud/supabase/migrations/`. P0, then T6a's first step.
6. Whether `approvals::amendment_is_stale`, which the old plan's G6 names, exists under that name (not found by
   search). `engine/src/eventaccept.rs`'s limit on `where` was not opened. *Check:* T4e's first step.
7. **Settled for today's code; re-checked after v0.4.3's T15 and v0.4.8's A-1.** Must do is `pages/home.js` ("Do
   today", `S.must_do.groups`, `:7`, `:228`, `:246`) and the list is `pages/tasks.js` (`S.list.rows`, `:3`). Archive
   is `delete_note` (`app/src/commands.rs:333-335`, `:542`), the drawer's Archive (`carried/details.js:167`, `:465`);
   setting a due is `set_fields`, which allows `due` (`commands.rs:149`) and writes through `write::write_literals`
   with `console_ctx` (`:213-233`). U8 adds no command. Both lanes edit `set_fields_inner` before U8: T15 adds a
   `status` check (`docs/plans/2026-12-01-v043-t04-end-this-class-plan.md:26-37`) and A-1 adds literal routes for
   `meets` and `where` (`docs/plans/2026-12-02-v048-calendar-own-things-plan.md:541-543`). By their plans neither
   touches a task's `due`: T15's check is for `status` on a note in `courses/`, and other notes "behave exactly as
   today" (T-04 plan `:35`). *Check:* U8 reads `set_fields_inner` as merged, and its added case ("Still doing it" on a
   task of an archived class) passes; if it is refused, U8 stops and reports (stop 12).
8. What v0.4.9 changes in `surface.rs` and `ranking.rs`. It has no spec or plan on `main`. *Check:* its plan, when
   written; L1 and T17 rebase over it.
9. **Settled: neither is answered.** The review's search found no answer to the old plan's Q-K or to its
   expired-history option in `HANDOFF.md`, the cloud design or `docs/notes/`. Both are asked plainly: questions 9 and
   6.
10. The shape of v0.4.3's `reach` and `categories` as merged. The spec is read (`:82-124`); the code is not on `main`.
    *Check:* `engine/src/grades.rs` after v0.4.3's T3 merges, before W1t.
11. **Settled.** The v0.4.0 mockup was read (header; F16), and D14 takes it as the design. What remains open is where
    v0.4.4's T9a puts the Sources row once merged (D14, departure 6). *Check:* U1 reads `class.js` as merged.
12. Whether a privacy gate that is not accepted can be staged on a scratch account for the live proof's step 8.
    *Check:* the main session, on staging; if not, P3's tests are the proof and the PR says so.
13. `HANDOFF.md` was read to `:305` and searched after that.
14. How P10's made-up vault is made (§11): whether a vault built by hand outside the repository, with its own
    `config/actor.yaml` (`student`) and profile, opens in a scratch profile with `--vault`, or whether it must be made
    through setup on staging first and then given the made-up classes, grades and task. *Check:* the main session,
    before P10. Either way nothing real enters it.

## 17. Questions that are Quinn's

Each with one recommendation. None re-asks a ruling; where a ruling exists it is named.

1. **Should the syllabus read record each class's credits now?** *Recommend: yes.* One optional number, found by a
   rule on your computer, never by the model, so nothing more is sent; proposed on the grading card and written to the
   class note only when the student approves. Every file it touches is already open here, and adding it later is a
   second contract change for v0.4.18 (§5). It changes the spec's Q36, so it needs your signature on the dated
   amendment (T0a).
2. **What may the confirmed weights change in this release?** *Recommend: "Needed on the rest" and each category's
   share, the two pieces the roadmap names, and only when every scored gradebook category matches a syllabus category
   by name and the weights add to 100; otherwise keep v0.4.3's points figures and say why in one line. The class's
   grade itself stays the school's, or points, until v0.4.18's design* (D6, F13). No matching screen in this release.
3. **What should "Needed on the rest" mean once weights are in?** *Recommend: one average needed across everything
   not yet scored, each category counted at its weight, for the same target letters as today* (D7).
4. **The class page: may these departures from the v0.4.0 mockup, and these additions to it, ship?** The page is built to the mockup you have
   seen (F16): Dates under Due, Syllabus under Meets, each category's weight beside it in Grade, and "Add file" on the
   Syllabus row (also on the first-day sheet and the ask card, not in Settings, D5). The departures (D14): (1) no
   Instructor section, so office hours stay in Meets; (2) no page buttons, no document viewer and so no Open; (3) no
   Dropped line; (4) no "Add syllabus" under "Needed on the rest"; (5) no place of its own for the scale; (6) Sources
   stays where v0.4.4 puts it, "beside Grade", if that is not under Syllabus; (7) the first-day sheet offers a file
   only, with paste on the class page and typed times on the ask card, so the sheet keeps its "nothing typed" rule.
   Some things are added that the mockup does not draw. The Syllabus row gains quiet lines: reading, could not read,
   waiting in Decisions, a held school copy, and credits if question 1 is yes; and a syllabus's policies and their
   quotes open in the right panel (on this computer only). The Dates row shows three kinds of syllabus date as rows:
   one proposed later, one where the school system gives another date (both dates, and the notice that Knowlu uses
   the school's), and one due today. It counts the rest in one line (dates already in Knowlu, dates with no day, past
   dates) and adds one "N waiting in Decisions" line. A date already in Knowlu is never its own row, because Due or
   Decisions already shows it. *Recommend: yes to all seven departures and to these additions.* You see screenshots
   before the whole-branch review.
5. **Grade share in the order (H-24's second follow-up).** It has no written rule yet. *Recommend: a one-page note
   first (G0), and the v0.4.12 tag does not wait for it.* If the note is signed in time it ships in this release;
   if not, right after (§8). The note brings you two open points, each with its recommendation: whether grade share
   may move a task ahead of one due earlier (recommend yes, but never so far that the earlier one could no longer be
   done in time), and whether it acts only where the class page applies the weights (recommend yes, the same rule as
   question 2).
6. **A syllabus item whose card expired unanswered: may it be proposed again?** The old plan's default is no: the
   item's key stays blocked. The alternative, that it unblocks under the item-card twin's day rule, would be a
   thirteenth change to the spec's place 10 (old plan `:11-14`). *Recommend: keep the default.*
7. **The eval on real syllabi.** It needs syllabi whose owners agreed and that are not public, kept off the repo.
   *Recommend: run it with whatever consented syllabi are on hand before P8; if there are none, merge on the
   made-up set and run the real one before the pilot* (§15 item 7).
8. **May v0.4.12 be tagged before the privacy page changes?** Merging is not the question: your steer covers it, and
   PR-2 merges on review. On the page, you answered B2's question 6, which read "the syllabus release must move the
   version ... The syllabus release brings its own bump" (`docs/specs/2026-12-01-v042-privacy-bump-b2-design.md:497-503`):
   Quinn, 2026-12-02: "Yes, with its own release (Recommended)"
   (`docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md:27-28`). **Tagging before the page change reverses that
   answer.** The tagged release would read syllabi while the page says Knowlu does not "in this version"
   (`site/privacy.html:68`) and that reading syllabi is "never a smaller change" (`:235`; both pinned,
   `engine/tests/site.rs:343-355`), and while the page lacks the spec's item 4, what a syllabus card keeps with the
   account, which the spec's Q42 made a merge gate (F1). The privacy gate does not catch it: an account that accepted
   version 2026-11-21 reads `Accepted`, so its slots read syllabi (D3). *Recommend: tag before the page change only
   if no one but you can hold a production account until the pilot; otherwise the tag waits for the page change
   (§15 item 1).* Who can hold one today is yours to say.
9. **May the syllabus pass run only when asked (the old plan's Q-K)?** The signed spec has a plain `judge` in every
   slot run the pass (spec §4.3, `:443-446`). The old plan recommended failing closed: the pass runs only under
   `judge --syllabus` or `judge --only syllabus`, and the slot passes `--syllabus` only when the account's privacy gate
   is `Accepted` (old plan `:667-676`; T5, P3, T8a). It changes nine places in the signed spec, which T0a writes into
   one dated block. No answer is on record (§16 item 9). *Recommend: yes.* A plain `judge` then never reads or sends a
   syllabus, so nothing leaves the computer before the account has accepted the page that covers it. This holds T5t,
   T5 and P3. **If no:** T5 builds the pass inside a plain `judge`, where the spec signs it (§4.3, `:443-446`), with
   `--only syllabus`, the spec's own scoped run, for T8a's chain, and no `--syllabus` flag; T5t's plain-`judge` cases
   turn around (a plain `judge` reads pending syllabi). P3 is not built: the slot's existing skip of the whole `judge`
   on a definite `Older` (`app/src/scheduler.rs:978-979`) is the only gate, so an account whose check failed has its
   syllabi read, the risk Q-K named; T8a's chain skips under `Older` only, as the slot does. Q-K's nine places then
   leave T0a, and ledger row 22 reads the spec's text.
10. **Fable this week.** Your request, relayed with this plan's dispatch: "Use more fable for the rest of this week; I
    have a fable reset I want to use". Does it cover dispatched agents, or the main session only? `CLAUDE.md:155`
    makes Fable for any delegated agent your call. *Recommend: yes, through Sunday 2026-12-06, for any `planner` or
    `debugger` dispatch, the grade-share note (G0) and, if they start this week, the contract pieces T4e, P2 and T4a
    with its review R1; recorded in `HANDOFF.md` §1.* Until you answer, every dispatch uses the standing map.
    **Answered 2026-12-03: no.** Quinn: "i used my fable reset now, so no need to use it excessively anymore".
    Every dispatch uses the standing map, and nothing delegated runs on Fable.

## 18. What round 1 changed

One line per finding of `docs/reports/2026-12-02-v0412-syllabus-recut-review.md` (I, M) and of the round's fact-check
(FC). None was found wrong about the code.

- **I1.** T5 now puts the pass after the enrichment batch (`enrich.rs:400`) and before the events pass (`:415-427`),
  at most 8 courses a run on the same budget, with two new T5t cases; ledger row 22.
- **I2.** T6a names `<stamp>_judge_syllabus.sql`, says it only adds, lists all eight checks with their new words
  (three gain `syllabus` on six words, four on three; `judge_allowances.kind` stays), and names the moved cases.
- **I3.** New task T17c puts the confirmed `grade_weights`, `grade_scale`, `late_policy` (and `credits`) on
  `CourseEntry`, skipped when absent; U1 draws only from it and the region; D16 adds `file` and `added` to the region.
- **I4.** U2 carries the region's five codes, takes accepted exams from `your_week.commitments` and pending cards
  from `decisions.cards` (a count, since `Card` has no item date), and no longer names C15b.
- **I5.** Question 4 now asks only the mockup's seven departures; U1 and U2 follow the mockup; §16 item 11 settled.
- **I6.** W1 now says the figure, letter and basis do not change, with a test case for it; question 2 reworded.
- **I7.** §5 corrects "sends nothing more": credits are read by a rule on the device (T2b), never the model; T6b and
  T7a drop out; the hash, G7, G10 and validity are stated.
- **I8.** T4a, T4f and T10b are `implementer` at `high` with reasons against `CLAUDE.md:142-143`; L1 and G1 run at
  `medium`; T15t and T16t are `test-writer`'s; the header's map says which tasks run at `high`.
- **I9.** §7's table and file list are completed from the four plans' tables; "a current class" is
  `classes::current_slugs`.
- **I10.** Q-K is its own question 9 (recommend yes); T0a (`docs-keeper`) writes the amendment block (§14 item 4).
- **I11.** Question 8 quotes Quinn's B2 answer verbatim, says the tag would reverse it, and asks who can hold a
  production account.
- **I12.** L1t gains example (a) as case 9 and an hour-past-due not-accepted case; guard 2 closes a not-accepted
  window at the due time.
- **I13.** T4e gains the named note-bytes case on v0.4.6's note, `credits:` form fixed; ledger row 41.
- **M1.** The fourth steer stays marked as a reading; question 10 asks it plainly.
- **M2.** Already applied before this round (T2c names all three backup pins); checked, unchanged.
- **M3.** §16 items 2, 7 and 11 are settled; U8 names its files and the two existing commands.
- **M4.** §4 gains "PR-2's close" (T14b, P9, T13, P10); T8b, T9, T10t to T10c and P3 name their files; T9 names the
  shell list only.
- **M5.** Question 6 is asked plainly; §16 item 9 says neither answer exists.
- **FC header.** This section now exists.
- **FC "ten questions".** §17 now has ten: question 9 (Q-K) and question 10 (Fable) were added.
- **FC T5 "after the existing passes".** As I1.
- **FC W1 "weighted basis".** As I6.
- **FC §16 item 3.** It now says `HANDOFF.md:476-478` is the email lane's T18, not the syllabus spikes.
- **FC F1 and ledger row 27.** F1 says the page lacks item 4 and Q42 is not met; row 27 says so; row 43 and §15
  item 1 carry it; question 8 puts it to Quinn.
- **FC §7 order list.** As I9, with every lane edit the fact-check named; F4 says its lines move.
- **FC U2 and C15b.** As I4; §7's v0.4.6 row no longer names U2.
- **FC F17 "no date field".** F17 now names `Card`'s three date fields and what it lacks.
- **FC T4ft "skips turned-in work".** T4ft now describes `imported-done` on a first ingest and `mark_gradebook_done`
  on every ingest, and its case uses the latter.
- **FC D1 "ten review rounds".** Thirteen rounds, twelve reviews and one ruling (old plan `:2541-2781`).
- **FC U5 and `ui_week.rs:100`.** U5 keeps the "nothing typed" pin: file pick only, paste on U1, typed times by spec
  Q27's fallback (b); question 4's departure 7.
- **FC T6a's cloud tests.** `judge_caps_test.ts:11`, `:24-25` and `judge_pipeline_test.ts:423-425` are named.
- **FC F11 and the ranking comment.** F11 and L1 quote what the comment says the close does and say L1 adds the
  other half.
- **FC guard 2 against §16.3.** §8 states the conflict and the reading; T0a records it.
- **FC v0.4.4's Sources row.** D14 says T9a puts it "beside Grade" and U1 does not move it; departure 6.
- **FC the mockup outside the worktree.** D14 says the main session quotes the needed functions in each dispatch and
  nothing from `.superpowers/` is committed.

## 19. What round 2 changed

One line per finding of `docs/reports/2026-12-02-v0412-syllabus-recut-rereview.md` (PASS with fixes). **Round 2 was
the last review.** There is no third round; what is still open is §17's questions for Quinn.

- **I-a.** §11 builds P10's vault from made-up classes, made-up `grades/` notes and a made-up syllabus outside the
  repository, not with `scratch-vault.ps1`; the PR text and checkpoint screenshots name no real class, grade or
  schedule; stop 9 covers the PR and the screenshots; §16 item 14 is how the vault is made.
- **M-a.** T17c skips `credits` unless it is a bare number in T4e's form, and gains a case for it.
- **M-b.** Question 4 and D14 list U1's policies panel, U2's rows, its count line and its waiting line; a `duplicate`
  is never a row in Dates, only counted (spec `:1050`); T14b checks departures and additions.
- **M-c.** G0's "already decided" list drops the earlier-deadline limit and the W1-only limit; both are now G0's open
  points with recommendations, and question 5 names them.
- **M-d.** T4a and T4f run at `medium`; T9 and T10b stay at `high` for the signed-in school session; the header's map
  says so; this plan's re-review is dropped from question 10 and from the header's list.
- **M-e.** T6a adds `syllabus` to the model-pin tests' kind lists, moves `:2049`'s total, adds a pin case, and states
  that a syllabus judgment takes no telemetry label.
- **M-f.** Question 9 says what T5, T5t, T8a and P3 do on a no, and that Q-K's places then leave T0a.
- **M-g.** §16 item 7 is re-checked after T15 and A-1, with one U8 case (their plans do not touch a task's `due`, so
  the refusal the finding foresees should not occur); T4f does not edit `links.rs` and gets the link from v0.4.7's
  backfill; stop 4 names the four files the lanes ahead add to the contract list.
