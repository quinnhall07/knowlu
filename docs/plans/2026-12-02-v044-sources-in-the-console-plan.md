# v0.4.4: sources in the console — the plan

**Size: Contract.** It executes `docs/specs/2026-12-01-sources-in-the-console-design.md` ("the spec"). Quinn answered
the spec's nine questions on 2026-12-02, each as recommended; each answer is recorded under its question (spec
`:1550-1631`). This plan re-asks none of them.
**Status.** Reviewed twice, 2026-12-02. Round 2 (`docs/reports/2026-12-02-v044-plan-rereview.md`, PASS with six Minor findings) is
applied by its author ("What round 2 changed", at the end); there is no third review, and `contract-reviewer` reads each
contract-list diff when its task is built. One question was with Quinn (P1); changed 2026-12-02: Quinn answered it, and both §11 questions are answered. Draft r2 was written by `planner` on branch `docs/v044-plan`, cut from `origin/main` at
`84b60c85`. Round 1 (`docs/reports/2026-12-02-v044-plan-review.md`, FAIL: three Important and seven Minor findings,
plus a fact-check of the cites) is applied; "What round 1 changed", at the end, gives one line per finding.
**Citations.** Every `path:line` was read in this worktree at `84b60c85`. Where a line has moved since the spec
(written at `d550ea45`), this plan gives the new line. `origin/main` has since moved to `d3374b64` (#112, #116, #121,
#123, #124). By round 1's fact-check (`git diff --stat 84b60c85 origin/main`, not re-run here: no shell), no code file
changed, CLAUDE.md's contract list moved from `:136-138` to `:138-140`, and the CLAUDE.md lines at `:104` and `:107` and
the roadmap lines cited here did not move. Anything I could not confirm is marked `unverified`, and §10 lists each one
with the check that settles it.
**The two steers of 2026-12-02**, as the dispatch gives them: "It should be noted; nothing we do waits on accounts.
There are no users UNTIL the pilot, so our focus should be implementing fast." and "In fact, going forward, can we just
forget about terms of service, privacy policy, and specific wording? I just want to make the product how I want and
make it well. Then, before the pilot, we can work out what needs to be updated." P1 says what this plan does with them.

## 0. In one page

- **What students get** (spec §1): Settings → Sources lists zyBooks and VHL with their state; "Sign in again" and "Add"
  save a login from Settings; a site that stops letting Knowlu in raises a heads-up on Settings and in the Status list;
  a class page lists the sites its work comes from. Nothing on Windows changes because of the Mac seams.
- **What changes from the spec:** nothing waits for a signature any more. The credential interface, the Mac seams,
  the new comment lines in a new vault's config, the gated URL opener and the widened password-field guard all ship in
  v0.4.4 (P1). That was the controller's reading; whether any build waits for Draft A or Draft C was with Quinn, so
  the guard and the login panel were to be built last and merged after the answer (P1, §2). *(Changed 2026-12-02: Quinn answered, and no build waits for either signature; see P1.)* No task edits the terms or the
  privacy page. §9 lists every signed or published sentence this release
  makes stale, for one pass before the pilot.
- **Starts today:** T0, R0 (two records the steers change, docs only) and the two wrong-password checks C17 and C18
  (main session), then T1, T2a, T2b, T4a and T10a in parallel (§2).
- **Waits for Quinn's word:** three steps (§8). None moves money or touches production.
- **Quinn's questions:** two (§11). *(Changed 2026-12-02: both answered, each under its question.)*
- **The live proof needs live courses,** so it should run before mid-December finals (P15).

## 1. The plan's decisions

Each is numbered so the review can cite it, with its reason and one recommendation.

**P1. Nothing waits on a signature, a notice or a published sentence.** *(The controller's reading of the steers; one
question on it was open with Quinn, below. Changed 2026-12-02: Quinn answered it, below.)* Drafts A (the Mac), C (onboarding and the
school sign-in) and E (the relay re-cut) are parked; Draft D is signed (Amendment 2026-11-21d: PR #112, merged on
2026-12-02 as `b18cdccd`). `HANDOFF.md:35-36` still calls it unsigned, in this worktree and on `origin/main` alike,
since HANDOFF has not changed since `84b60c85`; PR #125 refreshes HANDOFF §1, which records the signature. So, against
the spec:
- T4a starts now. (Quinn already answered Q2 yes, spec `:1566`.)
- T10a, T10b and T10c are no longer held for Draft A (spec D12, `:978-990`).
- D9.2's two comment lines ship in v0.4.4 (the spec held them for Draft A, §3 item 9, `:1083-1084`).
- D11 item 3, the gated URL opener, rides T8 (the spec made it conditional, `:964-965`).
- The password-field guard is widened in T9b in the words Quinn took in Q3 (`:1569-1573`), not after Draft C.
- No task edits `site/terms.html` or `site/privacy.html`.

*Why Draft A can be set aside:* Quinn's answer on the Mac amendment was "Sign as drafted (Recommended)" (spec `:972`),
its questions 1, 2, 4 and 5 were answered on 2026-12-02, and its signature waits only on one wording check
(`:1630-1631`). A wording check is what the second steer parks. *The cost:* constraint 10 ("Mac needs its signed
amendment before its first line of work", roadmap `:552-554`) is not followed. No Mac build is offered (spec D8.4,
`:812-814`), so no student sees a Mac; §9 lists the signature as owed. **Recommend:** as above.

*Open with Quinn (asked 2026-12-02, unanswered; changed 2026-12-02: answered, below):* whether any build waits for Draft A or Draft C to be signed. This
decision applies the controller's reading, that neither gates anything. Until Quinn answers, T9b step 2 (the
password-field guard) and T9a's login panel are built last and merged into the lane only after the answer (§2);
everything else goes ahead on this reading. PR #125's `HANDOFF.md` §1 holds the same two pieces. If the answer is that
they wait for Draft C, the panel, the guard, the live proof and the lane PR wait for its signature, and P15's date is
at risk.

**Changed 2026-12-02: answered.** Asked which holds for the two unsigned amendment drafts, A (the Mac) and C (school sign-in): Quinn, 2026-12-02: "Build on my rulings, sign later (Recommended)", whose description read: "v0.4.4's sign-in panel and the Mac work are built and merged on what you have already ruled. Both amendment texts are written and signed in the pre-pilot pass." So no build waits for Draft A or Draft C to be signed, and this decision's reading stands: the login panel (T9a), the guard's widening (T9b step 2) and the release are built and merged without waiting, and the "merged after the answer" holds in §0, §2 and T9 below are lifted. Both drafts are written and signed in the pre-pilot pass.

**P2. The guard says Quinn's words.** T9b's widened test states, in its doc comment and its failure message, the rule
Quinn took in Q3: "password fields only for homework-site logins in the site table: setup's two and Settings' one;
never a school password" (spec `:1569-1570`).

**P3. CLAUDE.md's contract list gains `engine/src/credstore.rs` and `engine/tests/site_table.rs`** (Q1, spec
`:1555-1559`) in T0, the lane's first commit, so both files are on the list from their first line. The lane PR shows the
edit to Quinn.

**P4. `account.rs`'s next turn is v0.4.4's.** Constraint 4 queues v0.4.2's privacy bump and C1 before v0.4.4 (roadmap
`:521-525`). Both are privacy and terms work the second steer parks (`HANDOFF.md:37-38` lists them as left before
v0.4.2's tag). So T8 does not wait for them. One change at a time still holds: if either is unparked and merges first,
T8 rebases on it; otherwise it rebases on T8. HANDOFF's follow-up (a), the `google-connect` 503 reading in
`account.rs`, was to ride B2's turn (`HANDOFF.md:47-48`); T8 does not take it, so T8's diff is D11 alone and its review
stays narrow. It can be its own small turn after T8. **Recommend:** as stated.

**P5. One lane branch, built now, merged once the v0.4.3 tasks it builds on are merged to `main`.** Asked of Quinn on
2026-12-02: whether finished work waits for a v0.4.2 release.
Quinn, 2026-12-02: "Merge as it passes, tag later (Recommended)"
So finished work merges to `main` on green CI and a passing review, no task waits for any tag, and every tag is still
asked of Quinn; PR #125 marks the roadmap's constraint 2 (`:516`) to say so. The lane `feat/v0.4.4-sources` is cut
from `main` today; every task merges into it; `integrator` rebases it once v0.4.3's T12, T13 and T4 (and T15, if it
merges first) are merged to `main` (P13, §2) and opens one PR. T1 may merge to `main` early, since it only adds tests
of today's behaviour (spec `:1383`). R0 records in v0.4.3's note and the M-03 plan that their tasks no longer wait for
a tag or for Draft A; PR #125 does the same for `HANDOFF.md` and the roadmap.

**P6. Stubs first, so no two parallel tasks share a file.** T2b and T4a would each add one line to
`engine/src/lib.rs` in the same wave. T0 adds both `pub mod` lines and the two files, each holding one doc line.

**P7. `cloudmodel::resolve(vault)` keeps its signature; the run and Add read the session through the store they are
given.** D7.3 makes the session read take the store as an argument (spec `:698-702`). But `resolve(vault)`
(`engine/src/cloudmodel.rs:164`) is called from `sync.rs`, which is on the contract list (`:1562`, `:2549`), and from
`cli.rs:381`, `:1026`, `enrich.rs:314` and `ingest.rs:1219`; and `engine/tests/sync_contract.rs:3002` finds the literal
`let cloud = crate::cloudmodel::resolve(vault).ok();` in `ingest.rs`. So T4b adds a sibling, `resolve_with(vault,
store)`, which `resolve` wraps with this system's store. `sync.rs` and the pinned literal do not change. One more
caller moves: `engine/src/coursework.rs:1923`, inside `main_with_sources_on`, is the run's own
`crate::cloudmodel::resolve(vault).ok()`, which chooses between `collect_cloud` and `collect`. T4b makes it
`resolve_with(vault, store)` with the run's store, so a test's fake store decides the path (T5); T7's Add does the same
(T7). No other caller of `resolve` exists in `engine/` or `app/` (searched).

**P8. Wrappers keep every existing test call as it is** (the spec leaves the shape to the plan, `:700-702`,
`:953-954`):
- `main_with_sources_on` (`engine/src/coursework.rs:1862`; called at `:3575`, `:3688`, `:3713`, `:4936`) wraps a new
  private sibling that takes the store;
- `collect` (`:1696`; nine test calls, at `:3164`, `:3187`, `:3207`, `:3235`, `:3265`, `:3295`, `:3322`, `:3378` and
  `:3389`) wraps a sibling that also returns each row's `RowOutcome`. Its one production call (`:1936`, inside
  `main_with_sources_on`) calls the sibling, since the run needs the outcomes and the store. The spec's list
  (`:700-702`) is short by the same four test calls;
- `discover_json` (`:1603`; called at `engine/src/main.rs:585` and `coursework.rs:3939`, `:4009`) wraps
  `discover_json_with(…, store)`;
- `account::delete_local_data` (`app/src/account.rs:1730`; called at `app/tests/account.rs:934`, `:1079`, `:2794`)
  keeps its six arguments and wraps a sibling that also takes the targets the config names.

**P9. Where the moved Windows code lives.** The trait and this system's store live in the engine (`credstore.rs`), so
the Windows bodies they call must be engine code too. They go into `wincred.rs`, the engine's one Windows credential
module: the bodies of the app's `write`, `exists` and `delete` (`app/src/credentials.rs:25-65`) move there, beside
`read_credential` (`:145`), messages byte for byte. (`wincred.rs`'s header says "all platform-specific code in this
project lives here", `engine/src/wincred.rs:3-5`. That line was carried over from the Python docstring and is already
untrue, since `app/src/credentials.rs`, `account.rs`, `report.rs` and `tray.rs` hold Windows-only code, so it is not
this plan's reason.)
`credstore.rs` holds the trait, this system's store and the stub. The trait's `read` returns a `Credential` on every
system, so `Credential` and `Secret` (`wincred.rs:62`, `:85`) move to `credstore.rs` and `wincred.rs` re-exports
them; every path in use today still resolves (for example `knowlu_engine::wincred::read_credential` in
`app/tests/credentials.rs:32`). `contract-engineer` may split it another way if `wincred.rs`'s tests pass unedited.

**P10. Only "not found" is a missing login.** `read_credential` answers `CredError::NotFound` for every failure of
`CredReadW`, whatever the code (`wincred.rs:158-164`); 1168 is the ordinary missing credential (`:108-109`). The spec
makes `NotFound` a raise (D5.3, `:529`). This plan reduces `NotFound` with code 1168, and `Blob`, to `NoLogin`, and
`NotFound` with any other code to `Failed`, the spec's row for "any other credential-store error" (`:532`): nothing is
raised and the warning line is unchanged. *Why:* another code (no logon session, a locked store) does not prove that a
login is missing, and that row's own rule is that an unproven login problem raises nothing. **Recommend:** this; if the
reviewer prefers the spec's wording, nothing else changes.

**P11. Three more `implementer` tasks run at high.** The dispatch's map puts `implementer` at medium, and at high where a
silent error could leak a credential or move money; T4b, T5 and T7 are high. By the same rule this plan also puts at
high: T2b (`sites.rs` holds the hosts a password may go to, and the matcher D2.1 uses); T3 (D2.1 keeps VHL's password on
VHL's hosts); T6 (the wizard's credential save and move, and a new vault's config bytes). T10b and T10c stay at medium:
neither touches a credential, and a wrong engine file name fails the build loudly ("a missing file is a hard error",
`app/build.rs:15-21`). If T10c carries v0.4.3's T16 (T10c's row), that half keeps the M-03 plan's own builder,
`contract-engineer` at xhigh.

**P12. v0.4.4's page checks go in a new test file.** `sources.js`'s page tests live in `app/tests/ui_sources_mail.rs`
(`:15`) and the class page's in `app/tests/ui_classes.rs`, which v0.4.3's T13 and T4 touch. T9b writes v0.4.4's checks
in a new `app/tests/ui_sources_sites.rs`, plus the two edits the spec names in `app/tests/ui_settings.rs` and
`app/tests/ui_shell.rs`.

**P13. T7 does not wait for v0.4.3's T12.** Both add commands to one line, `app/src/main.rs:270`, and both move the
console count, 73 today (`app/tests/ui_shell.rs:300`). The lane merges after v0.4.3's T12 is merged to `main` anyway
(P5), so `integrator` resolves that one-line conflict at the rebase and recounts by script. T9a does wait for v0.4.3's
T13, T4 and (if it merges first) T15, on `main` or on their reviewed branches (§2), because there the overlap is real code in `sources.js` and `class.js` (spec D6.2, `:646-651`).

**P14. `app/tests/credentials.rs` gets the Credential Manager lock.** It writes and deletes real entries (`:29`, `:39`)
and holds no `CREDMAN_LOCK`; the three files that do are `app/tests/account.rs:204`, `onboarding.rs:250` and
`scheduler.rs:84`. CLAUDE.md requires it. T4a adds its round trip to that file, so T4a adds the lock.

**P15. The live proof needs live courses.** Proofs on a live course run this term, before finals in mid-December
(constraint 14, roadmap `:561-566`). Steps 3 and 4 of §5 need items to arrive from zyBooks and VHL. So the build aims to
finish in time for that, and the proof's path leaves out T10c (§2). If it does not, those two halves wait for the
spring term and the PR says so.

**P16. No new dependency for D2.1.** The URL rule parses with `ureq::http::Uri`, which `ureq` 3.4.0 re-exports
(`ureq-3.4.0/src/lib.rs:541`). The engine adds no crate (`engine/Cargo.toml:28-57`).

**P17. An existing test already pins discovery's no-target bytes.**
`discover_json_with_no_vault_and_no_targets_is_the_empty_shape` (`coursework.rs:3937-3941`) pins
`{"errors": [], "vhl": [], "zybooks": []}` and has no `cfg`. Today it would fail off Windows, where the stub answers with
an error even with no targets (`:1678-1689`). T1 adds no second pin. After T4b it passes on every system, and T4b's
off-Windows pin covers the one-target case instead (D7.4).

**P18. D9.2's comment lines move from T10b to T6.** The spec gave them to T10b, behind Draft A (spec `:1321`). With no
hold left (P1), T6 already rewrites the same lines of `scaffold.rs` (`:558-613`) and the same pin in
`app/tests/scaffold.rs`, so `scaffold.rs` keeps one writer in this release and T10b never touches it. The words live
once, in `sites::CONFIG_COMMENT` (T2b), as D9.2 asks (spec `:845-846`).

**P19. A console command is a thin wrapper over a testable function.** The existing commands take
`State<'_, ConsoleState>` (vault and data folder, `app/src/state.rs:53-59`) and `State<'_, Scheduler>`
(`app/src/commands.rs:540`) and hand them to an `_inner` function (`:408`, `:546`). T7's three commands follow that
shape, so `app/tests/sources.rs` calls the inner functions with a scratch vault, a fake store and an injected discovery
answer (D3.5's check, passed in as a function), and no test starts Tauri or the engine.

## 2. Waves

No two tasks in one wave edit the same file. A task starts when everything in its "after" column has merged into the
lane.

| Wave | In parallel | After | Notes |
|---|---|---|---|
| 0 | T0; R0; checks C17 and C18 | nothing: **today** | All main session. T0 is one commit on the lane; R0 is one docs-only commit on `main` |
| 1 | T1, T2a, T2b, T4a, T10a | T0: **today** | T2a and T2b work against the API fixed in T2b's row and merge together |
| 2 | T3, T6, T8 | T3: T1, T2a, T2b. T6: T1, T2b, T4a. T8: T2b, T4a | |
| 3 | T4b; T10b | T4b: T3, T4a. T10b: T10a, T6 | `coursework.rs` takes one task at a time. T10b follows T6 because both edit `app/tests/onboarding.rs` |
| 4 | T5 | T4b, C17, C18 | |
| 5 | T7; T9b step 1, then T9a's site rows and class page | T7: T5, T6, T10b. T9b step 1 and T9a: v0.4.3's T13 and T4 (and T15, if it merges first) merged to `main`; until they are, the reviewed branches that carry them (`feat/v043-records-settings`, `feat/v043-read-model`), rebasing onto `main` when they land | T9b step 1 and T9a may start in any earlier wave: no other v0.4.4 task touches their files, and no task waits for a tag (P5) |
| 6 | The T9 branch's rows merge into the lane | T9b step 1, T9a's rows, T7 | Not the login panel or its checks |
| 7 | T9a's login panel (with step 1's checks of it), then T9b step 2; and T11 | Panel and step 2: wave 6, built last. T11: T7, T8, wave 6, T10b | The panel and the guard are built while Quinn's answer on Drafts A and C is awaited, and merge into the lane only after it (P1). *(Changed 2026-12-02: the answer is in, no hold remains.)* T11 does not wait for T10c |
| last | The live proof, then the lane PR, then the tag | T11; the panel and step 2 merged | The tag is Quinn's word (§8). T10c is not on this path |
| beside | T10c, then the required check | T10c: T7, T8, T10b, and v0.4.3's T16 if it is on `main`; if it is not, T10c carries it (T10c's row). The check: T10c green on `main`, and Quinn's go (§8) | T10c joins the lane PR if it is green before that PR opens. If not, it follows as its own PR, and the tag does not wait for it |

**The longest chain** is T0 → T2a/T2b → T3 → T4b → T5 → T7 → the T9 rows → T9a's login panel → T9b step 2 → Quinn's
answer on Drafts A and C (P1; answered 2026-12-02, no longer a step) → the live proof. No step on it waits for a tag (P5). T11 runs beside the panel; T10c is
off the chain.

**Files that force an order.**
- `engine/src/coursework.rs`: v0.4.3's T16 if it lands first (attributes only: `#[cfg_attr(not(windows), allow(dead_code))]` on eight
  items, which T4b removes with its `cfg` removals; the M-03 plan's change 2), T1 (test module only), T3, T4b, T5.
- `engine/src/sites.rs`: T0 (stub), T2b, T5.
- `engine/src/lib.rs`: T0 only.
- `engine/src/credstore.rs`: T0 (stub), T4a.
- `engine/src/zybooks.rs`: T4b (one attribute), T5 (one branch and its test).
- `engine/src/mailreconcile/rules.rs`: T3 (one test).
- `app/src/lib.rs`: T4a (line 6), T7 (one `mod` line).
- `app/src/main.rs`: T10b (`:124`), T7 (the console list, `:270`); v0.4.3's T12 meets T7 at the rebase (P13).
- `app/src/scaffold.rs`, `app/src/onboarding.rs`: T6 only; then v0.4.6's T-02, T-03, T-05 (spec `:1349-1350`).
- `app/src/account.rs`: T8 only (P4).
- `app/tests/scaffold.rs`: T1, T6.
- `app/tests/account.rs`: T8, T10c.
- `app/tests/onboarding.rs`: T6 (two tests), T10b (the engine path line), T10c (`cfg` gates).
- `app/tests/scheduler.rs`: T10b (engine path lines), T10c (`cfg` gates).
- `app/tests/bundle_config.rs`: T10b (one new test), T10c (one `cfg`).
- `app/tests/sources.rs`: T7, T10c (checked; edited only if the first macOS run finds a gap).
- `app/tests/ui_shell.rs`: T7 (the count), T9b step 2 (the guard); v0.4.3's T12 at the rebase.
- `app/tests/ui_settings.rs`: v0.4.3's T13, T9b step 1.
- `app/static/js/carried/sources.js`: v0.4.3's T13, T9a, then v0.4.6's T-05.
- `app/static/js/pages/class.js`: v0.4.3's T4, v0.4.3's T15 if it merges first, T9a.
- `.github/workflows/ci.yml`, `engine/tests/workflows.rs`: v0.4.3's T16 (or T10c, carrying it), T10c.
- `engine/tests/sync_replay.rs`, `engine/tests/starvation.rs`, the test modules of `engine/src/calfeed.rs` and
  `engine/src/eventroster.rs`: v0.4.3's T16, or T10c only if it carries T16. No other v0.4.4 task.
- `app/src/commands.rs`: v0.4.3's T12 and T15, T10b (one message); different hunks, rebased by `integrator`.

**v0.4.3's T15 and T16.** v0.4.3's note held T15 for Draft D and T16 for Draft A
(`docs/specs/2026-12-01-v043-shown-design.md:402-419`), and the M-03 plan T16 is built from holds itself the same way
(`docs/plans/2026-12-01-v043-m03-macos-engine-job-plan.md:8`, and its stop condition at `:107`). Draft D is signed, so
T15 is v0.4.3's to schedule. Draft A gates nothing now (P1), and R0 writes that into both documents, so T16 can ride
v0.4.3. If T16 is still not on `main` when T10c is otherwise ready, T10c carries it rather than wait (T10c's row).
Either way, nothing on the proof's path waits for T16.

## 3. Tasks

Agents and efforts follow the dispatch's map; nothing delegated runs on Fable. `reviewer` is Opus 5.5 at high,
`contract-reviewer` Opus 5.5 at xhigh. Each task's report shows its new tests failing before the change and passing
after, and the workspace gate (`cargo build --workspace`, `cargo test --workspace`, 0 warnings but the accepted `.rsrc`
line, the three ignored tests still three). Every implementer runs tests in the foreground.
"On the list" means CLAUDE.md's contract list as T0 leaves it.

### T0. The lane and the stubs — main session

- **Change.** Cut `feat/v0.4.4-sources` from `main`. One commit:
  - `CLAUDE.md`, the contract list, found by its heading "**The contract list**" (`:136-138` at `84b60c85`;
    `:138-140` on `origin/main` at `d3374b64`, by round 1's fact-check): `credstore` joins the brace list after
    `wincred`, and `engine/tests/site_table.rs` joins after "the oracle/sync/entitlement tests". Nothing else in the
    file changes.
  - `engine/src/lib.rs`: `pub mod sites;` after `pub mod vhl;` (`:61`), and `pub mod credstore;` (no `cfg`) before the
    `#[cfg(windows)]` of `wincred` (`:156`).
  - `engine/src/sites.rs` and `engine/src/credstore.rs`: one `//!` line each.
- **Files.** `CLAUDE.md` (a rule: Quinn's word given, Q1); `engine/src/lib.rs` (not on the list); `credstore.rs` (on the
  list from this commit); `sites.rs` (not on the list, by D2, spec `:246-248`).
- **Test.** The workspace builds with 0 warnings.
- **Who.** The main session: it fits one screen and `CLAUDE.md` is not a subagent's to edit. `contract-reviewer` reads
  it with T4a's diff.
- **The one exception to "no agent but `contract-engineer` edits it"** (the contract list's own heading line in
  CLAUDE.md). T0 writes `credstore.rs`'s single `//!` line in the same commit that puts the file on the list. It is a
  stub with no code. `contract-engineer` writes every line after it (T4a), and `contract-reviewer` reads the stub with
  T4a's diff. The commit message and the lane PR say so, so a later reader of that rule finds the reason beside it.

### R0. The two v0.4.3 records the steers change — main session, docs only, today

- **Why.** Two documents on `main` still hold work this lane builds on. v0.4.3's note holds its tasks until v0.4.2 is
  tagged (`docs/specs/2026-12-01-v043-shown-design.md:395-400`) and T16 for Draft A (`:405`, `:417-419`), and the M-03
  plan T16 is built from holds it the same way (`docs/plans/2026-12-01-v043-m03-macos-engine-job-plan.md:8`, `:107`).
  PR #125 covers the rest, and R0 does not repeat it: `HANDOFF.md` §1's refresh, the note
  `docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md`, and dated markers in the roadmap
  (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md`: constraints 2 and 4, the v0.4.2 to v0.4.5 rows, §5.8, §5.12 and the
  drafts table), which lift the gates on the v0.4.2 and v0.4.3 rows.
- **Change.** One docs-only commit on `main` (docs-only merges ship in no tag, constraint 2, roadmap `:515-516`). Each
  edit is found by its heading and gives Quinn's two steers of 2026-12-02, and Quinn's answer in P5, as its reason:
  - v0.4.3's note, §4 "What can be built now, and what waits": its tasks merge to `main` as they pass review, not held
    until v0.4.2 is tagged (P5). T16 no longer waits on Draft A (P1, the controller's reading). It rides v0.4.3 if it
    is ready; failing that, v0.4.4's T10c carries it.
  - The M-03 plan: its "Waits on draft A" status line and its "Draft A is not signed. Do not start." stop condition
    no longer apply.
- **Before writing,** read each file on `origin/main`, not in this worktree, after PR #125 if it has merged. If a
  record already says the same, leave it and cite it.
- **Who.** The main session: it records Quinn's own steers and answer, not a new ruling, and it fits one screen.
- **Files and test.** The two documents above. None on the list. No test: documents only.
- *Changed 2026-12-02:* Quinn's answer on Drafts A and C (P1) has since been written as dated lines into v0.4.3's note (§4) and the M-03 plan (status block, stop condition) by the docs commit that recorded that day's answers; that part of R0 is done. The tag-hold half (P5) is as R0 says, read against `origin/main` before writing.

### C17 and C18. How the two sites answer a wrong password — main session, today

The spec's §7 items 17 and 18 (`:1427-1438`), run before T5 is dispatched.
- Save a deliberately wrong password, with the main session's own test username, under a scratch target that is not a
  profile's. Run `knowlu-engine coursework-discover --zybooks-target <that target>` once, and the same with
  `--vhl-target`. Delete both scratch targets. Read no secret; record only the error lines, in the lane's ledger.
- zyBooks: a line `zybooks: zybooks signin rejected (...)` (`zybooks.rs:670`) means T5 goes ahead as written. VHL: a
  line naming the missing schools list (`vhl.rs:509-512`) means the same.
- A line that names an HTTP status is a stop (§6): the plan says how T5 classifies that status before T5 starts.
- One attempt per site, no retry: repeated wrong passwords can lock a test account.

### T1. The pins — `test-writer` (Opus 5.5, high); `reviewer`

- **Change.** Tests only. Each must pass on `main` unchanged.
  1. `app/tests/scaffold.rs`: the whole bytes of `ingest_yaml` (`app/src/scaffold.rs:496`), comment lines included,
     for five plans: zyBooks alone without and with one mapping and one ignore code; VHL alone with one section; both;
     neither. Plus the refusal text for a control character in a zyBooks course and in a VHL label (the field names at
     `scaffold.rs:589`, `:608`).
  2. New `engine/tests/coursework_names.rs`: through `main_with_sources` (`coursework.rs:1848`, public) with injected
     fetchers (`Fetcher`, `:664`), the run's steps for a vault with both blocks and for one with no `coursework:` block:
     `zybooks`, `vhl`, `sync` in both (today's pin for the first is at `:3654`). And `redact`'s output (`:846`,
     public) for each site on one sample config.
  3. `engine/src/coursework.rs`'s test module: `coursework_request` (`:945`, `pub(crate)`) names `zybooks` and `vhl`
     (`:950`, `:957`).
- **Not added, with reasons.** Discovery's no-target bytes are already pinned (P17). `FEEDS`' order is pinned by T3's
  new test, since `FEEDS` is not moved by any task (spec D1.2, `:138`).
- **Files.** The three above; none on the list.

### T2a. The table's test — `contract-engineer` (Opus 5.5, xhigh); `contract-reviewer`

- **Change.** New `engine/tests/site_table.rs`, D2 as the spec lists it (`:203-219`), against the API in T2b's row:
  - each row with a login: its `id`, its exact hosts (`*.zybooks.com`; `www.vhlcentral.com`, `m3a.vhlcentral.com`) and
    its login labels ("zyBooks email", "zyBooks password"; "VHL email", "VHL password", as `app/static/js/wizard.js:81-82`
    has them), as literal lists;
  - the pattern grammar and the relay's matching cases (`docs/specs/2026-09-17-c5-relay-fetch-design.md:224-275`,
    `:273-274`);
  - `url_allowed`, the relay's one-URL rule (`:239-247`): refuses `http://`, a port other than 443, userinfo, an IP
    literal, a non-ASCII host and `evilvhlcentral.com`; accepts VHL's default base and the same with `:443`;
  - each `id` is lowercase ASCII letters and digits, unique, never `session`;
  - the rows with a reader are exactly `zybooks` and `vhl`;
  - each reader row's `id` equals its parser's `created_by` literal and uid prefix, read as text from `zybooks.rs`
    (`:294`, `:310`, `:396`) and `vhl.rs` (`:257`, `:277`, `:326`), as `engine/src/mailreconcile/rules.rs:1440-1442`
    already does;
  - every host the readers call, as written in code, matches its row: `SIGNIN_URL` and `BASE` (`zybooks.rs:34-35`),
    VHL's default base (`coursework.rs:795`, `:1096`, `:1664`);
  - every site the wizard offers (its `wiz-zy-*` and `wiz-vhl-*` fields, `wizard.js:81-82`, read as text) is a row with a
    login.
- **Test first.** It is the test. It fails to compile against T0's empty `sites.rs`; the report shows that.
- **Files.** `engine/tests/site_table.rs` (on the list, Q1).

### T2b. The table — `implementer` (Opus 5.5, high, P11); `reviewer`, and `contract-reviewer` on the hosts and `url_allowed`

- **Added 2026-12-02 (v0.4.7 plan, R2; spec `docs/specs/2026-12-02-open-on-a-task-design.md`, D6).** If `engine/src/links.rs` exists on `main`, `sites.rs`'s rows' `hosts` replace `links::HOMEWORK_HOSTS`, and `engine/tests/task_links.rs`'s matcher cases must pass unchanged. The fold's edits to `links.rs` and `task_links.rs` are `contract-engineer`'s, and `contract-reviewer` reads them. If v0.4.7's T0 found VHL's dashboard host varies, `links.rs` keeps `*.vhlcentral.com` as its own opening-only extra beside `sites.rs`'s rows, and `SITES` is unchanged: its VHL hosts stay the two exact password hosts. T2b was already built when this line was added, so the fold falls to T5 or to whichever lane lands second.
- **Change.** `engine/src/sites.rs`: D1 (spec `:61-94`), D1.3, D2.1's rule and D9.2's words.
  - A `Site` row with the spec's fields (`:77-91`): `id`, `name`, `logo`, `hosts`, `login` (two labels, or none),
    `reader` (one of two, or none), `mapping_field`, `redact_allow`, `config_defaults`, `ignore_seed`,
    `always_stepped`, `feed_owns_notes`, `routes` (a `Route` of name and cover, empty for both rows). Two rows, filled
    with today's values; `redact_allow` points at `REDACT_ALLOW_ZYBOOKS` and `REDACT_ALLOW_VHL` (`coursework.rs:842-843`),
    which stay.
  - `SITES`, and `site(id)`.
  - `valid_host_pattern`, `host_matches`, and `url_allowed(site, url)` (D2.1, through `ureq::http::Uri`, P16).
  - `CONFIG_COMMENT`, D9.2's two lines (spec `:838-841`).
  - `config_block(site, indent, target, ignore, mappings)`: the `<id>:` block at `indent` spaces, nesting by two, in the
    scaffold's order (`scaffold.rs:561-612`). It quotes every scalar as `scaffold::yaml_scalar` does (`:484-489`) and
    refuses a control character with the field names the scaffold uses today, so T1's refusal pins hold (D1.3: a
    byte-pinned port, not a second emitter; `yamlemit` stays the one emitter).
  - **The API, fixed here so T2a and T2b compile together.** Derives and private helpers are T2b's; these names and
    types are not.
    ```rust
    pub struct Site {
        pub id: &'static str, pub name: &'static str, pub logo: &'static str,
        pub hosts: &'static [&'static str],          // patterns, as D2's grammar writes them
        pub login: Option<Login>, pub reader: Option<Reader>,
        pub mapping_field: &'static str,             // "courses" | "sections"
        pub redact_allow: &'static [&'static str],   // &REDACT_ALLOW_ZYBOOKS | &REDACT_ALLOW_VHL
        pub config_defaults: &'static [&'static str],// lines relative to the block's child indent, no '\n'
        pub ignore_seed: Option<&'static [&'static str]>, // None: the block has no `ignore:` line (VHL)
        pub always_stepped: bool, pub feed_owns_notes: bool,
        pub routes: &'static [Route],
    }
    pub struct Login { pub user_label: &'static str, pub pass_label: &'static str }
    pub enum Reader { Zybooks, Vhl }
    pub struct Route { pub name: &'static str, pub cover: &'static str }
    pub static SITES: &[Site];
    pub fn site(id: &str) -> Option<&'static Site>;
    pub fn valid_host_pattern(pattern: &str) -> bool;
    pub fn host_matches(pattern: &str, host: &str) -> bool;   // `host` already lowercased
    pub fn url_allowed(site: &Site, url: &str) -> bool;        // D2.1's one-URL rule, whole
    pub const CONFIG_COMMENT: &str;                            // D9.2's two lines, each ending '\n'
    pub struct MapEntry<'a> { pub key: &'a str, pub course: &'a str, pub label: &'a str }
    pub fn config_block(site: &Site, indent: usize, target: &str, ignore: &[&str],
                        mappings: &[MapEntry<'_>]) -> Result<String, String>;
    ```
    `config_block` writes `enabled`, `credential_target`, `ignore:` (only when `ignore_seed` is `Some`), the defaults
    and the mapping field, in the scaffold's order, and refuses a non-empty `ignore` for a row whose `ignore_seed` is
    `None`. The words its refusals use (`zybook code`, `vhl section` and the rest, `scaffold.rs:562-608`) live inside
    `sites.rs`, not in a `Site` field.
- **Test first,** in `sites.rs`'s test module: `config_block` for both rows, with and without mappings and ignore codes,
  at indent 2, equals the coursework lines of T1's pinned bytes, written out as literals; a control character is
  refused with its message. T2a's test passes.
- **Files.** `engine/src/sites.rs` (not on the list).

### T3. The engine reads the table — `implementer` (Opus 5.5, high, P11); `reviewer` and `contract-reviewer`

- **Change.** D1.2's engine rows (spec `:128-149`) and D2.1 (`:221-244`), in `coursework.rs`:
  - the account path's loop (`:1073`) runs over rows with a reader, and one function picks the reader by the row's
    `reader` (D1.4);
  - the local path's defaults (`:1702-1705`, `:1879`) are built from the same rows;
  - `redact` (`:846-851`) reads the row's `redact_allow`;
  - `coursework_request` (`:945-961`) takes `name` from the row's `id`; each reader keeps its payload key;
  - `write_mapping` (`:1460-1465`) takes the block and field from the row; an unknown id keeps today's error text;
  - discovery (`:1632-1671`) is one loop over reader rows, keyed by `id`, bytes unchanged;
  - the run's steps (`:1979`): every row with `always_stepped`, then every other row whose block is enabled;
  - **D2.1:** before any request and before the credential is read, VHL's `base_url` (`:795`, `:1096`, `:1664`) passes
    `sites::url_allowed`, or the run warns `vhl: base_url host not allowed; nothing changed` and discovery reports
    `vhl: base_url host not allowed`. `vhl.rs` is not edited.
  - `engine/src/mailreconcile/rules.rs`' test module: one test, `FEEDS` (`:87`) equals `blackboard` followed by the rows
    with `feed_owns_notes`, in table order.
- **Test first** (`coursework.rs`' test module), each with a listener on `127.0.0.1:0` that counts its connections:
  - a `base_url` on that listener is refused by the local path (`fetch_vhl`, `:777`), the account path (`collect_cloud`,
    `:1053`, with a client built by `cloudmodel::load` and `CloudClient::new`, both public, `cloudmodel.rs:116`, `:285`)
    and discovery with `--vault`, each with its named line, and the listener sees no connection. These three are
    Windows-only until T4b removes the `cfg` on the functions (`coursework.rs:711`, `:786`, `:1052`, `:1602`);
  - a 307 reply to the sign-in post is `Failed` and no request follows it: `vhl::login_and_fetch_dashboard`
    (`vhl.rs:589-618`, public) with its default opener (`:391-420`) against a listener that serves the form and answers
    the post with a 307 (spec `:1134-1138`);
  - T1's pins pass unchanged.
- **Moved to T4b:** "the credential is not read when the check refuses" needs a store that records reads, which exists
  only after T4b.
- **Files.** `engine/src/coursework.rs`, `engine/src/mailreconcile/rules.rs` (one test). Neither on the list.

### T4a. The credential interface — `contract-engineer` (Opus 5.5, xhigh); `contract-reviewer`

- **Change.** D7 items 1, 2, 4 and 5 (spec `:686-742`), and D3.3's guard (`:278-295`).
  - `engine/src/credstore.rs`: a trait with `read`, `write`, `exists` and `delete` by target; this system's store; the
    stub off Windows. The stub's `read`, `write` and `delete` fail with "credential store unavailable on this platform"
    as a kind of its own, never `NotFound`; its `exists` is false; nothing panics. `Credential` and `Secret` move here
    (P9). One error type exists on every system; on Windows every message is today's, byte for byte, and "no store" is
    a distinct kind. That error keeps `CredError::NotFound { target, code }` and `Blob` as they are today
    (`engine/src/wincred.rs:106-113`), adds the no-store kind as a variant of its own, and is public, so a test can
    construct any variant: P10's 1168 split and T5's fake store depend on that shape.
  - `engine/src/wincred.rs`: gains the Windows bodies of `write`, `exists` and `delete` from
    `app/src/credentials.rs:25-65`, with their messages ("credential write failed for …", "credential delete failed
    for …"), `CRED_PERSIST_LOCAL_MACHINE` (`:35`), the byte count of the UTF-16 blob (`:28-33`), and delete-of-missing
    as an error (`:58-59`). `read_credential` (`:145`) is unchanged. Its tests pass unedited.
  - `app/src/credentials.rs`: a thin front. `target_for`, `write`, `exists` and `delete` keep their names and
    signatures (`:17`, `:25`, `:44`, `:60`); the file's `#![cfg(windows)]` (`:7`) goes. It gains
    `is_own_login_target(target, id, session_target)`, D3.3's rule word for word: three `/` parts, `knowlu` first, the
    second passing `account::is_profile_id` (`app/src/account.rs:1120-1124`), the third equal to `id`, and not the
    vault's session target; otherwise a refusal that names the reason.
  - `app/src/lib.rs:6`: the `#[cfg(windows)]` goes.
  - `app/tests/credentials.rs`: a write, read, exists and delete round trip through the interface, with a generated
    target and a `Drop` cleanup, and the file gains the `credman_lock` include and its `CREDMAN_LOCK` (P14). The file
    stays `#![cfg(windows)]` (`:1`).
- **Test first.**
  - New `app/tests/credential_guard.rs`, pure, on every system: the guard accepts `knowlu/<a profile id>/<id>`, another
    profile's id included, and refuses each of the spec's cases (`:1157-1160`).
  - `credstore.rs`' test module, behind `cfg(not(windows))`: the stub answers as above.
  - The Windows round trip above. `wincred.rs`' tests pass unedited.
- **Files.** `engine/src/credstore.rs` (on the list), `engine/src/wincred.rs` (on the list), `app/src/credentials.rs`
  (on the list), `app/src/lib.rs`, `app/tests/credentials.rs`, new `app/tests/credential_guard.rs`. **Named and not
  edited:** `app/src/account.rs`, `app/src/updates.rs`, `engine/src/entitle.rs`, `app/Cargo.toml` (its Windows features
  stay as they are, `:95`).

### T4b. The engine's callers onto the interface — `implementer` (Opus 5.5, high); `reviewer` and `contract-reviewer`

- **Change.** D7 item 3 (spec `:696-706`) and D7.4's one wording change.
  - `coursework.rs`: the reads at `:718`, `:793`, `:1081`, `:1640` and `:1659` go through the store, passed as an
    argument through the wrappers of P8. The off-Windows stubs go (`:810-832`, `:1183-1196`, `:1678-1689`), and with
    them the `cfg(windows)` on `fetch_zybooks_into`, `fetch_vhl_into`, `collect_cloud` and `discover_json` (`:711`,
    `:786`, `:1052`, `:1602`). Every warning line keeps today's text: the error is printed with `{err}`, as now.
  - `cloudmodel.rs`: `session_token` (`:138-160`) reads through the store; its stub goes; `resolve_with(vault, store)` is
    added and `resolve(vault)` (`:164`) wraps it (P7).
  - `coursework.rs:1923`: the run's `crate::cloudmodel::resolve(vault).ok()` becomes `resolve_with(vault, store)` with
    the run's store (P7), so the store a test passes decides between `collect_cloud` and `collect`. T5's account-path
    test is what proves it.
  - `zybooks.rs`: the `#[cfg(windows)]` on `fetch_payloads` (`:737`) goes; nothing else in the file changes here.
- **Test first.**
  - Off Windows (`cfg(not(windows))`): discovery with a zyBooks target answers
    `{"errors": ["zybooks: credential store unavailable on this platform"], …}` (D7.4); a run with an enabled site warns
    `"<id>: fetch failed (credential store unavailable on this platform); nothing changed"` for each enabled site.
  - On every system: `coursework.rs:3937-3941` passes (P17); with a fake store that records reads, a `base_url` that
    D2.1 refuses reads no credential (moved from T3), on the local path, the account path and discovery.
  - On Windows: every existing test passes as it is.
- **Files.** `engine/src/coursework.rs`, `engine/src/cloudmodel.rs`, `engine/src/zybooks.rs` (one attribute). None on
  the list. **Named and not edited:** `engine/src/wincred.rs`, `engine/src/sync.rs`, `engine/src/ingest.rs`,
  `engine/src/cli.rs`, `engine/src/enrich.rs`.

### T5. Add's block writer, the sign-in signal and the read — `implementer` (Opus 5.5, high); `reviewer` and `contract-reviewer`

Dispatched only after C17 and C18 have answered as expected.
- **Added 2026-12-02 (v0.4.7 plan, R2; spec `docs/specs/2026-12-02-open-on-a-task-design.md`, D6).** If `engine/src/links.rs` exists on `main`, `sites.rs`'s rows' `hosts` replace `links::HOMEWORK_HOSTS`, and `engine/tests/task_links.rs`'s matcher cases must pass unchanged. The fold's edits to `links.rs` and `task_links.rs` are `contract-engineer`'s, and `contract-reviewer` reads them. If v0.4.7's T0 found VHL's dashboard host varies, `links.rs` keeps `*.vhlcentral.com` as its own opening-only extra beside `sites.rs`'s rows, and `SITES` is unchanged: its VHL hosts stay the two exact password hosts.
- **Change.**
  - **Add's block (D4.2, D4.3).** `coursework::add_source_block(vault, id, target)`, beside `write_mapping`
    (`:1460`), reusing `find_key`, `block_end` and `child_indent` (`:1394-1430`) and `pystr::read_text` /
    `write_text` as `write_mapping` does (`:1457-1459`, `:1467`). It answers whether it wrote. The block is
    `sites::config_block`'s output at the coursework block's own child indent, inserted after that block's last
    structural line (not at `block_end`, which counts trailing filler, `:1413-1420`). `coursework: {}` becomes
    `coursework:`; any other value there is refused and nothing is written. With no `coursework:` block the file gains,
    at its end, a blank line, `CONFIG_COMMENT`, `coursework:` and the block, adding a final newline first if the file has
    none. A block that already exists is "nothing written". Not journaled: `config/` is not a note folder
    (`engine/src/ids.rs:23-24`).
  - **The signal (D5).** `source_issues::PREFIXES` (`:22`) gains `"login:"`. `SourceError` (`coursework.rs:63-73`)
    gains `NoLogin(String)` and `NoStore(String)`; its `Display` stays the message alone (`:75-83`); `collect` prints
    both as today's `"<id>: fetch failed (<text>); nothing changed"`; the comment at `:70-71` loses "a rejected
    signin". `sites::RowOutcome` is `Read`, `NoLogin`, `Refused`, `Failed` or `NoStore`. Both paths reduce each row
    they act on to one outcome: at the credential read (with P10's split of `NotFound`) and at the fetch. One function,
    `sites::apply_login_signal`, raises and clears by the table at spec `:527-535`, with the key
    `login:<id>:<device>` and `journal::device_name()` (`engine/src/journal.rs:74-82`), acting as `MAP_ACTOR`
    (`coursework.rs:1025`) with the run's `via` and `run_id`. Nothing else in the run opens or closes a `login:` item.
    A dry run does nothing.
  - **The words of the item (D5.4, `:587-591`).** Title: "<name> needs you to sign in again on <device>". Body, first
    line: "Knowlu could not sign in to <name>. Either the saved login has changed, the account signs in only through
    your school, the site has changed its sign-in page, or you have no class there right now. Settings → Sources has
    Sign in again." For a missing login: "No <name> login is saved on this computer." The implementer may tighten these;
    nothing waits on a reading (P1).
  - **zyBooks' refused sign-in (D5.3, `:537-555`).** `zybooks::signin`'s `success: false` branch
    (`zybooks.rs:668-672`) returns `NotLoggedIn` with the same text. Its test (`:1277-1289`) expects `NotLoggedIn` and
    still checks the password is absent.
  - **The read (D6.1).** `sites::status(vault, device, store)`, read-only: per row, `id`, `name`, `logo`, the login
    labels, whether the block exists and is enabled (the engine's own truthiness, `coursework.rs:1078`, `:1718`),
    whether a login is saved at the configured target (`exists`; the secret is never read), whether this computer's
    `login:` item is open, the other computers that have one (sorted by name, so two calls answer alike), and the
    `course` values under `mapping_field`.
- **Test first.** The spec's §4 bullets for Add's engine half (`:1141-1151`), the signal (`:1175-1201`) and the read
  (`:1203-1210`), including the account path's test with a fake store holding a session and no zyBooks login and an
  `api_base` listener that sees no connection; plus P10's two cases (code 1168 raises, another code does not).
  `engine/tests/surface_oracle.rs` passes unchanged. Three more:
  - **The account path is proved, not inferred.** `main_with_sources_on`'s store-taking sibling (P8) also takes the
    login-signal function; production passes `sites::apply_login_signal`, and each call names the path that made it
    (`collect` or `collect_cloud`). The account-path test passes a recording function that records each call and then
    forwards it to `apply_login_signal`. It asserts one call, from `collect_cloud`, `zybooks` → `NoLogin`, as well as
    the raised item. The raised item alone does not prove the path: had the session been read from the real store, the
    run would have taken the local path and raised the same item. This is the spec's "One function" seam
    (`:1194-1195`), and the local-path tests assert their path through it too.
  - **What the item never carries** (D5.4, spec `:604`): a refused sign-in in which the configured target, the saved
    username and the site's error text are each a unique marker. Neither the raised note nor the day's journal file
    holds any of the three.
  - `status` lists two other computers' items in sorted order, whichever was raised first.
- **Files.** `engine/src/source_issues.rs`, `engine/src/coursework.rs`, `engine/src/sites.rs`, `engine/src/zybooks.rs`.
  None on the list. **Named and not edited:** `engine/src/journal.rs`, `engine/src/write.rs`, `engine/src/surface.rs`
  (D5.5), `engine/tests/surface_oracle.rs`, `engine/src/vhl.rs`.

### T6. Setup reads the table — `implementer` (Opus 5.5, high, P11); `reviewer`

- **Change.** D1.2's setup rows, D1.5's adapter and D9.2.
  - `scaffold.rs` `ingest_yaml` (`:558-613`): the coursework section is `sites::CONFIG_COMMENT`, `coursework:` and
    `sites::config_block` for each row the plan selects, through one adapter from the plan's `zybooks` and `vhl` flags
    (`:226-227`) to rows. `VaultPlan`'s fields do not change.
  - D9.2: the two comment lines (`:559-560`) become `CONFIG_COMMENT`'s. T1's pin changes those two lines and nothing
    else, in a commit of its own whose message says why (spec `:853-857`). The test input at `coursework.rs:4530` keeps
    the old words: existing vaults keep theirs.
  - `onboarding.rs`: `store_credentials` (`:1000`; its two-name check, `:1001`) accepts a row with a login, with
    today's error text for anything else; `retarget_credentials` (`:1020`; its two-name loop, `:1028`) loops every row
    with a login; its read (`:1031`) goes through the interface.
- **Test first.**
  - `app/tests/scaffold.rs`: each flag combination gives its rows in table order; T1's pins pass, the comment lines
    aside.
  - `app/tests/onboarding.rs`, two new tests. `store_credentials` refuses `session` and `canvas` with today's text,
    `unknown source <id>`; the refusal comes before any write, so this test needs no Credential Manager. And
    `retarget_credentials` moves a VHL login, as `a_rename_after_panel_five_moves_the_login_and_leaves_nothing_behind`
    (`:408`) moves zyBooks' today: `#[cfg(windows)]`, under the file's `CREDMAN_LOCK` (`:250`), from two generated
    paths, with its `Cleanup` guards. The existing test passes unchanged.
- **Files.** `app/src/scaffold.rs`, `app/src/onboarding.rs`, `app/tests/scaffold.rs`, `app/tests/onboarding.rs` (the
  two tests; T10b edits the file after T6, §2). None on the list. **Not edited:** `wizard.js`, `discovery_argv`
  (`onboarding.rs:74-85`), `rows_from_discovery` (`:32-59`): Q5's exception.

### T7. The console commands — `implementer` (Opus 5.5, high); `reviewer` and `contract-reviewer`

- **Change.** New `app/src/sources.rs` with three `#[tauri::command(async)]` commands, each a wrapper over an inner
  function (P19). D3.1 to D3.5, D4.1, D4.4, D4.5 and D6.1's command.
  - `sources_status()`: `sites::status(vault, journal::device_name(), this system's store)`, returned as it comes.
    The app computes nothing.
  - `source_sign_in(id, user, secret)`, in this order: refuse an id with no row or no login; read
    `coursework.<id>.credential_target` through `coursework::load_coursework_config` (`coursework.rs:134`, public),
    refusing no block and an empty target; refuse a target that fails `credentials::is_own_login_target`, with the
    session target from `cloudmodel::load` (`cloudmodel.rs:78`, `:116`), or none; write through the interface with
    `user` as the username; then D3.5's check. Never `target_for` here (D3.2).
  - **D3.5's check:** `scheduler::engine_exe()` (`app/src/scheduler.rs:203`) runs `coursework-discover --<id>-target
    <target>`, as setup does (`onboarding.rs:94-103`), with no `--vault`. The answer is read with
    `onboarding::errors_from_discovery` and `rows_from_discovery` (`:32-69`, both public), keeping the rows whose
    `source` is `id`. The reply is "let in, N books" or the site's own error line. It writes nothing and closes no item.
  - `add_source(id, user, secret)`: a block already there → exactly `source_sign_in`. Otherwise refuse, writing
    nothing, unless `cloudmodel::resolve_with(vault, store)` succeeds ("Sign in to Knowlu first, then add <name>.",
    D4.5), with the store the inner function is given: the Tauri wrapper passes this system's, and a test passes its
    fake, so the signed-in path is tested with no real session in Credential Manager (P7, P19). Then
    take the hold, copied from `updates::hold_for_install` (`updates.rs:110-124`) over `Scheduler.running`
    (`scheduler.rs:52`, `:58`). If the flag is taken, the reply is "Knowlu is reading your sources; try again in a
    minute" and nothing is written. Holding it: save the login at `credentials::target_for(profile, id)`
    (`credentials.rs:17`), the profile from `account::profile_id_or_derived` (`account.rs:1133-1135`); then
    `coursework::add_source_block`; release the hold; run the check. The reply says the classes map on the next runs
    (D4.5).
  - The secret is never in a reply, a log line or an error (`credentials.rs:4-6`).
  - `app/src/lib.rs`: `pub mod sources;`, with no `cfg`. `app/src/main.rs`: the three names in the console list (`:270`).
- **Test first.**
  - New `app/tests/sources.rs`: the spec's bullets for Sign in again (`:1162-1173`) and the app's half of Add
    (`:1152-1155`). Every refusal is checked with a fake store that records writes. The tests that touch the real
    Credential Manager are `#[cfg(windows)]`, hold the file's own `CREDMAN_LOCK` (its include and static gated too),
    use a generated id and clean up with a `Drop` guard. Every reply is scanned for the secret.
  - `app/tests/handler_lists.rs`: one test, the three are in the console list and not in the setup list (its helpers,
    `:10-29`).
  - `app/tests/ui_shell.rs`: the console count (`:300`) rises by three over whatever `main` holds at the rebase (P13).
- **Files.** New `app/src/sources.rs`, `app/src/lib.rs`, `app/src/main.rs` (`:270` only), new `app/tests/sources.rs`,
  `app/tests/handler_lists.rs`, `app/tests/ui_shell.rs` (the count only). None on the list. **Named and not edited:**
  `app/src/credentials.rs`, `app/src/updates.rs`, `app/src/account.rs`, `app/src/onboarding.rs`, `app/src/commands.rs`.

### T8. `account.rs`'s turn — `contract-engineer` (Opus 5.5, xhigh); `contract-reviewer`

- **Change.** D11's three items (spec `:927-967`), with Q7's answer. Edits are found by function name (P4).
  1. **Delete my data.** `DeleteSteps::delete_local_data` (`account.rs:1963-1968`) reads
     `coursework.<id>.credential_target` for every site row with a login through `coursework::load_coursework_config`,
     before the vault is removed, and hands them to a new sibling of `delete_local_data` (P8). That sibling deletes the
     derived target for every row with a login (the loop at `:1762-1765`, today two names), then each config-named
     target that passes `credentials::is_own_login_target`. Still best effort: a config that cannot be read means only
     the derived targets go. Every other step and its order are unchanged.
  2. **The session reads go through the interface:** `load_session` (`:128-132`, which calls
     `knowlu_engine::wincred::read_credential` at `:129`) and `move_session` (`:143-157`).
  3. **Opening a URL is gated** (`open_in_browser`, `:646-669`): Windows as today; elsewhere `open <url>`. The file
     never names `explorer.exe` (pinned at `app/tests/account.rs:2209`).
- **Test first** (`app/tests/account.rs`): the spec's Delete my data bullets (`:1218-1226`), `#[cfg(windows)]`, under
  the file's `CREDMAN_LOCK` (`:204`), every kept entry written and removed by the test under a generated name. The
  existing calls at `:934`, `:1079` and `:2794` are not changed (P8).
- **Files.** `app/src/account.rs` (on the list), `app/tests/account.rs`. **Named and not edited:**
  `app/src/credentials.rs`, `app/src/updates.rs`.

### T9b step 1, then T9a. The pages — `test-writer` (Opus 5.5, high), then `console-ui` (Opus 5.5, high); `reviewer`

One branch, `feat/v0.4.4-pages`. It branches from `main` once v0.4.3's T13 and T4 (and T15, if it merges first) are
merged there; until they are, from the reviewed branches that carry them (`feat/v043-records-settings`,
`feat/v043-read-model`), rebasing onto `main` when they land. It waits for no tag (P5). The login panel, the Sign in
again and Add actions that open it, and step 1's checks of them are built last and merged into the lane only after
Quinn's answer on Drafts A and C (P1, §2 waves 6 and 7); the site rows and the class page merge first. *(Changed 2026-12-02: the answer is in and nothing waits for it.)*
- **T9b step 1, the tests (`test-writer`).** New `app/tests/ui_sources_sites.rs` (P12), in `ui_shell.rs`'s style,
  reading the files as text: Settings asks `sources_status` and builds one row per entry; the five states of D6.2 each
  have their words and action, with the red only on "needs sign-in on this computer"; the class page hides its Sources
  row when no row maps to the class; Sign in again, Add and the panel's Save each carry `data-start` (so
  `ui_account_privacy.rs`'s owed-lock tests, `:295`, `:317`, cover them); the panel's line about where the login is kept
  does not name Windows. The spec's bullet "no password field is built any other way" (`:1248`) is step 2's count,
  below. In `app/tests/ui_settings.rs`: no site has two rows, and v0.4.3's "no control" check is
  narrowed to the rows that remain (spec `:1252-1255`).
- **T9a, the pages (`console-ui`).** `app/static/js/carried/sources.js`: one login panel with one username input and
  one password input, written as markup with `id="src-login-pass"` and `type="password"` in one tag and never typed
  from script (step 2 counts it), labelled from the row's `login`; one row per site-table entry after the
  existing rows, replacing v0.4.3's plain row of the same id and carrying its read time (`source_reads`, joined by
  `id`); calls through `KnowluData.call` (`sources.js:76`); start controls under the owed lock as at `:62-68`. The
  panel's line: "Stored in your operating system's credential store on this computer — never in the vault, never in a
  backup, and never sent to us." (spec `:327-328`). `console-ui` may tighten it; nothing waits on a reading (P1).
  `app/static/js/pages/class.js`: the Sources row (D6.3), beside Grade (`class.js:77-80`). Rows reuse `.st-row`
  (`settings.css:23`), `.st-src` (`mail.css:7-8`) and `.cp-gsrc` (`classes.css:160`); a stylesheet changes only if a
  rule is missing.
- **The branch merges** in two parts: the rows in wave 6, the panel with step 2 in wave 7. Until T7 is in the lane, `ui_shell.rs`'s check that every command a
  page sends is in its window's list (`:302-308`) fails on `sources_status`, `source_sign_in` and `add_source`; that is
  expected, and the branch rebases on the lane once T7 is in.
- **Files.** `sources.js`, `class.js`, the three stylesheets only if needed, `app/tests/ui_sources_sites.rs`,
  `app/tests/ui_settings.rs`. None on the list. **Named and not edited:** `wizard.js`, `app/tests/ui_wizard.rs`.

### T9b step 2. The password-field guard — `test-writer` (Opus 5.5, high); `reviewer`

- **Change.** `app/tests/ui_shell.rs`, `the_page_has_no_lms_credential_field_anywhere` (`:809-824`): the allow-list
  gains `src-login-pass` in `js/carried/sources.js` and nowhere else; the file check (`:818`) accepts that pair alone.
  **And a count, as the wizard's test counts its two** (`app/tests/ui_wizard.rs:500-516`): in `js/carried/sources.js`,
  comments stripped, the guard's password patterns (`:816`), plus `type='password'` and unquoted `type=password`, all
  matched case-insensitively (`sources.js` builds markup in both single- and double-quoted strings), occur exactly once
  in all; that one is in the tag whose id
  is exactly `id="src-login-pass"`, not a prefix of a longer id (so `src-login-pass2` fails); and the file never sets
  a type from script (`.type = `, `setAttribute("type"`), as the wizard's test holds its own code
  (`ui_wizard.rs:511-513`; `sources.js` has neither today). The allow-list alone has no count (its doc comment,
  `:809-810`), so without this a second field within 200 characters of the first would pass. The count carries the
  spec's "no password field is built any other way" (`:1248`) and Q3's "Settings' one". The doc comment and failure
  messages state Q3's rule in Quinn's words (P2). `the_wizard_has_its_two_password_fields` does not change.
- **Test first.** The widened test fails against a `sources.js` with a second password field beside the first, against
  one whose second field is written `"<input type='password' ...>"` in single quotes, against one whose id is
  `src-login-pass2`, against one typed from script, and against a password field with the new id in any other file
  (each shown in the report, on a scratch copy, never committed).
- **Files.** `app/tests/ui_shell.rs` (the guard only). None on the list. After T7 merges, so the file has one writer at
  a time. Built last, with T9a's login panel, and merged into the lane only after Quinn's answer on Drafts A and C
  (P1, §2 wave 7). *(Changed 2026-12-02: the answer is in and nothing waits for it.)*

### T10a. App data on any system, in the engine — `contract-engineer` (Opus 5.5, xhigh); `contract-reviewer`

- **Change.** D8.1 and D8.2 (spec `:755-790`). `entitle::app_data_base()` beside `app_data_root_in`
  (`entitle.rs:67`): Windows, a non-empty `%LOCALAPPDATA%`, as today; macOS, `$HOME/Library/Application Support`; any
  other system, none. Its pure core takes the system and an environment lookup. `gate` (`:139-142`) calls it; "no base
  at all" still means run.
- **Test first.** The pure core for Windows, macOS and another system, each with the variable set, empty and unset. In
  `engine/tests/entitlement_gate.rs`, the spawned-binary test (`:313-359`, which sets `LOCALAPPDATA` at `:331`) gets
  `#[cfg(windows)]`, and a macOS twin sets `HOME` and writes its cache under
  `<HOME>/Library/Application Support/knowlu/`.
- **Files.** `engine/src/entitle.rs` (on the list), `engine/tests/entitlement_gate.rs` (on the list).

### T10b. The other seams — `implementer` (Opus 5.5, medium); `reviewer`

- **Change.** D8.1's two app readers, D8.3 and D9.1.
  - `app/src/state.rs` `app_data_root` (`:287-295`, reading `LOCALAPPDATA` at `:288`) and `app/src/main.rs:124` call
    `entitle::app_data_base()`.
  - `app/src/commands.rs:705`: the message no longer names `LOCALAPPDATA` (no test pins its text).
  - `app/src/report.rs` `os_build` (`:181-192`): gated; elsewhere the system's name only.
  - `app/src/tray.rs:131`: gated; elsewhere `open <folder>`. The file keeps exactly one `"explorer.exe"` (pinned by
    `app/tests/account.rs:2214`).
  - `app/src/scheduler.rs` `engine_exe` (`:201-215`): `knowlu-engine` plus `std::env::consts::EXE_SUFFIX`, in the name
    and its error message (`:209`, `:213`).
  - `app/build.rs`: the placeholder's suffix from `CARGO_CFG_TARGET_OS` (`:70-74`), never from the machine building.
  - The engine-path lines of tests that run the built engine: `app/tests/onboarding.rs:1386` (after T6, which adds two
    tests to that file), `app/tests/registrar.rs:40`, `app/tests/scheduler.rs:352-353`, `app/tests/week.rs:117`, `:136`,
    `:169`. The made-up paths that no test runs stay: `scheduler.rs:100`, `:152`, `:185`, `:197`, `:752`, `:1493` and
    `:1906` (argv only), and the `KNOWLU_ENGINE_EXE` values at `:348-349` and `:1681`.
- **Test first.** The engine's file name for both suffixes, through a pure helper in `scheduler.rs`, in
  `app/tests/scheduler.rs`. A new test in `app/tests/bundle_config.rs` that `build.rs` reads `CARGO_CFG_TARGET_OS`;
  the existing pins there (`:118-138`) pass unchanged. On Windows every name and folder is today's.
- **Files.** The ones above, plus `app/tests/bundle_config.rs` (one new test). None on the list. **Not edited:**
  `app/src/scaffold.rs` (P18), the release scripts.

### T10c. The macOS job builds the app — `implementer` (Opus 5.5, medium); `reviewer`. If it carries T16, that half: `contract-engineer` (Opus 5.5, xhigh); `contract-reviewer`

Off the proof's path (§2): T11, the live proof and the tag do not wait for it.
- **If v0.4.3's T16 is not on `main` when T10c is otherwise ready,** T10c does not wait. It first lands T16 as the
  M-03 plan writes it (`docs/plans/2026-12-01-v043-m03-macos-engine-job-plan.md`, "The exact change"): all four
  changes, not the job alone. By that plan's reading, the job alone would stop on its first run at the three byte
  comparisons and the PowerShell tests that the plan's changes 1 and 2 fix, under D10's own stop rules (§10 item 10).
  That half is built by `contract-engineer` and reviewed by `contract-reviewer`, as the M-03 plan's "Who builds and who
  reviews" assigns, because `engine/tests/sync_replay.rs` is on the list. D10's stop rules and the M-03 plan's own
  apply, but for its "Draft A is not signed" stop, which R0 retires. Then the widening below. If T16 lands on `main`
  before the lane's rebase anyway, `integrator` keeps `main`'s and re-applies only the widening.
- **Change.** D10 (spec `:859-909`), on v0.4.3's `test-macos` job.
  - `.github/workflows/ci.yml`: the job's step becomes `cargo build --workspace` and `cargo test --workspace
    --no-fail-fast`. Runner stays `macos-latest`. Actions stay SHA-pinned.
  - `engine/tests/workflows.rs`: v0.4.3's pin widened to those commands;
    `docs_only_changes_still_report_the_three_required_checks` (`:295`) lists `test-macos` and is renamed for four. The
    job is not added to the self-hosted switch test (`:207`).
  - `app/tests/{account,onboarding,scheduler}.rs`: `#[cfg(windows)]` on each test that takes `CREDMAN_LOCK`, on the
    `credman_lock` include and static, on `onboarding.rs`'s guard-holding struct, and on any helper left unused.
    `cfg`, never `#[ignore]`.
  - `app/tests/bundle_config.rs`: `#[cfg(windows)]` on `the_release_scripts_parse_under_powershell_5_1` (`:91-110`).
  - `app/tests/sources.rs`: checked; edited only if the first run finds a gap.
- **Test first.** If T10c carries T16, the M-03 plan's "The test first" comes first. The widened `workflows.rs` pins
  fail before `ci.yml` changes. Then the first macOS run, under D10's stop rules (§6).
- **Files.** As above. None on the list. If T10c carries T16, the M-03 plan's files too: `engine/tests/sync_replay.rs`
  (on the list), the test modules of `engine/src/calfeed.rs` and `engine/src/eventroster.rs`, and
  `engine/tests/starvation.rs`. Making the job required is §8's.

### T11. The reference docs — `docs-keeper` (Sonnet 5.5, high); `reviewer`

- `docs/reference/app.md`: the three console commands and the recounted lists (`:7-10`; by script).
- `docs/reference/engine-commands.md`: `coursework`'s `login:` items, its refused `base_url` line, and
  `coursework-discover`'s off-Windows line (`:81`).
- `HANDOFF.md`: v0.4.4's state, and a pointer to §9 of this plan.
- The reference lines that copy CLAUDE.md's two (§11 Q2), which an agent follows as readily as CLAUDE.md:
  `docs/reference/app.md:230-236` (`state::app_data_root()` as "the one place the path is decided", and the engine as
  `knowlu-engine.exe` by name), `app.md:278` (the engine's `wincred.rs` reads the target), `engine-commands.md:55`
  (passwords from Windows Credential Manager) and `:128` (`%LOCALAPPDATA%\knowlu\profiles\<id>\entitlement.json`).
  Reference docs describe the code, not a rule, so they are reworded to what the code does after the lane, in the words
  §11 Q2 recommends: the engine reads through `credstore.rs` (`wincred.rs` on Windows); `entitle::app_data_base()`
  decides the base and `state::app_data_root()` builds on it; the engine's file name carries the system's suffix.
  With a no on Q2, CLAUDE.md keeps its two lines, which stay true on Windows, and these lines still change.
- **Files and test.** `docs/reference/app.md`, `docs/reference/engine-commands.md`, `HANDOFF.md`. None on the list. No
  test: documents only.

## 4. Fidelity ledger

One row per task. "Spec" is the decision the task carries out; "answer" is Quinn's 2026-12-02 answer it rests on.
Anything the plan changes from the spec is in the last column, with the decision that says why.

| Task | Spec | Answer | Kept as the spec says | Changed |
|---|---|---|---|---|
| T0 | D2, D7 (the two new files) | Q1 | Both files on the contract list | The `mod` lines and stubs move here from T2 and T4a (P6); the list edit is the lane's first commit (P3); the `credstore.rs` stub is the one main-session line on the list, said in T0 |
| R0 | — | The two steers; P5's answer | — | New: records in v0.4.3's note and the M-03 plan that v0.4.3's tasks wait for no tag and T16 no longer waits on Draft A; `HANDOFF.md`, the parked note and the roadmap are PR #125's |
| C17, C18 | §7 items 17, 18 | — | One wrong-password discovery run per site before T5 | Recorded in the lane's ledger, error lines only |
| T1 | §4 "The pins"; D9.2's pin | — | Tests only; pass on `main`; run steps by injected readers | The discovery no-target pin already exists (P17); `FEEDS` is pinned in T3 |
| T2a | D2 | Q1 | Every check D2 lists | Split from T2 and given to `contract-engineer`, because Q1 put the file on the list |
| T2b | D1, D1.3, D2.1's matcher, D9.2's words | Q5 | The fields, the two rows, `config_block` byte-pinned, `yamlemit` the one emitter | `implementer` at high (P11); the API's names and types are fixed in the row, so T2a and T2b build in parallel. *(Added 2026-12-02, v0.4.7 plan R2: if `engine/src/links.rs` is on `main`, the rows' `hosts` replace `links::HOMEWORK_HOSTS`; see T2b and T5.)* |
| T3 | D1.2, D1.4, D2.1 | Q5 | The loop, defaults, names, `FEEDS` test, the refusal on all three calls, the 307 test | The "credential not read" test moves to T4b, which has the fake store |
| T4a | D7 items 1, 2, 4, 5; D3.3 | Q1, Q2 | The trait, the stub's own kind, the guard in `credentials.rs` | Starts now (Q2, P1); Windows bodies move into `wincred.rs` (P9); `credentials.rs` test file gets its lock (P14) |
| T4b | D7 item 3, D7.4 | Q2 | The store passed as an argument, the run's session read at `coursework.rs:1923` included; the stubs gone; D7.4's off-Windows line | `resolve` keeps its signature beside `resolve_with` (P7); wrappers keep test calls (P8) |
| T5 | D4.2, D4.3, D5, D6.1 | Q6, Q8 | One `RowOutcome`, one `apply_login_signal`, the key, the zyBooks branch, read-only `status`; the account path proved through the "One function" seam; the item carries no target, username or site error text (D5.4) | Store error codes other than 1168 are `Failed` (P10); `status` sorts the other computers |
| T6 | D1.2, D1.5, D9.2 | Q5 | Setup's plan flags and the wizard untouched | D9.2 lands here, not in T10b (P18); ships without Draft A (P1); `implementer` at high (P11); two tests in `app/tests/onboarding.rs`, so T10b follows T6 |
| T7 | D3.1–D3.5, D4.1, D4.4, D4.5, D6.1 | Q6 | Three async console commands; target from the vault; guard; hold; signed-out refusal, read through the store given; check never writes or closes | Does not wait for v0.4.3's T12 (P13); inner functions take their stores (P19) |
| T8 | D11 items 1–3 | Q7 | Both kinds of delete under the guard; best effort; session reads through the interface | Item 3 is no longer conditional (P1); does not wait for v0.4.2's two `account.rs` changes (P4) |
| T9 (pages) | D3.6, D6.2, D6.3 | Q3, Q8 | One panel, one password id, five states, one row per site, owed lock, Windows unnamed in the panel | Tests in a new file (P12); the panel's line is not held for a reading (P1); the login panel is built last and merged after Quinn's answer on Drafts A and C (P1, §2) |
| T9b step 2 | D3.6 | Q3 | `src-login-pass` in `sources.js` only, counted once with its exact id, never typed from script ("no password field is built any other way", `:1248`); the wizard's count unchanged | Built last and merged only after Quinn's answer on Drafts A and C (P1, the controller's reading); the rule is written in Q3's words (P2); the count also matches `type='password'` and unquoted `type=password`, case-insensitively |
| T10a | D8.1, D8.2 | Q9 | The base, the Mac folder, the gate twin by `HOME` | Not held for Draft A (P1) |
| T10b | D8.1, D8.3, D9.1 | Q9 | Same names and folders on Windows; tray and account pins kept | Not held for Draft A (P1); `scaffold.rs` leaves it (P18); follows T6 (`app/tests/onboarding.rs`) |
| T10c | D10 | Q9 | Workspace build and test; `macos-latest`; `cfg`, never `#[ignore]`; stop rules | Not held for Draft A (P1); off the proof's path, and the tag does not wait for it; carries v0.4.3's T16, as the M-03 plan writes it, if T16 is not on `main` |
| T11 | §6 T11 | — | Recount by script | Also the reference lines that copy CLAUDE.md's two (`app.md`, `engine-commands.md`) |
| Live proof | §5 | Q7 | Steps 1–6, fresh account deleted at step 6 | Timed before mid-December finals (P15); step 2 runs one slot by hand with automatic slots off, and the refused sign-ins are counted |

## 5. The live proof

The spec's §5 (`:1260-1291`), run by the main session after T11 and before the lane PR is called ready. No subagent holds
a session.

- **Where.** A dev build of the lane, a scratch profile and a scratch vault (`scripts\scratch-vault.ps1`), against
  staging. Driven through the page's DOM only. No keyboard or mouse input; screenshots by window handle.
- **Who signs in.** A fresh staging account made for this proof alone, on a Stripe test-mode trial. Step 6 deletes it.
  The standing staging account other proofs use is never signed in to the scratch profile. No money moves and
  production is not touched.
- **Logins.** The zyBooks and VHL test logins the main session already holds for live proofs. Their targets are not a
  profile's, so D3.3's guard keeps them out of every write and delete. No secret is read or written into the PR.
- **When.** Steps 3 and 4 need items to arrive, so live courses on those logins (P15).

Steps:
0. Before setup, note the targets the main session's own logins use. After setup, copy `config/ingest.yaml`'s bytes
   aside, and compare its `credential_target` values with the profile id in `profiles.json` (spec §7 item 9;
   `profiles::registry_path`, `app/src/profiles.rs:18`).
1. **Set up with zyBooks.** Settings → Sources shows zyBooks connected and working, with its last read time.
2. **Break the login.** Automatic slots are off first (below). Sign in again with a wrong password: the check says
   zyBooks did not let Knowlu in. Run exactly one slot, by hand: the `zybooks` step is WARN with a `session invalid`
   line. Settings shows "zyBooks needs you to sign in again on <this computer>" on the row, with Sign in again in red,
   and in the issues list. The Status dot is red with the same title. Step 3 follows at once.
3. **Sign in again with the right login.** The check reports how many books it sees. The next slot, run by hand, has
   its step `ok`; the heads-up is closed, and the items are there.
4. **Add VHL.** Settings → Sources → VHL → Add. `config/ingest.yaml` differs from step 0's copy only by the inserted VHL
   block (byte compare). The next slot runs a `vhl` step and files a mapping card; answering it makes the slot after
   write the mapping, and the VHL items arrive.
5. **The class page.** The mapped class shows its Sources row with zyBooks and VHL and their states.
6. **Delete my data.** Both of the scratch profile's logins are gone; the main session's own test logins are still
   there. Checked by target name only. Then the clean-up: profile, vault, any credential left, the autostart entry.

**Refused sign-ins, counted** (C17's own caution: repeated wrong passwords can lock a test account). The one zyBooks
test login sees three in all: C17's, days earlier, then step 2's check and its one slot, minutes apart. VHL sees one,
C18's. Every other sign-in uses the right password, and a step that would make a fourth refused zyBooks sign-in is not
run. *Automatic slots off* means no scheduled slot falls due between step 2's Sign in again and step 3's. Before step
2, the scratch profile's update times are moved through Settings (v0.4.3's T12 and T13, `set_update_times`, which the
lane carries after its rebase; `unverified`, §10 item 5). The tray's "Pause scheduling" (`app/src/tray.rs:21`) cannot
be used: a tray menu needs mouse input. If Settings cannot move the times, steps 2 and 3 run inside a gap of at least
an hour between two slots, read from the scratch vault's `config/runners.yaml`.

**What the PR says.** What was run and what was seen, step by step. The Mac seams change nothing a student sees, and
the PR says so; their proof is T10c's macOS job going green (in this PR if T10c is in it, else in T10c's own PR, which
this PR names), then made required (§8).

## 6. Stop conditions

A task that meets one of these stops, reports to the main session and changes nothing further. Two failed attempts on
the same task go one level up, effort before model, never straight to `max` (CLAUDE.md).

1. **C17 or C18 answers with an HTTP status** instead of the expected line. T5 is not dispatched until this plan says
   how that status is classified.
2. **A T1 pin fails on `main`.** The pin or the reading is wrong; nothing moves until it passes unchanged.
3. **A reference would change.** Any of the eight Python-written references, or the three read-model references
   (`surface_oracle.rs`), or the run-records reference. They are never regenerated in this lane.
4. **A contract-list test needs an edit to pass:** `wincred.rs`'s tests, `sync_contract.rs` (its pin at `:3002`), the
   oracle or entitlement tests beyond T10a's named split.
5. **A Windows behaviour moves** beyond the two named changes (D5.3's `session invalid` line, D2.1's refusal): a
   warning line, an error message, an app-data folder, the engine's file name, or discovery's bytes.
6. **A secret is seen** in a reply, a log line, a run record, an item, a test name or a report.
7. **A test would be weakened to pass:** loosened, deleted, or `#[ignore]`d. The three ignored by design stay three.
8. **Add changes a byte outside its inserted lines** in a config the app made.
9. **The guard refuses a target an app-made vault names,** or accepts one outside `knowlu/<profile id>/<id>`.
10. **The first macOS run** meets one of D10's three stops (spec `:901-906`): a test the spec does not name fails; the
    app needs a source change outside T10b's files to compile; a Windows test would get weaker.
11. **A task needs a file outside its row,** or one another running task owns.
12. **A step needs production, money, a rule change beyond T0's, or an edit to signed or published text.** That is
    Quinn's (§8).
13. **Not green:** a warning other than the accepted `.rsrc` line, or a failing test on either system.

## 7. What must not break

The spec's fifteen items (`:1050-1096`) hold as written, with one change: item 9's "only once Draft A is signed" no
longer applies, since D9.2's lines ship in v0.4.4 (P1, P18). In short:
1. Targets keep the shape `knowlu/<profile_id>/<source>`; Sign in again writes only where the vault points and only
   past the guard; no new shape anywhere.
2. Existing configs are never rewritten; only Add writes, only its inserted lines.
3. Run records keep their steps, names and count keys.
4. Names on the wire, actors, uid prefixes, warning prefixes and config keys stay byte-identical.
5. `coursework-discover` keeps its command line and, on Windows, its bytes; it never writes and exits 0; `coursework`
   exits 0.
6. No secret anywhere.
7. No reference moves.
8. Windows behaves as today in every seam.
9. Setup is unchanged but for D9.2's two comment lines in a new vault's config.
10. No school password field.
11. Delete my data deletes every homework-site login the vault uses, never an entry Knowlu did not write.
12. `tauri` stays out of the engine; `rank` never calls a model; TLS is `rustls`.
13. Zero warnings on both systems.
14. The run's lines stay, but for the refused zyBooks sign-in's `session invalid`.
15. Nothing new starts while the privacy update is owed.

**This plan adds:**
16. `cloudmodel::resolve(vault)` keeps its signature, and `sync.rs` and the literal pinned at `sync_contract.rs:3002`
    do not change (P7).
17. `wincred::read_credential` and `wincred.rs`'s tests are unchanged (P9).
18. Every existing call of `collect`, `main_with_sources_on`, `discover_json` and `account::delete_local_data` compiles
    unchanged (P8).
19. `tray.rs` holds exactly one `"explorer.exe"` and `account.rs` none (`app/tests/account.rs:2209`, `:2214`).
20. The two overriding rules: no code, test or doc in this lane names a person's vault, machine, account or credential
    (tests use generated ids), and no frozen reference is regenerated.

## 8. Steps that wait for Quinn's word

None moves money; none touches production. The live proof runs on staging with a test-mode trial (§5).

1. **T0's edit to CLAUDE.md's contract list.** A rule. Quinn's word is given (Q1, spec `:1559`). The lane PR shows the
   diff. No other line of CLAUDE.md changes in this lane unless Quinn answers §11 Q2 yes; that edit would then be a
   fourth step of this kind.
2. **Making `test-macos` a required check.** A branch-protection setting, not a file. The main session turns it on
   once the job has passed on `main`, with Quinn's go (spec `:908-909`).
3. **The v0.4.4 tag.** Tags are Quinn's. It follows the live proof; no task waits for it or for any other tag, and
   every tag is asked of Quinn (P5).

Nothing else in the lane needs Quinn: merges into the lane branch run on green tests and review, and the lane PR is the
one Contract PR, with item 1's word already given.

## 9. Before the pilot

Every signed or published sentence, and every rule line, that v0.4.4 makes stale or less exact. No task edits any of
them (P1). They go into the one pass Quinn plans before the pilot. Each says what changed and whether it is still true
today.

**Published pages.**
1. `site/privacy.html:80`: "Each change in the journal, and each issue you raise, also carries the name Windows gives the
   computer it was made on". After v0.4.4 Knowlu itself raises sign-in items, and the computer's name is in their title
   and key, which sync. *Still true* for the journal; *incomplete* for the items.
2. `site/terms.html:75`: "disconnect the source in Settings", and `:74`: "If a site or your school tells you to stop,
   disconnect it." zyBooks and VHL have no Disconnect in Settings, before or after v0.4.4. *Untrue today* for those two;
   v0.4.4 makes Settings' rows more visible. Q1. *(Changed 2026-12-02: Q1 is answered; the Disconnect is the next release's, so this stays on the list until it ships.)*
3. `site/privacy.html:65` and `:84` name "Windows Credential Manager", and so does `:227` ("Your Knowlu sign-in lives
   in Windows Credential Manager"), whose session reads T8 moves behind the interface. Settings' new panel says "your
   operating system's credential store", and a new vault's config says the same (D9.2). *All true* on Windows; two
   wordings for one thing.
4. `site/privacy.html:217`: Delete my data removes "your coursework logins in Credential Manager". *More true* after T8
   (the config-named logins go too).
5. `site/privacy.html:64`: app data at `%LOCALAPPDATA%\knowlu\`. *True* on Windows; a Mac would use
   `~/Library/Application Support/knowlu/` (D8.1), and no Mac build ships yet.
   Beside it, `site/privacy.html:106`: an issue report carries "your Windows build". T10b gates `report.rs`'s
   `os_build` (`app/src/report.rs:181-192`) and reports the system's name off Windows. *True* on Windows; no Mac build
   ships.
6. `site/terms.html:148`, the footer: "A desktop app for Windows and Mac." *Already ahead of the product*; v0.4.4 adds
   seams, not a Mac build. The roadmap's constraint 10 cites `site/terms.html:16`, "Knowlu is a Windows app"; that
   sentence is no longer in the file, so the citation is stale too.
7. `site/terms.html:64`: "When a source stops working, Knowlu says so in the app". *More true* after T5.

**Specs and drafts.**
8. The relay spec, `docs/specs/2026-09-17-c5-relay-fetch-design.md:321-333`: v0.4.4 differs in the key, the kind, the
   target Sign in again writes and who closes the item (Q6's four), and also in the item's title ("Your zyBooks password
   no longer works", `:321-322`) and the place it points to ("Settings → Logins", `:13`, `:327`). Draft E (parked) records them;
   the title and the place are two more than Q6 named.
9. *(Changed 2026-12-02: Draft C is written and signed in the pre-pilot pass, by Quinn's answer in P1.)* Draft C (parked) must describe the password-field guard in Q3's words when it is written; v0.4.4's test already
   states them (P2).
10. *(Changed 2026-12-02: signed in the pre-pilot pass, by Quinn's answer in P1.)* Draft A (parked): the signature, pending one wording check. v0.4.4 builds the Mac seams first, which sets aside the
    roadmap's constraint 10 (P1).
11. v0.4.2's privacy update (B2, parked) uses "operating system's credential store"; item 3 applies.

**Product words and rules.**
12. `app/static/js/wizard.js:80`: "Stored in Windows Credential Manager on this machine …". *True* on Windows; stays
    until v0.4.23's Mac work or v0.5.0's setup.
13. `VISION.md:150`: "A Windows desktop app". *True*; no Mac build ships.
14. `CLAUDE.md:104`: "the engine's `wincred.rs` reads whatever `credential_target` the vault names". After T4b the
    engine reads through `credstore.rs`, which on Windows calls `wincred.rs`. Q2.
15. `CLAUDE.md:107`: "`state::app_data_root()` is the one place that path is decided". After T10a the base is decided
    in `entitle::app_data_base()`, and `app_data_root` adds `knowlu` to it. Q2.
16. The roadmap's constraint 4 (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:521-525`): `account.rs`'s turns run
    v0.4.2's (the privacy bump, C1) before v0.4.4's. T8 takes v0.4.4's turn first (P4), so *the order no longer holds*.
    B2 and C1, if unparked, are planned against `account.rs` as T8 leaves it.

**Timing.**
17. B2 carries the Google verification wording (B2 D6; the parked note's §8,
    `docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md`, from PR #125) and the code of the two retention jobs C3
    and C4 (roadmap `:1092`). The read-only Calendar permission is submitted to Google only once the privacy page with
    that wording is live (roadmap `:179`, `:1110`), and its verification is a v0.5.0 condition, Quinn's to waive at
    the release (ruling 50; roadmap `:2301`). So the pass before the pilot starts B2, C3 and C4 early enough for
    Google's review (up to 10 business days, by round 2's reading; `unverified` here) to finish before v0.5.0.

## 10. Not verified

The reviewer starts here. Each item has the check that settles it and the task it blocks.

1. **How zyBooks and VHL answer a wrong password** (spec §7 items 17, 18). *Check:* C17 and C18, today. *Blocks:* T5.
2. **Whether the app compiles on macOS** once T4a, T8 and T10b are in, including `tauri`'s `x11` and `dbus` features
   (`app/Cargo.toml:38`; spec §7 item 4). *Check:* T10c's first run, under its stop rules. *Blocks:* T10c only.
3. **Which other codes `CredReadW` returns in practice** besides 1168 (P10). *Check:* `contract-reviewer` reads the
   Windows documentation for `CredReadW` on T4a's and T5's diffs. P10's rule does not depend on the answer.
4. **Whether `ureq::http::Uri` accepts a non-ASCII host or an IP literal.** `url_allowed` must refuse both itself and
   not rely on the parser. *Check:* T2a's cases.
5. **v0.4.3's pieces this plan builds on, as its note r2 describes them:** the `source_reads` command and T13's plain
   rows (T9a), T12's console count (T7's rebase), T12's `set_update_times` and T13's update-times control (§5's
   automatic slots off), and T16's `test-macos` job (T10c, which carries it if it is absent). None is on `main` at
   `84b60c85`, nor on `origin/main` by round 1's fact-check. *Check:* each task reads `main` when it starts and stops
   if the shape differs.
6. **That the console's profile id equals the one in an app-made vault's targets** (spec §7 item 9). *Check:* §5 step 0.
   The file step 0 reads exists under that name: `profiles::registry_path` is `root.join("profiles.json")`
   (`app/src/profiles.rs:18`).
7. **Whether a computer restored from the account gets a `coursework` block in its config** (spec §7 item 8). *Check:*
   one scratch restore of each kind. Not in §5; nothing in v0.4.4 depends on it beyond D5.2's restored-computer case.
8. **Mac-only facts** left to the spike and v0.4.23: the engine beside the app's binary (§7 item 5), Keychain reads
   with no prompt (item 10), and what `device_name()` answers on a Mac (item 15). Nothing in v0.4.4 runs on a Mac but
   the tests.
9. **The spec's §7 item 11** (B2 ships as drafted) is moot: B2 is parked, and nothing in v0.4.4 waits for it.
10. **That `test-macos` alone would stop on its first run** without T16's other changes (T10c, when it carries T16).
    That is the M-03 plan's reading (its changes 1 and 2); its line cites were not re-read for this plan. *Check:*
    T10c reads that plan against `main` when it starts; a gap is D10's stop.

## 11. Questions that are Quinn's

Only two (changed 2026-12-02: both answered below). Everything else is ruled: the spec's Q1–Q9 (2026-12-02) and the two steers.

1. **A way to turn off zyBooks or VHL in Settings.** The terms say a student can "disconnect the source in Settings"
   (`site/terms.html:75`, and `:74`), but neither site has a Disconnect, today or after v0.4.4; only a hand-edit turns
   one off. Adding one means deleting the login and switching the site off in the settings file, a second config
   writer beside Add. **Recommend:** keep it out of v0.4.4, give it a short design note of its own in the next release
   with room, and keep it on §9's list until it ships. *Why:* v0.4.4 is already long and has a live-course deadline
   (P15); the missing button is old, not new.

   Quinn, 2026-12-02: "Next release (Recommended)", whose description read: "v0.4.4 is already long; Disconnect gets a short design note of its own and ships in the next release with room."
2. **Two CLAUDE.md lines that become less exact** (§9 items 14 and 15): `:104`, the engine's `wincred.rs` reads the
   target; `:107`, `state::app_data_root()` is the one place the app-data path is decided. Both stay true on Windows.
   **Recommend:** the main session rewords both in the lane PR's last commit, shown in the diff: the engine reads
   through `credstore.rs` (`wincred.rs` on Windows), and `entitle::app_data_base()` decides the base that
   `state::app_data_root()` builds on. *Why:* agents follow these lines, and a stale pointer is how a third place to
   read `LOCALAPPDATA` gets written.

   Quinn approved all three small CLAUDE.md edits the releases need (this one is the third, "Two pointers reworded"), 2026-12-02: "Two pointers reworded". The main session makes the edit in the lane PR's last commit; it is not made yet.

## What round 1 changed

Round 1: `docs/reports/2026-12-02-v044-plan-review.md` (FAIL) and its fact-check. One line per finding; each was fixed
as worded unless the line says otherwise.

- **I1** (the session read never reaches the store): P7 names `coursework.rs:1923`; T4b moves it to
  `resolve_with(vault, store)`; T7's Add uses `resolve_with` with its given store; T5's account-path test asserts
  `collect_cloud` through the recording "One function" seam, not by the raised item alone.
- **I2** (step 2 cannot fail its own test): T9b step 2 adds a count of exactly one password field in `sources.js`, its
  id matched whole (`id="src-login-pass"`), none typed from script; T9a writes the field as markup; step 1 points the
  spec's `:1248` bullet at the count.
- **I3** (parked work on the critical path): new R0 (main session, docs only, wave 0) records in v0.4.3's note, the
  M-03 plan and HANDOFF that T16 and v0.4.2's tag no longer wait on Draft A, B2 or C1; T11 and the live proof no longer
  wait for T10c; T10c carries T16 if it is absent. Not as worded: T10c carries all four of the M-03 plan's changes,
  not the job alone, and that half keeps the M-03 plan's `contract-engineer` and `contract-reviewer`, because the job
  alone would stop at once on the tests that plan gates and `sync_replay.rs` is on the list (§10 item 10).
- **M1** (T6 has no `onboarding.rs` test): T6 names two tests in `app/tests/onboarding.rs`; T10b moves to wave 3,
  after T6; the file-order list says so.
- **M2** (§9 gaps): item 3 adds `site/privacy.html:227`; new item 16 is the roadmap's constraint 4.
- **M3** (reference docs copy CLAUDE.md's two lines): T11 lists `app.md:230-236`, `:278` and `engine-commands.md:55`,
  `:128`, reworded to the code whatever Q2's answer, since reference docs describe code, not rules.
- **M4** (T2a and T2b without types): T2b's row fixes the API's names and types (about 25 lines).
- **M5** (determinism and privacy of the item): `status` sorts the other computers; a T5 test finds no target,
  username or site error text in the raised note or its journal record.
- **M6** (too many wrong-password attempts): §5 step 2 runs one slot by hand with automatic slots off, step 3 follows at
  once, and §5 counts the refused sign-ins (three on zyBooks, one on VHL).
- **M7** (T0 writes a contract-list file): T0 states the exception and why.
- **Fact-check, P8:** `collect`'s nine test calls and its production call (`:1936`) are listed; the spec's gap is noted.
- **Fact-check, P7:** `coursework.rs:1923` added (with I1).
- **Fact-check, T10a:** the spawned-binary test is `:313-359`.
- **Fact-check, T10b:** the made-up engine paths that stay are listed in full (`:100`, `:152`, `:185`, `:197`, `:752`,
  `:1493`, `:1906`, and the `KNOWLU_ENGINE_EXE` values at `:348-349`, `:1681`).
- **Fact-check, P9:** quotes `wincred.rs:3-5` as written, says it is already untrue, and gives the plan's own reason.
- **Fact-check, header and T0:** `origin/main` is at `d3374b64`; T0 finds the contract list by its heading, with both
  line ranges; header says what moved.
- **Fact-check, anchors:** `engine_exe` `:203`; `store_credentials` `:1000` (check `:1001`); `retarget_credentials`
  `:1020` (loop `:1028`).
- **Missing, `profiles.json`:** §10 item 6 and §5 step 0 cite `app/src/profiles.rs:18`.
- **Missing, Draft D:** P1 cites PR #112 (`b18cdccd`) and why this worktree's `HANDOFF.md:35-36` still says unsigned.
- **Missing, not checkable read-only:** no change; §10 already marks each `unverified`.

## What round 2 changed

Round 2: `docs/reports/2026-12-02-v044-plan-rereview.md`, the last review; no third round. One line per finding; each
was fixed as worded unless the line says otherwise. With them, Quinn's answer of 2026-12-02 on whether finished work waits for a
v0.4.2 release is recorded under its question in P5, and no task waits for a tag; P1 is marked as the
controller's reading while the question on Drafts A and C is open, and the guard and the login panel are built last.

- **N1** (T9 waits on v0.4.3 tasks held for v0.4.2's tag): T9b step 1 and T9a branch from `main` once v0.4.3's T13 and
  T4 are merged, or until then from `feat/v043-records-settings` and `feat/v043-read-model`, rebasing when they land
  (§2 wave 5, the T9 row); no tag gates the proof (P5), so P15 is unchanged.
- **N2** (R0 skips the roadmap; Google timing; P1's HANDOFF sentence): not as worded for the roadmap: PR #125's markers
  already lift the v0.4.2 and v0.4.3 gates, so R0 cites it and shrinks to v0.4.3's note and the M-03 plan; §9 item 17
  adds B2's Google wording and C3/C4; P1 now says `origin/main`'s HANDOFF also calls Draft D unsigned and #125 fixes it.
- **N3** (the store error's shape): T4a keeps `CredError::NotFound { target, code }` and `Blob`, adds a no-store variant,
  and makes the error public so tests can construct any variant.
- **N4** (single-quoted and unquoted password fields): T9b step 2's count also matches `type='password'` and unquoted
  `type=password` in `sources.js`, case-insensitively, and its failing cases add a single-quoted second field.
- **N5** (`privacy.html:106`, "your Windows build"): added to §9 beside item 5.
- **N6** (rows without a contract-list status or test line): T9b step 2, T11 and R0 say "None on the list"; T11 and R0
  say "No test: documents only".
