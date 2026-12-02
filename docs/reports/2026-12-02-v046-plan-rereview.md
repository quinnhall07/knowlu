FAIL

# v0.4.6 plan re-review, round 2 of 2

**Document:** `docs/plans/2026-12-02-v046-new-semester-core-plan.md` (draft r2, untracked in worktree `v046-plan`,
branch `docs/v046-plan` at `86672c5d`). **Mode:** spec/plan, round 2 (the last). **Reviewer:** `reviewer` (Opus 5.5,
high). **Date:** 2026-12-02. Round 1: `docs/reports/2026-12-02-v046-plan-review.md` (FAIL, I1 to I4, M1 to M9).

**Verdict:** FAIL, on two Important findings. Every round-1 finding is closed, and the fixes broke nothing I could
find. One new Important finding comes from round 1's own fix to R1 (N1). The other (N2) is in C13, a section round 1
passed. I report it because it puts a calendar link, which works like a password, at risk of being saved to the wrong
account. Both are text fixes to the plan, and neither reopens a decision. There is no third round, so everything open
is listed under "For Quinn", each with a recommendation.

## Round-1 findings: all closed

| Finding | Closed by | Checked against |
|---|---|---|
| I1, the merge waits on a parked signature | §4's "The chain behind that tag" (`:236-244`); wave 7 and C18 (`:259`, `:835-836`) wait for v0.4.4's T2, T4a, T4b, T5, T6, T7 and T9a, not its tag; §11 Q1 (`:1085-1095`) gives the go-first rules and the trigger "v0.4.4 cannot tag" | v0.4.4 spec on main: D12 at `:1004-1005`, the task table at `:1310-1318`, the wave table at `:1328-1337`. None of those seven tasks waits on Draft C. T4a waits on Draft A "or §8 Q2 is answered yes", and Quinn answered yes (`:1560-1566`). Only T9b and T10a to T10c wait on a parked draft, and C18 needs none of them |
| I2, Q2's premise | §11 Q2 (`:1096-1112`), §6 step 0 (`:929-933`) and the §10 row (`:1072`) | `site/privacy.html` on main: `:61`, `:80`, `:82`, `:102`, `:104` and `:118` say what the plan says they say |
| I3, Proof 2's record | §6 "What Proof 2's record holds" (`:886-890`) and §8 (`:1017-1018`) | — |
| I4, group 7 had no owner | C16 (`:785-792`) and C10 (`:612-616`); C3 and the ledger say so (`:460-462`, `:860`) | `ingest.rs:820-823` skips a uid found in `archive/`, whatever its status. `coursework.rs:456-463` does the same. `archived_note_is_left_alone` is at `coursework.rs:2767-2782`, with `status: done`. `write::delete` keeps the frontmatter (`write.rs:576-578`). `run_lines` (`ingest.rs:1166`) is not gated, because the gate lives in `main.rs:447` |
| M1 | P1 is marked done; main is cited for the amendment | The amendment on main, `docs/specs/2026-09-09-knowlu-cloud-design.md:1556-1575`, matches the plan's cite. Sentences (1) to (6) are at `:1565-1575` |
| M2 | §3 (`:204-206`), C2a (`:402-403`) and C11 (`:630`) | `app/src/scaffold.rs:839` is the body text quoted |
| M3 | C5 (`:506-514`, `:527`) | A search for the four functions and `withdraw_asks` finds every caller named in C5 and no others: `commitments.rs:891`, `:3502`, `:3585`, `:3635`, `:5294`, `:10777`, `:10791`, `:10801`; `approvals.rs:1924`, `:6214`, `:6216`, `:6237`; and `cli.rs:937` and `:1127`. None is in `app/` |
| M4 | C4 (`:475-484`) | `Table::claim`'s sticky `dropped` set is at `commitments.rs:686-705` |
| M5 | Every plan question is written "§11 Qn". The bare `(Q5)`, `(Q6)` and `(Q8)` at `:416`, `:436` and `:556` are the spec's answers, as the ledger defines | — |
| M6 | §6 Proof 1 step 0 (`:899-905`) and wave 0 | `scripts/scratch-vault.ps1:10` copies `state`, so the journal, and with it the vault's first day, survives the copy |
| M7 | R1 (`:330-335`) and §7 item 8 | — but see N1 |
| M8 | Anatomy cited `:525` here, `:543` on main; §9's actor row | `docs/surface/anatomy.md:525` here; on main, `:527` (§3.17) and `:543` |
| M9 | C15a, C15b, C16 and C17 each say "No contract-list file" | — |

## What holds

- **Traceability.** Every ledger quote of the signed amendment matches main word for word. That covers sentences (1)
  to (6), including "proposes … marks no class ended until the student confirms". The §5 answers Q1 to Q8 (spec
  `:1204-1269`) are applied as given:
  - Q7: `add` ends meetings before it makes the retake's note (`:221`).
  - Q8: "later than the start of the newest earlier `ingest` run" (`:555-556`), which is the spec's "last `ingest` run".
  - Q3: the personal calendar link is not in this release.
  - Q5: past-due tasks stay on the list.
  - Q6: "pending or snoozed".

  Draft D's U6 (`:98`), Q1 (`:133`), Q3 (`:151`) and Q4 (`:156`) are cited at the right lines in `draft-d`. No ruled
  question is asked again.
- **The steer.** No task edits `site/terms.html` or `site/privacy.html`. §7's "Not a stop" and C17's privacy read
  stop nothing. §9 lists the published and signed sentences this release affects. Nothing waits on an account count,
  a notice period, an unsigned draft or a wording.
- **Vault bytes and `write`.** Every write still goes through `create`, `write_literals` or `delete`, with the
  journal first. No note is parsed and re-dumped, and nothing is written to `config/`. No frozen reference is
  regenerated: §7 item 2 makes a moved reference a stop.
- **Roles.** The §2 table matches the map exactly, and nothing delegated runs on Fable. C5 goes to
  `contract-engineer` and `contract-reviewer`, both at xhigh.
- **Parallel files.** In every wave, no two tasks edit the same file.

## Important

**N1. R1 sends a read-only agent to a "real account", and the code already answers R1. The answer is a slug in at
least one setup.**
*Where:* R1 (`:315-335`), in particular "Which form they take in a real account, and what Gmail's reader does, R1
reads" (`:325-326`) and "The answer goes into the ledger row for R1" (`:328`); §7 item 8 (`:968-969`).
*Conflicts with:*
- review check 7, and the user-level rule never to copy Quinn's real classes into a repo or report (this repo is
  public);
- the standing rule that live and production reads belong to the main session (counts only, and production only
  after Quinn authorises it in the browser);
- the code itself.

`mail-process`'s `knownCourses` (`cloud/supabase/functions/mail-process/index.ts:157-187`) falls back to the account's
judgments' `fields.course` from the last 120 days whenever no synced `courses/` note has a `code:`. Those values are
slugs: `judge` knows a course only as a slug (`engine/src/judge.rs:425-427`), and the model is sent slugs
(`engine/src/cloudmodel.rs:350-355`). A **This computer only** account syncs no `courses/` note
(`site/privacy.html:61`, main), so for that account the mail service always answers with a slug, and an ended
class's slug stays in the list for 120 days.

*Failure scenarios:*
- `explorer` is dispatched as written. It holds no session, so it either returns "unknown" and R1 never settles, or it
  uses the production connector available in this environment to read `judgments.fields.course`. Its answer is then
  written into the ledger row: real course codes in public history.
- Even if R1 is read correctly, §7 item 8 fires partway through the release. C21 is then planned late, as a
  `contract-reviewer` task, on the critical path to 2027-01-11. Proof 2 runs as This computer only (§11 Q2). Its T-18
  mail check is therefore exactly the slug case. Before any spring item has been judged, a January mail about a
  retaken class is filed under the ended class's slug.

*Fix:*
- Record R1's answer from the code now: a code when the account syncs class notes that have `code:`, and a slug
  otherwise.
- Plan C21 now, as R1 already describes it: device-side, reusing `lines_for(due)`, with `contract-reviewer` and a test
  in `new_term_add.rs`.
- Drop the "real account" read. If any live read is kept, it is the main session's, on staging, and it records the
  form only (code, slug or LMS key) and never a value.

**N2. C13 cannot meet "never uses `PENDING_TARGET`" without editing `app/src/lms_link.rs`, and that file is not in its
list.** *(New in this round. It is in a section round 1 passed, and it is reported because a calendar link, which
works like a password, is at stake.)*
*Where:* C13 (`:678-684`, files `:698-707`, tests `:710-713`). The spec's C13 row (spec `:931`) has the same
omission.
*Conflicts with:* the code.
- `capture_calendar_link` (`app/src/lms_link.rs:397`) ends in `finish("lms_ics", …)`. `finish` stores the link
  under `crate::account::PENDING_TARGET` (`:843-847`).
- The reader it needs, `capture_steps`, is private (`:446`).
- `PENDING_TARGET` is the single machine-wide target `knowlu/pending/session` (`app/src/account.rs:32`). It is not
  scoped to a profile.

So "the link comes from the open window, as `capture_calendar_link` reads it" can only be built in one of two ways:
- by calling `capture_calendar_link`, which saves the link under the pending session first;
- by changing `lms_link.rs`, which C13 does not list.

C13's planned test checks a pure helper's target. It cannot see a save made inside `capture_calendar_link`.

*Failure scenario:* the implementer keeps to C13's file list and calls `lms_link::capture_calendar_link` from
`relink_school_calendar`. On a machine where another profile's onboarding was left half-done, a pending session is
still stored. The student's school feed link is then saved to that other account, and then saved again under the
student's own target. Every test passes. On a clean machine, the first save fails quietly (`stored: false`). Either
way, D5.2's "never uses `PENDING_TARGET`" is broken unseen.

*Fix:*
- Add `app/src/lms_link.rs` (and `app/tests/lms_link.rs`) to C13's edited files. C13 already follows C12, which also
  edits that file (wave 4), so no parallel collision arises.
- Split the window capture so that the store is passed in, as `finish_with` (`:858`) already allows:
  - a `pub(crate)` reader returns the found link;
  - `capture_calendar_link` keeps calling `finish`;
  - `relink_school_calendar` calls `finish_with` with a store bound to `account::session_target(profile_id)`.
- Add a test that the window path's store closure is the session target, not only the pasted path's.
- C13's reviewer stays `contract-reviewer`.

## Minor

**m1. C15a drops the spec's "after a school sign-in" from the pre-tick rule.**
*Where:* C15a (`:745`), "pre-ticks a class when its `ends` is before today, or when `still_listed` does not name
it".
*Conflicts with:* spec D5.1 step 2 (spec `:509-510`): "After a school sign-in, it is also pre-ticked when the school's
current list no longer carries its code".
*Failure scenario:* a student at a school with no curated LMS types codes (`lms_link.rs:231-233`), so
`capture_classes` never runs and `still_listed` is empty. By C15a's rule every current class is pre-ticked as over.
That includes a year-long class that continues, and one tap of confirm archives all of them.
*Fix:* "after a school sign-in, also when `still_listed` does not name it; with typed codes, only the end date
pre-ticks". Add that case to test group 14 in `ui_new_term.rs`.

**m2. `note_text` does not say where `status`, `term:` and `ends:` go.**
*Where:* §3 (`:201-207`), C2a (`:402`) and C11 (`:629`).
*Conflicts with:* nothing yet, but these bytes become vault format the first time they are written.
- `note_text(title, name, slug, code, term, ends)` takes no status.
- C11 lists today's order (`title`, `name`, `slug`, `code`, `status: active`) without placing the two new lines.
- The spec does not place them either (D2.6).

*Failure scenario:* C2a pins whatever order the implementer picks, for example `term:` between `code:` and `status:`.
C11 adopts it, and that order ships in every new vault. A later reader written against the plan's listed order then
has nothing to point to.
*Fix:* state the order: `title`, `name`, `slug`, `code`, `status: active`, `term`, then `ends` only when present,
then the body. Pin it in C2a.

## Cites spot-checked against the code (all hold)

- **Engine, this worktree.**
  - `commitments.rs`: `:216`, `:459-463`, `:475`, `:594`, `:686-705`, `:890-891`, `:907`, `:2529-2537`, `:2915`,
    `:2925-2927`, `:3425`, `:3495-3496`, `:3502`, `:3562-3564`, `:3574`, `:3585`, `:3623`, `:3635`, `:4011`, `:5294`,
    `:5359-5366`, `:8400-8404`, `:10777`, `:10791`, `:10801`, `vault_day` at `:1608`.
  - `cli.rs`: `:122-124`, `:451`, `:625-633`, `:937`, `:942`, `:958`, `:963`, `:967-973`, `:1127`.
  - `approvals.rs`: `:1423`, `:1903`, `:1924`, `:6214`, `:6216`, `:6237`.
  - `ingest.rs`: `:209`, `:270`, `:820-823`, `:1166`.
  - `coursework.rs`: `:456-463`, `:2767-2782`.
  - Others: `write.rs:284`, `:576-578`; `judge.rs:56`, `:425-427`; `enrich.rs:126`, `:909-914`; `models.rs:133-153`,
    `:311`; `weekcal.rs:192-193`, `:303-305`; `registrar.rs:29`, `:53-58`; `cloudmodel.rs:350-355`;
    `engine/tests/surface_oracle.rs:38-40`; `engine/tests/evening_rank.rs:51`.
- **App, this worktree.** `scaffold.rs:520`, `:719`, `:752`, `:823-844`; `commands.rs:161-165`, `:177-180`,
  `:185-200`, `:361-373`, `:379-406`; `state.rs:263-264`; `grades.rs:329-337`; `registrar.rs:142`, `:183`;
  `lms_link.rs:208`, `:223`, `:228`, `:397`, `:446`, `:463-466`, `:545-559`, `:569-572`, `:706`, `:801`, `:826`,
  `:843-847`, `:858`.
- **Main (`d3374b64`).**
  - App: `account.rs:107`, `:1031`; `main.rs:181`, `:241`, `:263-265`, `:270`; `app/tests/ui_shell.rs:300` (73).
  - Engine: `surface.rs:1488`, `:2309`, `:2343`.
  - Site: `site/privacy.html:61`, `:63`, `:80`, `:82`, `:102`, `:104`, `:117`, `:118`, `:197`.
  - Docs: the v0.4.4 spec at `:997-1005`, `:1310-1318`, `:1328-1337`, `:1555-1566` and `:1618-1630`; the T-04 plan
    at `:57-58` and `:69`; the cloud design at `:1556-1575`.
- **Cloud and docs, this worktree.** `mail-process/index.ts:81-87`, `:157-187`; `_shared/judge_validate.ts:351-353`;
  `docs/reference/engine-commands.md:158`; `docs/reference/app.md:8-10`.
- **Draft D (`draft-d`).** U1 (`:26`), U6 (`:98`), Q1 (`:133`), Q3 (`:151`), Q4 (`:156`).

## For Quinn

These are the decisions still open after the last round. Each one is a text change to the plan; none changes a
ruling.

1. **Plan C21 now (N1)?** The mail service answers with a class's slug for any account on This computer only, and
   Proof 2 runs that way. **Recommendation: yes.** Add C21 now: device-side, `contract-reviewer`, with a test. Drop
   R1's real-account read. *Why:* the code already settles R1. Waiting for it would make a stop on the critical path
   in late December, and the read itself risks putting real course codes into a public file.
2. **Let C13 edit `lms_link.rs` so that the relinked link is never saved under the pending session (N2)?**
   **Recommendation: yes,** with the store passed in through `finish_with` and a test on the window path. *Why:*
   otherwise the only way to build it saves a calendar link, which works like a password, under a target that belongs
   to no profile.
3. **Apply m1 and m2 without another round?** **Recommendation: yes.** *Why:* each is one sentence and one test, and
   each follows the spec or makes it exact.
4. **The plan's own §11 Q1 to Q4.** They are well formed, and each has its recommendation. On Q1, one note: if
   v0.4.4's plan applies the same steer to its own D12 and stops waiting on Draft C, Q1 never fires. **Recommendation:**
   answer Q1 as the plan recommends. Ask v0.4.4's planner whether its D12 wait still stands under the steer.
