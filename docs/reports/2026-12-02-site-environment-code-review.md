PASS
Verdict: PASS_WITH_FIXES. Apply I1 and I2 (and M1, M2) and send them to the one re-review before the push.

# Review: site environment, Tasks 1 and 2 (branch `ci/site-environment`)

- **What I read:** `git diff origin/main...HEAD` in ``. The merge base is `27c9882c`; `origin/main` is `d3374b64`.
- **Commits:**
  - `7b27d6a8`: test only, `engine/tests/workflows.rs`, red.
  - `10a468e7`: workflow only, `.github/workflows/site.yml`, green.
- **Sources checked against:** `docs/plans/2026-12-02-site-environment-plan.md` (Tasks 1 and 2, "The exact lines", "Traps", Step 3) and `docs/specs/2026-12-01-site-environment-design.md` (D3 to D5).
- **Not done:** I ran no build and no tests, as the dispatch said. The gate output is the implementer's.

## What holds

- **Scope.** The diff touches two files: `site.yml` (+98/-13) and `workflows.rs` (+195/-5).
  - `release.yml` has no diff, and nothing touches its publish job, the `release` environment or the signing secret.
  - No file on the contract list, nothing under `engine/tests/fixtures/`, and no frozen reference is touched.
  - No `#[ignore]` is touched.
- **Merge.** `git merge-tree --write-tree origin/main HEAD` is clean. `origin/main` moved since the merge base by docs only (20 files under `docs/`).
- **Line endings.** Neither file has a CR, and `git diff --check` is clean.
- **SHA pins.** No `uses:` line was added. The two `cloudflare/wrangler-action@ebbaa158…` steps and `actions/checkout@3d3c42e5…` are unchanged, and `every_action_is_pinned_to_a_full_commit_sha` still covers every workflow.
- **Main only, through `site` only.**
  - The one job has `    environment: site` (`site.yml:58`), pinned as the code's only line holding `environment:`, so the mapping form fails too.
  - `environment: release` appears nowhere in site.yml.
  - The one-job pin is unchanged.
  - The first step still refuses any ref but `refs/heads/main`.
  - N4 (`site.yml:86-91`) adds main's tip, with the exact line from the plan and its own `exit 1`. It sits after the checkout and before the restore and both deploys, with no `${{` and no `refs/heads/main`.
- **Exact lines.** Each line from the plan is present verbatim and is the condition that decides:
  - *Whole* (`site.yml:156`, `:160`);
  - the pilot statement (`:136`);
  - N4 (`:88`);
  - N3: `:178-179`, `:181-183`, `:185`, `else`, and `is_html` with both prefixes, case-folded and with NULs stripped;
  - N5: `if: inputs.deploy_branch == 'main'`, `for attempt in 1 2 3 4 5 6; do`, `sleep 10`, `|| code=000`, the comparison not negated, and a last line of `exit 1`.
- **Strings no new step may hold.** N3, N4 and N5 hold none of `refs/heads/main`, `site/privacy.html`, `gh run list`, `--sort=v:refname`, `actions/checkout@`, `pages deploy`, `cloudflare/wrangler-action@`, `gh release `, `gh api`, `git describe`, `--latest` or `continue-on-error`. Only N3 holds `same as live`, only N4 `mains tip`, and only N5 `read back`.
- **N2.** It cannot pass on a file that names a signing secret:
  - `secrets.X` with X a signing name fails the name-set assertion.
  - `secrets['X']`, `toJSON(secrets)`, `secrets: inherit` and an upper-case `SECRETS.` each break the case-folded count.
  - `vars.` and `vars[` are refused.
  - All eight signing names are banned literally.
- **The narrowed `releases/latest` ban.** It walks `match_indices` and requires `.json` after every hit. The regex crate has no look-ahead, so this is the right shape (trap 1).
- **Deploys.** The deploy pin adds `pages publish` and `pages-action`.
- **Comments and shell.**
  - The comments follow trap 5: the guard list and the recovery note gain the five guards, the environment comment says `site`, main only, the required reviewer and never id-token, and the restore comment drops "when the Release carries one".
  - No line inside a `run: |` block starts with six spaces and `- `.
  - The new `run:` blocks have no `${{` (zizmor's template injection).
  - `attempt` is used in a log line.
  - The script uses `matched=$((matched + 1))`, not `((matched++))`, which would kill a `bash -e` step at 0.
- **Rules from CLAUDE.md.**
  - No person or account is named in the new lines; the comments say "the required reviewer".
  - Nothing a student sees changes until a run, and every new guard fails closed: a missing `jq`, a missing `origin/main`, an empty name, an unreadable knowlu.com or a non-HTML 200 with other bytes each stop the run.
- **Red, then green.** Reading `27c9882c`'s site.yml against the pins, the seven pins the builder names fail and the other four pass, which matches the builder's report and the plan's "What proves each task".

## Findings

### I1 (Important): the old privacy pin no longer holds the privacy.html branch's own exit

- **Where:** `engine/tests/workflows.rs:847`, guarding `site.yml:132-135`.
- **Invariant:** D4/C25. The privacy page changes only with a release. Also, no assertion may be weakened.
- **What is wrong:** before this diff, `assert!(s.contains("exit 1"))` was meaningful because the privacy.html branch held the step's only `exit 1`. The new pilot branch's `exit 1` (`:138`) now satisfies it on its own.
- **Failing input:** delete `exit 1` at `site.yml:134`. All 32 tests still pass. A run on a main whose `site/privacy.html` changed since the tag logs the difference and publishes the page anyway.
- **Fix:** keep the existing assertions and add `assert_branch_exits(s, cond);` after `:847`.

### I2 (Important): N5 passes on a read-back that checks one file

- **Where:** `engine/tests/workflows.rs:1036-1050`, guarding `site.yml:216-235`.
- **Invariant:** D5 and the plan: "a try passes only when, for all three files, … holds, and then `exit 0`".
- **What is wrong:** the pin orders the lines up to `exit 0` but never pins the `matched` gate.
- **Failing input:** put `exit 0` inside the `same` branch and drop the `matched` lines. N5 passes. On a live run, the step exits 0 as soon as latest.json matches, so a deploy missing an installer reads back green.
- **Fix:**
  - Extend `order` with `"matched=0"` (between `for attempt` and `SITE_THREE_FILES`), `"matched=$((matched + 1))"` (after `same`) and `if [ "$matched" = "3" ]; then` (before `"exit 0"`).
  - Assert that `site_branch(s, same)` holds no `exit`.
  - Assert that the `matched = 3` branch holds `exit 0`.
  - site.yml does not change.

### M1 (Minor): the restore pin has the same weakening as I1

- **Where:** `engine/tests/workflows.rs:824`, guarding `site.yml:152-155`.
- **What is wrong:** Whole's branches now supply both `installer` and `exit 1`, so the count branch's own exit is no longer pinned.
- **Failing input:** drop `site.yml:154`. With two `*-setup.exe` assets, where latest.json names the first, the run publishes both. Zero installers is still caught by Whole.
- **Fix:** add `assert_branch_exits(s, r#"if [ "${#installers[@]}" -ne 1 ]; then"#);` and keep `:824`.

### M2 (Minor): N1 misses the mapping form of `environment`

- **Where:** `engine/tests/workflows.rs:917-931`.
- **What is wrong:** N1 looks for the literal `environment: release`, so either mapping form gets past it in any workflow other than site.yml.
- **Failing input:** add a ci.yml job with `environment:` followed by `name: release`. N1 passes. Only the `release` environment's tag-only branch rule holds it back.
- **Fix:** in N1, for workflows other than release.yml and site.yml, assert that no code line starts with `environment:` (none does today).

## Observations, not findings

- **Step rename.** The privacy step is renamed "privacy pages unchanged since the release". This is outside the exact lines and harmless; the old name is cited only in the historical `docs/reports/2026-11-27-v041-t06b-rereview-1.md:123`.
- **No curl timeout.** The pinned curl line has no `--max-time`, so a hung connection can stretch "about a minute" up to the job's `timeout-minutes: 15`, which still fails closed. Changing it would change an exact line, so it would go through the planner.
- **Early `exit 0`.** An `exit 0` inserted before a guard's check would get past N3, and past every older guard pin as well. The plan accepts this ("the rest of each step is the implementer's"), so I recorded it here and did not raise it as a finding.
- **Commit trailers.** Both commits end `Co-Authored-By: Claude Opus 5.5`, which matches this session's attribution.

## Next

1. Send I1, I2, M1 and M2 back to the same implementer. All four are additions to `engine/tests/workflows.rs` only, and site.yml stays as it is.
2. Run the one re-review.
3. The main session files this report unchanged in `docs/reports/` and asks Quinn for the push.
