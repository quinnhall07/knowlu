PASS

# Draft D's entry after signing: check (2026-12-02)

Reviewer, spec/plan mode, one pass. Worktree `.claude/worktrees/draft-d`, branch
`docs/amendment-draft-d-new-semester`, HEAD `393c9d5e` (the unsigned draft). The entry is the uncommitted
working-tree diff against HEAD. Quinn's words of record: "I sign Draft D as worded" (2026-12-02).

No Critical or Important findings. Two Minor notes follow the checks; neither blocks the commit.

## (a) The cloud design: append-only, signed sentences exact

- `git diff` of `docs/specs/2026-09-09-knowlu-cloud-design.md` is one hunk, `@@ -1554,0 +1555,21 @@`: 21 lines added
  after the file's last line and none removed or changed. Amendment 2026-11-17 (`:1234`) was the last section, so the
  block joins after it, as draft §6 says.
- The heading is the draft's §6 heading with "**UNSIGNED**" replaced by "**SIGNED by Quinn, 2026-12-02**", in the form
  of the earlier signed headings (`:435`, `:1234`). The Authority paragraph carries the date and the quote
  ("I sign Draft D as worded") and names both review reports.
- Each of D1 to D5's bold sentences was matched as one literal pattern (the draft's line wraps read as a single
  whitespace) against both files: each occurs exactly once in the draft and once in the block, inside `**"..."**`.
  All ASCII; no curly quotes or lookalike characters.
- S1: the proposed sentence and the as-signed sentence each occur once in the block, inside straight quotes, and match
  the draft's §2 table exactly. The as-signed text also matches the syllabus spec's decision 11 at `:1216-1217`.
- Q6's "drop 'Review r1: what was done' when the block moves into the cloud design" holds: the block carries none of
  it.

## (b) The syllabus spec: markers only

Four lines change, each by one inserted marker and nothing else (`git diff --word-diff`):
`:222` (step 1's Reach cell), `:263` (the start of the `:263-271` paragraph) and `:1156` (choice 11's
recommendation) carry "*(amended 2026-12-02 — see Amendment 2026-11-21d at the end of
`docs/specs/2026-09-09-knowlu-cloud-design.md`)*", with no new words. Decision 11 (`:1217`) carries the dated marker
with the new sentence, quoted exactly, in the form of the email spec's `:2093`. The signed text of decision 11 is
left as it was.

## (c) The roadmap: "the week" becomes the day, plus the markers

The word diff removes exactly "the week of" at `:255`, `:611`, `:638`, `:1117`, `:1382`, `:2194`, `:2289` and
`:2363`, the eight places Q1 lists, and changes nothing else on those lines. Marker-only insertions are at `:177`
(the reading at `:175-177`), `:1324` (the reading begins at `:1323` and its sentence ends on `:1324`, so the marker sits
at the end of that sentence) and `:2484` (the reading at `:2483-2484`). The only "week of January" left is in the two
marked readings (`:175`, `:1323`) and the wrapped one at `:2483-2484`.

## (d) The draft: answers, title, blanks

The title (`UNSIGNED` becomes `signed 2026-12-02`), the two blanks at `:121` (the re-review's path; the date and the
quote) and six answer lines, one under each of Q1 to Q6, each preceded by a blank line. Nothing else changed.

## (e) Scope and endings

`git status --porcelain` lists only the four files above. No line of the diff carries a CR, and
`git ls-files --eol` gives `i/lf w/lf` for all four.

## Minor

- **M1.** `docs/specs/2026-12-01-amendment-draft-d-new-semester.md:117`: the draft's own §6 block still ends
  "**UNSIGNED**", and `:7` ("A draft for Quinn's signature") still reads as unsigned, while the title at `:1` says
  signed. (d) rightly keeps the diff to answers, title and blanks, and the cloud design is the record of what was
  signed, so this does not block. A reader who opens the draft lands on "UNSIGNED" first. *Fix, optional:* leave it; or,
  if the controller wants it to match, one later docs commit changes `:117`'s word to match the cloud design's heading.
  Nothing a signed sentence says would change.
- **M2.** `:161`: Quinn's answer nests straight double quotes ("Yes, "from v0.4.6 on" (Recommended)"). That is
  cosmetic and is a quote of Quinn's choice, so leave it as recorded.
