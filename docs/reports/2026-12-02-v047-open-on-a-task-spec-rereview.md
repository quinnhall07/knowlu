PASS

Verdict: PASS WITH FIXES. This is round 2 of 2, the last round, of the spec review of
`docs/specs/2026-12-02-open-on-a-task-design.md`. The spec is untracked, in worktree `v047-spec` on branch
`docs/v047-open-on-a-task`, cut from origin/main `d3374b64`. Round 1's report is
`docs/reports/2026-12-02-v047-open-on-a-task-spec-review.md`.

All ten round-1 findings are closed. The fixes broke nothing that round 1 passed. Round 2 found six minor findings and
nothing Critical or Important. Each minor finding closes with a sentence or a test case in the spec or the plan. None
of them is Quinn's to decide. The section "For Quinn" holds the spec's own two product questions and one rule change.

## Round-1 findings: closed

| # | Closed by | Checked against |
|---|---|---|
| I1 judge once | D4: a source writes `link` only when the link on disk equals the `new` that `latest_by_field` holds for `(id, link)`. §6 item 4, a §7 case and §8 step 2 follow from that. The `ingest` title and due-date gap is named as not this release's | `journal.rs:315-339` folds `create` and `set` per field. `passes.rs:71-75` builds `detect_external`'s index from that same fold. `passes.rs:318-319` reads a field deleted by hand as `value -> null`, so a hand delete stays deleted. `human_edited` counts only `set` records by a human (`journal.rs:416-421`). Sync appends the foreign record word for word before its echo (`sync.rs:2055-2068`), so a human edit made on another desktop still counts as human here |
| I2 vault widens the list | D7 takes the host only from `feed_host` and from the test seam. On the `ics_url` routes it leaves the file alone. D6, §3 row 1 and §7 follow | The test seam is the only route with `fetch = Some` (`ingest.rs:1225-1228`). Production passes `None` (`ingest.rs:1106`), and the only caller is `main.rs:601`. Nothing else calls `run_with`. Sync's pull refuses any path outside the note folders (`sync.rs:997`, `:1051`, `:1062`), so nothing synced can write `state/school-host.json` |
| I3 VHL host | D2: the link is built on the dashboard origin the fetch actually opened. That origin travels beside the HTML and is never posted. D3, §3 row 7, §7, U4 and T0 follow | `vhl.rs:545-549` and `:616-617` show the fetch discovers the dashboard link. `coursework.rs:796`, `:1097-1098` and `:1661` are the three callers. `coursework_request` (`:944-960`) sends `config` and `html` only. §13 explains why the spec checks the VHL domain and not the table's exact hosts, and that reasoning holds |
| M1 fold-in | §9 names both v0.4.3 branches and the v0.4.4 plan. T2 checks for `sites.rs` when it starts and again at merge. v0.4.4's planner gets one line about it | — |
| M2 CR | T6 is marked CR | `v043-shown-design.md:340-341` |
| M3 which sentence | D10 shows sentence 2 only when there is no file and the note's `created_by` is `blackboard`. `created_by` picks the words only, never whether the link opens | `ingest.rs:525`, `:557`, `:687`. See m5 for one leftover gap |
| M4 port, one rule | D5 refuses an empty port. `shell_open_link` calls the engine's form check | `app/Cargo.toml:37` |
| M5 gate | `app/tests/open_link.rs` moves to T7. §9 gives the gate for each wave | See m3 for the merge-to-main consequence |
| M6 effort | T2 and T7 stay at high, and the reason is tied to the map's credential question. Medium is named as the alternative | Worktree `CLAUDE.md:131` and `:142-143` |
| M7 feed tokens | U9, plus T0 | `ingest-ics/handler.ts:3-6` |

## What holds (dispatch checks)

- **One line through `write`, journal first, no re-dump.** A new note gets the line through the template plus
  `write::create`. An existing note gets it through `write_literals` in the call that already carries the title and
  due date (`coursework.rs:465-509`, `ingest.rs:831-867`).
- **`surface` never writes.** It only reads `state/school-host.json` (D9). §7 adds the file to the existing
  "never writes" case.
- **The three references.** `link` is `skip_serializing_if`, the same way `fit_text` and `fit_why` are
  (`surface.rs:755-759`). No fixture note carries `link:`. Nothing is regenerated.
- **The opener.** It refuses anything that is not `https`. It opens only a host that D6 allows, and it checks that on
  every click. It takes an id, never an address. `account.rs` does not change. The mail popup's filter is the one
  `on_navigation` filter (`mail.rs:596`), and the mail window has none (`:479`), exactly as D10 says.
- **The allow-list cannot be widened by vault content.** The vendor hosts are in code. The school host comes only from
  the server's `feed_host`. The file holding it lives in `state/`, which sync never pushes or pulls.
- **Mail.** Mail writes no link today (`mail/text.rs:73`, `:134`, `:152`). Any later mail link meets the same host
  check when it is opened. This satisfies roadmap `:1408`, "A link from mail is never opened without the same host
  check".
- **`app/src/commands.rs` computes nothing.** The command lives in a new `open_link.rs`, and `EDITABLE` keeps `link`
  out (`commands.rs:149`).
- **No single-user assumption.** No school is named. No school host is in code. VHL's host is the one this student's
  own dashboard used. `m3a` appears only in the relay's existing row and in the example in D1.
- **Contract list.** No file on the list is edited. `write.rs`, `journal.rs`, `ids.rs`, `ledger.rs` and `sync.rs` are
  only called. `contract-engineer` (Opus 5.5, xhigh) is named for T2 if Quinn puts `links.rs` on the list first.
  `contract-reviewer` (Opus 5.5, xhigh) reads T6.
- **Rulings and steer.** These are applied as given and not re-asked:
  - roadmap §5.13 (`:1387-1408`);
  - ruling 35's "Lock in opens it" (`:364`, `:612`);
  - Q24 is left alone;
  - nothing waits on accounts, notice or wording;
  - §11 lists two privacy sentences and edits none;
  - the production deploy, the tag and the rule change wait for Quinn.
- **No new design.** Nothing goes beyond the roadmap's pieces. `feed_host` and `state/school-host.json` are the least
  the spec needs to learn "the vault's own school system". The navigation filter is deferred, and the spec says so.
- **Roles.** Every role matches the map. The main session runs T0 and the live proof, and neither is delegated.
  Nothing delegated runs on Fable.

**Cites spot-checked against the worktree (40, all accurate unless a finding below says otherwise):**
- `journal.rs:315-339`, `:416-421`
- `passes.rs:71-75`, `:254-259`
- `approvals.rs:43`, `:2102`
- `sync.rs:1487`, `:2038-2072`
- `ingest.rs:314`, `:343-349`, `:525`, `:557`, `:687`, `:820-824`, `:831-867`, `:1106`, `:1186-1190`, `:1209-1213`,
  `:1225-1244`
- `main.rs:601`, `:689`
- `vhl.rs:14-16`, `:201`, `:256`, `:278-281`, `:294-305`, `:545-549`, `:616-617`, `:637`
- `zybooks.rs:269-285`, `:293`, `:317-320`, `:738-745`, `:908-909`
- `coursework.rs:337-345`, `:456-463`, `:465-509`, `:712-805`, `:796`, `:912-940`, `:956-958`, `:1097-1098`,
  `:1661`
- `surface.rs:755-759`, `:781-783`, `:820`, `:2186-2187`, `:2253-2263`, `:2294`
- `commitments.rs:2230-2238`
- `ids.rs:133`
- `commands.rs:1`, `:149`
- app `main.rs:181`, `:270`
- `mail.rs:479`, `:596`
- `tauri.conf.json:10`
- `account.rs:643-669`, `:2349-2351`
- `open_folder.rs:56-59`, `:86-91`
- `ui_shell.rs:300` (73)
- `handler_lists.rs:132-139`
- `wizard.js:752-755`
- `ingest-ics/handler.ts:3-6`, `:62`, `:79-82`
- `site/privacy.html:80`, `:82`
- `v043-shown-design.md:340-341`, `:356`
- the sources spec `:82`, `:206-210`, `:221-228`, `:1555`
- roadmap `:612`, `:1387-1408`
- worktree `CLAUDE.md:122-136`, `:131`, `:142-143`

## Minor (round 2)

### m1. A `link:` set to `null` or `""` has no stated reading, and `null` can arrive on its own

**Where.** D1 ("never `link: null` and never `link: \"\"`"), D9, D10's rule for picking a sentence, §7's `surface` cases.
**Conflicts with.** D1's "never" covers only what a source writes. Sync applies a field deleted by hand on another
desktop through `write::to_literal(Null)`, and that writes `null` (`write.rs:227`, `sync.rs:2052`, `:2069`). A student
can also clear the value by hand to `link: ""`.
**Failure scenario.** On desktop A, the student deletes a task's `link` line, and A's `rank` records `link -> null`. On
desktop B, the next sync writes `link: null` into the note. If T6 decides "has a link" with `yaml::get(meta, "link")`
and not `meta_text`, the line is present and fails D5. B's Details then shows sentence 3, "It isn't a secure web
address", for a task the student meant to have no link. A hand-cleared `link: ""` shows the same sentence.
**Fix.** In D9 and D10, say that a `link` whose value is `null` or an empty string reads as no link: no button and no
line. In D4, say it counts as "none" when compared with the journal. Add both cases to §7's `surface` tests and to
`task_link`'s tests.

### m2. Two parallel tasks each write D4's guard

**Where.** §2 D4 (the guard that compares the disk with `latest_by_field`); §9 wave 2, T3 (`ingest.rs`) and T5
(`coursework.rs`).
**Failure scenario.** T3 and T5 run in parallel worktrees, and each writes its own guard. One treats a missing journal
entry as none, and the other compares a YAML scalar with a JSON `Value::String` by type and never finds them equal. The
second guard then never backfills, or always does. The two sources disagree on one rule, and the §7 cases are written
once per source, so they may not catch it. `coursework`'s update branch also takes `journal: Option<&mut Journal>`
(`coursework.rs:343`), and its test caller passes `None` (`:4827`). The guard must read the journal even then, and only
one of the two copies might do that.
**Fix.** T2 owns one function in `links.rs` (not in `journal.rs`, which is on the contract list), for example
`source_may_set_link(journal, id, on_disk) -> bool`. It covers `human_edited` and the comparison with the disk. T3 and T5
call it. T2's tests prove the absent, `null`, equal, differs and human cases once.

### m3. Red tests cannot reach main, and the spec does not say how the lane merges

**Where.** §9, "The gate in each wave": "T1's page tests stay red until T8 by design".
**Conflicts with.** The dispatch says finished work merges to main as it passes review. `ci.yml` gates every PR on
`cargo test --workspace`, and the merge rule is green CI plus a reviewer PASS.
**Failure scenario.** T2 passes review. Someone opens its PR with T1's commits in it. CI is red on the page tests, so
it cannot merge. Or the red tests get dropped from the PR to make it green, and the test-first order for D10 and D11 is
lost.
**Fix.** Say it in §9. Either the lane runs on one branch and merges to main as one PR after T9, with the workspace
green, or each PR carries only the T1 tests its own task turns green, and the page tests ride with T8.

### m4. An account vault whose feed lives only in `config/ingest.yaml` never learns its host

**Where.** D7 ("Every vault has an account ... so the account's feed is enough"); D10, sentence 2.
**Conflicts with.** `/ingest-ics` answers 404 when the account has no feed (`handler.ts:63-65`). `ingest` then reads the
vault's `ics_url` (`ingest.rs:1236-1239`), and D7 leaves the file alone on that route.
**Failure scenario.** A vault made before the account held its feed still has `ics_url` set in its config. Every slot
falls back to the config feed. No `feed_host` ever arrives, so `state/school-host.json` is never written. Every feed
task's Details then shows "Knowlu can't open this link yet" forever, and nothing tells the student what would change
it.
**Fix.** In D7, name this case as accepted. No such vault exists before the pilot, and the wizard stores the feed in the
account (`scaffold.rs:516`). Note it in §11 so the pre-pilot pass can choose whether sentence 2 should drop the word
"yet".

### m5. D10 and §7 disagree about a malformed school-host file

**Where.** D10: sentence 2 shows "only when there is no `state/school-host.json`". §7: "with a malformed file, the
same".
**Failure scenario.** T2 follows D10 to the letter. A truncated file exists, so the code does not show sentence 2. A
`blackboard` link gets sentence 1, "isn't one of your sites", which is wrong, and §7's case fails against the code.
**Fix.** In D10, say "when no school host can be read (no file, or a file that does not parse or whose host fails D5)".

### m6. §7's page test says something T8 cannot satisfy, and VHL's domain check names no matcher

**Where.** §7, "The pages": "the only use of a task's link is `KnowluData.call(\"open_task_link\", …)`". D2, the VHL row:
"`vhlcentral.com` or under it". U4.
**Failure scenarios.**
1. `test-writer` writes the static test the way it reads: the only `.link` in a page sits inside a
   `KnowluData.call`. But D10 and D11 have T8 test `note.link` and `row.link` to show the button, and the call carries
   only `{id}`. T8 cannot pass that test.
2. T5 writes "under it" as `host.ends_with("vhlcentral.com")`. A landing page that names
   `https://evilvhlcentral.com/` then gets a link written into the vault. It never opens (D6 refuses it), but it is a
   hostile address stored and synced as the source's fact.
3. If T0 finds that the dashboard host varies by enrollment (U4), D6's fallback list holds only `m3a`. Every other
   student's VHL Open then shows sentence 1, which breaks rule 1, and the spec says nothing about what the plan does
   about it.

**Fix.**
1. Reword the page test: `.link` is read only as a true-or-false check that shows a button or starts a call. It is never
   passed into an `href`, a `src`, `window.open`, `location` or text that would be clicked through.
2. In D2, say that "under it" is D6's matcher with the pattern `*.vhlcentral.com`, so a subdomain must end at a dot.
   Add `evilvhlcentral.com` and `vhlcentral.com.evil.example` to §7's `vhl::links` cases.
3. In U4, add the outcome: if the host varies, `links.rs` uses `*.vhlcentral.com` for opening only. That pattern only
   opens a browser and sends no password, so it does not widen the table's hosts for passwords. The plan tells v0.4.4.

## For Quinn

The spec's own questions, which nothing above changes:
1. **Where Open shows** (§12 Q1). Recommend: in Details and Lock in only, as the spec says. Home and Tasks can add it
   later with a page-only change.
2. **A school-system task with no page of its own** (§12 Q2). Recommend: no Open. A front page is not the task's page.
3. **A rule change:** put `engine/src/links.rs` and `engine/tests/task_links.rs` on the contract list (§9). Recommend:
   yes, before T2 starts, so T2 goes to `contract-engineer` and the opener's rule gets `contract-reviewer`. The build
   does not need it to start.
