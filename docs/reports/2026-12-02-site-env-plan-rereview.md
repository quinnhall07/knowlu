PASS

Verdict: **PASS WITH FIXES.** This is the round 2 re-review, the last one, in spec/plan mode. The document is
`docs/plans/2026-12-02-site-environment-plan.md` (draft r2, uncommitted in worktree `v042-site-env`, branch
`docs/v042-site-env-plan`). It executes `docs/specs/2026-12-01-site-environment-design.md` ("the note"). In the
worktree, the note's only change is Quinn's four answers and one status line (`git diff`), which match the dispatch.
Round 1's report is `docs/reports/2026-12-02-site-env-plan-review.md`.

All ten of round 1's findings are closed, and the fixes break nothing that round 1 found sound. Every new finding below
is Minor and can be applied as worded, with no further round. One decision goes to Quinn (see "For Quinn").

## Round 1: closed

| Finding | Closed by | Status |
|---|---|---|
| I1. A non-`main` run that reaches review | Stop 6a (`plan:626-627`); step 6's third bullet (`:443-446`); step 7's gate (`:454-455`). Step 5's read-back stands only when step 6 cannot run | Closed |
| I2. GraphQL `approveDeployments` | Step 4's "does not do" paragraph (`:389-392`); P7 (`:143-151`) widens D1's sentence in the `app.md` and `price-change.md` step 5 rows (`:539, 541`); the deny pair is a new question 3 (`:711-716`), with the four-line block (`:352-359`) and a read-only test call (`:375-384`) | Closed |
| I3. Question 1 not wired in | Table row 8 (`:29`); step 8's opening (`:463-464`); stop 7 (`:628-630`); question 1 gives the "no" path (`:704-706`); 8.1 states the "no" expectation (`:476-477`); the `HANDOFF.md` row of Task 3 is conditional (`:545`) | Closed |
| M1. Push before review | Step 3 reviews the local branch, and only then is the push asked (`:322-334`); table row 3 (`:24`); "Who" (`:47-48`) | Closed |
| M2. P6's fallback | New question 4 (`:717-721`); W1's "When" (`:563-564`); the deviation line (`:667-668`) | Closed |
| M3. Old question 3 re-asked a ruled choice | Dropped; P4 is the plan's decision (`:125-127`) | Closed (but see R2-6 on its one-line offer) |
| M4. Five assets only | 8.2 hashes every path `git ls-files site` lists (`:487-491`), and 8.3, 8.5, 8.6 and stop 8 follow. I recounted: 49 files under `css/` (11), `fonts/` (9), `img/` (2), `js/` (9) and `logos/` (18); the seven pages match `site/*.html`; there is no `_headers` or `_redirects` to misread | Closed |
| M5. `deploy_branch` unchecked | Step 8 (`:461-463`); W1 step 3 (`:570-571`) | Closed |
| M6. W2 step 4 had no role line | `:586-588` | Closed |
| M7. Step 6 not gated on step 5 | `:431-432`; table row 6 | Closed |

## What still holds

- **The environment calls are D6's, byte for byte.** `diff` of `plan:404-405` against `note:162-163` prints nothing.
  Against GitHub's REST endpoints for environments:
  - The PUT body fields `reviewers[]{type,id}`, `prevent_self_review` and `deployment_branch_policy{protected_branches,
    custom_branch_policies}` are the documented ones. The two booleans are set opposite each other, as the endpoint
    requires.
  - The POST to `deployment-branch-policies` takes `name` and `type=branch`. It runs after the PUT has turned on
    custom policies, so there is no window in which `site` admits every ref.
  - `can_admins_bypass` on the PUT, and `gh`'s nested `reviewers[][…]` form, remain `unverified` and fail closed: a 422
    creates nothing, and a partial body shows in facts 1 to 4, which gate the merge.
  - The four read-back lines added after D6's calls are GETs and `list` calls, which the hook lets through (`pretool-bash.js:127`).
- **`release` is not touched by anything in steps 0 to 9.** It is read in steps 0 and 5 and compared in fact 6.
  `release.yml`, its publish job and the signing names (`release.yml:161-163, 169, 177-179`) are outside every diff
  (N2; stop 4). W2 is the one later writer, by answer 4(a). Its publish-only re-run is the one `release.yml:15-19`
  describes, and the note's 4(a) names it.
- **The settings edit is Quinn's.** Step 4 gives the text and the place, and Quinn pastes it. The user file still
  reads as step 4 says: `permissions` → `ask` (closing `],` at line 13), then `"defaultMode"` at line 14, and no
  `deny` list. So the pasted block, which ends `],`, keeps the JSON valid.
- **No accidental publish in the order.**
  - Step 6 runs from the lane's branch, so GitHub's branch rule, and failing that the in-file `main only` step
    (`site.yml:57-65`), refuses it before any deploy.
  - 8.3 and 8.4 each need Quinn's click in the browser, and Quinn checks `deploy_branch` at the hook's prompt
    (`pretool-bash.js:128`).
  - N4 refuses a stale commit.
  - Nothing between step 5 and step 8 dispatches, and nothing creates `site` before step 5, because the push
    triggers no `site.yml` run.
- **Roles match the dispatch's map.**
  - The `implementer` runs on Opus 5.5 at high, under the map's credential clause. P1 gives the same answer: PR #98's
    note lists `implementer` at medium with no such clause
    (`tooling/agent-models-lowest-cost:docs/notes/2026-12-01-model-and-effort-lowest-cost.md:23`), and the ladder at
    `CLAUDE.md:140-141` raises it.
  - `contract-reviewer` runs on Opus 5.5 at xhigh, `docs-keeper` on Sonnet 5.5 at high (P8, passed in the dispatch),
    and `reviewer` on Opus 5.5 at high.
  - Live steps are the main session's. Nothing delegated runs on Fable.
- **No new design beyond the sources.**
  - P1 to P8 are each listed as deviations with reasons.
  - P7 widens D1's written sentence, which is within D1's own words ("never an agent's API call", `note:27`).
  - Questions 1 to 4 are new contingencies; none re-asks one of the note's answers.
- **No collisions.** The changes touch no contract-list file and no fixture, and do not touch `NOTE_FOLDERS`,
  `PRIVACY_VERSION` or `generate_handler!`. `workflows.rs` is shared with M-03 and `app.md` with B2, C1 and the rejoin
  lane, each with its rebase rule. B2's order (`b2-design:1127-1128`) is kept by stop 7.
- **8.1's expectation holds today.** I ran `git diff --stat v0.4.1 origin/main -- site/` at `origin/main` `3efddada`:
  it prints `site/index.html | 2 +-`. The three legal pages show no diff.

## Cites spot-checked against the worktree (all accurate)

- `site.yml:5-6, 10-22, 35, 39-41, 45, 46-51, 49, 57-65, 111-118, 119-120, 138`
- `pretool-bash.js:121-138, 124, 125, 127, 128, 132`
- `workflows.rs:13-23, 35, 46-55, 178, 190, 322, 331-335, 610-614, 619, 622-627, 630-634, 637-640, 643, 658,
  667-669, 674, 678-698, 681, 686, 701, 726, 739-748, 747, 751-770, 768-769, 773-792, 795-808, 802, 811-852,
  826-828, 855-856`
- `release.yml:15-19, 32-34, 49-56, 161-163, 169, 177-179, 262, 273-312, 296-297, 307-311`
- `HANDOFF.md:30, 41-42, 131-137, 142-149, 604-606, 627` (the 308 sentence), `654-655`
- `CLAUDE.md:9, 11, 112, 130, 133, 136-138, 140-141, 148-149, 159-163, 173, 184-191`
- `implementer.md:7-8, 13`; `docs-keeper.md:16`; `contract-reviewer.md:11, 14, 31`
- `price-change.md:33-51, 126, 131, 143-146, 161-162, 182, 188-195, 193-194`; `app.md:289-294, 313-324`
- `tauri.conf.json:26`; `release.ps1:315-319`; `README.md:73-76`; `security-tooling.md:14`
- `b2-design:953-960, 1127-1128`; C28 re-review `:16-17`; `site/index.html:446`
- The note's cites as the plan uses them: `:22, 26-31, 151-152, 162-163, 168, 198, 222, 231, 298, 302, 310, 313-315, 323, 331`

## Findings (round 2)

### R2-1. Minor: 8.3 checks for an N3 log line that the brief never asks for

- **Where:** 8.3, "N3's log must say 'same bytes' for all three files" (`plan:498`), against N3's exact lines, where
  the `elif` branch has "no `exit`" and nothing else (`plan:242`; `note:133`). Only the "not there" branch is given a
  log line (`plan:240-241`).
- **Failure scenario:** the implementer writes the `elif` branch with no `echo`, as the brief allows. In 8.3 the run
  is green and the N3 log shows nothing for the three files. The session cannot meet 8.3's test as written, so it
  either stops a good run or passes it on a check it did not make.
- **Fix:** in N3's `elif` bullet, write "a log line naming the file as the same bytes (for example
  `same bytes: $f`), and no `exit`". Leave the wording unpinned, or pin it. Alternatively, 8.3 checks that no
  "being restored" line appears.

### R2-2. Minor: step 4's place in the order disagrees with step 7's gate

- **Where:** the order line, "Step 4 can come any time before step 8" (`plan:35`), against step 7's gate, "step 4 is
  recorded in the PR" (`plan:454`). Table row 7's proof column (`plan:28`) lists neither step 4 nor step 6.
- **Failure scenario:** a controller working from the one-screen table leaves step 4 until after the merge, because
  the order line allows it. Step 7 then either stalls on a gate the table never showed, or merges without step 4's
  refusals on record.
- **Fix:** change the order line to "before step 7". Table row 7 adds "step 4's two refusals and step 6's rejection,
  recorded in the PR".

### R2-3. Minor: `contract-reviewer` cannot write its own report

- **Where:** step 3, "writes its report to `docs/reports/`" (`plan:324-325`); table row 3's "A PASS report in
  `docs/reports/`" (`plan:24`).
- **Conflicts with:** `contract-reviewer.md:11` (`tools: Read, Grep, Glob, Bash`, no Write) and `:31` (Bash only for
  `git diff`, `log`, `show`, `merge-tree`).
- **Failure scenario:** dispatched as written, it either returns its report as text with nobody named to file it, so
  step 7's "step 3's report is PASS" has no file behind it, or it writes the file through a Bash redirect, outside
  its own rule.
- **Fix:** "returns its report; the main session files it unchanged as a new file in `docs/reports/` before asking
  for the push".

### R2-4. Minor: step 4's proof does not check that the rules loaded, and does not say what a prompt means for the first call

- **Where:** step 4, "Each must be refused by the deny rule before it runs. If one runs…" (`plan:371-373`). Only the
  GraphQL call says that a prompt counts as "not holding" (`plan:383-384`).
- **Why it matters:** no rule in this repository uses the `PowerShell(...)` form (`.claude/settings.json:27-49` holds
  only `Bash(...)` and `Edit(...)`). If Claude Code rejects the user file over the new entries, the new session
  starts without that file. It is then out of `bypassPermissions`, and the `pending_deployments` test call meets an
  ordinary permission prompt: neither a refusal nor a run.
- **Failure scenario:** Quinn sees a prompt, answers No, and the PR records "refused". In fact the deny list never
  loaded, and neither did the rest of Quinn's user settings.
- **Fix:** before the test calls, Quinn runs `/permissions` (or `/doctor`) in the new session and sees the deny
  entries listed and no settings error. For the `pending_deployments` call too, a prompt in place of a refusal
  counts as the rule not holding (Quinn answers No; stop 5).

### R2-5. Minor: question 2 covers one shell failing, not both

- **Where:** question 2, "If the deny line holds in Bash but not in PowerShell" (`plan:707-710`), against stop 5,
  "either shell runs the test call" (`plan:624`). "What changed" item 5 (`plan:72-73`) names `bypassPermissions` as
  the open risk, and that risk would make both shells fail together.
- **Failure scenario:** both shells run the call. Stop 5 sends Quinn a case the plan prepared no recommendation
  for, and step 8 waits on a new question at a checkpoint.
- **Fix:** widen question 2 to "in one shell or in both", with the same recommendation and reason. It goes to Quinn
  below.

### R2-6. Minor: P4's repository-list offer names no one to make the edit

- **Where:** P4, "If you also want the line in the repository's list … say so" (`plan:125-127`).
- **Conflicts with:** answer 3, "the edit is Quinn's own" (`note:310`), and the note's "no agent changes its own
  permissions" (`note:309`).
- **Failure scenario:** Quinn says yes. The controller dispatches `mechanical` or `docs-keeper` to add the entries
  to `.claude/settings.json` in a PR, so an agent writes permission rules.
- **Fix:** add to the offer, "that edit would be yours too: the same entries, pasted into the `deny` list of
  `.claude/settings.json`".

### R2-7. Minor: two fallbacks in steps 5 and 6 name no one, or point at the wrong base

- **Where (a):** step 5, "set them with D6's clicks and read back again" (`plan:425-426`), names no actor.
- **(a) Failure scenario:** the PUT fails with a 422 on the nested `reviewers[]` form. The session, told to "set
  them", improvises another write, for example a `--input` JSON PUT. Answer 1 approved D6's calls, not that one. The
  clicks are browser input, which is Quinn's (`CLAUDE.md`, desktop safety).
- **(a) Fix:** "Quinn sets them with D6's clicks; the session runs no write but D6's two lines".
- **Where (b):** step 6, "If the lane's branch is gone, use the note's scratch branch cut from `main`"
  (`plan:447-448`).
- **(b) Failure scenario:** step 6 runs before the merge (P2). A branch cut from `main` at that point carries
  `main`'s `site.yml`, with `environment: release`, so GitHub rejects it under `release`'s tag rule. The rejection
  looks like a pass, but it proves nothing about `site`, and step 7's gate is met falsely.
- **(b) Fix:** "cut from the lane's branch" (or "from `main` only after step 7"). The run's annotation must name
  `site`.

## For Quinn

This was the second and last round, so this decision goes to you with a recommendation rather than to a third round.

1. **If the deny line does not hold in either shell (R2-5), does the first run go ahead?** *Recommended: yes, and
   the PR records it.*
   - Reason: it is the same as question 2's. The hook makes every `gh api` write ask, in Bash and PowerShell alike
     (`pretool-bash.js:127, 132`).
   - The written rule (P7) holds the rest, and you took the deny line as a narrowing, not a guarantee (answer 3).
   - The other choice is a hook rule that refuses `pending_deployments` and `approveDeployments` outright. That is a
     tooling change of its own, and it would be yours to approve.

The plan's own questions 1 to 4 (`plan:700-721`) are new and are yours as written; none re-asks one of the note's
answers.
