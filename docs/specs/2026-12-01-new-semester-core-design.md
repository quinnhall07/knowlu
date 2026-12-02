# v0.4.6: a new semester, the core (design spec)

**Status, 2026-12-02.** Draft D signed as worded; §5's eight questions answered as recommended; no decision changed.

2026-12-01. Round 1: `docs/reports/2026-12-01-v046-review.md`. Re-review: `docs/reports/2026-12-01-v046-re-review.md`,
verdict FAIL (one Important, N1). Open items applied as worded after the re-review; not reviewed again.

**Status.** Draft r2, 2026-12-01, after review r1 (`docs/reports/2026-12-01-v046-review.md`) and a code fact-check, with
the re-review's open items applied (the line above; each is marked "re-review" where it lands). The last section says
what each round-1 finding changed. This is the spec only; the plan, with its fidelity ledger, follows the review
(roadmap `:1343-1345`).

**Size: Contract.** It adds two class-note fields (D2), a slug rule (D3), and rules that change notes a vault already
holds (D4, D6). Every such change goes through `write`, journal first, one line at a time (roadmap `:1375-1376`).

**What governs it.** The roadmap's 5.12 (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:1316-1385`) and its v0.4.6 row
(`:611`). The cloud design (`docs/specs/2026-09-09-knowlu-cloud-design.md`) wins over anything older. This spec cites
the roadmap and does not restate it.

**Code citations.** This branch was cut from `d550ea45`, and code is cited there, as read in this worktree
(`v046-spec`). `origin/main` has since moved to `bf0e0ffb` (v0.4.2's PRs #97, #99, #100 and #101). Where those PRs moved
a line this spec cites (`engine/src/surface.rs`, `app/tests/ui_shell.rs`), the citation is `bf0e0ffb`'s and says so;
those lines were read in worktree `v042-done`, which carries them. The lines cited in `app/src/main.rs` and
`app/tests/ui_sources_mail.rs`, which those PRs also changed, read the same at both commits. A citation into another
worktree names it. Anything not read is marked `unverified`, with the check that settles it (§4).

## 0. What this rests on

**Draft D is unsigned.** So this spec rests on Quinn's rulings 13, 17, 18 and 38 as recorded in the roadmap session's run
ledger. That is a private file: `.superpowers/sdd/2026-11-21-v04x-roadmap/progress.md`. Rows are by time (UTC) and
round, and the numbers are the roadmap's (`:85`, `:94-101`, `:173-177`).

Signed, 2026-12-02: Quinn signed Draft D ("I sign Draft D as worded"), with `ends:` in D2, and "from v0.4.6 on" and the
per-class card in D3.

| # | Ledger row | Quinn's words | The controller's record (not Quinn's words) |
|---|---|---|---|
| 13 | 08:14, round 3, item (2) | "That also just reminded me; we need to for starting a new semester. How that will behave within the app, etc." | new scope: new-semester behaviour |
| 17 | 08:44, round 4, item (2) | "Yes, before spring starts (Recommended)" | "ships right after sites wave 1, ahead of the Calendar's editing releases; no start week given." |
| 18 | 08:44, round 4, item (3) | "Approve all five (Recommended)" | "suggest-and-confirm detection from the classes' own end dates; reuse onboarding's source steps in the app, never a new vault; classes stay in courses/ marked ended, leftovers on one review card, grades read as final; a term field on class notes (Contract) with a term suffix on a retake; the status word is archived." |
| 38 | 09:29, round 11, item (1) | "Let's just try to get it done as soon as possible. Treat January 11th as the deadline, but I think we can push for the end of Thanksgiving Break, honestly" | The roadmap reads it as "the week of January 11" (`:175-177`). Draft D's Q1 asks whether it is the day. |

Ruling 18's five parts are the term inventory's five recommendations (private, beside the ledger: `term-rollover.md`,
"Questions for Quinn", 1-5). One older ruling is kept, not re-ruled. The email spec records it inside an amendment marker
dated 2026-10-02 and attributed to Quinn: "No term-start logic and no school's dates in code."
(`docs/specs/2026-09-30-email-forwarding-design.md:2093`; Draft D's U1). It is a recorded ruling, not Quinn's words
quoted.

**The drafts this spec relies on.** Each was read before any decision that touches it.
- **Draft D**, r3, unsigned (worktree `draft-d`, `docs/specs/2026-12-01-amendment-draft-d-new-semester.md`).
  - D1: the word `archived`.
  - D2: `term:` on every class note Knowlu makes from v0.4.6 on, a suffix only when the slug is taken, and `ends:` on a
    note made from the school's list.
  - D3: suggest and confirm, the leftovers offered on a review card from v0.4.6 on however the class was ended (one card
    at a time, its *Why*), and grades read as final.
  - D4: one vault, and onboarding's steps again.
  - D5: the deadline. S1: lifting the syllabus spec's choice 11(a).
  - U1, U5 and U6, and its §5, the list of what it leaves to this spec.
  - Signed, 2026-12-02: signed by Quinn as worded (§0).
- **The v0.4.3 note**, draft r2 (worktree `v043-note`, `docs/specs/2026-12-01-v043-shown-design.md:8`).
  - D8: a class keeps the colour of its first `create` record.
  - D9: T-04 is Contract.
  - Its task table, which says which files it edits.
- **The T-04 plan**, draft r2 (same worktree, `docs/plans/2026-12-01-v043-t04-end-this-class-plan.md:3`).
  - `CourseEntry.id`, and `check_course_status`.
  - The bytes `status: archived`, unquoted.
  - What it leaves to the core (`:57-69`): the tasks, the meetings, `judge`, the mail service's match, and `term:`.
- **The v0.4.4 spec** (worktree `v044-spec`, `docs/specs/2026-12-01-sources-in-the-console-design.md`).
  - D1: the site table. D4.5: mapping cards as today. D4.6 and §8 Q4: the school feed moves here, and a personal
    calendar link to v0.4.8 (Q3).
  - D5: the sign-in heads-up. §6: the files that force an order. Its task table (`:1244-1259`).

**Stop condition.** If Quinn signs Draft D with different words, every decision below that cites the changed sentence is
reopened before the plan is written.
- A sentence that Draft D adds for `ends:` (Q2) is an addition, not a change. Signed with the meaning Q2 gives it, it
  reopens nothing. Worded by Quinn to a different effect, it reopens only the decisions that cite it: D1.1 (a), D2.4 to
  D2.6, and D10's `ends`.

Signed, 2026-12-02: Draft D was signed as worded, with `ends:` in D2, so this stop condition reopens nothing.

## 1. What a student sees

1. A class passes its own end date, and nothing of theirs in it is still due. One card, "These classes have ended",
   names each such class with its date. They approve it. The classes move under Not current, and their meetings stop
   blocking the week. A class that ends later, such as a year-long course, gets its own card when it does.
2. At the next update, one card lists last term's leftover tasks. They open it, untick any they still owe, and clear the
   rest.
3. On Classes, **Add this term's classes** signs them in to their school in the same window setup used, or takes typed
   codes. It ticks the classes that are over, lists the new ones, and saves. Nothing the school lists is typed again.
4. After that, the school feed's items land on the new classes, including items that arrived before the class did. A new
   class's past items do not flood the list.
   - A homework site's new book comes in as a mapping card that names the new class.
   - Grades for the new classes arrive.
   - A "when does it meet" card comes for each new class.
5. A class taken again gets its own note, `cs-100-2027-01`. The old `cs-100` keeps its tasks and grades, read as final.

**Not in v0.4.6.** These are v0.4.15's (roadmap 5.21, `:1650-1660`): writing final marks (T-11's second half), the
registrar at a new term (T-14), syllabi (T-16), and sign-ins that lapsed over the break (T-17). The past-terms page and a
GPA are v0.4.18's (`:623`).

## 2. Decisions

Each decision gives its reason and the ruling it rests on. "Current class" means a `courses/` note whose `status:` is
absent or `active`, the rule `active_courses` already uses (`engine/src/commitments.rs:852-883`). "Ended class" means
one whose `status:` is `archived` (Draft D, D1).

### D1. Each class ends on its own dates (T-01)

*Rests on* ruling 18 ("suggest-and-confirm detection from the classes' own end dates"), Draft D's D3, and the 2026-10-02
ruling (U1).

**D1.1 A class's end date.** A class note's end date is the later of two dates:
- (a) its own `ends:` field (D2.4): the school system's end for that course, kept when the note was made from the
  school's list;
- (b) the latest `until:` among the confirmed `class` and `lab` commitments that belong to it and carry one.
  - The field is `Commitment.until` (`commitments.rs:93`, read at `:349`).
  - It comes from a calendar series' end, from the registrar (`engine/src/registrar.rs:424-465`), or from a hand edit.
  - A meeting with no `until:` adds nothing.

A class with neither date is **undated**.
- *Why the later date:* a series ends at the last meeting, and a school's course end usually falls after finals. Taking
  the later of the two means Knowlu never proposes early.

**Which meetings belong to a class.** One function, `term::meetings_of`, decides it for D1.1, D4.4, D4.6 and D4.7 (review
M11). A confirmed `class` or `lab` commitment belongs to a class note when the course it names is either:
- that note's own slug (D3.5 (a)); or
- a code that note claims, and that no other class note, current or ended, claims.

The course a meeting names is its `course:`, or, with none, the code leading its title (the Q2-c rule,
`commitments.rs:904-922`). "The codes a note claims" are the ones `code_table` takes from its `code`, `title` and `name`
fields and its slug (`:754-765`).
- *Why "no other class note":* after a retake, the code table sends a shared code to the current class (D3.5 (b)).
  Without this clause, last term's meeting written `CS 100` would date the new class with last term's end, and the new
  class would be listed as ended in its first week.

**An ended class's end bound** (used by D5.3's last step and D6.2, review I1). It is the class's end date. For an ended
class that is undated, it is the vault-local day its `status: archived` was last written, read from the journal
(`Journal::records_for`, `engine/src/journal.rs:378-387`). With neither, the class has no bound.

**D1.2 Where each kind of class gets its date.**

| How the class came to be | Where its end date comes from |
|---|---|
| Added from a Blackboard course list (D5) | `ends:` from the course's own `DateRange` end (`app/src/lms_link.rs:545-550`). For a course that takes its dates from its term (`:555-559`), that term's `DateRange` end, when the term was fetched: at most six terms, within 20 seconds (`:672-677`, `:740-744`). Then its meetings. A course with neither, or whose term was not fetched in time, gets no `ends:`, so some Blackboard classes are dated only by their meetings, or are undated |
| Added from a Canvas list, or typed (D5) | Its meetings only. Canvas's end date is `unverified` (§4 item 1) |
| Made by the setup wizard before v0.4.6 (every pilot vault today) | Its meetings only. Those notes hold no `ends:` (D2.3) |
| Made by the setup wizard from v0.4.6 | As a Blackboard class, when the captured course carried an end (D2.5) |
| A meeting from a calendar series with an end, or from the registrar | That meeting's `until:` |
| A meeting typed into a "when does it meet" card | None. That meeting has no `until:` |

**D1.3 A class with no end date.** The card never lists it.
- The card names it: "PH 106 has no end date. End it from its page if it is over."
- The add flow lists it unticked (D5.1).
- *Why:* ending it would be a guess, and ruling 18 detects from the class's own dates. Draft D's §5 leaves this case to
  this spec.

**D1.4 Which classes have ended, exactly.** On day D (the vault-local `today` that `rank` already uses), each dated
current class is one of three things:
- **ended:** its end date is before D, and none of its open tasks has a `due:` on D or later;
- **held back:** its end date is before D, but one of its open tasks is due on D or later;
- **running:** its end date is D or later.

An open task is `status: active` in `tasks/`, the only status that ranks (`engine/src/models.rs:311`). It is the class's
when its `course:` names the class (D3.5 (a)). Undated classes are none of the three (D1.3).
- *Why each class on its own:* one long-dated class must not hold back the rest. That class might be a year-long
  course, a Blackboard organisation whose dates run for years, or next term's classes added early (review I2).
- *Why the held-back rule:* finals come after the last meeting. If a student still has work due in a class, the class
  is not over for them. This reads only the vault, never a school's calendar.
- *Its effect:* when a class is listed, every open task of it is already past due, and those tasks are D6's leftovers.
- *Known edge:* a task the school dated far ahead by mistake holds its class back, and so does next term's item filed
  under a current class of the same code (D5.3). The card names each held-back class and the task holding it (D4.1), so
  the student can end it by hand (T-04) or in the add flow (D5.1).

**D1.5 Where it lives, and why it is deterministic.**
- A new module, `engine/src/term.rs`. The function `term::state(vault, set, codes, today)` returns, in slug order, the
  ended, held-back, running and undated current classes. Each dated class comes with its end date, and each held-back
  class with the task holding it. Beside it are `term::meetings_of` and `term::end_bound`.
- It reads only these:
  - `courses/`;
  - the confirmed commitments, which `commitments::load` returns (`engine/src/cli.rs:906`);
  - `tasks/`;
  - for an ended class's end bound only, the journal.
- It never reads:
  - `state/calendar-series.json`, which stays on the device (`CLAUDE.md`, the commitments invariant). A synced decision
    must not depend on it.
  - the clock (it takes `today`), the network, or a model.
- The same vault on the same day gives the same answer, with classes in slug order.
- `rank` calls it (D4.2), and so do D9's asks and `surface` for the Classes page (D10).

**D1.6 No school's dates and no term-start logic.** No month, season or term table is added, and the function knows
only end dates. The one school term table in code, `registrar.rs:29` and `:53-58`, is untouched. Whether the 2026-10-02
ruling reaches it is Draft D's Q2.

### D2. Two class-note fields: `term:` and `ends:` (T-02)

*Rests on* ruling 18 ("a term field on class notes (Contract)") and Draft D's D2 (`term:` and `ends:`).

**D2.1 The term field.**
- **Name:** `term`. Never `term_start` (U1). Two tests guard that ground:
  - `cloud/supabase/migrations/migrations_test.ts:1760-1772` forbids the old column names anywhere in `cloud/`;
  - `app/tests/ui_sources_mail.rs:370` forbids a "term start" in the mail copy.
- **Value:** the vault-local year and month, as `YYYY-MM`, of the day Knowlu makes the class's note. For example,
  `term: 2027-01`.
- **The drop/add exception.** A new class takes the newest label a current class already carries, when both of these
  hold:
  - every current class with that label is undated or not yet past its end date (D1.1);
  - the new class's own `ends:`, when known, is not after the latest end date among them.

  Otherwise it takes the month of today. *Why the second condition:* next term's classes added early from the school's
  list carry next term's end, so they do not join this term's label (review I2). A typed class added early carries no
  end and does join it; the cost is a label, never a lost class.
- **Where it is worked out:** `term::label_for_new(vault, set, codes, today, ends)`. It is pure, beside D1's function.
- *Why this form:*
  - One value groups a term's classes.
  - It sorts by time, and reads plainly inside a retake's slug (D3).
  - It holds no season or term names, which would be a school calendar in code (D1.6).
  - It is not a start date (U1). It is a label from the day Knowlu made the note.
  - Q1 asks Quinn to confirm the form, because it becomes part of file names.

**D2.2 Who writes `term:`, and when.**
- It is written only when the note is created, inside the new note, through `write::create`
  (`engine/src/write.rs:463-514`): one `create` record, journal first.
- Both note makers write it as the student, via `dashboard` (`app/src/commands.rs:161-165`):
  - the setup wizard (`app/src/scaffold.rs:785-846`, which creates notes at `:842`);
  - the add flow (D5).
- Knowlu never changes it afterwards. A hand edit stands (judge once).

**D2.3 Notes made before v0.4.6: no migration.** A class note with no `term:` stays valid, and every reader treats it as
"no term recorded". Ending a class (D4) adds none.
- *Why:*
  - No reader in v0.4.6 needs it on an old note. The retake rule uses only the new note's label (D3).
  - A backfilled value would be a guess. The wizard's date is when the vault was made, not when the term began.
  - That guess would be written into every pilot vault, synced, and kept for good.
- v0.4.18's past-terms page can group a term's unlabelled classes by the term-end card that ended them. That card lists
  their ids (D4.1) and stays in `archive/`.

**D2.4 The `ends:` field.**
- It is a date, `YYYY-MM-DD`. It is emitted as a date node, `Node::Date`, as commitment notes emit `until:`
  (`commitments.rs:4484-4485`), so it is written unquoted. Emitted as text it would be quoted, `'2027-05-14'`
  (`engine/src/yamlemit.rs:57-60`; review M1).
- It holds the school system's own end for the class (Draft D, D2: "the school system's own end date for that class, as
  a date: the class's own date, never a school's calendar in code").
- The note maker writes it, as the student, when the school's list carried an end for the course (D1.2). Otherwise it
  is absent.
- Today that end is read only to hide ended courses (`app/src/lms_link.rs:607-628`). The app hands the system's
  timestamp to the engine, which turns it into a vault-local date with the vault's zone, as `grades::apply` does
  (`engine/src/grades.rs:525`).
- `term_state` says only whether a term has ended, not when (`lms_link.rs:569-572`), so C12 adds a reader for a term's
  end date.
- Draft D (r3) now carries this field in D2's signed sentence: "A class note made from the school's list may also carry
  `ends:`, the school system's own end date for that class, as a date: the class's own date, never a school's calendar
  in code." Its §6 item (2) names it ("D2's with `term:` from v0.4.6 on and with `ends:`"). Q2 asks Quinn to sign it.
- Signed, 2026-12-02: Draft D is signed as worded, with this sentence in D2 (§0; Q2's answer, §5).

**D2.5 The setup wizard** writes `term:`, as Draft D's D2 requires ("Every class note Knowlu makes from v0.4.6 on carries
a `term:` field, set when the note is created"). It also writes `ends:` when the captured course carries one.
- *Why it costs nothing on the page:* `wizard.js` keeps `capture_courses`' course objects whole (`wizard.js:763`) and
  sends them as the plan's `courses` (`:518`). So the page needs no edit, and v0.4.1 owns that file (constraint 5,
  roadmap `:526-528`).
- C12 adds `ends` to `lms_link::Course` (`lms_link.rs:463-475`). It is omitted when absent, so the round-trip pin still
  sees its four keys for an undated course (`app/tests/lms_link.rs:529-541`). C11 adds the same field to
  `scaffold::CourseSeed` (`scaffold.rs:338`).
- v0.5.0 replaces setup.

**D2.6 The bytes.** The lines are `term: 2027-01` and `ends: 2027-05-14`, with no quotes, and line endings as the note
maker writes them.
- Both go through `yamlemit::safe_dump_block`, as the wizard's class frontmatter already does (`scaffold.rs:831-841`).
  The add flow uses the same function (D5.1).
- `term` is a text node. `2027-01` is not a date or timestamp form, so it is plain. `ends` is a date node (D2.4).
- A test pins the exact bytes of both.

**D2.7 The final-mark fields, named now and written later.** Roadmap 5.21 says the final mark "is designed in v0.4.6's
spec with the term field" (`:1657-1658`). Two optional class-note fields are reserved:
- `final_pct:`, a number, rounded to two places as `CourseGrade.pct` is (`engine/src/grades.rs:801`);
- `final_letter:`, a string, as `CourseGrade.letter` is (`:711`).

Nothing writes either one in v0.4.6. In v0.4.15, Knowlu writes them once for an ended class, as an agent when it read
them from the school, or as the student when the student typed them. Either way it goes through `write`, journal first.
The journal then shows whose number it is, as v0.4.18 requires (`:1752-1753`). Q4.

### D3. A class taken again gets a suffix, only when its slug is taken (T-03)

*Rests on* ruling 18 ("a term suffix on a retake") and Draft D's D2 ("only when its slug is taken; the earlier note keeps
its slug").

**D3.1 The base slug** is today's: the code's, else the name's (`app/src/lms_link.rs:518-525`; a typed code goes through
the same `slugify`). If no note in `courses/` has it, the class gets the base slug. "Has it" means either a file
`courses/<base>.md`, or a note whose `slug:` is `<base>`.

**D3.2 A taken slug.** The class gets `<base>-<term>`, for example `cs-100-2027-01`.
- The base is cut so the whole slug fits `slugify`'s 60 characters (`engine/src/ingest.rs:207-220`), and a trailing dash
  is trimmed. The suffix is never cut.

**D3.3 Collisions.**

| Case | Result |
|---|---|
| The new class's code or label maps, through the code table, to a class that is still current after the add flow's step 2 | The class is already there, so the add makes no note. Codes are compared in compact form through `course_key`, never as raw strings: a wizard note keeps the LMS id in `code:` (`scaffold.rs:835`) and the human code in `title:` (`:830`), while a typed class keeps the typed code (review M5) |
| `<base>-<term>` is held by anything else (for example a class ended and re-added in one term) | `-2`, `-3` and so on, the first free one. That is the rule of `write::free_slot` (`write.rs:516-526`), which is private, so `classes.rs` has its own |
| Two classes in one add share a slug (a lecture and its lab) | One note per slug, the first wins, as setup does (`scaffold.rs:431-444`) |

**D3.4 Existing slugs and ids never change.** No note is renamed or given a new id. The old class's tasks keep
`course: cs-100`, and its grade notes stay where they are.

**D3.5 Which class a code means after a retake.** Draft D's §5 leaves this question here. Three rules answer it.
- **(a) A slug means its own class.** A course written as an existing class note's exact slug means that class, before
  any code lookup.
  - `course_key` (`commitments.rs:2531-2537`) gains that first step. It returns the slug's compact form,
    `compact(slug)`, which is the form it returns today. `Codes.names` already holds every class note's slug
    (`:787-841`).
  - So `course_key`'s other callers are unchanged wherever no two class notes share a code. They are the signature
    that de-duplicates proposals against confirmed notes (`:2497-2498`, used at `:2679`, `:4053`, `:4656` and `:5066`, among
    others), the
    registrar hold (`:2558`, `:2567`, `:2581`), ask withdrawal (`:3628-3631`) and successor detection (`:4069-4077`).
  - The pin that `cs-100` and `CS 100` give one signature (`:8400-8404`) still holds.
- **(b) A current class outranks an ended one for a code** in the code table (`:686-704`, `:711-782`).
  - Every claim carries its claimant's status. A class note's claim carries the note's own status. A config
    `course_map` line's claim carries the status of the class its slug names; a line whose slug names no class note
    counts as current, as every line does today.
  - Config lines are claims too, read after the notes (`:767-779`). Without this rule, the wizard's `CS 100: cs-100`
    line (`scaffold.rs:446-469`, `:522-529`) would collide with the new class's own claim and drop `CS100` (review M4).
  - Two claimants of the same status still drop the code, with today's warning.
  - An ended class keeps the codes no current class claims.
- **(c) The course map gives way the same way.** `ingest` and `judge` read an effective map (D5.3), in which a line that
  names an ended class gives way to a current class whose note claims the same key.
- *Why each rule is needed:*
  - Without (b), `CS100` would be claimed by both `cs-100` and `cs-100-2027-01` and dropped. The new class's meetings
    and asks would then match nothing.
  - Without (a), an old meeting written `course: cs-100` would cover the new class through the table, so the new class
    would never be asked when it meets (D9).
  - Without (c), the feed's "CS 100" items would go to the ended class, because the first match wins
    (`ingest.rs:270-286`).
- Grades follow the same idea: when two notes carry one `code:`, the current class wins (D8).

### D4. Suggest and confirm: the term-end card (T-01's use, T-04's word, T-13)

*Rests on* ruling 18 ("suggest-and-confirm"; "classes stay in courses/ marked ended"; "the status word is archived"),
Draft D's D1 and D3, and `VISION.md`'s rule that what Knowlu noticed is proposed and waits (`VISION.md:45`).

**D4.1 The card.**
- **Kind `term-end`.** This is a new word in `approvals/` frontmatter: vault format, never renamed.
- **Title:** "These classes have ended" (review I2).
- **The writer is `term::file_card`.** `commitments::file_card` cannot be reused: it refuses any kind outside
  `LOCAL_CARD_KINDS` (`commitments.rs:2925-2927`).
  - It writes the fields in the order commitment cards use (`:2928-2941`): `type: approval`, `kind`, `title`,
    `status: pending`, the card's own list, `proposed_at`, `first_proposed_at`, `expires: null`, `snooze_until: null`,
    `created_by: term`, and the card's own `id:`.
  - It builds them with `commitments::front_matter` (`:475-494`), which refuses a field that would span two lines. The
    list goes on one line as a flow field (`Field::Flow`, `:462`).
  - **The file name carries the card's own id:** `approvals/term-end-<id>.md`. The id is minted at filing with
    `ids::new_id` (`engine/src/ids.rs:71-75`), with the approvals prefix `appr` (`:19`). So two computers' cards never
    share a path (D4.3).
  - It is written with `write::create`, journal first, as `agent:knowlu.term`.
- **`classes:`** lists the ids of the class notes it would end, in slug order.
  - A list field on a card has a precedent: an `event-accept` card's `events:` (`eventemit::card_event_uids`, read at
    `engine/src/approvals.rs:1547`).
- **`expires: null`:** no expiry. `process_approvals` reads a null `expires` as absent, counts the card pending and warns
  nothing (`approvals.rs:1605-1634`).
- **The body.** Its first paragraph is the deck's line (`app/static/js/carried/deck.js:88-89`, `:136`), so that paragraph
  names each class with its end date: "CS 100 (Dec 12) and MATH 200 (Dec 10) have ended. Approve to move them under Not
  current. Their open tasks stay until you review them." Later paragraphs name each held-back class with the task
  holding it, and the undated current classes (D1.3, D1.4).
- **The deck shows it with no new page code.** An unknown kind gets Approve and Reject (`deck.js:71-74`, `:131-139`).
  A one-click Approve is safe here: the front names every class it ends, and "Make current" undoes it, meetings
  included (D4.7).

**D4.2 When `rank` files it.** All five conditions must hold:
1. Some class is ended (D1.4).
2. It is not the vault's first day: the rule at `cli.rs:942`.
3. No `term-end` card is pending or snoozed in `approvals/`.
4. The day's budget has room. The count is `daily_approval_budget - count_proposals_created(vault, today)`
   (`approvals.rs:1144-1163`), recounted as `cli.rs:958` does.
5. The classes left to list are not none. They are the ended classes, minus:
   - any class on a rejected `term-end` card in `archive/`;
   - any class whose `status:` the student ever edited by hand (`Journal::human_edited`, `engine/src/journal.rs:416-422`),
     for example by "Make current". This is `human_edited`, not `human_set`: the wizard's own `create` record carries
     `status: active` as the student (`scaffold.rs:836`, `:842`; `journal.rs:397-406`), so `human_set` would leave every
     wizard-made class off.

Then:
- The card is filed as `agent:knowlu.term`, and added to the run's pending count.
- **Withdrawal.** A pending or snoozed `term-end` card is withdrawn when either of these holds:
  - none of its classes is still current;
  - another pending or snoozed `term-end` card sorts before it by file name. The later card is then a twin, filed by a
    second computer before either synced (D4.3). Both computers see the same names, so both keep the same card.

  A withdrawn card is stamped `superseded` and moved to `archive/` with `write::delete` (`write.rs:576-597`), as
  `withdraw_stale` does (`approvals.rs:1883-1886`). One that was pending is taken back out of the run's pending count.

**Where the passes run in `rank`** (review M10). They run in `run_with` right after `commitment_passes` returns, and
before the week is built (`cli.rs:614-632`). The order is: D4.6's `end_meetings`, D4.7's `restore_meetings`, the
term-end card, then the leftovers card (D6.2).
- Their warnings join the `calendar` step's, as the commitment passes' do (`cli.rs:610-612`). So there is no new step,
  and no new run-record shape (D11).
- Cards filed are added to `approvals.pending`. Pending cards withdrawn are subtracted, and the queue is re-aged when any
  was withdrawn, exactly as `cli.rs:623-628` does.

**D4.3 Local or synced: synced.**
- The card is made only from notes that sync (`courses/`, the confirmed `commitments/`, `tasks/`; `ids.rs:23-24`), and
  it carries only ids those notes already carry.
- Ending a class is a decision every computer must see.
- `commitments::LOCAL_CARD_KINDS` (`commitments.rs:27`) is unchanged, so sync's local-card test (`engine/src/sync.rs:452`,
  `:521-551`) is too. Both tripwires (`commitments.rs:6103`, `:6114`) pass untouched.
- **Two computers.** Each slot syncs before it ranks (`CLAUDE.md`, the slot order), so a second computer normally sees
  the first one's card before it would file its own. If both rank before either syncs, each files one. Their paths
  differ (D4.1), both sync, and D4.2's withdrawal leaves the first by file name. The second still charged its own
  computer's cap that day.

**D4.4 What approving writes.** Each write goes through `write`, journal first, in this order:
1. **The classes.** For each listed class that is still current and still ended (D1.4, re-checked),
   `status: archived` is written with `write_literals`.
   - The literal `archived` is unquoted: T-04's byte form (the T-04 plan, change 4).
   - One line changes. The record is `op: set`, `field: status`.
   - `approvals.rs`'s quoting (`:551`, `:567-574`) is the amendment card's path and is not used here.
2. **Meetings end with their class (T-13).** This covers each meeting that belongs to a class step 1 archived, or found
   already ended (D1.1, `term::meetings_of`), and that is still in play: no `until:`, or one on or after today.
   - Which meetings belong is decided before step 1 writes.
   - **What is written:** `until:` becomes the class's end date, an unquoted date, the bytes commitment notes already
     hold (`commitments.rs:4484-4485`).
   - **Skipped:**
     - a meeting whose `until:` the student edited by hand (`human_edited`);
     - a meeting where the date would fall before its own `from:`. That one is named in a warning.
3. **The card.** The arm stamps it `executed`, with `executed_at`, and archives it with `write::delete`, as the
   `commitment-ask` arm does (`approvals.rs:1807-1814`).

Two edge cases:
- A listed class that the student already ended by hand is not written again in step 1. Its meetings are still ended
  in step 2.
- If no listed class is left, the card is still stamped `executed`, with nothing written.

**Where the code goes.**
- The settlement is `term::settle_end`. It writes as `agent:knowlu.term` through `ctx.with_actor`
  (`engine/src/write.rs:201-203`), as `registrar.rs:410` and `coursework.rs:1135` switch actor. The context the arm
  receives is `agent:approvals` in `rank` (`cli.rs:451`), and `executor_ctx` in the console (`commands.rs:177-180`).
- `transition_note`'s approved branch (`approvals.rs:1673-1839`) gains one arm that calls it, beside the
  `commitment-ask` arm (`:1798-1822`). Without that arm, the unknown-kind branch warns on every run (`:1835-1837`).
- The branch that finishes a stamped-but-unmoved card (`:1566-1572`) gains both term kinds (review I4). Today it covers
  only the two commitment kinds, so a `term-end` or `term-leftovers` card left `superseded` by a crash between the stamp
  and the move would warn "unknown status" on every run (`:1841`).
- These arms are `contract-engineer`'s (C5).
- A rejected card needs no arm. The generic path moves it to `archive/` with `status: rejected` (`:1536-1563`;
  `write.rs:576`).

**D4.5 The actor, and "judge once".**
- **The actor is `agent:knowlu.term`.** It starts with `agent:`, so `provenance::is_agent` reads it as an agent.
- **The student's decision is the approval itself.** `decide` writes `status: approved` as the student
  (`commands.rs:361-369`). The writes after it are the system carrying that decision out. That is the precedent of
  `executor_ctx`, which keeps a carried-out decision from being journaled as a fresh human judgement
  (`commands.rs:167-180`; review M12).
  - It matters here because D4.2's last condition reads the student's own hand on `status` (`human_edited`). Written as
    the student, every class the card ended would read as one the student had set by hand.
  - The meetings follow the precedent of `settle_ask_approved`, which writes as `agent:commitments`
    (`commitments.rs:3571-3603`).
- **Judge once holds three ways.**
  - A class the student set back by hand, or left off by rejecting the card, is never proposed again.
  - No field the student set by hand is touched.
  - Every write records who made it.

**D4.6 Meetings of a class ended by hand.** A pass in `rank`, `term::end_meetings`, applies D4.4's step 2 to every ended
class, however it was ended (T-04, or the add flow's tick in D5.1).
- It writes `until:` as the class's end date when that is before today, and as yesterday otherwise.
- It writes as `agent:knowlu.term` (review I6).
- It skips a meeting the student set by hand. It is idempotent: a meeting it has ended is no longer in play.
- `classes::add` also runs it, for the classes the add flow ended, before it makes any note (D5.1 step 4; re-review N2).
- *Why:* T-04 leaves meetings alone (the T-04 plan, "Not in this plan"). A class the student ended should not block time
  every week (term inventory, T-13). The registrar already does the same for a dropped course: it writes yesterday, as
  `agent:knowlu.registrar` (`registrar.rs:424-465`; Draft D, U5).
- *Why without a card:* ending the class is the student's own act, and `VISION.md`'s design commitment 5 says a change
  the student started "acts at once, with undo" (`VISION.md:44`). D4.7 is the undo.

**D4.7 Making a class current again restores its meetings** (review I6). A pass in `rank`, `term::restore_meetings`,
runs after D4.6.
- For each current class, it looks at each meeting that belongs to it (D1.1). If the latest `until:` record in the
  journal for that meeting, by any actor, is a `set` by exactly `agent:knowlu.term`, it writes `until:` back to that
  record's `old` value. Journal records carry `old` (`journal.rs:253`, `:296`).
- The value is written through `write_literals` as `agent:knowlu.term.restore`: the date unquoted, or `null`.
  - *Why a second actor name:* the restore's own record must not look like an ending write, or the next run would
    restore the restore. The actors are compared exactly, never by prefix. Both start with `agent:`, so
    `provenance::is_agent` reads both as agents.
- Because the latest record is the test, a meeting the student edited after Knowlu ended it is left alone.
- It follows "Make current" (T-04's undo) at the next `rank`, and any other hand edit that sets a class's status back.
- *Why it can only be an undo:* Knowlu writes `until:` as `agent:knowlu.term` only for a class it is ending. A current
  class whose meeting's latest `until:` record is such a write was made current again after that.

### D5. Adding this term's classes (T-05, T-06, T-09)

*Rests on* ruling 18 ("reuse onboarding's source steps in the app, never a new vault"), Draft D's D4 and S1, and the v0.4.4
spec's D4.6 and §8 Q4.

**D5.1 The add flow.** It reuses setup's steps, in one vault. Classes gets **Add this term's classes**, which is also
shown on its own when no class is current. It runs in five steps:
1. **Sign in.** The student signs in to the school in setup's window.
   - The console reads the vault's own school from `config/campus.yaml` (`grades::campus_of`, `app/src/grades.rs:329`),
     as the mail sign-in does (`app/src/mail.rs:746`). It never takes the school from the page (review M3).
   - Three new console commands wrap setup's:
     - `open_class_signin` opens `lms_link`'s window at the school's own LMS home, as `open_lms_window` does
       (`app/src/lms_link.rs:228-241`, through `lms_home`, `:223-225`);
     - `capture_classes` reads the course list through that window, as `capture_courses` does (`:705-750`), with C12's
       `ends`;
     - `close_class_signin` closes and wipes the window (`close_and_wipe`, `:208-211`).
   - That is how the registrar's console commands already use the same window (`app/src/registrar.rs:21-30`,
     `:180-184`, `:198-199`). The console already manages `LmsSession` and wipes the window when it closes
     (`app/src/main.rs:241`, `:264-265`).
   - Setup's own commands stay off the console list (`main.rs:181`, not `:270`): they take the school from the page
     (`lms_link.rs:228`, `:706`). Draft D's S1 allows the reuse.
   - A school with no curated LMS gets no window (`lms_link.rs:231-233`), and the student types codes, as setup's
     fallback does (`:687-693`).
2. **"Which of these are over?"** The current classes are listed with ticks.
   - A class is pre-ticked when it is past its end date (D1.1). After a school sign-in, it is also pre-ticked when the
     school's current list no longer carries its code, compared in compact form (D3.3).
   - Confirming writes T-04's `status: archived` through `set_fields` (`commands.rs:213-233`, with v0.4.3's value check)
     as the student. Those writes are the student's own.
3. **"Your classes this term."** The school's current courses are listed, each ticked, minus any whose code or label
   maps to a class still current after step 2 (D3.3). `capture_courses` already drops ended ones
   (`lms_link.rs:607-628`). Typed codes join the list.
4. **Save.** A new console command, `add_classes`, calls `classes::add` in a new module, `engine/src/classes.rs`.
   - First, before it makes any note, `classes::add` runs `term::end_meetings` (D4.6) for the classes ended in step 2,
     as `agent:knowlu.term`, via `dashboard` (re-review N2).
     - *Why:* once the retake's note exists, a meeting that names the old class only by a code both notes claim (its
       `course: CS 100`, or a title led by "CS 100") belongs to neither (D1.1), so D4.6 would never end it. D3.5 (b)
       would then send that code to the retake, and the old meeting would cover it (D9). Meetings confirmed from a
       calendar or an ask carry the slug (`classify`, `commitments.rs:1331`; `emit_asks`, `:3511-3513`), so this reaches
       title-only and hand-written meetings.
   - Each class note is made with `write::create`, as the student.
   - Its fields are `title`, `name`, `slug`, `code`, `status: active`, `term:` and, when known, `ends:`, with a
     `## Grade weights` body.
   - The slug follows D3.
   - The note text comes from one function, `classes::note_text`. The wizard calls it too (D2.5), so both write the same
     bytes.
   - Then D5.4 runs, under its own context.
5. **The school's calendar feed.** If the feed link the account holds does not carry this term (T-07), "Link your school
   calendar again" uses a fourth new console command, `relink_school_calendar`.
   - It captures the link through the open window, as `capture_calendar_link` reads it (`lms_link.rs:397-435`), or takes
     a pasted one, and validates it as `finish_with` does (`:858-876`).
   - It stores the link under the profile's own session. Setup's two commands store under the pending session
     (`finish`, `:843-847`, with `PENDING_TARGET`), which a console does not have. The profile's own target is the one
     Task 18 passes (`:798-800`); the helper that names it is `unverified` (§4 item 8).
   - It is an action on v0.4.3's LMS-feed row in Settings → Sources, not a row of its own (A10), and step 5 links to
     it. *Why:* the school's calendar feed is the LMS feed. Setup stores it on the account as `lms_ics`
     (`app/src/onboarding.rs:761`), and `ingest` reads it (`engine/src/ingest.rs:1148`, `:1203`). v0.4.3 already
     gives that feed one read-only row, under the rule that a source never has two rows (the v0.4.3 note, D4, "Where it
     shows", worktree `v043-note`).
   - That row is shown when the vault has an address or an `ingest` run record. Step 5 applies only when the account
     already holds a link that `ingest` reads, so the row is normally there. Whether it shows for a link with no run
     record inside v0.4.3's 14-day read is `unverified` (§4 item 10). Where the row is absent, step 5 offers the action
     itself.
   - v0.4.3's row carries no control. This action is its first.
   - A personal calendar link after setup is not offered here (Q3).

**D5.2 What the add flow does not write: nothing in `config/`.** No `course_map` line is written (D5.3), so no config
hold is needed. The note writes go through the console's `mutate` lock (`commands.rs:185-200`), as every console write
does.

**D5.3 T-06: the effective course map, worked out when read.** `classes::course_map(vault)` builds it in three steps, and
each reader applies a fourth, per item:
1. `config/ingest.yaml`'s `course_map` lines, in file order;
2. then each line whose slug is an ended class, and whose key a current class's note claims, points to that current
   class instead (D3.5 (c));
3. then each current class's own fragments are added, in slug order, unless already present as keys.
   - A class's fragments are its `code:`, and its `title:` when the title is itself a course code.
   - "Is a course code" is decided by the engine's twin of `course_code_in_name` (`commitments.rs:601-643`).
4. **Per item, a line that names an ended class never attributes an item due after that class's end bound** (D1.1;
   review I1). For each item, the reader leaves such lines out before matching, and matching goes on down the map. An
   item that no line matches is created with no course, and D5.4 attaches it when its class is added.

`ingest` and `judge` read this map instead of the raw key:
- `ingest`, at `run_lines_on` (`ingest.rs:1253-1257`), and per item before `match_course` (`:883`);
- `judge`, at `Heuristics::load` (`engine/src/judge.rs:374-385`), and per item in tier 1 (`:442-446`), which has the
  item's `due` (`judge.rs:56`).

The code table keeps reading the raw lines, and rule (b) ranks them (D3.5).
- *Why step 4 is only for ended classes:* applied to a current class, it would strip the class from every finals-week
  item of a class dated only by its last meeting. Those are the very items D1.4's held-back rule waits for. Next term's
  item that lands on a still-current class of the same code is caught three other ways:
  - it holds back only that class, and the card names it (D1.4);
  - the add flow pre-ticks that class as over once its end date has passed (D5.1 step 2);
  - D5.4 moves the item to the new class.
- *Why the map is worked out when read, not written:*
  - `config/` does not sync (`ids.rs:23-24`), so a line written on one computer would never reach the other. The class
    notes do sync.
  - A written line would also risk a duplicate key, which `serde_yaml_ng` refuses for the whole file
    (`app/src/scaffold.rs:449-450`).
- *What it changes for vaults today:* nothing, in a vault with no ended class and no class added after setup. The wizard
  already wrote both fragments of every class (`scaffold.rs:408-429`, `:446-469`).
  - A test proves it on a vault made by `scaffold::create_vault` (`scaffold.rs:714`) from a two-course plan, and on a
    vault with a hand-made course note: the effective map equals the raw map (review M6).

**D5.4 Items that arrived before their class.** After it saves, `classes::add` attaches tasks to the classes just added.
A task is attached when all of these hold:
- it is active;
- the student never set its course (`Journal::human_set`, `journal.rs:389-408`, which counts a hand-made note);
- the new classes' fragments match its uid or title, through `ingest::match_course_fields` (`ingest.rs:270-286`), as
  `judge`'s first tier does (`judge.rs:442-446`);
- either its `course:` is empty, or its `course:` names an ended class and its `due` is after that class's end bound
  (D1.1). The second case is next term's item, filed under last term's class of the same code before the new class
  existed (review I1).

What it writes:
- One `course:` line per task, only for the classes just added.
- **As `agent:knowlu.term`, via `dashboard`** (review M9): `add_classes` builds the context from `term::ACTOR`, the way
  `executor_ctx` carries out a decision the student made (`commands.rs:167-180`). The student's act is the add; filing
  the feed's items under it is the system carrying that out. Written as the student, the course would read as set by
  hand and be frozen against `judge` (`write.rs:322-349`).
- `add_classes` computes nothing: the selection and the writes are `classes::add`'s.
- *Why:* `ingest` sets a course only when it creates a note (`ingest.rs:883`), and afterwards updates only `title` and
  `due` (`:833-850`). `judge` judges each note once.
- **Past-due tasks it attaches stay on the list.** They were already on it, with no course, before the class was added.
  The gradebook still closes the ones handed in (`mark_gradebook_done`, `ingest.rs:1264`). Archiving a live, late item is
  the one thing `ingest`'s own first-run rule refuses to do (`ingest.rs:894-895`). The review recommends archiving them
  (review M13), so this is Q5.

**D5.5 `judge` offers only current classes.**
- `Heuristics::load` (`judge.rs:373-420`) also records which slugs are current.
- The model is sent only those (`engine/src/cloudmodel.rs:350-355`), and `knows_course` (`judge.rs:425-427`) accepts only
  those.
- A note that already carries an ended class keeps it, because the first tier takes the note's own course first
  (`judge.rs:443-446`).
- *Why:* today the model is sent every class note's slug, so it could file a new item under an ended class (the T-04
  plan leaves this to the core).
- *Privacy:* fewer slugs leave the device, and nothing new does.
- **The mail service is unchanged.** Its screen reads every synced class note's code, with no status test
  (`cloud/supabase/functions/mail-process/index.ts:157-171`). It decides only which mail is read, and a code a retake
  shares is one entry in its set (`:168-170`). Changing it would be a cloud deploy, which v0.4.6 does not make (D11).
  On the device, a mail item's class is the one the service's answer names (for Gmail, `engine/src/enrich.rs:909-914`).
  Whether that answer is a slug or a code is `unverified` (§4 item 9). If it is a code, rule (b) already sends it to the
  current class.

**D5.6 T-09: a new class's past items.**
- **The rule.** In `run_lines_on` (`ingest.rs:1253-1263`), before the sync, `ingest` works out the new classes: current
  classes whose note in `courses/` has a `create` record in the journal (`Journal::records_for`, `journal.rs:378-387`)
  whose `ts` (`:287`) is later than the start of the newest `ingest` run before this one (re-review N3). It passes them
  to `sync_tasks_with_grades` (`ingest.rs:766`) as a new argument.
  - That start is the `ts` of the `start` record (`runs.rs:130-151`) that v0.4.3's T5 gives `ingest` (A5). At
    `d550ea45`, `ingest` writes no run record (`ingest.rs:1095-1098`). With no earlier `ingest` run on record, no class
    is new, and `ingest` behaves as today.
  - *Why the `create` record, not "no task carries the slug":* `classes::add` runs D5.4 before the next `ingest`. A task
    D5.4 gave the class would otherwise end its newness, and its past items first seen at that `ingest` would be created
    live and overdue.
  - Run records are this computer's own: `state/runs/` is not a note folder (`ids.rs:23-24`). On a computer whose last
    `ingest` started after the note was made, the class is not new, and its items come in as today.
- **What happens to their items.** An item first seen this run, matched to a new class, is handled by the first-run rule
  (`ingest.rs:885-938`), both halves:
  - due before today: created straight into `archive/` as `imported-past`;
  - already handed in, per the gradebook: `imported-done`.
- **What the existing tests see** (fact-check). `sync_tasks` (`ingest.rs:746-760`), the wrapper every unit test calls
  with `first_run` false (`:755-756`, `:1702-1705`), passes an empty set, so those tests behave as written. A class with no
  note in `courses/` is never new, so a vault with a `course_map` and no class notes behaves as today.
- **The summary.** Today the archived counts are logged only on a first run (`:1265-1272`). A new class's archived items
  get one more line in the step's output, "ingest: new classes — N item(s) already past were archived". It is a log
  line, not a run-record field.
- **What stays the same:**
  - No new word. Both reasons already exist (`ingest.rs:536`, `:540`).
  - No new actor: `agent:ingest.blackboard` (`ingest.rs:776`).
  - No new journal shape.
- *Why:* coursework already does this for each new source group (`engine/src/coursework.rs:357-391`, `:517-539`). It
  reaches only items first seen at the first `ingest` after the class note is made, such as a feed linked again in step 5
  (T-07) or items the feed starts carrying after the add (review M13; re-review N3). Items the feed carried before the
  class existed are known uids, created at first sight (`ingest.rs:798`, `:883`), and D5.4 attaches those.

### D6. The leftover tasks go on one review card (T-08)

*Rests on* ruling 18 ("leftovers on one review card") and Draft D's D3. The T-04 plan's Q1 recommends that a class's tasks
stay until this card offers to clear them.

**D6.1 The card.**
- **Kind `term-leftovers`**, a new vault word, filed by `term::file_card` with D4.1's field order, `expires: null` and an
  id-named file, `approvals/term-leftovers-<id>.md`.
- **Title:** "Last term's leftovers".
- **Fields:**
  - `tasks:` lists the task ids, on one line;
  - `keep:` is absent when the card is filed. `answer_leftovers` writes it, as the student, with the ids the student
    keeps (`[]` allowed). Its presence is what lets the card settle (D6.3).
- **The body.** Its first paragraph says how many tasks it holds and from which classes, and asks the student to review
  them. The rest names each task, its class and its due date.
- It syncs, for D4.3's reasons.

**D6.2 When `rank` files it.** It is filed after the term-end card, when four things hold:
1. Some active task in `tasks/` has a `course:` that names an ended class, however the class was ended, and its `due` is
   absent or on or before that class's end bound (D1.1). For an ended class with no bound, only tasks with no `due` or a
   `due` before D are offered.
   - *Why the bound:* a task due after its class ended is likely next term's, filed under a class of the same code. It
     stays on the list for D5.4 to move, and is never offered for clearing (review I1).
2. That task is not on a `term-leftovers` card that is pending or snoozed, or that was approved, executed or rejected in
   `archive/`. A card withdrawn as `superseded` does not count, so its tasks can be offered again.
3. No other `term-leftovers` card is pending or snoozed, as D4.2's condition 3 has it (re-review N1).
4. The day's budget has room, and it is not the vault's first day (D4.2's checks).

It is filed as `agent:knowlu.term`.
- *Why "however the class was ended":* T-04's confirm promises that a class's open tasks stay. This card is where they
  are offered, for a class ended by hand too.

**Withdrawal** (review M7). A pending or snoozed `term-leftovers` card is withdrawn, as D4.2 withdraws, when either of
these holds:
- none of its tasks is still active in `tasks/`;
- another pending or snoozed `term-leftovers` card sorts before it by file name (a twin from a second computer, D4.3).

**D6.3 What the answers do.**
- **The card front** (review I5). The deck's primary button for this kind is **Review…**, which opens Details, as the
  `commitment-ask` card's "Answer…" does (`deck.js:133`, `:275`). The front has no Approve. Without this, the front
  would show only the first paragraph and a plain Approve (`deck.js:131-139`), and one click would clear every task
  unseen.
- **Details** lists each task with a tick, ticked meaning "clear", in place of the generic Approve
  (`deck.js:317-326`). Its button is **Clear the rest**.
- **Clear the rest** calls one new console command, `answer_leftovers`. It writes `keep:` (the unticked ids) as the
  student, then approves, which is the pattern of `answer_card_inner` (`commands.rs:375-406`).
  - The engine checks and builds; `commands.rs` computes nothing (review M9).
    `term::check_leftovers_answerable(vault, id, today)` accepts only a pending card, or a snoozed one whose snooze has
    come. `term::keep_literal(card, ids)` refuses an id that is not on the card's `tasks:` and returns the one-line
    literal. They serve `answer_leftovers` as `commitments::check_answerable` and `answer_literal` serve `answer_card`
    (`commands.rs:385-388`).
- **Approve, in the engine.** `term::settle_leftovers` settles an approved card only when `keep:` is present.
  - With no `keep:` (a plain `decide`, or an older page), the arm writes the card back to `pending` with one warning, as
    the `commitment-ask` arm does for `AskSettled::Returned` (`approvals.rs:1802-1806`).
  - With `keep:`, each listed task is moved to `archive/` with `write::delete` (`write.rs:576-597`), as
    `agent:knowlu.term`, if three things hold:
    - it is not in `keep:`;
    - it is still in `tasks/`;
    - it is still `status: active`.
  - Each move keeps the frontmatter and writes one `delete` record, journal first.
  - The card is then stamped `executed` and archived.
  - A task the student marked done meanwhile is skipped.
- **Reject**, the front's second button. Every task is kept. The card is archived (`approvals.rs:1561`), and its tasks
  are never offered again.
- Kept tasks are never offered again.
- *Why the task is moved, not given a status:* both producers already leave an `archive/` note alone.
  - `ingest` skips a known uid found in `archive/` (`ingest.rs:820-824`).
  - coursework leaves it too (the test `archived_note_is_left_alone`, `coursework.rs:2767-2782`).
  - So no reason word is added. A `status: archived` left in `tasks/` has no such proof for coursework.
- **The Done list.** Cleared tasks show there as closed by Knowlu, for seven days. At `bf0e0ffb`, `closed_this_week`
  counts a delete (`engine/src/surface.rs:1955`) and marks an `agent:` actor "agent" (`:1967`). `closed_task` lists tasks
  only, and reads them under `archive/` (`:1880-1889`). v0.4.2's Done fix is merged, so this is settled.

**D6.4 The cap.** Each card is one proposal under the day's 15 (`CLAUDE.md`; `cli.rs:486-503`). The term-end card is
filed first, then this one. Both count toward the run's pending line.

### D7. The two homework sites in the new term (T-10)

*Rests on* ruling 18 ("reuse onboarding's source steps") and the v0.4.4 spec's D4.5 (mapping cards as today).

**How it works today, unchanged:**
1. A book or section with no mapping becomes a `coursework-map` card (`coursework.rs:1117`, `:1127-1178`,
   `:1205-1248`).
2. The card names the server's suggested class (`:1219`).
3. Approving it lets the next coursework step write the mapping (`write_mapping`), and the items arrive.

**One change.** Before the card is filed, if the suggested slug names an ended class or no class, the card suggests
instead the current class whose note claims the same code by D3.5 (b). If there is none, it leaves the class blank.
- *Why:* the server works its suggestion out from the book's code
  (`cloud/supabase/functions/ingest-coursework/handler.ts:98`). It cannot know a vault's retake slug, so on a retake it
  would file the spring book under last term's class.
- The card needs the new class's note to exist first, which the add flow makes (D5). That is the term inventory's T-10
  row.
- **Old books.** A book still mapped to an ended class has items that are past and already filed. Nothing changes for
  them. Whether old books still appear at all is `unverified` (§4 item 5).

### D8. Grades (T-11, v0.4.6's half)

*Rests on* ruling 18 ("grades read as final") and Draft D's D3 ("their grade notes stay as they are and read as final").

**New classes.**
- The capture reads only memberships the school marks available (`app/src/grades.rs:223-231`).
- Courses are matched to notes by `code:` (`engine/src/grades.rs:176-183`, `:404-415`).
- The add flow writes the school's course id as `code:`, as setup does (`lms_link.rs:499-504`). So a new class's grades
  arrive with no new step.
- A typed class with no matching code is skipped, as today (`grades.rs:538-540`).

**One change to matching.** When two class notes carry the same `code:`, the current class wins. That covers a school that
reuses a course id across terms.

**Last term read as final.**
- `CourseGrade` (`grades.rs:705-720`) gains `ended: true` for an ended class, omitted when false.
- The console's pages that read standings (`app/static/js/pages/classes.js` and `pages/class.js`, the two that read
  `grades` today) label an ended class's standing "Final", and keep it out of any list of current standings.
- A grade the school changes late still lands while the school keeps the course available.
- No field is written.

**Writing the final mark** is v0.4.15's, using D2.7's fields.

### D9. "When does it meet" for the new classes (T-15)

*Rests on* ruling 18 (onboarding's steps again; the asks are one of them).

**Today:**
- A current class with no class proposal and no confirmed class note gets an ask (`commitments.rs:885-902`).
- Asks are two a day, from the vault's third day (`:3425-3428`, `:3492-3496`).
- Each ask's `source_uid` is `card:<slug>` (`ask_key`, `:3431`, set at `:3512`). A `card:<slug>` decline marker is written
  only when an ask is rejected (`:3605-3617`). `emit_asks` skips a slug that was declined or already asked
  (`:3506-3508`); a class whose meetings came from a calendar series was never asked.
- An old note still covers its code after its `until:` has passed (`:907-922`, which never checks `until:`).
- A pending ask stays when its class is ended. Asks are filed with `expires: null` (`:2938`), and
  `ask_withdrawal_reason` withdraws only for a class proposal, a confirmed class note or the marker (`:3620-3642`).

**The change:**
1. `covered_course_keys` ignores confirmed class notes whose `until:` is before today, as the registrar hold already
   does (`:2557`).
2. `uncovered_courses` also leaves out a current class whose end date (D1.1) is before today (review I3).
   - Without it, once (1) lands, every class whose calendar or registrar meetings have ended is asked "When does it
     meet?" in finals week, two a day. An answer would create a meeting with no `until:` for a class that is over, and
     it would block every week of the next term. A class whose term-end card was rejected would be asked for good.
3. `ask_withdrawal_reason` also withdraws an ask whose class is no longer current, or whose end date is before today
   (fact-check). It uses the same test as (2), so a withdrawn ask is never filed again.
4. `covered_course_keys`, `uncovered_courses` (`:890`), `has_class` (`:3562`) and `ask_withdrawal_reason` (`:3623`) take
   `today`, and `ask_withdrawal_reason` takes the vault too.
   - Callers that already have `today`: `emit_asks` (`:3502`), `settle_ask_approved` (`:3585`), the commitments report
     (`:5294`, where `today` is in scope, `:5295`) and `cli.rs:1127`.
   - `withdraw_asks` (`approvals.rs:1903-1924`) does not have it. It gains `today`, and `rank` passes it (`cli.rs:937`).
     That is a contract-list edit, so all of D9 is C5's, `contract-engineer`'s (fact-check).
   - The tests at `commitments.rs:10777`, `:10791` and `:10801` pass a day.
- With D3.5 (a), an old meeting written for `cs-100` never covers `cs-100-2027-01`.
- With D4.4 and D4.6, old meetings end.
- The wait for a registrar term (`:3534-3542`) is unchanged.

### D10. The read model: every new field is omitted when empty

*Rests on* constraint 6 (roadmap `:529-534`) and Draft D's U6. Lines in `surface.rs` are `bf0e0ffb`'s.

| Where | New field | Omitted when |
|---|---|---|
| `CourseEntry` (`surface.rs:2309-2325`) | `term` (the note's), `ends` (D1.1's end date) | absent (`skip_serializing_if = "Option::is_none"`), as the T-04 plan's `id` is |
| `Card` (`surface.rs:1488-1515`) | `classes` (on `term-end`), `leftovers` (on `term-leftovers`): each entry has an id and a title, plus a class and a due date or an end date | absent, as `from`, `mail_date` and `evidence` already are |
| `CourseGrade` (`grades.rs:705-720`) | `ended` | false |

`CourseEntry.id` is v0.4.3's (the T-04 plan, change 1).

**Why the three references stay byte-identical:**
- No fixture vault holds a `courses/` note (Draft D, U6).
- The `courses` and `grades` regions are omitted when empty (`surface.rs:2437-2445`).
- No fixture holds a term card.
- So `surface-today-{s1,s1-migrated,full}.json` are unchanged, and `engine/tests/surface_oracle.rs:38-40` passes
  untouched.
- Nothing here reaches `today.md`'s renderer except the pending count, and no fixture files a term card. So the eight
  Python-written references cannot move either.

**Docs.** `docs/surface/anatomy.md` gains the fields: §3.17 for classes, and the cards section.

### D11. Sync, and no migration

*Rests on* `CLAUDE.md`'s sync invariants and Draft D's U6.
- **No new folder.** Every write lands in a note folder that already syncs (`ids.rs:23-24`): `courses/`, `tasks/`,
  `archive/`, `approvals/`, `commitments/`. Nothing writes `config/` (D5.2).
- **No change to what syncs.** `LOCAL_CARD_KINDS` is unchanged (`commitments.rs:27`), and so is sync's local-card reader
  (`sync.rs:452-551`).
  - `sync_keeps_every_local_card_kind_local` (`commitments.rs:6103`) and
    `the_servers_note_path_rules_name_every_note_folder` (`:6114`) pass untouched.
  - So do the server's note-path rules: `cloud/supabase/functions/_shared/sync_rows.ts`, and the migrations named
    `*sync_note_path_check*`.
- **No migration**, no cloud deploy, no new journal `via` (`journal.rs:34`), and no new run-record shape. The mail
  service's screen stays as it is (D5.5).
- **Two computers.**
  - Either one may settle a card. Each settlement re-checks the vault as it stands (D4.4, D6.3), so the second one
    writes nothing twice.
  - If both file a card before either syncs, the cards' paths differ (D4.1), and the withdrawal rules leave one (D4.2,
    D6.2).

### D12. What this spec assumes of v0.4.3 and v0.4.4

Each assumption is checked when the branch rebases on the release's tag. If one has moved, the task stops and reports.

**If T15 is late.** A1, A2, A8 and A9 are T15's (T-04). T15 ships in v0.4.3 only if draft D is signed, and T15's plan
reviewed, before v0.4.3's tag (the v0.4.3 note, §4 and §6 step 3, worktree `v043-note`). That note now names the
release T15 moves to otherwise: v0.4.4, failing that v0.4.6 (its §4, "If a signature comes too late"). This spec's rule
follows it:
- A1, A2, A8 and A9 are checked at the tag of the release that carries T15, not at v0.4.3's.
- Every task that builds on T15's code waits for that tag: C4 and C5 (A8), C14 (A1), C15a (A1 and A2, D5.1 step 2) and
  C15b (T15's control in `class.js`). A9 is Quinn's answer, not code, so it holds no task back; if it is answered the
  other way, D6.2 is reopened.
- If no release before v0.4.6 carries T15, v0.4.6 carries it first. T15 is then built under its own plan and by its own
  agents, ahead of C4, C14 and C15b in this release's train. It adds no signature to wait for, because v0.4.6 and T15
  both rest on draft D's (roadmap `:611`). It does add T15's plan review and build to this release's train.

Signed, 2026-12-02: Draft D is signed (§0), so the signature half of T15's condition is met; its plan review remains.

| # | From | The assumption | Used by |
|---|---|---|---|
| A1 | v0.4.3, T-04 plan change 1 | `CourseEntry.id` exists, taken from the note's `id:` | D5.1 step 2, D10 |
| A2 | T-04 plan, changes 2-4 | `set_fields` with `status` on a class note accepts only `active` and `archived`, and writes `status: archived` unquoted as the student | D5.1 step 2; the byte form D4.4 copies |
| A3 | v0.4.3 D8 | A class's colour follows its first `create` record. So classes added by `classes::add`, which writes one, sort after, and no colour moves | D5.1 |
| A4 | v0.4.3 T12 | Five new console commands. The console count at `app/tests/ui_shell.rs:300` reads 72 at `d550ea45` and 73 at `bf0e0ffb` (v0.4.2's F-24 adds `open_vault_folder`); v0.4.3 moves it on from 73 | C13's count (§3) |
| A5 | v0.4.3 T5, T9 | `ingest.rs` gains a run record, and `uid_claims` in `match_course_fields`'s first pass (its D11) | D5.3 to D5.6 rebase on them; D5.4 calls the matcher, whatever its first pass becomes |
| A6 | v0.4.3 T3 | `grades.rs` gains F-12 and F-13 in `CourseGrade` | D8 rebases on it |
| A7 | v0.4.2, merged | The Done list holds tasks only and reads `archive/` (`bf0e0ffb` `surface.rs:1880-1889`). Settled, not assumed | D6.3 |
| A8 | v0.4.3, T-04 plan | `commitments.rs` gains `check_course_status`, a separate function | D3.5 and D9 rebase on it |
| A9 | v0.4.3, T-04 plan, Q1 | Q1 is answered as recommended: a class ended by hand keeps its open tasks | D6.2 |
| A10 | v0.4.3 T13 (its D4, "Where it shows") | Settings → Sources has one read-only row for the LMS feed, shown when the vault has an address or an `ingest` run record, with no control, and no source has two rows | D5.1 step 5's action |
| B1 | v0.4.4 T7 | More console commands, so the count moves after A4 | C13's count |
| B2 | v0.4.4 D4.5, T5 | `propose_map_cards` and `write_map_card` keep their names and roles | D7 |
| B3 | v0.4.4 T9a | Settings → Sources rows for each site, in `carried/sources.js` | C15a's order in `sources.js` (§3.2) |
| B4 | v0.4.4 D5 | A homework login that lapsed over the break shows as a `login:<id>:<device>` heads-up | The January proof (§3.4); fixing lapsed sign-ins is v0.4.15's T-17 |
| B5 | v0.4.4 §6 | `scaffold.rs`: T6, then T10b, then this spec's change | C11 (§3) |
| B6 | v0.4.4 T4b | `engine/src/cloudmodel.rs` moves onto the credential interface (v0.4.4 spec `:1250`) | C8 rebases on it |

## 3. The build: tasks, agents, order, tests and proofs

### 3.1 Who does what

Agents follow Quinn's ruling of 2026-12-01, as the brief gives it: only the main session runs on Fable, and every
delegated agent runs on Opus 5.5 or below. The repo's table (`CLAUDE.md:127-134`) still reads otherwise in three rows:
`planner` on Fable at high (`:129`), `implementer` at high (`:130`) and `docs-keeper` at medium (`:133`). The change
that maps `planner` is PR #98, not merged yet.

| Agent | Model and effort |
|---|---|
| `implementer` | Opus 5.5, medium |
| `test-writer`, `console-ui`, `reviewer`, `integrator` | Opus 5.5, high |
| `contract-engineer`, `contract-reviewer` | Opus 5.5, xhigh |
| `docs-keeper` | Sonnet 5.5, high |
| `planner`, which writes this spec's plan | Opus 5.5, xhigh |

**Who reviews which diff.**
- `contract-reviewer` reads every diff marked **CR**. These touch a contract-list file, write vault bytes that become
  format, change the read model the oracle freezes, or save a credential-like value to the account.
- `reviewer` reads the rest.

TDD applies to every task: the test is written first and seen to fail. No task needs more than about 40 lines of code
written out in the plan.

| # | What | Files | Agent | Why that agent |
|---|---|---|---|---|
| C1 | D1 (`term::state`, `meetings_of`, `end_bound`) and D2.1 (`label_for_new`), all pure | new `engine/src/term.rs`; `engine/src/lib.rs` (one `mod` line) | `implementer`, CR | specified, deterministic engine code |
| C2 | D3's slug rule, with compact-code matching; `classes::note_text` (D2.2, D2.4, D2.6); `classes::add`, which first calls C3's `term::end_meetings` (D5.1 step 4, re-review N2), so `add` follows C3; D5.3's effective map and its per-item step; D5.4 | new `engine/src/classes.rs`; `engine/src/lib.rs` (one line) | `implementer`, CR | writes the new fields' bytes, off the contract list |
| C3 | `term::file_card`; filing and withdrawing the two cards (D4.2, D6.2); `settle_end` (D4.4); `settle_leftovers` with its two helpers (D6.3); `end_meetings` (D4.6); `restore_meetings` (D4.7) | `engine/src/term.rs` | `implementer`, CR | changes notes a vault already holds |
| C4 | D3.5 (a) and (b) | `engine/src/commitments.rs` | `implementer`, CR | changes which class a code means |
| C5 | The two arms in `transition_note`, and both kinds in the stamped-but-unmoved branch (D4.4, D6.3); all of D9, with `withdraw_asks` taking `today` | `engine/src/approvals.rs`; `engine/src/commitments.rs` (D9's four functions and their tests); `engine/src/cli.rs` (`:937` and `:1127` only) | `contract-engineer`, CR | `approvals.rs` is on the contract list, and D9's signature change reaches it through `withdraw_asks` (review I4) |
| C6 | `rank` runs C3's passes after `commitment_passes`, under the budget, with the warnings in `calendar` and the pending count in and out (D4.2) | `engine/src/cli.rs` | `implementer` | wiring |
| C7 | `ingest` reads the effective map, with its per-item step (D5.3); D5.6 | `engine/src/ingest.rs` | `implementer`, CR | shared with v0.4.3 and v0.4.5 |
| C8 | `judge` reads the effective map, with its per-item step, and offers current classes only (D5.5) | `engine/src/judge.rs`; `engine/src/cloudmodel.rs` | `implementer` | engine, specified |
| C9 | Current-first matching; `ended` (D8) | `engine/src/grades.rs` | `implementer`, CR | read model |
| C10 | The map card's suggestion (D7) | `engine/src/coursework.rs` | `implementer` | engine, specified |
| C11 | The wizard's notes get `term:` and `ends:` through `classes::note_text`; `CourseSeed.ends` (D2.5) | `app/src/scaffold.rs`; `app/tests/scaffold.rs` | `implementer`, CR | new-vault bytes |
| C12 | `Course.ends` from a Blackboard course's own date range, or its fetched term's (D1.2, D2.4) | `app/src/lms_link.rs`; `app/tests/lms_link.rs` | `implementer` | app, specified |
| C13 | Six console commands: `open_class_signin`, `capture_classes`, `close_class_signin`, `relink_school_calendar` and `add_classes` in a new module; `answer_leftovers` beside `answer_card` | new `app/src/new_term.rs`; `app/src/lib.rs` (one `mod` line); `app/src/commands.rs`; `app/src/main.rs` (`:270`); `app/tests/commands.rs`; `app/tests/handler_lists.rs`; `app/tests/ui_shell.rs` (the count only) | `implementer`, CR | `relink_school_calendar` saves a capability URL to the account. The handler lists are recounted by script, not by hand |
| C14 | D10's fields | `engine/src/surface.rs` | `implementer`, CR | the oracle freezes its output |
| C15a | The add flow (D5.1), and "Link your school calendar again" as an action on v0.4.3's LMS-feed row in Sources, not a new row (D5.1 step 5) | `app/static/js/pages/classes.js`; `app/static/js/carried/sources.js`; a `ui_*` test | `console-ui` | `app/static` |
| C15b | The leftovers card's **Review…** and its ticks (D6.3), and "Final" (D8) | `app/static/js/carried/deck.js`; `app/static/js/pages/class.js`; `app/tests/ui_deck.rs` | `console-ui` | `app/static` |
| C16 | Rollovers, end to end, on made-up vaults through `rank` runs (§3.3) | new `engine/tests/new_term.rs` | `test-writer` | written first, against C1 to C6's interfaces |
| C17 | The reference docs: `docs/surface/anatomy.md` (D10), `docs/reference/engine-commands.md` (`rank`'s cards and passes; `ingest`'s D5.6), `docs/reference/app.md` (commands, recounted), `HANDOFF.md` | those files | `docs-keeper` | last, after the merges |
| C18 | The merge train | every branch | `integrator` | after v0.4.4's tag |
| C19 | The two live proofs (§3.4) | none | the main session | no subagent holds a session |

### 3.2 What can be built now, what waits, and which files force an order

**Built now, on branches from `main`, and held (constraint 2, roadmap `:515-516`).** None of these files is edited by
v0.4.3 or v0.4.4, except `engine/src/lib.rs`:
- C1, C2, C3 (after C1), C12 and C16.
- C1 and C2 each add one `mod` line to `engine/src/lib.rs`, and so do v0.4.4's T2 and T4a (the v0.4.4 spec's task table,
  `:1247`, `:1249`, worktree `v044-spec`). No v0.4.3 task or plan edits it. Those two lines are a one-line merge after
  T2 and T4a, which `integrator` makes, so C1 and C2 stay built now and held.

**Built now, then rebased on v0.4.3's tag** (their files are v0.4.3's too). If T15 is late, C4 and C5 rebase on the tag
that carries it instead (D12, "If T15 is late"):
- C4: `commitments.rs` gains v0.4.3's `check_course_status` (A8).
- C5, after C3 and C4: `commitments.rs` as C4; `cli.rs` gains v0.4.3's T8.
- C6, after C5: `cli.rs`, after v0.4.3's T8 (one call in `rank`).
- C9: `grades.rs`, after v0.4.3's T3 (A6).

**Built now, then rebased on v0.4.4's tag** (review M2):
- C8: `cloudmodel.rs`, which v0.4.4's T4b edits (B6). `judge.rs` is not v0.4.4's.

**Waits for v0.4.3:**
- C7: `ingest.rs`, after v0.4.3's T9 and then T5. v0.4.5 shares the file too (roadmap `:642-643`), so whichever of
  v0.4.5 and this release merges second rebases.
- C14: `surface.rs`, after v0.4.3's chain T1 → T3's call → T8 → T11 (the v0.4.3 note, §3), and after T15's `id` in the
  release that carries T15 (D12, "If T15 is late").
- C15b: `class.js`, after v0.4.3's T4, v0.4.4's T9a, and T15's control in the release that carries it (D12). If T15
  ships in v0.4.3, that order is T4, T15, T9a. If it ships later, its place beside T9a is that release's merge order.
- C15a also waits for T15, whose `id` and value check D5.1 step 2 uses (A1, A2).

**Waits for v0.4.4:**
- C10: `coursework.rs`, after its T5.
- C11: `scaffold.rs`, after T6, and after T10b if it has merged (B5).
- C13: `main.rs:270` and the console count, after v0.4.3's T12, then v0.4.4's T7.
- C15a: `sources.js`, after v0.4.3's T13, then v0.4.4's T9a.

**Files that force an order inside this release:**
- `term.rs`: C1, then C3.
- `commitments.rs`: C4, then C5.
- `cli.rs`: C5's two calls, then C6.
- `engine/src/lib.rs`: C1 and C2 add one line each, after v0.4.4's T2 and T4a, which `integrator` merges.
- `onboarding.rs` is not edited. v0.4.4's §6 expected T-05 to edit it after its T6. If the plan finds it must, the edit
  follows T6.

### 3.3 Checks, tests, and gates

**Checks that are not builds** (roadmap `:1371-1373`). Each is one line in the January proof.
- **T-07.** Does the same feed link carry the next term? It is asked with step 0's script in January. If it does not,
  D5.1's step 5 is the path.
- **T-18.** Mail forwarding across a term. The backfill is a fixed 120 days with nothing term-based
  (`app/tests/ui_sources_mail.rs:366-371`). The check is that mail still arrives after classes are added.
- **T-19.** Billing across a break. v0.4.1 removes the pause, and the engine gates itself 72 hours after a lapse
  (`engine/src/entitle.rs`). The check is that the account is active and a slot runs every step.

**The tests.** Every test uses made-up classes, never a real one.
1. **The end date** (C1):
   - the later of `ends:` and the meetings wins;
   - an undated class is never listed;
   - a task due on D or later holds its class back, and only its class;
   - classes ending 12-12 and 05-14: on 12-13 the card lists only the first (review I2);
   - a vault whose only dates are in `state/calendar-series.json` has no dated class;
   - after a retake, last term's meeting written `CS 100`, or titled with that code, dates neither class (D1.1);
   - an ended, undated class's end bound is the day its status was ended;
   - the same vault, run twice, gives the same answer.
2. **The label** (C1):
   - it is the month of today;
   - drop/add joins the newest label;
   - once a class with that label is past its end, the label is new;
   - a new class whose `ends:` is after every labelled class's end takes a new label.
3. **The slug** (C2):
   - free gives the base;
   - taken gives `<base>-<term>`;
   - both taken gives `-2`;
   - a class still current with the same code gives no note, and a typed `CS 100` matches a current wizard class whose
     `code:` is the LMS id (review M5);
   - a lecture and its lab with one slug give one note, the first (D3.3 row 3);
   - a 60-character base keeps its whole suffix.
4. **The bytes** (C2, C11). A note made by `add` and by the wizard holds exactly `term: 2027-01`, and `ends: 2027-05-14`
   when known.
   - Neither value is quoted. The note keeps the maker's line endings.
   - There is one `create` record, as the student.
   - A note made before v0.4.6, with no `term:`, reads in every reader as it did.
   - Each card's frontmatter, from `term::file_card`, is pinned byte for byte, its list on one line.
5. **The term-end card** (C3, C5, C16):
   - it is filed once;
   - none is filed on day 1, or with no budget left;
   - after a rejection, those classes are never listed again;
   - a status the student set by hand is left off, and a wizard class whose status only its `create` record set is not;
   - the kind is not in `LOCAL_CARD_KINDS`;
   - an approve changes exactly one line per class, to `status: archived`, recorded `op: set` by `agent:knowlu.term`;
   - meetings get `until:`, except one the student set by hand;
   - a class re-dated meanwhile is skipped;
   - a moot card is withdrawn, and so is the later of two twins;
   - a card stamped `superseded` and not moved, of either term kind, is archived quietly with no warning (review I4);
   - a card withdrawn this run comes back out of the pending count, and the count stays right (review M10).
6. **Meetings** (C3, C16):
   - a class ended by hand has its meetings ended once, and a second run writes nothing (D4.6);
   - a hand-set `until:` is skipped;
   - end, then make current: each meeting's `until:` is back to its old value, a second run writes nothing, and a
     meeting the student edited after Knowlu ended it is left alone (D4.7; review I6);
   - end and retake in one add, with a title-only meeting: the old class's meeting is ended before the retake's note
     exists, and it never covers the retake (D5.1 step 4; re-review N2).
7. **The leftovers card** (C3, C5, C13, C15b):
   - each task is moved with one `delete` record;
   - `keep:` is honoured, and a done task is skipped;
   - an approved card with no `keep:` goes back to pending, with one warning (review I5);
   - a class ended by hand has its tasks offered (D6.2);
   - a task due after its class's end bound is not offered;
   - a card none of whose tasks is still active is withdrawn, and so is the later of two twins (review M7);
   - while a leftovers card is snoozed, no second card is filed (re-review N1);
   - after a reject, those tasks are never offered again; after a withdrawal, they can be;
   - an `ingest` run and a coursework run that see a moved task's uid afterwards create nothing;
   - in `ui_deck.rs`, a `term-leftovers` card front has no `data-verdict="approved"`.
8. **Codes** (C4, C5):
   - a retaken `CS100` maps to the new slug, with no warning, in a vault that also holds the wizard's `CS 100: cs-100`
     config line (review M4);
   - two current classes still drop the code, as today;
   - `course_key("cs-100")` means `cs-100`;
   - in a vault where no two notes share a code, every signature, the registrar hold, ask withdrawal and successor
     detection give what they give today, and the pin at `commitments.rs:8400-8404` passes;
   - a retake with no meetings gets an ask;
   - a calendar-dated class whose series has ended, and whose end date has passed, gets no ask (review I3);
   - a pending ask for a class that is then ended is withdrawn;
   - an expired class note covers nothing.
9. **The effective map** (C2, C7, C8):
   - it equals the raw map for a vault made by `scaffold::create_vault` from a two-course plan, and for a vault with a
     hand-made course note (review M6);
   - a retake's "CS 100" item goes to the new class;
   - with `cs-100` ended and no retake yet, a spring item due after `cs-100`'s end bound is created with no course, is
     never on the leftovers card, and lands on `cs-100-2027-01` after `add` (review I1);
   - with `cs-100` still current, the spring item lands on it as today, holds back only `cs-100`, and moves to the
     retake when the add flow ends `cs-100` and adds it;
   - a finals-week item of a current class dated only by its meetings keeps its class;
   - `judge` sends no ended class's slug, and `knows_course` refuses one.
10. **D5.4 and D5.6** (C2, C7):
    - an empty-course task that matches is given its class, and a hand-set one is not;
    - D5.4's writes are `agent:knowlu.term`, via `dashboard`;
    - a new class's past items go to `archive/` as `imported-past`, with the new log line;
    - a class that D5.4 gave a task to at `add` is still new at the next `ingest`, and its past items first seen there
      go to `archive/` (re-review N3);
    - a class whose note was made before the newest earlier `ingest` run, a vault with no `ingest` run record, a class
      with no note in `courses/`, and the first run behave as today;
    - the existing `sync_tasks` unit tests pass unchanged.
11. **Grades** (C9): when two notes share a code, the current class wins; `ended` is omitted when false.
12. **The map card** (C10): a suggestion naming an ended class becomes the current class with that code, or blank.
13. **The app** (C12, C13):
    - a Blackboard date range, and a fetched term's date range, give `ends`; a course with neither gives none, and the
      round-trip pin still sees four keys;
    - `capture_classes` and `open_class_signin` read the school from `config/campus.yaml`, never from the page;
    - `add_classes` writes notes as the student and refuses an empty list;
    - `relink_school_calendar` stores under the profile's own session, never the pending one;
    - each new command is in the console list and not in setup's;
    - the count is recounted.
14. **The pages** (C15a, C15b):
    - the add flow pre-ticks the classes that are over;
    - "Link your school calendar again" sits on the LMS-feed row, and Sources still has one row for that feed;
    - the leftovers card's front shows **Review…**, and its ticks send `keep:`;
    - an ended class reads "Final".
15. **References.** `surface_oracle.rs`'s three tests and every frozen-reference test pass unchanged. No fixture file
    changes.

**Gates.** `cargo build --workspace` and `cargo test --workspace`, with 0 warnings, and `ci.yml` green.

### 3.4 The two live proofs (the main session, against staging, DOM only)

Both run on a scratch profile and a scratch vault, never a live one. The scratch profile is removed afterwards.

**Which proof gates the tag.** v0.4.6 is tagged after Proof 1. Proof 2 is not a gate. It is a check after the release,
done by 2027-01-11, because spring classes are not in a feed until a school publishes them (T-07). This is the
roadmap's order: a core that ships before then is proven on made-up dates, and the run on a real fall vault "is repeated
in January, before the deadline" (roadmap `:1353-1356`, `:1380-1381`). So the tag can come "as soon as it can be"
(Draft D, D5). If the core is not ready until spring classes are published, Proof 2 runs before the tag as well. A
fault Proof 2 finds is fixed and released by 2027-01-11 (Draft D, D5).

**Proof 1, as soon as the core is built: a scratch vault with made-up dates.**
0. **The vault must be old enough** (review M8). `rank` files no card on the vault's first day (`cli.rs:942`), and asks
   start on its third day (`commitments.rs:3425-3428`). So the vault is a copy, made with
   `scripts\scratch-vault.ps1 -Source <vault>`, of a scratch vault whose first journal day is more than three days back,
   such as one kept from an earlier proof. Never a live vault.
1. The made-up classes go in through `write`: the classes by the add flow's typed codes, their meetings by
   `knowlu-engine commitments --confirm` (which writes as the student, journal first), and one open task through the
   console. The meetings carry `until:` dates a few days before today. One class has no meetings, and one class has an
   open task already past due.
2. A slot files the term-end card. It names the classes and the undated class. The main session approves it in the
   deck.
   - **Seen:** the classes sit under Not current, and their meetings are gone from the week.
3. The main session makes one class current again.
   - **Seen:** after the next slot, its meetings are back in the week.
4. The next slot files the leftovers card. The main session opens **Review…**, unticks one task and clears the rest.
   - **Seen:** one task stays on the list.
5. **Add this term's classes**, with typed codes, one of them a code just ended.
   - **Seen:** the retake's note is `<base>-<term>`, and the old class keeps its tasks.
6. Later slots file "when does it meet" cards for the new classes, two a day (`commitments.rs:3425`, `:3495-3496`).
   - **Seen:** with three new classes, two cards on the first day and one on the next.

**Proof 2, in January and before 2027-01-11: a copy of a real fall vault.** The copy is made with
`scripts\scratch-vault.ps1 -Source <fall vault>`, never on the live vault. The school sign-in is the vault owner's.
1. Count how many fall classes are dated, and how. That settles Draft D §5's open count.
2. The classes are proposed as ended, or the add flow pre-ticks them. The student confirms.
3. Last term folds away, and the leftovers card holds its tasks.
4. Spring classes arrive from the same sign-in, and nothing is typed again.
5. The feed's items, a homework site's mapping card, grades and asks arrive for the new classes.
6. The T-07, T-18 and T-19 lines (§3.3) are each checked once.

The PR says what was run and what was seen (roadmap `:1378-1381`).

### 3.5 What must not break

- **No note is parsed and re-dumped** (roadmap `:1384`). Every write goes through `write`, journal first:
  - a new note or card through `create`;
  - a changed field through one line, with `write_literals`;
  - a moved task or card through `delete`.
- **No term-start logic and no school's dates in code** (`:1384`, U1).
  - No month, season or term table is added, and nothing is named `term_start`.
  - `term:` is a label from the day the note was made.
  - `ends:` is the school's own date for one class, kept as data.
  - The registrar's table is untouched.
- **The status word is `archived`, for good** (`:1385`). It is written unquoted by both the console and the card.
- **Existing slugs and ids never change, and there is one vault.**
- **`course_key`'s other callers give today's answers** wherever no two class notes share a code (D3.5 (a)).
- **`rank` calls no model**, stays deterministic, and is never gated. Nothing here calls a clock inside a pure function.
- **The day's cap, and never on the vault's first day.**
- **Judge once:** no field the student set by hand is written, and a declined card is never re-filed.
- **Commitment proposals and the series file stay on the device.** `LOCAL_CARD_KINDS` and both tripwires are unchanged.
- **The frozen references are untouched.** These are the eight Python-written ones and the three read-model ones (D10).
- **No single-user assumptions.** No school, person, account or date in code, tests or fixtures. The school comes from
  the vault's own `config/campus.yaml` (D5.1).

### 3.6 The privacy page

No new words are expected.
- The new fields ride the vault copy the page already describes (`site/privacy.html:60-63`).
- The two cards are not the commitment questions that stay on the device (`:63`).
- Linking the school calendar again is the calendar link the page already covers (`:61`).
- So constraint 3's one privacy change per build is not used.
- `docs-keeper` confirms this against the page at the docs PR. If any new word is needed, the plan stops and Quinn words
  it.

## 4. Unverified, and the check that settles each

The reviewer starts here. Items r1 listed that the code now settles are closed in the last section.
1. **A Canvas course's end date.** Canvas's path has never run (`lms_link.rs:479-480`). *Check:* a Canvas account in a
   proof. Until then, v0.4.6 writes `ends:` only from Blackboard.
2. **How fall vaults write a meeting's `course:` (slug or code), and how many carry `until:`.** *Check:* Proof 2 counts
   them (Draft D §5).
3. **T-07: does the feed link carry the next term?** *Check:* step 0's script, in January.
4. **The v0.4.3 note and the T-04 plan are r2 drafts, and v0.4.4's spec is unreviewed**, so A1 to B6 may move. *Check:*
   at each rebase, and C18 checks them all.
5. **Do last term's books still appear in zyBooks and VHL?** (term inventory, "Not verified"). *Check:* Proof 2.
6. **Is `cloudmodel.rs`'s request body pinned by a test that lists slugs?** *Check:* C8 runs the module's tests first.
7. **Can the deck's Details panel hold a list of ticks?** `commitment-ask`'s answer form is the precedent
   (`deck.js:306-326`). *Check:* C15b reads it.
8. **Which helper names the profile's own session target** for `relink_school_calendar` (D5.1 step 5). `store_source`
   takes a target (`lms_link.rs:801-805`), and Task 18 passes the profile's own (`:798-800`). *Check:* C13 reads
   `onboarding::create_vault_in` and Task 18's `attach_in`.
9. **Does the mail service answer a class as a slug or a code?** (D5.5). *Check:* read `gmail-read`'s and
   `mail-process`'s output against `enrich.rs:909-914`.
10. **Does v0.4.3's LMS-feed row show for an account-held link with no `ingest` run record in its 14-day read?** (D5.1
    step 5, A10). *Check:* C15a reads v0.4.3's T13 as merged.

## 5. Questions that are Quinn's

Only what signed text cannot settle. Q1 to Q5 keep their numbers: Draft D cites Q2 (its cross-document read), and the
v0.4.4 spec cites Q3 (its D4.6 and §8 Q4). Q6 to Q8 come from the re-review. Each of them is applied in this spec as
recommended, and a different answer reopens the decision it names.

1. **The term label's form** (D2.1). It becomes part of file names, so it is asked now: a retake's file is
   `cs-100-2027-01`, and a class added in December for spring reads `2026-12`. **Recommend: `YYYY-MM`, the year and
   month of the day Knowlu makes the class's note, with drop/add joining the newest label.** *Why:* it holds no season
   or school dates, it sorts by time, and what it costs is only a label.

   Quinn, 2026-12-02: "Year-month (Recommended)"

2. **Sign `ends:` as Draft D's D2 now words it** (D2.4). Draft D (r3) adds to D2's signed sentence: "A class note made
   from the school's list may also carry `ends:`, the school system's own end date for that class, as a date: the
   class's own date, never a school's calendar in code." Its §6 item (2) carries it. **Recommend: sign it with D2, in
   those words or Quinn's own to the same effect.** *Why:* without `ends:`, a class taken from the school's list is
   dated only by its meetings, and meetings typed into a card have no end, so such classes would rarely be listed; §0's
   stop condition already says what other words would reopen.

   Quinn, 2026-12-02: "Yes (Recommended)"

3. **Which release adds a personal calendar link after setup** (D5.1 step 5). The roadmap gives F-26 whole to v0.4.4
   (`:609`). This spec takes only the school's feed, which a new term may need (T-07). The v0.4.4 spec now places the
   personal link at v0.4.8 and asks it here, once (its D4.6 and §8 Q4, worktree `v044-spec`). The other choice is
   v0.4.4, where the roadmap put it. Either way, the release that takes it saves a capability URL to the account, a
   Contract piece, and a student who skipped the link at setup waits for that release. **Recommend: v0.4.8**, the
   Calendar's first editing release, "add your own things" (roadmap `:613`). *Why:* the link is the student's own busy
   time on the Calendar and is pasted, not captured (`personal_calendar`, `app/src/onboarding.rs:446-448`;
   `paste_calendar_link` and `validate_for`, `app/src/lms_link.rs:883`, `:827-835`), so it has no January need and can
   reuse `relink_school_calendar`'s store.

   Quinn, 2026-12-02: "v0.4.8 (Recommended)"

4. **The final-mark fields** (D2.7): `final_pct:` and `final_letter:`, named now and written in v0.4.15. **Recommend:
   name them now**, as the roadmap asks (`:1657-1658`). *Why:* nothing writes them before v0.4.15, so that release's
   spec can still change them while no vault holds them.

   Quinn, 2026-12-02: "Name them now (Recommended)"

5. **Past-due tasks that the add flow files under a new class** (D5.4): keep them on the list, or archive them as
   `imported-past`? They reached the list before the class existed, with no class. A class added mid-term then brings
   its overdue items under its name, the student closes the stale ones by hand, and the gradebook already closes the
   ones handed in (`ingest.rs:1264`). Round 1 recommended archiving them (review M13); the re-review recommends keeping
   them, which reverses M13. **Recommend: keep them on the list.** *Why:* they were already on the student's list, and
   archiving them when the class is added would hide work the student may still owe without the student doing
   anything, which `ingest`'s own first-run rule calls the worse error (`ingest.rs:894-895`).

   Quinn, 2026-12-02: "Keep them on the list (Recommended)"

6. **Does a snoozed leftovers card hold back a second one?** (D6.2 condition 3; re-review N1) **Recommend: yes,
   "pending or snoozed", as D4.2's condition 3 has it for the term-end card.** *Why:* counting only pending cards lets a
   snoozed card start a loop that files and withdraws a card on every slot, charging the day's cap each time, or
   withdraws the snoozed card and loses the student's snooze.

   Quinn, 2026-12-02: "Yes (Recommended)"

7. **Ending a class and adding its retake in one add** (D5.1 step 4, D4.6; re-review N2). The re-review's other fix is
   that `term::meetings_of` give a shared code to the ended class for a meeting made before the current class's note.
   **Recommend: `classes::add` ends the ticked classes' meetings, as `agent:knowlu.term`, before it makes the retake's
   note.** *Why:* once the retake exists, a meeting that names the old class only by its code belongs to no class and
   quietly covers the retake, so last term's times block every week of the new one.

   Quinn, 2026-12-02: "Yes (Recommended)"

8. **What makes a class "new" for D5.6** (re-review N3). The re-review's other fix keeps "no task carries the slug" and
   says, with a test, that D5.4's attachments end a class's newness. The recommended rule holds whichever way Q5 is
   answered. **Recommend: a class is new when its note's `create` record is later than the start of the last `ingest`
   run.** *Why:* D5.4 runs first and would otherwise switch D5.6 off for the case D5.6 exists for, a new class's past
   items arriving at its first `ingest`.

   Quinn, 2026-12-02: "Yes (Recommended)"

**Settled since the re-review** (its "For Quinn" item 9, the edits it asked of other documents, as those documents read
now): Draft D's D2 carries the `ends:` sentence (Q2); the v0.4.4 spec's D4.6 and §8 Q4 place the personal link at
v0.4.8 and ask Q3 here; and the v0.4.3 note's §4 sends T15 to v0.4.4, failing that v0.4.6, and T16 to the first release
after draft A is signed (D12). Nothing there is left for Quinn to decide. *(Changed 2026-12-02: T16 no longer waits for draft A's signature; Quinn, 2026-12-02: "Build on my rulings, sign later (Recommended)", whose description read: "v0.4.4's sign-in panel and the Mac work are built and merged on what you have already ruled. Both amendment texts are written and signed in the pre-pilot pass.")*

## Review r1: what was done

One line per finding of `docs/reports/2026-12-01-v046-review.md` (I, M) and per item of the code fact-check (W: a claim
that was wrong; G: something missing).

- **I1** Applied in part. D5.3 gains a per-item step for lines naming an ended class, D5.4 also moves next term's
  agent-filed items off an ended class, D6.2 offers only tasks due on or before the class's end bound, and D1.1 defines
  that bound (with a fallback for an undated ended class). Tests 7 and 9. Not applied to current classes: there it would
  strip the class from every finals-week item of a class dated only by its meetings, and undo D1.4's held-back rule.
  That case is covered by D1.4, D5.1 step 2 and D5.4 instead.
- **I2** Applied. D1.4 decides each class on its own; the card is "These classes have ended" and names held-back classes.
  D2.1's exception also compares the new class's own `ends:`, because the review's wording alone would still let next
  term's classes added early join this term's label. Tests 1 and 2.
- **I3** Applied. D9 change 2. Test 8.
- **I4** Applied. C5 is `contract-engineer`, CR, and the stamped-but-unmoved branch gains both term kinds (D4.4). Test 5.
- **I5** Applied. D6.3's front shows Review…, and the engine returns an approved card with no `keep:` to pending. D6.1
  files the card without `keep:`. Tests 7 and 14. Cited at `deck.js:133` (the primary button) and
  `approvals.rs:1802-1806`.
- **I6** Applied. D4.6 names its actor, and new D4.7 restores `until:` from the journal. The restore writes as
  `agent:knowlu.term.restore`, so its own record is not taken for an ending write. Old Q5 is deleted (`VISION.md:44`).
  Test 6.
- **M1** Applied. D2.4 and D2.6 emit `ends:` as `Node::Date`. r1's §4 item 1 is closed.
- **M2** Applied. C8 is built now and rebased on v0.4.4's tag (B6).
- **M3** Applied. r1's §4 items 3, 5, 6 and 12 are closed (D5.1 step 1, D4.1, `ids.rs:23-24` with `:171`, D9). A4 now
  reads 72 at `d550ea45` and 73 at `bf0e0ffb`.
- **M4** Applied. D3.5 (b) ranks config lines by their slug's status. Test 8.
- **M5** Applied. D3.3 row 1 and D5.1 steps 2-3 compare compact codes. Test 3. Cited at `scaffold.rs:835`.
- **M6** Applied. D5.3 and test 9 use a vault made by `scaffold::create_vault` (`seed_writes` is private,
  `scaffold.rs:785`) and one with a hand-made course note.
- **M7** Applied. Tests for D4.6, D6.2 on a class ended by hand, D3.3 row 3 and the pending take-back. D6.2 gains a
  withdrawal.
- **M8** Applied. Proof 1 step 0 (an old enough scratch copy) and step 6 (two asks a day).
- **M9** Applied. `term::check_leftovers_answerable` and `term::keep_literal` (D6.3); D5.4's context is named.
- **M10** Applied. D4.2, "Where the passes run in `rank`".
- **M11** Applied. One `term::meetings_of` (D1.1). Its rule changed too: a code two class notes share dates neither,
  or a retake would be dated with last term's end.
- **M12** Applied. D4.5 gives `executor_ctx`'s precedent and D4.2's `human_edited` as the reason.
- **M13** Applied in part. D5.6's *Why* is corrected (`ingest.rs:798`, `:883`). Whether D5.4 archives the past-due tasks
  it files is not decided here: it is Q5, with a recommendation against.
- **W1** Applied. The header explains the two commits. `surface.rs` and `ui_shell.rs` are cited at `bf0e0ffb`. A7 and
  r1's §4 item 7 are settled.
- **W2** Applied. §0 names both v0.4.3 drafts as r2.
- **W3** Applied. D5.1 step 1 cites `lms_link.rs:228`, `:208-211` and `:705-750`.
- **W4** Applied, as M2.
- **W5** Applied, as M1.
- **W6** Applied, as M12.
- **W7** Applied. D4.4 cites `approvals.rs:1673-1839`, the `commitment-ask` arm and `:1835-1837`.
- **W8** Applied. D9's "Today" says what `ask_key` is and when a marker is written.
- **W9** Applied. D5.6 cites `ingest.rs:536` and `:540`.
- **W10** Applied. D1.2's Blackboard row says which classes stay undated.
- **W11** Applied. r1's §4 items 2, 5 and 12 are closed (D2.5, D4.1, D9).
- **W12** Applied. §3.1 says `CLAUDE.md:129` still reads Fable and that PR #98 is open; the brief's ruling is followed.
- **W13** Applied. §0 calls the 2026-10-02 line a recorded ruling in an amendment marker.
- **G1** Applied. All of D9 is C5's, with `withdraw_asks` taking `today`; §3.2's order follows.
- **G2** Applied. D3.5 (a) returns the compact form, and its callers are listed. Test 8.
- **G3** Applied, as M4.
- **G4** Applied as a decision. D5.5 keeps the mail screen as it is (no cloud deploy), with its reason, and §4 item 9.
- **G5** Applied. D9 change 3. Test 8.
- **G6** Applied. Card files are named by their own id (D4.1), and twins are withdrawn (D4.2, D6.2, D4.3, D11).
- **G7** Applied. D4.4 switches actor with `ctx.with_actor`, and D5.4 names its context.
- **G8** Applied, as I4.
- **G9** Applied. `term::file_card` (D4.1).
- **G10** Applied. D5.6 works out new classes in `run_lines_on`. `sync_tasks` passes an empty set, a class with no note
  is never new, and the step's output gains one line.

### Cross-document read

One line per item of the read across Draft D, the v0.4.3 note and its T-04 plan, and the v0.4.4 spec.

- **`ends:` has no signed sentence** (Draft D D2, D3). Changed. Q2 asks that Draft D's D2 and §6 carry a sentence for
  `ends:` (Quinn words it; an example is given) instead of a separate signature. D2.4's last line points to Q2. §0's
  stop condition treats that sentence as an addition and names the decisions it reopens if worded differently. Draft D
  still has to add the sentence; this document cannot.

  Signed, 2026-12-02: Draft D is signed as worded, with the `ends:` sentence in D2 (§0).
- **The personal calendar link has no owner** (v0.4.4 D4.6, §8 Q4). Changed. Q3 is now the single question to Quinn:
  which release adds it, with v0.4.8 recommended and v0.4.4 named as the other choice. No document names a release
  today. The v0.4.4 spec still has to replace its Q4 with the split and the release Quinn picks.
- **T15 and T16 have no release if their signature is late** (v0.4.3 §4, §6 step 3). Changed for T15. D12 gains "If T15
  is late": A1, A2, A8 and A9 are checked at the tag of the release that carries T15, and C4, C5, C14, C15a and C15b wait
  for it. If no earlier release carries it, v0.4.6 carries T15 first. §3.2 says the same for C4, C5, C14 and C15b. A8,
  C4, C5 and C15a are included because they rest on the same task. This spec does not depend on T16 directly, only
  through v0.4.4's tag. The v0.4.3 note still has to name where T15 and T16 go.
- **`engine/src/lib.rs` is not v0.4.6's alone** (v0.4.4 T2, T4a). Changed. §3.2 names it as a one-line merge after T2
  and T4a, and keeps C1 and C2 built now and held. Its order list says the same. No v0.4.3 task or plan edits the file.
- **D6.2 rests on T-04's open Q1.** Changed. D12 gains A9, used by D6.2. It is checked at the rebase on the tag that
  carries T15, which is v0.4.3's if T15 ships there.
- **Two rows for one source** (v0.4.3 D4, "Where it shows"). Changed. D5.1 step 5 and C15a put "Link your school
  calendar again" on v0.4.3's LMS-feed row, which is the school's calendar feed (`onboarding.rs:761`, `ingest.rs:1203`).
  D12 gains A10 for that row, B3 now says it sets C15a's order only, test 14 checks for one row, and §4 item 10 asks
  whether the row shows for a link with no recent run record. Where the row is absent, step 5 offers the action itself.
- **Which proof gates the tag** (Draft D D5, Q1). Changed. §3.4 says v0.4.6 tags after Proof 1, and that Proof 2 is a
  check after the release, done by 2027-01-11, as the roadmap orders (`:1353-1356`, `:1380-1381`). If the core is
  ready only after spring classes are published, Proof 2 also runs before the tag.

