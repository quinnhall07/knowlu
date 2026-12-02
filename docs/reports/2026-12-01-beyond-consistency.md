FAIL

# Cross-document read: drafts A and D, v0.4.3 note and plans, v0.4.4 spec, v0.4.6 spec (2026-12-01)

Spec/plan mode, one read across five documents written at the same time. Nothing was edited. Keys:

- **draft-d**: `docs/specs/2026-12-01-amendment-draft-d-new-semester.md` (r3, worktree `draft-d`)
- **draft-a**: `docs/specs/2026-12-01-amendment-draft-a-mac.md` (r2, worktree `draft-a`)
- **v043**: `docs/specs/2026-12-01-v043-shown-design.md` (r2), with `docs/plans/2026-12-01-v043-t04-end-this-class-plan.md` and
  `docs/plans/2026-12-01-v043-m03-macos-engine-job-plan.md` (worktree `v043-note`)
- **v044**: `docs/specs/2026-12-01-sources-in-the-console-design.md` (r2, worktree `v044-spec`)
- **v046**: `docs/specs/2026-12-01-new-semester-core-design.md` (r2, worktree `v046-spec`)

Line numbers are each file's own, as read in its worktree. Thirteen findings: 7 Important, 6 Minor, and no Critical.

## Important

**I1. Draft D's D3 signs a term-level rule, but v0.4.6 builds a per-class one.**
- draft-d D3 (`:56-58`, bold): "Knowlu proposes ending **a term** when the student's classes have passed their own end
  dates … When **a term** ends, its classes' leftover tasks are offered on **one** review card."
- v046 §1 item 1 (`:66-68`), D1.4 (`:140-155`) and D6.2 (`:632-645`) decide each class on its own: "A class that ends later
  … gets its own card when it does". A leftovers card is filed whenever an active task names any ended class, including
  a class the student ended by hand. So a term can produce several cards of each kind.
- What happens if both go ahead: Quinn signs a sentence that the build breaks as soon as it ships. v046's stop condition
  (`:61-62`) catches only "different words", so nothing reopens it.
- **Fix, in draft-d:** reword D3's bold sentence (Quinn words it) to match v046, for example: "Knowlu proposes ending a
  class once it has passed its own end date and nothing of the student's in it is still due, and marks no class ended
  until the student confirms. An ended class's leftover tasks are offered on a review card; their grade notes stay as
  they are and read as final." Carry the same change into §6's item (3).

**I2. v0.4.6 adds a second class-note field, `ends:`, that Draft D does not sign, and suggests signing it "with Draft D".**
- draft-d D3 (`:60-63`) only floats "keep the school system's own end date"; D2 signs `term:` as the one new field.
- v046 D2.4 (`:221-234`) makes `ends:` a vault-format field written by the wizard and the add flow. Its Q2
  (`:1121-1125`) says "Recommend yes, signed with Draft D or at this spec's review."
- What happens: if Quinn signs D as it stands, `ends:` has no signed sentence. If Quinn adds one at signing, v046's stop
  condition reopens the decisions that cite it.
- **Fix, in draft-d:** add a sentence (Quinn words it) to D2 and to §6, for example: "A class note made from the
  school's list may also carry `ends:`, the school system's own end date for that class, as a date; Knowlu never
  writes a school's calendar." **In v046:** Q2 then points to that sentence.

**I3. Draft D's D2, "every class note made from now on", is false between signing and v0.4.6, and false for a note the
student makes by hand.**
- draft-d D2 (`:50-51`, bold): "Every class note made from now on carries a `term:` field".
- v046 D2.5 (`:236`) and C11 (`:866`) first write it in v0.4.6. D2.3 (`:212-219`) treats a note without `term:` as
  valid, and that includes hand-made notes.
- What happens: every vault the v0.4.3 to v0.4.5 wizards create breaks a signed sentence. So does every hand-made class
  note, permanently.
- **Fix, in draft-d:** "Every class note **Knowlu makes from v0.4.6 on** carries a `term:` field, set when the note is
  created; a note without one stays valid."

**I4. v0.4.4 and v0.4.6 put the same question to Quinn with opposite recommendations, and the personal calendar link
ends up with no release.**
- v044 D4.6 (`:413-418`) and §8 Q4 (`:1376-1379`): "move **both** [the school feed and a calendar link] to v0.4.6".
- v046 D5.1 step 5 (`:512`) and §5 Q3 (`:1126-1129`): "the school's feed only". The personal link "moves to a later
  Settings release", which v046 does not name.
- What happens: Quinn gets the same choice twice with opposite advice. Whichever answer comes back, one spec is wrong,
  and the personal link has no owner.
- **Fix, in v044:** replace Q4 with v046's answer (the school feed moves to v0.4.6; the personal calendar link moves to
  a named later release) and drop the question. **In v046:** Q3 names that release, or it becomes the single question to
  Quinn.

**I5. v0.4.4's site rows do not say they replace the zyBooks and VHL rows that v0.4.3 adds.**
- v043 D4, "Where it shows" (`:157-164`): T13 adds a plain row for zyBooks and VHL, and says "v0.4.4's … zyBooks and VHL
  rows take over these two and a site never has two rows". It cites v044 `:430-440` and `:424-428`, which in v044 r2 are
  D5.1's text.
- v044 D6.2 (`:613`): "It gains one row per table row, **after the rows it has today**". "Today" here means `d550ea45`,
  which has only Blackboard, Google and school email. v044 never mentions v0.4.3's plain rows.
- What happens: built as written, Settings shows zyBooks and VHL twice once v0.4.4 lands.
- **Fix, in v044:** D6.2 and T9a say that each site-table row replaces v0.4.3 T13's plain row with the same `id`, and add
  that to §4's page checks. **In v043:** D4 cites v044 D6.2 and D1.1 by decision, not by line.

**I6. Nothing says where T15 (T-04) and T16 (M-03/M-04) land if their signatures miss v0.4.3's tag, yet v0.4.4 and
v0.4.6 depend on both.**
- v043 §4 (`:378-382`) and §6 step 3 (`:417-419`) let T15 slip ("If T15 does not ship, the PR says so"). T16 waits on
  draft A.
- Dependants:
  - v046 A1 and A2 (`:816-817`): `CourseEntry.id` and the `set_fields` value check.
  - v046 C14 (`:895`), whose chain ends at "T15's `id`".
  - v046 C15b (`:896`) and v044 wave 6 and its `class.js` order (`:1272`, `:1293`), which wait on T15.
  - v044 §4 (`:1051`): "v0.4.3's macOS engine job **is on main** before any of this merges".
  - v044 T10c (`:1259`).
- What happens: a late signature stalls v0.4.4's T9a and v0.4.6's C14 and C15b behind a task that has no release, and
  v0.4.4's tests rest on a CI job that may not exist yet.
- **Fix, in v043:** §4 names where each task goes if its signature is late, for example "T15 rides v0.4.4, and failing
  that v0.4.6; T16 rides the first release after draft A's signature". **In v044 and v046:** make A1, A2, C14, C15b, wave
  6 and §4's first sentence conditional on that rule.

**I7. Draft A's C3 line-ending rule is broken by v0.4.3's F-23 edit, and v0.4.4 edits config the other way.**
- draft-a C3 (`:119-121`, bold): "Each vault file is written with the line ending of the system that writes it".
- v043 D6 (`:190-192`) and §7 (`:435`) deliberately avoid `pystr` and keep the times line's own ending. On a Mac, a CRLF
  `config/runners.yaml` would therefore stay CRLF.
- v044 D4.2 (`:366-371`) rewrites `config/ingest.yaml` through `write_text` and cites C3 as its reason.
- What happens: two adjacent releases edit `config/` files in two opposite ways, and one of them breaks a sentence about
  to be signed.
- **Fix, in draft-a:** scope C3 to files Knowlu writes whole, adding "a one-line edit in place keeps the file's own
  ending". **In v043:** D6 cites C3 and says it is that exception.
  - The alternative is that v043 D6 adopts the system's ending, but that changes the byte promise in its F-23 plan.

## Minor

**M1. Draft A says its signature unlocks the credential interface; v0.4.4 builds it anyway.**
- draft-a §5 (`:161-162`) lists "credentials behind one interface, with a stub off Windows" as unlocked by the signature.
- v044 D12 (`:936`, `:942-945`) and Q2 (`:1363-1369`) build it either way. T4a, and every later wave, is blocked until
  one of the two answers comes.
- **Fix, in draft-a:** §5's bullet adds "(v0.4.4 builds the Windows half and the stub either way if Quinn answers its Q2
  yes)". §5 is not in the signature block, so this changes no signed words.

**M2. v0.4.4 treats the controller's record of ruling 18, and draft D's unsigned lift, as Quinn's settled words.**
- v044 D3.5 (`:291-292`) presents "reuse onboarding's source steps in the app, never a new vault" as what "Quinn ruled".
  D4.6 (`:416-417`) says "Draft D lifts that at v0.4.6".
- draft-d §1, row 18 (`:17`) shows that Quinn's words were "Approve all five (Recommended)", and that this phrase is the
  controller's record, still unsigned.
- **Fix, in v044:** label it "the controller's record of ruling 18, unsigned until draft D", and write "Draft D, if
  signed, lifts that".

**M3. The macOS image pin is handed to v0.4.4, which does not decide it.**
- The M-03 plan, change 3 (`:30-31`): "v0.4.4, which makes the job required, decides whether to pin it then."
- v044 D10 (`:846-847`): "its runner stays written literally, as `cloud-rls`'s is". That reads either way:
  `cloud-rls` pins `ubuntu-24.04`, while the job is written `macos-latest`.
- **Fix, in v044:** D10 states it: either it keeps `macos-latest` with the reason, or it pins a named image when the job
  becomes required, with `workflows.rs`'s pin changed to match.

**M4. Cross-references in v0.4.4 and v0.4.3 are stale.**
- v044 still reads v0.4.3 as r1:
  - D6.1 (`:607-611`) cites v043 `:57-70` for `source_reads`; it is D4, `:123-164`.
  - D10 (`:823`) calls the M-03 plan "draft r1".
  - §6 (`:1289-1290`) says v0.4.3's T12 "does not name" `ui_shell.rs`, but r2's T12 does (`:336`).
  - §6 (`:1297-1298`) and §7 items 1 to 3 leave "whether v0.4.3 adds a module in `app/src/lib.rs`" `unverified`. r2's
    T12 adds none.
- v043 D4 (`:162`) calls v0.4.4 "unreviewed"; it is r2 after review r1.
- **Fix, in v044:** re-cite v043 r2 and the M-03 plan r2, and close those items. **In v043:** drop "unreviewed".

**M5. v0.4.6's "built now" claim misses `engine/src/lib.rs`, which v0.4.4 edits too.**
- v046 §3.2 (`:879-881`): C1 and C2 are built now because "None of these files is edited by v0.4.3 or v0.4.4". But C1
  and C2 each add a line to `engine/src/lib.rs`.
- v044 T2 and T4a (`:1247`, `:1249`) also each add a `mod` line to that file.
- **Fix, in v046:** §3.2 names `engine/src/lib.rs` as a one-line merge after v0.4.4's T2 and T4a.

**M6. v0.4.6 rests on an open question in the T-04 plan without listing it as an assumption.**
- The T-04 plan's Q1 (`:146-149`) is still open: the tasks of a class ended by hand "stay on the list", with that
  recommendation.
- v046 D6.2 (`:644-645`) offers those tasks on the leftovers card because "T-04's confirm promises that a class's open
  tasks stay".
- v046 D12 (`:814-829`) has no row for that assumption.
- **Fix, in v046:** add an assumption row, A9: "T-04 Q1 answered as recommended: a class ended by hand keeps its open
  tasks", used by D6.2.

**M7. v0.4.6's relink control and v0.4.3's LMS-feed row could show the same source twice.**
- v046 D5.1 step 5 (`:511`) puts "Link your school calendar again" in Settings → Sources "after v0.4.4's rows".
- v043 D4 (`:157-160`) already gives the LMS feed its own read-only row, with the rule that "a site never has two rows".
- **Fix, in v046:** put the relink action on v0.4.3's LMS-feed row instead of adding a new row.

**M8. v0.4.6 does not say whether its release waits for the January proof.**
- draft-d D5 (`:71`): released "as soon as it can be, and by 2027-01-11".
- v046 §3.4 (`:1028`, `:1049`) runs Proof 1 "as soon as the core is built" and Proof 2 "in January", but never says
  which one gates the tag.
  - If Proof 2 gates it, the release cannot ship before January, which breaks D5's "as soon as it can be".
- **Fix, in v046:** state that the tag follows Proof 1 and that Proof 2 is a post-release check by 2027-01-11, or say
  why the tag waits for Proof 2.

## Checked and consistent

These all agree across the five documents:
- the `status: archived` bytes (unquoted, from both the console and the card);
- `CourseEntry.id` as v0.4.3's;
- the `surface.rs` chain T1 → T3 → T8 → T11 → T15, which C14 follows;
- `ingest.rs`: T9 → T5 → C7;
- `sources.js`: v0.4.3 T13 → v0.4.4 T9a → v0.4.6 C15a;
- `scaffold.rs`: T6 → T10b → C11;
- `main.rs:270` and the console count: 73 → 78, then +3, then +6, each recounted;
- `account.rs`'s queue;
- the shape of the macOS job and the move to required in v0.4.4;
- the Mac app-data folder, which draft A leaves to v0.4.4;
- `term:` never named `term_start`;
- the three read-model references and the eight frozen references untouched everywhere;
- the planner and agent models.
