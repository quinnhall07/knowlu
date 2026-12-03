PASS

# Review, round 2 of 2: v0.4.12, the syllabus (the plan, re-cut)

**Document:** `docs/plans/2026-12-02-v0412-syllabus-recut-plan.md` on `docs/v0412-syllabus-recut` (untracked, 1,428 lines).
**Mode:** spec/plan, the last round. **Reviewed:** 2026-12-03. **Round 1:** `docs/reports/2026-12-02-v0412-syllabus-recut-review.md`.
**Result:** PASS with fixes. All 13 important and 5 minor findings from round 1 are closed. This round found 1 important
and 7 minor findings. Each is a local edit the controller can apply before wave 1. None needs a third round. Three of
them involve a choice, so they are listed under "For Quinn". Nothing was edited.

## Round 1's findings

| # | Closed? | Where it was closed |
|---|---|---|
| I1 | yes | F5 and T5 now put the pass after `enrich.rs:400` and before `judge_roster` (`:415-427`), with "at most 8 courses a run". T5t gains the nine-course case and the order case. Ledger row 22 records it. |
| I2 | yes | T6a now names `<stamp>_judge_syllabus.sql` and says it only adds. It gives all seven widened checks with their full word lists and keeps `judge_allowances.kind` at `('event')`. It names the `migrations_test.ts`, `judge_caps_test.ts` and `judge_pipeline_test.ts` cases that move. Ledger row 44 records it. |
| I3 | yes | A new task, T17c, adds the confirmed fields to `CourseEntry` and skips any that are absent. U1 reads only T17c's fields and the region. D16 adds `file` and `added`. |
| I4 | yes | U2 now carries all five codes. Accepted exams come from `your_week.commitments` and pending cards from `decisions.cards`, and the C15b line is gone. |
| I5 | yes | F16 and D14 take the mockup as the design, and question 4 asks only about the departures (one gap remains, M-b below). |
| I6 | yes | D6 and W1 state that the figure, the letter and the basis do not change, and W1t case (1) pins it. |
| I7 | yes | §5 now reads credits by a rule on the device, never by the model, and keeps T6b and T7a out of it. It also states the hash, G7, G10 and the validity rule. |
| I8 | yes, on round 1's terms | No feature task is labelled `integrator` any more. T15t and T16t are `test-writer`'s. Each `high` gives its reason. See M-d for this dispatch's narrower map. |
| I9 | yes | §7's table and file list are rebuilt from the four plans' own file tables, and "a current class" is now `classes::current_slugs`. |
| I10 | yes | Q-K is now its own question, question 9, recommended yes, and holds T5t, T5 and P3. T0a writes the amendment (§14 item 4). |
| I11 | yes | Question 8 quotes B2's answer word for word and says plainly that tagging first would reverse it. The note shows that answer was given before the steer (`parked-for-the-pre-pilot-pass.md:1-12`), so asking about it is fair. |
| I12 | yes | L1t case 9 is the deadline spec's example (a). Guard 2's reading (no grace for a rule that does not accept late work) is stated and sent to T0a. |
| I13 | yes | T4e names `an_approved_grading_card_adds_one_line_per_field_to_a_v046_class_note` on v0.4.6's exact bytes and fixes the form of `credits:`. Ledger row 41 records it. |
| M1 to M5 | yes | `HANDOFF.md:25-27` now holds three steers, as cited. The fourth steer is marked as a reading and asked as question 10. T2c names the backup pins. §16 items 2, 7, 9 and 11 are settled. §4 gains a "PR-2's close" section, and T9 names the shell list only. |

## The checks this dispatch named

- **The cap of 15.** It holds and has a named test. Ledger row 10, T4dt group B's sum-of-15 cases and stop 5 cover it.
  The filer still sits between `process_approvals` and `remaining_budget` (`cli.rs:493`, `:502-503`, both checked).
  T8a's short chain ends in `rank`, so its cards are counted under the same cap.
- **Judge once.** Ledger row 19 covers it, with T4dt's amend cases, T4ft's hand-set due and L1t case 6. T4t gains the
  parity case for a class time the student edited in v0.4.8.
- **`judge` judges; `rank` reads.** No task makes `rank` call a model. L1 reads only `late_policy` the student
  confirmed, by Quinn's ruling of 2026-10-23 (F14).
- **Contract list.** `approvals.rs` and `sync.rs` are edited only by T4e, which is assigned to `contract-engineer`.
  The sync test file is edited only by P2. `PRIVACY_VERSION` is touched only in §15. `journal::VIAS` is untouched,
  as the old plan says (`:2657`).
- **Migration.** It is named, it only adds, and no lane in flight adds a migration (none of the v0.4.3 to v0.4.8 plans
  names a `.sql` file).
- **The UI half.** It follows the mockup, and the departures are asked as question 4. Some additions are still not
  listed in that question (M-b).
- **Engine tasks against today's code.** Every cite I opened was exact (list at the end).
- **Fidelity ledger.** Rows 1 to 44, together with the old ledger, cover the signed decisions and the new pieces. The
  mockup departures are checked by T14b, not by a ledger row (M-b).
- **Credits.** Question 1 puts it to Quinn with a recommendation, and §5 says what happens on a yes and on a no.
- **Class-note bytes.** These are pinned by T4e's named case. T17c has a gap for `credits` (M-a).
- **No real data in tests or fixtures.** T1, T7a, stop 9 and ledger row 8 hold this. The live proof is the one open
  gap (I-a).
- **Rulings applied as given.** Rulings 7, 8 and 11, Q-B, I-3, the B2 answer and the steers are quoted, not re-asked.
  The one new design claim is in G0 (M-c).
- **Roles.** These match the dispatched map except for four `high` levels (M-d).

## Important

**I-a. The live proof would put a real class's identity, gradebook categories and grade figures into a public PR.**
*Where:* §11, the run's setup (plan `:1137-1139`) and steps 1, 6 and the PR line (`:1141-1142`, `:1150`, `:1160`).
*Conflicts with:* `CLAUDE.md` rule 1 and the user-level rule against copying a real class, grade or schedule into a
repo or report. `scripts/scratch-vault.ps1:5-6` only copies an existing vault (`-Source` is required), and the plan
does not say which vault the copy comes from. *If executed as written:*
1. The main session copies the only vault on the machine.
2. For W1 to apply weights (D6), every scored gradebook category must match a syllabus category by name. For T2b's
   identity part to match, the syllabus must also carry the class's course code and term.
3. So the "made-up" syllabus has to repeat a real class's code, term and category names.
4. The PR then records what was seen at steps 1 and 6: a real class's "Needed on the rest" before and after.

Stop 9 only guards the working tree, and the PR body is outside it. *Fix:* build P10's vault from made-up classes and
made-up `grades/` notes, as v0.4.8's proof builds its own scratch vaults. Keep the seed outside the tree. Add one line:
the PR text and the checkpoint screenshots (`:1239`) name no real class, grade or schedule.

## Minor

**M-a. T17c's "not a mapping, skip" rule would always skip `credits`.**
*Where:* T17c, `:639-646`; U1, `:722`. *What happens:* `credits` is a bare number (§5, `:853-854`). If Quinn says yes
to question 1, the implementer applies "skipped when ... the value is not a mapping" to all four fields. `credits`
never reaches `CourseEntry`, and U1's credits line never draws. T17c's three cases cover only the mapping fields, so
nothing fails. *Fix:* say that `credits` is skipped unless it is a number in T4e's form, and add one T17c case for it.

**M-b. Question 4 does not list everything U1 and U2 add, and T14b checks for "no other" departures.**
*Where:* question 4, `:1336-1337`; D14, `:381-383`; T14b, `:798`. *Not listed:*
- U1 opens policies and their quotes in the right panel (`:726`).
- U2 draws a row per code (for `duplicate`, a row naming the matched note).
- U2 has a count line for `needs-date` and past items, and an "N waiting in Decisions" line (`:740-749`).

None of these is in the mockup or in the list. U2 also draws a `duplicate` row when the matched note is a task, even
though U2's own rule (`:750`) keeps Dates from repeating what Due shows. *What happens:* T14b checks "D14's departures as
built and no other", so it either fails PR-2 on these or lets through additions Quinn was never asked about. *Fix:* add
these to question 4's list of additions, and say whether a `duplicate` row that matches a task is drawn.

**M-c. G0's list of "already decided" points includes two that are not decided.**
*Where:* §8 G0, `:1036-1039`. *Conflicts with:* `VISION.md:134-139` says grades raise priority "a little" and
"never dominate the order". It does not say grades never move a task ahead of an earlier deadline. "Only where W1
could apply them (D6)" depends on question 2, which is not answered. *What happens:* G0's planner treats both as
settled, the note limits grade share to tie-breaks, and Quinn signs a rule they never chose. *Fix:* move both points
into G0's open questions, each with a recommendation.

**M-d. Four `high` levels and one item in question 10 do not fit this dispatch's map.**
*Where:* the header row for `implementer`, `:63`; T4a, `:471-474`; T4f, `:533-535`; T9, `:686-687`; T10b,
`:701-703`; question 10, `:1370`. *Conflicts with:* the dispatched map gives `implementer` `high` only where a silent
error could leak a credential or move money. The plan uses `CLAUDE.md:142-143`'s broader test, which also counts vault
bytes and student data. T4a and T4f cite vault bytes. T9 and T10b cite student data, though both run inside a
signed-in school session, so a credential reason is available. Question 10 also recommends Fable for "this plan's
re-review", which has now run on Opus. *What happens:* four dispatches run at a level the map does not give them.
This costs money; it does not risk correctness. *Fix:* see "For Quinn" item 3.

**M-e. T6a: the model-pin tests know only six kinds.**
*Where:* T6a, `:584-598`. *Conflicts with:* `migrations_test.ts`. The `PinKind` type and `PIN_KINDS` (`:1253-1255`),
the kind list in `lastModelPinBlocks`' regex (`:1275`) and `currentMaxTokens`' seed regex (`:1983`) all name six kinds.
`telemetry/handler.ts:55`'s `JUDGMENT_KINDS` names three. *What happens:* T7b pins the syllabus model with
`update models ... where kind = 'syllabus'`, and no test reads that row. A wrong price, precision or `max_tokens`
passes CI and reaches the `monthly_spend` sum. *Fix:* T6a adds `syllabus` to the pin tests' kind lists, and states
that a syllabus judgment takes no telemetry label (or adds it to `JUDGMENT_KINDS`).

**M-f. Question 9 does not say what is built if Quinn says no.**
*Where:* question 9, `:1360-1366`; D3; wave 0, `:1057`. *What happens:* on a no, T5t, T5 and P3 are free to start,
but the only briefs they have describe the yes path. A builder then invents how the signed "plain `judge` runs the
pass" path interacts with the gate. *Fix:* one line for the no: the pass runs in a plain `judge` as the spec signs
it, and P3 is still the only `Accepted` check, or whatever Quinn's answer implies. Q-K's places then leave T0a.

**M-g. Two lanes that land before this plan change what U8 and T4f rely on.**
*Where:* U8 and §16 item 7, `:787-790`, `:1297-1300`; T4f, `:520-535`; stop 4, `:1172`. *What changes:*
- v0.4.3's T15 adds a `status` check inside `set_fields_inner`. v0.4.8's A-1 adds two literal routes there
  (`docs/plans/2026-12-02-v048-calendar-own-things-plan.md`, A-1's row in its file table). "Settled" is true of
  today's code only. *What happens:* "Still doing it" on a late task of an archived or ended class is refused by
  T15's check, and the group's button fails silently.
- After v0.4.4 and v0.4.7, `credstore.rs`, `site_table.rs`, `links.rs` and `engine/tests/task_links.rs` are on the
  contract list (v0.4.7 plan `:36`, `:89-90`). T4f's adoption sits next to v0.4.7's `link` writer
  (`links::with_link_line`). *What happens:* an implementer edits `links.rs` to make an adopted task carry the
  feed's link.

*Fix:* re-open §16 item 7 as a check after T15 and A-1. In T4f, say the adopted task gets its link from v0.4.7's
backfill on the next ingest, and that T4f does not edit `links.rs`.

## For Quinn

Round 1 is closed, and these are the only choices left in this round's findings. The plan's own ten questions (§17)
stand as written.

1. **The live proof's vault (I-a).** *Recommend:* a made-up vault with made-up classes, grades and syllabus, built
   outside the repo. The PR and the screenshots name nothing real.
2. **The grade-share limit (M-c).** Should grade share be allowed to move a task ahead of one with an earlier
   deadline? *Recommend:* leave it open for G0's note to propose, and decide when the note comes to you. Do not fix it
   in this plan.
3. **Effort for T4a, T4f, T9 and T10b (M-d).** *Recommend:*
   - T4a and T4f at `medium`, as the map gives. R1, `contract-reviewer` and `reviewer` are the check.
   - T9 and T10b at `high`, with the reason restated: each runs inside a signed-in school session.
   - Drop "this plan's re-review" from question 10.

## Cites checked (all exact unless noted)

Engine:
- `enrich.rs:377-380`, `:400`, `:415-427`, `:435-436`, `:441-442`, `:451-452`, `:458-459`
- `backup.rs:20-25`, `:311-316`, `:318-328`, `:324`, `:326`, `:330-338`
- `ingest.rs:77-81`, `:107-111`, `:633-651`, `:649`, `:762-764`, `:901-905`, `:929`, `:960`
- `yamlemit.rs:198-199`
- `surface.rs:1488-1500`, `:1605-1611`, `:1686-1695`, `:2309-2325`, `:2434-2445`
- `commitments.rs:855`, `:1475-1484`, `:1499-1502`, `:1514-1515`, `:1537-1540`, `:3008`, `:5198-5200`, `:5261-5281`
- `ranking.rs:170-176`; `judge.rs:373`, `:410`; `cloudmodel.rs:394-403`
- `approvals.rs:43-55`, `:2607`; `sync.rs:365`, `:2036`, `:2046`; `journal.rs:34`
- engine `main.rs:179-200`

App:
- `account.rs:25`; `scheduler.rs:56-58`, `:976-979`; `commands.rs:149`, `:213-216`, `:333-335`, `:542`
- app `main.rs:181`, `:270`; `onboarding.rs:272`; `lms_link.rs:706`; `scaffold.rs:839`
- `home.js:7`, `:228`, `:246`; `tasks.js:3`; `details.js:167`, `:465`; `deck.js:38`, `:72`
- `ui_week.rs:100`, `:108`; `ui_classes.rs:107-109`

Cloud:
- `20261002000200_mail.sql:188-203`; `20261020000200_event_allowance.sql:22`
- `20260911000100_judgment_service.sql:103`, `:113`; `20260911000700_eval.sql:9`, `:31`
- `judge_caps_test.ts:11`, `:24-25`; `judge_pipeline_test.ts:423-425`
- `migrations_test.ts:1789`, `:1847-1857`, `:1867-1889`, `:1903-1923`, `:3409`, `:3427`

Site:
- `privacy.html:68`, `:235`; `site.rs:343-355`

Documents:
- `HANDOFF.md:25-27`; parked note `:25-28`
- v0.4.6 plan `:209-218`, `:226`, `:594`, `:765`; v0.4.4 plan `:643`
- v0.4.3 spec `:82-86`, `:103-107`, `:340-341`; v0.4.0 design `:92-94`, `:101`
- deadline spec `:129`, `:270-275`, `:639-642`
- syllabus spec `:443-446`, `:832-846`, `:878-880`, `:1172`, `:1674-1677`
- onboarding draft `:625-629`; `VISION.md:134-139`; old plan `:110-128`, `:2244-2245`, `:2657`

None was wrong.
