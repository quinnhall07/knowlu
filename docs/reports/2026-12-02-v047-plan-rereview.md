FAIL

# v0.4.7 "Open on a task" plan: re-review, round 2 of 2 (the last)

**Document:** `docs/plans/2026-12-02-v047-open-on-a-task-plan.md` (untracked, on `docs/v047-plan`, cut from origin/main
`bad3939d`). **Mode:** spec/plan, round 2. **Reviewer:** `reviewer` (Opus 5.5, high). **Date:** 2026-12-02.
**Read against:** round 1's report (`docs/reports/2026-12-02-v047-plan-review.md`), the spec, the v0.4.4 and v0.4.6
plans, the v0.4.3 note, the four in-flight branches, the code at `bad3939d`, and the answers record on
`origin/docs/answers-1202` (`3240f9b1`, `87e3c24a`, `3139511a`; reviewed, not yet on `main`).

All twelve round-1 findings are closed. Two new Important findings remain, and each would stop the plan as written:
- I1: Quinn answered this plan's three questions and the Drafts question this morning. The plan still asks them, and it
  still holds R1 for a word Quinn has already given.
- I2: T5b's planned test cannot reach the sink T5b adds. Two of T5b's signature changes also break test callers that
  T5b does not name.

Both fixes are local text edits. This is the last round, so the controller applies them and checks them by reading.
There is no third round. Nothing new goes to Quinn (see "For Quinn" below).

Passed on this read, and not reopened:
- Every task traces to a D decision (§5 and its "each decision" line).
- No task waits on an account count, a notice period, wording or a tag. No task edits the terms or the privacy page.
- §10 "Before the pilot" covers the terms and `pilot-privacy.html`.
- No single-user assumption: no host, account or vault is named, and P-DEPLOY's account is one Quinn names.
- No frozen reference is regenerated.
- The waves are file-disjoint. The collision table covers v0.4.3, v0.4.4 and v0.4.6. No branch touches the files of T1a,
  T8 or T4: I checked the diff of each of the four branches against its merge base.
- Roles follow the map. Nothing delegated runs on Fable. T7 at high is justified by `CLAUDE.md:142-143`.
- P-DEPLOY comes after the merge and before the tag.

---

## Round 1: closed

| R1 finding | Status | Where the fix is |
|---|---|---|
| I1 (allow-list pinned literally; U4 and the U6 fold) | Closed | T1b tests by behavior and names no constant. Its one U4 case is held, and T2 adds it. R2 gives the fold to `contract-engineer`. One residual gap: M1 below |
| I2 (`FetchedSource::Vhl` reshaped) | Closed | `FetchedSource` is untouched (§2, T5b, the §3 `coursework.rs` row). Verified: `coursework.rs:912-915` and the `:4799` literal. v0.4.4 T1's literal (`feat/v0.4.4-sources:coursework.rs:4799`, `:5042`) does not move |
| I3 (T0 has no fallback) | Closed | T0 names its method, gives a default for each question, and has an end condition (§4 T0, §3 waves 1-2, stop 1) |
| M1 (Q4 and Q5 re-asked) | Closed, then overtaken by I1 below | |
| M2 (docs row) | Closed | §3 docs row. T10 recounts by script. The correction that C17 does not edit the parked note is right (v0.4.6 plan `:847-862`) |
| M3 (`run_lines_on` overlap) | Closed | §3 `ingest.rs` row, T3 "Other releases", and `NO_LMS_ICS_SOURCE_DETAIL` under "must stay" (`ingest.rs:1127`, `handler_test.ts:134-147`) |
| M4 (HANDOFF before the merge) | Closed | Moved to "After it merges" |
| M5 (contract-list status) | Closed | T4, T5a, T8 and T10 |
| M6 (terms and pilot privacy) | Closed | §10 |
| M7 (stale `unverified` marks and cites) | Closed | Verified: v0.4.4 plan `:254-257`; v0.4.6 plan `:379-380`; `lib.rs:96`; `1093303a`'s `CLAUDE.md:139-140`. R1 correctly adds the two agent files, which repeat the list by name |
| M8 (`FeedRoute` carries the URL) | Closed | It now holds the host only, worked out inside the `match` |
| M9 (push before review) | Closed | P18 and the merge train |

---

## Important

### I1. Quinn's answers of 2026-12-02 are not applied: the plan asks them again and holds R1 for a word already given

**Where.**
- §12 Q1 to Q3.
- "In one page" (its "Drafts A and C" paragraph and "Waiting for Quinn's word").
- P3 and P19.
- R1 ("Waits for Quinn's word").
- The "Assumed until Quinn answers" lines in T1a, T1b, T2, T3 and T8.
- §9 item 1, and stop condition 15.
- The §3 sentence that v0.4.4's lane PR waits for Draft C.

**Conflicts with.** The answers record on `origin/docs/answers-1202` (commit `3240f9b1`, reviewed in
`docs/reports/2026-12-02-answers-record-review.md`):
- Its `HANDOFF.md` "Answered by Quinn" sub-bullet.
- Its edits to the spec, at §9 (`:610-617` on that branch) and §12.

The record holds these answers, verbatim:
- Q1: "Details and Lock in only (Recommended)".
- Q2: "No Open (Recommended)".
- The rule change: "Contract list gains links.rs". The record adds that the main session makes the edit "as the lane's
  first commit, before T1 starts".
- Drafts A and C: "Build on my rulings, sign later (Recommended)". With that answer, v0.4.4's login panel and release
  no longer wait for Draft C.

The dispatch said these questions were unanswered. The record is newer than that, and the review's rule is that nothing
ruled is asked again.

**Failure scenarios.**
1. Quinn's checkpoint list carries three questions they answered that morning.
2. R1 sits in §9 "waiting", so `CLAUDE.md` does not name `links.rs` or `task_links.rs` while T1b and T2 merge into the
   lane. Any contract-list check run on the lane in that window, such as `git diff --stat` over the brace list, misses
   both files. That is the gap the answer closed by putting the edit first.
3. §3 still argues that v0.4.4 cannot land first because of Draft C. That is now false: v0.4.4 may well reach `main`
   before v0.4.7. The "whichever lands second rebases" rule still covers this, but the stated reason misleads
   `integrator`.

**Fix.**
- Record each answer verbatim where its question stands.
- Drop §12's three questions and stop condition 15. Replace "assumed until Quinn answers" in T1a, T1b, T2, T3 and T8
  with "answered (Quinn, 2026-12-02)", and keep the one-line other-answer notes only as history, or delete them.
- R1 becomes the lane's first commit, made by the main session before T1a and T1b are cut. It keeps the two agent-file
  lines in the same commit: they are not rule files, and they repeat the approved list.
- R1's "Other releases" adds the other two approved `CLAUDE.md` edits that meet the same file:
  - v0.4.4's "Two pointers reworded", made in its lane PR's last commit;
  - v0.4.8's `commitments --add/--skip` line.

  Both are on other lines than `:139-140`.
- §9 then lists only P-DEPLOY and the tag.
- Cite the record as `origin/docs/answers-1202`, and rebase the plan once that branch merges.
- R2 edits the v0.4.4 plan that the same branch edits (different hunks), so cut R2 from `main` after it.

### I2. T5b's sink cannot reach its own test seam, and two signature changes break test callers T5b does not name

**Where.** §4 T5b, the `main_with_sources_on` bullet ("makes one `LinkSink`"), the `absorb_zybooks_book` clause
("gains the book's `code`" and a `&LinkSink`), and the test "The local path through `main_with_sources_on` with injected
fetchers fills the notes' links". Stop condition 8.

**Conflicts with.**
- `Fetcher` is `Fn(&Mapping, &TimeZone, &mut Vec<String>) -> Result<Vec<Assignment>, SourceError>`
  (`engine/src/coursework.rs:664-665`). It has no sink argument.
- A stand-in fetcher reaches the completion sink only because `main_with_sources` and `main_with_sources_on` take
  `completions: Option<&CompletionSink>` (`:1848-1856`, `:1862-1872`). The test at `:4703` passes its own sink that
  way.
- A `LinkSink` made inside `main_with_sources_on` is captured only by the default fetchers (`:1873-1878`), and an
  injected `fetchers` slice replaces those.
- `absorb_zybooks_book` has two test callers, at `:4766` and `:4779`. T5b names only `:4827`.

**Failure scenario.** T5b's builder writes the injected-fetcher test. The stand-in fetcher has no way to put a link into
the run's sink, so the test cannot go red for the right reason.

Giving `main_with_sources_on` a `links: Option<&LinkSink>` parameter would make the test possible. It would also change
callers T5b does not name: `:1856`, `:3575`, `:3688`, `:3713` and `:4936`, plus `main_with_sources` and its callers
`:1838` and `:4703` if that function gains the parameter too. Adding the book's code and the sink to
`absorb_zybooks_book` breaks `:4766` and `:4779`. In each case T5b stops under condition 8 (or 6) partway through the
engine chain's last task.

**Fix.**
- Leave `absorb_zybooks_book` as it is. Fill zyBooks links in `fetch_zybooks_into` at `:746-747`, where `code` and
  `payload` are both in scope, right after `absorb_zybooks_book` returns `Ok`. Links are then still taken only after
  the parse.
- Give `main_with_sources_on` a `links: Option<&LinkSink>` parameter, beside `completions` and in the same way (`None`
  means the run owns its sink), and name its four test callers (`:3575`, `:3688`, `:3713`, `:4936`) as updated with
  `None`. `main_with_sources` keeps its signature and passes `None`.
- Add to T5b's "Other releases" that v0.4.4's T4b also threads a store through these wrappers (v0.4.4 plan `:459-466`),
  so `integrator` keeps both parameters.

---

## Minor

### M1. Under U4 "varies", the U6 fold has nowhere safe to put `*.vhlcentral.com`

**Where.** R2's quoted line ("sites.rs's rows' `hosts` replace `links::HOMEWORK_HOSTS` … it adds that `*.vhlcentral.com`
is an opening pattern only"). §4 T2, its U6 bullet and its U4 bullet. Stop condition 10.

**Conflicts with.**
- Spec U4 (`spec:623`): the wildcard is "for opening only … the password hosts stay as they are".
- `sites.rs`'s `hosts` are the exact login hosts that the password rule reads (v0.4.4 plan `:323`, and `url_allowed` at
  `:376`).

**Failure scenario.** T0 finds VHL's host varies, and later v0.4.4's table lands. There are two ways it goes wrong:
- A literal fold drops `*.vhlcentral.com`. T2's held U4 case then fails, and the lane stops under condition 10.
- v0.4.4's implementer reads R2's "adds that `*.vhlcentral.com` is an opening pattern" and puts it into `SITES`' VHL
  `hosts`. That widens where a VHL password may be posted.

**Fix.** R2 and T2 both say this: under U4 "varies", `links.rs` keeps `*.vhlcentral.com` as its own opening-only extra
beside `sites.rs`'s rows, and `SITES` is unchanged.

---

## For Quinn

Nothing new. The three questions in §12 were answered on 2026-12-02 (I1). The plan records them; it does not ask them.

## Cites spot-checked (44), all as the plan states them

- `coursework.rs`: `:912-915`, `:919`, `:1053-1062` (`completions` at `:1061`), `:1090-1098` (VHL arm at `:1097`),
  `:1183-1186`, `:1915-1965` (the collect-cloud call at `:1926-1935`, `sync_coursework_with_done` at `:1949`),
  `:4021-4024`, `:4799`, `:4827`.
- `ingest.rs`: `:1127`, `:1222-1249`.
- `cloudmodel.rs:1145`; `cloud_contract.rs:620`, `:639`.
- `vhl.rs`: `:305`, `:589-618`, `:879`. `zybooks.rs`: `:340`, `:738-744`, `:909`.
- `surface.rs`: `:89`, `:762`, `:819`, `:2253`, `:3782`.
- `journal.rs`: `:315`, `:378`, `:416`.
- `ui_shell.rs:300` (73); `main.rs:181`, `:270`; `app/src/lib.rs:15`; `engine/src/lib.rs:88`, `:96`; `state.rs:61`.
- `open_folder.rs:176-186` (the tests); `handler_test.ts:134-147`; `ci.yml:170-172`.
- `rules.rs:1436-1442`; `approvals.rs:43`; `commands.rs:149`; `sync.rs:1487`; `passes.rs:259`;
  `entitlement_gate.rs:323`.
- `router.js:58-90`; `lockin.js:136-139`, `:247-328`; `details.js:166-167`; `wizard.js:752-755`, `:783`, `:813`;
  `engine/src/mail/tests/mod.rs:13-17`.
- `CLAUDE.md`: `:131-135`, `:139-140`, `:142-143`, `:153-154`, `:168`, `:187-195`. `HANDOFF.md`: `:25-29`, `:39-42`,
  `:67-68`.
- The two agent files' descriptions.
- v0.4.4 plan: `:202-203`, `:254-257`, `:323`, `:357-379`, `:459-466`. v0.4.6 plan: `:379-380`, `:845-862`.
- Commits `c6a3fca3`, `1093303a` and `4c393ddf`.
