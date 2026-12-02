FAIL

# Check: HANDOFF's build-first refresh, the parked list and the roadmap markers (2026-12-02)

Reviewer, spec/plan mode, one pass. Branch `docs/handoff-build-first`, worktree `handoff-1202`, uncommitted changes to
`HANDOFF.md` and `docs/plans/2026-11-21-v04x-to-v050-roadmap.md`, and the new
`docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md`. Checked against `origin/main` at `d3374b64`, the PR branches
of #105 and #113, `feat/v042-guard`, and `gh pr view` / `gh api` (read-only).

## Verified, no finding

- PR states: #98, #112, #114 to #118, #120 to #124 merged on 2026-12-02 UTC; #105 and #113 open; #102 to #104 and #106
  merged. The only other open PRs are the long-standing drafts #20 and #77. Newest tag `v0.4.1`.
- No contract-list file changed from `d550ea45` to `d3374b64` (`cloud/.../_shared/entitlement.ts` is not on the list).
- Draft D: signed, entered at the cloud design's end (`:1556`), quote "I sign Draft D as worded" matches `:1561`.
  Money-back: signed, not entered into the cloud design; quote matches the draft `:3` and `:423`.
- Answer counts: guard note 8, guard plan 2 (items 5 and 6), rejoin note 4 and plan 2, site environment note 5 and plan
  4, Draft D 6, v0.4.6 spec 8, v0.4.3 note 5, v0.4.4 spec 8 of its own (its Q4 is v0.4.6's Q3). The guard notice line
  matches the guard plan and the money-back draft `:346`.
- In flight, not called done: `feat/v043-read-model` and `feat/v043-records-settings` exist with the task split the
  v0.4.3 note's groups allow; `ci/site-environment` holds Task 1 (red) and Task 2 (green); the G0 report is on
  `feat/v042-guard` only, as stated. Step 0's facts read back live: no `site` environment, the two Cloudflare secrets
  at repository level, `release` limited to `v*` tags, `test` among the required checks.
- Quinn's second steer is quoted identically in HANDOFF `:26` and the note `:6`; the money-back draft's elided form
  (`:4-6`) is consistent. The roadmap quotes no one.
- B2's 14 questions, C1's 7, Draft A's 1, 2, 4 and 5, and v0.4.4's Q3 and Q9 are numbered as their documents number
  them. B2's answers (every recommendation but Q7, "Not decided yet") and C1's (all seven taken) agree with what the
  money-back draft says of them (`:292`, `:355`, `:372`).
- The roadmap diff is markers only: five italic, dated sentences appended, no other text touched.
- LF in all three files (zero CR bytes; `i/lf w/lf`), final newline, `git diff --check` clean.
- No machine path, account, co-founder or promotion code in the new text; the note's Draft A appendix already left out
  the paragraph that named a local folder.

## Findings

### Important

**I1. Draft C, and Draft A's signature, are parked on a reading Quinn did not give, against Quinn's same-day answer.**
HANDOFF `:37`; note §5 (`:106-115`) and §4; roadmap `:609` (v0.4.4 marker) and `:1136` (drafts row C marker).
Quinn's steer parks "terms of service, privacy policy, and specific wording". Draft C is the onboarding and school
sign-in amendment (rulings 1, 5, 7, 8, 11, 25, 27, 29), and Draft A the Mac platform rulings; neither is the terms or
the privacy page. On the same day Quinn answered v0.4.4's Q9, "Yes, write Draft C now (Recommended)", to a question
whose reason was "Draft C gates the whole release (D12)" (`docs/specs/2026-12-01-sources-in-the-console-design.md:1620-1628`;
T9b "Only after Draft C is signed", `:1319`; `:337-339`). The v0.4.4 marker then states "v0.4.4 does not wait for
draft A or draft C" and hands the password-field guard to the plan being written, which also sits against roadmap
constraints 8 and 10 (`:547-554`). *Scenario:* the v0.4.4 planner reads the marker as settled, widens
`app/tests/ui_shell.rs`'s two-password-field guard (T9b) with no signed text behind it, or drops T9b and ships Settings'
Sign in again without its password field; either way a decision of Quinn's is made by a marker.
*Fix:* mark the parking of Draft A and Draft C as the controller's reading, not Quinn's, and put it to Quinn as one
question. *Recommendation:* keep Draft A parked (only T16 and the Mac seams wait, and constraint 10 already holds
them) and write Draft C now, as Quinn asked, since v0.4.4 is the next release built. Until Quinn answers, the v0.4.4
marker should say T9b waits for Draft C, not that v0.4.4 does not.

**I2. The markers miss the roadmap places that still tie work to B2 and C1 at v0.4.2.** Roadmap `:610` (v0.4.5 depends
on "v0.4.2's privacy wording"); `:521-525`, constraint 4 (the `account.rs` queue: "v0.4.2 (the privacy bump, C1)"
before "v0.4.4 (the site table ..., the portable seams)", "No two of these run side by side"); `:1329-1332` and
`:1337` (5.12: v0.4.2 ahead of the core by order; "v0.4.2 is tagged, or Quinn moves it behind: B2's spec and plan, and
C1's"); `:684` (bump B2 at v0.4.2); `:1092` (C3, C4 at v0.4.2); `:178-179` and `:1110` (Google's submission "at v0.4.2's
tag"). *Scenario:* the v0.4.4 plan, being written now and touching `account.rs`, reads constraint 4 and queues behind a
B2 that is parked until the pilot; a v0.4.5 planner holds wave 1 for "v0.4.2's privacy wording".
*Fix:* add the same dated marker at each, pointing to `HANDOFF.md` §1 and the note.

### Minor

**M1. HANDOFF `:23`, the contract-list parenthetical is wrong in its detail.** "#112 to #124 ... carry documents,
agent files and CLAUDE.md's model section": #113 is open, and #117 and #118 carry app code (`app/static/js/pages/settings.js`,
`app/src/tray.rs`, `app/src/open_folder.rs`). The claim itself holds: re-run through `d3374b64`, no contract-list file.
*Fix:* "(`git diff --name-only d550ea45 d3374b64`: none)".

**M2. The money-back consequences differ between files.** HANDOFF `:53-54` lists "the terms page, the catalog line, the
homepage line, VISION, the README check"; the note `:82-83` and the draft's §8 block (`:50-56` of that block) and status
line (`:6-7`) also name the guard, rejoin, B2 and C1 notes. *Fix:* add "and the four lane notes" to HANDOFF.

**M3. HANDOFF `:79-80`, one machine's state and an inference that does not follow.** A cache deletion on one machine
and the version installed on "the development machine" are a single person's machine, not repository state, and
"so no real install has taken a 0.4.x update" does not follow from one install; the v0.4.1 bullet's "Not watched"
(`:145`) stays exactly as true as before. *Fix:* drop the bullet.

**M4. The rejoin lane's state is not given.** Its plan is merged (#121) and its gate G waits for the guard's G2 and G7
in production (rejoin plan, Answer 2), but §1 lists it neither as being built, nor parked, nor waiting. *Fix:* one line:
not started, or started, and its gate.

**M5. Follow-up (a) is parked by its carrier, not by the steer.** HANDOFF `:70`; note `:47-48`. `account.rs` reading any
503 from `google-connect` as "not available" is a product bug, not wording. *Fix:* say it waits for the next
`account.rs` Contract task (v0.4.4's, under constraint 4), or record that parking it is the controller's choice.

**M6. Three release assignments Quinn took are in no open list.** Note `:19-22`: C30 and C31 get releases before
v0.5.0, C33's mailbox id before the first pilot student. The roadmap has no release for them, and C33 is code that a
pass "before the pilot" could reach too late. *Fix:* add them to §1's Open, with "roadmap placement owed".

**M7. A lane being built depends on a C1 answer that is recorded only in the parked note.** The site environment plan's
`docs/reference/price-change.md` row (`docs/plans/2026-12-02-site-environment-plan.md:550`) adds its material-terms
clause "only once Quinn has taken C1's question 3". Quinn has (note `:61-62`), but C1 is parked and the answer is not in
C1's spec. *Fix:* the note's §2 says what that row does now (recommend: leave the clause out until the pass).

**M8. The branch is five merges behind `origin/main`.** Cut at `27c9882c`; #112, #116, #121, #123 and #124 merged after,
and HANDOFF and the note cite files they added (the money-back draft, the rejoin plan). The hunks do not touch the same
or adjacent lines, so it merges cleanly. *Fix:* rebase onto `origin/main` before the push, so the PR's diff is these
three files and every cite resolves at its head.

**M9. HANDOFF `:15`'s edit log does not name this refresh** (§1's four new bullets and §3's RESUME line). *Fix:* add it.

## Summary

Every merged, open, signed and in-flight claim checks out against `origin/main`, the PR branches and GitHub, and the
quotes are consistent and exact across the three files. The roadmap diff is markers only, the endings are LF, and no
private detail appears beyond M3. Two Important findings: the parking of Draft C (and Draft A's signature) is a
reading, not Quinn's word, and contradicts Quinn's same-day "write Draft C now" and v0.4.4's gate; and the markers
leave constraint 4, 5.12, v0.4.5's dependency and the Google submission still tied to B2 at v0.4.2.
