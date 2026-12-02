FAIL

Dispatch verdict: **PASS WITH FIXES.** Round 1 of 2, spec/plan mode. The document: `docs/plans/2026-12-02-site-environment-plan.md`
(draft r1, uncommitted in worktree `v042-site-env`, branch `docs/v042-site-env-plan`), which executes
`docs/specs/2026-12-01-site-environment-design.md` ("the note"). The note's only change in the worktree is Quinn's four
answers and a status line (`git diff`), which match the dispatch word for word.

Each finding below closes with a change to the plan's text. None needs new design, and none reopens a ruling.

## What holds

- **Every step traces to a source.** Steps 0 to 9 and W1/W2 map to D1 to D8 or to one of Quinn's answers. P1 to P6
  are each listed as deviations with reasons. The ledger has no orphan rows.
- **The environment calls are D6's, verbatim** (`plan:331-332` = `note:162-163`), as Quinn's answer 1 says. Read
  against GitHub's REST endpoints for environments: `PUT /repos/{owner}/{repo}/environments/{name}` takes
  `reviewers` (objects with `type` and `id`), `prevent_self_review` and `deployment_branch_policy` (two booleans);
  `POST …/deployment-branch-policies` takes `name` and `type`. The PUT sets `custom_branch_policies=true` before any
  policy exists, so between the two calls the environment admits no ref, which is safe. The two `unverified` parts
  (`can_admins_bypass` on the PUT; the nested `reviewers[][…]` form of `gh -F`) fail closed. A 422 creates
  nothing, and a partial body shows in facts 1 to 4 of the read-back, which gate the merge (step 7). `-F` sends
  `id` as an integer and the booleans as booleans. `{owner}/{repo}` has no comma, so Git Bash does not expand it.
- **`release` is untouched.** The plan only reads `release` (steps 0 and 5) and compares the reads (fact 6). W2, by
  ruling 4(a), is its one later writer. Nothing edits `release.yml`, its publish job or the signing secret. N2 bans
  every signing name at `release.yml:161-163, 169, 177-179`, and stop 4 covers any diff that reaches them.
- **The settings edit is Quinn's.** Step 4 gives the text and Quinn pastes it; no agent prepares or applies it. Its
  placement is right: `%USERPROFILE%\.claude\settings.json` has `permissions` → `ask` (closing `],` at line 13), then
  `"defaultMode": "bypassPermissions"`. The pasted block ends `],`, so the JSON stays valid.
- **Roles follow the map.** Implementer at Opus 5.5 high, under the map's credential clause (P1). contract-reviewer
  at Opus 5.5 xhigh, docs-keeper at Sonnet 5.5 high, reviewer at Opus 5.5 high. The live steps belong to the main
  session. Nothing delegated runs on Fable.
- **No collisions** with the contract list, `NOTE_FOLDERS`, `PRIVACY_VERSION` or `generate_handler!`. The two
  shared files are named with their rebase rule: `workflows.rs` with M-03, and `app.md` with B2's T6, C1's T6 and
  the rejoin lane's T3.
- **The pins are consistent with the file as it stands.** The red/green split in "What proves each task" is right:
  on today's `site.yml`, the environment, restore and privacy pins and N1, N3, N4 and N5 fail. The permissions pin,
  the narrowed tag pin, the deploy pin and N2 pass. `site/pilot-privacy.html` does not contain the needle
  `site/privacy.html`, so `site_step` stays unique. The release assets are only the versioned installer, its `.sig`
  and `latest.json` (`release.yml:307-311`), so `*-setup.exe` matches one asset. No other workflow names
  `CLOUDFLARE_*` (grep), so W2's repository delete breaks nothing else.
- **8.1's expectation is right today:** `git diff --stat v0.4.1 origin/main -- site/` prints `site/index.html | 2 +-`.
  The three legal pages show no diff.

## Cites spot-checked against the worktree (all accurate)

`pretool-bash.js:121-138, 124, 125, 127, 132` (the main checkout's copy has the same `guardOutward`);
`.claude/settings.json:27-44, 36-43`; `site.yml:5-6, 10-22, 39-41, 45, 46-51, 57-65, 111-118, 119-120, 138`;
`workflows.rs:13-23, 35, 46-55, 178, 190, 279-281, 610-614, 619, 622-627, 630-634, 637-640, 643, 658, 667-669,
678-698, 686, 726, 739-748, 751-770, 773-792, 795-808, 802, 811-852, 855-856`; `engine/Cargo.toml:33`;
`release.yml:15-19, 32-33, 145-157, 262, 273-312, 296-297`; `scripts/release.ps1:315, 319`;
`security.yml:33-49`; `HANDOFF.md:30, 41-42, 131-137, 142-149, 604-606, 627, 654-655`;
`CLAUDE.md:9, 11, 112, 136-138, 148-149, 159-163, 173, 184-192`; `VISION.md:183, 189, 256`;
`docs/reference/app.md:289-294, 313-324`; `docs/reference/price-change.md:33-51, 126-146, 161-162, 182-198, 193-194`;
`README.md:73-76`; `docs/notes/2026-11-09-security-tooling.md:14`; `docs/specs/2026-11-19-v041-pricing-design.md:717-718`;
`docs/plans/2026-11-19-v041-pricing-plan.md:242, 250-251, 1061-1077`; B2 design `:953-960, 1127-1128`;
M-03 plan `:8, 27, 47-55`; `docs/reports/2026-12-01-site-env-review-r2.md:41-56, 102-104`;
C28 re-review `:5, 9, 16-17`; legal spec `:855`.

## Findings

### I1. Important: step 6 carries on to the merge when GitHub holds a non-`main` run for review

- **Where:** Step 6, "*If GitHub holds the run for review instead,* Quinn clicks Reject, and the PR says the branch
  rule was not seen acting first; step 5's read-back stands as its proof" (`plan:367-368`). The same reading recurs
  in stop conditions (none for step 6) and in step 7's gate, "steps 4 and 6 are recorded" (`plan:376`).
- **Conflicts with:** Quinn's ruling, "`main` only" (`HANDOFF.md:136-137`). Also D1, "`site` admits one ref"
  (`note:22`), and D8b, "GitHub rejects the job at the environment" (`note:198`). GitHub checks deployment-branch
  rules before it asks for review. So a non-`main` run that reaches review means the rule is not acting, whatever
  the read-back says.
- **Failure scenario:** facts 3 and 4 read right. Step 6's run from the lane's branch still waits for review, for
  example because the policy was created as a tag, or on a branch-name pattern GitHub reads differently. Under the
  plan, that outcome is recorded and step 7 merges. Later, a lane's branch keeps `environment: site` but drops or
  edits the in-file `main only` step. Quinn approves it from a click prompt, trusting that GitHub admits only `main`.
  It then deploys to knowlu.com from a branch, which is the one thing the ruling closes.
- **Fix:** make that outcome a stop (add stop 5a: "Step 6: a non-`main` run reaches review"). Quinn rejects the run
  and the PR does not merge. The main session re-reads the policies, and Quinn decides. "Step 5's read-back stands"
  then applies only when step 6 cannot run at all.

### I2. Important: `approveDeployments` through GraphQL is a plain `gh api` approval that the deny line does not cover

- **Where:** Step 4, "What it does and does not do": "it stops the plain `gh api` path. A call built another way…"
  (`plan:317-322`). Also Task 3's `app.md` row, which carries D1's sentence "no session calls
  `pending_deployments`" (`plan:450`), and Question 2's reasoning (`plan:598-601`).
- **Conflicts with:** the plan's own claim. GitHub's GraphQL API has an `approveDeployments` mutation (workflow run
  id plus environment ids), and it is reached as `gh api graphql -f query='mutation { approveDeployments(…) … }'`.
  That is a plain `gh api` call. It does not name `pending_deployments`, so neither
  `Bash(gh api *pending_deployments*)` nor its PowerShell twin matches it.
- **Failure scenario:** a session waiting on a `site` run (step 8.3) runs that mutation. The deny rule does not fire.
  The hook's generic prompt, "writes through the GitHub API", is the same one Quinn has already clicked through for
  step 5's PUT and POST. One routine-looking Allow records Quinn's approval, and the run deploys. The documents then
  state a rule ("no session calls `pending_deployments`") that a session followed to the letter.
- **Fix:** state this limit in step 4's "does not do" paragraph, and have D1's sentence in Task 3 name both:
  "no session calls `pending_deployments` or `approveDeployments`". Quinn's ruling named only
  `pending_deployments`, so do not add the second deny pair silently. Offer it as a new question:
  `"Bash(gh api *approveDeployments*)"` and `"PowerShell(gh api *approveDeployments*)"` in the same `deny` list.
  Recommendation: yes. It is the same narrowing, and it closes the other plain path. Step 4's proof gains one
  read-only test call per shell, for example `gh api graphql -f query='query{viewer{login}} # approveDeployments'`.
  The hook asks before that call, because of `-f`, and the deny should refuse it first.

### I3. Important: Question 1 is not wired into the order, and its "no" has no path

- **Where:** P3 (`plan:97-103`), the steps table, row 8 (`plan:28`), 8.1 (`plan:386-395`), stop 7
  (`plan:535-536`) and Question 1 (`plan:594-597`).
- **Conflicts with:** the note, "A working run changes nothing a student sees" (`note:168`), which Quinn's answers
  left standing. It also conflicts with B2's order, under which B2 merges only after this first run
  (`docs/specs/2026-12-01-v042-privacy-bump-b2-design.md:1127-1128`).
- **Failure scenario (a):** 8.1 expects C28's line and treats it as a pass. Quinn gives the word for 8.3 and 8.4 as
  "the first run", with Question 1 still unread at the end of the document. C28's FAQ answer goes live ahead of the
  tag, a student-visible change Quinn never approved as such.
- **Failure scenario (b):** Quinn answers no. The plan names no path. Step 8 cannot run without publishing C28
  unless C28 is reverted. B2 cannot merge before step 8, and after B2 every run is refused until the tag
  (`plan:72-74`). B2, and with it the v0.4.2 tag, stalls with no owner.
- **Fix:** make "Question 1 answered yes" a named precondition of 8.3. Put it in the table's row 8 and add it to
  stop 7. Give the "no" path in one line: revert C28 on `main` before 8.1 (a merge on Quinn's word), or hold step 8
  until the tag and take B2's D18 order to Quinn. Task 3's `HANDOFF.md` row ("C28 is live") then reads "if
  Question 1 was yes".

### M1. Minor: the code is pushed before its review, and the push is marked as not waiting for Quinn

- **Where:** steps table, rows 1 to 3, "Waits for Quinn's word? No" (`plan:21-23`). Step 3 opens the draft PR
  "once Task 2 is green", and *then* contract-reviewer reads (`plan:282-284`). The plan calls that read "the
  pre-push review of the implementer's diff" (`plan:46-47`).
- **Conflicts with:** `CLAUDE.md:148-149` ("goes through `reviewer` before a push") and `HANDOFF.md:604-606` ("a push
  that carries code … is asked at the time").
- **Failure scenario:** the implementer's N2 passes vacuously, for example by checking `secrets.` names only in one
  step. That diff is pushed and CI-green before anyone has read it. The PR record then says a pre-push review
  happened when it did not.
- **Fix:** either contract-reviewer reads the local diff before the push, with the PR's CI (zizmor, actionlint) a
  later gate on the same SHA, or the table marks the draft push as asked of Quinn and drops "pre-push" from
  `plan:46-47`.

### M2. Minor: P6's fallback changes ruled timing without asking

- **Where:** P6 (`plan:121-125`) and W1's "When" (`plan:474-475`): "If that window passes, it runs after the v0.4.2
  tag's publish and before W2".
- **Conflicts with:** Quinn's answer 4(a), "in the two stages above" (`note:323`), where stage 1 comes "after this
  change merges and before the v0.4.2 tag" (`note:313-315`). The fidelity ledger's deviation line for P6
  (`plan:571`) records only the narrowing, not the fallback.
- **Failure scenario:** the window between step 8 and B2's merge closes. W1 then runs after the tag on the plan's
  word, and Quinn never decided that stage 1 may follow the tag.
- **Fix:** list the fallback as a new question with its recommendation, or add it to the P6 deviation line as
  "needs Quinn's word as a change to 4(a)".

### M3. Minor: Question 3 re-asks a choice Quinn handed to the plan

- **Where:** P4's last line (`plan:112`) and Question 3 (`plan:602-604`).
- **Conflicts with:** Quinn's answer 3, "the plan gives the exact line to paste and where" (`note:310`).
- **Failure scenario:** Quinn is asked again about something ruled. At a checkpoint that reads as the ruling being
  reopened, and step 4 waits on a confirmation nobody needs.
- **Fix:** drop Question 3 as a question. Keep P4 as the plan's decision, and keep the "also in the repository's
  list" offer as a one-line note.

### M4. Minor: the before/after check covers five assets, not the site

- **Where:** 8.2 ("the SHA-256 of `/site.css`, `/favicon.ico`, `/favicon.svg`, `/apple-touch-icon.png` and
  `/og-image.png`", `plan:404`), 8.3 (`plan:414`), 8.5 (`plan:429`) and 8.6's trigger, "something is missing"
  (`plan:431`).
- **Conflicts with:** what `pages deploy site` replaces. `git ls-files site` holds 49 more files under `css/` (11),
  `fonts/` (9), `img/` (2), `js/` (9) and `logos/` (18).
- **Failure scenario:** a `js/` or `css/` file differs between the live site and `main`'s `site/`, for example from
  the 2026-11-21 hand deploy, or is missing from the upload. 8.5 compares pages as text and five root assets, finds
  nothing, and records the run as clean. 8.6's rollback never fires.
- **Fix:** in 8.2, 8.3 and 8.5, hash every path in `git ls-files site` (minus `releases/.gitkeep`) on knowlu.com and
  on the preview, with pages still compared as text.

### M5. Minor: nothing has Quinn check which `deploy_branch` a waiting run carries

- **Where:** 8.3 (`plan:410`), W1 step 3 (`plan:481`) and step 8's approval paragraph (`plan:380-382`).
- **Conflicts with:** the input's default, `main` (`site.yml:35`), which is the reason D1 gives for the reviewer
  (`note:24-25`).
- **Failure scenario:** in 8.3 the session's dispatch loses `-f deploy_branch=preview`. Quinn clicks Approve on
  "the preview", the run deploys to knowlu.com, and 8.3's preview reading is skipped. The release files are
  byte-safe (N3), but the pages publish before anyone has read them.
- **Fix:** one sentence in step 8: Quinn checks `-f deploy_branch=…` in the hook's prompt for each
  `gh workflow run` (`pretool-bash.js:128`), and the session names the run id and its choice before asking for the
  click.

### M6. Minor: W2 step 4's docs edit has no role line and no review

- **Where:** W2 step 4, "`docs-keeper` updates…" (`plan:496-497`).
- **Conflicts with:** the roster rule that every task carries a model and effort, and `CLAUDE.md:148-149`.
- **Failure scenario:** the edit is dispatched at the default effort and pushed unread.
- **Fix:** "`docs-keeper` (Sonnet 5.5, high), then `reviewer` (Opus 5.5, high)".

### M7. Minor: step 6 is not gated on step 5's read-back

- **Where:** Step 6 (`plan:356-370`). The order line (`plan:34`) puts 5 before 6, but no step or stop says 6 waits
  for the six facts.
- **Conflicts with:** D6, under which GitHub creates a missing environment on first use, with no rules
  (`note:151-152`).
- **Failure scenario:** step 5's PUT returns 422, which is possible given the `unverified` nested form, and nobody
  notices. Step 6's dispatch then creates `site` with no rules and no reviewer. The run starts at once, and only the
  in-file `main only` step refuses it. `site` now exists as an unprotected environment, and its read-back is the
  next thing anyone checks.
- **Fix:** open step 6 with "only after step 5's six facts hold".

## For the re-review

Check that I1 to I3 and M1 to M7 are closed as above, and that the fixes touch nothing in "What holds". Two of them
add new questions for Quinn (I2's deny pair; M2's fallback, if it is asked rather than recorded). Those are new
questions, not ones reopened.
