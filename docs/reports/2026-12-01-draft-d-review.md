FAIL

# Draft D (the new semester), review round 1

Document: `docs/specs/2026-12-01-amendment-draft-d-new-semester.md` (r2, uncommitted, worktree `draft-d` at `d550ea45`).
Mode: spec/plan, round 1 of 2. Line 1 is FAIL because the draft cannot be signed as written: three findings are
Important. Each one closes with the change stated below, and none needs a redesign.

## What holds

- **The rulings (brief 1).** Rulings 13, 17, 18 and 38 match the ledger rows (08:14, 08:44 and 09:29) word for word, and
  Quinn's words are kept apart from the controller's record. One gap is M2.
- **The signed sentence (brief 2).** The S1 quote matches syllabus spec `:1216-1217`, leaving out only the "11." number
  and "*Recommend yes.*". The proposal removes only "no LMS command in the console" and adds the add-a-term sign-in.
  Inventory Q2 supports that ("school sign-in for the class list, homework sites, registrar, syllabi"), and so does
  `VISION.md:88-89` ("whenever a term starts"). D1 to D5 are marked as Quinn's to word.
- **What the brief told the draft to narrow (brief 3).** All four widenings are handled:
  - The 10-02 sentence for the whole product is now Q2, recommended "not in D".
  - The registrar's month table (`engine/src/registrar.rs:29`) is now Q2.
  - The `CLAUDE.md` line is now Q3.
  - The three syllabus passages are markers that add no words, which is not beyond ruling 18. M1 adds two passages the
    list missed.
- **Coverage of the roadmap's row for D (`:1137`).** It is complete: rulings 13, 17, 18 and 38, choice 11 (a), the
  10-02 ruling kept, and `archived` fixed for good.
- **Code claims (brief 7).** Every one checked out at `d550ea45`:
  - `app/src/main.rs:181` (`lms_link::*`, onboarding list only) and `:270` (`registrar::*` in the console list);
  - `engine/src/registrar.rs:605-611` (`term_over`), `:29`, `:53-58`, `:646-657` and `:431-456` (writes only `until`;
    nothing writes to `courses/`);
  - `engine/src/approvals.rs:43-55` (`status` amendable in `courses`), `:551` (quoted), `:555` (`archived` admitted)
    and `:616-620`;
  - `app/src/commands.rs:152` (`status` not in `QUOTED`, so written unquoted);
  - `app/src/scaffold.rs:831-837` (no term and no date on a class note) and `:842` (the only place a class note is
    created);
  - `engine/src/commitments.rs:867-869`, `fmt.js:111-115` and `classes.js:100-107`;
  - `engine/src/surface.rs:2232-2248` (no `id`) and `:2359-2363`;
  - `app/src/lms_link.rs:607-627` and `:745`;
  - no `courses/` note in `engine/tests/fixtures/`.
- **Signature block (brief 6).** It follows the cloud design's form (`:798-804`, `:1234-1254`) and is left UNSIGNED.
- **Privacy (brief 8).** No friend, school or account is named.

## Findings

**I1. D1 makes every ended class get a review card, and v0.4.3 has none.** (§3 D1, lines 46-48)
D1's signed sentence says of any "class that has ended" that "Its leftover tasks are offered on one review card; its
grade notes ... read as final". D1 is signed before T-04, "End this class", in v0.4.3 (roadmap `:1231`, `:1244`). The
review card is T-08, in v0.4.6 (roadmap `:1365`, `:2095`). It is a new card kind in `approvals.rs`, on the contract list,
which the draft itself says in §5. v0.4.3's proof shows only "a class ended and shown under Not current" (`:1242`).
*Failure:* T-04 ships against signed text. A student who drops a class mid-term in v0.4.3 keeps its tasks, all active,
with the card that signed text promises nowhere. The other way out is worse: the contract-list card kind gets pulled
into T-04's one-page plan. Ruling 18's "leftovers on one review card" is about a term ending, not one class ended by
hand.
*Fix:* make D1 only "A class that has ended keeps its note in `courses/`, with `status: archived`. That word is vault
format from the day it is first written, and it is never renamed." Move the leftover and grades sentence to D3, worded
for the term: "When a term ends, its classes' leftover tasks are offered on one review card; their grade notes stay as
they are and read as final." In D1's *Why*, add that T-04's plan says what happens to a class's tasks when the student
ends one class by hand. Renumber the signature block to match.

**I2. D5's second sentence makes the core wait for sites wave 1, which the roadmap and D5's first sentence rule out.**
(§3 D5, lines 82-83)
The sentence reads: "If waiting for sites wave 1 would miss that date, it is released first." That makes waiting for
wave 1 the default. Sentence 1 says "as soon as it can be", which is ruling 38's "as soon as possible". The roadmap also
says the core "does not wait for v0.4.5" (`:1328`), ships "whether or not v0.4.5 has tagged" (`:1382-1383`), and lists
"Not v0.4.5" (`:611`). "Right after sites wave 1" is only the controller's record of ruling 17.
*Failure:* once signed, the amendment outranks the roadmap. A core that is ready before v0.4.5, with January 11 not yet
at risk, could be held back on signed text, and students lose days before spring.
*Fix:* delete sentence 2. In *Whose words*, add: "Ruling 17's 'right after sites wave 1' is the controller's record,
and ruling 38's 'as soon as possible' overtakes it. The roadmap ships the core after v0.4.4 whether or not v0.4.5 has
tagged (`:1382-1383`)."

**I3. The draft is more than twice the length the brief allows.** (whole document)
It is 1,852 words. The brief's cap is "a page and a half at most", about 800 words.
*Failure:* Quinn reads at checkpoints, and the five sentences to be signed sit inside three and a half pages of
evidence. That is how a sentence like I1's gets signed without being read.
*Fix:*
- Cut each *Why* in D1 to D4 to one sentence plus its cites. The code lists move into one evidence line under the
  decision.
- Cut each of U1 to U6 to one line.
- Fold §5 into a single "left to T-04's plan and the core's spec" line.
- Cut §6 to the block and the line about the signature word.
- Keep §1's table, S1's table, the bold sentences and the questions whole.

**M1. The marker list in §2 misses two passages that say step 1 runs only in the wizard.** (§2, lines 36-38)
Syllabus spec `:222` (the step table) reads "**Runs only inside the wizard's LMS sign-in** (§3.1)", with "Needs: The
wizard's live LMS window". `:267-268` reads "added to list :107 only".
*Failure:* after signing, the spec still says in two places that the console gets no step 1.
*Fix:* mark `:222`, `:263-270` (the whole paragraph) and `:1156`.

**M2. Ruling 38's row leaves out the question Quinn was asked.** (§1 table, line 18)
The draft says "None in the row", but the row frames the question as "plan Q22, the week spring classes start / the
new-semester core's deadline". That framing is the controller's, and it explains why the plan reads "the week".
*Fix:* put the framing in the right-hand column. Add to Q1: "Q22 asked for a week; Quinn answered with a date."

**M3. D2's sentence is untrue for every class note that already exists.** (§3 D2, line 56)
"A class note carries a `term:` field, set when the note is created" does not hold for any class note made before this
change, and it decides ahead of time the backfill that D2's own *Why* leaves to the core spec. The roadmap's "a rule
that changes notes a vault already holds" (`:1375`) points the other way.
*Fix:* "Every class note made from now on carries a `term:` field, set when the note is created; whether a note made
before gets one is the core spec's."

**M4. U4's "unchanged" goes stale when draft C signs.** (§4 U4, lines 97-99)
U4 says cloud design `:256` "stands", but draft C names `:256` as changing (roadmap `:1136`). S1 also signs "no use of
the kept grades profile" again. The kept school sign-in in v0.4.13 is meant for syllabi (`:1590-1591`), and T-16
(syllabi at a new term) sits in v0.4.15 on that sign-in (`:1652-1655`).
*Fix:* U4 says "D does not touch `:256`; draft C does." §5 adds one line: decision 11's kept-profile clause is draft C's
or v0.4.15's spec's to change.

**M5. D3's *Why* settles something §5 says is still open.** (§3 D3, lines 71-72)
"So a class with no end date is never suggested" reads as decided, while §5 leaves "a class with no end date" to the
core spec. The class's own end date from the school system is read and then thrown away (`app/src/lms_link.rs:607-627`).
*Failure:* students whose class notes carry no `until:` never get the suggestion, and the core spec inherits that as if
it had been signed.
*Fix:* "A class with no end date is the core spec's. One answer is to keep the school system's own end date for a class
when its note is made: it is the class's own date, not a school calendar in code."

**M6. Q1's reasoning lets the real-vault proof run after the release.** (Q1, lines 133-135)
"The week is room for the January proof ... not for the release" allows the proof on a real fall vault to happen after
the release. The roadmap puts it "before the deadline" (`:1355-1356`).
*Fix:* "The week is not slack: the release and the January proof on a copy of a real fall vault both land by
2027-01-11." Also list the roadmap lines that change if Quinn signs the day: `:611`, `:1117`, `:1382` and `:2289`.

**M7. §5 misstates what the console refuses.** (§5, line 108)
It says the console "refuses only an empty status (`:223`)". `app/src/commands.rs:223` refuses only `null`. An empty
string, or any other word, is written as given.
*Fix:* "refuses only a null status (`:223`); an empty string or any other word is written". This strengthens the case
for T-04's value check.

## For the re-review

Check that I1 to I3 and M1 to M7 are closed, that D1 and D3 still cover all five parts of ruling 18 after the split, and
that the signature block's numbering matches. Do not reopen §1's quotes, S1's wording or the code cites listed above.
