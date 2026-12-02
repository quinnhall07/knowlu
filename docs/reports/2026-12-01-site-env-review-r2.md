PASS

# Re-review: `site.yml` on its own `site` environment (round 2 of 2, the last)

Spec/plan mode. Document: `docs/specs/2026-12-01-site-environment-design.md`, r2 (uncommitted, worktree
`v042-site-env`). Round 1: `docs/reports/2026-12-01-site-env-review.md`. Nothing is edited here. Round 1's report
is not overwritten, because a new round is a new file.

Checked against the code: `.github/workflows/site.yml` (all), `engine/tests/workflows.rs:170-200, 270-285, 600-862`,
`.github/workflows/release.yml:1-36, 250-312`, `scripts/release.ps1:170-200, 298-333`, `app/tauri.conf.json:14-30`,
`docs/reference/price-change.md:1-6, 33-45, 128-165, 185-197`, `docs/reference/app.md:278-315`,
`HANDOFF.md:94-116, 604-624`, `docs/notes/2026-11-09-security-tooling.md:14`, `README.md:73-76`, the pilot-privacy
amendment `:3-5, 170, 193`, and the pricing note `:735, 1299`. Every one of these citations is correct, and so are
the new ones: `release.ps1:174, 197-198, 301, 315, 319, 326-327, 330-331`, `release.yml:15-19, 262, 273-312, 310`, and
`workflows.rs:643, 658, 667-669, 701, 726, 802, 826-828, 855`.

## Round-1 findings

| ID | Closed? | Evidence |
|---|---|---|
| I1 | Closed | D5 now gives each new step a name needle (`same as live`, `mains tip`, `read back`) and the exact lines it asserts. N3 captures the status apart from the body and exits 1 when curl fails. Its three-way branch is pinned as lines, so a flipped `cmp` or a 5xx cannot pass. N5 has the main deploy's `if:`, a six-try loop, and `exit 1` as its last line. None of the three steps holds `cloudflare/wrangler-action@`, `gh release ` or `gh api`. *Whole* also gets exact lines. |
| M1 | Closed | I recounted. Ten `site_yml_*` pins exist (`:643-855`) and six are changed, because M5 adds the privacy pin. The four left are named with correct lines (`:643, 658, 701, 855`). |
| M2 | Closed | D3 cites `tauri.conf.json:16, 24-28` and `release.ps1:174, 301, 326-327, 330-331`, and says that refusing a release built with the updater off is intended. |
| M3 | Closed | The PUT sends `-F can_admins_bypass=false`, marked `unverified`. The read-back is the proof, and the PR cannot merge until it reads `false`. |
| M4 | Closed | D1 says nothing enforces the rule, the docs-keeper writes it into `price-change.md` step 5 and `app.md`, and question 3 asks for the deny rule. (Its wording overclaims a little: new finding R2-2.) |
| M5 | Closed | D4 decides it from the amendment (`:3-5, 170, 193`), and both files are at `v0.4.1` (`git ls-tree v0.4.1`). One line goes in the existing privacy step. `site/pilot-privacy.html` does not contain the substring `site/privacy.html`, so the `site_step` needle (`:692, 798`) stays unique. |
| M6 | Closed | Question 4 is now a separate later step, and the only one that touches `release`. The repository pair is deleted only after a tag's publish proves the `release` copy. 4(b) gives the cost of a reinstall (`app.md:282-283`) and the bridge-release option. |
| M7 | Closed | Files names `site.yml:10-22`, `:46-51` and `:119-120`, and lists all five additions. |
| M8 | Closed | D7 step 6 says why byte-identical `latest.json` and installers prove the updater's offer (`tauri.conf.json:26`, `release.ps1:316-319`), and that the PR says so. Step 1 deletes the scratch branch. |

Cross-document asks, this note's half: all three are applied. D4's last sentence and the Files bullet carry the
terms/material-change sentence. Files names the overlaps in `app.md` and `price-change.md`, and says the lane that
merges second rebases. Question 4(a) sets the `release` copy after the v0.4.2 tag's publish. The other halves are
not this document's and are not checked here: C1's T6 order, the README order between the guard lane and B2, and
the rejoin lane's T3.

## New in r2

No Critical or Important findings. Three Minor ones.

### R2-1. Minor: N3 and N5 do not say where the versioned installer's name comes from

- **Where:** D5, the *N3* bullet ("a loop over exactly `latest.json`, `Knowlu-setup.exe` and the versioned name
  *Whole* checked"), and *N5*.
- **Conflicts with:** `site.yml:129, 134`. The restore copies the installer to `site/releases/Knowlu-setup.exe`,
  and that file also matches `*-setup.exe`.
- **Consequence:** N3 and N5 are separate steps, so they cannot see the restore's `installers` array. Suppose an
  implementer finds the name again with `site/releases/*-setup.exe` and takes the first match. `Knowlu-setup.exe`
  sorts before `Knowlu_<v>_x64-setup.exe`, because `-` (0x2D) comes before `_` (0x5F). The loop then compares
  `Knowlu-setup.exe` twice and never compares the versioned installer, which is the one `latest.json`'s signature
  covers. The pin still passes, because it checks only the loop's shape. A versioned installer on knowlu.com that
  differs from the Release's would be overwritten, and the read-back would never check it.
- **Fix (for the plan):** fix the name's source. Both steps derive it from the manifest, which *Whole* has already
  proved names the restored installer:
  `versioned=$(basename "$(jq -r '.platforms["windows-x86_64"].url' site/releases/latest.json)")`. The loop is
  `for f in latest.json Knowlu-setup.exe "$versioned"; do`. Pin both lines exactly, in N3 and in N5.

### R2-2. Minor: question 3 says a deny rule "makes it hold"; it only narrows it

- **Where:** Questions, item 3 ("only a deny rule makes it hold"), and D1's *Reason*.
- **Consequence:** a Claude Code Bash deny rule matches the command's text. Calling the endpoint with
  `curl -H "Authorization: Bearer $(gh auth token)"`, or with a path built in a variable, does not match
  `gh api … pending_deployments`. Quinn would decide on a guarantee the rule does not give.
- **Fix:** write "a deny rule makes it harder; the written rule is what holds it". The recommendation stays yes.

### R2-3. Minor: question 4(a) deletes the old Cloudflare pair but never revokes the old token

- **Where:** Questions, item 4(a), "The repository pair is deleted only after that publish."
- **Consequence:** 4(a) exists because any branch workflow that names a repository secret can read it (D2's
  limit). Deleting the GitHub secret leaves the old token valid at Cloudflare. A copy read before the deletion
  could still deploy knowlu.com.
- **Fix:** add "and the old token is revoked in Cloudflare (My Profile → API Tokens) the same day; listing the
  tokens afterwards shows only the new one." This is still a later step outside this change.

Nothing else in the changed sections breaks a pin or a guard:
- N4's `origin/main` does not contain `refs/heads/main`.
- N5's step-level `if:` is not the job-level `    if:` that `:673` bans, and it is not a deploy (`:630-634`).
- *Whole*'s `site/releases/latest.json` is the one form of `releases/latest` that the narrowed ban allows.
- N1's "comments aside" covers the comments at `release.yml:149` and `site.yml:49`.
- No other workflow holds `id-token` or `environment:`.

## For Quinn

This is the last round. What is open goes to you as decisions, each with a recommendation. R2-1 to R2-3 are
one-line wording fixes the planner can make in the plan without another round.

1. **Who creates the `site` environment (question 1).** Recommended: the main session, on your word, with D6's
   calls, and the read-back pasted into the PR. Why: the read-back is the proof either way, and the session's
   copy is exact.
2. **The reviewer rule (question 2).** Recommended: yes. You are the one reviewer, self-review is allowed, the
   bypass is off, and `release` is unchanged. Why: the form's default publishes to knowlu.com, so a recorded
   click is the cheapest guard, and `release` is the signing credential's subject.
3. **A deny rule for `pending_deployments` (question 3).** Recommended: yes, as a narrowing, not a guarantee
   (R2-2). Why: it stops the plain path, and the written rule covers the rest.
4. **Cloudflare's pair scoped to environments (question 4(a)).** Recommended: yes, as a later step in the two
   stages the note gives, with the old token revoked at the end (R2-3). Why: it closes D2's limit for that token
   and leaves the v0.4.2 tag off the critical path.
5. **The updater key scoped to `release` (question 4(b)).** Recommended: not in v0.4.2. Make it its own Contract
   lane, with a bridge release signed by the old key, before the first pilot students install. Why: a new key
   strands every install that misses the bridge, and the installs to bridge are fewest now.

Not decisions, but live reads the controller must take before D6: whether `release` has a reviewer, whether the
Cloudflare secrets live in the repository or in `release`, and whether branch protection requires `test` (D1, D2).
D2's plan changes if the secrets are in `release` only.
