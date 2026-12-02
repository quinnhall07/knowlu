FAIL

# v0.4.8 plan review, round 2 of 2

**Document:** `docs/plans/2026-12-02-v048-calendar-own-things-plan.md` (draft r2, untracked on `docs/v048-plan`).
**Against:** round 1 (`docs/reports/2026-12-02-v048-plan-review.md`), the spec on `origin/main` (`bad3939d`), `CLAUDE.md`
in this worktree, the v0.4.4 and v0.4.6 plans, the v0.4.3 note, and the local branches `feat/v043-read-model`
(`8f505e99`), `feat/v043-records-settings` (`7f3f2b30`), `feat/v0.4.4-sources` (`1093303a`) and
`feat/v0.4.6-new-semester` (`0a8cdb40`). Also `origin/docs/answers-1202` (`3139511a`, pushed, not merged).
**Reviewer:** `reviewer`, spec/plan mode, last round. Nothing was edited but this file.

## Verdict

All four Important and all ten Minor findings of round 1 are closed (table below). Every task still traces to a D
decision. No task waits on a count or on wording, and none edits the terms or the privacy page. There is no single-user
assumption, no frozen or read-model reference is regenerated, and the roles follow the map with nothing on Fable.

One new Important finding stops a PASS. It is not in the plan's code tasks. Quinn's answers to Q1, Q2 and Q3 are
already recorded, but the plan still asks them and gives the CLAUDE.md edit to an owner the answer rules out (N1). All
three answers are the recommended ones, so the fix is a text pass, and no task's behaviour changes. Because this is the
last round, N1 also goes under "For Quinn".

## Round 1, closed

| Finding | Closed by | Checked against |
|---|---|---|
| I1 | §3, A-3 step 3, test 24's stored-id row | `account.rs:1120-1124` (`is_profile_id`), `:1126-1135` (`profile_id_or_derived`, `pub`), `:1137-1140`; `profiles.rs:24` (`id_for`) |
| I2 | A-3 step 4, the new §4 row, the held-flag row, the removed reliance (step 2, §8 stop 9, §12 item 4) | `updates.rs:110-124`; `scheduler.rs:48`, `:58`; `main.rs:235`; `pystr.rs:90-97`; `scaffold.rs:536-557`, `:617-651`; v0.4.4 plan `:483-491`, `:572-580`; v0.4.6 plan `:713-714` |
| I3 | X-1, E-2, E-3, A-2, D-1 and §13 now carry the "under no" `--actor` refusal | `engine/src/main.rs:94`, `:104-107`, `:710-716` |
| I4 | U-1 "Re-read after a write", test 23's two new rows | `calendar.js:136-145`, `:296-299`, `:484-494`; `router.js:7`; `data.js:82`; `week.rs:28-37` |
| M1 | §12 item 3 settled; E-4a's `surface.rs` case narrowed to P9 | T1 on `feat/v043-read-model` |
| M2 | the `--add`/`--skip` pair is in 18b | X-1 |
| M3 | §4 "Under Q1 no" | §4 |
| M4 | A-3 no longer waits for A-2 | §4 "after", A-3 Branch |
| M5 | §0, P1, §10 name T2 on `main`, with U-1's own PR as the fallback | `feat/v043-read-model` has T2 (`8f505e99`) |
| M6 | corrected: Archive is drawn only for `tasks` (`details.js:166-168`); A-2 adds a pin | `details.js:458-473` (see N3 for a third caller) |
| M7 | test 3's agent-pass row through `rank`'s commitment passes and a `--registrar` merge | `cli.rs:411`, `:885-890`, `:926-931`, `:1036-1048`. The confirmed-note loop skips a note with no key (`commitments.rs:4057-4058`), so the row is expected to pass. |
| M8 | U-2, D-1, D-2, D-3 headers | §5 |
| M9 | the lane's merge is out of "Waits for Quinn's word" | §10 |
| M10 | L-0 is the main session's | §5 L-0, P1 |

## Cites spot-checked (all match)

`commitments.rs:27`, `:111`, `:1386`, `:3646`, `:3690`, `:4286-4295`, `:4338`, `:4449`, `:4490-4505`, `:4761`,
`:4826-4863` (the keyless card does reach `create_confirmed` at `:4861` once no signature matches and the key is not
registrar-shaped), `:5259`, `:6103`, `:6114`, `:8521`, `:8531`, `:8569`; `weekcal.rs:253`, `:307`, `:425`, `:466`,
`:1423`; `sync.rs:522`, `:2717`; `surface.rs:2492`; `app/src/main.rs:270`; `app/tests/ui_shell.rs:300` (73);
`app/src/commands.rs:333`; `app/src/week.rs:122`.

`app/tests/commands.rs:1009` is a closing brace in this worktree. §12 item 10 says it was read on the branch, so that
is as stated.

## Important

**N1. The plan asks Quinn three questions Quinn has already answered, and it gives the CLAUDE.md edit to `docs-keeper`,
which the recorded answer rules out.**
- **Where:** the header "Three questions are open"; P1, P2 and P4; every "Assumed until Quinn answers" line; D-2 (its
  builder and "When"); D-3 ("waits for Quinn's word"); §0 and §10 (the lane merges "once Q1 to Q3 are answered"); §13.
- **Conflicts with:** `origin/docs/answers-1202` at `3139511a`, which is pushed and reviewed
  (`docs/reports/2026-12-02-answers-record-review.md` on that branch) but not merged:
  - The spec's new governing paragraph (`docs/specs/2026-12-02-calendar-own-things-design.md:8` on that branch) records
    Q1 and Q2 as "Yes (Recommended)" and Q3 as approved, the CLAUDE.md line being one of three edits Quinn approved.
  - The same answers appear at `:984`, `:992` and `:998`, and in `HANDOFF.md:70-71` on that branch.
  - Its D-2 row (`:889`) says: "D-2 (`docs-keeper`) writes only the A19 line. The main session makes the CLAUDE.md
    line in the lane PR, before E-2 merges; no `docs-keeper` edits CLAUDE.md."
  - Its `:918` says "Q1, Q2 and Q3 are answered yes; only the tag waits for Quinn."
  - The dispatch says the questions are unanswered, but the record made later the same day supersedes it.
- **Failure scenario:**
  - At this plan's checkpoint, the main session puts §13's three questions to Quinn again. That breaks "nothing ruled
    is re-asked" and costs Quinn a round for questions already settled.
  - `docs-keeper` is dispatched on D-2 and edits `CLAUDE.md:81` on its own branch, against the recorded answer that no
    `docs-keeper` edits CLAUDE.md.
  - That change lands on `main` ahead of the lane (D-2 "merged to `main` before the lane's PR"). For as long as the lane
    is held (for T2, for instance), `main`'s rule names `--add` and `--skip`, and neither exists. The spec's own rule
    keeps the rule edit and the code together, and the record puts the edit in the lane PR.
  - D-3 is held waiting for a word Quinn has already given.
- **Fix:** once `docs/answers-1202` merges, or now if the controller confirms the record:
  - **The questions.** The header and §13 quote the three answers instead of asking them. Each "Assumed until Quinn
    answers" line becomes "answered yes (Quinn, 2026-12-02)". The "under the other answer" lines may stay as a record or
    go; either is harmless.
  - **D-2.** It becomes the main session's: the CLAUDE.md line goes in the lane PR, before E-2 merges into... anything
    that reaches `main`. It is applied to the main checkout by hand after review, as now.
  - **D-3** is `docs-keeper`'s A19 line, with no wait.
  - **§0, P1 and §10** drop "once Q1 to Q3 are answered" from the lane's merge. The tag is the only thing left that
    waits for Quinn.
  - **P2** stays. Reviewing against the proposed line is still right until the line is in the lane.

## Minor

**N2. The D-2 row in §4 names only one other CLAUDE.md edit; there are three.** The answers record approves two more:
"Contract list gains links.rs" (v0.4.7) and "Two pointers reworded" (v0.4.4) (`HANDOFF.md:71` on `3139511a`). The
`links.rs` edit lands on `CLAUDE.md:138-140`, the same lines as v0.4.4's T0.
- Scenario: three PRs each edit CLAUDE.md. Whichever lands second hits a conflict that §4 did not predict, and the main
  checkout's by-hand apply (P1, D-2) can drop one of them.
- Fix: the D-2 row names all three edits, and says that the main session applies each one to the main checkout in the
  order they merge.

**N3. A-2 says the Details drawer is "the other caller" of `delete_note`. There is a third:**
`app/static/js/carried/mail.js:280`, the Undo on the mail-applied list.
- Mail never writes under `commitments/`: no file in `engine/src/mail.rs`, `mailapplied.rs` or `mailreconcile/` names
  the folder. So the mail Undo falls under `Elsewhere`, and nothing changes for it.
- Scenario: a later lane lets mail file commitments. The plan's claim that the drawer is the only other caller hides
  the fact that a student's Undo of one would now be refused by D4.
- Fix: name the caller in A-2, and have test 21's "deleted as today" row cover a note in `tasks/` deleted by a non-agent
  call, which is what that Undo sends.

**N4. §12 item 5 can be half settled.** v0.4.3's T12 is on `feat/v043-records-settings` (`7f3f2b30`). It adds
`source_reads`, `update_times`, `set_update_times` and `export_vault`, and none takes `view`. The branch does not touch
`data.js`. Only v0.4.6's C13 is still open. Round 1 said `feat/v043-records-settings` shares no file with this lane; it
now edits `app/src/main.rs`, `app/src/commands.rs`, `app/tests/commands.rs`, `app/tests/handler_lists.rs` and
`app/tests/ui_shell.rs`. The plan's A-2 row already names T12 on those files, so §4 is right as written.
- Scenario: none harmful. `integrator` re-checks a settled item at the rebase.
- Fix: settle the T12 half with that cite.

## Collisions with v0.4.3, v0.4.4 and v0.4.6 (re-checked on the live branches)

- `feat/v043-read-model`:
  - It edits `calendar.js`, `calendar_data.js` and `ui_calendar.rs` (T2). That is U-1's "follows T2", and T2 does not
    touch `loadWeek`.
  - It also edits `cli.rs` at `:805`, `:3377` and `:3823`, which is not E-2's or E-3's region, and `surface.rs`.
- `feat/v043-records-settings` (T12) edits the files A-2 shares: `main.rs:270`, the count, `handler_lists.rs`,
  `commands.rs` and `app/tests/commands.rs`. The A-2 row covers them.
- `feat/v0.4.4-sources` edits only `CLAUDE.md` (T0), on the contract-list lines. See N2.
- `feat/v0.4.6-new-semester`:
  - Its `commitments.rs` hunks are at `:213`, `:591`, `:604`, `:648`, `:704`, `:751`, `:852`, `:2528` and its
    `:6350` test module. None is in E-1's `:3644-3711`.
  - Its `scratch-vault.ps1` (C20, `0a2f26d1`) is not on `main`, so §1 item 6 and §7 step 0 hold.
- Parallel tasks in each wave share no file.

## Not found

- No single-user assumption. A-3's target is now the derived-or-checked profile id.
- No frozen or read-model reference regenerated (§8 stop 1, §9 item 10).
- No byte format changed without a version.
- No terms or privacy edit, and no wait on wording, counts or a notice period. §11 lists the three stale sentences.
- No production act, no money, and no tag without Quinn's word.
- No pre-written code over about 40 lines. No task on Fable.
- Every role follows the map: `implementer` at medium (high for A-3); `contract-engineer` and `contract-reviewer` at
  xhigh; `docs-keeper` Sonnet at high; the rest at high.
- Every task names its test first and its contract-list status. Only C-1 edits a contract-list file, and only its test
  module.

## For Quinn

1. **Your 2026-12-02 answers to v0.4.8's three questions (yes, yes, and the CLAUDE.md line approved) are recorded on
   `docs/answers-1202`, but this plan still asks them (N1).**
   - Recommend: merge `docs/answers-1202`. Then have the planner (or the main session) make N1's text pass.
   - That pass quotes the answers, gives the CLAUDE.md line to the main session in the lane PR, and drops the
     answers-wait from the lane's merge.
   - No re-review is needed: no task's code, test or order changes.
2. **Three approved CLAUDE.md edits now come from three releases (N2).**
   - Recommend: the main session applies each in the PR that needs it. It applies them to the main checkout by hand, in
     merge order, and checks after each that the other two are still there.
