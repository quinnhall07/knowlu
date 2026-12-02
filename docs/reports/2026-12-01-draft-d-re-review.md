FAIL

# Draft D, the new semester: re-review (round 2 of 2)

Document: `docs/specs/2026-12-01-amendment-draft-d-new-semester.md` (r3, unsigned), worktree `draft-d`, code at
`d550ea45`. Round 1: `docs/reports/2026-12-01-draft-d-review.md`. This round is the last; the hook does not allow
appending to round 1's file, so the re-review is this new file. What is still open is under "For Quinn".

Verdict FAIL: one Important finding (N1), which the revision brought in with X1. It is a one-phrase fix that Quinn can
make while wording D3. I3 is closed only in part.

## Round 1, finding by finding

| id | State | Note |
|---|---|---|
| I1 | Closed as asked; reopened as N1 | D1 now holds only the status word. X1 then rewrote D3 so that it covers a class ended by hand, which brings back the gap I1 was about (N1). |
| I2 | Closed | D5's second sentence is gone. *Whose words* carries the line about ruling 17 being overtaken by ruling 38, and cites roadmap `:1382-1383`. |
| I3 | Open in part | By `wc -w`, lines 1-142 (everything except "Review r1") come to 1,883 words, and §1-§5 alone come to 1,485. The draft's "about 1,600, down from 1,852" does not match that count. The signed sentences are now short, bold and set apart, which deals with the failure scenario (a sentence signed without being read). Length goes to Quinn (decision 5). |
| M1 | Closed | `:222`, `:263-271` and `:1156`. `:271` is the paragraph's last line and `:272` is blank, so the range is right. |
| M2 | Closed | Row 38 carries the question as it was put. Q1 says Quinn answered a week with a date. |
| M3 | Closed (superseded by X3) | |
| M4 | Closed | U4 says draft C changes `:256`. §5 names draft C or v0.4.15's spec as the owner of the kept-profile clause. |
| M5 | Closed (superseded by X2) | `ends:` is now in D2's signed sentence, and "a class with no end date" is left to the core's spec. |
| M6 | Closed, with one line missed (N3) | |
| M7 | Closed | At `d550ea45`, `app/src/commands.rs:223` refuses only `v.is_null()`. |
| X1 | Closed in draft D | D3 matches the core spec's §1 item 1, D1.4 and D6.2. That change causes N1. |
| X2 | Closed in draft D | D2 signs `ends:` as a date, which is what the core spec's D2.4 emits (`Node::Date`, unquoted). |
| X3 | Closed in draft D | "from v0.4.6 on" and "a note without one stays valid" match the core spec's D2.3, D2.5 and C11. |

Code cites in the changed sections, checked at `d550ea45`:
- `engine/src/approvals.rs:43-55` (`status` is amendable, `courses` is in `AMENDABLE_FOLDERS`), `:551` (`QUOTED_FIELDS` has `status`) and `:555` (`TASK_STATUSES` has `archived`).
- `app/src/lms_link.rs:607-627` (`current_courses_from_json`, which reads the end date and then drops it).
- `engine/src/commitments.rs:93` (`until`).
- `engine/src/registrar.rs:605-611` (`term_over`).
- `app/src/main.rs:181` (onboarding list) and `:270` (console list).

All of them say what the draft says.

## New findings

**N1. Important. §3 D3, signed sentence 2 ("An ended class's leftover tasks are offered on a review card"), with D1's
*Why*, line 47-48.**
- *Conflicts with:*
  - D3's own *Why* (`:63-65`): "a class that ends later, or is ended by hand, has its leftovers offered too".
  - The card ships only in v0.4.6 (T-08, roadmap `:1365`). The same draft says T-04 (v0.4.3) needs D1 (`:4`).
  - The T-04 plan (worktree `v043-note`, `docs/plans/2026-12-01-v043-t04-end-this-class-plan.md:52-53`, `:146-149`) keeps a hand-ended class's tasks on the list with no card until v0.4.6.
  - D1's *Why* says what happens to those tasks is "T-04's plan's". D3, which is signed, has already answered that.
- *Consequence if signed as written:* once the block is signed, every class a student ends by hand in v0.4.3 to v0.4.5 breaks a signed sentence. This is the same scenario as I1, and X3 was a breach of the same kind over the same releases. Reviewers of T-04 can only pass it by ignoring signed text, or else they push T-08's card kind (in `approvals.rs`, which is on the contract list) into T-04. If Quinn answers T-04's Q1 any other way (for example, clearing the tasks when the class is ended), D3 is broken for good for those tasks.
- *Fix:* do as D2 does. "From v0.4.6 on, an ended class's leftover tasks are offered on a review card, however the class was ended; their grade notes stay as they are and read as final." In D1's *Why*: "Until v0.4.6, T-04's plan keeps a hand-ended class's tasks as they are (its Q1)." Then add "from v0.4.6 on" to §6's item (3).

**N2. Minor. §3 D3 *Why*. The draft does not say that it moves off ruling 18's "one review card".**
- Ruling 18 as the controller recorded it (`:17`), and roadmap `:1365`, say "leftovers on one review card". D3 now says "a review card".
- In the core spec, cards come one at a time: D6.2 condition 3 allows only one pending `term-leftovers` card. A class that ends later gets its own card.
- *Consequence:* Quinn signs a change to something Quinn approved without being told it is a change.
- *Fix:* add to D3's *Why*: "Ruling 18's 'one review card' becomes one card at a time, so a class that ends later is not held back."

**N3. Minor. Q1, lines 129-130. The list of roadmap lines that say "the week" leaves one out.**
- Roadmap `:2363` also says "v0.4.6 ... due by the week of January 11 (ruling 38)".
- *Consequence:* if Quinn signs the day, one line of the roadmap's pilot row still says "the week".
- *Fix:* add `:2363` to Q1's list.

**N4. Minor. §5, T-04's list. The Done-list item is already settled on `origin/main`.**
- v0.4.2's change is merged (`bf0e0ffb`, an ancestor of `origin/main` `fd42a96d`). On that commit, `closed_task` in `engine/src/surface.rs` keeps Done to notes that `ids::kind_for` calls a task, and never a course. The T-04 plan already cites this (`:109`).
- *Consequence:* none to the product. The draft's "unless v0.4.2's S-02 ..." just reads as an open question when it is closed.
- *Fix:* drop the item, or say it is settled at `bf0e0ffb`.

## Follow-ups in the core spec (the core spec's to make, not draft D's)

These are noted so the core spec's stop condition (`:61-62`) does not reopen them when D is signed. Each passage below
quotes draft D in words the draft no longer uses:
- D2.4's last bullet ("Draft D signs only `term:` as a field, so this second field is Q2").
- D2.4's quote ("Draft D, D3: 'the class's own date, not a school calendar in code'"). That sentence is now in D2, and it reads "never a school's calendar in code".
- D2.5's quote ("every class note made from now on").
- §5 Q2.

All four should be updated to D2's r3 sentence before Quinn signs.

## For Quinn

1. **Sign D3 with "from v0.4.6 on" (N1).**
   - *Recommendation:* yes, and change D1's *Why* and §6's item (3) to match.
   - *Why:* this keeps D3 true in v0.4.3 to v0.4.5, where T-04 keeps a hand-ended class's tasks with no card, and it leaves T-08's card kind in v0.4.6.
2. **Leftovers on a card per class, one at a time, instead of "one review card" (N2).**
   - *Recommendation:* sign D3's per-class wording, and say in its *Why* that this changes ruling 18's record.
   - *Why:* a year-long class or a class ended by hand would otherwise hold everyone's leftovers back.
3. **The deadline: the day or the week (draft's Q1).**
   - *Recommendation:* the day, 2027-01-11, with the release and the January proof on a real fall vault both by then. Add roadmap `:2363` to the lines that change (N3).
   - *Why:* it is the date Quinn named.
4. **Does "No term-start logic and no school's dates in code" bind the whole product (draft's Q2)?**
   - *Recommendation:* not in D. Ask it with v0.4.15's registrar piece.
   - *Why:* signed now, it would contradict shipped code (`engine/src/registrar.rs:29`, `:53-58`, `:613-624`).
5. **The draft's length (I3).**
   - *Recommendation:* accept §1-§5 as they stand, and drop "Review r1: what was done" when the block moves into the cloud design.
   - *Why:* the cites are what this round checked against the code. The five signed sentences are bold, short and separate, so they cannot be lost in the evidence.
6. **A `CLAUDE.md` line for a class note's status and term (draft's Q3).**
   - *Recommendation:* none.
   - *Why:* `CLAUDE.md:64-65` already makes note frontmatter a contract that is never renamed.
