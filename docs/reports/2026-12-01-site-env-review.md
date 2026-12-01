FAIL

Dispatch verdict: **PASS WITH FIXES.** Round 1 of 2, spec/plan mode. Every finding below closes with a change to the
wording or with a decision the note can take itself. Nothing needs a redesign, and no fix touches a contract-list file.

Document: `docs/specs/2026-12-01-site-environment-design.md` (uncommitted, branch `docs/v042-site-environment`, cut
from `d550ea45`). I checked it against the brief, CLAUDE.md, `HANDOFF.md:94-114`, the pricing note (D15 and §8 item
14), the v0.4.1 plan (T10 and step 14), the legal rewrite (C25), the pilot-privacy amendment, and the code: `site.yml`,
`release.yml`, `scripts/release.ps1`, `app/tauri.conf.json`, `engine/tests/workflows.rs:600-862`.

## What holds

- **Size and roles.** The size is right (Contract). Nothing on the contract list changes (`CLAUDE.md:136-138`;
  `workflows.rs` is not among the oracle, sync or entitlement tests). Every named agent has the model and effort the
  table gives it: implementer Opus high, contract-reviewer Opus xhigh, docs-keeper Sonnet medium, reviewer Opus high.
- **Single-user assumptions.** There are none in the workflow. The gh calls use `{owner}/{repo}` and `gh api user`,
  and the reviewer is a setting, not a name in the file.
- **Frozen references.** Untouched.
- **Citations checked and correct:** `site.yml:35, 39-41, 45, 48, 52, 57-65, 80/103/124, 91-110, 111-118, 121-135,
  141-149`; `release.yml:32-34, 145-157, 161-179, 254, 262, 281, 296-298, 309-310`; `release.ps1:297, 316-319`;
  `tauri.conf.json:26`; `workflows.rs:13, 47, 178, 190, 279-281, 623-627, 637, 678-698, 739-770, 773-792, 810-852`;
  `HANDOFF.md:96-102, 107-114, 606, 618, 621-622`; pricing note `:717-721, 735, 743-744, 1288-1300`; legal rewrite
  `:193-198, 855`; roadmap `:1196, 1198`; the v0.4.1 plan `:242, 250-251, 1061-1077`; the T10 review `:60, 90, 124`.
- **D5's catch on `site_yml_reads_one_tag` is real.** The ban on `releases/latest` (`workflows.rs:686`) would refuse
  the URL `knowlu.com/releases/latest.json` that N3 and N5 must fetch.
- **D3 corrects the memory, with the code to back it.** knowlu.com serves no `.sig` (`release.yml:254`, `release.ps1:293-327`).
- **D7 step 2 holds today.** `git diff v0.4.1 d550ea45 -- site/` is empty.
- **D8c's N4 works as described.** checkout at `fetch-depth: 0` fetches every branch, which creates `origin/main`, at
  job start, and job start comes after approval. The `unverified` mark is fair.

## Findings

### I1. Important: N3, N4 and N5 are not written out, and as worded they would pass with the guard inverted

- **Where:** D5, the table rows N3, N4 and N5. Also D3's *Same as live* and D8c and D8e.
- **Problem:** the brief asks for the pins "written out". The changed rows meet that. The three new guards, which do
  the real work, are only described: "exits 1 on 'different' and on 'cannot be read'". Every guard pinned today is
  pinned by its exact condition line, because a flipped comparison passes a presence check:
  `workflows.rs:724-727` (`if [ "$newest" != "$TAG" ]; then`, `if [ "$open" != "0" ]; then`) and `:801-802`. A
  three-way guard has more room to be wrong than those do.
- **Failure scenario:** the implementer writes N3 with `curl -s` and `cmp`, and the pin checks for `exit 1` and order
  only. Then a 5xx, a DNS failure or a Cloudflare challenge page becomes a body that is "not there" or HTML. The run
  goes on and overwrites a live `latest.json` that differs, which is the very case D3 says a person must look at. Or a
  flipped `cmp` test refuses every good run, and the next price change stops at step 5 of the runbook. The pin is
  green in both cases.
- **The same table has a second gap.** N3 and N5 both fetch the same three knowlu.com URLs. `site_step`
  (`workflows.rs:623-627`) finds a step by a string held by exactly one step, so neither new pin can be found by a URL.
- **Fix:** in D5, give each new pin its unique needle (a step name), and the exact lines it asserts. About ten lines
  each is enough. The note specifies; the implementer writes.
  - **N4:** step `name: mains tip`. The exact condition is
    `if [ "$(git rev-parse origin/main)" != "$GITHUB_SHA" ]; then`, followed by `exit 1` in that branch. It has
    neither `refs/heads/main` nor `${{` inside `run:`.
  - **N3:** step `name: same as live`. Each fetch records the HTTP status separately from the body (for example
    `curl -sS -o "$f" -w '%{http_code}'`), and a curl exit that is not 0 goes to `exit 1`. The three-way branch is
    pinned as exact lines:
    - `404`, or `200` with an HTML body, goes on, with a log line;
    - `200` with identical bytes (`cmp -s`) goes on;
    - every other case is `exit 1`. That covers any other status, a curl failure, and different bytes.
  - **N5:** step `name: read back`. Same fetch form; one `if:` equal to the main deploy's; a bounded retry loop; and
    `exit 1` when the bytes still differ at the end.
  - **N3 and N5:** neither contains `cloudflare/wrangler-action@`, `gh release ` or `gh api`.

### M1. Minor: "the other six" pins are five

- **Where:** D5, the paragraph under the table.
- **Problem:** `workflows.rs` has ten `site_yml_*` tests, and D5 changes five of them. The five left are:
  `is_started_by_hand_only`, `runs_from_main_only`, `refuses_a_newer_tag_or_a_running_release`,
  `refuses_a_changed_privacy_page` and `never_runs_self_hosted`.
- **Failure scenario:** the implementer looks for a sixth pin that does not exist. Or one of the ten is dropped
  without anyone noticing.
- **Fix:** "The other five `site_yml_*` pins (`is_started_by_hand_only`, `runs_from_main_only`,
  `refuses_a_newer_tag_or_a_running_release`, `refuses_a_changed_privacy_page`, `never_runs_self_hosted`)…".

### M2. Minor: D3 makes `latest.json` mandatory for a reason that is a comment, not the code

- **Where:** D3, *Whole*.
- **Problem:** "every CI release writes one, because the updater signature is never optional (`release.yml:12-13,
  177`)". The code writes `latest.json` only when `$needsKey` is true (`release.ps1:174, 301-331`). That holds when
  `createUpdaterArtifacts` and `plugins.updater` are both set (`app/tauri.conf.json:16, 25-28`). `bundle_config.rs:60-64`
  pins only that the two agree, not that they are on. `release.yml:310` still handles `MANIFEST=none`.
- **Failure scenario:** a later change turns the updater off in the config. The tag then ships with no `latest.json`,
  and every `site.yml` run refuses without saying why it differs from D15's "when the Release carries one".
- **Fix:** cite `tauri.conf.json:16` and `release.ps1:174, 301` as the real dependency. Add one clause: "a release
  built with the updater off makes `site.yml` refuse until the next release carries one; that is intended, because
  knowlu.com without `latest.json` strands every installed copy."

### M3. Minor: D6's `gh` call never sets the administrator bypass, so its read-back always fails

- **Where:** D6, the PUT line, and the sentence "if that reads `true`, untick it in the browser".
- **Problem:** the PUT sends no `can_admins_bypass`. A new environment is created with bypass on, so the read-back
  will read `true` every time.
- **Failure scenario:** someone running D6 takes "if" as a rare case, skips the browser step, and the reviewer rule
  in D1 can be bypassed by an administrator, who here is the same account that dispatches the run.
- **Fix:** either add `-F can_admins_bypass=false` to the PUT, with the read-back as the proof (`unverified` that
  the endpoint accepts it), or say plainly: "the API path does not set bypass; untick it in the browser, always, then
  read back."

### M4. Minor: "never an agent's API call" is a rule with nothing to enforce it

- **Where:** D1, *Reason*.
- **Problem:** with "Prevent self-review" off and the main session's `gh` signed in as Quinn, an agent can approve
  its own dispatch (`POST …/actions/runs/{id}/pending_deployments`). The note states the rule but puts it nowhere
  that holds it.
- **Failure scenario:** a later session, following the runbook from memory, approves its own `site` run. GitHub then
  records the approval as Quinn's click, and the record D1 relies on is false.
- **Fix:** put the rule where it is read. Add it to `docs/reference/price-change.md`'s step 5 and to `app.md`'s
  `site.yml` paragraph (already in the docs-keeper's list): "the `site` approval is Quinn's own click in the browser;
  no session calls `pending_deployments`". Add a line to the questions recommending that Quinn add
  `gh api *pending_deployments*` to the settings' deny list. That is Quinn's call, because agents may not edit
  permissions.

### M5. Minor: Q3 asks Quinn something the amendment already states

- **Where:** Questions, item 3, and D4's last sentence.
- **Problem:** the pilot-privacy amendment, which records Quinn's rulings of 2026-11-21 and wins over the rewrite,
  says twice that C25 extends to `pilot-privacy.html` (`2026-11-21-legal-pages-amendment-pilot-privacy.md:170, 193`).
  The pricing note's narrowing (`:735`) concerns terms ("a payer's terms version no longer comes from the build").
  It does not mention the pilot statement, so the two texts do not conflict.
- **Failure scenario:** the question delays one pin line by a checkpoint. If Quinn answers no, the signed amendment
  and the workflow then disagree.
- **Fix:** make it a decision in D4: "`site.yml` also refuses when `site/pilot-privacy.html` differs from the tag's
  (the amendment, `:170, 193`)". Add one line to `site_yml_refuses_a_changed_privacy_page`. Note that the `site/privacy.html` needle in `site_step` (`workflows.rs:692, 798`) stays unique only if both files are compared
  in that one step. Drop Q3, or keep it only as "confirm" if the controller finds the amendment's §4 unsigned.

### M6. Minor: Q4 is unclear about touching `release`, and Q4(b) leaves out its cost

- **Where:** Questions, item 4; the Files section, line 163; D6, "`release` is not touched".
- **(a)** Q4(a) recommends saving a Cloudflare token in the `release` environment and deleting the repository pair.
  That changes the settings of the environment the signing credential trusts, which the note says twice it does not
  touch. Fix: say that Q4(a) is a separate later step, outside this change, and that the repository pair is deleted
  only after a tag has proved the `release` copy.
- **(b)** "Scoping it to `release` means a new key" leaves out what `docs/reference/app.md:282-283` says: a new
  updater key means every installed app needs one manual reinstall. A bridge release signed with the old key could
  carry the new public key first. Failure scenario: Quinn says yes on the strength of "best before the first pilot
  student installs", without seeing that v0.4.0 and v0.4.1 are already installed on friends' machines. Fix: add that
  sentence, and the bridge-release alternative, to Q4(b).

### M7. Minor: the header comments at `site.yml:10-19` also need the new guards

- **Where:** Files section, "its header comments at `:46-51` included".
- **Problem:** the guard list at `site.yml:10-19` names the guards in order. Three new ones join it (main's tip,
  same as live, read back), plus *Whole* in the restore.
- **Failure scenario:** the file's own summary then disagrees with its code, which is the file the runbook sends
  people to.
- **Fix:** "(its header comments at `:10-19` and `:46-51` included)".

### M8. Minor: D7 drops step 14's updater check without saying why, and leaves the scratch branch behind

- **Where:** D7 steps 1 and 6; the sentence "No student sees this change".
- **Updater check.** The v0.4.1 plan's step 14.3 asks that "the updater still offers 0.4.1"
  (`2026-11-19-v041-pricing-plan.md:1066-1067`). D7 step 6 reads `latest.json` instead. Byte-identical `latest.json`
  and installers do prove the updater's offer is unchanged, but the note should say so. The student journey it
  touches (download, update check) is otherwise unproven (`HANDOFF.md:86`: no real v0.4.0 install was watched taking
  the update). Fix: in step 6, add "byte-identical `latest.json` and installers are the proof that the download and
  the updater offer are unchanged; that is what the PR states for the student journey".
- **Scratch branch.** Step 1 pushes a scratch branch to the remote and never removes it. Fix: add "then delete the
  scratch branch (`git push origin --delete <branch>`)".

## Round-2 scope

Round 2 checks that I1 and M1 to M8 are closed, and that the new wording in D5 does not collide with the uniqueness
needles at `workflows.rs:623-627, 681, 686, 828`. Sections that passed are not reopened.
