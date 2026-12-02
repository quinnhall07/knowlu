# `site.yml` on its own `site` environment: the plan

**Status:** r3, 2026-12-02: round 1 (`docs/reports/2026-12-02-site-env-plan-review.md`, PASS WITH FIXES, and its
fact-check) and round 2 (`docs/reports/2026-12-02-site-env-plan-rereview.md`, PASS WITH FIXES, R2-1 to R2-7) applied
as worded. That was the one review and the one re-review (`CLAUDE.md:187-188`); there is no third round. Quinn
answered this plan's four questions on 2026-12-02, each as recommended (see "Questions that are Quinn's").
It executes `docs/specs/2026-12-01-site-environment-design.md` ("the note").
Quinn answered the note's four questions on 2026-12-02, each as recommended (the note, `:298, 302, 310, 323, 331`).
Nothing here asks them again.

**Size: Contract**, as the note says (`note:9`). The workflow publishes the privacy page and the updater's files,
and `CLAUDE.md:184-186` makes anything that touches "a release or the privacy page" Contract at any size (also
`HANDOFF.md:147-149`). So this plan has a fidelity ledger and review checkpoints, and `contract-reviewer` reads both
diffs. No file on the contract list changes (`CLAUDE.md:136-138`).

**What a student sees.** The download and the update check stay byte for byte the same (step 8 proves it). One
thing changes: the site's FAQ answer from C28 is already on `main`, so the first run publishes it (P3, question 1).

## The steps in one screen

| # | Step | Who (model, effort) | Waits for Quinn's word? | What proves it |
|---|---|---|---|---|
| 0 | Read the live settings | main session | No: read-only | The reads, in the PR |
| 1 | Task 1: the pins, red | `implementer` (Opus 5.5, high) | No | The new and changed pins fail; nothing else does |
| 2 | Task 2: `site.yml`, green | the same `implementer` | No | `cargo test --workspace` green at 0 warnings; CI and `security.yml` green on the PR, after step 3's push |
| 3 | Review of both diffs, before the push; then the push | `contract-reviewer` (Opus 5.5, xhigh); the main session pushes | The review, no; the push, yes: a push that carries code is asked at the time | A PASS report in `docs/reports/`; then CI and `security.yml` green on the SHA it read |
| 4 | The deny line | Quinn, by hand | It is Quinn's own edit | `/permissions` lists the four deny entries; both shells refuse each test call, and a miss is recorded in the PR (question 2) |
| 5 | Create `site` | main session | Given 2026-12-02 (question 1); the hook still asks at each write | The read-back, in the PR |
| 6 | Prove the branch rule | main session | Yes: it starts a run, and only after step 5's six facts hold | GitHub rejects a run from the lane's branch before its first step; a run that reaches review is a stop (6a) |
| 7 | Merge the code PR | main session | Yes | Green CI, step 3's PASS, step 5's six facts; step 4's four refusals and step 6's rejection, recorded in the PR |
| 8 | The first run: preview, then `main` | main session; Quinn clicks Approve | Yes, at each live step; 8.3's precondition, this plan's question 1, is met (yes, 2026-12-02) | Before and after compared; the run's own read-back |
| 9 | Task 3: the documents | `docs-keeper` (Sonnet 5.5, high, passed in the dispatch: P8), then `reviewer` (Opus 5.5, high) | Yes, at the merge: it writes D1's rule into the runbook | `reviewer` PASS |
| W1 | Cloudflare token, stage 1 (`site`) | Quinn; the main session runs the preview | Yes | A preview run deploys with the new token |
| W2 | Cloudflare token, stage 2 (`release`), then the old token revoked | Quinn | Yes | The next tag's publish; the token lists |
| — | The updater key | not in this plan | — | Its own Contract lane (question 4(b)) |

Order: 0, 1, 2, 3, 5, 6, 7, 8, 9. Step 4 can come any time before step 7. B2 merges only after step 8 (B2's
Order, step 8: `docs/specs/2026-12-01-v042-privacy-bump-b2-design.md:1127-1128`). W1 and W2 wait (their own section
below).

**Who, and why.**
- **The main session** runs steps 0 and 5 to 8, and step 3's push, because each holds the `gh` session or starts a
  live run, and no subagent holds a session (`CLAUDE.md:189-191`).
- **`implementer` (Opus 5.5, high)** writes Tasks 1 and 2. The exact lines are pinned, so the work is fully
  specified and checked by tests, and neither file is on the contract list. One author keeps the pins and the
  workflow in step (`note:219-223`). It runs at high, not the note's medium: see P1.
- **`contract-reviewer` (Opus 5.5, xhigh)** reads both diffs, by T10's and C25's precedent (the pricing plan,
  `docs/plans/2026-11-19-v041-pricing-plan.md:242`; the legal spec, `docs/specs/2026-11-17-legal-pages-rewrite.md:855`):
  the file publishes the privacy page and the updater's files. Its read is the pre-push review of the implementer's
  diff (`CLAUDE.md:148-149`), as T10's was: it reads the local branch, and nothing is pushed before its PASS (step 3).
- **`docs-keeper` (Sonnet 5.5, high)** writes Task 3, because it records decided text and designs nothing. High is
  the note's (`note:231`) and above the agent's own definition, so the dispatch passes it: see P8.
  **`reviewer` (Opus 5.5, high)** reads it before the push (`CLAUDE.md:148-149`).
- Nothing delegated runs on Fable. The files are disjoint: Tasks 1 and 2 touch `engine/tests/workflows.rs` and
  `.github/workflows/site.yml`; Task 3 touches documents only; the main session's steps touch no repository file.

## What changed since the note (read 2026-12-02)

1. **C28 is on `main`.** PR #109 changed one line of `site/index.html`, the FAQ answer (`site/index.html:446`;
   `docs/reports/2026-12-01-v042-site-faq-c28-rereview.md:5, 9`), and merged on 2026-12-02 (`HANDOFF.md:30`). It is
   not live (`HANDOFF.md:41-42`). The note's D7 step 2 expected `git diff v0.4.1 main -- site/` to print nothing
   (`note:173-175`). It will now print that one line. Step 8 expects exactly that (P3).
2. **HANDOFF's lines moved.** The ruling is now `HANDOFF.md:131-137`, item (d) is `:142-149`, and the record of the
   Cloudflare pair is `:654-655` (the note cites `:96-114` and `:621-622`). The updater key's paragraph in `app.md` is
   now `docs/reference/app.md:289-294` (the note cites `:280-283`). The briefs below find text by heading or by
   quoted words, not by these numbers.
3. **R2-1's fix is the plan's** (`docs/reports/2026-12-01-site-env-review-r2.md:41-56`): N3 and N5 take the
   versioned installer's name from `latest.json`. It is applied in Tasks 1 and 2, with one guard added (P5).
4. **The repository's hook already asks Quinn** before a `gh api` call that writes (`-X` other than GET, `-f`, `-F`,
   `--input`), a `gh workflow run`, a `gh secret set` or `delete`, and a remote-branch delete, in Bash and PowerShell
   alike (`.claude/hooks/pretool-bash.js:121-138`). So D6's two writes, every `gh workflow run` here and W1's and
   W2's secret calls each stop for Quinn's click. An approval through `pending_deployments` needs `-X POST` or
   fields, so today it asks too. The deny line turns that prompt into a refusal (step 4).
5. **Your user settings run in `bypassPermissions` and have no `deny` list** (read 2026-12-02). Whether a deny rule
   holds in that mode is `unverified` here; step 4's test call settles it.
6. **B2 now waits on this lane.** B2 merges only after this lane's first run, and from B2's merge to the v0.4.2 tag
   `site.yml` refuses every run, a preview included (`docs/specs/2026-12-01-v042-privacy-bump-b2-design.md:953-960,
   1127-1128`; the refusal is `site.yml:111-118`). That narrows when W1 can run (P6).
7. **Another lane edits `workflows.rs`.** v0.4.3's M-03 plan adds `cfg` gates and a pin
   (`docs/plans/2026-12-01-v043-m03-macos-engine-job-plan.md:27, 47-55`) and waits on draft A's signature (`:8`). It
   touches other tests; whichever PR merges second rebases on the first. *(Changed 2026-12-02: the M-03 plan no longer waits on draft A's signature, by Quinn's answer in its status block; it still needs its one review before it is built.)*

## Decisions this plan makes

Each is new here or changes a word of the note (P8 departs from an agent's definition instead); the fidelity
ledger lists them as deviations.

**P1. The implementer runs at high, not the note's medium** (`note:222`).
- *Reason:* high is what the repository says today: `implementer` is Opus at high in `CLAUDE.md:130` and in its own
  definition (`.claude/agents/implementer.md:13`, `effort: high`), so this is not a step up. The note's medium follows
  the model-and-effort map of PR #98 (`docs/notes/2026-12-01-model-and-effort-lowest-cost.md`), which lowers
  `implementer` to medium; that PR is not merged and the file is not in this worktree (`unverified` here; round 1's
  fact-check read the PR's diff). The rule that asks for Opus at high where "a silent error could ... leak a
  credential" is `CLAUDE.md:140-141`'s ladder, not the map. N2 is the pin that keeps the updater's key and the signing
  names out of a file that holds the Cloudflare token, and a pin that passes when it should fail is exactly that kind
  of silent error. T10, this file's first build, also ran at high (`docs/plans/2026-11-19-v041-pricing-plan.md:242,
  250-251`).
- *Recommendation:* Opus 5.5 at high. If PR #98 merges first, the definition says medium, and the dispatch passes
  `effort: 'high'` (a dispatch can set the effort, `.claude/agents/implementer.md:7-8`).

**P2. Prove the branch rule from the lane's own branch, before the merge.** The note used a scratch branch, after
the merge (`note:170-172`).
- *Reason:* the lane's branch already names `environment: site`, so a run from it is the same test. It needs no
  branch pushed and deleted, and it shows the rule working before anything merges. If the branch is gone, use the
  note's scratch branch.
- *Recommendation:* the lane's branch.

**P3. The first run publishes C28's FAQ answer.**
- *Reason:* a run publishes `main`'s `site/`, and C28 is on `main` (item 1). Its re-review found a source for every
  claim in the answer in `privacy.html` and `terms.html` as they stood on C28's branch
  (`docs/reports/2026-12-01-v042-site-faq-c28-rereview.md:16-17`); it does not name v0.4.1. It holds at v0.4.1 all
  the same: `git diff --stat v0.4.1 origin/main -- site/` lists only `site/index.html`, one line added and one
  removed, so `privacy.html`, `pilot-privacy.html` and `terms.html` are the v0.4.1 bytes (run by round 1's review,
  `docs/reports/2026-12-02-site-env-plan-review.md:40-41`, and by its fact-check). Step 8.1 runs the same check again
  before the first dispatch. Holding the answer back would mean reverting a merged change.
- *Recommendation:* publish it; step 8 expects exactly that one difference. Step 8.3 waits for your answer to this
  plan's question 1, because the note said a working run changes nothing a student sees (`note:168`); the question
  gives the path if you say no.
- *Now:* Quinn answered question 1 yes on 2026-12-02, so 8.3's precondition is met and the first run publishes C28's
  answer.

**P4. The deny line goes in your user settings, for both shells.**
- *Reason:* the risk is this machine's `gh`, signed in as the one reviewer, so the rule belongs with that sign-in.
  User settings apply to every session on the machine, whichever checkout or worktree it starts in (Claude Code's
  settings order; `unverified` here, and step 4 tests it). No branch can drop the rule, and no agent prepares the
  edit. The repository's own `deny` list (`.claude/settings.json:27-44`) would reach your sessions only through a PR
  an agent writes. The main session uses the PowerShell tool as well as Bash, and a `Bash(...)` rule does not cover
  PowerShell, so the line names both.
- *Recommendation:* your user settings, both entries (step 4). This is the plan's decision under your answer 3,
  not a question. If you also want the line in the repository's list, for anyone who becomes a reviewer later, say
  so; nothing in this plan needs it. That edit would be yours too: the same entries, pasted into the `deny` list of
  `.claude/settings.json`.

**P5. N3 and N5 stop on an empty versioned name.**
- *Reason:* if the name came out empty, N3's loop would fetch `https://knowlu.com/releases/`. That would most
  likely answer 404 or the homepage, and N3 reads both as "not there", so the step would pass without checking the
  one installer `latest.json` signs. *Whole* makes the name non-empty today; one line fails closed if the steps ever
  drift apart.
- *Recommendation:* `[ -n "$versioned" ] || exit 1` straight after the `versioned=` line, in both steps, pinned.

**P6. When W1 can run.** The note puts stage 1 "after this change merges and before the v0.4.2 tag" (question
4(a)), and a preview run is its proof. From B2's merge to the tag every run is refused at the privacy step, before
the deploy (item 6), so a preview cannot prove a token in that window.
- *Recommendation:* W1 runs between step 8 and B2's merge. If that window passes, W1 after the v0.4.2 tag's publish
  and before W2 would change the timing of your answer 4(a), which put stage 1 before the tag (`note:313-315`), so
  it needs your word: this plan's question 4. W1 never touches `release`, so the tag is off its path either way.
- *Now:* Quinn answered question 4 yes on 2026-12-02, so the fallback after the tag's publish is allowed.

**P7. The written rule names `approveDeployments` too.** D1's sentence, which Task 3 writes into the documents, says
"no session calls `pending_deployments`" (`note:26-31`).
- *Reason:* GitHub's GraphQL API approves a waiting deployment through the `approveDeployments` mutation, reached as
  `gh api graphql -f query='mutation { approveDeployments(…) … }'`. That is a plain `gh api` call that never names
  `pending_deployments`, so a session could follow the sentence to the letter and still record your approval. Your
  answer 3 named only `pending_deployments`, so the matching deny pair is not added here: it is this plan's
  question 3.
- *Recommendation:* the sentence reads "the `site` approval is Quinn's own click in the browser; no session calls
  `pending_deployments` or `approveDeployments`".
- *Now:* Quinn answered question 3 yes on 2026-12-02, so step 4's block holds the `approveDeployments` pair too.

**P8. `docs-keeper` runs at high, passed in the dispatch.** The note gives it Sonnet 5.5 at high (`note:231`). The
repository's definition says medium (`.claude/agents/docs-keeper.md:16`, `effort: medium`; `CLAUDE.md:133`, "Sonnet,
medium"); only the unmerged PR #98 raises it to high.
- *Reason:* Task 3 writes rules you have made for live steps into the runbook (D1's approval rule, D4's terms
  clause, the guard list), and a dropped clause there is a silent error the next person acts on. The agent runs at
  its definition's effort unless the dispatch sets another (as `.claude/agents/implementer.md:7-8` does for a retry),
  so step 9 and W2's step 4 pass `effort: 'high'`.
- *Recommendation:* Sonnet 5.5 at high, passed in the dispatch. This differs from the repository's definition, not
  from the note.

## Step 0: read the live settings (main session, read-only)

These calls only read; the hook lets a plain GET through (`pretool-bash.js:127`). Run them from the worktree, where
`gh` fills `{owner}/{repo}` from the checkout's remote. They are the reads review r2 asked for before D6
(`docs/reports/2026-12-01-site-env-review-r2.md:102-104`).

```
gh secret list
gh secret list --env release
gh variable list
gh api "repos/{owner}/{repo}/environments" --jq '.environments[].name'
gh api "repos/{owner}/{repo}/environments/release"
gh api "repos/{owner}/{repo}/environments/release/deployment-branch-policies"
gh api "repos/{owner}/{repo}/branches/main/protection" --jq '.required_status_checks.contexts'
```

What each settles, and when to stop:
- **Where the Cloudflare pair lives.** Expected: `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` are repository
  secrets, because they were set with `gh secret set NAME --repo` (`HANDOFF.md:654-655`; D2, `note:39-44`). **Stop**
  if they are in `release` only: `site` would find no token, and W1 would have to come first. Ask Quinn.
- **`site` does not exist yet.** **Stop** if it does: show Quinn its read-back before step 5 changes it.
- **`release`'s rules.** Its two reads are saved as its "before"; step 5 compares them. Whether it has a reviewer is
  recorded, not acted on (D1, `note:32-37`).
- **`test` is a required check.** It runs the pins (`workflows.rs:279-281`), and N2's force rests on it (D2,
  `note:45-50`). If the call answers 404, the repository may use rulesets instead: read
  `gh api "repos/{owner}/{repo}/rules/branches/main"`. If `test` is not required, tell Quinn before step 7; the
  build goes on.

The PR gets the names and the yes-or-no answers, never a value (`gh secret list` prints names and dates only).

## Tasks 1 and 2: the pins, then the workflow (`implementer`, Opus 5.5 at high)

This section is the whole brief; the note's D3 to D5 (`note:60-149`) are its source, with R2-1 and P5 applied.

**Files:** `engine/tests/workflows.rs` (Task 1), then `.github/workflows/site.yml` (Task 2). Nothing else.

**Order:** Task 1 is its own commit, red. Task 2 is the next commit, green. Run tests in the foreground:
`cargo test -p knowlu-engine --test workflows`, then `cargo test --workspace` from the root, dev profile, 0 warnings
apart from the accepted `.rsrc` line (`CLAUDE.md:159-163`).

### The pins

| Pin | What it holds |
|---|---|
| Changed: `site_yml_has_a_concurrency_group_and_the_release_environment` (`workflows.rs:751-770`), renamed `site_yml_has_a_concurrency_group_and_its_own_environment` | In place of `:768-769`: the code has exactly one `environment:` line, the job-level `    environment: site`, and `environment: release` appears nowhere |
| Changed: `site_yml_permissions_are_exactly_read_only` (`:739-748`) | The same assertions. The message at `:747` gives the reason: the `release` environment is the signing credential's subject, and this job never mints a token |
| Changed: `site_yml_restores_the_release_files_first` (`:773-792`) | Adds *Whole*'s two lines, each branch with its own `exit 1`, checked the way `:667-669` checks the ref branch |
| Changed: `site_yml_refuses_a_changed_privacy_page` (`:795-808`) | Its assertions stay. Adds the pilot-statement line, in the same step, its branch with its own `exit 1` |
| Changed: `site_yml_reads_one_tag` (`:678-698`) | The ban on `releases/latest` (`:686`) now allows it only where `.json` follows |
| Changed: `site_yml_deploys_as_the_release_does` (`:811-852`) | Adds: no `pages publish` and no `pages-action` in the code |
| New N1: `the_release_environment_is_release_ymls_alone` | Over `all_workflows()` (`:13-23`), with whole-line comments removed: only `release.yml` holds `environment: release` or `id-token`, and only `site.yml` holds `environment: site`. The pins at `:178` and `:190` stay as they are |
| New N2: `site_yml_names_two_secrets_and_no_variable` | In `site()`'s code: the `secrets.` names are exactly `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`; the word `secrets` appears nowhere else (no `toJSON(secrets)`, no `inherit`); no `vars.`; and none of `AZURE_CLIENT_ID`, `AZURE_TENANT_ID`, `AZURE_SUBSCRIPTION_ID`, `TAURI_SIGNING_PRIVATE_KEY` (which also catches its `_PASSWORD`), `TS_ENDPOINT`, `TS_ACCOUNT`, `TS_PROFILE`, `RELEASE_AUTHENTICODE` (`release.yml:161-163, 169, 177-179`) |
| New N3: `site_yml_refuses_to_change_the_updaters_files` | The one step holding `name: same as live`: after the restore, before every deploy, `assert_unconditional` (`:637-640`); its lines below |
| New N4: `site_yml_publishes_mains_tip` | The one step holding `name: mains tip`: unconditional, after the checkout, before the restore and every deploy; its lines below |
| New N5: `site_yml_reads_back_what_it_published` | The one step holding `name: read back`: the file's last step, no `continue-on-error`; its lines below |

The other four `site_yml_*` pins (`:643, 658, 701, 855`), the SHA pin (`:46-55`) and every other test in the file
stay as they are, and must pass unchanged.

### The exact lines

Each is compared trimmed, as `:726` and `:802` compare lines. A flipped comparison would pass a presence check, so
the condition itself is pinned. The rest of each step is the implementer's.

- ***Whole***, in the restore step, each `if` with its own `exit 1` (the key and URL form are
  `scripts/release.ps1:315, 319`):
  - `if [ ! -s site/releases/latest.json ]; then`
  - `if [ "$(jq -r '.platforms["windows-x86_64"].url' site/releases/latest.json)" != "https://knowlu.com/releases/$(basename "${installers[0]}")" ]; then`
- **The pilot statement**, in the privacy step, its branch with its own `exit 1`:
  - `if ! git diff --quiet "$TAG" HEAD -- site/pilot-privacy.html; then`
- **N4**, its branch holding `exit 1`; the step holds neither `refs/heads/main` nor `${{`:
  - `if [ "$(git rev-parse origin/main)" != "$GITHUB_SHA" ]; then`
- **N3**, in this order:
  - `versioned=$(basename "$(jq -r '.platforms["windows-x86_64"].url' site/releases/latest.json)")` (R2-1)
  - `[ -n "$versioned" ] || exit 1` (P5)
  - `for f in latest.json Knowlu-setup.exe "$versioned"; do` (R2-1)
  - `code=$(curl -sS -o "$live" -w '%{http_code}' "https://knowlu.com/releases/$f") || exit 1`
  - `if [ "$code" = "404" ] || { [ "$code" = "200" ] && is_html "$live"; }; then`: a log line saying the file is
    being restored, and no `exit`
  - `elif [ "$code" = "200" ] && cmp -s "$live" "site/releases/$f"; then`: a log line naming the file as the same
    bytes (for example `same bytes: $f`), and no `exit`
  - `else`, holding `exit 1` (any other status, or different bytes)
  - `is_html` is defined in the step: true when the body's first bytes, in any case, are `<!doctype html` or `<html`.
- **N5**:
  - one `if:` line, the main deploy's: `if: inputs.deploy_branch == 'main'` (`site.yml:138`)
  - the same three lines as N3: `versioned=…`, `[ -n "$versioned" ] || exit 1`, `for f in latest.json Knowlu-setup.exe "$versioned"; do`
  - `for attempt in 1 2 3 4 5 6; do`, with `sleep 10` between tries (about a minute)
  - the fetch as in N3, but ending `|| code=000` in place of `|| exit 1`, so a failed read is a miss and is tried again
  - `if [ "$code" = "200" ] && cmp -s "$live" "site/releases/$f"; then`, not negated; a try passes only when all
    three files match, and then `exit 0`
  - the step's last code line is `exit 1`.

**Strings no new step may hold.** Each existing guard is found as the one step holding its string
(`workflows.rs:622-627`), so N3, N4 and N5 must not contain `refs/heads/main`, `site/privacy.html`, `gh run list`,
`--sort=v:refname`, `actions/checkout@`, `pages deploy` (`:828`), `cloudflare/wrangler-action@` (every step holding
it counts as a deploy, `:630-634`, and there must be two, `:826-827`) or `gh release ` (a third call fails `:681`);
and nothing may hold `gh api`, `git describe` or `--latest` (`:686`) or `continue-on-error` (`:674`). The three new
names stay apart: only N3 holds `same as live`, only N4 `mains tip`, only N5 `read back`, because N3 and N5 fetch
the same URLs.

### Traps, read before relying

1. **No look-ahead.** The `regex` crate (`engine/Cargo.toml:33`, used at `workflows.rs:35`) has none, so the
   narrowed ban cannot be written `releases/latest(?!\.json)`. Check that every occurrence of `releases/latest` is
   followed by `.json` (for example, over `match_indices`).
2. **Comments.** `site()` removes whole-line comments only (`:610-614`), and `site_yml_never_runs_self_hosted`
   reads the raw file (`:856`). N1 removes whole-line comments from every workflow the same way, because
   `site.yml:49` holds `id-token` in a comment ("never id-token"), and trap 5's new environment comment will too.
   It is the only such comment today (a grep of `.github/workflows/` for `id-token` and `environment: release` or
   `site`): `release.yml`'s comments at `:149, 156` hold neither string, and `release.yml` is the one file N1
   allows both in.
3. **Step boundaries.** Steps are split on a newline, six spaces and `- ` (`:619`). Each new step starts at that
   indent, and no line inside a `run: |` block may start with six spaces and `- `.
4. **shellcheck.** `actionlint` runs in `security.yml` (`:33-49`) and checks `run:` blocks with `shellcheck` when
   the runner has it (`unverified` that this image does). Use `attempt` in the loop's log line (for example "read
   back: try $attempt of 6"), because an unused loop variable is a shellcheck warning.
5. **No names.** The workflow names no person and no account (`note:243-244`); comments say "the required
   reviewer". The comments change with the steps: the ordered guard list and recovery note (`site.yml:10-22`) gain
   main's tip, *Whole*, the pilot statement, same as live and read back; the environment comment (`:46-51`) says
   `site`, `main` only, a required reviewer, and never `id-token` because `release` is the signing credential's
   subject; the restore comment (`:119-120`) drops "when the Release carries one".
6. **`jq`.** That `ubuntu-24.04` has it is `unverified`; without it *Whole*'s comparison differs and the run fails
   closed. Add no step that installs anything.
7. **Line endings.** LF in both files (`CLAUDE.md:173`).

### What proves each task

- **Task 1, red.** Seven pins fail on today's `site.yml`: the renamed environment pin, the restore pin, the privacy
  pin, N1, N3, N4 and N5. Four pass already, because they guard what already holds: the permissions pin, the
  narrowed tag pin, the deploy pin and N2. Show each of those four failing once on a local edit of `site.yml` that
  breaks it (for example, adding a `vars.` reference for N2), undo the edit, and name each edit in the report. No
  other test changes state.
- **Task 2, green.** Every test in `workflows.rs` passes; the workspace passes at 0 warnings; on the PR, CI's
  required checks and `security.yml`'s zizmor and actionlint jobs are green.

**Stop and report back** if a pin cannot pass without changing one of the exact lines above, or zizmor or actionlint
wants one changed (they change only through the planner and a re-review); or if the work would touch `release.yml`,
another workflow, a contract-list file or a fixture.

### What else `workflows.rs` pins

It pins much more than SHA-pinned actions, and all of it stays green untouched:
- **Every workflow:** each `uses:` pinned to a full commit SHA (`:46-55`) and no `pull_request_target`
  (`:57-63`), both over every file in `.github/workflows/` (`:11-23`).
- **`release.yml`:** it runs on `v*` tags, names every secret the release needs and holds `id-token: write`
  (`:65-77`); Authenticode is skipped only on the variable's literal `off` (`:84-96`); the Tauri CLI is downloaded
  prebuilt and checked by SHA-256 (`:103-121`); the build targets the staged sidecar's triple (`:130-161`); build
  and publish are two jobs joined by an artifact, with no cache, their own permissions, and `environment: release`
  exactly twice (`:169-192`); the D18 privacy guard is the build's first step after checkout (`release.yml:49-56`;
  the test's doc comment, `:322`), checked to come before `toolchain.ps1`, `tauri-cli`, `release.ps1` and
  `upload-artifact` (`:331-335`), and its script is run for real against synthetic trees (`:325-342, 397-443`).
- **`ci.yml`:** zero warnings and the line-ending check (`:194-200`); the self-hosted switch, with `release.yml`
  never self-hosted (`:206-218`); the eval gate on pull requests only (`:224-243`); document-only PRs still report
  the three required checks (`:294-318`); `cloud-rls`'s shape, image pins and Security Advisor (`:452-598`); and
  `job_block`'s own regression test (`:249-277`).
- **`site.yml`:** the ten `site_yml_*` pins (`:642-862`). This lane changes six and adds four (N2 to N5), and N1
  reads every workflow.

## Step 3: the review, then the push (`contract-reviewer`, Opus 5.5 at xhigh; the main session)

Once Task 2 is green locally, and before anything is pushed, `contract-reviewer` reads both diffs on the local
branch, base `origin/main` and head the worktree's `HEAD` (its Bash is for `git diff`, `log` and `show`,
`.claude/agents/contract-reviewer.md:14, 31`), against the section above and the note's D3 to D5. It returns its
report; the main session files it unchanged as a new file in `docs/reports/` before asking for the push (the agent
has no Write tool, `.claude/agents/contract-reviewer.md:11`). It checks in particular: each exact line is present and is the condition that decides; no
new step holds a forbidden string; N2 cannot pass on a file that names a signing secret; `release.yml` has no diff. A
finding goes back to the same implementer; one re-review; anything still open after it goes to Quinn as a decision
(`CLAUDE.md:187-188`).

On PASS, the main session asks Quinn for the push (a push that carries code is asked at the time,
`HANDOFF.md:604-606`), pushes the branch and opens the code PR as a draft, with the size (Contract), step 0's answers,
the SHA the review read, and "no student-visible change in this PR; the first run is step 8". CI and `security.yml`'s
zizmor and actionlint then gate that same SHA. A change they force goes back to the implementer and through the
re-review before it is pushed.

## Step 4: the settings line Quinn pastes

**The file:** `%USERPROFILE%\.claude\settings.json`, your user settings (P4). Read 2026-12-02: its `permissions`
block holds an `ask` list and `defaultMode`, and no `deny` list.

**Paste** inside `permissions`, straight after the `ask` list's closing `],`. Quinn answered this plan's question 3
yes (P7), so this is the four-line block; the two-line block that held only the `pending_deployments` pair is no
longer used:

```json
    "deny": [
      "Bash(gh api *pending_deployments*)",
      "PowerShell(gh api *pending_deployments*)",
      "Bash(gh api *approveDeployments*)",
      "PowerShell(gh api *approveDeployments*)"
    ],
```

The comma after the closing `]` keeps the file valid, because `defaultMode` follows. Then start a new Claude Code
session, so the settings are read fresh.

**First, the rules loaded.** Before the test calls, Quinn runs `/permissions` (or `/doctor`) in the new session and
sees the deny entries listed and no settings error. No rule in this repository uses the `PowerShell(...)` form, so
if Claude Code rejected the file, the session would start without it, and a test call would meet an ordinary
prompt. If the entries are missing or a settings error shows, stop and tell Quinn before any test call.

**The proof** (the main session, in that new session): one test call per shell for each pair, four calls in all.
Run this read-only call once with the Bash tool and once with the PowerShell tool.

```
gh api "repos/{owner}/{repo}/actions/runs/1/pending_deployments"
```

Each must be refused by the deny rule before it runs. A prompt in place of a refusal counts as the rule not holding
in that shell: Quinn answers No (stop 5). If one runs, nothing changes (it is a read, for a run that is not
waiting), but the rule did not hold in that shell. Either way, record it in the PR and tell Quinn; by Quinn's answer
to question 2, the first run goes ahead. The PR records each refusal.

The list holds the `approveDeployments` pair (question 3), so run this read-only call once in each shell as well.
The `#` makes the word a GraphQL comment, so the query only reads the signed-in login:

```
gh api graphql -f query='query{viewer{login}} # approveDeployments'
```

The hook asks before it, because of `-f` (`pretool-bash.js:127`), and the deny should refuse it first. Which acts
first is `unverified` here, so a prompt in place of a refusal counts as the rule not holding in that shell: Quinn
answers No, and the PR records it (question 2 applies).

**What it does and does not do** (the note's question 3, in its own words, `note:303-309`): it stops a plain
`gh api` call that names `pending_deployments`. A call built another way, such as `curl` carrying `gh auth token` or
a path held in a variable, does not match it; the written rule in the documents holds those (Task 3). Nor does a
plain `gh api` call that never names the endpoint: GraphQL's `approveDeployments` mutation
(`gh api graphql -f query='mutation { approveDeployments(…) … }'`) approves the same waiting run, and the hook's
prompt for it is the generic "writes through the GitHub API" (`pretool-bash.js:127`) that step 5's PUT and POST
also raise. The written rule names it (P7), and by Quinn's yes to this plan's question 3 the block above holds the
matching deny pair. That `*`
matches anywhere in the command is Claude Code's rule syntax as documented (`unverified` on this machine's version; the test call settles it). The repository's own
`deny` list uses the older prefix form, `Bash(cmd:*)` (`.claude/settings.json:36-43`), which cannot say "names
`pending_deployments` anywhere".

## Step 5: create the `site` environment (main session; Quinn's word given 2026-12-02)

Quinn answered question 1: the main session creates it with D6's calls, and the read-back goes into the PR
(`note:298`). The hook still stops at the PUT and at the POST for Quinn's click (`pretool-bash.js:127`). Run in the
Bash tool, from the worktree. The first two lines are D6's (`note:162-163`); the rest are the read-back.

```
gh api -X PUT "repos/{owner}/{repo}/environments/site" -F "deployment_branch_policy[protected_branches]=false" -F "deployment_branch_policy[custom_branch_policies]=true" -F "reviewers[][type]=User" -F "reviewers[][id]=$(gh api user --jq .id)" -F prevent_self_review=false -F can_admins_bypass=false
gh api -X POST "repos/{owner}/{repo}/environments/site/deployment-branch-policies" -f name=main -f type=branch
gh api "repos/{owner}/{repo}/environments/site"
gh api "repos/{owner}/{repo}/environments/site/deployment-branch-policies"
gh secret list --env site
gh variable list --env site
gh api "repos/{owner}/{repo}/environments/release"
gh api "repos/{owner}/{repo}/environments/release/deployment-branch-policies"
```

**The read-back passes only when all six hold:**
1. `can_admins_bypass` is `false`. If not, Quinn unticks "Allow administrators to bypass configured protection
   rules" on the environment's page, and the main session reads back again. (That the PUT takes this field is
   `unverified`, `note:156-159`.)
2. `protection_rules` holds one `required_reviewers` rule: `prevent_self_review` is `false`, and it has one reviewer
   of type `User`, the account `gh api user` names. There is no `wait_timer` rule with a wait above 0.
3. `deployment_branch_policy` reads `protected_branches: false` and `custom_branch_policies: true`.
4. The policies list has `total_count` 1: one entry, `name` `main`, `type` `branch`. No tag.
5. `gh secret list --env site` and `gh variable list --env site` print nothing (D2: `site` holds none).
6. `release`'s two reads equal step 0's (D6: `release` is not touched, `note:152`).

If 2 to 4 do not read right (the nested `reviewers[]` form is `unverified` for this `gh`), Quinn sets them with D6's
clicks (`note:153-155`); the session runs no write but D6's two lines, and the main session reads back again. The PR does not merge before all six hold. The PR gets the six facts
and the raw output of the six reads.

## Step 6: prove the branch rule (main session, on Quinn's word)

**Only after step 5's six facts hold.** GitHub creates a missing environment on first use, with no rules (D6,
`note:151-152`), so a dispatch after a PUT that failed unseen would create `site` unprotected.

```
gh workflow run site.yml --ref <the lane's branch> -f deploy_branch=preview
```

The lane's branch names `environment: site`, so GitHub must reject the job before its first step: the run ends as
a failure with no step run, and its annotation names the environment's protection rules (the wording is
`unverified`). Read it with `gh run view <id>` and link it in the PR.
- *Safe if the rule were missing:* the file's own first step refuses any ref but `main` (`site.yml:57-65`), and
  the run would wait for Quinn's approval, so nothing deploys either way.
- *If GitHub holds the run for review instead,* that is a stop (6a). A run from a ref that is not `main` reaching
  review means the branch rule is not acting, whatever the read-back says (D8b, `note:198`: GitHub rejects the job
  at the environment). Quinn clicks Reject, the PR does not merge, the main session runs step 5's two `site` reads
  again, and Quinn decides. Step 5's read-back stands as the proof only when step 6 cannot run at all.
- *If the lane's branch is gone,* use the note's scratch branch cut from the lane's branch, then delete it
  (`note:170-172`; the hook asks before the delete, `pretool-bash.js:124`). The run's annotation must name `site`.

## Step 7: merge the code PR (main session, on Quinn's word)

A merge is asked for at the time (`HANDOFF.md:604-606`). It is asked once all of these hold: CI's required checks
and `security.yml` are green on the PR head; step 3's report is PASS (and its re-review, if round 1 found anything);
step 5's six facts hold; step 4 is recorded in the PR, and so is step 6's run, rejected before its first step (or
why step 6 could not run at all). Squash merge.

## Step 8: the first run (the note's D7; the v0.4.1 plan's step 14)

The main session runs it, and each live step waits for Quinn's word. **Each approval is Quinn's own click in the
browser:** Actions, the `site` run, Review deployments, tick `site`, Approve and deploy. No session approves (D1,
`note:26-31`; step 4). Quinn checks the `-f deploy_branch=…` value in the prompt for each `gh workflow run` (the
hook asks, `pretool-bash.js:128`), and before asking for the click the session names the run's id and its choice;
the input's default is `main`, knowlu.com (`site.yml:35`). 8.3 waited for this plan's question 1: a yes, or a no with
C28 reverted on `main` before 8.1 (the question's path). Quinn answered yes on 2026-12-02, so 8.3's precondition is
met. From each dispatch until that run ends, nothing merges to
`main`, because N4 stops a run whose commit is no longer `main`'s tip (D8c, `note:200-203`). A run that will not be approved is cancelled, because it
holds the queue (`site.yml:39-41`). Downloads go to the session's scratch folder, never into the repository.

**8.1 What will publish.** Right before the first dispatch:

```
git fetch origin --tags
git diff --stat v0.4.1 origin/main -- site/
git diff v0.4.1 origin/main -- site/privacy.html site/pilot-privacy.html site/terms.html
```

The first must list one file, `site/index.html`, with one line changed (C28, P3); if question 1 was no and C28 was
reverted, it prints nothing. The second must print nothing. Anything else: stop and ask Quinn. (`site/releases/`
holds only `.gitkeep` in git, `site.yml:5-6`.)

**8.2 The before.**
- *Quinn, in the Cloudflare dashboard:* the Pages project's current production deployment (note its id), and
  whether that deployment offers a rollback (`unverified`, `note:190-191`).
- *The main session, from knowlu.com,* following redirects (`curl -sSL`; an `.html` path answers 308,
  `HANDOFF.md:627`):
  - the HTML of each page in `site/`: `/`, `/privacy`, `/terms`, `/pilot-privacy`, `/subscribed`, `/signed-in`,
    `/joined`;
  - the SHA-256 of every other path `git ls-files site` lists on `origin/main`, minus `releases/.gitkeep`: the five
    root assets (`site.css`, `favicon.ico`, `favicon.svg`, `apple-touch-icon.png`, `og-image.png`) and the files
    under `css/`, `fonts/`, `img/`, `js/` and `logos/` (49 in this worktree's `site/` by a file listing on
    2026-12-02; the list, not this count, is what is hashed). Each is compared with `main`'s bytes: a file that
    differs, such as one a hand deploy left, is a change the run will make, so stop and show Quinn before 8.3;
  - `/releases/latest.json`, `/releases/Knowlu-setup.exe` and the versioned installer `latest.json` names, each with
    its SHA-256.
- *Against the Release:* `gh release download v0.4.1 --pattern '*-setup.exe' --pattern 'latest.json' --dir <scratch>`.
  The three live files must be these bytes. If not, stop and ask Quinn: N3 would refuse every run (`note:176-178`).

**8.3 Preview.** `gh workflow run site.yml --ref main -f deploy_branch=preview`; Quinn approves. The run must be
green with every guard passing, and N3's log must say "same bytes" for all three files; N5 is skipped (it runs for
`main` only). Then read the preview address the deploy step's log names:
- each page's HTML equals `main`'s `site/` (C28's answer included), apart from any script Cloudflare adds;
- every path 8.2 hashed equals `site/` byte for byte;
- the three release files equal 8.2's Release copies byte for byte;
- one path that does not exist, such as `/releases/no-such-file.json`: record its status and first bytes. It must
  be a 404, or a 200 whose body begins `<!doctype html` (D3's "not there", `note:77-79`). Anything else: stop,
  because N3's "not there" branch would misread a recovery;
- knowlu.com itself: 8.2's release files and one page, read again, unchanged (`unverified` that `--branch preview`
  makes only a preview, `note:181-182`).

**8.4 Live.** `gh workflow run site.yml --ref main -f deploy_branch=main`; Quinn approves. The run must be green,
N5's read-back included.

**8.5 After against before.**
- Pages, as text, not hashes: every difference from 8.2 is C28's FAQ answer or a script Cloudflare adds
  (`unverified` which scripts; 8.2's capture shows them, `note:184-185`). The FAQ answer on knowlu.com reads as
  `main`'s `site/index.html:446`.
- Every path 8.2 hashed, and the three release files, are byte for byte the same as before, and `latest.json` still
  says 0.4.1.

**8.6 Rollback,** only if something (a page, a path 8.2 hashed or a release file) is missing or changed beyond C28's
answer: Quinn rolls Cloudflare back to 8.2's
deployment; failing that, the hand restore (`docs/reference/price-change.md:188-195`), on Quinn's word. Never re-run
a tag's `publish` job (`release.yml:273-312`; its artifact is kept 7 days, `:262`). `site.yml` is not used again
until it is fixed. If a run goes red, read knowlu.com first; roll back only if it is worse than before the run
(D8e, `note:209-212`).

**8.7 The PR comment** says what was run and what was seen: the three run links, 8.2's and 8.5's hashes, the
missing path's answer, and the student journey. The download and the update check are unchanged because
`latest.json` and the installer it names are the same bytes (the app reads only those, `app/tauri.conf.json:26`;
`scripts/release.ps1:316-319`). That stands in for step 14.3's "the updater still offers 0.4.1"
(`docs/plans/2026-11-19-v041-pricing-plan.md:1065-1066`). And the FAQ answer was seen live.

## Task 3: the documents (`docs-keeper`, Sonnet 5.5 at high, passed in the dispatch (P8); then `reviewer`, Opus 5.5 at high)

After step 8 and before B2 merges (`note:226-232`), in its own docs PR. Find each passage by its heading or by the
quoted words; the line numbers are as read on 2026-12-02 and will move. `<date>` is step 8.4's date.

| File | Passage | Change |
|---|---|---|
| `docs/reference/app.md` | "`site.yml`: publishing knowlu.com without a release" (`:313-324`) | Drop the 2026-12-01 italic note. Add: the job runs in the `site` environment, which admits `main` only and waits for the required reviewer's approval; the new guards (main's tip, the pilot statement, *Whole*, same as live, read back); D1's sentence as P7 widens it, "the `site` approval is Quinn's own click in the browser; no session calls `pending_deployments` or `approveDeployments`" (`note:26-31`; P7); and no tag while a site run is open (D8d, `note:204-208`) |
| `docs/reference/price-change.md` | Step 0, "Before anything" (`:33-51`) | The `site.yml` bullet (`:35-39`): it exists and first ran on `<date>`. The privacy bullet (`:40-43`): `site/pilot-privacy.html` is compared the same way. D4's last sentences (`note:93-98`): while a privacy or pilot-statement change waits for its release, no terms change publishes without a tag; otherwise price changes and smaller terms changes publish without one, and a material terms change publishes only with its tag. That last clause goes in only once Quinn has taken C1's question 3 |
| same | Step 5, "Merge, then go live back to back" (`:126-146`) | Items 2 and 3: Quinn approves each run in the browser, with D1's sentence as the `app.md` row gives it (P7). The guards paragraph (`:143-146`) gains main's tip, the pilot statement, *Whole*, same as live and read back, and "no tag while a site run is open" |
| same | Step 6's recovery line (`:161-162`) and "Recovery" (`:182-198`) | Drop "not before v0.4.2". The hand restore compares both pages, `privacy.html` and `pilot-privacy.html`, with the tag's |
| `README.md` | "A price change needs no release" (`:73-76`) | Drop the "Not yet" parenthesis; name the `site` environment |
| `docs/notes/2026-11-09-security-tooling.md` | The `release` environment row (`:14`) | D2's limit (`note:54-58`): the row holds for that environment's own secrets only; a branch copy that drops the line still gets the repository's. Add a row: the `site` environment, `main` only, one required reviewer, bypass off |
| `HANDOFF.md` | §1: the line on C28 and knowlu.com (`:41-42`); the sub-bullet "Step 14 (`site.yml`'s first run) **cannot run**" (`:131-137`); "First in v0.4.2", item (d) (`:142-149`) | C28 is live (if this plan's question 1 was yes); step 14 ran on `<date>`; (d) is done. Add W1 and W2 as waiting steps, and the updater-key lane as owed (question 4(b)'s ruling), so neither is lost |
| `docs/specs/2026-11-19-v041-pricing-design.md` | The marker of 2026-12-01 (`:717-718`) | Add: the `site` environment exists, and `site.yml` first ran on `<date>` |
| `docs/plans/2026-11-19-v041-pricing-plan.md` | Step 14's record, "Added 2026-12-01" (`:1072-1077`) | Add: step 14 ran on `<date>` through the `site` environment, and what 8.5 showed |

**Other lanes** (`note:233-238`): C1's T6 edits `price-change.md` step 2 and part of `app.md`, starts after this PR
and rebases on it. B2's T6 and the rejoin lane's T3 edit other parts of `app.md`; whichever merges second rebases on
the first.

**Proof:** `reviewer` PASS, its report in `docs/reports/`, each row checked against the merged `site.yml` and step
8's record. The PR changes no code; it writes into the runbook rules Quinn has already made, so its merge is on
Quinn's word.

## Later steps that wait: Cloudflare's token (question 4(a))

Neither is part of this change, and neither starts without Quinn's word. A secret's value never passes through a
session: Quinn makes the token and types it into `gh secret set` (which reads it from the terminal) or into GitHub's
page, and the hook asks before any `gh secret set` or `delete` (`pretool-bash.js:125`).

**W1, stage 1: a new token in `site`.** When: after step 8 and before B2 merges. If that window passes, after the
v0.4.2 tag's publish and before W2, but only on Quinn's yes to this plan's question 4 (P6); Quinn gave that yes on
2026-12-02.
1. Quinn creates a new Cloudflare API token for Pages deploys on the one account (which scope Cloudflare offers for
   that is `unverified` here).
2. Quinn sets two secrets in the `site` environment: `CLOUDFLARE_API_TOKEN`, the new value, and
   `CLOUDFLARE_ACCOUNT_ID`, today's value (`gh secret set CLOUDFLARE_API_TOKEN --env site`, and the same for the
   account id).
3. The main session runs a preview (`-f deploy_branch=preview`), and Quinn approves it, after checking the choice
   and the run's id as in step 8. An environment's secret wins
   over the repository's of the same name (question 4(a), `note:312-322`), so a green deploy step is the proof;
   Cloudflare showing the new token as used is a second one, if Cloudflare shows it (`unverified`).
4. `gh secret list --env site` shows both names.

**W2, stage 2: the same token in `release`, then the old one gone.** When: after the v0.4.2 tag's publish. This is
the one step that touches `release`'s settings.
1. Quinn sets the same two secrets in `release` (`gh secret set CLOUDFLARE_API_TOKEN --env release`, and the account
   id).
2. The next tag's publish job proves them. If its deploy fails on the token, fix the secret and re-run that tag's
   publish job only (`gh run rerun <id> --failed`, `release.yml:15-19`): that tag's own job, never an older tag's.
3. Once that publish passes: `gh secret delete CLOUDFLARE_API_TOKEN` and `gh secret delete CLOUDFLARE_ACCOUNT_ID` at
   the repository level, and the same day Quinn revokes the old token in Cloudflare (My Profile, API Tokens).
   *Proof:* `gh secret list` shows neither name; `gh secret list --env site` and `gh secret list --env release` each
   show both; Cloudflare's token list shows only the new token.
4. `docs-keeper` (Sonnet 5.5, high, passed in the dispatch: P8) updates where the pair lives (`HANDOFF.md:654-655`)
   and the hand restore's token line (`docs/reference/price-change.md:193-194`); `reviewer` (Opus 5.5, high) reads it
   before the push (`CLAUDE.md:148-149`).

Until W2's step 3, a branch whose copy drops the `environment:` line still gets the token (D8b, `note:198-199`).

## Not in this plan: the updater key (question 4(b))

Quinn ruled on 2026-12-02: not in v0.4.2. It gets its own Contract lane, with a bridge release (signed with the old
key, carrying the new public key) before the first pilot students install (`note:324-331`). The key is a repository
secret, so any workflow file that names it can read it (D2's limit, `note:54-58`). Until that lane, N2 is what keeps
`site.yml` from naming it. This plan only records the lane as owed (Task 3, `HANDOFF.md`).

## What must not break

- **`release.yml` and the `release` environment are untouched.** `release.yml` has no diff, and `release`'s settings
  equal step 0's read after step 5 and after step 8 (`note:241-242`). W2 is the only later step that changes them.
- **Releases stay CI-only:** `release.yml` on a `v*` tag (`CLAUDE.md:112`). `site.yml` builds nothing and signs
  nothing, names no signing secret or variable (N2), and never holds `id-token` (N1; `workflows.rs:747`).
- **knowlu.com's `releases/` stays whole:** `latest.json` and both installers are the latest Release's bytes before
  and after every run (*Whole*, N3, N5; step 8.5).
- **The privacy page and the pilot statement publish only with a tag** (D4, `note:84-98`).
- **Every other test passes unchanged,** in `workflows.rs` and across the workspace, at 0 warnings
  (`CLAUDE.md:159-163`). No contract-list file and no fixture is in either diff (`CLAUDE.md:136-138`; rule 2,
  `CLAUDE.md:11`).
- **No single-user assumption** (rule 1, `CLAUDE.md:9`; `VISION.md:189`): the workflow names no person or account
  (`note:243-244`). The reviewer is a repository setting, so a second maintainer is added there, not in a file.
- **A guard fails the run; it never skips it** (`site.yml:10`), as VISION asks: "Failures are visible; silence is
  never ambiguous" (`VISION.md:183`).

## Stop conditions

Stop, and take it to Quinn (to the planner where it says so):
1. **Step 0:** the Cloudflare pair lives only in `release`, or `site` already exists.
2. **Step 0:** `test` is not a required check. Tell Quinn before step 7; the build goes on.
3. **Tasks 1 and 2:** a pin cannot pass without changing one of the exact lines, or zizmor or actionlint wants one
   changed. To the planner: the lines change only with a re-review.
4. **Any diff** touches `release.yml`, another workflow, a contract-list file or a fixture.
5. **Step 4:** either shell runs a test call, or meets a prompt in place of a refusal (question 2). By Quinn's
   answer to question 2, the PR records it and the first run goes ahead.
6. **Step 5:** the six facts do not all hold after the browser fixes.
6a. **Step 6:** a run from a ref that is not `main` reaches review. Quinn rejects it, the PR does not merge, the main
   session runs step 5's two `site` reads again, and Quinn decides.
7. **Step 8.1:** `site/` differs from v0.4.1 by anything but C28's line (by nothing at all, if question 1 was no and
   C28 was reverted), or B2 has merged, or this plan's question 1 is unanswered. If B2 is in, the privacy guard
   refuses every run until the v0.4.2 tag, and B2's own order is broken.
8. **Step 8.2:** knowlu.com's release files differ from the v0.4.1 Release's, or a path 8.2 hashes differs from
   `main`'s `site/`.
9. **Step 8.3:** the missing path answers anything but a 404 or a 200 HTML page.
10. **Any red step in a run:** read knowlu.com first, and roll back only if it is worse than before (8.6).

## Fidelity ledger

| Source | What it says | Where this plan keeps it |
|---|---|---|
| Quinn's ruling of 2026-12-01 (`HANDOFF.md:136-137`) | `site.yml` gets its own `site` environment, `main` only; `release` stays tag-only, because the signing credential trusts it | Task 2 (`environment: site`); N1; steps 5 and 6 |
| Note D1 (`note:22-37`) | One branch, `main`; Quinn the one reviewer; self-review allowed; bypass off; no wait timer; the approval is Quinn's click, never a session's | Step 5, facts 1 to 4; step 8's clicks; step 4; Task 3 (`app.md`, `price-change.md` step 5) |
| Note D2 (`note:39-58`) | `site` holds no secret and nothing moves; no signing name in `site.yml`; the limit of environment rules | Step 0; step 5, fact 5; N2; Task 3 (the security note's row) |
| Note D3 (`note:60-82`) | `releases/` stays whole; *Whole* and *Same as live* run before any deploy, for either choice | *Whole*, N3; steps 8.3 and 8.5 |
| Review r2, R2-1 (`docs/reports/2026-12-01-site-env-review-r2.md:41-56`) | Take the versioned name from `latest.json`; pin both lines in N3 and N5 | The exact lines, Tasks 1 and 2 |
| Note D4 (`note:84-98`) | Refuse a changed privacy page, and the pilot statement in the same step | The privacy pin; Task 3 (`price-change.md` step 0 and Recovery) |
| Note D5 (`note:100-149`) | Six changed pins, N1 to N5, their exact lines, the strings no new step may hold | Tasks 1 and 2, whole |
| Note D6 (`note:151-165`) | Environment, read-back, merge, run; `release` untouched | Steps 5, 7 and 8; step 5, fact 6 |
| Note D7 (`note:167-193`) | The first run, its proof and its rollback | Step 8, with P2 and P3 |
| Note D8 (`note:195-215`) | N4, N5; no tag while a site run is open; going private re-checks both environments | N4, N5; Task 3. Going private is a Launch decision (`VISION.md:256`), outside this plan |
| Note, Files (`note:217-244`) | One implementer; `contract-reviewer` on both diffs; `docs-keeper`, then `reviewer`, after D7 and before B2 | Tasks 1 to 3, step 3; P1 changes the effort; P8 passes `docs-keeper`'s |
| Question 1, answered (`note:298`) | The main session creates `site`; the read-back goes in the PR | Step 5 |
| Question 2, answered (`note:302`) | The reviewer rule, as recommended | Step 5, facts 1 and 2 |
| Question 3, answered (`note:310`) | A deny rule; Quinn's own edit; the plan gives the line and the file | Step 4; P4; P7 and this plan's question 3 for the GraphQL path |
| Question 4(a), answered (`note:323`) | Two stages; the old token revoked at the end | W1, W2; P6 (its fallback is this plan's question 4) |
| Question 4(b), answered (`note:331`) | The updater key: its own lane, not in v0.4.2 | "Not in this plan"; Task 3's `HANDOFF.md` row |
| B2, D18 and its Order (`docs/specs/2026-12-01-v042-privacy-bump-b2-design.md:953-960, 1127-1128`) | B2 merges only after this first run | The step order; stop 7 |
| The v0.4.1 plan's step 14 (`docs/plans/2026-11-19-v041-pricing-plan.md:1061-1077`) | The first live run, and its record | Step 8; Task 3 |
| `CLAUDE.md` (`:9, 11, 112, 136-138, 159-163, 184-192`) | The two rules; releases CI-only; Contract size; the gates; the live run | "What must not break"; step 8.7 |

**Deviations from the note,** each with its reason in "Decisions this plan makes":
- P1: the implementer at high, not medium (high is the repository's definition today; the note followed PR #98's
  unmerged map).
- P2: the branch-rule test from the lane's branch before the merge, not from a scratch branch after it.
- P3: the first run publishes C28's FAQ answer, where the note expected no change a student sees (`note:168,
  173-175`), on this plan's question 1.
- P5: an empty-name guard in N3 and N5.
- P6: W1 cannot run between B2's merge and the v0.4.2 tag. Its fallback, after the tag, needs Quinn's word as a
  change to 4(a): this plan's question 4.
- P7: D1's written sentence also names `approveDeployments`; the matching deny pair was this plan's question 3, and
  is added by Quinn's yes (step 4's block).

**Deviation from an agent's definition, not from the note:** P8, `docs-keeper` at high where
`.claude/agents/docs-keeper.md:16` says medium, passed in the dispatch.

## Not verified

The reviewer starts here. Each is settled by the step named.
- **The planner ran nothing.** This plan was written with no shell: no `git`, no `gh`, no build. 8.1's diffs were
  run by round 1's review: `git diff --stat v0.4.1 origin/main -- site/` printed `site/index.html | 2 +-`, and the
  three legal pages showed no diff (`docs/reports/2026-12-02-site-env-plan-review.md:40-41`). 8.1 runs both again
  before the first dispatch. 8.2's count of 49 files is from a file listing of the worktree, not `git ls-files`.
- That a deny rule holds in `bypassPermissions`, that `*` matches mid-command, and that a `PowerShell(...)` rule
  exists: step 4.
- Which acts first on the GraphQL test call, a deny rule or the hook's ask: step 4 (question 3 was yes).
- That the PUT takes `can_admins_bypass` and the nested `reviewers[]` fields: step 5's read-back.
- That GitHub rejects a non-`main` ref before it asks for review: step 6.
- That a full-history checkout creates `origin/main` (N4, `note:125-127`), and that `jq` is on `ubuntu-24.04`
  (*Whole*): step 8.3's run. Both fail closed.
- That `actionlint` runs `shellcheck` on this runner: the PR's `security.yml` run.
- That `--branch preview` leaves knowlu.com alone, which scripts Cloudflare adds, how a missing path answers, and
  whether Cloudflare offers a rollback: steps 8.2 and 8.3.
- Whether branch protection or a ruleset requires `test`: step 0.
- Which scope a Cloudflare token for Pages needs, and whether Cloudflare shows a token's last use: W1.

## Questions that are Quinn's

New ones only. The note's questions 1 to 4 are answered and are not asked again. Elsewhere in this plan, "this
plan's question N" means one of these.

1. **May the first run publish C28's FAQ answer?** It merged on 2026-12-02 and is not live. A run publishes
   `main`'s `site/`, so the first run puts it on knowlu.com ahead of the v0.4.2 tag. Step 8.3 waits for your answer.
   *Recommended: yes.* Reason: its re-review found a source for every claim in the privacy page and the terms, and
   those pages are the v0.4.1 bytes (P3); the other choices are reverting a merged change or leaving `site.yml`
   unproven until the tag. *If no:* either C28 is reverted on `main` before 8.1 (a merge, on your word), or step 8
   waits for the v0.4.2 tag, which B2's order does not allow (B2 merges only after this first run,
   `docs/specs/2026-12-01-v042-privacy-bump-b2-design.md:1127-1128`), so that order comes back to you.

   Quinn, 2026-12-02: "Yes, publish it (Recommended)"
2. **If the deny line does not hold, in one shell or in both, does the first run go ahead?** *Recommended: yes, and
   the PR records it.* Reason: the hook already makes every `gh api` write ask, in both shells
   (`pretool-bash.js:127, 132`); the written rule holds the rest; and you took the rule as a narrowing, not a
   guarantee. The other choice is a hook rule, which is a tooling change of its own.

   Quinn, 2026-12-02: "Yes, and the PR records it (Recommended)"
3. **Deny the GraphQL path too?** (P7) A session could approve a waiting `site` run with `gh api graphql` and the
   `approveDeployments` mutation. That call never names `pending_deployments`, so your deny line does not match it,
   and the hook's prompt for it looks like any other API write. *Recommended: yes:* add
   `"Bash(gh api *approveDeployments*)"` and `"PowerShell(gh api *approveDeployments*)"` to the same `deny` list
   (step 4 gives the four-line block, and its proof gains one test call per shell). Reason: it is the same narrowing
   you took in answer 3, and it closes the other plain path. The written rule names it either way.

   Quinn, 2026-12-02: "Yes, four lines (Recommended)"
4. **If W1's window closes, may stage 1 follow the v0.4.2 tag?** (P6) Your answer 4(a) put stage 1 after this
   change merges and before the tag (`note:313-315`). A preview run proves it, and from B2's merge to the tag every
   run is refused, so if B2 merges before W1 runs, stage 1 cannot be proven before the tag. *Recommended: yes, after
   the v0.4.2 tag's publish and before W2.* Reason: W1 never touches `release`, so the tag stays off its path, as
   4(a) intended. The other choice is holding B2's merge until W1 has run, which puts a new token on v0.4.2's path.

   Quinn, 2026-12-02: "Yes, after the tag (Recommended)"

## What round 1 changed

- **I1:** a non-`main` run that reaches review is now stop 6a (the review's "5a", placed after stop 6 so the stops
  stay in step order); step 6 and step 7's gate say so, and step 5's read-back stands only when step 6 cannot run.
- **I2:** step 4 states the `approveDeployments` limit; P7 widens D1's sentence in Task 3's `app.md` and step 5
  rows; the deny pair is the new question 3, with a four-line block and a GraphQL test call per shell.
- **I3:** 8.3 waits for question 1 (table row 8, step 8's opening, stop 7); question 1 gives the "no" path; Task
  3's `HANDOFF.md` row reads "if this plan's question 1 was yes".
- **M1:** step 3 reviews the local branch before any push; the push is asked of Quinn (table row 3,
  `HANDOFF.md:604-606`), and CI gates the reviewed SHA.
- **M2:** P6's fallback needs Quinn's word: new question 4, W1's "When" and the P6 deviation line.
- **M3:** the old question 3 is dropped; P4 is the plan's decision, with the repository-list offer as one line.
- **M4:** 8.2, 8.3, 8.5, 8.6 and stop 8 cover every path `git ls-files site` lists, not five assets.
- **M5:** step 8 and W1's step 3 have Quinn check `deploy_branch` and the session name the run's id first.
- **M6:** W2's step 4 names `docs-keeper` (Sonnet 5.5, high, passed: P8), then `reviewer` (Opus 5.5, high).
- **M7:** step 6 opens with "only after step 5's six facts hold"; table row 6 says the same.
- **Fact-check, wrong 1 (P1):** the reason now cites `CLAUDE.md:130`, `implementer.md:13` and `CLAUDE.md:140-141`'s
  ladder; the quote and "the map puts it at high" are gone; PR #98's map is the note's medium.
- **Fact-check, wrong 2 (trap 2):** comment stripping rests on `site.yml:49` alone; `release.yml:149, 156` are no
  longer cited as holding N1's strings.
- **Fact-check, wrong 3 (D18 guard):** "first step after checkout" (`release.yml:49-56`, `workflows.rs:322`), and
  what the test checks (`:331-335`).
- **Fact-check, missing 1 (site files):** closed with M4.
- **Fact-check, missing 2 (`docs-keeper`'s effort):** new P8, listed as a deviation from the agent's definition;
  step 9, Task 3 and W2 pass `effort: 'high'` in the dispatch.
- **Fact-check, missing 3 (P3's cite):** P3, question 1 and "Not verified" cite the round 1 diff
  (`site/index.html | 2 +-`, the legal pages unchanged) and no longer say the re-review named v0.4.1.

## What round 2 changed

- **R2-1:** N3's `elif` bullet now asks for a log line naming the file as the same bytes (for example `same bytes: $f`).
- **R2-2:** the order line says step 4 comes before step 7; table row 7 lists step 4's refusals and step 6's rejection.
- **R2-3:** step 3: `contract-reviewer` returns its report, and the main session files it unchanged before the push.
- **R2-4:** step 4 opens with Quinn's `/permissions` (or `/doctor`) check; a prompt on either test call counts as a miss.
- **R2-5:** question 2 is widened to "in one shell or in both", with the same recommendation and reason.
- **R2-6:** P4's repository-list offer says that edit would be Quinn's too, pasted into `.claude/settings.json`.
- **R2-7:** step 5's fallback is Quinn's clicks, with no write but D6's two lines; step 6's scratch branch is cut from the lane's branch.
- **Question 1:** answered yes; P3, table row 8 and step 8 record that 8.3's precondition is met.
- **Question 2:** answered yes; step 4 and stop 5 record a miss in the PR and let the first run go ahead.
- **Question 3:** answered yes; step 4 pastes the four-line block, with one test call per shell for each pair; P7 and its deviation line say so.
- **Question 4:** answered yes; P6 and W1's "When" record that W1 may follow the v0.4.2 tag's publish.
