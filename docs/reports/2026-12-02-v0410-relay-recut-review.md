FAIL

# Review: v0.4.10 relay re-cut plan, round 1 of 2

**Document:** `docs/plans/2026-12-02-v0410-relay-recut-plan.md` (untracked, on `docs/v0410-relay-recut`, cut from
`origin/main` at `98d918b9`). **Mode:** spec/plan, round 1. **Reviewer:** `reviewer` (Opus 5.5).

**Verdict: FAIL.** One Critical and nine Important findings, plus eleven Minor ones. The pre-flight was really re-run, and
it is good. The landing order and the v0.4.4 seams are well argued. But the plan as written would send a student's
zyBooks bearer token to our servers on every run. Several relay-era failures would also stay invisible in the runner
log, and the live proof could pass without the relay ever running.

## The pre-flight, spot-checked

37 cites were opened in the worktree. 36 hold exactly as stated:
- engine: `coursework.rs:103, 664, 718, 846, 1696, 1758, 1923-1937, 1979`, and tests `:3483, 3610, 3938, 3944, 3972,
  4109, 4167, 4189, 4707, 4786`; `zybooks.rs:42, 340, 521, 541, 558, 1050, 1363-1416`; `vhl.rs:305, 558, 574, 1035,
  1351-1386`; `cloudmodel.rs:164, 304`; `calfeed.rs:993`; `main.rs:447`; `mailreconcile/rules.rs:1426-1449`;
  `engine/Cargo.toml:42, 47-51, 56-57`; `dependency_boundary.rs:74-77, 118-122`; `entitlement_gate.rs:239, 323`;
  `source_issues.rs:22`
- app: `scheduler.rs:28, 529`; `account.rs:25, 32, 1740`; `onboarding.rs:74-81`; `wizard.js:80`
- cloud: `handler.ts:187-189`; `parse_zybooks.ts:195`; `parse_vhl.ts:146`; `parse_zybooks_test.ts:22-23`;
  `config.toml:101-125`; `ci.yml:172`; the 9/8/5 Deno test counts
- pages: `site/privacy.html:48, 65`; `site/terms.html:74`
- rules and documents: `CLAUDE.md:12-15, 78-80, 91-93, 94-99, 103-108, 138-140, 204`; `VISION.md:184-187, 236-238`;
  `roadmap:146-147, 615, 1136-1138, 1500-1531, 2273`; the v0.4.4 plan at `:75-77, 296-305, 314-319, 463-471, 498-506,
  515-519, 574-577, 604-610, 676-679`; the v0.4.7 plan at `:318-323, 574-650`; the open-on-a-task spec at `:105-130`;
  the v0.4.6 and v0.4.8 plan lines; the parked note `:23-24`; `HANDOFF.md:25-27, 38-43, 585-597`

The test counts of 44 and 40 are right, and §9.1 plus §9.2 account for every one of them. The one cite that does not
hold is `HANDOFF.md:30-34` (M8).

The dispatch's checks:
- **A login never leaves the device:** the guard is incomplete (C1), and no single named test proves it end to end.
- **`coursework` exits 0:** yes, and `entitlement_gate.rs` stays unedited. An empty or failed site is not reliably
  surfaced (I3).
- **The engine gates itself:** yes.
- **Transport, never judgment:** yes.
- **Contract-list ownership:** the tasks are right; the stop condition's list is not (M1).
- **Loopback-only tests:** yes.
- **Rule 1 (no single-user assumptions):** nothing new; question 3 is handled.

## Critical

**C1. A captured zyBooks token goes back to the cloud in `final_url`.**
- **Where:** §6.2, the `relay::reply::shape` row (`:551`); T1's test list (`:644-655`); §13's first bullet
  (`:1163-1164`).
- **What it conflicts with:**
  - C5-D5 (design `:53`): a captured value is "redacted out of the body returned to the cloud, so zyBooks' bearer token
    is treated like the password".
  - R4-6 (design `:641`).
  - The zyBooks plan puts the token in the query of steps 2 and 3, on purpose (design `:446-447`;
    `zybooks.rs:1095-1105`).
  - `shape` scrubs only the body. A `StepResult` also carries `final_url`, `redirects[].location` and `headers`
    (design `:146-152`). Neither the design nor the old plan scrubs them (old plan `:2715-2735`).
- **Failure scenario:** step 2 is filled as `GET …/items?items=…&auth_token=<token>` and answers 200 with no redirect,
  so `final_url` is that URL. `POST /relay` then carries a live bearer token for the student's zyBooks account to our
  function on every slot, and again for every book in step 3. T7's test still passes, because it checks only `cursor`
  and `parsed`, and the driver never stores `final_url`. T5 still passes, because it checks only the first call's body.
  No test fails, and the cloud holds a credential that ruling 4 says it never sees.
- **Fix:**
  1. `shape` runs `scrub` with `Filled`'s secrets over `final_url`, every `redirects[].location` and every header
     value, not only the body. The secrets include each capture that was filled in.
  2. Test it in T1: put a capture in the URL and check that the `StepResult` JSON holds no form of it.
  3. Name one end-to-end test in T5 as "the test that proves a login never leaves the device". A stand-in `Sender`
     echoes a unique username, password and capture marker in the body, a header, a `Location` and the final URL. The
     bytes the `127.0.0.1:0` listener receives, over the whole run, hold no form of any of the three.
  4. §10's C5-D5 row and §13 cite that test.

## Important

**I1. The plan overrides the role map and runs delegated work on Fable.**
- **Where:** the head, "Who runs what" (`:53-61`); §14.1 W11; §17 question 11.
- **What it conflicts with:**
  - The dispatched map says "Nothing delegated runs on Fable".
  - `CLAUDE.md` ("Model and effort") says "Fable for a role this table does not give it, are Quinn's call".
  - The quote the plan rests on ("Use more fable for the rest of this week") appears nowhere in the repository but
    this plan (searched `docs/`, `HANDOFF.md`, `.superpowers/`).
  - Every task heading in §8 still says "Opus 5.5", so the plan contradicts itself.
- **Failure scenario:** T1, T3, T4 and T5 start on Thursday. The head says they run on Fable 5.2 at high, with their
  `contract-reviewer`; the task headings say Opus 5.5 at high. The dispatcher picks one at random. Fable then reviews
  Fable's work on the credential path, on the strength of a quote nobody can find.
- **Fix:**
  1. The plan states the map as dispatched and drops the "Fable, this week only" bullet.
  2. Question 11 stays as the ask.
  3. If Quinn's words exist, record them with their date and source in `HANDOFF.md` before any dispatch uses them.
     Until then, nothing delegated runs on Fable.

**I2. The fidelity ledger does not map ruling 4's rows.**
- **Where:** §10, the row "Ruling 4, R4-1 to R4-21 | as the design maps them | as above" (`:1092`).
- **What it conflicts with:** the design maps each R4 row only to its own sections (design `:636-656`), never to a
  task or a test. Rows R2-a and R3-a to R3-c (`:657-660`) are absent from the plan.
- **Failure scenario:** R4-15 ("repair is a cloud change with no release") has only §11 step 6, a live step with no
  test. R4-19's "parsed rows deleted with the run row" is not named in T7's tests. R4-17's expiry-report fields are not
  named anywhere. A reviewer at C2 cannot tell whether any of them is built.
- **Fix:** one ledger row per R4-n, R2-a and R3-a to R3-c, each with its task and the test that proves it. Where a row
  is proved only live, say "live, §11 step n" and say why no test can.

**I3. Relay-era failure lines are not held to `FAILURE_MARKERS`.**
- **Where:** the paused line in P9 (`:268`); T5 (`:722-723`, which covers only the budgets); the warnings of T7, T8a
  and T8b; §13's second bullet (`:1165-1167`).
- **What it conflicts with:**
  - `FAILURE_MARKERS` is a closed set that "`collect` and `load_coursework_config` own" (`coursework.rs:1754-1770`).
  - `rank_warnings` collapses every unmarked line into `(+N more)` (`:1786-1798`).
  - `CLAUDE.md:79-80`: an empty parse is a failure, never an empty semester.
- **Failure scenario:** VHL's plan reports a dashboard link off the list, and T8b turns it into "one named warning",
  for example `vhl: the dashboard is on a host Knowlu may not use`. That line holds none of the seven markers. A benign
  `uncategorised; using default importance` outranks it in `state/runner-log.md`. The step does not WARN, and VHL reads
  nothing for weeks with no sign but `(+1 more)`. The same holds for `<id>: paused until you sign in again; nothing
  changed`, and for every line the cloud composes when it retires a site.
- **Fix:**
  1. Each failure line the device composes (paused, `Unavailable`, `Abandoned`) holds a marker, tested in T5 and T9.
  2. T7 reads `FAILURE_MARKERS` out of `engine/src/coursework.rs` as text. It asserts that every warning the driver
     and the plans emit for a site that is `failed`, `refused` or retired holds one, the way T8a already reads
     `sites.rs`.

**I4. `refused` is not defined, and the pause turns every "not signed in" page into a stop until the student acts.**
- **Where:** P9 (`:261-276`); P10's `outcomes` (`:283`); T8a and T8b.
- **What it conflicts with:**
  - v0.4.4's `Refused` is `SourceError::NotLoggedIn`, which includes "the pages around it were not those of a
    signed-in student" (sources spec, the outcome table after `:527`).
  - The design pauses only "after one vendor rejection" of the login (design `:614`).
  - The release's point is that a site's change is repaired by a deploy (`roadmap:1502-1509`).
- **Failure scenario:** VHL serves a dashboard with no open enrollment between terms. Today that is
  `payload_with_no_open_enrollment_raises_not_logged_in` (`vhl.rs:1133`). If the plan answers `refused`, the site
  pauses. When the student enrolls next term, Knowlu never tries again until they re-save a password that was never
  wrong. Likewise, if VHL changes its page and the plan reads "not signed in", the fixed plan is deployed the next day
  and never runs for any student whose site paused.
- **Fix:**
  1. P10 defines `refused` as the sign-in step's own rejection of the credentials, and nothing else: zyBooks'
     `success: false` at `/v1/signin`, and VHL's login page served again after the form post. This rests on U10.
  2. Every other "not signed in" shape is `failed`, which does not pause.
  3. T8a and T8b each pin the outcome word for every `NotLoggedIn` branch in §9.1.

**I5. T7 depends on T6, but both are in wave 1.**
- **Where:** §7, wave 1 (`:583`); T7 (`:745-765`).
- **What it conflicts with:** the design has the relay call `ingestZybook`, `ingestVhl` and `finishSource` as each
  body arrives, "so there is one copy and not two" (design `:466-482`). T7's equality test compares `done` against
  `ingestHandler` built on them.
- **Failure scenario:** T7 is dispatched in parallel with T6 and cannot write its test first. Either it stalls, or the
  `cloud-engineer` writes its own per-site functions, and the endpoint and the relay then hold two copies of the
  policy that the design forbids.
- **Fix:** T7's driver and its equality test wait for T6 (wave 2), or T7 is split into the protocol, table and gate
  (wave 1) and the driver (after T6). §7's "Waits for" column says so.

**I6. U9 can be settled now, and as written it will certainly stop wave 3.**
- **Where:** §9.2 (`:983`); §16 U9; §12 item 10.
- **What the code shows:**
  - `assignment_from_row` takes `slug` verbatim (`coursework.rs:888-906`).
  - The note path is `tasks_dir.join(format!("{}.md", item.slug))` (`:588`).
  - `write::create` checks only that the path is inside the vault (`ids::inside_vault`, `write.rs:472`), and then
    creates the parent folders.
  - So there is no guard, and T9's first test will find that.
- **Failure scenario:** a reply row whose slug is `../approvals/x` writes `approvals/x.md`, inside the vault and
  outside `tasks/`. Under the relay the server composes everything, so this is the trust surface the release widens.
  As written, T9 starts, hits stop 10 and halts wave 3 for an answer that is already known.
- **Fix:** make the guard a planned step of T9, not a stop. `assignment_from_row` refuses a slug that holds `/`, `\`
  or `..`, or is empty, with one named warning, test first. Then drop stop 10 and U9.

**I7. The live proof can pass without the relay running.**
- **Where:** §11 steps 1 and 2 (`:1100-1109`).
- **What it conflicts with:** `engine/tests/fixtures/vault-full/config/` holds `events.yaml`, `ingest.yaml`,
  `planning.yaml`, `runners.yaml` and `week_template.yaml`. It has no `coursework.yaml` and no cloud config.
- **Failure scenario:** step 1's build reads no site. Step 2's build either prints P12's "no account" line or offers
  no site. "The list is what it was before" then holds for two empty lists, and the proof reports a pass that
  exercised nothing.
- **Fix:**
  1. Make the proof's vault through the app: a scratch profile signed in to staging, the development logins saved in
     Settings → Sources, the books and sections mapped.
  2. Snapshot that vault and run both builds on copies of it.
  3. Require at least one note per site and an observed `relay_runs` row before the comparison counts.

**I8. P22's `forget` races a slot that is already running.**
- **Where:** P22 (`:365-374`); T10 (`:846-847`); the `relay::session::Store` row in §6.2 (`:552`).
- **What it conflicts with:** P22's own purpose. Also design §4: a kept sign-in is saved at the end of a run.
- **Failure scenario:**
  1. A slot's `coursework` run is in flight, for up to 10 minutes, with the old sign-in in memory.
  2. The student saves a different account's login in Settings → Sources, and T10 calls `forget`.
  3. The run ends, and `Store::save()` writes the old account's cookies back.
  4. The next slot replays them and reads the old account's list, which is exactly the case P22 was added to prevent.
- **Fix:** `save()` must not resurrect a forgotten record. For example, `forget` leaves a stamp newer than the run's
  `open`, or `save` writes only if the file is unchanged since `open`. T3 adds a test: open, then forget, then save,
  and no record exists.

**I9. T9 is too large to build and review as one task.**
- **Where:** T9 (`:801-835`).
- **What it holds:**
  - the account path rewritten onto `relay::run::run`;
  - the outcome mapping and the pause;
  - the trust checks on completions and links;
  - the test-seam change, which re-points about 30 tests from `:3156` to `:4786`;
  - a new CLI flag;
  - a change to `slot_argv`'s signature, which today takes no data folder (`scheduler.rs:520`);
  - and the Delete my data check.
- **Failure scenario:** `contract-reviewer` is asked to judge "what `done` is trusted for" inside a diff that also
  moves 30 tests and an app signature. The one judgment that matters is the one most likely to be skimmed, and a
  second failed attempt redoes all of it.
- **Fix:** split T9 into four, in order, all on `coursework.rs`:
  - (a) the seam and the decoder, with the tests re-pointed and no behaviour change;
  - (b) the outcomes and the pause;
  - (c) the checks on completions and links, plus I6's slug guard;
  - (d) `--session-dir`, `slot_argv` and the F29 test.

## Minor

**M1. Stop condition 3's contract list is incomplete** (`:1138-1140`).
- It omits `yamlemit`, `yaml`, `pystr`, `ids` and `reconcile` (`CLAUDE.md:139`), and v0.4.7's `links.rs` and
  `task_links.rs` (v0.4.7 plan `:89`). It also leaves out `site_table.rs`, which only T2 and T13 are given.
- **Scenario:** T9's link check (P11) needs a change in `links.rs`. No stop fires, and an `implementer` edits a
  contract-list file.
- **Fix:** list them all, or cite `CLAUDE.md`'s list "as v0.4.4 and v0.4.7 leave it".

**M2. T11's scan, if copied as "the old plan's test", is not recursive** (old plan `:4322`, `read_dir(&src)`).
- **Scenario:** a vendor form field such as `authenticity_token` lands in `engine/src/mailreconcile/` or
  `engine/src/relay/` and the scan never reads it. T2 covers host names in `relay/`, but not form fields or page
  markers.
- **Fix:**
  1. T11 walks `engine/src/` recursively and splits each file at its test module.
  2. That keeps `coursework.rs:4793`'s test-only `js-student-dashboard-app` out of the scan.

**M3. P16 says "the assertion is the same", but it cannot be.**
- The needle is Rust syntax, `created_by: "zybooks".to_string(),` (`rules.rs:1441`); the TypeScript reads
  `created_by: "zybooks",` (`parse_zybooks.ts:195`).
- **Scenario:** an `include_str!` swap with the needle unchanged fails for good.
- **Fix:** say that the needle changes too. Note that the engine's tests then read files under `cloud/`.

**M4. P14 contradicts itself.**
- Its bullet 2 (`:323`) says v0.4.4's check "passes `--vault`". The v0.4.4 plan says it runs "with no `--vault`"
  (`:574-577`), and §3.3 and T10 add the flag.
- **Fix:** correct the bullet to say that T10 adds the flag.

**M5. T9's F29 test has no file.**
- `delete_local_data` is in `account.rs`, which is on the contract list, and it calls `credentials::delete`
  (`account.rs:1741-1743`).
- **Scenario:** an implementer adds the test to `app/tests/account.rs` without holding `CREDMAN_LOCK`.
- **Fix:** name the file. Use an empty session target, or hold the lock.

**M6. §9.1 credits T4 with a test T4 does not list.**
- §9.1 gives `get_json_sends_a_non_default_user_agent` to T4 ("adds none of its own"), but T4's list has no such test.
- **Fix:** add it.

**M7. Question 2 holds all of T9, but only P9's first two bullets depend on it.**
- By `:275-276`, nothing else changes with the answer. Quinn's first steer is to implement fast.
- **Fix:** build T9 to the recommendation, as questions 1, 3, 4 and 5 are built, and make a different answer a stop
  (§12, 13).

**M8. The `HANDOFF.md:30-34` cite does not say what §3.1 says.**
- §3.1 says five releases are being built. Those lines name v0.4.3's branches and say the v0.4.4 and v0.4.6 plans
  "are being written".
- **Fix:** cite the dispatch or the five plans.

**M9. T1 edits `zybooks.rs` and `vhl.rs` in wave 1.**
- v0.4.7 is assumed on `main` only before T9, and its T5a edits the same two files.
- **Fix:** say that v0.4.7 lands before wave 1, or that `integrator` rebases T1.

**M10. Two small gaps in T3 and the reply shape.**
- T3's sealed record does not say that its JSON goes through `ledger::dumps_value` (`CLAUDE.md`, engine invariants).
- The design also strips "any header the source's table marks secret" (design `:155-156`), but v0.4.4's `Site` has no
  such field.
- **Fix:** state both: the record's JSON goes through `ledger::dumps_value`, and no header is marked secret.

**M11. §7 puts T2 in wave 1, but T2 says it is committed on T5's branch** (`:665`).
- **Fix:** list T2 in wave 2, or say that only its second pin lands in wave 1.

## For Quinn (carried to round 2 if still open)

- **Fable this week (question 11).** Recommendation: the dispatched map holds and nothing delegated runs on Fable,
  unless Quinn's own words are recorded with their date first.
