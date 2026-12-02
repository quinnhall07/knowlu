FAIL

# Re-check: HANDOFF's build-first refresh, the parked list and the roadmap markers (2026-12-02, round 2 of 2)

Reviewer, spec/plan mode, one pass, the second and last round. Round 1:
`docs/reports/2026-12-02-handoff-build-first-check.md`. Branch `docs/handoff-build-first`, worktree `handoff-1202`;
HEAD is now `d3374b64`, the same commit as `origin/main`. The working tree holds the edits to `HANDOFF.md` and
`docs/plans/2026-11-21-v04x-to-v050-roadmap.md` (`git diff`) and the untracked
`docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md`. Checked against the code at HEAD, the v0.4.4 spec, the rejoin and
guard plans, `git branch -a` and `gh pr list` / `gh pr view` (read-only).

## Round 1's findings

| id | state | evidence |
|---|---|---|
| I1 | closed on attribution; one sentence the fix added is wrong (R1) | HANDOFF `:40-43`, note §4 `:111-113` and §5 `:127-129`, the v0.4.4 marker (`:609`) and the drafts row C marker (`:1136`) each call the parking of Drafts A and C "the controller's reading of the steer, put to Quinn on 2026-12-02; unanswered here". None says Quinn decided it. T9b now waits for Draft C everywhere. The one unqualified place left is the v0.4.3 marker (N1). |
| I2 | closed | Dated markers at every place round 1 named: `:179` (39, Google), constraint 2 (`:516`), constraint 4 (`:525`), the v0.4.2 and v0.4.5 rows (`:607`, `:610`), B2 (`:684`), the C3/C4 row (`:1092`), the Google row (`:1110`), 5.8 (`:1207`), 5.12 (`:1332`, `:1337`). Constraint 4's "the next piece in this queue is v0.4.4's" holds: the guard plan names `account.rs` and does not edit it (`second-subscription-guard-plan.md:479`), and neither does the rejoin plan (`rejoin-after-membership-ends-plan.md:336`). |
| M1 | closed | HANDOFF `:24` cites `git diff --name-only d550ea45 d3374b64` over the contract list. Re-run: the only near match is `cloud/supabase/functions/_shared/entitlement.ts`, which is not on the list. |
| M2 | closed | HANDOFF `:65` adds "and the four lane notes", matching the note `:90-91`. |
| M3 | closed | The cache and development-machine bullet is gone (no match for "development machine", "cache" or "0.4.x update"). |
| M4 | closed | HANDOFF `:44-45`. No `feat/` branch for the rejoin exists (only its `docs/` branches), #121 merged 2026-12-02T07:21Z, and "its tag waits for gate G" matches the plan's Answer 2 (`:97-99`: "checks it immediately before the tag"). |
| M5 | closed | HANDOFF `:84` and the note `:47-49`: follow-up (a) waits for v0.4.4's `account.rs` task (its T8). That is the next one, per I2's check. |
| M6 | closed | The note's §1 Open (`:49-51`) carries C30, C31 and C33 with "roadmap placement owed", and says C33 cannot wait for the pass. |
| M7 | closed | The note's §2 (`:80-83`) says the site environment plan's `price-change.md` row leaves the material-terms clause out until the pass. |
| M8 | closed | HEAD equals `origin/main` (`d3374b64`). The cited files (the money-back draft, the rejoin, guard and site environment plans) resolve at HEAD. |
| M9 | partly open (N2) | The edit log (`:15`) now names this refresh, but only some of what it changed. |

## Findings

### Important

**R1. "The rest of v0.4.4 does not wait" for Draft C is false, and it contradicts the v0.4.4 spec's D12.** This
sentence was added by the I1 fix, at HANDOFF `:43`, the note `:8` and `:129`, the roadmap's v0.4.4 marker (`:609`, "the
rest of v0.4.4 does not wait") and its drafts row C marker (`:1136`).
- T9a, the pages, builds D3.6's login panel in `app/static/js/carried/sources.js`. That panel has a password field.
- `app/tests/ui_shell.rs:812-820`, `the_page_has_no_lms_credential_field_anywhere`, fails on any password field in a
  file other than `js/wizard.js` (`assert_eq!(f, "js/wizard.js", ...)` at `:818`). Only T9b widens that test, and T9b
  is "Only after Draft C is signed" (spec `:1319`).
- So Sign in again and Add a source, the two things v0.4.4 gives the student, cannot merge green before Draft C is
  signed. The spec says so directly: "If v0.4.4 is ready first, the whole release waits rather than ship without
  Settings' login panel" (D12, `docs/specs/2026-12-01-sources-in-the-console-design.md:1003-1004`). Its Q9 says it
  again: "Draft C gates the whole release" (`:1622`).
- Round 1 asked for the opposite: the marker "should say T9b waits for Draft C, not that v0.4.4 does not".

*Scenario:* the v0.4.4 planner, writing the plan now, reads "the rest of v0.4.4 does not wait" and schedules T9a to
merge ahead of Draft C. T9a's first CI run fails at `ui_shell.rs:818`. The implementer is then left to hold T9a or to
get the field past the guard. Getting it past the guard means changing an assertion that Draft C names as signed text,
which rule 2's spirit and the TDD gate forbid. If Draft C stays parked until the pass, v0.4.4 does not ship before the
pilot. No text says so, and Quinn has not been told.

*Fix:* in all five places, replace the clause with words to this effect: "T9b waits for Draft C's signature (spec
`:1319`). T9a's login panel waits with it, because its password field fails `ui_shell.rs`'s guard until T9b widens
it. So Sign in again and Add, and with them v0.4.4's release, wait for Draft C (spec D12, `:1003-1004`). T1 to T8 and
T9a's site rows can be built and merged before then." In the note, also fix `:8`: Draft A holds v0.4.3's T16 and
v0.4.4's Mac seams (§4 says so at `:116`), so "Nothing below holds any other work ... except T9b" is false twice.

### Minor

**N1. The v0.4.3 marker states the parking of Draft A as fact.** Roadmap `:608`: "the Mac riders (the note's T16) are
parked with draft A until one pass before the pilot". It does not say this is the controller's reading, as the other
markers now do. HANDOFF `:33` says the same thing, but `:40` qualifies it in the same section. *Scenario:* a v0.4.3
reader who opens only the roadmap takes the parking of Draft A as Quinn's. *Fix:* add "on the controller's reading,
put to Quinn on 2026-12-02; unanswered" to the marker.

**N2. The edit log (HANDOFF `:15`) leaves out about half of what this refresh changed.** It names four bullets, the
RESUME line, the contract-list check, the money-back sentence and follow-up (a). It does not name:
- the opening line's new heading;
- the "After the small fixes" sentence in the merged bullet;
- the new "Signed by Quinn" and "Answered by Quinn" bullets;
- the "Open PRs" bullet rewritten as "Open PRs from the earlier list";
- the removed "Left before the tag" bullet;
- the Staging bullet's guard and site environment clauses;
- follow-up (g), now closed.

*Fix:* add them to the parenthesis.

## Anything the fixes made false

Only R1, and the note's `:8` folded into it. The rest reads true against the code and GitHub. The open PRs are #113,
#105, #77 and #20, as HANDOFF `:71` and round 1 say. All three files are LF with zero CR bytes and end in a newline,
and `git diff --check` is clean. No new text names a machine, an account or a person beyond the quotes.

## For Quinn

This was the last round, so what is still open is here as decisions.

1. **Draft C: write it now, or park it until the pass?** The controller parked it on a reading of your "forget about
   terms of service, privacy policy, and specific wording". Earlier the same day you answered v0.4.4's Q9 "Yes, write
   Draft C now". Draft C is not the terms or the privacy page. It records the onboarding and school sign-in rulings.
   If it is parked, v0.4.4's Sign in again and Add cannot ship before the pilot pass (R1).
   **Recommendation: write Draft C now, as you asked under Q9.** v0.4.4 is the next release being planned, and
   Draft C is all that holds its visible half.
2. **Draft A: keep it parked?** Only v0.4.3's T16 (the macOS job) and v0.4.4's Mac seams wait on it, and constraint 10
   already holds them. Four of its five questions are answered, and the fifth (C3) has an open wording check.
   **Recommendation: keep it parked until the pass.** Nothing a Windows student sees waits on it.
3. **This HANDOFF update: push with R1, N1 and N2 corrected as worded above, with no third review?** The corrections
   swap sentences and change no facts.
   **Recommendation: yes.** The controller applies them and checks them against spec `:1003-1004` and `:1319`. If you
   answer decision 1 first, the R1 text becomes either "Draft C is being written" or "v0.4.4's release waits for the
   pass".

## Summary

Of round 1's eleven findings, nine are closed (I2, M1 to M8). I1 is closed on attribution: every place now calls the
parking of Drafts A and C the controller's reading, unanswered, and none says Quinn decided it. M9 is partly open
(N2). The I1 fix added a false clause, "the rest of v0.4.4 does not wait". T9a's Settings login panel fails
`ui_shell.rs`'s password-field guard until T9b, which needs Draft C. The v0.4.4 spec's D12 says the whole release waits.
That is R1, Important, so the verdict is FAIL. One Minor remains in the v0.4.3 marker (N1). Three decisions go to Quinn.
