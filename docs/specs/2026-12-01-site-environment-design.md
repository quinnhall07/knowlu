# `site.yml` on its own `site` environment

**Status, 2026-12-02:** Quinn answered questions 1 to 4, each as recommended (the answers are under each question); the plan is `docs/plans/2026-12-02-site-environment-plan.md`.

**Status:** 2026-12-01. Round 1: `docs/reports/2026-12-01-site-env-review.md`; re-review:
`docs/reports/2026-12-01-site-env-review-r2.md`, verdict PASS (R2-2 and R2-3 are in questions 3 and 4(a); R2-1's
fix is for the plan). Open items applied as worded after the re-review; not reviewed again.

Contract: it publishes the privacy page and the updater's files. 2026-12-01, r2 (answers review r1,
`docs/reports/2026-12-01-site-env-review.md`), for Quinn. Item (d) of "First in v0.4.2" (`HANDOFF.md:107-114`; no
roadmap ID). After its review, a short plan with a fidelity ledger.

**Ruled (Quinn, 2026-12-01, `HANDOFF.md:101-102`):** `site.yml` gets its own `site` environment admitting only
`main`; `release` stays tag-only, because it is what the signing credential trusts. Today the job declares
`environment: release` (`.github/workflows/site.yml:48`), so GitHub rejects every run from `main` before its first
step (`HANDOFF.md:96-99`). The ruling replaces one clause the pricing note's §8 item 14 had Quinn answer on
2026-11-21, that `site.yml` "is gated by the same `release` environment"
(`docs/specs/2026-11-19-v041-pricing-design.md:1299`); the rest of that answer stands. This note settles what the ruling left open.

## Decisions

**D1. Rules.** `site` admits one ref, the branch `main` (no tag), and requires one reviewer, Quinn: "Prevent
self-review" off, administrators' bypass off, no wait timer.
- *Reason.* Every live step is on Quinn's word (`docs/reference/price-change.md:4-5`); the rule makes that word a
  click GitHub records, on a form that publishes to knowlu.com if its default is left alone (`site.yml:35`). Cost:
  a preview run waits for the same click. Self-review stays allowed because the main session's `gh` is signed in
  as Quinn; for the same reason, the approval is always Quinn's click in the browser, never an agent's API call.
  Nothing in GitHub enforces that last part: a session signed in as Quinn could call
  `POST …/actions/runs/{id}/pending_deployments` and GitHub would record Quinn's approval. So the rule is written
  where it is read, `price-change.md`'s step 5 and `app.md`'s `site.yml` paragraph ("the `site` approval is Quinn's
  own click in the browser; no session calls `pending_deployments`"), and question 3 asks Quinn to deny the call.
- *The same rule as `release`?* Its tag-only branch rule is on record since 2026-11-09
  (`docs/notes/2026-11-09-security-tooling.md:14`) and refused the first run (`HANDOFF.md:96-98`). Whether it has a
  reviewer could not be read from here (`unverified`; check:
  `gh api "repos/{owner}/{repo}/environments/release" --jq .protection_rules`); the repository's text left its
  reviewer for "later" (`release.yml:32-33`). Recommended: `site` gets the reviewer whatever `release` has, and
  `release` is left alone. A release starts with a pushed tag, which nobody sends by leaving a default in place.

**D2. Secrets: `site` holds none, and nothing moves.** `site.yml` reads `CLOUDFLARE_API_TOKEN` and
`CLOUDFLARE_ACCOUNT_ID` (`site.yml:141-142, 148-149`), the run's own `github.token` (`:80, 103, 124`) and no variable.
- *Reason.* Both were set as repository secrets (`HANDOFF.md:621-622`), so the job finds them under `site`, and
  `release.yml`'s publish job, which reads the same two (`release.yml:296-297`), is untouched. `unverified` as a
  live setting: compare `gh secret list` with `gh secret list --env release`. If they live in `release` only,
  `site` gets its own pair from a new Cloudflare token, because a stored secret cannot be read back.
- *The updater's key* is a repository secret too (`HANDOFF.md:618, 622`; `release.yml:3-4`), and GitHub hands a
  repository secret to any job whose file names it, in any environment. So "the site job cannot read the key" is
  kept by the file, not by GitHub: pin N2 fails CI's `test` job, which branch protection requires
  (`engine/tests/workflows.rs:279-281`; live setting `unverified`: `gh api "repos/{owner}/{repo}/branches/main/protection"`),
  and only `main`'s copy runs in `site` (D1). The job has no `id-token` (`site.yml:52`), and a token minted under
  `site` would not carry the subject the signing credential accepts (`release.yml:145-157`).
- *The signing path's names*, none of which `site.yml` may hold (N2): the three `AZURE_*` secrets,
  `TAURI_SIGNING_PRIVATE_KEY` and its `_PASSWORD`, and the variables `TS_ENDPOINT`, `TS_ACCOUNT`, `TS_PROFILE` and
  `RELEASE_AUTHENTICODE` (`release.yml:161-163, 169, 177-179`).
- *The limit.* A workflow file on any branch that names a repository secret can read it, before this change and
  after it. No environment rule closes that. Question 4 does. The security note's row "a branch workflow naming
  `environment: release` gets no secrets" (`docs/notes/2026-11-09-security-tooling.md:14`) is true of that
  environment's own secrets only; a branch copy that drops the line still gets the repository ones. docs-keeper
  corrects the row (Files).

**D3. `releases/` stays whole.** The app asks `knowlu.com/releases/latest.json` (`app/tauri.conf.json:26`), which
names the versioned installer there and carries the signature of exactly its bytes (`scripts/release.ps1:316-319`).
knowlu.com serves no `.sig` file: the `.sig` is a Release asset only (`release.yml:254, 309`). Git holds none of
the three (`site/releases/` holds `.gitkeep`). The run keeps today's restore: the latest Release's installer and
`latest.json` into `site/releases/`, exactly one installer, copied to `Knowlu-setup.exe` (`site.yml:121-135`).
Two checks are added before any deploy. Neither can be skipped, and both run for either choice, so the preview
run proves them:
- *Whole.* `latest.json` must be there (today nothing checks, `site.yml:127-133`), and the installer its `url`
  names is the one restored. This tightens D15's "when the Release carries one" (the pricing note, `:719-721`).
  Every release so far carries one because the config turns the updater on (`app/tauri.conf.json:16, 24-28`) and
  `release.ps1` writes `latest.json` exactly then (`scripts/release.ps1:174, 301, 326-327`). A release built with
  the updater off writes none (`:197-198, 330-331`; `release.yml:310`), and `site.yml` then refuses every run until
  a later release carries one. That is intended: knowlu.com without `latest.json` strands every installed copy.
  The comment at `site.yml:119-120` ("when the Release carries one") changes with it.
- *Same as live.* For each of the three files: what knowlu.com serves now, against what the run is about to
  publish. Same bytes: go on. Not there: go on, and the log says it is being restored (the recovery case,
  `site.yml:20-22`). Different, any other answer, or knowlu.com cannot be read: stop (D5 gives the exact lines).
  "Not there" is a 404, or a 200 whose body is HTML: `site/` has no `404.html`, and Pages then answers a missing
  path with the homepage, which begins `<!doctype html>` (`site/index.html:1`; Cloudflare's
  single-page fallback, `unverified` here; D7 step 4 requests a missing path on the preview to settle it).
- *Reason.* The Release is the lasting copy (`docs/specs/2026-11-19-v041-pricing-design.md:743-744`). Between
  releases the live files equal it, so a difference is a hand deploy, an edited Release or a release this run does
  not know. A person looks at that, and fixes it by the hand restore; a run does not overwrite it.

**D4. C25: refuse, as built.** The run fails when `site/privacy.html` differs from the latest Release's tag
(`site.yml:111-118`). C25 allows either refusing or leaving the page alone
(`docs/specs/2026-11-17-legal-pages-rewrite.md:855`); this run never skips the page or publishes the tag's copy
around it. *Reason:* the privacy version is compiled into the app and must equal the page's date (`:193-198`), and a
green run that left a page behind would read as published. **`site/pilot-privacy.html` is refused the same way**,
in the same step: the pilot-privacy amendment, which records Quinn's rulings of 2026-11-21 and wins over the
rewrite, extends C25 to it (`docs/specs/2026-11-21-legal-pages-amendment-pilot-privacy.md:3-5, 170, 193`). The
pricing note's narrowing (`:735`) is about terms ("a payer's terms version no longer comes from the build") and
does not name that page, so the two texts agree. Both files are at the v0.4.1 tag (`site/` is unchanged since it,
D7 step 2), so the first run passes. Cost: while a privacy or pilot-statement change is merged and its release is
not out (v0.4.2's B2, `docs/plans/2026-11-21-v04x-to-v050-roadmap.md:1198`), no terms change publishes without a
tag, as the runbook already says for the privacy page (`docs/reference/price-change.md:40-43`). Otherwise price
changes and smaller terms changes still publish without a tag (the pricing note, `:735, 1288-1300`); a material
change publishes only with its tag (C1's D6, `docs/specs/2026-12-01-v042-terms-reacceptance-design.md`, if Quinn
takes its question 3).

**D5. Pins** in `engine/tests/workflows.rs`, written first. They read the file's text; no test leaves the machine.

| Pin | Holds |
|---|---|
| Changed: `site_yml_has_a_concurrency_group_and_the_release_environment` (`:751-770`), renamed `…_and_its_own_environment` | In place of `:768-769`: the code has one `environment:` line, the job's `    environment: site`, and `environment: release` nowhere |
| Changed: `site_yml_permissions_are_exactly_read_only` (`:739-748`) | Same assertions; the message at `:747` gives D2's reason |
| Changed: `site_yml_restores_the_release_files_first` (`:773-792`) | Adds D3's *Whole*, two exact lines below |
| Changed: `site_yml_refuses_a_changed_privacy_page` (`:795-808`) | D4: its assertions stay; adds one exact line below, in the same step (still found by `site/privacy.html`, `:798`) |
| Changed: `site_yml_reads_one_tag` (`:678-698`) | Its ban on the string `releases/latest` (`:686`) would refuse the updater file's own path, `releases/latest.json`. Narrowed to refuse it only where `.json` does not follow |
| Changed: `site_yml_deploys_as_the_release_does` (`:810-852`) | Adds no `pages publish` and no `pages-action`, the gap the T10 re-review left open (`docs/reports/2026-11-21-v041-t10-review.md:124`) |
| New N1: `the_release_environment_is_release_ymls_alone` | Over `all_workflows()` (`:13`), comments aside: only `release.yml` has `environment: release` or `id-token`, and only `site.yml` has `environment: site`. Its own two (`:190`) and build-only token (`:178`) stay pinned as they are |
| New N2: `site_yml_names_two_secrets_and_no_variable` | The `secrets.` names are exactly the two Cloudflare ones; the word `secrets` appears nowhere else (no `toJSON(secrets)`, no `inherit`); no `vars.`; none of D2's signing names |
| New N3: `site_yml_refuses_to_change_the_updaters_files` | D3's *Same as live*: the step found by `name: same as live`, after the restore and before every deploy, `assert_unconditional` (`:637`); its exact lines below |
| New N4: `site_yml_publishes_mains_tip` | D8c: the step found by `name: mains tip`, unconditional, after the checkout and before the restore and every deploy; its exact lines below |
| New N5: `site_yml_reads_back_what_it_published` | D8e: the step found by `name: read back`, the file's last step, no `continue-on-error`; its exact lines below |

The exact lines each pin asserts (trimmed, as `:726` and `:802` compare them; a flipped comparison passes a
presence check, so the condition itself is pinned). The steps are the implementer's; these lines are fixed.
- *Whole*, in the restore step, each branch with its own `exit 1` (checked as `:667-669` checks the ref branch):
  `if [ ! -s site/releases/latest.json ]; then` and
  `if [ "$(jq -r '.platforms["windows-x86_64"].url' site/releases/latest.json)" != "https://knowlu.com/releases/$(basename "${installers[0]}")" ]; then`
  (the key and URL form are `release.ps1:315, 319`; `jq` on the runner image is `unverified`, and a missing `jq`
  makes the comparison differ, so the step fails rather than passes).
- *Pilot statement*, in the privacy step, its branch with its own `exit 1`:
  `if ! git diff --quiet "$TAG" HEAD -- site/pilot-privacy.html; then`
- *N4*: `if [ "$(git rev-parse origin/main)" != "$GITHUB_SHA" ]; then`, its branch holding `exit 1`. The step holds
  neither `refs/heads/main` nor `${{`. That the full-history checkout creates `origin/main` is `unverified`; a
  missing ref makes the comparison differ, so the step fails closed.
- *N3*: a loop over exactly `latest.json`, `Knowlu-setup.exe` and the versioned name *Whole* checked; then, in
  this order:
  `code=$(curl -sS -o "$live" -w '%{http_code}' "https://knowlu.com/releases/$f") || exit 1` (the status apart
  from the body; any curl failure stops the run, and `-S` logs which URL);
  `if [ "$code" = "404" ] || { [ "$code" = "200" ] && is_html "$live"; }; then`, a log line and no `exit`;
  `elif [ "$code" = "200" ] && cmp -s "$live" "site/releases/$f"; then`, no `exit`;
  `else`, holding `exit 1` (another status, or different bytes). `is_html` is defined in the step: the body's
  first bytes, in any case, are `<!doctype html` or `<html`.
- *N5*: one `if:` line, exactly the main deploy's, `if: inputs.deploy_branch == 'main'`; the bounded loop
  `for attempt in 1 2 3 4 5 6; do` with `sleep 10` (about a minute); the fetch above with `|| code=000` in place
  of `|| exit 1` (a failed read is a miss and is tried again); a try passes only when, for all three files,
  `[ "$code" = "200" ] && cmp -s "$live" "site/releases/$f"` holds, and then `exit 0`; the step's last code line
  is `exit 1`.

There are ten `site_yml_*` pins; the table changes six. The other four stay as they are
(`is_started_by_hand_only`, `runs_from_main_only`, `refuses_a_newer_tag_or_a_running_release`,
`never_runs_self_hosted`; `:643, 658, 701, 855`), as does the SHA pin (`:47`), and all of them bind the new steps:
each guard is found as the one step holding its string (`:623-627`), so no new step may contain
`refs/heads/main`, `site/privacy.html`, `gh run list`, `--sort=v:refname`, `actions/checkout@`, `pages deploy`
(`:828`), `cloudflare/wrangler-action@` (every step holding it counts as a deploy, `:630-634`, and there are two,
`:826-827`) or a third `gh release ` call (`:681`), and `gh api` is refused (`:686`). N3, N4 and N5 are written to
need none of them, and their names keep them apart, since N3 and N5 fetch the same URLs.

**D6. The settings, before the PR merges.** GitHub creates a missing environment on first use (`release.yml:32`),
with no rules, so the order is: environment, read-back, merge, run. `release` is not touched.
- *Clicks.* Settings → Environments → New environment → `site`. Deployment branches and tags: "Selected branches and
  tags", one rule, branch `main`. Required reviewers: Quinn, "Prevent self-review" unticked. "Allow administrators
  to bypass configured protection rules" unticked. No secret, no variable.
- *Or `gh`* (`{owner}/{repo}` is `gh`'s own placeholder). The PUT sends `can_admins_bypass=false`, because a new
  environment starts with the bypass on; that the endpoint takes the field is `unverified`. The read-back on the
  last line is the proof: the reviewer, one policy named `main`, and `can_admins_bypass: false`. Until it reads
  `false`, untick the bypass in the browser and read back again; the PR does not merge before it does.

```
gh api -X PUT "repos/{owner}/{repo}/environments/site" -F "deployment_branch_policy[protected_branches]=false" -F "deployment_branch_policy[custom_branch_policies]=true" -F "reviewers[][type]=User" -F "reviewers[][id]=$(gh api user --jq .id)" -F prevent_self_review=false -F can_admins_bypass=false
gh api -X POST "repos/{owner}/{repo}/environments/site/deployment-branch-policies" -f name=main -f type=branch
gh api "repos/{owner}/{repo}/environments/site"; gh api "repos/{owner}/{repo}/environments/site/deployment-branch-policies"
```

**D7. The first run** (the v0.4.1 plan's step 14, `docs/plans/2026-11-19-v041-pricing-plan.md:1061-1070`), by the
main session, each live step on Quinn's word. A working run changes nothing a student sees; the PR says what was
run and read, and step 6 is its proof for the journey it touches (download and update check).
1. Prove the rule: `gh workflow run site.yml --ref <a scratch branch cut from main>` is rejected before its first
   step. Safe if the rule were missing: the file's own step refuses any ref but `main` (`site.yml:57-65`). Then
   delete the scratch branch (`git push origin --delete <branch>`).
2. `git diff v0.4.1 main -- site/` prints nothing, so the run publishes what the tag did. No v0.4.2 change to
   `site/` merges before this: the FAQ line (C28) and the privacy bump (B2) both touch it (the roadmap,
   `:1196, 1198`).
3. Record the before: Cloudflare's current production deployment, and from knowlu.com each page's text,
   `latest.json` and the SHA-256 of both installers, which must equal the v0.4.1 Release's assets (if not, D3's
   *Same as live* would refuse every run: stop and ask Quinn).
4. `gh workflow run site.yml --ref main -f deploy_branch=preview`; Quinn approves. Read the preview's pages,
   installers and `latest.json` against `site/` and the v0.4.1 Release's assets, and request one path that does
   not exist (D3's *not there*). knowlu.com must be unchanged (`unverified` that `--branch preview` makes only a
   preview: the T10 review, `:90`).
5. The same with `deploy_branch=main`; Quinn approves.
6. Compare after with before. Pages **as text, not hashes**: Cloudflare adds two scripts to live HTML (the
   controller's brief for this note; `unverified` here, step 3's capture shows which). `latest.json` and both
   installers byte for byte; `latest.json` still says 0.4.1. Byte-identical files are the proof that the download
   and the updater's offer are unchanged: the app reads only `latest.json` and the installer it names
   (`app/tauri.conf.json:26`, `scripts/release.ps1:316-319`). That stands in for step 14.3's "the updater still
   offers 0.4.1" (the plan, `:1065-1066`), and the PR says so for the student journey it touches.
7. *Rollback* if anything is missing or changed: in Cloudflare, roll back to step 3's deployment (`unverified` that
   a direct-upload project offers it; look during step 4). Failing that, the hand restore
   (`docs/reference/price-change.md:188-195`). Never a re-run of the tag's `publish` job (`release.yml:273-312`;
   its artifact is kept 7 days, `:262`). `site.yml` is not used again until fixed.

**D8. Failure modes.**
- a. *A fork.* `workflow_dispatch` is the only trigger (pinned, `:643-655`) and needs write access here. A fork's
  copy runs in the fork, with none of this repository's secrets or environments.
- b. *A ref that is not `main`.* GitHub rejects the job at the environment; the in-file check (`site.yml:57-65`)
  stays as the second line. A branch whose copy drops the `environment:` line is stopped by neither: D2's limit.
- c. *A run that waited, or an old run re-run.* A run keeps the commit `main` had when it was started. Approval can
  come days later, and "Re-run" reuses the old commit. New guard (N4): the run stops unless its commit is `main`'s
  tip when the job starts. Guards run after approval, so they see a release that went by. A waiting run also holds
  the queue (`site.yml:39-41`), so cancel one that will not be approved.
- d. *A release at the same time.* Kept: no newer tag, no unfinished `release.yml` run, its own queue
  (`site.yml:91-110`). A tag pushed after those checks is not seen. The release's deploy lands later and wins (the
  T10 review, `:60`), because this job stops at 15 minutes (`site.yml:45`) and a release builds for longer
  (`unverified`; check the v0.4.1 run's `build` time in `gh run list --workflow release.yml`). The docs gain: no
  tag while a site run is open.
- e. *A half-finished deploy.* A failed upload fails the step and leaves the old deployment live (`unverified`: that
  Pages switches a deployment whole). New (N5): after the `main` deploy, the run reads the three files back from
  knowlu.com, retrying for up to a minute, and fails on a difference. A red read-back means a person reads
  knowlu.com; D7's rollback only if the live site is worse than before the run.
- f. *The repository goes private* (Quinn's open decision, `HANDOFF.md:606`): GitHub's plan pages say environment
  rules there need a paid plan (`unverified` here), so that decision re-checks both environments first, `release`
  above all, since the signing credential trusts its name.

## Files, and what must not break

- `engine/tests/workflows.rs` (red first) and `.github/workflows/site.yml` (green, its comments included: the
  ordered guard list and recovery note at `:10-22` gain main's tip, *Whole*, the pilot statement, same as live and
  read back; `:46-51` the environment; `:119-120` *Whole*): one `implementer`, as T10 was (the pricing plan,
  `:242, 250-251`), on Opus 5.5 at medium. The pins hold exact lines of the workflow, so one author keeps the two
  in step. A test file and a workflow, neither on the contract list (`CLAUDE.md:136-138`); `contract-reviewer`
  (Opus 5.5 at xhigh) reads both diffs, by T10's and C25's precedent (the legal spec, `:855`), because the file
  publishes the privacy page and the updater's files.
- `docs/reference/app.md:302-313` (with D1's approval rule), `docs/reference/price-change.md` (`:35-43` step 0,
  the pilot statement and D4's last sentence, its material-change clause only once Quinn has taken C1's question
  3; `:131-134` step 5, with D1's approval rule; `:143-146` the guards; `:161-162`; `:188-195` the hand restore,
  which compares both pages), `README.md:73-76` (its "Not yet"), `docs/notes/2026-11-09-security-tooling.md:14`
  (D2's limit), `HANDOFF.md:96-102`, the pricing note's marker (`:717-718`) and the plan's step 14 record
  (`:1072-1077`): `docs-keeper` (Sonnet 5.5 at high), after D7 and before B2 merges; `reviewer` (Opus 5.5 at high)
  reads it.
  Other v0.4.2 lanes edit two of these files. C1's T6 edits `price-change.md` step 2 and `app.md:232-265`
  (`docs/specs/2026-12-01-v042-terms-reacceptance-design.md`, its task table); it starts after these docs and
  rebases on them. B2's T6 edits `app.md:232-234` (`docs/specs/2026-12-01-v042-privacy-bump-b2-design.md`, "The
  tasks") and the rejoin lane's T3 `app.md`'s three commands
  (`docs/specs/2026-12-01-rejoin-after-membership-ends-design.md`, "T3, the documents"); for `app.md`, whichever
  lane merges second rebases on the first.
- The `site` environment is a setting (question 1). The main session starts every run and holds every session.

Nothing on the contract list changes. `release.yml` is not edited, and the `release` environment's settings are not
touched (question 4, which would touch them, is a separate later step). `zizmor` and `actionlint`
(`security.yml:21-49`) pass on the edited file. The workflow names no person or account; the reviewer is a
setting. Order: Quinn's answers, pins (red), `site.yml` (green), review, D6, merge, D7, docs (before B2 merges).

## Review r1: what was done

- **I1** applied: D5 gives N3, N4 and N5 a step-name needle each and the exact lines each pin asserts (status apart
  from the body, curl failure exits 1, the three-way branch, the bounded read-back); none holds
  `cloudflare/wrangler-action@`, `gh release ` or `gh api`. *Whole* got its exact lines too, by the same reasoning.
- **M1** applied, then recounted: ten `site_yml_*` pins, now six changed (M5 adds the privacy pin), so four are
  left, named with their lines.
- **M2** applied: D3 cites `tauri.conf.json:16, 24-28` and `release.ps1:174, 301, 326-327`, and says a release
  with the updater off makes `site.yml` refuse, on purpose.
- **M3** applied: the PUT sends `can_admins_bypass=false` (`unverified` that it is taken); the read-back is the
  proof, with the browser untick until it reads `false`.
- **M4** applied: D1 says nothing enforces the rule; the docs-keeper writes it into `price-change.md` step 5 and
  `app.md`; question 3 asks Quinn for the deny rule.
- **M5** applied: D4 decides it from the amendment, and question 3 (pilot privacy) is dropped. One line is added in
  the existing privacy step, so the old exact line and its needle stay. (A separate step would also have kept the
  needle unique, since `site/pilot-privacy.html` does not contain `site/privacy.html`; one step is simpler.)
- **M6** applied: question 4 is now a separate later step that alone touches `release`, the repository pair goes
  only after a tag proves the `release` copy, and 4(b) gives the reinstall cost and the bridge release.
- **M7** applied: Files names `site.yml:10-22` and `:119-120` beside `:46-51`.
- **M8** applied: D7 step 6 says why byte-identical files prove the updater's offer and that the PR says so; step 1
  deletes the scratch branch.
- **Fact-check, wrong 1** (six pins): applied with M1.
- **Fact-check, wrong 2** (`latest.json` rests on a comment): applied with M2.
- **Fact-check, wrong 3** (`release.yml:262`): applied; D7 cites the publish job at `:273-312`, and `:262` only for
  the 7-day artifact.
- **Fact-check, missing 1** (`wrangler-action@`): applied in D5's list of strings no new step may hold, with I1.
- **Fact-check, missing 2** (question 3 changes a pin): applied; `site_yml_refuses_a_changed_privacy_page` is a
  Changed row. The existing exact line is kept and a second line added, so it does not break.
- **Fact-check, missing 3** (other docs): applied; `README.md:73-76` and the security note's row
  (`docs/notes/2026-11-09-security-tooling.md:14`) join docs-keeper's list, D2 reconciles the row, and D1 cites it
  as the record of `release`'s tag rule.

### Cross-document read

- **Terms without a tag** (with C1) applied: D4's last sentence keeps price changes and smaller terms changes on
  `site.yml` and names C1's D6 for a material change, if Quinn takes C1's question 3; Files gives docs-keeper the
  same sentence for `price-change.md` step 0, puts the docs after D7 and before B2 merges, and says C1's T6
  starts after them and rebases. C1's T6 order is C1's to write.
- **Shared `app.md`** (with B2, C1 and the rejoin lane) applied: Files names B2's T6 (`:232-234`), C1's T6
  (`:232-265`) and the rejoin lane's T3 (its three commands); whichever lane merges second rebases on the first.
- **The `release` copy of the Cloudflare token** (with B2) applied: question 4(a) sets the `release` copy after
  the v0.4.2 tag's publish, so the next tag proves it and B2's tag, page, billing functions and Google submission
  never wait on a new token; the repository pair goes only after that publish.

## Questions that are Quinn's

Everything you decide for this note, each with one recommendation and its reason. No sibling note cites these
numbers; question 4 keeps its parts (a) and (b), because this note and both reviews cite them that way.

1. **Who creates the `site` environment?** Recommended: the main session, on your word, with D6's calls, and the
   read-back pasted into the PR. Reason: the read-back is the proof either way, and the session's copy is exact.
   Your own clicks (D6's list) do the same in about two minutes.
   - Quinn, 2026-12-02: the main session creates the `site` environment, on Quinn's word (now given), with D6's calls, and the read-back is pasted into the PR.
2. **The reviewer rule (D1).** Recommended: yes, you as the one reviewer, self-review allowed, administrators'
   bypass off, `release` unchanged. Reason: the form's default publishes to knowlu.com, so a recorded click is the
   cheapest guard, and `release` is the signing credential's subject.
   - Quinn, 2026-12-02: yes. Quinn is the one reviewer on `site`, self-review allowed, administrators' bypass off, `release` unchanged.
3. **Deny the approval call to every session (D1)?** With self-review allowed and `gh` signed in as you, a session
   could approve its own `site` run through `pending_deployments`, and GitHub would record it as yours. The docs
   will say no session does that. A deny rule makes it harder; the written rule is what holds it: the rule matches
   the command's text, so a call built another way (`curl` carrying `gh auth token`, or a path held in a variable)
   does not match it. Recommended: yes, add a deny rule for `gh api` calls naming `pending_deployments` to the
   Claude Code settings, as a narrowing, not a guarantee. Reason: it stops the plain path, and the written rule
   covers the rest. That edit is yours: no agent changes its own permissions.
   - Quinn, 2026-12-02: yes. A deny rule for `gh api` calls naming `pending_deployments` goes into the Claude Code settings; the edit is Quinn's own, and the plan gives the exact line to paste and where.
4. **Scope the stored secrets to environments?** Both parts are separate later steps, outside this change.
   - (a) **Cloudflare's pair.** Recommended: yes, in the two stages below, with the old token revoked at the end.
     Reason: it closes D2's limit for that token and leaves the v0.4.2 tag off the critical path. After this
     change merges and before the v0.4.2 tag: a new token saved in `site` (an environment's secret wins over the
     repository's of the same name), which a preview run proves. After the v0.4.2 tag's publish: the same token
     saved in `release`, which the next tag's publish proves. A wrong one then costs a publish-only re-run
     (`release.yml:15-19`) on that tag, not on v0.4.2's, whose page the billing functions and Google's submission
     wait on (`docs/specs/2026-12-01-v042-privacy-bump-b2-design.md`, D12's "Decision: the order" and "The tasks"
     Order steps 11-14). The repository pair is deleted only after that publish, and the old token is revoked in
     Cloudflare (My Profile → API Tokens) the same day; listing the tokens afterwards shows only the new one. This
     is the one step that touches `release`'s settings. Until the repository pair is gone, a branch whose copy
     drops the `environment:` line still gets the token (D8b).
     - Quinn, 2026-12-02: yes, in the two stages above, the old token revoked at the end; a later step outside this change.
   - (b) **The updater's key.** Recommended: not in v0.4.2; its own Contract lane, with a bridge release signed by
     the old key, before the first pilot students install. Reason: a new key strands every install that misses
     the bridge, and the installs to bridge are fewest now. The key cannot be read back out of GitHub, and the
     secret is its only copy (`docs/reference/app.md:280-283`), so scoping it to `release` means a new key, and a
     new key means every installed app needs one reinstall by hand (`:282-283`): the v0.4.0 and v0.4.1 installs
     already on friends' machines included. A bridge release signed with the old key that carries the new public
     key avoids that for every install that takes it first.
     - Quinn, 2026-12-02: not in v0.4.2. Its own Contract lane, with a bridge release before the first pilot students install.
