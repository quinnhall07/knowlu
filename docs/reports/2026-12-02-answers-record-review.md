# The record of Quinn's answers of 2026-12-02: review

Branch `docs/answers-1202`. Docs only. `reviewer` (Opus 5.5, high) read the first commit (`3240f9b1`) in spec/plan
mode and returned FAIL with one Important finding and five Minor ones, plus one point for Quinn (Q1). `docs-keeper`
(Sonnet 5.5, high) applied all six in `87e3c24a`. The main session then checked the Important fix (F1) and F4 by
reading the lines: `HANDOFF.md`'s "draft A, signed before v0.4.3" clause now carries its dated line, and no added
line calls Quinn "he". There was no second reviewer round.

Still open, for Quinn when v0.4.13 comes up (Q1): the roadmap's v0.4.13 row lists "draft C signed" as a need. The
answer names v0.4.4's sign-in panel and the Mac work, and says both texts are signed in the pre-pilot pass; it does
not name v0.4.13. The row is left as written.

---

FAIL

# Review: Quinn's answers of 2026-12-02 (3240f9b1, docs/answers-1202)

The commit records all seven answers correctly, but six places in the documents were missed and one question is left for Quinn. Mode: spec/plan, docs-only.

## What holds

- **Quotes:** Answers A to G are quoted exactly as given, each with "Quinn, 2026-12-02", in every place they appear.
  - A's label and description are quoted word for word.
  - The three CLAUDE.md edits are quoted by their labels and marked "not made yet".
  - G's description is quoted word for word.
- **No over-claims:**
  - The author did not stretch answer A to cover v0.4.13. The parked note's §5 and the roadmap's Draft C table cell both say that v0.4.13 is not settled.
  - The M-03 plan's one review is kept everywhere.
- **Older text:**
  - Signed texts keep their wording, with a dated line beside each: ruling 19, constraint 10, the drafts table, §5.4's amendment row, the M-03 plan's stop condition, and v0.4.3's §4 (given a second, governing paragraph).
  - The plan and note text that was rewritten (HANDOFF's "Parked until one pass" bullet, parked-note §4 and §5, and the v0.4.4 plan's status line and P1 header) was the controller's own reading, not signed text. Each rewrite says what it said before.
- **Scope:** 12 files, all under docs/ or HANDOFF.md. No code, CLAUDE.md, VISION.md or site/ file changed.
- **LF:** `git diff --check` is clean, and none of the 12 files contains a CR.

## Findings

1. **Important: HANDOFF.md:220** (§1, "Ruled, not yet signed").
   - "draft A, signed before v0.4.3" is left with no dated line, and the header refresh line does not mention this bullet.
   - HANDOFF is read first. A reader here sees T16, or v0.4.3's tag, gated on Draft A, which contradicts :39-43.
   - Fix: add a dated line saying that draft A is signed in the pre-pilot pass and v0.4.3's Mac rider no longer waits for it.
2. **Minor: sources spec :1573 (§8 Q2) and :1579 (§8 Q3).**
   - Q2 still says "The other Mac seams wait for Draft A either way … once you sign", and Q3 still says "v0.4.4 ships after Draft C's signature".
   - The new status paragraph says every such place carries a dated line; these two do not.
   - Fix: add one dated line under each question.
3. **Minor: v0.4.8 spec :889 and :897.**
   - The D-2 row still says "Waits for Quinn's word" and gives CLAUDE.md's commitments line to `docs-keeper`. The top paragraph (:8) and answer F give that edit to the main session.
   - Wave 1 still waits for Q1 and Q3.
   - Fix: add a dated line on the row. docs-keeper writes only the A19 line; the main session makes the CLAUDE.md line before E-2 merges.
4. **Minor: pronouns.** v0.4.4 plan :8 has "he answered it", and v0.4.3 note D12 (:326) has "his rulings". Quinn uses they/them; change them to "Quinn answered it" and "Quinn's rulings".
5. **Minor: sources spec :12-14.**
   - The status paragraph says T10a and T10b are read as not waiting, "which Quinn has not separately confirmed".
   - They are the Mac seams, which answer A's "the Mac work" covers, so the hedge only invites someone to keep them held.
   - Fix: drop the hedge.
6. **Minor: v0.4.7 spec :556-557 and :616.**
   - links.rs and task_links.rs are approved for the contract list, but nothing says whether the list edit comes before T1 (test-writer) and T2 (implementer) are built.
   - Fix: make the list edit the lane's first commit and give T1 and T2 to contract-engineer, with a dated line on the rows. Otherwise, leave it named for the v0.4.7 plan.

## For Quinn

- **Does v0.4.13 (the kept school sign-in) still wait for Draft C's signature?**
  - Where it shows: roadmap :618, :1136 (the "Signed before" cell), :1619 and :1625.
  - Answer A's description names only v0.4.4's sign-in panel and the Mac work. The dispatch's gloss, "no build task waits", is broader than that.
  - Recommendation: yes, v0.4.13 keeps waiting for Draft C. It asks for the school password, which the signed cloud design forbids today (`docs/specs/2026-09-09-knowlu-cloud-design.md:256`, `:699-700`), and building it unsigned would contradict signed text.

## Files

`HANDOFF.md`, `.../docs/specs/2026-12-01-sources-in-the-console-design.md`, `.../docs/specs/2026-12-02-calendar-own-things-design.md`, `.../docs/specs/2026-12-02-open-on-a-task-design.md`, `.../docs/specs/2026-12-01-v043-shown-design.md`, `.../docs/plans/2026-12-02-v044-sources-in-the-console-plan.md`, `.../docs/plans/2026-11-21-v04x-to-v050-roadmap.md`.
