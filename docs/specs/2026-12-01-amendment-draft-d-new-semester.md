# Amendment draft D: the new semester (r3, 2026-12-01, signed 2026-12-02)

2026-12-01. Round 1: `docs/reports/2026-12-01-draft-d-review.md`. Re-review:
`docs/reports/2026-12-01-draft-d-re-review.md`, verdict FAIL (one Important, N1). Open items applied as worded after the
re-review; not reviewed again.

**Status.** Signed by Quinn on 2026-12-02; the signed words are Amendment 2026-11-21d at the end of the cloud design, and what follows is the draft as it stood. A draft for Quinn's signature; the wording is Quinn's, and the signed text stands until Quinn signs. It
edits no signed file. **Size:** Contract (a vault byte format). **Waiting on it:** "End this class" (T-04, v0.4.3)
needs D1; the new-semester core (v0.4.6) needs all of it. Plan: `docs/plans/2026-11-21-v04x-to-v050-roadmap.md`
("roadmap", `:1137`, `:1231`, `:1316-1385`). Code is cited at `origin/main` `d550ea45`.

## 1. The rulings (Quinn, 2026-11-21)

Copied from the roadmap session's run ledger, a private file (`.superpowers/sdd/2026-11-21-v04x-roadmap/progress.md`),
by row time (UTC) and round. Numbers are the roadmap's (`:85-101`, `:173-177`).

| # | Row | Quinn's words | The controller's record (not Quinn's words) |
|---|---|---|---|
| 13 | 08:14, round 3, item (2), last two sentences | "That also just reminded me; we need to for starting a new semester. How that will behave within the app, etc." | "new scope: new-semester behaviour" |
| 17 | 08:44, round 4, item (2) (plan Q8) | "Yes, before spring starts (Recommended)" | "ships right after sites wave 1, ahead of the Calendar's editing releases; no start week given." |
| 18 | 08:44, round 4, item (3) (plan Q13-Q17) | "Approve all five (Recommended)" | "suggest-and-confirm detection from the classes' own end dates; reuse onboarding's source steps in the app, never a new vault; classes stay in courses/ marked ended, leftovers on one review card, grades read as final; a term field on class notes (Contract) with a term suffix on a retake; the status word is archived." |
| 38 | 09:29, round 11, item (1) | "Let's just try to get it done as soon as possible. Treat January 11th as the deadline, but I think we can push for the end of Thanksgiving Break, honestly" | The question as put: "plan Q22, the week spring classes start / the new-semester core's deadline". The roadmap's reading: "the week of January 11" (`:175-177`, `:2483-2484`) |

Ruling 18's five are the term inventory's recommendations (private, beside the ledger: `term-rollover.md`, "Questions
for Quinn", 1-5; "inventory Q*n*" below). Kept, not re-ruled: Quinn's marker of 2026-10-02 on the mail backfill, "No
term-start logic and no school's dates in code." (`docs/specs/2026-09-30-email-forwarding-design.md:2093`).

## 2. The one signed sentence that changes

**S1.** Ruling 18's "reuse onboarding's source steps in the app" ends the syllabus spec's choice 11 (a)
(`docs/specs/2026-10-05-syllabus-class-times-design.md:1156`), signed as decision 11 (`:1216-1217`). Inventory Q2's
steps include syllabi ("school sign-in for the class list, homework sites, registrar, syllabi"), so step 1 goes too.

| As signed (`:1216-1217`) | Proposed (**Quinn words this**) |
|---|---|
| "**LMS session:** step 1 runs only inside the wizard's sign-in, right after `capture_courses`; no LMS command in the console and no use of the kept grades profile." | "**LMS session:** step 1 runs only inside the wizard's sign-in, or the same sign-in when the app adds a term's classes, right after `capture_courses`; no use of the kept grades profile." |

At signing, decision 11 carries the new sentence in a dated marker (as the email spec's `:2093` does), and the three
passages that say the same, `:222`, `:263-271` and `:1156`, get a marker with no new words
(`docs/specs/2026-09-09-knowlu-cloud-design.md:440-442`). Their reason, no campus window from the console, is gone: the
console already opens the school's sign-in for the registrar (`app/src/main.rs:270`; `app/src/registrar.rs:4-7`).

## 3. The choices recorded with it

Bold sentences are the ones Quinn signs (**Quinn words this**). Ruling 18's five parts: D3 (detection, leftovers,
grades), D4 (onboarding's steps, one vault), D1 (kept in `courses/`, `archived`), D2 (term field, suffix).

**D1. The status word.** **"A class that has ended keeps its note in `courses/`, with `status: archived`. That word is
vault format from the day it is first written, and it is never renamed."** *Why:* inventory Q5 ("fixed permanently"):
frontmatter is a contract with existing vaults (`CLAUDE.md:64-65`), and a change card can already write the word
(`engine/src/approvals.rs:43-55`, `:555`). Until v0.4.6, T-04's plan keeps a hand-ended class's tasks as they are (its
Q1). **Recommend: sign.**

**D2. The term field, and a class's end date.** **"Every class note Knowlu makes from v0.4.6 on carries a `term:`
field, set when the note is created; a note without one stays valid. A class code taken again in a later term gets a
term suffix on its slug only when its slug is taken; the earlier note keeps its slug. A class note made from the
school's list may also carry `ends:`, the school system's own end date for that class, as a date: the class's own
date, never a school's calendar in code."** *Why:* inventory Q4: one slug is one file, with its grade notes filed under
it (`app/src/scaffold.rs:431-444`; `engine/src/grades.rs:263-266`), so a retake on the old slug would mix two terms.
The suffix keeps files apart, not class codes (§5). `term:` starts with v0.4.6, so notes the v0.4.3 to v0.4.5 wizards
make, and notes made by hand, hold none. `ends:` dates a class added from the school's list before its meetings do
(today that date is read only to hide ended courses, `app/src/lms_link.rs:607-627`). **Recommend: sign.**

**D3. Suggest and confirm, and the leftovers.** **"Knowlu proposes ending a class once it has passed its own end date
and nothing of the student's in it is still due, and marks no class ended until the student confirms. From v0.4.6 on,
an ended class's leftover tasks are offered on a review card, however the class was ended; their grade notes stay as
they are and read as final."** *Why:* what Knowlu noticed is proposed and waits (`VISION.md:45`). Each class is decided
on its own, so one long-dated class never holds back the rest, and a class that ends later, or is ended by hand, has
its leftovers offered too (the core spec's D1.4, D6.2). Ruling 18's "one review card" becomes one card at a time, so a
class that ends later is not held back. The end dates exist as a class commitment's `until:`
(`engine/src/commitments.rs:93`), the registrar's term-over rule (`engine/src/registrar.rs:605-611`) and D2's `ends:`.
A class with no end date is the core spec's. The card is the core's (T-08, roadmap `:1365`). **Recommend: sign (Q4,
Q5).**

**D4. One vault, onboarding's steps again.** **"A new term never makes a new vault. Its classes are added by running
onboarding's source steps again, inside the app."** S1 is this choice in the syllabus spec. *Why:* the account holds
one vault (`VISION.md:30-33`), and a second would split what past terms and the GPA read (roadmap `:1715-1716`). Today
the class-list commands are in the onboarding handler list only (`app/src/main.rs:181`, not `:270`), and class notes
are made only with the vault (`app/src/scaffold.rs:842`). **Recommend: sign.**

**D5. The deadline.** **"The new-semester core (v0.4.6) is released as soon as it can be, and by 2027-01-11."**
*Whose words:* "before spring starts" (17), "as soon as possible" and "January 11th" (38) are Quinn's; "the week of
January 11" is the controller's reading of 38 (Q1). Ruling 17's "right after sites wave 1" is the controller's record,
and ruling 38's "as soon as possible" overtakes it; the roadmap ships the core after v0.4.4 whether or not v0.4.5 has
tagged (`:1382-1383`). It names the date, not "the day spring classes start" (roadmap `:569`), which differs by
school. **Recommend: sign, with the day (Q1).**

## 4. Unchanged, and said so

- **U1.** The 2026-10-02 ruling: no new words, no marker. Its plan and two tests carry it
  (`docs/plans/2026-09-30-email-forwarding-plan.md:328-337`; `cloud/supabase/migrations/migrations_test.ts:1760-1772`,
  `app/tests/ui_sources_mail.rs:370`); the core stays inside it (roadmap `:1360`, `:1384`). Wider reach is Q2.
- **U2.** `VISION.md`: none. `:88-89` already reads syllabi "whenever a term starts"; `:40-51` is D3's rule.
- **U3.** `CLAUDE.md`: none. `:47-50` and `:64-65` already bind D1 and D2 (Q3).
- **U4.** The cloud design: no §1 decision or amendment reworded. D does not touch `:256`; draft C does (roadmap `:1136`).
- **U5.** The registrar ends a dropped course on its class commitment and writes nothing in `courses/`
  (`engine/src/registrar.rs:431-456`).
- **U6.** No frozen reference moves: no fixture holds a `courses/` note, and the read model omits an empty `courses`
  (`engine/src/surface.rs:2359-2363`).

## 5. Left to later documents, and unverified

**T-04's plan:** the bytes (a card quotes the word, `engine/src/approvals.rs:551`; the console does not,
`app/src/commands.rs:152`); a value check (the console refuses only a null status, `:223`, and writes an empty string
or any word); the undo; an `id` on the read model's class entry (`engine/src/surface.rs:2232-2248`). **Settled:** the
Done list. v0.4.2's S-02 (roadmap `:1190`) is merged (PR #99, at `bf0e0ffb`), and there `closed_task` keeps Done to
notes `ids::kind_for` calls a task, never a course (`engine/src/surface.rs:1876-1889` at `bf0e0ffb`).
**The core's spec:** what `term:` holds (never named `term_start`, U1); a class with no end date; the review card; the
class-list commands in the console list; which class a code means after a retake (the code table reads archived notes too and drops a code two slugs claim,
`engine/src/commitments.rs:686-704`, `:711-765`; `course_map` keeps a code's first slug, `app/src/scaffold.rs:446-468`).
**Draft C's or v0.4.15's spec's:** decision 11's "no use of the kept grades profile", which syllabi through the kept
school sign-in will meet (roadmap `:1590-1591`, `:1652-1655`). **Unverified:** whether the same feed link lists next
term's classes (T-07, roadmap `:1371-1372`); how many fall classes carry `until:` (counted in the core's proof).

## 6. Signature

> ## Amendment 2026-11-21d — the new semester: suggest and confirm, one vault, `archived`, `term:` and `ends:` on class notes, the deadline (Quinn's rulings of 2026-11-21) — **SIGNED by Quinn, 2026-12-02**
>
> Authority: Quinn's rulings 13, 17, 18 and 38 of 2026-11-21, recorded in the roadmap session's run ledger, a private
> file, and quoted in draft D's §1; Quinn's ruling of 2026-10-02, kept. Reviewed twice
> (`docs/reports/2026-12-01-draft-d-review.md`, `docs/reports/2026-12-01-draft-d-re-review.md`) and signed by Quinn on 2026-12-02 ("I sign Draft D as worded").
>
> (1) to (5): D1 to D5's sentences as Quinn words them, D2's with `term:` from v0.4.6 on and with `ends:`, D3's with
> each class ended on its own and, from v0.4.6 on, an ended class's leftovers. (6): S1, with its markers.

"**UNSIGNED**" becomes "**SIGNED by Quinn, <date>**" only on Quinn's own word, quoted as the cloud design's `:439` and
`:1253-1254` do; the block then joins the cloud design after Amendment 2026-11-17 (`:1234`).

## Questions that are Quinn's

Q1 to Q3 keep their numbers, which the core spec cites; Q4 to Q6 come from the re-review.

1. **The deadline: the day or the week?** Quinn: "Treat January 11th as the deadline". Plan Q22 asked for "the week
   spring classes start"; Quinn answered with a date. The roadmap plans for "the week of January 11", the controller's
   reading (roadmap `:175-177`). **Recommend the day.** It is the date Quinn named, and ruling 17 says "before spring
   starts". The week is not slack: the release and the January proof on a copy of a real fall vault (roadmap
   `:1353-1356`) both land by 2027-01-11. If signed, "the week" changes at roadmap `:255`, `:611`, `:638`, `:1117`,
   `:1382`, `:2194`, `:2289` and `:2363`, and the readings at `:175-177`, `:1323` and `:2483-2484` get a marker.

   Quinn, 2026-12-02: "The day (Recommended)"
2. **Does "No term-start logic and no school's dates in code" bind the whole product?** It is written about the mail
   backfill; the term inventory left its reach to Quinn. Product-wide it reaches one school's term months in code
   (`engine/src/registrar.rs:29`, `:53-58`, `:613-624`; plan ruling R1-f,
   `docs/plans/2026-09-26-commitment-model-phase3-plan.md:392`), and arguably rules that read a term's start or end
   from data (`engine/src/commitments.rs:3531-3542`; `engine/src/registrar.rs:605-611`, which D3 leans on;
   `app/src/lms_link.rs:561-627`). **Recommend: not in D;** signed now, it would contradict shipped code. Ask it with
   v0.4.15's registrar piece (T-14, roadmap `:1654-1655`); whether that piece takes the months out of code, the roadmap
   does not say.

   Quinn, 2026-12-02: "Not in this amendment (Recommended)"
3. **A `CLAUDE.md` line for a class note's status and term?** The roadmap's list has none (roadmap `:2427-2439`), and
   `CLAUDE.md:64-65` already binds both. **Recommend: none.** If Quinn wants one, Quinn words it, in T-04's PR (roadmap
   `:2423-2425`).

   Quinn, 2026-12-02: "No new line (Recommended)"
4. **Sign D3's leftovers sentence with "from v0.4.6 on"?** (re-review N1) The card arrives with the core (T-08,
   v0.4.6), but a student can end a class by hand from v0.4.3 (T-04). **Recommend: yes,** with D1's *Why* and §6's
   item (3) to match, as this draft now has them. It keeps D3 true in v0.4.3 to v0.4.5, where T-04 keeps a hand-ended
   class's tasks with no card, and it leaves T-08's card kind in v0.4.6.

   Quinn, 2026-12-02: "Yes, "from v0.4.6 on" (Recommended)"
5. **Leftovers on a card per class, one at a time, in place of ruling 18's "one review card"?** (N2) The controller's
   record of ruling 18 (§1, row 18) and roadmap `:1365` say "one review card"; the core spec allows one pending card
   at a time (its D6.2, condition 3), so a class that ends later gets its own. **Recommend: sign D3's per-class
   wording,** with its *Why* saying that this changes ruling 18's record, as it now does. A year-long class or a class
   ended by hand would otherwise hold everyone's leftovers back.

   Quinn, 2026-12-02: "Per class (Recommended)"
6. **The draft's length?** (I3) By the re-review's count, r3's lines 1-142 come to 1,883 words and §1-§5 to 1,485,
   against round 1's cap of about 800; "Review r1" below gives an older figure that the re-review found does not
   match. **Recommend: accept §1-§5 as they stand, and drop "Review r1: what was done" when the block moves into the
   cloud design.** The cites are what the re-review checked against the code, and the five signed sentences are bold,
   short and set apart, so they cannot be lost in the evidence.

   Quinn, 2026-12-02: "Accept it (Recommended)"

## Review r1: what was done

Review: `docs/reports/2026-12-01-draft-d-review.md`; FC = the code fact-check of the same round. Not part of the page
and a half.

- **I1** Applied. D1 holds only the status word; the leftovers and grades sentence is in D3, worded for a term; D1 says
  T-04's plan owns one class's tasks. D1 to D4 still cover ruling 18's five parts (§3's opening line); the block's
  (1) to (6) are unchanged in number.
- **I2** Applied. D5's second sentence is gone; *Whose words* carries the review's sentence.
- **I3** Applied in part. The evidence is folded into each *Why*, U1-U6 are one line each, §5 is one paragraph, and §6
  is the block and one line. The body is still about 1,600 words by line count, down from 1,852. The parts the review
  kept whole are about 700 of them, and r1's additions (M1, M5, M6, the fact-check) put back some of the cut. Getting
  to 800 would drop the cites the re-review checks.
- **M1** Applied: `:222`, `:263-271` (the paragraph ends at `:271`, not `:270`) and `:1156`.
- **M2** Applied: the question as put is in row 38; Q1 says Quinn answered a week with a date.
- **M3** Applied as worded.
- **M4** Applied: U4 as worded; §5 names draft C or v0.4.15's spec as the owner of the kept-profile clause.
- **M5** Applied as worded, in D3.
- **M6** Applied. The lines that say "the week" are more than four: `:255`, `:638` and `:2194` too, and the readings
  at `:175-177`, `:1323`, `:2483-2484`; Q1 lists all.
- **M7** Applied, in §5.
- **FC wrong 1** (Q2, "one table") Applied: Q2 names the term rules too; the recommendation stands.
- **FC wrong 2** (T-14 "would move those months") Applied: the claim is gone; Q2 says the roadmap does not say, and
  cites `:1654-1655`, where T-14 is.
- **FC wrong 3** (`commands.rs:223`) Applied with M7.
- **FC missing 1** (codes on a retake) Applied: D2 says the suffix keeps files apart, not codes; §5 gives the core
  spec the question with `commitments.rs:686-704`, `:711-765` and `scaffold.rs:446-468`. D2's signed sentence is not
  changed: it is ruling 18's slug rule, and a fix for codes is engineering, not a ruling.
- **FC missing 2** (Done list) Applied, in §5's T-04 list.
- **FC missing 3** (more syllabus passages) Applied for `:264-268` and `:270-271`, which `:263-271` covers. Not applied
  for `:281-282`: it says the onboarding list (`:107`) gains only `capture_syllabi`, which stays true; S1 adds a path
  in the app and nothing to that list.
- **FC missing 4** (D5 narrower than §5.12) Applied with I2.
- **FC missing 5** (tests pin the 10-02 ruling) Applied: U1 cites both; §5 says `term:` is never named `term_start`.

### Cross-document read

Against the core spec (worktree `v046-spec`, `docs/specs/2026-12-01-new-semester-core-design.md`), which decides from
D's sentences and reopens what cites any sentence signed in other words (its stop condition, `:61-62`).

- **X1** (D3 signed a term-level rule) Changed. D3's sentence ends each class on its own once it is past its own end
  date and nothing in it is still due, and offers an ended class's leftovers, however it was ended, on a review card:
  the core's §1 item 1 (`:66-68`), D1.4 (`:140-155`) and D6.2 (`:632-645`). D3's *Why* says so; §6's item (3) follows.
  I1's "worded for a term" above is r1's and stands as history.
- **X2** (`ends:` had no signed sentence) Changed. D2 carries `ends:` as a dated field from the school's list, the
  core's D2.4 (`:221-234`); D3's *Why* points to it in place of r3's unsigned suggestion; §6's title and item (2) name
  it. The core's §5 Q2 (`:1121-1125`) should then point to D2's sentence; that edit is the core spec's.
- **X3** (D2 signed `term:` on every note "from now on") Changed. D2 reads "from v0.4.6 on" and "a note without one
  stays valid", as the core's D2.3 (`:212-219`), D2.5 (`:236`) and C11 (`:866`) have it. The core's D2.5 quotes the
  old words ("every class note made from now on"); that quote is the core spec's to update.
