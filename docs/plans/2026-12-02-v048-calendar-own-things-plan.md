# v0.4.8: the Calendar, a student's own things (the plan)

**Date:** 2026-12-02. **Status:** reviewed twice on 2026-12-02, round 1 and a re-review, both by `reviewer`; the
reports are beside it in `docs/reports/` (`2026-12-02-v048-plan-review.md` with its fact-check, and
`2026-12-02-v048-plan-rereview.md`). The re-review's findings and Quinn's answers of 2026-12-02 were applied by the
author afterwards, with no third review (`CLAUDE.md`, "Workflow"). Written by `planner` on `docs/v048-plan` (cut from
`origin/main`). §14 lists what round 1 changed, §15 what round 2 changed.

**Size: Contract**, as the spec gives it (`docs/specs/2026-12-02-calendar-own-things-design.md:8-12`): a synced decline
marker with a new key namespace, a note write carried from a branch, and a calendar address saved to the account. So
this plan follows the Contract rules: a fidelity ledger (§6), review checkpoints (§10), `contract-reviewer` on every diff
marked **CR** and on the one contract-list diff (C-1), and a live run of the student journey before the PR is called
ready (§7).

**What it carries out.** The spec ("the spec"), decisions D1 to D12, tests 1 to 24 and its live proof (§8). The spec's
§9 is the outline; this plan is the dispatch list. Also the roadmap's v0.4.8 row and §5.14
(`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:613`, `:1410-1435`).

**Where code is cited.** Every `path:line` was read in this worktree (`origin/main` code), unless marked otherwise. The
F-04 branch code is cited as the spec cites it; three of its lines were spot-read in the on-disk `o3-long-onboarding`
worktree and match (`engine/src/commitments.rs:4104`, `:4131-4150`; `app/src/commands.rs:151`). Anything not confirmed
is marked `unverified` and listed in §12 with the check that settles it.

**Quinn's steers of 2026-12-02,** verbatim:
- "It should be noted; nothing we do waits on accounts. There are no users UNTIL the pilot, so our focus should be
  implementing fast."
- "In fact, going forward, can we just forget about terms of service, privacy policy, and specific wording? I just want
  to make the product how I want and make it well. Then, before the pilot, we can work out what needs to be updated."
- Asked whether finished work waits for a v0.4.2 release. Quinn, 2026-12-02: "Merge as it passes, tag later
  (Recommended)"

How this plan applies them: no task waits for an account count, a notice period or the wording of signed or published
text. No task edits `site/terms.html` or `site/privacy.html`. §11 lists every published sentence this release makes
stale. No task waits for any tag. Tags, production and money still wait for Quinn's word (§10).

**The spec's three questions are answered** (Quinn, 2026-12-02; recorded on `docs/answers-1202`, PR #133, reviewed in
`docs/reports/2026-12-02-answers-record-review.md`). Each task that rests on one says **answered yes**.
- **Q1, answered yes:** a student may change a class's days, times and room in its Details, and keep their version.
  Quinn, 2026-12-02: "Yes (Recommended)".
- **Q2, answered yes:** "No" also applies to an event from their own calendar that they never added. Quinn,
  2026-12-02: "Yes (Recommended)".
- **Q3, approved:** CLAUDE.md's `commitments` line also names `--add` and `--skip`. Quinn, 2026-12-02, approving
  "commitments names --add, --skip" (the line also names `--add` and `--skip`, which write as the student and exit 2 on
  bad input, like `--confirm`). The main session makes the edit in the lane PR (D-2); it no longer waits for Quinn.
- **Draft A and Draft C:** no build waits for either to be signed. Quinn, 2026-12-02: "Build on my rulings, sign later
  (Recommended)".

**Who runs what.** The dispatch's map, which `CLAUDE.md:128-136` in this worktree also states:

| Agent | Model and effort |
|---|---|
| `implementer` | Opus 5.5, medium. A-3 runs at high, because it saves a calendar address (a capability URL) to the account |
| `test-writer`, `console-ui`, `reviewer`, `integrator` | Opus 5.5, high |
| `contract-engineer`, `contract-reviewer` | Opus 5.5, xhigh |
| `docs-keeper` | Sonnet 5.5, high |
| `planner`, `debugger` | Opus 5.5, xhigh (none planned) |

- Nothing delegated runs on Fable. Every dispatch passes the model and the effort by hand.
- Every task that changes code ends with `reviewer` on its diff. A task marked **CR** also goes to `contract-reviewer`.
  Each review report lands in `docs/reports/`.
- TDD: each task writes its test first and sees it fail, except C-1, which pins behaviour that already holds (it says so
  in its commit).
- Two failed attempts move a task one level up, effort before model (`CLAUDE.md`).
- No `cloud/` change, so no `cloud-engineer` task. No `mechanical` task.

## 0. In one page

- **What students get** (spec §1): on the Calendar, Add a commitment of their own (a shift, a club, a one-time thing,
  a night shift that ends the next day); fix a class's days, times and room in its Details; say No to one meeting; say
  No to an event from their own calendar (Q2); remove a commitment they added. Every change acts at once, with Undo, and
  syncs to their other computer. In Settings → Sources, link their own calendar after setup.
- **Starts today:** L-0 (cut the lane, with D-2's CLAUDE.md line as its first commit), W-1, C-1, E-1, X-1 and D-3, all
  on different files. U-1 starts as soon as v0.4.3's T2 is reviewed on `feat/v043-read-model` (§4).
- **One lane, `feat/v048-calendar`.** W-1 merges straight to `main`. Everything else merges into the lane on green
  tests and a PASS. The lane merges to `main` once the live proof's steps 1 to 6, 8 and 9 pass and v0.4.3's T2 is on
  `main` (U-1 merges only after it; if T2 is late, U-1 follows in its own PR, §10). A-3 and U-2 (the calendar link, D12) follow as a second PR once
  v0.4.6's `app/src/new_term.rs` is on `main`; they never hold the lane (spec `:526-529`).
- **The longest chain:** E-1 → E-2 → E-4a → E-3 → E-4b → the lane PR. The app side runs beside it: A-1 → A-2 → U-1.
- **Found while reading** (§1): two page pins the spec does not mention break on purpose and are moved with a reason;
  the console's sync-lock line needs no visibility change; test 20 belongs in `app/tests/week.rs`; an empty key does
  not mean the student made the note, so `--add`'s body is chosen by its caller (P15).
- **Waits for Quinn's word:** the tag, and any production act (none is planned) (§10). D-2 (the rule Quinn approved) and D-3 (the A19 line recording
  Quinn's answer) no longer wait. The lane's merge is not a go Quinn gives: it merges on green CI and a PASS. Nothing
  moves money or touches production; the live proof runs on staging.
- **Quinn's questions:** none open; the spec's three were answered on 2026-12-02 (§13).

## 1. What the reading found that the spec does not say

The reviewer should start here.

1. **Adding `meets` and `where` to `EDITABLE` breaks a Details pin.** `app/tests/ui_details.rs:170-176` asserts the
   host's `EDITABLE` has 14 names and that the Details drawer's own list (`app/static/js/carried/details.js:21`) equals
   it, in order, with `COMMITMENT_ONLY` exactly `["kind", "level"]` (`details.js:22`). The branch could not have seen
   this: it predates the v0.4.0 page and still has `app/static/console.js` (on-disk `o3-long-onboarding`,
   `app/static/console.js:13`). So A-1 carries a console-ui commit, U-0, on its own branch (P5).
2. **The Calendar is pinned read-only.** `calendar_is_read_only` (`app/tests/ui_calendar.rs:119-145`) allows only
   `your_week` and `dropped_events` and bans `set_fields` by name. U-1 replaces it with this release's pin, and keeps
   its bans on drag, resize and `contenteditable` (P6).
3. **The sync-lock line needs no visibility change.** The spec says A-2 makes `SYNC_RUNNING` `pub(crate)` (spec
   `:241-244`). But `hold_sync_lock` is already `pub(crate)` and answers that line itself (`app/src/week.rs:122`,
   `:130`). So `delete_note_inner` calls `crate::week::hold_sync_lock`, and `SYNC_RUNNING` (`:101`) stays private. The
   app tests compare the literal, as `app/tests/week.rs:197` already does.
4. **Test 20 goes in `app/tests/week.rs`,** beside `the_argv_carries_the_vault_the_file_today_and_the_consoles_via`
   (`:91-99`) and `commitments_confirm_refuses_while_a_sync_holds_the_run_lock` (`:182-205`). The spec's A-2 file list
   does not name it. v0.4.4's T10b edits that file's engine-path lines (v0.4.4 plan
   `docs/plans/2026-12-02-v044-sources-in-the-console-plan.md:692-693`), so A-2 rebases on it.
5. **`finish_with`'s reply carries the address.** It returns `"link": link` (`app/src/lms_link.rs:872`), and the link
   holds the URL. `link_personal_calendar` must build its own reply and never pass that one through (A-3; test 24's last
   row).
6. **The scratch-vault script drops `commitments/`.** `scripts/scratch-vault.ps1:10` copies nine folders, and
   `commitments/` is not one. v0.4.6's C20 adds it (v0.4.6 plan `docs/plans/2026-12-02-v046-new-semester-core-plan.md:354-359`).
   Until then the live proof makes its class commitments in the app (§7, step 0).
7. **E-1's region is shared by two other releases.** v0.4.3's T15 adds `check_course_status` beside
   `check_console_edit` (`engine/src/commitments.rs:3656-3683`; T-04 plan `docs/plans/2026-12-01-v043-t04-end-this-class-plan.md:26-37`),
   and v0.4.6's C5 edits `ask_withdrawal_reason`, 20 lines above `CONSOLE_FIELDS` (`:3623`, `:3646`; v0.4.6 plan
   `:523-526`). §4's table gives the order.
8. **The `--add` body is chosen by its caller, not by an empty key, and before the `kind: event` test.**
   `create_confirmed_as` tests `kind == "event"` before any key (`commitments.rs:4490-4494`), so test 3's second row (an
   added `event` says "You added this yourself.") passes only if the `--add` branch runs first. And an empty key does not
   mean the student made the note. Besides the two planning-day paths (`:4813`, `:5181`), `settle_approved`'s
   `Shape::Proposal(key)` arm passes the card's `source_uid`, which `shape()` reads with `unwrap_or_default()`
   (`:4286-4295`). So a `commitment-check` card with neither `target` nor `source_uid` reaches
   `create_confirmed(vault, map, &key, …)` at `:4861` with an empty key, whatever the actor. The arm and its siblings
   allow for one (`:4830`, `:4834`, `:4879`, `:4940`). The other production callers pass a key (`:3601`, `:5138`;
   `approvals.rs:2078`; `eventcarry.rs:506`); `eventaccept.rs:703` is test code (its `#[cfg(test)]` module starts at
   `:296`). The spec's D3 (spec `:195-199`) rests on the same miscount. An empty-key branch would change the body that
   card's new note gets, on an existing write path this release does not set out to change. So E-2 picks the body by
   who calls (P15), and the keyless card keeps today's body.
9. **`--skip` must not reuse `parse_time`.** It tolerates a one-digit hour (`commitments.rs:136-139`), and D5 step 1
   refuses `6:00`. `--add` may use it, because its literal is re-emitted zero-padded through `meets_json`
   (`:3055`, used at `:4477`).
10. **C-1's rows pass today.** `local_card_note` returns `None` before parsing anything when a note holds neither the
    sync actor nor `kind: commitment-` (`engine/src/sync.rs:522-524`). A `one:` marker and an `--add` note hold
    neither. So C-1 is a pin, not a red test.
11. **No app test pins `your_week`'s row keys as a closed set.** A search of `app/tests` for `source_uid` finds:
    note bytes and card paths (`commands.rs:885-925`, `:1159-1196`); a `set_fields` refusal of the field `source_uid`
    (`commands.rs:399`, `:401`); the Details drawer's `READ_ONLY` list pin (`ui_details.rs:165`, `:178`); page-script
    checks for the `registrar:` prefix (`ui_week.rs:142`, `:203`); confirm-input JSON (`week.rs:145`); and a doc
    comment (`ui_deck.rs:120`). None pins `your_week`'s rows. So `skipped` joins the rows freely. This settles the
    spec's §10 item 9.
12. **The model map is already in this worktree's CLAUDE.md** (`CLAUDE.md:128-136`). The spec's note that the main
    checkout does not show it (spec `:866-867`) does not affect any task here.

## 2. The plan's decisions

Each has its reason and one recommendation. None changes a spec decision's behaviour.

**P1. One lane; only W-1 goes straight to `main`.** The main session cuts `feat/v048-calendar` from `main` and makes
D-2's CLAUDE.md line its first commit (L-0); from then on `integrator` merges into it (I-1). Every task but W-1 merges
into it on green tests with 0 warnings and a PASS from its reviewers; no step into the lane needs Quinn's word. W-1
(D7) rests on no other task, so it merges to `main` on green CI and a PASS, as Quinn ruled. The lane merges to `main` in
one PR after the live proof's steps 1 to 6, 8 and 9 (§7) and v0.4.3's T2 on `main` (U-1's condition; §10 gives the
fallback). The spec's holds on Quinn's answers (spec `:679`, `:896`, `:915-916`) are gone: Q1 to Q3 were answered yes on
2026-12-02. *Why a lane:* E-2 must never reach `main` before CLAUDE.md's line names `--add` (spec `:677-681`), and the
line must never reach `main` before `--add` does. D-2 rides in the lane PR, so both arrive in one merge.
**Recommend:** this.

**P2. The commands are built and reviewed against D-2's line.** `reviewer` and `contract-reviewer` read E-2, E-3 and
A-2 against `CLAUDE.md:81` as D-2 writes it on the lane, and each review brief quotes that line. Each review report
says so. *Why:* the CLAUDE.md an agent loads is the main checkout's, which gains the line only after the lane merges
(D-2), so a reviewer applying it as it stands would fail `--add` and `--skip` for exiting 2. **Recommend:** this.

**P3. The lane does not wait for v0.4.3's T15.** The spec orders E-1's region and `set_fields_inner` after T15 (spec
`:909-913`). This plan keeps the order of *merging to `main`*: whichever of the lane and T15 reaches `main` second
rebases on the other, keeps both changes, and names the resolution in its PR for `contract-reviewer`. The lane is not
held for T15. *Why:* T15's state is unclear (`HANDOFF.md:31`: it "follows both" v0.4.3 branches; the v0.4.6 plan
`:305`: "T15 is being built now"; no fetched branch holds its code, `unverified`, §12 item 11), the overlap is two
additions side by side with no shared logic, and the lane will likely merge after T15 anyway (P1). Neither state changes
this decision. **Recommend:** this.

**P4. Answered questions, marked.** Each task resting on Q1, Q2 or Q3 says **answered yes** (Quinn, 2026-12-02). The
"under the other answer" lines of draft r2 are dropped: no answer went against a recommendation.

**P5. The Details drawer gains `where`, not `meets`.** U-0 adds `where` to `details.js`'s `EDITABLE` (after `level`) and
to `COMMITMENT_ONLY`, and narrows the pin in `app/tests/ui_details.rs:170-176` to "the host's `EDITABLE` less `meets`,
in its order", with the host at 16. *Why:* the drawer edits a field by click-to-edit text, committed on Enter or blur
(`ui_details.rs:164-168`), and `meets` must be a list (D1), so a typed `meets` would always be refused.
Days and times are edited on the Calendar's own panel (U-1). The alternative, a `meets` editor in the drawer, is a page
design nobody asked for. **Recommend:** this; decided here as low-stakes.

**P6. The Calendar's read-only pin is replaced, not deleted.** U-1 rewrites `calendar_is_read_only`
(`app/tests/ui_calendar.rs:119-145`) as `calendar_writes_only_through_its_commands`: the page sends exactly
`your_week`, `dropped_events`, `commitment_add`, `commitment_skip`, `set_fields` and `delete_note`; it still has no
drag, resize, `contenteditable`, `c`, `Delete`, `Backspace` or `z` key; `calendar.css` still draws no drag or resize
affordance. Moving and resizing are v0.4.9's (roadmap `:614`). The commit says why. **Recommend:** this.

**P7. The interfaces in §3 are fixed first,** so A-1 can build on E-1's branch, A-2 on E-2's, and U-1 against reply
shapes before the commands exist. A change to a name, an argument or a reply key is reported to `integrator` and to the
tasks that use it before it merges.

**P8. `where` is written trimmed.** D1 measures 1 to 80 characters "after trimming" and does not say what is written.
The engine writes the trimmed text: a leading or trailing space is never what a student meant. Decided here.

**P9. D2's journal read has a limit.** E-4a measures a state build with and without the read (spec §10 item 4). If the
read adds more than 100 ms on its made-up semester vault, E-4a passes `surface.rs`'s own journal in (`surface.rs:2492`)
instead, and takes its turn on that file (§4). *Why:* the page builds state every 60 seconds and after each write
(spec `:168-170`); 100 ms is below what a student notices on a write. Decided here.

**P10. X-1 writes both halves of test 18 now,** on its own branch. E-2 brings 18a into its branch and E-3 brings 18b,
so neither PR carries the other's red half (spec `:795-798`). *Why:* the test is written from §4 alone, so it need not
wait for any code.

**P11. A-3 and U-2 are a second PR.** They wait for v0.4.6's `app/src/new_term.rs` (spec `:526-529`), which reaches
`main` only when v0.4.6's integration branch merges (v0.4.6 plan `:243-251`). The lane never waits for them; P-1's
step 7 runs when they land. **Recommend:** this.

**P12. U-2's checks go in a new `app/tests/ui_sources_calendar.rs`.** `app/tests/ui_sources_mail.rs` and v0.4.4's new
`app/tests/ui_sources_sites.rs` (v0.4.4 plan `:149-152`) belong to other lanes. A new file keeps the three apart.

**P13. At most four builds at once,** counting v0.4.3, v0.4.4 and v0.4.6 builds in flight (roadmap `:558`, as v0.4.6's
plan reads it at `:131-132`). Wave 0 alone is four, so the main session starts fewer when other lanes are building.

**P14. The spec's D-2 is split in two.** The spec's D-2 carries both the A19 line and the CLAUDE.md line (spec `:887`).
Here D-2 is the CLAUDE.md line alone (Q3) and D-3 is the A19 line (Q1). *Why:* Quinn's answers of 2026-12-02 give the
CLAUDE.md edit to the main session, in the lane PR that needs it, never to `docs-keeper`; the A19 line is
`docs-keeper`'s. Neither waits for Quinn.

**P15. `--add`'s body is chosen by its caller.** `add` tells `create_confirmed_as` that the student made the note (a
private argument or a private sibling; E-2 chooses). That branch runs first in the non-planning branch, before the
`kind: event` test, and writes "You added this yourself.". Every existing caller passes what it passes today, so no
existing path's bytes change: a keyless proposal card settled at `commitments.rs:4861` still writes "Found as a weekly
series on your calendar." (`:4501-4503`). *Why:* an empty key does not mean the student made the note (§1 item 8), and
the spec's behaviour for `--add` (its note, its body, test 3's rows) is kept whole. Only the mechanism differs from the
spec's sentence at `:195-199`. Decided here.

## 3. The interfaces every task builds against

The owning task decides the internals. Names below are this plan's; a builder may rename one only by P7's rule.

**`engine/src/commitments.rs`**
- E-1: `CONSOLE_FIELDS` becomes `["kind", "level", "meets", "where"]` (`:3646` today). `pub fn where_literal(value:
  &serde_json::Value) -> Result<String, String>`, beside `answer_literal` (`:3690`): `null` or `""` gives `null`; a
  one-line string of 1 to 80 characters after trimming gives `write::to_literal` of the trimmed text (P8); anything else
  is a named refusal.
- E-2: `pub fn add(vault, input: &str, today, ctx, journal) -> Result<Added, String>`, where `Added { created: String,
  id: String }` and `Added::to_json()` gives `{"created", "id"}`. The id is read back from the note written, never
  guessed. `add` reaches `create_confirmed_as` with an empty key and its own origin (P15); `create_confirmed_as` stays
  private. `pub fn delete_scope(vault, target: &str) -> Result<DeleteScope, String>`, read-only, where `DeleteScope` is
  `Commitments` (allowed, and the caller must hold the sync run lock) or `Elsewhere` (allowed, no extra lock); `Err` is
  D4's named refusal.
- E-4a: `pub fn prefer_student_meets(vault, set: &Commitments, instances: InstancesMap, events: Vec<CalEvent>) ->
  (InstancesMap, Vec<CalEvent>)` (D2). `InstancesMap` is `:8521`.
- E-3: `pub fn skip(vault, input: &str, today, ctx, journal) -> Result<Skipped, String>`, where `Skipped { declined:
  Option<String>, id: Option<String>, key: String }` and `to_json()` gives `{"declined", "id", "key"}`. The two key
  builders are `one_key(note_id, date)` and `one_at_key(date, start, end)`, each formatted from parsed values.
  `commitment_busy_on` (`:8531`) gains the declined set, so a skipped `(id, date)` gives nothing; `conflicts` (`:8569`)
  passes it. Each `your_week` commitment row gains `"skipped": ["YYYY-MM-DD", …]`.

**`engine/src/cli.rs`:** `commitments_add(vault, today_iso, input, ctx)` (E-2) and `commitments_skip(…)` (E-3), each
shaped like `commitments_confirm` (`:1135-1148`).

**`engine/src/weekcal.rs`:** `CommitmentSpan` (`:28-37`) gains `pub id: String` (E-4b). `for_vault_with_warnings`
(`:192-203`) calls `prefer_student_meets` (E-4a), then drops the skipped meetings and their twins (E-4b).

**`app/src/week.rs`** (A-2), each shaped like the confirm path (`:19-26`, `:75-98`, `:111-118`, `:136`):
- `add_argv(vault, file, today)` and `skip_argv(vault, file, today)`: `commitments --vault <v> --today <d> --add|--skip
  <file> --via dashboard`, with no `--actor`.
- `commitment_add_inner(cs, view, input) -> Value` and `commitment_skip_inner(cs, view, input) -> Value`, each replying
  `{ok, error, result, state}`. `result` is the engine's report (§3 of the spec: `{created, id}` or `{declined, id,
  key}`); `error` is the engine's own line with the `knowlu-engine: ` prefix stripped (`week.rs:92`).
- The Tauri commands `commitment_add(view, input)` and `commitment_skip(view, input)`.

**`app/src/new_term.rs`** (A-3): `link_personal_calendar(url) -> Value`, replying `{ok, error, linked_in: "account" |
"vault"}` and never the address. Its testable inner function takes the fetch and the store as arguments, as
`finish_with` does (`app/src/lms_link.rs:858-863`), and also the stored profile id, the vault and the `Scheduler`. The
profile id is `account::profile_id_or_derived(&stored, &cs.vault)` (`app/src/account.rs:1133-1135`, `pub`), never the
raw `settings.json` value, which is "a plain file a person can edit" (`:1126-1129`).

**`app/src/scaffold.rs`** (A-3): `link_personal_calendar_config(vault, route: CalendarRoute) -> Result<(), String>`,
where `CalendarRoute` is `Account` (write `'cloud:personal'`) or `Vault(url)` (write the literal address). It is
called only while A-3 holds `Scheduler.running` (§5 A-3, step 4).

## 4. Waves

Within a wave no two tasks edit the same file. A task starts when everything in its "starts when" column has merged
into the lane (or, for W-1, onto `main`). A task may start earlier on the branch of a task it needs while that task is
in review, and rebases when it merges.

| Wave | In parallel | Starts when |
|---|---|---|
| 0 | L-0 with D-2 (main session); W-1; C-1; E-1; X-1; D-3 | **today** |
| 1 | A-1 with U-0; E-2 (with 18a) | E-1 is in the lane. A-1 calls E-1's `where_literal`; E-2 edits the same file |
| 2 | E-4a; A-2 | E-4a: E-2 is in the lane, and W-1 is on `main` (the lane rebased on it). A-2: E-2 and A-1 are in the lane |
| 3 | E-3 (with 18b) | E-4a is in the lane (`--skip` checks the meeting on E-4a's map) |
| 4 | E-4b | E-3 is in the lane |
| beside | U-1 | Builds from the day v0.4.3's T2 is reviewed on `feat/v043-read-model`, against §3's reply shapes. Merges into the lane after A-2 and E-3, and never before T2 is on `main` |
| 5 | D-1; then I-1's lane PR; P-1 steps 1-6, 8, 9 | Every lane task is in (D-2 has been in since L-0), and v0.4.3's T2 is on `main` |
| after | A-3, then U-2; P-1 step 7 | A-3: v0.4.6's C13 is in v0.4.6's integration branch; it merges after that branch reaches `main`, and rebases on A-2 if the lane lands first (it does not wait for A-2). U-2: A-3, and v0.4.3's T13, v0.4.4's T9a and v0.4.6's C15a on `main` |

**Starts today:** L-0 with D-2, W-1, C-1, E-1, X-1 and D-3. Their files are `CLAUDE.md`, `engine/src/weekcal.rs`,
`engine/src/sync.rs`, `engine/src/commitments.rs`, the new `engine/tests/commitments_own.rs` and
`docs/specs/2026-09-24-commitment-model-phase2-design.md`: six files, one task each. (Draft r2's "Under Q1 no" order is
dropped: Q1 was answered yes.)

**Files that force an order inside this release.**
- `engine/src/commitments.rs`: E-1, E-2, E-4a, E-3, E-4b, one at a time.
- `engine/src/main.rs` and `engine/src/cli.rs`: E-2, then E-3.
- `engine/src/weekcal.rs`: W-1, then E-4a, then E-4b.
- `engine/tests/commitments_own.rs`: X-1 writes it; E-2 lands 18a, E-3 lands 18b.
- `app/src/commands.rs` and `app/tests/commands.rs`: A-1, then A-2.
- `app/tests/ui_details.rs`: U-0, then A-2 (A-2's Archive pin).
- `app/src/main.rs` (`:270`), `app/tests/ui_shell.rs` (`:300`) and `app/tests/handler_lists.rs`: A-2 and A-3, in
  whichever order they reach `main`; the second rebases and recounts. A rebase, not a dependency.
- `app/static/js/data.js` (`:30`, `VIEWED`): A-2 adds the two commands; U-1 sends them after.

**Files other releases change.** Whichever side reaches `main` second rebases on the other, keeps both changes and
names the resolution in its PR (P3). The console count (`app/tests/ui_shell.rs:300`, 73 today) is recounted by script
at every rebase, never by hand.

| Task | File here | The other release's tasks on it | What this task does |
|---|---|---|---|
| W-1 | `engine/src/weekcal.rs` | none (the v0.4.3 note's table `:345-363`, v0.4.4's file order `:210-234` and v0.4.6's tasks name no edit to it) | merges to `main` at once |
| C-1 | `engine/src/sync.rs` (tests) | none edit it: v0.4.4 T4b and v0.4.6 C3, C5 name it unchanged (v0.4.4 `:476`; v0.4.6 `:472`, `:537`) | — |
| E-1 | `engine/src/commitments.rs` (`:3644-3711`, and tests appended near the file's end) | v0.4.3 T15 (`check_course_status` beside `check_console_edit`); v0.4.6 C0 (`:216`, `:594`, `:607`, `:651`, `:714-765`, `:855`, `:2531`), C4 (`:686-705`, `:2531-2537`), C5 (`:890-922`, `:3562-3564`, `:3585`, `:3623-3642`, `:5294`), as the v0.4.6 plan cites them (`:374-375`, `:488-491`, `:521-530`) | rebase on T15 (same region); C0, C4, C5 are other hunks |
| E-2, E-3 | `commitments.rs`; `engine/src/cli.rs`; `engine/src/main.rs` | `cli.rs`: v0.4.3 T8 (one call in `rank`), v0.4.6 C5 (`:937`, `:1127`) and C6 (`:625-633`). `commitments.rs`: as E-1; E-3's `overview` row also sits in the function C5 edits at `:5294`. `engine/src/main.rs`: none (v0.4.4 keeps its callers unchanged, `:116-117`) | rebase |
| E-4a | `commitments.rs`; `weekcal.rs`; `engine/src/surface.rs` only if P9's limit is passed | `surface.rs`: v0.4.3 T1, T3, T8, T11, T15, then v0.4.6 C14 | if it touches `surface.rs`, it goes after whichever of those are on `main`, and runs the oracle |
| E-4b | `weekcal.rs`; `commitments.rs` (`:111-133`) | none | — |
| A-1, U-0 | `app/src/commands.rs` (`:149`, `:213-233`); `app/tests/commands.rs`; `carried/details.js`; `app/tests/ui_details.rs` | v0.4.3 T15 (a `status` check inside `set_fields_inner`) and T12; v0.4.4 T10b (`:705`); v0.4.6 C13 (`answer_leftovers`) | rebase on T15 (same function: `set_fields_inner` keeps T15's check and gains the two literal routes) |
| A-2 | `app/src/week.rs`; `commands.rs` (`:333-335`); `app/src/main.rs:270`; `data.js:30`; `ui_shell.rs:300`; `handler_lists.rs`; `app/tests/week.rs`; `app/tests/commands.rs`; `app/tests/ui_details.rs` (one new test) | v0.4.3 T12 (`main.rs`, `commands.rs`, `ui_shell.rs`, `handler_lists.rs`, `app/tests/commands.rs`); v0.4.4 T7 (`main.rs`, `ui_shell.rs`, `handler_lists.rs`), T10b (`app/tests/week.rs:117`, `:136`, `:169`), T9b step 2 (`ui_shell.rs`'s guard); v0.4.6 C13 (`commands.rs`, `main.rs`, `ui_shell.rs`, `handler_lists.rs`, `app/tests/commands.rs`). `data.js`: C13 only if its command takes `view` (`unverified`); T12 does not touch it (§12 item 5) | rebase; recount |
| U-1 | `pages/calendar.js`, `pages/calendar_data.js`, `css/calendar.css`, `app/tests/ui_calendar.rs` | v0.4.3 T2 (the two scripts and the test; v0.4.3 note `:346`) | **follows T2**: builds on T2's reviewed branch, merges only after T2 is on `main` |
| A-3 | `app/src/new_term.rs`; `app/src/scaffold.rs`; `main.rs:270`; `ui_shell.rs:300`; `handler_lists.rs` | v0.4.6 C13 (creates `new_term.rs`; also the three shared files); v0.4.6 C11 (`scaffold.rs:337-352`, `:823-844`); v0.4.4 T6 (`scaffold.rs:558-613`) and T7; v0.4.3 T12; this release's A-2 (the three shared files) | **follows C13**; rebases on C11, T6, T7, T12, and on A-2 if the lane lands first |
| A-3 | `config/ingest.yaml` in a student's vault: a runtime writer, not a file region | v0.4.4 T5 (`coursework::add_source_block` writes it, v0.4.4 plan `:483-491`) and T7 (`add_source` calls it under the `Scheduler.running` hold copied from `updates::hold_for_install`, `:572-580`). v0.4.6's `relink_school_calendar` writes nothing in `config/` (v0.4.6 plan `:713-714`) | **follows T7's hold helper**: A-3 patches `calendars:` only under that same hold (§5 A-3, step 4), so no slot and no Add reads or writes the file mid-patch |
| U-2 | `carried/sources.js` | v0.4.3 T13, v0.4.4 T9a (its rows first, its login panel later), v0.4.6 C15a | **follows** T13, T9a's rows and C15a; rebases on the login panel if it lands later |
| D-1 | `docs/reference/engine-commands.md`, `docs/reference/app.md`, `HANDOFF.md` | v0.4.3 T17, v0.4.4 T11, v0.4.6 C17 | last; recounts the handler counts in `app.md` |
| D-2 | `CLAUDE.md:81` | Two other approved edits (Quinn, 2026-12-02), each made by the main session in its own lane PR: v0.4.4's T0 (`credstore.rs` and `site_table.rs` join the contract list, `CLAUDE.md:138-140`; v0.4.4 plan `:73-75`, `:251-267`) and its "Two pointers reworded" (`CLAUDE.md:104` and `:107`; v0.4.4 plan §11 Q2, `:741-742`); v0.4.7's "Contract list gains links.rs" (`links.rs` and `engine/tests/task_links.rs`, the same `:138-140`) | other lines; whichever PR lands second rebases. The main session applies the three to the main checkout by hand in merge order, and after each apply checks that the others' lines are still there (`:81`, `:104`, `:107`, and both list additions in `:138-140`) |

## 5. The tasks

Rules every task keeps:
- **The contract list** (`CLAUDE.md:138-140`). Each task names every contract-list file it touches, as **edited** or
  **named, unchanged**. Only C-1 edits one (`engine/src/sync.rs`, its test module).
- **Tests** use made-up classes, shifts and events, never a real one; no test leaves the machine; a test that needs a
  vault builds it in a temp folder and never edits `engine/tests/fixtures/**`.
- **Gates:** `cargo build --workspace` and `cargo test --workspace` from the root, dev profile, 0 warnings (the app's
  `.rsrc merge failure` line is the one accepted), the three `#[ignore]` tests still three. Implementers run tests in
  the foreground. A task that touches `weekcal.rs`, `commitments.rs` or `surface.rs` names `surface_oracle.rs`'s three
  tests and the golden tests in its report.
- **Size of code in a brief:** behaviour and tests only; no brief writes out more than about 40 lines of code.

### L-0. Cut the lane (main session, today)

The main session cuts `feat/v048-calendar` from `main` and commits D-2's CLAUDE.md line as the lane's first commit. No
code. From then on `integrator` merges into it (I-1). Every task below but W-1 branches from it (or from the branch of
a task it needs) and merges into it.

### W-1. An inverted template class is dropped before the walk (D7)

- **Change.** `class_busy` (`engine/src/weekcal.rs:253-265`) drops a template class whose end is not after its start.
  That one change reaches `template_blocks`, `template_only_blocks`, `free_blocks`, `capacity` and `the_day`'s class
  gaps. The doc line saying `free_blocks` "keeps today's behaviour for an inverted class" (`:425`) is corrected.
- **Files.** Edited: `engine/src/weekcal.rs`: `class_busy` and its doc lines are the only code edit, and test 15 goes
  in its tests module (`:466`). Contract list: none edited;
  `engine/tests/surface_oracle.rs`, the golden-reference tests and `engine/tests/fixtures/**` named, unchanged.
- **Test first.** Test 15, `free_blocks_counts_no_minute_twice_for_an_inverted_class`, in `weekcal.rs`'s tests: a
  made-up template with one inverted class; the day's free minutes equal the window less the valid classes. It fails
  today, because `walk_busy` (`:356-377`) cuts a block at the inverted class's start without moving the cursor.
  `existing_blocks_are_unchanged` (`:1478`), `an_inverted_class_counts_no_minute_twice` (`:1446`), the oracle and the
  golden tests pass unchanged. The fixture templates have no inverted class (spec `:384-387`).
- **Builder.** `implementer` (Opus 5.5, medium). **Reviewer.** `reviewer` (Opus 5.5, high).
- **Branch.** From `main`; merges to `main` on green CI and a PASS (P1). Rests on no question.

### C-1. Both `one:` marker forms, and an added note, sync (D5)

- **Change.** In `local_card_note_matches_by_actor_or_kind_not_by_a_body_line` (`engine/src/sync.rs:2717-2738`), three
  more notes, each `local_card_note` → `None`, so each syncs: a marker with `source_uid: one:cmt_0123456789:2026-12-09`;
  a marker with `source_uid: one:at:2026-12-09T18:00-20:00`; and a confirmed note shaped as `--add` writes it (no
  `created_by`, no `source_uid`).
- **A pin, not a red test** (§1 item 10). The commit says so.
- **Files.** Edited: `engine/src/sync.rs`, its test module only (**contract list: edited**). Named, unchanged:
  `LOCAL_CARD_KINDS` (`commitments.rs:27`) and the two tripwires (`:6103`, `:6114`); no `cloud/` file.
- **Builder.** `contract-engineer` (Opus 5.5, xhigh). **Reviewer.** `contract-reviewer` (Opus 5.5, xhigh).
- **Branch.** The lane.
- **Q2 answered yes** (Quinn, 2026-12-02: "Yes (Recommended)"), so the `one:at:` row stays.

### E-1. A class's time and room, the engine half (D1) — CR

- **Change.**
  1. Cherry-pick the branch's three engine commits in order, `3de33f9c`, `47a6df88`, `d14e0fcb`, taking
     `engine/src/commitments.rs` only. `d14e0fcb`'s review report stays with the branch's record. **First check:** do
     they apply? A conflict with context, or with T15's `check_course_status` if T15 is on `main`, is resolved by
     keeping both and named in the PR. Any other conflict is a stop (§8).
  2. Add `where` to `CONSOLE_FIELDS` and to `check_console_edit`: a string, one line (`write::single_line_problem`,
     `engine/src/write.rs:143`), 1 to 80 characters after trimming (`WHERE_MAX`, `commitments.rs:1386`), or `null` or
     `""`, which clear it. Longer text is refused by name, never cut.
  3. Add `where_literal` (§3; P8).
- **Files.** Edited: `engine/src/commitments.rs`. Its code edits are in the console-edit region (`:3644-3711`) only.
  Its tests: test 1, which `3de33f9c` adds as 64 lines near the file's end (the branch's test 45, at `:11766-11829` on
  the branch, as round 1's fact-check read it with `git show --stat 3de33f9c`), and the new test 2 beside it. Named, unchanged:
  `write.rs` (`to_literal`, `single_line_problem`), `yamlemit.rs`, `ids.rs` (`resolve_target`), `journal.rs`.
- **Test first.**
  - Test 1, carried: `a_meets_edit_passes_only_as_a_valid_list_on_a_confirmed_class`, from `3de33f9c` with
    `d14e0fcb`'s full-line assertion. Red before `47a6df88`.
  - Test 2, `a_where_edit_passes_only_as_one_line_of_at_most_80`, with the spec's rows (spec `:738-741`). It also
    writes `where: null` through `write::write_literals` and reads the note back with `load`: no room (spec §10 item 8).
- **Builder.** `implementer` (Opus 5.5, medium). **Reviewers.** `reviewer`, and `contract-reviewer` (the carried note
  write).
- **Branch.** The lane. Rebase: §4's table.
- **Q1 answered yes** (Quinn, 2026-12-02: "Yes (Recommended)").

### X-1. The binary's contract for `--add` and `--skip` (test 18)

- **Change.** A new `engine/tests/commitments_own.rs`, written from the spec's §4 before any code, in the style of
  `engine/tests/commitments_confirm.rs:8` (the real binary through `CARGO_BIN_EXE_knowlu-engine`), each case on a made-up
  vault in a temp folder.
  - 18a, `--add`: exit 0 prints `{"created", "id"}`; each exit-2 case leaves the vault's bytes, file list and journal
    identical; `clap` refuses `--add` beside `--confirm`, `--registrar` or `--actor` before any read. The
    `--add`/`--skip` pair is 18b's: on E-2's branch `--skip` is not a flag yet, so that row would pass as an
    "unexpected argument" and prove nothing.
  - 18b, `--skip`: the same shape, with `{"declined", "id", "key"}`, the `declined: null` second call, and `clap`'s
    refusals beside `--confirm`, `--registrar`, `--add` or `--actor`.
- **Files.** New `engine/tests/commitments_own.rs` (not on the contract list).
- **Builder.** `test-writer` (Opus 5.5, high). **Reviewer.** `reviewer`.
- **Two commits:** 18a creates the file with its shared helpers and the `--add` cases; 18b adds the `--skip` cases.
- **Branch.** Its own branch from the lane, never merged by itself: E-2 cherry-picks the 18a commit, E-3 the 18b commit
  (P10). The spec puts 18a on E-2's branch directly (spec `:876`); writing it first on its own branch lets it start
  today and keeps it independent of E-2's code.
- **Q3 approved and Q2 answered yes** (Quinn, 2026-12-02), so the cases use the two flags, with the `at` rows.

### E-2. `commitments --add`, the overnight split, the body, the delete check (D3, D6, D4) — CR

- **Change.**
  - `engine/src/main.rs`: `Commitments` (`:86-110`) gains `--add <file>`, conflicting with `--confirm`, `--registrar` and
    `--actor` (E-3 adds `--skip` to the set). Its dispatch reads the file (exit 2 if unreadable, as `:532-539` does),
    resolves the actor with `human_or_vaults(&vault, None)` (`:710-718`), so a bad `config/actor.yaml` is the existing
    named exit 2, builds the context with `via`, calls `cli::commitments_add`, and prints the report through
    `ledger::dumps_value`. The doc comment (`:77-85`) gains the mode.
  - `engine/src/cli.rs`: `commitments_add`, beside `commitments_confirm` (`:1135-1148`), the same `--today` rule.
  - `engine/src/commitments.rs`:
    - `add` validates every field before any write, by D3's list (spec `:201-209`) and D6; refuses an unknown key;
      splits an `overnight` entry into `start`–`23:59` on the chosen days and `00:00`–`end` on each next day; for a
      one-time overnight thing writes `until` as the next date; then calls `create_confirmed_as` (`:4449`) with an
      empty key and its own origin (P15).
    - `create_confirmed_as`'s body: `add`'s origin, tested first in the non-planning branch, before the `kind: event`
      test, writes "You added this yourself.". An empty key alone changes nothing: every other caller, a keyless
      proposal card at `:4861` included, writes the body it writes today (§1 item 8).
    - `delete_scope` (D4): by the file's real folder, as T-04's check decides (T-04 plan `:28-34`), so
      `commitments/../tasks/x.md` is judged as a task. Under `commitments/` it allows only a confirmed note with no
      `source_uid` (not the planning day) and a `status: declined` marker whose key starts `one:`; anything else there is
      refused by name. Elsewhere it allows.
- **Files.** Edited: `engine/src/commitments.rs`, `engine/src/main.rs`, `engine/src/cli.rs`, and
  `engine/tests/commitments_own.rs` (18a, from X-1). Named, unchanged: `write.rs` (`create`), `journal.rs`
  (`read_human_actor`, `:184`), `ids.rs`, `ledger.rs` (`dumps_value`), `yamlemit.rs`, `approvals.rs` (a note with no key
  still closes a matching series proposal, spec `:219-220`).
- **Test first.** Tests 3, 4, 5 and 9 (spec `:742-753`, `:766-767`), and 18a. Test 3 pins the whole file of the spec's
  first §3 example through the real writer, the `create` record first, the vault's token as actor, `dashboard` as via.
  Test 3 gains two rows:
  - **A note with no key is never touched by an agent** (§9 item 6). After `--add`, two agent passes leave the added
    note's bytes unchanged and add no journal record for it. The passes are a `rank` run through `run_with`
    (`cli.rs:411`), whose commitment passes call `detect_changes` (`cli.rs:888`, `:929`), with stash entries injected
    as `run_with`'s own tests do (`:1036-1038`), and a `commitments --registrar` merge. Each pass's input overlaps the
    note: the same title, kind and days. The `commitments` report is not one of them, because it never writes a note
    (`cli.rs:1045-1048`).
  - **A pin:** a `commitment-check` card with neither `target` nor `source_uid`, settled through `settle_approved`
    (`commitments.rs:4761`), still writes "Found as a weekly series on your calendar." (P15). It passes today and must
    still pass. `unverified`: that a test vault reaches `:4861` with no earlier refusal or `Superseded` (`:4845-4860`);
    if none can, E-2 says so in its report and the row goes.
  Test 5 also runs `commitments_at_midnight` (`weekcal.rs:1423`) unchanged.
- **Builder.** `implementer` (Opus 5.5, medium). **Reviewers.** `reviewer` and `contract-reviewer` (new note bytes, a
  new write mode), both against D-2's line (P2).
- **Branch.** The lane, after E-1.
- **Q3 approved** (Quinn, 2026-12-02: "commitments names --add, --skip"). D-2's line is on the lane from L-0.

### E-4a. The student's class time beats the calendar's own instances (D2) — CR

- **Change.**
  - `commitments.rs`: `prefer_student_meets` (§3). For each confirmed note whose `source_uid` has a horizon entry and
    whose `meets` the journal shows the student set (`Journal::human_edited`, `engine/src/journal.rs:416`; the test
    `is_human_set` uses, `commitments.rs:3784-3786`), remove the entry, and drop each timed event whose date and exact
    span equal one of that source's instances. It opens a journal (`journal.rs:348`) only when some such entry exists.
  - `weekcal.rs`: `for_vault_with_warnings` (`:192-203`) calls it before `from_file` and `with_instances`, so the
    filtered events and the filtered map go in together. Today the only production caller of `instances_map` is
    `weekcal.rs:201`, and `conflicts` is called only by tests (`commitments.rs:8695-9061`).
  - **Measure** (P9): time a state build on a made-up vault in a temp folder, about a semester of journal records and
    one series-backed note, with and without the read. Report both numbers.
  - `surface.rs` only if P9's limit is passed. Then it says so, runs the oracle, and takes its turn on that file (§4).
    `load_at` runs before the journal opens (`surface.rs:2487`, `:2492`), so that case moves that order. v0.4.3's
    `calendar_events` needs nothing here: T1 builds it from `l.cal.events_on` and `l.cal.spans_on` (§12 item 3), so D2's
    drops reach later days through the filtered `WeekCalendar`. `integrator` checks at T1's merge to `main` that it
    still reads `l.cal`; if it does not, E-4a (or a follow-up task, if E-4a is in) takes the spec's case (spec
    `:699-701`).
- **Files.** Edited: `commitments.rs` (the new function), `weekcal.rs` (the wiring only); `surface.rs` only as above.
  Named, unchanged: `journal.rs`, `surface_oracle.rs`, the three read-model references.
- **Test first.** Test 14 in `weekcal.rs` (spec `:778-783`), including "an agent's `set` changes nothing" and "a vault
  with no series reads no journal". Test 11's D2 half: `busy_spans_agree_with_week_calendar_for_vault`
  (`commitments.rs:8867`, comparison `:8977-9023`) gains a student-edited series note, and `commitment_busy_on` is given
  the filtered map.
- **Builder.** `implementer` (Opus 5.5, medium). **Reviewers.** `reviewer` and `contract-reviewer`.
- **Branch.** The lane, after E-2 and after W-1 is on `main`.
- **Q1 answered yes** (Quinn, 2026-12-02: "Yes (Recommended)").

### E-3. The `one:` keys and `commitments --skip` (D5) — CR

- **Change.**
  - `commitments.rs`: `one_key`, `one_at_key` and `skip` (§3), in D5's order (spec `:312-326`):
    1. Parse strictly: exactly one form; `note` passes `ids::is_id` (`engine/src/ids.rs:29-31`); a date is
       `YYYY-MM-DD`; a time is zero-padded `HH:MM`, never through `parse_time` (§1 item 9). Exit 2 otherwise.
    2. The key, built from the parsed values, is already in `load(vault).declined` (`commitments.rs:267-277`): print
       `declined: null` and exit 0, writing nothing.
    3. Note form: the note is confirmed and not the planning day; the date is today or later; the note meets that date
       by the skip-blind `commitment_busy_on` on E-4a's filtered map. Level is not consulted.
    4. `at` form: a timed event with that exact span on that date in `state/calendar.md` (read with
       `calfeed::read_snapshot`, as `surface.rs:240` does).
    Then the marker is written by `create_marker_as` (`:4338-4357`) with the student's context.
  - `commitment_busy_on` (`:8531-8558`) takes the declined set and gives nothing for a skipped `(id, date)`;
    `conflicts` (`:8569`) passes it.
  - `overview` (`:5259-5315`): each row (`:5266-5279`) gains `skipped`, the dates today or later, sorted.
  - `main.rs`: `--skip <file>`, conflicting with `--confirm`, `--registrar`, `--add` and `--actor`; `cli.rs`:
    `commitments_skip`.
- **Files.** Edited: `commitments.rs`, `engine/src/main.rs`, `engine/src/cli.rs`, `engine/tests/commitments_own.rs`
  (18b). Named, unchanged: `write.rs`, `journal.rs`, `ids.rs`, `ledger.rs`, `sync.rs`, `LOCAL_CARD_KINDS` and both
  tripwires.
- **Test first.** Tests 6, 7, 8 and 10 (spec `:755-768`) and 18b. Test 6 pins the marker's bytes and path, the second
  skip's `declined: null` (also with `--today` after the date), an optional note's meeting, and key equality: the
  printed `key`, the marker's `source_uid` and the key the week matches are one string. Plus one row: `conflicts`
  finds nothing at a skipped meeting.
- **Builder.** `implementer` (Opus 5.5, medium). **Reviewers.** `reviewer` and `contract-reviewer` (the namespace), both
  against D-2's line (P2).
- **Branch.** The lane, after E-4a.
- **Q3 approved and Q2 answered yes** (Quinn, 2026-12-02), so `--skip` is a flag and the `at` form is built.

### E-4b. A skipped meeting is free, and its twin event is gone (D5's effect) — CR

- **Change.** `CommitmentSpan` (`weekcal.rs:28-37`) gains the note's `id`, filled by `Commitments::spans`
  (`commitments.rs:111-133`); every test literal of the struct gains it too. `for_vault_with_warnings` passes the
  `one:` keys in. `active_spans` (`:307-334`) emits nothing for a skipped `(id, date)`, on the weekly path and the
  instances path, so `spans_on`, `template_blocks`, `free_blocks` and `free_blocks_to_midnight` agree. The twin drop:
  each timed event whose date and exact span equal the note's skip-blind answer that date. The `at` drop: each timed
  event with the key's exact span.
- **Files.** Edited: `weekcal.rs`, `commitments.rs` (`Commitments::spans`, and the twin helper if it lives there).
  Contract list: none edited.
- **Test first.** Tests 12, 13 and 16, and test 11's skip half (spec `:769-786`).
- **Builder.** `implementer` (Opus 5.5, medium). **Reviewers.** `reviewer` and `contract-reviewer`.
- **Branch.** The lane, after E-3.
- **Q2 answered yes** (Quinn, 2026-12-02: "Yes (Recommended)"), so the `at` drop and test 16 stay.

### A-1 with U-0. A class's time and room, the app half (D1) — CR

- **Change, A-1.** Cherry-pick the branch's three app commits in order, `6a0a2eae`, `2c0875a9`, `88f36279`, taking
  `app/src/commands.rs` and `app/tests/commands.rs` only (`88f36279`'s review report stays with the record). **First
  check:** do they apply? (as E-1). Then:
  - `EDITABLE` (`app/src/commands.rs:149`) gains `meets` (as the branch's `:151`) and `where`: 16 names.
  - `set_fields_inner` (`:213-233`) builds `meets` with `answer_literal` and `where` with `where_literal`, never
    `literal_for`. `where` stays out of `QUOTED` (`:152`), because `literal_for` refuses a `null` there (`:205-211`).
  - Test 46's count assertion moves from 15 to 16. That is the one change to a carried test, and its reason is `where`.
- **Change, U-0** (on the same branch, because the suite is red between the two). `app/static/js/carried/details.js`:
  `EDITABLE` (`:21`) gains `where` after `level`; `COMMITMENT_ONLY` (`:22`) becomes `["kind", "level", "where"]`.
  `app/tests/ui_details.rs` (`:164-176`): the pin reads "the host's `EDITABLE` less `meets`, in its order", the host has
  16, and `COMMITMENT_ONLY` has three (P5). The doc comment says why.
- **Files.** Edited: `app/src/commands.rs` (`EDITABLE`, `set_fields_inner`), `app/tests/commands.rs`;
  `app/static/js/carried/details.js` (two lines), `app/tests/ui_details.rs`. Named, unchanged: `write.rs`
  (`write_literals`), `journal.rs`.
- **Test first.** Test 19: the two carried functions, `set_fields_writes_one_canonical_meets_line_as_the_student` and
  `set_fields_refuses_a_bad_or_misplaced_meets_and_writes_nothing`, plus the same pair for `where` (one `where:` line,
  journal first, as the student; a refused value changes no byte; a cleared room writes `where: null`). The narrowed
  Details pin.
- **Builders.** A-1: `implementer` (Opus 5.5, medium). U-0: `console-ui` (Opus 5.5, high). **Reviewers.** `reviewer`,
  and `contract-reviewer` (the carried note write).
- **Branch.** The lane, after E-1 (it calls `where_literal`). Rebase: §4's table, T15 first.
- **Q1 answered yes** (Quinn, 2026-12-02: "Yes (Recommended)").

### A-2. Two commands, Remove's guard and the sync run lock (D8, D4, D9)

- **Change.**
  - `app/src/week.rs`: §3's argv builders, inner functions and the two Tauri commands, beside
    `commitments_confirm` (`:75-98`, `:111-118`, `:136`). Each writes its input to the profile's `tmp\` folder, takes
    `vault_io` then `hold_sync_lock` (`:115-116`, `:122`), runs the engine child, deletes the file on every path
    (`:81`), and rebuilds state for `view`.
  - `app/src/commands.rs`, `delete_note_inner` (`:333-335`): inside `mutate` (which takes `vault_io` then the console
    lock, `:193-194`), call `commitments::delete_scope` first. A refusal is the reply's `error`, and nothing moves. For
    `Commitments`, take `crate::week::hold_sync_lock(&cs.vault)` and hold it across `write::delete`; a held lock answers
    the existing line and moves nothing (§1 item 3). `Elsewhere` takes no extra lock.
  - **The other two callers of `delete_note`** today, besides U-1's new ones. Neither needs a change.
    - The Details drawer's Archive (`app/static/js/carried/details.js:10`, `:460-473`). It draws Archive only for a
      note whose `folder` is `tasks` (`:167`), so it never sends `delete_note` for a commitment, and `Elsewhere` leaves
      a task's Archive as it is today. Any refusal shows as a toast through `KnowluKit.refusal` (`:471`). A-2's
      `console-ui` commit adds one test to `app/tests/ui_details.rs` that pins Archive to `tasks` notes, so a later
      change that offers it on a commitment trips the pin before it meets D4's refusal.
    - The Undo on the mail-applied list (`app/static/js/carried/mail.js:280`), which sends `delete_note` for a note mail
      created. Mail's created rows are notes in `tasks/` or `archive/` (`engine/src/mailapplied.rs:181-185`); mail never
      writes under `commitments/`, so that Undo falls under `Elsewhere` and nothing changes. If a later lane lets mail
      file commitments, D4 would refuse a student's Undo of a keyed one; that lane must decide it (named here so it is
      not missed). Test 21's "deleted as today" row covers what this Undo sends.
  - `app/src/main.rs`: both names in `run_console`'s list (`:270`), not the setup list (`:181`).
  - `app/static/js/data.js`: `VIEWED` (`:30`) gains both (pin 11, `app/tests/ui_shell.rs:237-245`). This one line is a
    `console-ui` commit on A-2's branch, because `app/static` is `console-ui`'s.
  - `app/tests/ui_shell.rs`: the console count (`:300`) recounted by script, with the reason.
  - `app/tests/handler_lists.rs`: one test, both in the console list and not the setup list, as `:132-140` does.
- **Files.** Edited: `app/src/week.rs`, `app/src/commands.rs` (`delete_note_inner` only), `app/src/main.rs` (`:270`
  only), `app/static/js/data.js` (`:30` only), `app/tests/week.rs`, `app/tests/commands.rs`, `app/tests/ui_shell.rs`
  (the count only), `app/tests/handler_lists.rs`, `app/tests/ui_details.rs` (the Archive pin only). Named, unchanged:
  `app/static/js/carried/details.js`, `app/static/js/carried/mail.js`, `write.rs` (`delete`), `sync.rs`
  (`RUN_LOCK_FILE`, `:262`), `app/src/account.rs`, `app/src/credentials.rs`.
- **Test first.**
  - Test 20 in `app/tests/week.rs` (§1 item 4): both argv builders, exact; with the run lock held (as `:190-193`
    holds it), each answers "a sync is running; try again in a moment" and runs no child; the `tmp\` folder is empty
    afterwards on success and on an engine exit 2.
  - Test 21 in `app/tests/commands.rs`: `delete_note` on a keyed commitment is refused by name and the note does not
    move; with the run lock held, `delete_note` under `commitments/` answers the line and moves nothing; a note in
    `tasks/` (one created as `agent:knowlu.mail` would create it) deleted through `delete_note_inner` with the console's
    context, as the mail Undo sends it, is deleted as today, with or without the run lock held.
  - Test 22: the count, pin 11 (automatic), and the `handler_lists.rs` test.
  - The Archive pin in `app/tests/ui_details.rs`: `actsHtml` draws `data-del` only under `n.folder === "tasks"`
    (`details.js:166-168`). It passes today; it is a pin.
- **Builders.** `implementer` (Opus 5.5, medium); the `data.js` line and the Archive pin by `console-ui` (Opus 5.5,
  high).
  **Reviewer.** `reviewer`, against D-2's line (P2).
- **Branch.** The lane, after E-2 and A-1.
- **Q3 approved** (Quinn, 2026-12-02: "commitments names --add, --skip").

### U-1. The Calendar's controls (D8, D9, D6's "ends the next day")

- **Change.** In `app/static/js/pages/calendar.js`, `calendar_data.js` and `app/static/css/calendar.css`, within the
  Calendar's design brief (a private paper; the main session briefs `console-ui` from it):
  - **Add:** a quiet control in the top row, the key `A`, and a press on open time (prefilled with that day and hour).
    The side panel's form: name, kind, level, days, start, end, room, "every week" or "once". An end before the start
    offers "ends the next day" and sets `overnight` only when the student sees it. Sends `commitment_add` with the view.
    "Once" sends that date's weekday with `from` = `until` = the date.
  - **Details of a commitment** (the `cal-thing` panel, `calendar.js:378-385`): edit days, start, end and room (sent as
    `set_fields` with a `meets` list or a `where` string), and name, kind and level.
  - **No** on one meeting (the pressed block carries its date): `commitment_skip` with `{note, date}`.
  - **Remove**, only when `source_uid` is null: writes nothing for 10 seconds, then `delete_note`, with the toast's
    Undo before that (the pattern of "Remove from My day", spec `:442`).
  - **Undo** until the next change: Add and No by `delete_note` on the returned `id`; an edit by `set_fields` with the
    value the page held before.
  - **An event no commitment covers** (today's soft block, `calendar.js:217`, `:374`; later days once v0.4.3's
    `calendar_events` lands): Add (the form filled in, "once") and No (`commitment_skip` with `at`).
  - **Re-read after a write.** Meetings, `meets` edits and `skipped` come from `your_week` (`calendar_data.js:50-80`),
    not from the state a write's reply carries, and today `loadWeek` (`calendar.js:137-146`) runs only at mount
    (`:486`) and when the day turns (`:298`, `:492`). So the page calls it after every successful `commitment_add`,
    `commitment_skip`, `set_fields`, `delete_note` and Undo, and in `update` on every newly painted revision
    (`router.js:7`; `data.js:82` tells no one of an unchanged one), so a sync's pulled notes show without a remount
    (§7 step 8). `your_week` writes nothing (`app/src/week.rs:28-37`), so a second read is harmless. A re-read after a
    write keeps the scroll where it is; only the mount scrolls to the day.
  - `expand` (`calendar_data.js:50-80`) leaves out a row's `skipped` dates.
  - `KIND_WORD` (`calendar.js:30`) gains `work`, `meeting`, `exam` and `task-block`, the `CONSOLE_KINDS` it lacks
    (`commitments.rs:3650-3651`).
  - The header comment (`calendar.js:1-18`) stops saying the page is read-only. `A` is free: the keys it lists are
    T, J, K, G, N, Shift, 1 to 7 and Ctrl (`:11-15`).
- **Files.** Edited: the three static files and `app/tests/ui_calendar.rs`. No contract-list file.
- **Test first.** Test 23's seven rows (spec `:814-821`), and P6's rewritten pin. Test 23 gains two rows: each
  successful write (the five above) re-reads `your_week`; a new revision in `update` re-reads it.
- **Builder.** `console-ui` (Opus 5.5, high). **Reviewer.** `reviewer`.
- **Branch.** The lane. It builds from v0.4.3's reviewed T2 and merges after A-2 and E-3, and after T2 is on `main`:
  `commands_split_by_shell_and_console` (`app/tests/ui_shell.rs:296-309`) fails while the page sends a command that is
  not in `run_console`'s list.
- **Q1 answered yes** (the time and room edits) **and Q2 answered yes** (No on an uncovered event), Quinn, 2026-12-02:
  "Yes (Recommended)" to each.

### A-3. Link your own calendar after setup (D12) — CR

- **Change.** In `app/src/new_term.rs`, beside v0.4.6's `relink_school_calendar`, `link_personal_calendar(url)` (§3):
  1. Rewrite `webcal://`, then `validate_for("calendar_ics", …)` (`app/src/lms_link.rs:826-838`). A rejected link
     writes nothing anywhere.
  2. Signed out: "Sign in to Knowlu first", nothing written. How "signed out" is read is what `relink_school_calendar`
     does (`unverified` until v0.4.6 merges). Only that read is taken from it: it writes nothing in `config/` (v0.4.6
     plan `:713-714`), so it has no lock this step could borrow for step 4.
  3. `store_source(&api_base(), &session_target(profile_id), "calendar_ics", url)` (`lms_link.rs:801-805`;
     `app/src/account.rs:42`, `:107`; precedent `:1031`), never `PENDING_TARGET` (`account.rs:32`). The profile id is
     `account::profile_id_or_derived(&stored, &cs.vault)` (`account.rs:1133-1135`), as the console's own
     `profile_id_of` reads it (`:1137-1140`) and v0.4.4's T7 does (v0.4.4 plan `:578-579`). Never the raw
     `settings.json` value: an edited or restored file could name another profile, or `../x`, and send this student's
     calendar address to that profile's account. `account.rs` stays unedited.
  4. Take the `Scheduler.running` hold that v0.4.4's `add_source` takes (v0.4.4 plan `:576-580`): T7's helper if it is
     on `main`, else the same copy of `updates::hold_for_install` (`app/src/updates.rs:110-124`; the flag is
     `scheduler.rs:58`, managed at `main.rs:235`). A held flag writes nothing to `config/ingest.yaml`. The reply is a
     named refusal that says the account copy is saved (when step 3 saved it) and asks the student to try again in a
     minute; the words are the implementer's. *Why:* `pystr::write_text` is a plain `std::fs::write`, which truncates
     and then writes (`engine/src/pystr.rs:90-97`), so a slot's `ingest` or `coursework` child could read a cut file,
     and v0.4.4's Add does its own read-modify-write of the same file; without one hold, one edit is lost.
     Holding it: `scaffold::link_personal_calendar_config` (§3), beside `restore_capability_url`
     (`app/src/scaffold.rs:629-651`), by its method: read through `pystr`, replace exact text, write through `pystr`.
     D12's four shapes of `calendars:` (spec `:500-510`, as setup writes them at `scaffold.rs:536-557`); any other is
     refused by name, the reply naming the account copy as saved. If the store failed while signed in, the address goes
     into the vault instead (setup's rule, `scaffold.rs:617-628`), under the same hold. Then release the hold.
  - Wiring: `run_console`'s list (`main.rs:270`), the count, `handler_lists.rs`.
  - The reply is built here, never `finish_with`'s (§1 item 5).
- **Files.** Edited: `app/src/new_term.rs`, `app/src/scaffold.rs` (the new function only), `app/src/main.rs` (`:270`),
  `app/tests/ui_shell.rs` (the count), `app/tests/handler_lists.rs`, a new `app/tests/link_calendar.rs`. Named,
  unchanged: `app/src/account.rs` (`session_target`, `api_base`, `profile_id_or_derived`), `app/src/credentials.rs`
  (reached through `session_target`), `engine/src/wincred.rs`, `app/src/lms_link.rs`, `app/src/updates.rs` and
  `app/src/scheduler.rs` (the hold).
- **Test first.** Test 24's six rows (spec `:822-830`), and two more:
  - a stored id that fails `is_profile_id` (`account.rs:1120-1124`), such as `../x`, stores under the derived id's
    target, `session_target(profiles::id_for(vault))`;
  - with `Scheduler.running` set (the field is `pub`, `scheduler.rs:48`, `:58`), `config/ingest.yaml`'s bytes are
    unchanged and the reply names the refusal.
  The fetch, the store and the `Scheduler` are passed in; no test leaves the machine or touches the real Credential
  Manager (if one must, it holds the file's `CREDMAN_LOCK`, `CLAUDE.md`).
- **Builder.** `implementer` (Opus 5.5, **high**). **Reviewers.** `reviewer` and `contract-reviewer` (a capability URL).
- **Branch.** P11's second PR, `feat/v048-calendar-link`, built on v0.4.6's integration branch once C13 is in it;
  merges after that branch reaches `main`. It does not wait for A-2: the two share only `main.rs:270`, the console
  count and `handler_lists.rs`, so if the lane lands first A-3 rebases on it and recounts (§4). **Check before
  starting:** read `relink_school_calendar` as merged: its module, its store path and how it reads "signed out" (spec
  §10 item 6). If any differs from D12, stop (§8). Its locks are not checked: step 4 takes its own hold.
- **Rests on no question.**

### U-2. "Link your calendar" in Settings → Sources (D12)

- **Change.** `app/static/js/carried/sources.js`: an action on the personal calendar's row if the list shows one, else
  an action of its own; a paste box; it sends `link_personal_calendar`; the page never writes the address back after
  the reply. A source never has two rows.
- **Files.** Edited: `sources.js`, a new `app/tests/ui_sources_calendar.rs` (P12). Contract list: none edited, none
  named.
- **Test first.** The action exists in both places, sends `link_personal_calendar` with the pasted text, adds no row,
  and draws the reply's words, never the address.
- **Builder.** `console-ui` (Opus 5.5, high). **Reviewer.** `reviewer`.
- **Branch.** P11's second PR, after A-3; after v0.4.3's T13, v0.4.4's T9a rows and v0.4.6's C15a are on `main`.

### D-1. The reference docs (after the code)

- **Change.** `docs/reference/engine-commands.md`, the `commitments` entry (`:137-152`): `--add` and `--skip`, their
  input, output and exits. `docs/reference/app.md`: the three commands and the recounted handler counts (`:7-10`).
  `HANDOFF.md`: the release's state, and H-24's two week-calendar gaps closed. The running list
  `docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md` gains §11's three lines.
- **Files.** The four docs above. Contract list: none edited, none named.
- **Builder.** `docs-keeper` (Sonnet 5.5, high). **Reviewer.** `reviewer`.
- **When.** After every lane task is in; again for A-3 and U-2 in their PR.
- **Q1 to Q3 answered** (Quinn, 2026-12-02): it documents the two flags and the `at` form, and `app.md:22`, which says
  `set_fields` edits a commitment's `kind`/`level` only, gains `meets` and `where`.

### D-2. CLAUDE.md's `commitments` line (a rule Quinn approved, 2026-12-02)

- **Change.** `CLAUDE.md:81`: "`commitments` without `--confirm` or `--registrar` always exits 0" becomes "`commitments`
  without `--confirm`, `--registrar`, `--add` or `--skip` always exits 0", and the sentence that follows gives `--add`
  and `--skip` `--confirm`'s rule: they write as the student through `write`, journal first, and exit 2 having written
  nothing on bad input. Nothing else. Quinn, 2026-12-02, approving "commitments names --add, --skip".
- **Files.** `CLAUDE.md`. Contract list: none edited (the list at `CLAUDE.md:138-140` is not this line).
- **Builder.** The main session, never `docs-keeper` (Quinn's answers of 2026-12-02). **Reviewer.** `reviewer`, on the
  lane PR.
- **When.** The lane's first commit (L-0), so it reaches `main` in the lane PR, together with `--add` and `--skip` and
  never before them. After that PR merges, the main session applies the line to the main checkout by hand, in merge
  order with the other two approved CLAUDE.md edits, and checks that theirs are still there (§4, D-2's row).

### D-3. A19, re-signed with `where` (Quinn's answer to Q1)

- **Change.** Under D5 of the phase-2 spec (`docs/specs/2026-09-24-commitment-model-phase2-design.md:60-72`), one dated
  line recording Quinn's answer to Q1, quoted: asked "May a student change a class's days, times and room in its
  Details, and keep their version?", Quinn, 2026-12-02: "Yes (Recommended)". So the console may set a confirmed
  commitment's `meets` and `where`, as well as `kind` and `level`.
- **Files.** `docs/specs/2026-09-24-commitment-model-phase2-design.md`. Contract list: none edited, none named.
- **Builder.** `docs-keeper` (Sonnet 5.5, high). **Reviewer.** `reviewer`.
- **When.** Today, into the lane, with no wait.

### I-1. The merge train

- **What `integrator` (Opus 5.5, high) does.** Merges each task into the lane on green tests and its reviewers' PASS;
  rebases the lane by §4's table as other releases reach `main`; recounts the console list by script; runs the full
  gates and confirms `ci.yml` is green; opens the lane's PR when §4's wave 5 conditions hold, then the second PR (P11).
  Each PR names what was rebased over and how each conflict was resolved.

### P-1. The live proof (main session)

§7. No subagent holds a session.

## 6. Fidelity ledger

One row per task. "§4" is the spec's commands section, "§6" its list of what must not break. In "Rests on", Q1, Q2
and Q3 are all answered yes (Quinn, 2026-12-02); the column records which answer each task carries out.

| Task | Spec decisions | Spec tests | §4 exits and §6 items it carries | Rests on |
|---|---|---|---|---|
| L-0 | header (Contract, a plan first, `:17-19`) | — | — | — (carries D-2) |
| W-1 | D7 | 15 | §6 items 10, 13 | nothing |
| C-1 | D5 ("What `sync` sends") | 17 | §6 items 1, 2, 3 | Q2 (the `at` row) |
| E-1 | D1 (engine), D10 | 1, 2 | §6 items 5, 6; §10 item 8 | Q1 |
| X-1 | D3, D5 (the exits) | 18a, 18b | §4's exit 0 and exit 2 for both modes, the `clap` refusals; §6 item 4 | Q3; Q2 (the `at` rows) |
| A-1, U-0 | D1 (app), D8 (the Details row) | 19 | §6 items 5, 6, 8 | Q1 |
| E-2 | D3, D6, D4 (the check) | 3, 4, 5, 9 | `--add`'s exits; §6 items 4, 5, 6, 7, 9 | Q3 |
| E-4a | D2, D10 | 11 (D2 half), 14 | §6 items 7, 10, 11; §10 item 4 | Q1 |
| A-2 | D8 (the commands, the count), D4 (the wiring, the lock), D9 (the Undo path) | 20, 21, 22 | §6 items 4, 8, 9 | Q3 |
| E-3 | D5 (the keys, `--skip`, `commitment_busy_on`, `skipped`), D10 | 6, 7, 8, 10 | `--skip`'s exits; §6 items 1, 2, 4, 6, 11; §10 item 9 | Q3; Q2 (the `at` form) |
| E-4b | D5 (the effect), D6 (its known limit, unchanged) | 11 (skip half), 12, 13, 16 | §6 items 10, 11 | Q2 (test 16) |
| U-1 | D8, D9, D6 (the page's flag), D1 (the Details edits) | 23 | §6 item 8 (the page sends, the engine checks) | Q1, Q2 |
| A-3 | D12 | 24 | §6 items 9, 12 | nothing (waits for v0.4.6's C13) |
| U-2 | D12 (the action) | its page checks | §6 item 12 | nothing |
| D-1 | §4 "Reference docs", D10 | — | — | Q3, Q2; Q1 (one line) |
| D-2 | §4 "Reference docs", §12 Q3 | — | §6 item 4 as a rule | Q3 (approved; the main session's edit, in the lane PR) |
| D-3 | D1 ("A19 is re-signed") | — | — | Q1 (answered) |
| I-1 | D8 (the count), §9's order | — | §6 item 13 | — |
| P-1 | §8 | the live run | §6 items 1, 2 seen on a second computer | — |

**Every decision has a task.** D1: E-1, A-1, U-0, U-1, D-3. D2: E-4a. D3: E-2, X-1. D4: E-2, A-2, U-1. D5: C-1, E-3,
E-4b, X-1, U-1. D6: E-2, E-4b, U-1. D7: W-1. D8: A-2, U-1, I-1. D9: A-2, U-1. D10: E-1, E-4a, E-3, and every task that
runs the oracle. D11 builds nothing; its list stays the later list. D12: A-3, U-2.

**Every §6 item has a task and a test.** 1 and 2: C-1 (test 17), E-3 (tests 6, 8), P-1 step 9. 3: no `cloud/` file in
any task; C-1. 4: X-1 (test 18), E-2 (test 4), E-3 (test 7), A-2 (test 20). 5: E-1, A-1, E-2 (tests 2, 3, 19). 6: E-3
(test 8), E-4a (test 14's agent row), E-2 (a note with no key: test 3's agent-pass row). 7: E-4a (a file read only;
test 14). 8: A-1, A-2 (every check is an engine function). 9: A-3 (test 24's target row and its stored-id row), E-2 (the
token from `config/actor.yaml`). 10: W-1, E-4a,
E-3, E-4b (the oracle and golden tests unchanged). 11: E-4a, E-4b (test 11). 12: A-3 (test 24's last row), U-2. 13:
every task's gates; I-1.

## 7. The live proof (P-1, the main session, on staging)

The spec's §8, run by the main session against staging, never production. A dev build of the lane; two scratch profiles,
each on its own scratch vault; one staging account; driven through the page's DOM only, never by keyboard or mouse
input. No subagent holds a session. Steps 1 to 6, 8 and 9 run when every lane task is in, before the lane's PR is
called ready. Step 7 runs when A-3 and U-2 land, before their PR is called ready.

**Step 0, the vaults.** Profile A's vault needs at least one confirmed class, ideally a weekly calendar series (so step
3 can show D2). The scratch-vault script does not copy `commitments/` until v0.4.6's C20 lands (§1 item 6). So:
- if C20 is on `main`, copy a made-up source vault that holds a series-backed class note, its series file and its
  snapshot;
- otherwise make the vault through setup on staging and confirm a weekly class from a calendar the main session
  controls, holding only made-up events (`unverified` that one exists for staging; §12 item 8);
- if neither is possible, step 3 runs on a class with no series key, and the PR says that D2 rests on test 14 alone.

**On profile A:**
1. On the Calendar, add a shift: work, hard, Tue and Thu 17:00–21:00, with a room. The block appears; Home's free time
   for Tuesday drops by four hours, and the plan refits. The note in `commitments/` has the shape of the spec's first
   §3 example, and its journal record is first, as the student, via `dashboard`.
2. Add a Friday night shift, 22:00–02:00, with "ends the next day". Friday evening and early Saturday are busy. The note
   holds two `meets` entries.
3. *(Q1.)* Open a class's Details. Change its room, then its start time. The block moves and that day's free time
   follows. For a series-backed class, check the next week too, and that the old hour is free and draws no block,
   though the snapshot still holds the class there (D2).
4. Say No to one meeting of that class. That date frees and next week's meeting stays. Undo once (the marker moves to
   `archive/`), see the meeting return, then say No again.
5. Remove the Thursday shift you added and wait out the 10 seconds. Then open a class Knowlu found: Remove is not
   offered.
6. *(Q2.)* Say No to an event from the personal calendar that no commitment covers. Its time frees.
7. *(A-3, U-2.)* In Settings → Sources, link a personal calendar by pasting its secret address. Run a slot. Its events
   appear. `config/ingest.yaml` names `personal` with `'cloud:personal'`, and no log line or reply holds the address.

**Then sync A, and on profile B (the same account, a second scratch vault), sync:**
8. B shows the shift, the room and time change, the skipped meeting, the Friday night shift, and the `at` decline.
9. B has no proposal card for any of them. Its `commitments/` holds exactly the notes and markers A wrote, and
   A's `state/calendar-series.json` did not arrive (it never leaves the device).

**Afterwards.** The PR says what was run and what was seen. Both scratch profiles are removed (profile, vault,
credentials, autostart), as every live proof's are. Production is not touched.

## 8. Stop conditions

A task that meets one stops, reports to the main session, and does not merge.

1. **A frozen reference or a read-model reference moves.** Any of the eight Python-written references, or
   `surface-today-{s1,s1-migrated,full}.json` (`engine/tests/surface_oracle.rs`). The engine is wrong; nothing is
   regenerated.
2. **A tripwire fails,** or `local_card_note` returns anything but `None` for a `one:` marker or an added note
   (`commitments.rs:6103`, `:6114`; `sync.rs:521-533`).
3. **A contract-list file needs an edit** beyond C-1's test module: `write.rs`, `journal.rs`, `yamlemit.rs`, `ids.rs`,
   `ledger.rs`, `sync.rs`'s code, `approvals.rs`, `account.rs`, `credentials.rs` or a fixture. Re-plan first.
4. **A carried commit needs more than a conflict resolution.** E-1 or A-1 finds the branch's code does not apply
   without a change of behaviour, or test 46 needs a change other than its count.
5. **A note would span more than one frontmatter line,** or a write needs a parse and re-dump. `front_matter` refuses
   the first (`commitments.rs:475-496`); nothing may work around it.
6. **An exit 2 leaves a trace:** a note, a journal record or a `tmp\` file after `--add` or `--skip` refuses.
7. **`--add` could write as an agent,** or any write lands with an actor other than the vault's own token.
8. **The calendar address shows up** in a reply, an `error`, a log line, or the vault while the account holds it.
9. **v0.4.6's `relink_school_calendar` is not what D12 assumes** (module, store path, or how it reads "signed out"):
   A-3 stops and the main session re-plans it.
10. *(Retired: Q1 to Q3 were answered yes on 2026-12-02, so no answer can go against a recommendation.)*
11. **An edit to `site/terms.html`, `site/privacy.html`, `VISION.md` or `CLAUDE.md` seems needed** beyond D-2. Nothing
    is edited; it is added to §11 or put to Quinn.
12. **The live proof sees a proposal card on profile B,** or a change that did not arrive. No PR is called ready.
13. **A gate is not green:** a warning beyond the accepted `.rsrc` line, a fourth ignored test, the eol check or the
    pinned actions.

## 9. What must not break

The spec's §6, every item, plus what this plan found.
1. Proposal cards and `state/calendar-series.json` never leave the device. `LOCAL_CARD_KINDS` (`commitments.rs:27`),
   `local_card_note` (`sync.rs:521-533`) and both tripwires (`commitments.rs:6103`, `:6114`) are unchanged and pass.
2. Only a confirmed note or a decline marker syncs from `commitments/`. The two new shapes are exactly those.
3. The server's note-path rules stay as they are: no `cloud/` diff and no migration.
4. `commitments` with no write flag always exits 0. `--add` and `--skip` exit 0 or 2, and on 2 write nothing.
5. Journal first, single-line surgery, one emitter. No note is parsed and re-dumped. `meets` is one line.
6. Judge once: no agent re-sets a field the student set; an agent's change to a commitment is a check card, never an
   amend; a note with no key is never touched by an agent.
7. `rank` stays deterministic and calls no model. D2's journal read is a file read; the same vault gives the same week.
8. `app/src/commands.rs` computes nothing. Every check is an engine function.
9. No single-user assumption. The session target comes from the profile's own id; the actor from `config/actor.yaml`.
10. The frozen references and the three read-model references do not move.
11. `commitment_busy_on` and `WeekCalendar` agree on every date, with skips and with D2.
12. A calendar address is never logged, never in a reply's `error`, and never in the vault while the account holds it.
13. Every gate holds: the workspace build and tests with 0 warnings (the `.rsrc` line accepted), the eol check, the
    SHA-pinned actions, and exactly three `#[ignore]` tests.
14. **Moved on purpose, with a reason in the commit:** the Details pin (`app/tests/ui_details.rs:170-176`, P5) and the
    Calendar's read-only pin (`app/tests/ui_calendar.rs:119-145`, P6). No other existing test changes its assertions
    except test 46's count (A-1) and the console count (A-2, A-3).
15. W-1, merged alone to `main`, changes nothing for a vault whose template has no inverted class: every fixture
    vault's (spec `:384-387`).

## 10. What waits for Quinn's word, and the checkpoints

**Waits for Quinn's word:**
1. **The v0.4.8 tag.** No task waits for it, and no task waits for any earlier release's tag.
2. **Any production act** (none is planned).

D-2 and D-3 no longer wait: Quinn approved D-2's rule and answered Q1 on 2026-12-02. Nothing waits for Draft A or
Draft C to be signed (Quinn, 2026-12-02: "Build on my rulings, sign later (Recommended)").

**Not a go from Quinn: the lane's merge to `main`.** Quinn ruled "Merge as it passes" on 2026-12-02. The lane merges on
green CI and a PASS (P1), carrying D-2 in the same PR. Its other conditions: the live proof's steps 1 to 6, 8 and 9,
and v0.4.3's T2 on `main`, because U-1 merges only after T2. If T2 is late, U-1 follows in its own PR. The lane's PR
then says no student can see the change yet (`CLAUDE.md`, "Workflow"), and P-1's steps 1 to 6, 8 and 9 move to U-1's
PR. Nothing in the lane moves money or touches production.

Nothing in this plan moves money, deploys to production, or edits signed or published text other than D-2 and D-3. The
live proof runs on staging.

**Checkpoints for Quinn.**
- **The lane's PR:** the live proof's record (§7), every review report, and D-2 and D-3 in it.
- **The second PR (A-3, U-2):** step 7 of the proof.
- **The tag.**

## 11. Before the pilot

No sentence is edited now (Quinn, 2026-12-02). These published sentences become stale or need a second look when this
release ships; D-1 adds them to `docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md`:
1. `site/privacy.html:63`: "Only what you confirm or decline is copied". Commitments a student adds, single meetings
   they say No to, and single calendar events they say No to (Q2), now sync too. The `at` key holds a date and two
   times, never a title.
2. `site/privacy.html:80`: "the classes and other commitments you confirm". It should also cover the ones a student
   adds.
3. `site/privacy.html:82`: "the secret address of your own calendar if you add one". It already covers D12's link; it is
   listed so the pass reads it against D12's known limit, that a link added after setup reaches only the computer that
   added it (spec `:517-521`).

No signed sentence in `VISION.md` becomes stale: the student's own write acts at once, with Undo (`VISION.md:44`), and
Knowlu still never edits the student's other calendars (`VISION.md:143-146`). `CLAUDE.md:81` is D-2's, not the pass's.

## 12. Not verified

Each has the check that settles it. The reviewer starts here, after §1.
1. **The branch commits apply cleanly to `main`.** E-1's and A-1's first check (spec §10 item 1). Round 1's fact-check
   found the six commits' file lists match this plan (`git show --stat`); only a cherry-pick settles whether they apply.
2. **D2's journal read cost.** E-4a measures it (P9; spec §10 item 4).
3. **Where v0.4.3's `calendar_events` takes its events. Settled:** `feat/v043-read-model` (`b35d2d45`, T1) builds it
   from `l.cal.events_on` and `l.cal.spans_on` (`engine/src/surface.rs:1309-1330`, read by the review with `git show`
   and in the on-disk `v043-read-model` worktree). So E-4a's `surface.rs` case is P9's limit alone; `integrator`
   checks at T1's merge that it still reads `l.cal` (spec §10 item 5).
4. **v0.4.6's `relink_school_calendar`:** how it reads "signed out". A-3's check before starting (spec §10 item 6). Its
   locks are not relied on: it writes nothing in `config/` (v0.4.6 plan `:713-714`), and A-3 takes its own hold.
5. **Whether v0.4.6's C13 adds a command that takes `view`,** and so edits `data.js`'s `VIEWED`. Its plan does not list
   `data.js`. `integrator` checks at the rebase; pin 11 fails loudly if it is missed. **v0.4.3's T12 half is settled:**
   on `feat/v043-records-settings` (`d907cc7e`, as the re-review cites it; read here in the on-disk `v043-records`
   worktree) T12 adds `source_reads`, `update_times`, `set_update_times` and `export_vault`
   (`app/src/commands.rs:595-598` there), none of which takes `view`, and `data.js:30` there is unchanged from `main`.
   v0.4.4's T7 is not a candidate either: its three commands take no `view` (v0.4.4 plan `:561-572`).
6. **The Calendar's design brief** (a private paper): its decision 14, its dashed "is this yours?" block, its Calendars
   list (spec §10 item 11). The main session briefs U-1 from the paper.
7. **The toast and Undo helper U-1 uses.** U-1 reads the page's kit before writing; if it must edit a shared script,
   it says so and the file joins §4's table.
8. **A calendar with a weekly series of made-up events on staging,** for §7's step 0. The main session checks before
   the proof; the fallback is in step 0.
9. **`set_fields` holds no sync run lock** (spec §10 item 10). Unchanged here; F-04 adds two fields to today's
   behaviour. Not this release's fix.
10. **The branch's own line numbers.** Three were spot-read in the on-disk `o3-long-onboarding` worktree (header), and
    round 1's fact-check also read `app/static/console.js:13` and test 46's `EDITABLE.len() == 15`
    (`app/tests/commands.rs:1009`) there; the rest are the spec's, checked in its round 1 against
    `origin/feat/o3-long-onboarding`.
11. **Whether v0.4.3's T15 has started.** `HANDOFF.md:31` says it "follows both" v0.4.3 branches; the v0.4.6 plan
    `:305` says "T15 is being built now"; round 1's fact-check found `check_course_status` only in docs commits on
    fetched branches. An unfetched branch could hold it. P3 does not depend on the answer; `integrator` checks at each
    rebase of E-1's region and `set_fields_inner`.

## 13. Questions that are Quinn's

None is open. The spec's three questions, and whether any build waits for Draft A or Draft C to be signed, were answered
on 2026-12-02. The record is PR #133 (branch `docs/answers-1202`, reviewed in
`docs/reports/2026-12-02-answers-record-review.md`).
- Q1 (a class's days, times and room in Details): Quinn, 2026-12-02: "Yes (Recommended)".
- Q2 ("No" on an event from their own calendar they never added): Quinn, 2026-12-02: "Yes (Recommended)".
- Q3 (CLAUDE.md's `commitments` line names `--add` and `--skip`): approved by Quinn, 2026-12-02, as "commitments names
  --add, --skip"; the main session's edit in the lane PR (D-2).
- Draft A and Draft C: Quinn, 2026-12-02: "Build on my rulings, sign later (Recommended)". No task here waits for either.

## 14. What round 1 changed

One line per finding of `docs/reports/2026-12-02-v048-plan-review.md` and its fact-check.
- **I1:** A-3 takes the profile id from `account::profile_id_or_derived` (§3, step 3); test 24 gains the stored-id row.
- **I2:** A-3 patches `calendars:` only under v0.4.4's `Scheduler.running` hold (step 4); §4 gains the `config/ingest.yaml` row; test 24 gains the held-flag row; the reliance on `relink_school_calendar`'s locks is gone (step 2, A-3's check, §8 stop 9, §12 item 4).
- **I3:** every Q3 "under no" line (X-1, E-2, E-3, A-2, §13) now has `--confirm` refuse `add` or `skip` beside `--actor`, and X-1 gains that row.
- **I4:** U-1 re-reads `your_week` after every successful write and Undo and on each new revision; test 23 gains two rows.
- **M1:** §12 item 3 settled (T1 reads `l.cal`); E-4a's `surface.rs` case is P9's limit alone, with `integrator`'s check at T1's merge.
- **M2:** the `--add`/`--skip` `clap` pair moved from 18a to 18b.
- **M3:** §4 gains the "Under Q1 no" order: E-2 at once, A-2 and E-3 after E-2 only.
- **M4:** A-3 no longer waits for A-2; whichever reaches `main` second rebases (§4, A-3's branch).
- **M5:** §0, P1 and §10 name v0.4.3's T2 on `main` as a lane merge condition, with U-1's own PR as the fallback.
- **M6:** partly wrong about the code: the drawer draws Archive only for `tasks` notes (`details.js:167`), so it never sends `delete_note` for a commitment. A-2 names the drawer as a caller and adds a pin that keeps Archive to `tasks`.
- **M7:** test 3 gains the agent-pass row: `rank`'s commitment passes (with `detect_changes`) and a `--registrar` merge. It uses `rank`, not the `commitments` report the review named, because the report never writes a note (`cli.rs:1045-1048`).
- **M8:** U-2, D-1, D-2 and D-3 state their contract-list status; D-1 is marked assumed (Q3, Q2, and Q1 for `app.md:22`), with its other-answer lines.
- **M9:** the lane's merge moved out of §10's "Waits for Quinn's word" (and §0's), worded as merging on green CI and a PASS once Q1 to Q3 are answered.
- **M10:** L-0's owner is the main session; `integrator` merges into the lane from then on (P1, L-0).
- **Fact-check, §1 item 8:** corrected. `:4861` can pass an empty key, so `--add`'s body is chosen by its caller (new P15; E-2, §3), and a pin keeps the keyless card's body. The spec's D3 (`:195-199`) carries the same miscount.
- **Fact-check, §1 item 11:** the search's hits are listed in full and described correctly; the conclusion stands.
- **Fact-check, E-1 and W-1 files:** each names its test additions beside the code region (E-1's carried test near the file's end; W-1's test 15 in the module at `weekcal.rs:466`); §4's E-1 row too.
- **Fact-check, not confirmed:** P3 no longer says T15 is not started (§12 item 11); §12 items 1, 5 and 10 record what the fact-check did confirm. The brief and staging items were already `unverified`.

## 15. What round 2 changed

One line per finding of `docs/reports/2026-12-02-v048-plan-rereview.md`, then Quinn's answers of 2026-12-02. Applied by
the author; no third review.
- **N1:** applied. The header, §13 and every task quote Quinn's answers; each "assumed until Quinn answers" line is
  now "answered yes" (or "approved", for Q3) with the date, and its "under no" text is dropped (P4; §8 stop 10
  retired; §4's "Under Q1 no" order dropped). D-2 is the main session's edit, the lane's first commit (L-0), carried in
  the lane PR and applied to the main checkout by hand after that PR merges; no `docs-keeper` edits CLAUDE.md. D-3 is
  `docs-keeper`'s A19 line, today, with no wait. §0, P1, §4's wave 5 and §10 drop the answers condition and "D-2 on
  `main`" from the lane's merge. P2 stays, reworded: briefs quote D-2's line because agents load the main checkout's
  CLAUDE.md. No task's code, test or order changed.
- **N2:** applied. §4's D-2 row names all three approved CLAUDE.md edits (this lane's `:81`; v0.4.4's T0 at
  `:138-140` and its two pointers at `:104`, `:107`; v0.4.7's `links.rs` at `:138-140`), and the main session applies
  them to the main checkout in merge order, checking after each that the others are still there.
- **N3:** applied. A-2 names `app/static/js/carried/mail.js:280` as the third caller (its rows are `tasks/` or
  `archive/` notes, `engine/src/mailapplied.rs:181-185`), and the D4 consequence if mail ever files commitments. Test
  21's "deleted as today" row is a `tasks/` note deleted through `delete_note_inner` with the console's context, with or
  without the run lock. `mail.js` joins A-2's named, unchanged files.
- **N4:** applied. §12 item 5 settles the T12 half (`d907cc7e`; `commands.rs:595-598` in the `v043-records` worktree,
  no `view`, `data.js` unchanged); only C13 stays `unverified`. §4's A-2 row says so.
- **Quinn's answers:** A (Draft A and Draft C) leaves nothing here waiting on a signature (header, §10, §13); D and E
  are Q1 and Q2, answered yes; F's "commitments names --add, --skip" is Q3, approved, and D-2 is the main session's;
  F's other two edits and G (Disconnect, next release) belong to other releases, and only F's two CLAUDE.md lines touch
  this plan (§4's D-2 row). B and C (v0.4.7) change nothing here. Only the tag and production acts wait for Quinn.

