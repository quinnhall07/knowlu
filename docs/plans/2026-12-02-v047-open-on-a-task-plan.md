# v0.4.7: "Open" on a task (F-22) — plan

**Date:** 2026-12-02. **Size: Contract**, the size the spec gives (`docs/specs/2026-12-02-open-on-a-task-design.md:3-5`):
a new task frontmatter field (a vault byte format) and an allow-list that decides what the app hands to the browser.
Contract rules apply (`CLAUDE.md:187-195`): the spec (done, reviewed twice:
`docs/reports/2026-12-02-v047-open-on-a-task-spec-review.md` and `…-spec-rereview.md`), this plan with its fidelity ledger (§5),
execution with review checkpoints, and contract-list diffs read by `contract-reviewer`. This plan gets one review and
one re-review; what is still open after that goes to Quinn as a short list (§12, empty now: Quinn answered).
**Executes:** the spec above, D1-D12 and §3-§9 ("the spec" below; `spec:N` is its line N). Where this plan differs
from it, the difference is a numbered decision in §1 with its reason.
**Authority:** the cloud design (`docs/specs/2026-09-09-knowlu-cloud-design.md`) wins over older documents; nothing here
goes against it. Each decision is checked against `VISION.md` and the two overriding rules (`CLAUDE.md:7-18`).
**Citations** are `path:line` as read in this worktree, cut from origin/main `bad3939d` on 2026-12-02. The spec read
`d3374b64`; where a line has moved since, this plan gives today's line. Anything not confirmed in code is marked
`unverified`, and §11 lists each with the check that settles it.
**Status:** reviewed twice on 2026-12-02, round 1 and a re-review, both by `reviewer`, reports beside it in
`docs/reports/` (`2026-12-02-v047-plan-review.md`, FAIL, applied in §14; `2026-12-02-v047-plan-rereview.md`). The
re-review's findings and Quinn's answers of 2026-12-02 were applied by the author afterwards (§15), with no third
review.

**Quinn's steer and answer of 2026-12-02 apply** (`HANDOFF.md:25-29`):
- Quinn, 2026-12-02: "It should be noted; nothing we do waits on accounts. There are no users UNTIL the pilot, so our focus should be implementing fast."
- Quinn, 2026-12-02: "In fact, going forward, can we just forget about terms of service, privacy policy, and specific wording? I just want to make the product how I want and make it well. Then, before the pilot, we can work out what needs to be updated."
- Quinn, 2026-12-02: "Merge as it passes, tag later (Recommended)"

So no task here waits for an account count, a notice period, the wording of a signed or published text, or a tag. No
task edits the terms or the privacy page; §10 lists what this release makes worth re-reading, for the pre-pilot pass.
Finished work merges to `main` on green CI and a passing review. Three kinds of step still wait for Quinn's word, and
each is marked where it appears: a tag, a production deploy, and anything that moves money; so does any edit to
`CLAUDE.md` or `VISION.md` that Quinn has not approved. §9 lists the ones in this release.

**Quinn's answers of 2026-12-02 apply.** Recorded in PR #133 (branch `docs/answers-1202`, reviewed in
`docs/reports/2026-12-02-answers-record-review.md`); once that merges, this plan's cites to it are rebased onto `main`.
- The spec's Q1, where Open shows: "Details and Lock in only (Recommended)".
- The spec's Q2, a school-system task with no page of its own: "No Open (Recommended)".
- The rule change: "Contract list gains links.rs" (`engine/src/links.rs` and `engine/tests/task_links.rs` join the
  contract list). The main session makes the edit as the lane's first commit (§4 R1).
- Drafts A and C: "Build on my rulings, sign later (Recommended)". No build waits for either draft to be signed.

## In one page

**What a student gets** (spec §1). A zyBooks, VHL or school-calendar task knows its own page. Details shows **Open**,
which opens that page in the student's browser. Lock in opens the page by itself when a task starts, and has its own
Open beside Done. A task with no page shows nothing new. A link Knowlu will not open shows one line saying why.
Existing tasks get their link on the next slot, with no action from the student.

**How it is built.** Thirteen tasks (the spec's T0-T10, with T1 and T5 each split in two, §1 P4 and P5) and two short
main-session steps (R1, R2), on one lane branch, `feat/v047-open-on-a-task`, in five waves (§3). R1, the contract-list
edit Quinn approved, is the lane branch's first commit, before T1a and T1b are cut from it. One cloud task
(T4) goes to `main` early as its own small pull request, so staging can carry it before the live proof. The lane
merges to `main` as one pull request after its review, its documents and its live proof, on green CI.

**Starts today (wave 0), with no task waiting on another except as named:**
- R1, the main session's contract-list commit, first on the lane branch (Quinn approved it, 2026-12-02);
- T0, the main session's live read of the link shapes (spec §9 T0, §10 U1-U4, U9);
- T1a, `test-writer`'s page tests and mail tripwire, cut from the lane after R1;
- T1b, `contract-engineer`'s failing tests for the link rule (`engine/tests/task_links.rs`), cut from the lane after R1;
- T4, `cloud-engineer`'s `feed_host` in `/ingest-ics`'s reply, on its own branch from `main`;
- R2, the main session's one line to v0.4.4 about folding the homework hosts into `sites.rs`, cut from `main` after
  PR #133 merges (both edit the v0.4.4 plan).

**Drafts A and C.** Quinn, 2026-12-02: "Build on my rulings, sign later (Recommended)". Nothing in this release rested
on either draft (`docs/specs/2026-12-02-open-on-a-task-design.md:610-612`), and now no other release waits on one
either: v0.4.4's login panel and its release, and v0.4.3's T16, are built on Quinn's rulings, and both texts are
signed in the pre-pilot pass.

**The longest chain:** R1 → T1b → T2 → T5a → T5b → T9 → T10 → the live proof → the lane pull request. Then, on Quinn's word,
the production deploy of `/ingest-ics`, then the tag.

**Waiting for Quinn's word** (§9): P-DEPLOY, the production deploy of `/ingest-ics`, a step before the tag and not
before the merge; the v0.4.7 tag. The three questions this plan used to carry (the spec's two §12 questions and the rule
change its §9 recommends) are answered, each on its recommendation; the tasks they touch quote the answer.

## 1. Decisions this plan makes

Each is low-stakes and reversible, and each gives its reason. Where there was a real alternative, it is named.

**P1. One lane branch, one pull request after T9.** This is the spec's rule (`spec:584-587`). Tasks run in worktrees cut
from `feat/v047-open-on-a-task` and merge back into it through `integrator`. T1's red tests never sit in a pull request
that CI gates.

**P2. T4 goes to `main` on its own, early.** Its two files are cloud-only. The deno job gates it
(`.github/workflows/ci.yml:170-172`). The reply only gains a field, which today's engine ignores: `fetch_ics` reads
`ics` and `past_due_uids` and nothing else (`engine/src/cloudmodel.rs:1145-1159`). No student sees it. Merged first, it
can be on staging before the live proof's step 4 (spec §8). Staging holds functions deployed from `main`
(`HANDOFF.md:67-68`), so the lane branch is not the place to deploy from. Its production deploy still waits for Quinn
(§9).

**P3. `links.rs` and `task_links.rs` are on the contract list from the lane's first commit.** The spec recommended it
(`spec:613-614`), and Quinn approved it, 2026-12-02: "Contract list gains links.rs". So T1b and T2 are
`contract-engineer`'s (Opus 5.5, xhigh), and `contract-reviewer` (Opus 5.5, xhigh) reads them. The reason is the
spec's: this file decides what reaches `ShellExecuteW`, and a crafted string there can start a program as the student
(`spec:557`). R1, the edit to `CLAUDE.md:139-140` that names them, is the lane branch's first commit, made by the main
session before T1a and T1b are cut, so a contract-list check over the lane sees both files from the start.

**P4. T1 is split in two.** T1a (`test-writer`): the page tests and the mail tripwire. T1b (`contract-engineer`, P3):
`engine/tests/task_links.rs`. Different agents, disjoint files, both in wave 0.

**P5. T5 is split in two.** T5a: the two pure link readers and VHL's origin, in `zybooks.rs` and `vhl.rs`. T5b: the
wiring in `coursework.rs`. That file is the one v0.4.4's T3, T4b and T5 rework around the same fetch functions (v0.4.4
plan `docs/plans/2026-12-02-v044-sources-in-the-console-plan.md:211`, `:458-466`) and v0.4.6's C10 edits (v0.4.6 plan
`docs/plans/2026-12-02-v046-new-semester-core-plan.md:624-629`). A small T5b, last in the engine chain, keeps the
rebase small whichever release lands second, and T5a runs beside T3, T6 and T7.

**P6. A function called from another file keeps its signature; new data comes through a sibling.**
- `cloudmodel::fetch_ics` stays as it is. It is called at `engine/tests/cloud_contract.rs:620`, `:639` and
  `engine/src/ingest.rs:1233`. A sibling returns the host too (spec D7, `spec:241-242`).
- `vhl::login_and_fetch_dashboard` stays as it is. It is called at `engine/src/coursework.rs:796`, `:1097` and `:1661`
  (discovery, which has no use for the origin, `spec:118-119`), and by `vhl.rs`'s own tests (`:1053-1225`). A sibling
  returns the dashboard's origin too.
- Functions called only inside `coursework.rs` gain a parameter, the way the completion sink was threaded through them
  (`coursework.rs:701-805`, `:917-940`, `:1053-1111`, `:1871-1878`). Each off-Windows twin gains the same parameter,
  unused: `fetch_zybooks_into` and `fetch_vhl_into` (`:810-832`) and `collect_cloud` (`:1183-1196`, signature at
  `:1184`). `main_with_sources_on` (`:1862-1870`) gains `links: Option<&LinkSink>` beside `completions`, the one way a
  stand-in fetcher's sink reaches the run, as the completion sink's does (`:1848-1872`, test `:4703`); its four test
  callers (`:3575`, `:3688`, `:3713`, `:4936`) pass `None`. `absorb_zybooks_book` (`:755-775`) keeps its signature,
  because its tests call it (`:4766`, `:4779`). So the links ride the path the completion figures already ride. The spec leaves "a sink beside, or a widened sink" to the plan (`spec:124-125`). A sink beside changes
  no line that reads the completion sink today.

**P7. `pub mod links;` goes on its own line after `pub mod surface;` (`engine/src/lib.rs:88`).** v0.4.4's T0 adds
`pub mod sites;` after `pub mod vhl;` (`:61`; v0.4.4 plan `:258`). v0.4.6's C0 adds `pub mod term;` and
`pub mod classes;` right after `pub mod commitments;` (`lib.rs:96`; v0.4.6 plan `:379-380`), eight lines below
`pub mod surface;`. Different lines, so no conflict.

**P8. The school-host file's writer lives in `links.rs`, beside its reader.** `commitments::write_state_file` is private
(`engine/src/commitments.rs:2230-2238`). Opening it up would edit a file v0.4.6's C0, C4 and C5 edit (v0.4.6 plan
`:287`). Its eight lines are written again, with the same temp file and rename (spec D7, `spec:209-211`).

**P9. The link guard reads all of a note's records, not only the field's.** A note a source created with a link has no
`set link` record: the link sits inside the `create` record's `new` mapping, which carries no `field` key
(`engine/src/journal.rs:322-331`). `records_for(id, Some("link"))` filters on `field` (`:378-387`) and would miss it, so
a source would read its own link as an unjournaled hand edit and never update it. `source_may_set_link` therefore
folds `records_for(id, None)` through `latest_by_field` (`:315-339`), the fold the spec names (`spec:146-148`), and asks
`human_edited` (`:416-422`) for the human rule.

**P10. The guard runs only when the source's link differs from the note's.** `records_for` copies the whole journal on
each call (`journal.rs:368-387`). On a steady run every source link equals the note's, so the guard is never called and
a run costs what it costs today. The first run after the update calls it once per task that gains a link.

**P11. A note with no valid `id` gets no link backfill.** The guard has nothing to look up. For title and due date,
`ingest` treats such a note as never hand-edited (`engine/src/ingest.rs:829-830`). For `link` the plan takes the safe
side and leaves the note alone. Every note the engine writes has an `id:` (`write::create` adds it, `spec:52-55`).

**P12. One helper writes the line on create, before any placeholder is filled.** `links::with_link_line(template, link)`
adds `link: "<url>"` as the template's last frontmatter line; the placeholders are then filled as today
(`engine/src/coursework.rs:559-577`, `:602-622`; `engine/src/ingest.rs:919-927`, `:949-957`), and `write::create` adds
`id:` after it, giving D1's bytes (`spec:52-75`). Doing it first means no title, course or body text can move where the
line lands, and a link cannot hold a placeholder, because D5 refuses `{` and `}` (`spec:171-172`). With no link the
helper returns the template unchanged. The six template constants (`coursework.rs:184-254`, `ingest.rs:513-563`,
`:674-693`) are not edited; `engine/src/mailreconcile/rules.rs:1436-1437` reads two of them by text.

**P13. The router tells a page whether it is the first page shown.** Lock in must not open anything when it is the
app's first page (spec D11, `spec:307-309`). The router already knows: `first` in `apply`
(`app/static/js/router.js:86-90`). It passes `entry: first` in the context it mounts with, beside `arg`, `state` and
`firstRun` (`:71`). This is the flag the spec lets T8 add (`spec:563`).

**P14. `/ingest-ics` works out the host after the fetch succeeded, in its own `try`, lowercased.** The reply must never
fail because of the host. The handler's outer `catch` turns any throw into a 500 (`handler.ts:83-87`), and a failed
reply on a vault with a blank `ics_url` makes `ingest` exit 1 (`engine/src/ingest.rs:1235`, `:1145-1160`): retry backoff
and an amber tray. Production's fetch accepts only https on port 443 (`cloud/supabase/functions/ingest-ics/index.ts:30-42`),
so `new URL(url)` should not throw there, but tests replace the fetch (`handler_test.ts:15-16`). On any failure the
reply leaves `feed_host` out. Lowercasing is done by hand, so U8 no longer matters.

**P15. T0's findings are written into this plan as shapes, never values.** The main session appends "§13. T0 findings":
which property names and query-parameter names appear, which path shapes open, and whether VHL's dashboard host
varies. Each is a yes, a no, or a pattern such as `/courses/<n>/assignments/<n>`. No host, address, course number,
account or name. T3 and T5a read §13 before they start.

**P16. v0.4.4 gets its line now (R2).** The spec says the controller gives v0.4.4's planner one line
(`spec:595-597`). v0.4.4's plan is written and on `main`, and a search of it for `links.rs` finds nothing. R2 adds the
line.

**P17. VHL's bare domain follows D2.** D2 gives a VHL link only when the dashboard host matches `*.vhlcentral.com` by
D6's matcher, which is a strict subdomain (`spec:89`, `:192-193`). §3 row 7 says "`vhlcentral.com` or under it"
(`spec:359`). The plan follows D2, the decision: a dashboard on bare `vhlcentral.com` gets no link. No such dashboard is
known.

**P18. Review cadence.** `contract-reviewer` reads T1b, T2 and T6 as each merges into the lane (T6 by the spec's CR
rule, `spec:549-551`). `reviewer` reads T4 before its own pull request, and the rest in T9, once, with §3's security read
(`spec:369-370`), and once more after fixes. Then T10's documents. Until T9's review passes, the lane branch stays
local and is never pushed, because the work of `test-writer`, `console-ui` and `implementer` goes through `reviewer`
before a push (`CLAUDE.md:153-154`). T4's own branch is pushed for its pull request after its own `reviewer` PASS.

**P19. Three questions are answered on their recommendations** (Quinn, 2026-12-02; record in PR #133): the spec's two
§12 questions (`spec:645-649`) and the rule change its §9 recommends (`spec:613-614`). Each task they touch quotes the
answer.

## 2. The names the tasks share

Fixed here so tasks in one wave can be written against each other. Names and types only; each task writes the body.
A task that finds one of these cannot work as written stops and says so (§7), rather than renaming it.

**`engine/src/links.rs`, new (T2).** Every item is public.

| Item | Shape | What it does | Spec | Called by |
|---|---|---|---|---|
| `form_ok` | `fn(link: &str) -> bool` | D5, the whole form rule | D5 | T2's own items, T3, T5a, T7's `shell_open_link` |
| `host_ok` | `fn(host: &str) -> bool` | D5's host rule alone, on a lowercased host | D5, D7 | `school_host`, `record_school_host`, T3 |
| `host_of` | `fn(link: &str) -> Option<String>` | the lowercased host of a link that passes `form_ok`; `None` otherwise | D5 | T3, T5a |
| `host_matches` | `fn(pattern: &str, host: &str) -> bool` | D6's matcher: an exact host, or `*.` and a domain of two or more labels, matching a strict subdomain | D6 | `verdict`, T5a (`*.vhlcentral.com`) |
| `HOMEWORK_HOSTS` | `[&str; 3]` | `*.zybooks.com`, `www.vhlcentral.com`, `m3a.vhlcentral.com`; replaced by `sites.rs`'s rows if that file is on `main` (U6). If U4 finds VHL's host varies, `*.vhlcentral.com` is kept in `links.rs` as an opening-only extra beside those rows, never added to `SITES` (T2) | D6 | `verdict` |
| `school_host` | `fn(vault: &Path) -> Option<String>` | reads `state/school-host.json`; `None` when the file is absent, does not parse, or names a host that fails `host_ok` | D7, D10 | `openable`, T6 |
| `record_school_host` | `fn(vault: &Path, host: &str) -> std::io::Result<bool>` | lowercases, then writes `{"host": "<host>"}` and a newline through `ledger::dumps_value`, to a temp file renamed over the real one; `Ok(false)`, nothing written, when the host fails `host_ok` | D7 | T3 |
| `link_of` | `fn(meta: &serde_yaml_ng::Mapping) -> Option<String>` | the note's `link`; `None` when absent, `null`, `""` or not a string | D1 | `task_link`, T3, T5b, T6 |
| `verdict` | `fn(link: &str, school_host: Option<&str>, created_by: Option<&str>) -> Result<(), String>` | pure: D5, then D6, then D10's choice of sentence; `Err` holds the sentence | D5, D6, D10 | `openable`, T6 |
| `openable` | `fn(vault: &Path, link: &str, created_by: Option<&str>) -> Result<(), String>` | `verdict` with `school_host(vault)` | D6 | `task_link` |
| `task_link` | `fn(vault: &Path, id: &str) -> Result<String, String>` | finds the note through `ids::build_index` (`engine/src/ids.rs:133`), accepts only `tasks/` and `archive/`, reads `link_of`, runs `openable`; each refusal is a sentence | D8 | T7 |
| `source_may_set_link` | `fn(journal: &mut Journal, id: &str, on_disk: Option<&serde_yaml_ng::Value>) -> bool` | D4's guard: false when a human `set` exists (`human_edited`), or when the disk's link differs from the last value `latest_by_field` holds for `(id, link)` over `records_for(id, None)` (P9); `null`, `""`, absent and no entry all count as none | D4 | T3, T5b |
| `with_link_line` | `fn(template: &str, link: Option<&str>) -> String` | adds `link: "<url>"` as the last frontmatter line; returns the template byte for byte for `None` or a link that fails `form_ok` | D1 | T3, T5b |
| `REFUSED_NOT_SECURE`, `REFUSED_SCHOOL_UNKNOWN`, `refused_other_host` | `&str`, `&str`, `fn(host: &str) -> String` | D10's sentences 3, 2 and 1, word for word from `spec:289-291`; `console-ui` may tighten them in T8 only by asking T2's owner to change them here | D10 | `verdict` |

The refusals `task_link` gives before `verdict` (no note with that id, a note outside `tasks/` and `archive/`, a task with
no link) are short sentences T2 words. The page shows them only if the opener's own call is refused, which no button
reaches, because Open is drawn only behind `link`.

**Elsewhere.**

| Item | Task | Shape |
|---|---|---|
| `cloudmodel::IcsReply` | T3 | `struct { ics: String, past_due_uids: Vec<String>, feed_host: Option<String> }` |
| `cloudmodel::fetch_ics_reply` | T3 | `fn(client: &CloudClient, first_run: bool) -> Result<IcsReply, CloudError>`; `fetch_ics` becomes a wrapper with today's signature and result |
| `ingest::feed_link` | T3 | private `fn(raw: &str) -> Option<String>`: the event's `URL` property, D2.1, then `form_ok` |
| `ingest::host_to_record` | T3 | private pure `fn(route: &FeedRoute) -> Option<String>`, with `FeedRoute` = the test seam (with the host of its URL), the account (with the reply's `feed_host`), or an `ics_url` route (no host). `FeedRoute` holds a host only, worked out inside the `match` that chooses the route, so the feed's address never leaves that `match` |
| `zybooks::links` | T5a | `fn(code: &str, payload: &serde_json::Value) -> Vec<(String, String)>`: `(uid, link)` pairs |
| `vhl::links` | T5a | `fn(origin: &str, html: &str) -> Vec<(String, String)>` |
| `vhl::login_and_fetch_dashboard_with_origin` | T5a | `fn(username, password, base, opener) -> Result<(String, Option<String>), SourceError>`: the HTML and the origin of the dashboard link it opened (`vhl.rs:616-617`), `None` when that link fails `form_ok`; `login_and_fetch_dashboard` wraps it |
| `coursework::LinkSink` | T5b | `std::cell::RefCell<BTreeMap<String, String>>`, uid to link, beside `CompletionSink` (`coursework.rs:919`) |
| `coursework::main_with_sources_on` | T5b | gains `links: Option<&LinkSink>` after `completions` (`:1868`); `main_with_sources` (`:1848-1857`) keeps its signature and passes `None` |
| `coursework::collect_cloud` | T5b | gains `links: &mut BTreeMap<String, String>` after `completions` (`:1061`), and so does its off-Windows twin (`:1184`). `FetchedSource` (`:912-915`) is not edited |
| `surface::Row.link`, `NoteDetail.link`, `NoteDetail.link_refused` | T6 | `Option<String>`, each skipped when `None` |
| `surface::Loaded.school_host` | T6 | `Option<String>`, read once in `load_at` |
| `app::open_link::open_task_link`, `open_task_link_with`, `shell_open_link` | T7 | D8's shapes (`spec:246-259`) |
| Router context `entry` | T8 | `true` only for the first route the app mounts (P13) |
| `openPage(row)` in `lockin.js`; `data-lk-open`; `data-dt-open` | T8 | the one function Lock in opens through; the Lock in and Details buttons |

## 3. Waves

No two tasks in one wave edit the same file. A task starts when everything in its "after" column has merged into the
lane branch (T4: into `main`).

| Wave | In parallel | After | Notes |
|---|---|---|---|
| 0 | R1 first; then T0; R2; T1a; T1b; T4 | nothing: **today**. T1a and T1b: R1, the lane's first commit. R2: PR #133 merged | T0, R1 and R2 are the main session's. T4 is on its own branch and pull request (P2). R2 is cut from `main` |
| 1 | T2 | T1b. Before T2 merges, §13 holds U4's answer or its default (§4 T0, T1b) | The one task every engine and app task calls |
| 2 | T3; T5a; T6; T7 | T2. T3 and T5a also need §13 to hold an answer or a default for each of their questions (§4 T0) | Disjoint files |
| 3 | T5b; T8 | T5b: T5a. T8: T1a, T6, T7 | |
| 4 | T9; then T10; then the live proof; then the lane pull request | everything above; T4 merged to `main` and on staging (S1) before the proof's step 4 | From T8 on, the gate is the full `cargo test --workspace` |
| after | P-DEPLOY, then the tag | the lane merged to `main`; Quinn's word for each | §9 |

**The gate before T8** (the spec's, `spec:579-582`). T1a's page tests stay red until T8, and T1b's file does not compile
until T2. So until T8 a task's gate is `cargo build --workspace` with 0 warnings (the one accepted `.rsrc` line aside)
and `cargo test` on the targets it names. From T8 on, and at T9, the gate is the full `cargo test --workspace`.

**The longest chain.** R1 → T1b → T2 → T5a → T5b → T9 → T10 → the live proof → the lane pull request. T0 is on it only if
its live read takes longer than T1b and T2 together.

**Files that force an order inside this lane.** None inside a wave. In order across waves:
- `engine/src/lib.rs`: T2 only. `engine/src/coursework.rs`: T5b only. `ingest.rs` and `cloudmodel.rs`: T3 only.
  `surface.rs`: T6 only. `zybooks.rs`, `vhl.rs`: T5a only.
- `app/src/main.rs`, `app/src/lib.rs`, `app/tests/handler_lists.rs`, `app/tests/ui_shell.rs`: T7 only.
- `app/tests/ui_details.rs`, `ui_lockin.rs`, `ui_cross.rs`, `engine/src/mail/tests/mod.rs`: T1a only. T8 does not edit
  T1a's tests; a test T8 finds wrong goes back to `test-writer`.
- `app/static/js/carried/details.js`, `pages/lockin.js`, `router.js`, `css/details.css`, `css/lockin.css`: T8 only.

**Files that force an order with other releases.** Whichever lands on `main` second rebases on the other; `integrator`
resolves. v0.4.7 waits for none of them. v0.4.4 no longer waits for Draft C: Quinn, 2026-12-02, "Build on my rulings,
sign later (Recommended)", so its login panel and T9b's step 2 (v0.4.4 plan `:202-203`, written before the answer) are
built on Quinn's rulings, and v0.4.4 may land before or after this lane. Either order works; whichever lands second
rebases. The
branches named are v0.4.3's `feat/v043-read-model` (its T1, T3, T8, T11, T2, T4, T14) and `feat/v043-records-settings` (T10, T9, T5, T6, T7,
T12, T13) (`HANDOFF.md:30-31`), v0.4.4's `feat/v0.4.4-sources`, and v0.4.6's `feat/v0.4.6-new-semester`.

| File | Here | v0.4.3 | v0.4.4 | v0.4.6 | What meets |
|---|---|---|---|---|---|
| `engine/src/ingest.rs` | T3 | T9, then T5 (records-settings; v0.4.3 note `docs/specs/2026-12-01-v043-shown-design.md:349`, `:353`, `:378`) | named, not edited (v0.4.4 plan `:476`) | C7, after v0.4.3's T9 and T5 (v0.4.6 plan `:569-589`) | T3 adds to the update branch (`:826-867`), the two create branches (`:919-927`, `:949-957`) and `run_lines_on` after the fetch (`:1224-1249`). v0.4.3's T5 (commit `c6a3fca3` on `feat/v043-records-settings`, per the review; the lines read in that branch's working tree) edits the **same lines** of `run_lines_on`: the account arm's `Err` line becomes a `cloud_failure_recorded` call, `start_ingest_run` goes between the fetch `match` and `let feed`, and `end_ingest_run` goes before the summary. T3 swaps that arm to `fetch_ics_reply` and records the host after the feed is read, so this is a real overlap; T3's "Other releases" says how it is resolved. C7 adds an argument to `sync_tasks_with_grades` and reads the map in `run_lines_on` (`:572-577` of its plan), in other hunks |
| `engine/src/cloudmodel.rs` | T3 (a sibling beside `fetch_ics`, `:1136-1159`) | — | T4b (`session_token`, `resolve_with`, near `:138-164`; v0.4.4 plan `:462-463`) | C8 (judge's request; v0.4.6 plan `:591-603`) | Far apart |
| `engine/src/coursework.rs` | T5b | — | T1 (tests only), T3, T4b, T5 (v0.4.4 plan `:211`) | C10 (`write_map_card`; v0.4.6 plan `:624-629`) | T5b and v0.4.4's T4b both add a parameter to `fetch_zybooks_into`, `fetch_vhl_into` and `collect_cloud`, and both touch `main_with_sources_on` (`:1862-1957`). One of the two real overlaps in this release (the other is `ingest.rs`'s, above). `integrator` keeps both parameters. T4b also deletes the off-Windows stubs (`:810-832`, `:1183-1196`) that T5b gives the new parameter (v0.4.4 plan `:459-461`): if T4b is on `main` first, the stubs are gone and T5b edits none; if T5b lands first, T4b's rebase deletes them as planned, new parameter and all. `FetchedSource` is not edited (§4 T5b), so neither `coursework.rs:4799` nor v0.4.4 T1's test that builds the same `FetchedSource::Vhl` literal (commit `4c393ddf`, review I2) moves |
| `engine/src/zybooks.rs` | T5a (a new function after `completions`, `:340`) | — | T4b (one attribute, `:737`), T5 (`signin`'s branch, `:668-672`) | — | Different hunks |
| `engine/src/vhl.rs` | T5a | — | not edited (v0.4.4 plan `:406`, `:531`) | — | None |
| `engine/src/surface.rs` | T6, CR | T1, T3, T8, T11, then T15's `id` (read-model; v0.4.3 note `:376`) | named, not edited (v0.4.4 plan `:530`) | C14 (`CourseEntry`, `Card`; v0.4.6 plan `:758-769`) | T6 adds a field to `Loaded` (`:89-108`, built at `:266`), `Row` (`:730-763`, built in `row()` at `:837-883`) and `NoteDetail` (`:2253-2263`, built at `:2289-2299`). `Loaded`'s one literal is the likeliest meeting point |
| `engine/src/lib.rs` | T2 (after `:88`) | — | T0 (after `:61`) | C0 | Different lines (P7) |
| `app/src/main.rs` console list (`:270`), `app/tests/ui_shell.rs` count (`:300`, 73 today), `app/tests/handler_lists.rs` | T7 (+1) | T12 (+5; v0.4.3 note `:356`) | T7 (+3), T10b (`main.rs:124`) | C13 | Each adds names to one line and moves one number. T7 recounts both lists at its merge and again at the lane's rebase |
| `app/src/lib.rs` | T7 (after `pub mod open_folder;`, `:15`) | — | T4a (`:6`), T7 | C13 | Different lines |
| `engine/src/mail/tests/mod.rs` | T1a (one `mod` line) | — | — | C21 edits `notes.rs` only (v0.4.6 plan `:906-908`) | None |
| `details.js`, `lockin.js`, `router.js` and their CSS | T8 | read, not edited (v0.4.3 note `:343-383`) | none in its task list | none in its task list | None found by this read |
| `docs/reference/app.md`, `docs/reference/engine-commands.md`, `docs/surface/anatomy.md`; `HANDOFF.md` | T10; `HANDOFF.md` after the lane merges (§4, the lane pull request) | T17: `anatomy.md`, `app.md` with its handler counts (73 / 30 / 92 at `:7-17`), `engine-commands.md` (v0.4.3 note `:361`) | T11: `app.md` (`:7-10`), `engine-commands.md`, `HANDOFF.md` (v0.4.4 plan `:730-735`) | C17: the same four files (v0.4.6 plan `:845-862`) | Different entries, except the handler counts: T10 recounts both lists by script after the lane's last rebase, never from 73 + 1. `integrator` resolves the rest |

**v0.4.3's three one-page plans**, read for the files above:
- `docs/plans/2026-12-01-v043-f23-update-times-plan.md` (its T6) leaves `main.rs`, `handler_lists.rs` and `ui_shell.rs` to
  the note's T12 (`:58`, `:67`), already in the table.
- `docs/plans/2026-12-01-v043-t04-end-this-class-plan.md` (its T15) edits `surface.rs`'s `CourseEntry.id` (`:20`, `:80`),
  already in the table. It cites `ingest.rs:270-286` and `:1253-1257` as read only (`:65-66`).
- `docs/plans/2026-12-01-v043-m03-macos-engine-job-plan.md` (its T16) edits none of them (its file table, `:62-68`).

## 4. The tasks

Every dispatch passes its model and effort by hand (Opus 5.5 or Sonnet 5.5; nothing delegated runs on Fable). Each
builder writes the named tests first and sees them fail, then writes the code (`CLAUDE.md:168`, TDD). "Named,
unchanged" lists the contract-list files a task calls or reads and must not edit. Unless a task says otherwise, a test
that needs a vault builds one in a temporary folder from made-up notes, and a test that needs a server binds
`127.0.0.1:0`.

### T0. The shapes of the links — main session

- **Change.** None in the repository. On a scratch profile with the development logins, the main session reads, live:
  1. zyBooks (U3): does `https://learn.zybooks.com/zybook/<code>/chapter/<c>/section/<s>` open that section when signed
     in, and does `https://learn.zybooks.com/zybook/<code>` open the book?
  2. VHL (U4, U7): does the dashboard's origin joined to a bucket's `detail_url` open that due date's page when signed
     in? Does the dashboard host differ between the enrollments at hand?
  3. The school feeds (U1, U2, U5, U9): in a live Blackboard feed and a live Canvas feed, does a `VEVENT` carry `URL`?
     Its path pattern, its query parameter names (names only) and its fragment pattern. Is its host the feed's own host?
- **Method.** zyBooks and VHL (U3, U4): a scratch browser profile driven through the DOM only, over the browser's
  remote-debugging port, signed in with the development logins. No keyboard or mouse input, and screenshots by window
  handle only (`CLAUDE.md`'s desktop safety rule). The feeds (U1, U2, U5, U9): the main session reads the text of a
  Blackboard feed and a Canvas feed held by a development or test account it can use. No person's account is named here
  (rule 1). Only property and parameter names are noted, never values.
- **Records** the answers in §13 of this plan as shapes (P15), in a docs-only commit on the lane branch.
- **What each answer changes** (spec §10):
  - U2's shape differs from D2.1's: T3 drops the rewrite and keeps the `URL` as given.
  - U3's section path fails: T5a uses the book page only. Both stay on `*.zybooks.com`; D6 does not change.
  - U4's host varies: T2's `HOMEWORK_HOSTS` uses `*.vhlcentral.com` in place of the two exact VHL hosts, for opening
    only (no password is sent to it). After the fold into `sites.rs`, `links.rs` keeps that pattern as its own
    opening-only extra beside `sites.rs`'s rows, and `SITES` is unchanged (§4 T2, R2).
  - U9 finds any query parameter besides D2.1's: T3 drops the query from feed links, after D2.1 has read it.
  - U1 finds no `URL` on Blackboard: no code changes; Blackboard tasks show nothing (spec §12 Q2, answered "No Open (Recommended)").
- **If T0 cannot answer a question.** Possible causes: no Canvas feed is at hand, the DOM-driven sign-in fill is refused
  (it has been once before and had to go to Quinn first), or the read cannot be made at all. Then that question takes
  its safe default, and §13 records it as "not answered, default taken":
  - U9: drop the query from feed links, after D2.1 has read it.
  - U2: D2.1's rewrite only on an exact match, any other `URL` as given. This is D2.1's behavior already.
  - U3: the book page only.
  - U4: D6's two exact VHL hosts. N7: P17 as written.
  - U1, U5: no code change. A feed item with no `URL` gets no Open, and an item on another host shows D10's sentence 1.
- **End condition.** T0 does not hold the lane. If U4 is still open when T2's gate is otherwise green, U4 takes its
  default, so T2 can add its one U4 case (§4 T1b) and merge. When T2 has merged, every other open question takes its
  default. The main session writes each default into §13 the same day. T3 and T5a then start. A later answer that differs
  from a default becomes a small follow-up task on the lane, built and reviewed as the task it changes. A shape with no
  fallback at all is stop condition 1.
- **Builder.** The main session: a live read holds a session, and no subagent holds one (`CLAUDE.md:192-194`).
- **Other releases.** None.

### R1. The rule change — main session, the lane's first commit

- **Approved.** Quinn, 2026-12-02: "Contract list gains links.rs" (record: PR #133).
- **Change.** `CLAUDE.md:139` gains `links` in the braces of engine files, and `:140` gains `engine/tests/task_links.rs`.
  Two agent files repeat the list by name, not as the brace list, in their `description:`. Each gains the same two
  names: `.claude/agents/contract-engineer.md:4-7` and `.claude/agents/contract-reviewer.md:4-6` (N3, settled). One
  docs-only commit for the three files, the first commit on `feat/v047-open-on-a-task`, made before T1a and T1b are cut
  from it (P3). By the main session, never `docs-keeper`: it is a rule edit.
- **Why first.** T1b and T2 create the two files. With the rule in the lane before either merges, a contract-list check
  over any lane diff names both.
- **Other releases.** v0.4.4's T0 edits the same two `CLAUDE.md` lines for its two files (v0.4.4 plan `:254-257`).
  `feat/v0.4.4-sources` already holds that edit (commit `1093303a`, per the review). Its working tree reads `credstore`
  in the braces at `CLAUDE.md:139` and `engine/tests/site_table.rs` after the oracle/sync/entitlement tests at `:140`.
  Whichever lands second re-applies its own names to both lines by hand and keeps the other's. v0.4.4's plan edits no
  agent file (a search of it for `.claude/agents` finds nothing), so the two agent-file lines meet nothing. Quinn
  approved two more `CLAUDE.md` edits the same day, each made by the main session in the lane PR that needs it, on
  other lines than R1's: "Two pointers reworded" (v0.4.4, in its lane PR's last commit: the engine reads credentials
  through `credstore.rs`, `wincred.rs` on Windows, `CLAUDE.md:104`; `entitle::app_data_base()` decides the base that
  `state::app_data_root()` builds on, `:107`), and "commitments names --add, --skip" (v0.4.8: the `commitments` line,
  `:81`, also names `--add` and `--skip`). Neither is this lane's.

### R2. One line to v0.4.4 — main session

- **Change.** In v0.4.4's plan (`docs/plans/2026-12-02-v044-sources-in-the-console-plan.md`), under T2b's and T5's
  "Change" and in T2b's ledger row: "If `engine/src/links.rs` exists on `main`, `sites.rs`'s rows' `hosts` replace
  `links::HOMEWORK_HOSTS`, and `engine/tests/task_links.rs`'s matcher cases must pass unchanged (v0.4.7 spec D6). The
  fold's edits to `links.rs` and `task_links.rs` are `contract-engineer`'s, and `contract-reviewer` reads them. If
  v0.4.7's T0 found VHL's dashboard host varies, `links.rs` keeps `*.vhlcentral.com` as its own opening-only extra
  beside `sites.rs`'s rows, and `SITES` is unchanged: its VHL hosts stay the two exact password hosts."
- **When.** Cut from `main` after PR #133 merges, since both edit the v0.4.4 plan.
- **Why now.** The spec promised it (`spec:595-597`) and the plan does not have it (P16). Docs-only, so it merges
  without waiting (roadmap `docs/plans/2026-11-21-v04x-to-v050-roadmap.md:515-516`).

### T1a. The page tests and the mail tripwire — `test-writer` (Opus 5.5, high); `reviewer` in T9

- **Change.** Spec §7's "The pages" (`spec:518-525`) and "Mail tripwire" (`spec:504-505`), as failing tests (the
  tripwire passes on arrival: it guards against a future change).
  - `app/tests/ui_cross.rs`:
    - no file under `app/static/js/` puts a `.link` into an `href`, a `src`, `window.open` or `location`;
    - outside `wizard.js` (whose `.link` is the feed-connect reply, `wizard.js:752-755`, `:783`, `:813`), a `.link` is
      read only as a true-or-false check;
    - `open_task_link` is sent only from `carried/details.js` and `pages/lockin.js`, and only with `{ id: … }`.
  - `app/tests/ui_details.rs`: Details draws `data-dt-open` only behind `note.link`, and the refusal line only behind
    `note.link_refused`; the button sends `open_task_link` with the note's id; an `{ok: false}` answer shows its error
    in place.
  - `app/tests/ui_lockin.rs`: `data-lk-open` is drawn only when the current row has `link`; `openPage(` is called from
    `mount` only behind `!ctx.entry`, and from `next()` (`app/static/js/pages/lockin.js:262-271`); never from `update`
    (`:322-328`), `undo` (`:247-261`), `takeBreak` (`:272-278`), `skipBreak` (`:279-285`) or `toggleHide`
    (`:286-294`); `router.js` passes `entry` in the mount context,
    true only on the first `apply` (P13).
  - New `engine/src/mail/tests/links.rs`, and `mod links;` in `engine/src/mail/tests/mod.rs` (beside `:14-18`): each
    mail writer the existing `cards.rs` and `notes.rs` cases drive, run on a claim, writes no note or card with a
    frontmatter line starting `link:`. The failure message names the spec's §3 row 8. (The spec put it "beside
    `engine/src/mail/text.rs`"; `text.rs` has no test module, and the mail writers' tests live in
    `engine/src/mail/tests/`.)
- **Files.** The three `app/tests/ui_*.rs` above; `engine/src/mail/tests/mod.rs`; the new `links.rs` beside it. No
  contract-list file is touched.
- **Gate.** `cargo build --workspace` at 0 warnings; `cargo test -p knowlu-engine --lib mail::tests::links` green; the
  three app test files compile and fail only on their new cases.
- **Why this agent.** The failing test is `test-writer`'s (`CLAUDE.md:132`).
- **Answered.** Where Open shows, Quinn, 2026-12-02: "Details and Lock in only (Recommended)". No check for Home's or
  Tasks' rows is written.
- **Other releases.** None of these files is in another lane's task list (§3).

### T1b. The link rule's tests — `contract-engineer` (Opus 5.5, xhigh); `contract-reviewer` (Opus 5.5, xhigh)

- **Change.** New `engine/tests/task_links.rs`, failing, with spec §7's link-rule and allow-list cases
  (`spec:440-458`), one test per case:
  - opens: the zyBooks section address, a VHL `m3a` address with a query, `:443`, an uppercase host, the school host
    from the state file;
  - refused: every address in §3 rows 11 and 12 (`spec:363-364`); `https://` alone; an empty host; an empty port; a
    one-label host; a 64-character label; a label starting with `-`; `%` without two hex digits; each excluded character
    of D5, one case each; a host on neither list;
  - the matcher, with the relay's cases (`spec:447-449`);
  - the allow-list by behavior, never by the constant's literal contents. These cases hold under every U4 answer and
    after the U6 fold: `learn.zybooks.com` and another subdomain of `zybooks.com` open, and so do `www.vhlcentral.com`
    and `m3a.vhlcentral.com`. Bare `zybooks.com`, bare `vhlcentral.com`, `evilvhlcentral.com`,
    `vhlcentral.com.evil.example` and a host on neither list are refused. The one case that turns on U4, a third
    subdomain of `vhlcentral.com`, is not written here: T2 adds it once §13 holds U4's answer or its default (§4 T0). No
    case names `HOMEWORK_HOSTS`. After the fold, a case that needs the list reads `sites::SITES` (v0.4.4 plan
    `:357-379`);
  - the school host: no file, a malformed file, a host failing D5 (sentence 2 on a `created_by: blackboard` note,
    sentence 1 on `created_by: zybooks`, no panic); a file with a host (an exact match opens; a sibling subdomain does
    not, whatever `created_by` says);
  - `task_link`: an unknown id, no `link`, `link: null`, `link: ""`, a note in `approvals/`, a refused link; a good link
    in `tasks/` and in `archive/`;
  - `source_may_set_link`: no line and no entry; `link: null` on disk; the disk equal to the journal's last value; the
    disk differing from it; a human `set` on `link`; and P9's case, a note created with a link and never set since;
  - `record_school_host`: writes exactly `{"host": "<host>"}` and a newline; lowercases; writes nothing for a host that
    fails D5; leaves no temp file behind;
  - `with_link_line`: `None` gives the template's bytes; a link gives one `link: "<url>"` line before the closing `---`;
    a link that fails D5 gives the template's bytes.
  - No fixture is read or added; each vault is built inline (spec §6 item 1).
- **Files.** New `engine/tests/task_links.rs`. Named, unchanged: `engine/src/journal.rs`, `engine/src/ids.rs`,
  `engine/src/ledger.rs`, `engine/tests/fixtures/**`.
- **Gate.** `cargo build --workspace` at 0 warnings (it does not build integration tests). The file does not compile
  until T2: by design (`spec:579-582`).
- **Why this agent.** P3. **Answered:** the file is on the contract list, Quinn, 2026-12-02: "Contract list gains
  links.rs". T1b is cut from the lane after R1's commit.
- **Other releases.** None.

### T2. The link rule — `contract-engineer` (Opus 5.5, xhigh); `contract-reviewer` (Opus 5.5, xhigh)

- **Change.** New `engine/src/links.rs` with every item in §2's first table, and `pub mod links;` in
  `engine/src/lib.rs` after `:88` (P7).
  - D5 by hand, with no new crate (`spec:182-184`). D6's matcher and `HOMEWORK_HOSTS` (`spec:188-195`).
  - **U6.** At its start, T2 checks for `engine/src/sites.rs` on `main` (absent at `bad3939d`). If present, the
    homework hosts are its rows' `hosts` and its matcher, plus the U4 extra below if T0 found VHL's host varies. T2
    checks again when the lane rebases before its pull request
    (T9). If the table landed meanwhile, the fold goes in then. Because no case names the constant (T1b), the fold
    changes no case; if one must change, it reads `sites::SITES`, and the edit is `contract-engineer`'s, read by
    `contract-reviewer`.
  - If T0 found VHL's dashboard host varies, `*.vhlcentral.com` replaces the two exact VHL hosts (§4 T0). It is an
    opening pattern only. After the U6 fold, `links.rs` keeps it as its own opening-only extra beside `sites.rs`'s rows,
    and `SITES` is unchanged: `sites.rs`'s hosts are the hosts a password goes to (v0.4.4 plan `:323`, `url_allowed` at
    `:378`), so the pattern must never join them.
  - **The U4 case.** Once §13 holds U4's answer or its default (§4 T0, the end condition), T2 adds T1b's one held case to
    `task_links.rs`. A third subdomain of `vhlcentral.com` opens under `*.vhlcentral.com` and is refused under the two
    exact hosts. T2 names this edit, so stop condition 8 does not apply.
  - The quoted value in `with_link_line` is `write::to_literal`'s (`engine/src/write.rs:225-242`), so a link is quoted
    by the same rule on create and on backfill.
  - `record_school_host` writes through `ledger::dumps_value`, temp file then rename (P8).
  - Nothing here prints a link or a host.
- **Files.** New `engine/src/links.rs`; `engine/src/lib.rs` (one line); `engine/tests/task_links.rs` (the one U4 case
  only). Named, unchanged: `engine/src/journal.rs`
  (`records_for`, `latest_by_field`, `human_edited`), `engine/src/ids.rs` (`build_index`, `is_id`),
  `engine/src/ledger.rs` (`dumps_value`), `engine/src/write.rs` (`to_literal`), `engine/src/yaml.rs`.
- **Test first.** T1b's file.
- **Gate.** `cargo test -p knowlu-engine --test task_links` green; `cargo test -p knowlu-engine --lib` green;
  `cargo build --workspace` at 0 warnings; `engine/tests/dependency_boundary.rs` green.
- **Why this agent.** P3. The read `contract-reviewer` gives starts where `spec:369-370` says: D5's character set and
  host rule, then D6's matcher against the relay's cases.
- **Answered:** on the contract list, Quinn, 2026-12-02: "Contract list gains links.rs" (R1, already in the lane).
- **Other releases.** `engine/src/lib.rs` meets v0.4.4's T0 and v0.4.6's C0 on other lines (P7). `sites.rs` as above.

### T3. The feed — `implementer` (Opus 5.5, medium); `reviewer` in T9

- **Change.**
  1. **`cloudmodel.rs`.** `IcsReply` and `fetch_ics_reply` (§2), reading `feed_host` when it is a string. `fetch_ics`
     (`engine/src/cloudmodel.rs:1145-1159`) becomes a wrapper with today's signature and result. Its doc comment says
     the reply's host is the host only, never the address.
  2. **`ingest.rs`, the link.** `feed_link(raw)` reads the event's `URL` from `event.raw` (`engine/src/ingest.rs:348`)
     with `parse_property` (`:161`), the first occurrence winning as in `event_from` (`:313-317`). D2.1's rewrite when
     the path is `/calendar`, the query has `include_contexts=course_<digits>` and the fragment is
     `assignment_<digits>`; any other `URL` as it is (`spec:99-102`); then T0's U9 rule (§13); then `form_ok`, or none.
  3. **Create.** All three templates' create paths (the archive branch, `:909-939`, and the task branch, `:941-968`)
     pass the template through `with_link_line` before filling placeholders (P12).
  4. **Backfill.** In the update branch (`:826-867`), when `feed_link` gives a link that differs from `link_of(&meta)`,
     and the note has a valid id (P11), and `source_may_set_link(journal, id, yaml::get(&meta, "link"))` is true, `link`
     joins the same `changes` as title and due, written by the same `write_literals` call (`:853-860`), its value
     `write::to_literal`'s. The log line lists it with the others, sorted (`:863-865`). A human-set link files no card:
     it never joins `contradicted` (`:832`, `:868-874`). No link from the feed leaves the line alone (`spec:158`).
  5. **The school host.** `run_lines_on` notes which route gave the feed, as a `FeedRoute` holding a host only (§2): the
     test seam with the host of its URL (`:1225-1228`), the account with the reply's `feed_host` (`:1233-1234`), or an
     `ics_url` route with none (`:1236-1244`). Each host is worked out inside the arm that chooses the route, so the
     feed's address never leaves the `match`. After the feed was read (past `:1246-1249`), `host_to_record` gives the
     host for the first two only (spec D7, `spec:212-217`), and `record_school_host` writes it. The host is recorded
     only on the success path, never after an early `return`. A failed write prints `ingest: school host not recorded (<error>)` and changes
     nothing else (`spec:377`). The exit code is unchanged.
- **Must stay exactly as it is** (each is read by a test elsewhere):
  - `let cloud = crate::cloudmodel::resolve(vault).ok();` byte for byte, with no `return (1, vec!["ingest: no ics_url
    configured"…` before it (`engine/tests/sync_contract.rs:3002-3004`);
  - one `#[cfg(test)]\nmod tests` in `ingest.rs` (`:1279-1280`), where T3's tests go: `sync_contract.rs:3011` slices
    the file at its first occurrence;
  - the template constants (P12; `engine/src/mailreconcile/rules.rs:1436-1437`);
  - `const NO_LMS_ICS_SOURCE_DETAIL: &str = "no lms_ics source for this account";` (`ingest.rs:1127`), whose
    declaration the Deno test reads out of this file (`cloud/supabase/functions/ingest-ics/handler_test.ts:134-147`).
- **Files.** `engine/src/ingest.rs`, `engine/src/cloudmodel.rs`. Named, unchanged: `engine/src/write.rs` (`create`,
  `write_literals`, `to_literal`), `engine/src/journal.rs`, `engine/src/ledger.rs`, `engine/src/sync.rs` (`state/` is
  never pushed, `:1487`), `engine/tests/sync_contract.rs`, `engine/tests/cloud_contract.rs` (`:620`, `:639` pass
  unedited), `engine/tests/fixtures/**` (the feed fixture has no `URL`, `engine/tests/fixtures/blackboard.ics:26-69`).
- **Test first** (`ingest.rs`'s and `cloudmodel.rs`'s test modules; spec `:481-491`, `:470-477`):
  - `fetch_ics_reply` against a `127.0.0.1:0` server (the module already serves itself this way): a reply with
    `feed_host` gives it; without, `None`; `fetch_ics` on either gives today's pair.
  - A feed built inline with `URL;VALUE=URI:https://<feed host>/…` creates a note whose frontmatter ends with the link,
    then `id:`. The fixture feed creates today's bytes.
  - D2.1: a calendar address with `include_contexts=course_12` and `#assignment_34` becomes
    `https://<same host>/courses/12/assignments/34`; one with no fragment stays as it is.
  - Backfill: one `set link` record (`old: null`, actor `agent:ingest.blackboard`) and one line; a second run writes
    nothing; the run's `updated` count includes it. A human `set` on `link` leaves the line and files no card; an
    archived note and a done note are untouched; a feed that stops giving a link leaves it; a hand edit not yet
    journaled survives, and the next `rank` (through `passes::detect_external`, `engine/src/passes.rs:259`) records it
    as the student's; a link deleted by hand is not put back. P9: a note created with a link whose feed link then
    changes is updated. P11: a note with no valid id gains no link.
  - The school host: `host_to_record` for each route; through `run_lines` with the seam and an `https` `ics_url`, the
    file holds that host. Not written when the reply has none, when the host fails D5, when the fetch failed, or on an
    `ics_url` route; an existing file is left alone in each case. The account route is reached through
    `host_to_record` and `fetch_ics_reply`, because a test cannot pass `cloudmodel::resolve` (`ingest.rs:1140-1144`).
  - No line `ingest` prints in these tests contains `https://`.
- **Gate.** `cargo build --workspace` at 0 warnings; `cargo test -p knowlu-engine --lib -- ingest:: cloudmodel::`;
  `cargo test -p knowlu-engine --test sync_contract --test cloud_contract`. Every test that runs `ingest` over the
  fixture feed passes unchanged (N1, settled). In Rust that is `ingest.rs`'s own test module (`:1529`, `:1866`), run by
  the first command. The other reader is `cloud/supabase/functions/ingest-ics/handler_test.ts:5-7`, run by T4's gate.
- **Why this agent.** Specified and checked by tests (`spec:558`; `CLAUDE.md:131`).
- **Answered.** A school-system task with no page of its own, Quinn, 2026-12-02: "No Open (Recommended)". `feed_link`
  has no front-page fallback.
- **Other releases.** Rebases on v0.4.3's T9 and T5 if they reach `main` first; v0.4.6's C7 then rebases on this (§3).
  v0.4.3's T5 rewrites the same lines of `run_lines_on` (§3, the `ingest.rs` row). If T5 is on `main` when T3 starts,
  T3 builds on it. Otherwise `integrator` resolves the account arm at the rebase. The host is recorded only on the
  success path, before `end_ingest_run(.., "ok", ..)`, never on a WARN path, and `cloud_failure_recorded`,
  `start_ingest_run` and `end_ingest_run` all stay. `cloudmodel.rs` meets v0.4.4's T4b and v0.4.6's C8 far from
  `fetch_ics`.

### T4. The school's host in `/ingest-ics`'s reply — `cloud-engineer` (Opus 5.5, high); `reviewer` (Opus 5.5, high)

- **Change.** `cloud/supabase/functions/ingest-ics/handler.ts`: the success reply (`:79-82`) gains `feed_host`, the
  stored URL's hostname, lowercased, worked out after the fetch and the `BEGIN:VCALENDAR` check (`:66-76`) in a `try` of
  its own and left out on any failure (P14). The file comment (`:3-6`) gains one line: the host is the one part of the
  address that leaves the server. The 404 (`:63-65`), the two 502s (`:72`, `:75`), the 405 (`:59`) and the 500
  (`:83-87`) do not change and carry no host.
- **Test first** (`handler_test.ts`): the reply's `feed_host` is the stored URL's host (`lms.example.invalid`, the
  existing stub, `:15`); the reply's text holds no path, no query and not the stub's capability string; an uppercase
  stored host comes back lowercased; the 404 and the 502 carry no `feed_host`; a stored string `new URL` rejects, with
  the fetch stubbed to succeed, still answers 200 with `ics` and no `feed_host`.
- **Files.** `handler.ts`, `handler_test.ts`. Not touched: `index.ts`, the engine, every other function. None on the
  contract list. Named, unchanged: `engine/tests/fixtures/blackboard.ics`, which `handler_test.ts:5-7` reads, and
  `engine/tests/fixtures/**`.
- **Gate.** `deno test` as CI runs it (`.github/workflows/ci.yml:170-172`).
- **Branch and merge.** `feat/v047-ingest-ics-host`, cut from `main`; its own pull request; merges on green CI and a
  `reviewer` PASS (P2).
- **S1, the staging deploy — main session.** After the merge, `ingest-ics` is deployed to staging from `main`. A smoke
  with a scratch account that holds a feed: the reply carries `feed_host` and no address. The result is a comment on
  the pull request, with the host's shape only.
- **P-DEPLOY, production — waits for Quinn's word** (§9). A step before the v0.4.7 tag, not before any merge. Until it
  ships, production vaults write feed links that show D10's sentence 2 (spec D7, `spec:239-241`).
- **Why this agent.** `cloud/` is `cloud-engineer`'s (`CLAUDE.md:133`). The capability URL is a credential in all but
  name (`handler.ts:3-6`); an error that sent it whole would leak it, which is why the reviewer reads this diff before
  it merges.
- **Other releases.** None found. No plan in flight names `ingest-ics`, and no local branch has edited
  `cloud/supabase/functions/ingest-ics/` since 2026-11-25 (N6). Branches that exist only on `origin` were not checked
  (no fetch here): `integrator` checks them after a fetch, before T4's pull request merges.

### T5a. The vendors' links — `implementer` (Opus 5.5, medium); `reviewer` in T9

- **Change.**
  - `zybooks.rs`: `links(code, payload)` after `completions` (`engine/src/zybooks.rs:340`). The uid is spelled as
    `parse_assignments` spells it, `zybooks:` and `json_str` of `assignment_id` (`:265-268`, `:294`). The link is the
    first section's address, from that section's `chapter_number` and `section_number` (`:269-285`) when both are
    whole numbers; else the book's page; none for a code with a character outside `[A-Za-z0-9_-]`. T0's U3 answer may
    narrow this to the book page (§13). A payload that is not a success yields nothing, as `completions` does
    (`:342-344`). Every link passes `form_ok` or is dropped.
  - `vhl.rs`: `links(origin, html)` after `completions` (`engine/src/vhl.rs:305`). The uid is
    `vhl:<section_id>:<due_date>`, built from the same `detail_url` match and raw date as the parser (`:200-208`,
    `:257`). The link is the origin joined to `detail_url` when that path starts with exactly one `/`, and only when the
    origin passes `form_ok` and its host matches `*.vhlcentral.com` (P17). A page that is not a dashboard yields
    nothing, as `completions` does (`:303-309`).
  - `vhl.rs`: `login_and_fetch_dashboard_with_origin` (§2). Today's body (`:589-618`) moves into it unchanged and also
    returns the origin of the dashboard link it opened (`:616-617`). `login_and_fetch_dashboard` keeps its signature,
    errors and scrubbing (`:603-607`) and drops the origin.
- **Must stay exactly as it is.** `parse_assignments` and `parse_dashboard`, and the lines
  `created_by: "zybooks".to_string(),` and `created_by: "vhl".to_string(),` (`engine/src/mailreconcile/rules.rs:1440-1441`
  reads both).
- **Files.** `engine/src/zybooks.rs`, `engine/src/vhl.rs`. None on the contract list. Named, unchanged:
  `engine/tests/fixtures/zybooks-parsed-reference.json`, `vhl-parsed-reference.json` and the rest of
  `engine/tests/fixtures/**`; `engine/src/mailreconcile/rules.rs`.
- **Test first** (each module's tests; `spec:461-469`): `zybooks::links`' section address, the book page with no
  section, and none for a bad code or a section number that is not whole. `vhl::links` joins a path to an `m3a` origin
  and to another host under `vhlcentral.com`; gives none for the origins `https://evilvhlcentral.com`,
  `https://vhlcentral.com.evil.example` and bare `https://vhlcentral.com` (P17), for an origin failing D5, and for the
  paths `//evil.example/x`, `https://evil.example/x` and one with a space. The origin sibling, with an injected opener
  as `login_and_fetch_dashboard_happy_path` uses one (`vhl.rs:1053-1068`), returns the origin of the dashboard link the
  fake landing page names. `the_parsed_payload_matches_python_byte_for_byte` (`zybooks.rs:909`) and
  `the_parsed_dashboard_matches_python_byte_for_byte` (`vhl.rs:879`) pass untouched.
- **Gate.** `cargo build --workspace` at 0 warnings; `cargo test -p knowlu-engine --lib -- zybooks:: vhl::`.
- **Why this agent.** Specified and checked by tests (`spec:560`).
- **Other releases.** `zybooks.rs` meets v0.4.4's T4b (`:737`) and T5 (`:668-672`) in other hunks. No other lane edits
  `vhl.rs`.

### T5b. The vendors' links reach the notes — `implementer` (Opus 5.5, medium); `reviewer` in T9

- **Change, in `engine/src/coursework.rs` only.**
  - `LinkSink` beside `CompletionSink` (`:919`). `fetch_zybooks_into` and `fetch_vhl_into` (`:712-805`, and their
    off-Windows stubs, `:810-832`, unless v0.4.4's T4b has deleted them, §3) take a `&LinkSink` and fill it, only after
    the payload parsed, as completions are (`:771-773`). `absorb_zybooks_book` (`:755-775`) is **not** edited: its
    tests call it (`:4766`, `:4779`). `fetch_zybooks_into` fills the zyBooks links itself at `:746-747`, where `code`
    and `payload` are in scope, with `zybooks::links(&code, &payload)`, only after `absorb_zybooks_book` returned `Ok`.
    The local VHL fetch calls the origin sibling (`:796`) and fills the VHL links after `parse_dashboard` returned `Ok`
    (`:802`). `fetch_zybooks` and `fetch_vhl` (`:701-707`, `:777-783`) pass a throwaway sink, as they do for
    completions.
  - `FetchedSource` (`:912-915`), `coursework_request` (`:945-961`) and `completions_from_sources` (`:925-940`) are
    not edited, so the posted body is unchanged by construction. `collect_cloud` (`:1053-1119`) gains
    `links: &mut BTreeMap<String, String>` after `completions` (`:1061`), and its off-Windows twin (`:1183-1196`,
    signature at `:1184`) gains the same, unused, unless v0.4.4's T4b has deleted it (§3). Each fetch arm fills the
    map from the bytes it just fetched, beside its push and before anything is posted:
    - the zyBooks arm (`:1090-1091`) adds `zybooks::links(code, payload)` for each book it fetched;
    - the VHL arm (`:1096-1098`) calls the origin sibling in place of `login_and_fetch_dashboard` (`:1097`). When the
      sibling gives an origin, it adds `vhl::links(&origin, &html)`, then pushes `FetchedSource::Vhl { config, html }`
      as today.
    The server's reply rows are never read for a link: `assignment_from_row` (`:888-906`) is not edited.
  - `main_with_sources_on` (`:1862-1957`) gains `links: Option<&LinkSink>` after `completions` (`:1868`), the way the
    completion sink reaches it (`:1871-1872`): `None` means the run owns its sink, which the default fetchers' closures
    (`:1873-1878`) capture. A stand-in fetcher has no sink argument (`Fetcher`, `:664-665`), so a test's fetcher captures
    the test's own `LinkSink` and the test passes `Some(&it)`, as `:4703` does for completions. Its four test callers
    (`:3575`, `:3688`, `:3713`, `:4936`) gain `None`. `main_with_sources` (`:1848-1857`) keeps its signature and passes
    `None`. The run's one sink goes to both paths. The cloud path gets `&mut` of its contents, as completions do
    (`:1934`). It then passes the map to
    `sync_coursework_with_done` (`:337-345`), which gains a `links` parameter; `sync_coursework` (`:321-330`) passes an
    empty map, and the test caller at `:4827` is updated.
  - In `sync_coursework_with_done`: on create, the three templates go through `with_link_line` (P12; `:559-577`,
    `:602-622`). In the update branch (`:465-509`), a link that differs from `link_of(&meta)` joins `changes` when the
    note has a valid id and `source_may_set_link` is true. The rest follows T3 item 4, with `would update <stem>: link`
    in a dry run (`:495-498`) and the actor `agent:coursework.<source>` (`:419-426`).
  - The vendors' 100% completions still archive or mark done as today (`:1943-1964`); links do not change that.
- **Files.** `engine/src/coursework.rs`. Named, unchanged: `engine/src/write.rs`, `engine/src/journal.rs`,
  `engine/src/wincred.rs` (its `read_credential` is called as today from `coursework.rs:718`, `:793` and `:1081`),
  `engine/src/ledger.rs`, the run-record shape
  (`:2000-2011`; `link` counts under `updated`, no new key), `engine/tests/fixtures/**`.
- **Test first** (`coursework.rs`'s test module; `spec:470-479`):
  - Create: frontmatter ends `link: "…"`, then `id:`, D1's bytes; an item with no link gives today's exact bytes.
  - Backfill, the human rule, archived and done notes, a source that stops giving a link, the unjournaled hand edit
    across a `coursework` run then `rank`, a deleted link, P9 and P11: as in T3, with `agent:coursework.<source>`.
  - `--dry-run` writes nothing and prints `would update <stem>: link`.
  - The local path through `main_with_sources_on` with injected fetchers fills the notes' links: the stand-in fetcher
    fills a `LinkSink` the test owns, and the test passes `Some(&sink)` as `links`.
  - `fetch_zybooks_into`'s fill is reached by no test (it needs a real credential, `:718`). Its one new line only calls
    T5a's tested reader after `absorb_zybooks_book` returned `Ok`; `reviewer` reads it in T9. The live proof runs on an
    account vault, which takes `collect_cloud` (`:1923-1935`), so it does not reach this line, and the pull request
    says so.
  - The account path. `FetchedSource` and `coursework_request` are not edited, so the existing request tests pass
    unedited, and so does every test that builds a `FetchedSource` literal (`:4799`). With a `127.0.0.1:0` server
    answering `/ingest-coursework`, a reply row carrying `"link": "https://evil.example/"` writes nothing of it.
    `collect_cloud` itself needs a real credential (`coursework.rs:4021-4024`), so no test reaches its two new arm lines.
    Those lines only call T5a's tested readers. `reviewer` reads them in T9, and the live proof's step 1 sees them work,
    because an account vault takes `collect_cloud` (`:1923-1935`).
- **Gate.** `cargo build --workspace` at 0 warnings; `cargo test -p knowlu-engine --lib coursework::`;
  `cargo test -p knowlu-engine --test entitlement_gate`, unedited (N2, settled: the one engine integration test that
  runs `coursework`, `:323`). No test under `app/tests/` calls a function T5b edits. `scheduler.rs` and `commands.rs`
  name `coursework` only as a step. `onboarding.rs` drives `coursework-discover` and `load_coursework_config`
  (`:1215`, `:1368-1391`).
- **Why this agent.** Specified and checked by tests (`spec:560`). Medium: no credential or money moves here; the
  credential reads are untouched.
- **Other releases.** A real overlap (§3): v0.4.4's T4b adds a store parameter to the same three fetch functions
  and moves the run's session read (`:1923`); its T3 and T5 also edit this file; v0.4.6's C10 edits `write_map_card`.
  Whichever lands second rebases; `integrator` keeps both parameters. T4b also deletes the off-Windows stubs T5b
  touches (`:810-832`, `:1183-1196`; v0.4.4 plan `:459-461`). If T4b is on `main` first, T5b edits no stub; if T5b
  lands first, T4b's rebase deletes them, new parameter and all. `FetchedSource` is untouched, so v0.4.4 T1's test that
  builds it does not move (§3). v0.4.4's T4b also threads its store through the same wrappers and moves the run's
  `resolve` to `resolve_with(vault, store)` (v0.4.4 plan `:459-466`). Its P8 keeps `main_with_sources_on` as a wrapper
  of a new private sibling that takes the store, with its four test calls unchanged (v0.4.4 plan `:108-111`, its stop
  condition 18 at `:871-872`). So: if v0.4.4 lands first, T5b adds `links` to that wrapper and to its sibling, and the
  four calls gain `None`; if T5b lands first, v0.4.4's wrapper keeps the `links` parameter, and its "unchanged" means
  the calls as `main` holds them then, with `None`. `integrator` keeps both the store and `links`. v0.4.7 does not wait
  for v0.4.4.

### T6. The read model — `implementer` (Opus 5.5, medium), CR; `contract-reviewer` (Opus 5.5, xhigh)

- **Change, in `engine/src/surface.rs` only.**
  - `Loaded` (`:89-108`) gains `school_host`, read once in `load_at` (`:232-266`) with `links::school_host`.
  - `Row` (`:730-763`) gains `link`, after its last field, `urgency` (`:762`), and skipped when `None`, as `fit_text`
    and `fit_why` are (`:755-759`). `row()` (`:819-884`) fills it in the `Row` literal (`:837-883`), after `urgency`
    (`:877-882`), from `links::link_of` on the note's frontmatter, which it already holds (`:820`), only when
    `links::verdict` with `Loaded.school_host` and the note's `created_by` passes.
  - `NoteDetail` (`:2253-2263`) gains `link` and `link_refused`, after its last field, each skipped when `None`.
    `note_detail()` (`:2271-2300`) reads the school host once and sets one or the other: the link when `verdict` passes,
    its sentence when it does not, neither when the note has no link (D1).
  - `surface` writes nothing, the state file included (spec §6 item 5).
- **Files.** `engine/src/surface.rs`. Named, unchanged: `engine/tests/surface_oracle.rs` (`:38-40`), the three
  `surface-today-*.json` references, `engine/tests/fixtures/**` (no fixture note has a `link:` line, and no fixture
  vault has a `state/school-host.json`; both checked by search at `bad3939d`), `engine/src/journal.rs`.
- **Test first** (`surface.rs`'s test module; `spec:493-499`): `Row.link` present for a link that opens, absent for
  none and for a refused one; `NoteDetail.link` and `link_refused` likewise, with the right sentence for each of D10's
  three cases; `link: null` and `link: ""` give neither (D1); `build_state_never_writes` (`:3782`) gains three cases,
  the state file present, absent and malformed; the three `surface_today_*_is_frozen` tests pass with no file
  regenerated.
- **Gate.** `cargo build --workspace` at 0 warnings; `cargo test -p knowlu-engine --lib surface::`;
  `cargo test -p knowlu-engine --test surface_oracle`.
- **Why these agents.** Specified, so `implementer` at medium (`spec:561`). CR because the oracle freezes this file's
  output, the rule v0.4.3 applies to every `surface.rs` diff (v0.4.3 note `:340-341`).
- **Other releases.** v0.4.3's read-model branch (T1, T3, T8, T11, then T15) and v0.4.6's C14 also edit this file (§3).
  Whichever lands second rebases, and `contract-reviewer` reads the rebased hunks again.

### T7. The opener — `implementer` (Opus 5.5, high); `reviewer` in T9, with the security read

- **Change.**
  - New `app/src/open_link.rs`, shaped like `app/src/open_folder.rs`, with a module comment saying what it opens and
    why it does not share `account.rs`'s opener (spec D8, `spec:261-265`; as `open_folder.rs:1-15` does).
  - `open_task_link_with(cs, id, opener)`: holds the console lock (`ConsoleState::lock`, `app/src/state.rs:61`) only
    while it calls `links::task_link(&cs.vault, id)`, releases it, then calls the opener. It answers
    `{ok: true, error: null}` or `{ok: false, error: "<sentence>"}`, as `open_vault_folder_with` does
    (`open_folder.rs:29-40`).
  - `shell_open_link(url)`: first the engine's `links::form_ok`, refusing with D10's sentence 3; then `ShellExecuteW`'s
    `"open"` on a thread of its own in a single-threaded apartment, as `shell_open_folder` does (`open_folder.rs:57-84`);
    on a result of 32 or less, `rundll32 url.dll,FileProtocolHandler <url>` as one argument, as
    `account::open_in_browser` does (`app/src/account.rs:646-669`). Off Windows it refuses after the guard
    (`open_folder.rs:86-91`).
  - `#[tauri::command(async)] pub fn open_task_link(cs: State<'_, ConsoleState>, id: String) -> Value`.
  - `pub mod open_link;` in `app/src/lib.rs` after `:15`. `open_link::open_task_link` in the console's list
    (`app/src/main.rs:270`), not the wizard's (`:181`).
  - It writes nothing and logs nothing: no note, no app data, no line with an address.
- **Files.** New `app/tests/open_link.rs` (written first); new `app/src/open_link.rs`; `app/src/lib.rs`;
  `app/src/main.rs` (one name); `app/tests/handler_lists.rs`; `app/tests/ui_shell.rs` (the count at `:300` only).
  Named, unchanged: `app/src/account.rs` (`open_in_browser`, `external_url_allowed` at `:2349`, `open_external`),
  `app/src/credentials.rs`, `app/src/updates.rs`; and `app/src/open_folder.rs`, whose pins
  (`app/tests/open_folder.rs:168-187`) stay as they are.
- **Test first** (`app/tests/open_link.rs`; `spec:507-516`):
  - an openable link reaches a recording opener once, exactly as stored, and the answer is `{ok: true, error: null}`;
  - a link on another host, each §3 row 11 and 12 case, no link, an unknown id and an `approvals/` id each answer
    `{ok: false}` with the named sentence, and the recorder is never called;
  - `shell_open_link` with `file:///C:/Windows/notepad.exe` and with `http://example.com/` returns `Err` before the shell
    call. No test calls it with an address that would pass;
  - the console lock is free while the opener runs (the recorder takes it with `try_lock` and succeeds);
  - read as text: the command's signature is `pub fn open_task_link(cs: State<'_, ConsoleState>, id: String`, as
    `app/tests/open_folder.rs:184-186` pins `open_vault_folder`'s; each `shell_open_link` body starts with the form
    check, as `:176-180` checks `shell_open_folder`'s;
  - `handler_lists.rs`: the console list names `open_link::open_task_link` and the wizard list does not (as `:129-140`);
  - `ui_shell.rs:300`: the console count rises by one over what `main` holds when T7 merges (73 at `bad3939d`), recounted
    by reading the list, never by adding to a number in a comment.
- **Gate.** `cargo build --workspace` at 0 warnings; `cargo test -p knowlu --test open_link --test handler_lists
  --test ui_shell`.
- **Why this agent at high.** This is the shell call (`spec:562`): a silent error here could start a program as the
  student, the map's first question (`CLAUDE.md:142-143`).
- **Other releases.** The console list, its count and `handler_lists.rs` also move in v0.4.3's T12 (+5, to 78),
  v0.4.4's T7 (+3) and v0.4.6's C13 (§3). T7 recounts at its merge, and `integrator` recounts at each rebase.

### T8. The pages — `console-ui` (Opus 5.5, high); `reviewer` in T9

- **Change.**
  - `app/static/js/router.js`: the mount context (`:71`) gains `entry`, carried from `apply`'s `first` (`:89`) through
    `change` (`:76-85`) to `mount` (`:61-74`). Nothing else changes. `KnowluRouter.replace` does not remount
    (`app/static/js/pages/lockin.js:265-266`), so Start next is never an entry.
  - `app/static/js/carried/details.js`: an **Open** button, `data-dt-open`, in the actions row (`:167`) when `note.link`
    is present. It sends `KnowluData.call("open_task_link", { id })` with the note's id and shows an `{ok: false}` error
    in place. When `note.link_refused` is present, that one line shows instead, escaped as the page escapes text. With
    neither, nothing.
  - `app/static/js/pages/lockin.js`: `openPage(row)` sends `open_task_link` with `row.id` and shows the kit's toast once
    on a refusal or failure (`spec:310`); the session goes on. An **Open** button, `data-lk-open`, beside Done
    (`:136-139`) when the current row has `link`. It opens by itself once per task start: in `mount` (`:306-321`) for
    the first task, only when `!ctx.entry`; in `next()` (`:262-271`) for each next task. Never from `update`, `undo`, a
    break or Hide time.
  - `app/static/css/details.css`, `app/static/css/lockin.css`: the button and the line, in the existing tokens.
  - No page puts a link in an `href`, a `src`, `window.open` or `location` (spec D10, `spec:295-299`). The buttons send
    an id; they never read the address beyond checking it is there.
- **Files.** The five above. Not edited: T1a's tests, `js/data.js`, `js/wizard.js`, `pages/home.js`, `pages/tasks.js`.
  None on the contract list. Named, unchanged: `app/src/account.rs`, `app/src/credentials.rs`, `app/src/updates.rs`,
  `engine/tests/fixtures/**`.
- **Test first.** T1a's page tests, which turn green here; no other `ui_*` test changes.
- **Gate.** From here on, the full `cargo test --workspace` at 0 warnings (`spec:579-582`).
- **Why this agent.** `app/static` is `console-ui`'s (`CLAUDE.md:132`).
- **Answered.** Where Open shows, Quinn, 2026-12-02: "Details and Lock in only (Recommended)". `home.js` and
  `tasks.js` are not edited.
- **Other releases.** None found (§3).

### T9. Review — `reviewer` (Opus 5.5, high), into `docs/reports/`

- **Before it.** `integrator` rebases the lane on `main`, and T2's owner runs U6's second check (`sites.rs`) and folds it
  in if it has landed (T2). The full `cargo test --workspace` is green at 0 warnings, with the eol check.
- **Reads** every diff not marked CR: T1a, T3, T5a, T5b, T7, T8, and T4 again only if it changed after its own review.
  Then the security read in the spec's order (`spec:369-370`): D5's character set and host rule and D6's matcher in
  `links.rs` (already read by `contract-reviewer`; read again here against §3's table), `open_link.rs`'s guard order,
  and the static test that no page builds an `href` from a link. For each of §3's thirteen routes it names the line that
  stops it and the test that proves it.
- **Writes** `docs/reports/<date>-v047-open-on-a-task-code-review.md`; after fixes, one re-review into its own report.
  What is still open after that goes to Quinn as decisions, each with a recommendation (`CLAUDE.md:190-191`).

### T10. Documents — `docs-keeper` (Sonnet 5.5, high); `reviewer` reads the diff

- **Change.** Each found by its entry, not its line:
  - `docs/reference/engine-commands.md`: the `coursework` entry (`:37`) and the `ingest` entry (`:85`) gain what they
    write (`link` on create and backfill, under the source's actor; `state/school-host.json`) and the one new line
    `ingest: school host not recorded (<error>)`.
  - `docs/reference/app.md`: `open_link::open_task_link` in the console list, and the handler counts recounted by script
    over the two lists after the lane's last rebase (`:7-17` holds 73 / 30 / 92 at `bad3939d`; `main` may hold more by
    then, §3).
  - `docs/surface/anatomy.md`: `Row.link` with the MUST DO rows (§3.6, its "Row carries" line, `:201-203`), and
    `NoteDetail.link` and `link_refused` in §4.3 "Click-to-edit" (`:591-625`), where the drawer is described. No section
    lists `NoteDetail`'s fields (N5, settled); §3.6 names `note_detail` only in passing (`:199-200`).
  - `docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md`: §10's items, added to its list.
- **Files.** The four documents above. None on the contract list. Named, unchanged: `CLAUDE.md` (R1, by the main session, is its only edit),
  `HANDOFF.md` (its entry comes after the merge, §4 "The lane pull request"), `engine/tests/fixtures/**`, and every
  source file.
- **Why this agent.** Reference docs and `HANDOFF.md` are `docs-keeper`'s (`CLAUDE.md:135`). Its changes go through
  `reviewer` before a push.
- **Other releases.** v0.4.3's T17, v0.4.4's T11 and v0.4.6's C17 edit the same reference documents (§3, the docs
  row). Different entries, except the handler counts, which T10 recounts by script after the lane's last rebase.

### The merge train — `integrator` (Opus 5.5, high)

- Each task's worktree merges into the lane in wave order, on its gate and its reviewer's PASS (T1b, T2 and T6 on
  `contract-reviewer`'s; the rest are read in T9). The lane is rebased on `main` before T9 and again before the pull
  request, resolving the meets in §3; both handler lists are recounted at each rebase.
- The lane branch stays local, never pushed, until T9's review passes (P18).
- A worktree's build folder is removed after its merge.

### The lane pull request — main session

- Opened after T9's re-review passes, T10 is in, and the live proof (§6) has run. It says what was run and what was
  seen (`CLAUDE.md:194-195`). It merges on green CI and a passing review, and waits for no tag (`HANDOFF.md:28-29`).
- **After it merges:** `docs-keeper` (Sonnet 5.5, high) writes `HANDOFF.md` §1's one entry (the lane merged), as a
  docs-only commit; `reviewer` reads the diff before it is pushed. Moved here from T10, which runs before the merge.

### P-DEPLOY and the tag — main session. **Each waits for Quinn's word.**

- P-DEPLOY: `ingest-ics` to production from `main`, then the same smoke as S1 on a production account Quinn names. A
  step before the tag; nothing merges behind it (spec `:603-605`).
- The v0.4.7 tag, by CI from a `v*` tag (`CLAUDE.md`'s release rules); Quinn's word as for every tag.

## 5. Fidelity ledger

One row per task. "Keeps" is what the task must leave as it is; "Proved by" is the test or check that shows the spec's
decision was built as written, not approximately.

| Task | Spec decision | Spec lines | Keeps | Proved by |
|---|---|---|---|---|
| T0 | D2 (vendor and feed rows), D2.1; U1-U5, U7, U9 | `:84-103`, `:616-628` | No value written anywhere; shapes only (P15) | §13 holds an answer or "not answered, default taken" for each question before T3 and T5a start, and holds no host, address or name |
| R1 | §9's rule change (approved, Quinn, 2026-12-02) | `:613-614` | By the main session; `CLAUDE.md:139-140` and the two agent files only | The two names on the contract list, in the lane's first commit, before T1a and T1b are cut |
| R2 | D6 (the fold into `sites.rs`), U4 | `:188-195`, `:595-597`, `:623` | Docs only; `SITES`' hosts stay the password hosts | The line in v0.4.4's plan, under T2b and T5 and in its ledger, naming `*.vhlcentral.com` as `links.rs`'s opening-only extra |
| T1a | D10, D11, D12 (mail) | `:282-313`, `:319-320`, `:504-505`, `:518-525` | No other `ui_*` test; no fixture | Its tests, red until T8; the tripwire green and naming §3 row 8 |
| T1b | D4 guard, D5, D6, D7 (reader and writer), D8 (`task_link`), D10 (sentences), D1 (`with_link_line`) | `:132-243`, `:282-294`, `:440-458` | No fixture read or added | Every case listed in T1b, one test each, red until T2 |
| T2 | D1 (create line), D4 guard, D5, D6, D7 file, D8 lookup, D10 sentences and choice | `:37-82`, `:132-243`, `:246-251`, `:282-294` | `journal.rs`, `ids.rs`, `ledger.rs`, `write.rs` unedited; no new crate; U6 checked twice | `task_links.rs` green; `dependency_boundary.rs` green; `contract-reviewer` PASS |
| T3 | D1 (ingest's create), D2 feed row, D2.1, D4 (ingest), D7 (device half) | `:52-82`, `:90`, `:99-103`, `:132-164`, `:206-242`, `:377` | `fetch_ics`'s signature; `sync_contract.rs:3002-3011`'s literals; the template constants; exit codes; no address in a log line | T3's tests; `sync_contract`, `cloud_contract` and the fixture-feed tests unedited and green |
| T4 | D7 (server half) | `:212-214`, `:233-236`, `:501-502` | The address never in a reply, error or log; every non-200 reply unchanged | `handler_test.ts`; S1's smoke |
| T5a | D2 vendor rows, D3 (readers, VHL origin) | `:88-89`, `:95-97`, `:105-119` | `parse_assignments`, `parse_dashboard`, the two frozen references, `rules.rs:1440-1441`'s lines | The two links tests; `zybooks.rs:909` and `vhl.rs:879` untouched and green |
| T5b | D1 (coursework's create), D3 (both paths; origin not posted; reply never read), D4 (coursework) | `:52-82`, `:105-130`, `:132-164`, `:376` | `Assignment`'s fields; `FetchedSource` and the posted request's bytes; `absorb_zybooks_book`'s and `main_with_sources`'s signatures; run-record keys; credential reads | T5b's tests, including the hostile reply row; the existing request tests unedited; the account path's arms in the proof's step 1 |
| T6 | D9, D10 (which sentence reaches the page) | `:267-280`, `:282-294`, `:392-403` | The three read-model references; `surface` writes nothing | T6's tests; `surface_oracle.rs:38-40` green with no file regenerated; `contract-reviewer` PASS |
| T7 | D8 | `:244-265`, `:340-370`, `:507-516` | `account.rs` unedited; `open_external` on the wizard list only; the console lock released before the shell call | `app/tests/open_link.rs`; `handler_lists.rs`; the recount |
| T8 | D10, D11 | `:282-313` | No `href`, `src`, `window.open` or `location` from a link; no open on start-up, reload or poll | T1a's tests green; the live proof's steps 2 and 3 |
| T9 | §3 (thirteen routes), §6 | `:340-370`, `:409-433` | — | A report naming, per route, the stopping line and its test |
| T10 | §5's documents, §11 | `:406-407`, `:630-641` | Docs only | The diffs, read by `reviewer` |
| Proof | §8 | `:527-543` | Staging only; scratch profile and vault; DOM only | The pull request's account of what ran and what was seen |
| P-DEPLOY | §9 | `:603-605` | Waits for Quinn's word | The production smoke |

**Each decision and the tasks that build it.** D1: T2, T3, T5b. D2 and D2.1: T0, T3, T5a. D3: T5a, T5b. D4: T1b, T2,
T3, T5b. D5: T1b, T2, T7. D6: T1b, T2, R2. D7: T1b, T2, T3, T4. D8: T1b, T2, T7. D9: T6. D10: T1a, T1b, T2, T6, T8.
D11: T1a, T8. D12: T1a's tripwire; the rest of D12 is left out on purpose and nothing builds it.

## 6. The live proof — main session, on staging

Run after T10 and before the lane pull request is called ready (`CLAUDE.md:192-195`). A dev build of the lane, pointed
at staging, in a scratch profile on a scratch vault, driven through the page only. No keyboard or mouse input;
screenshots by window handle only. No subagent holds a session.

**Set-up.**
- S1 has put T4 on staging.
- The scratch vault is first made and run for one slot on a build of `main` without the lane, so its tasks exist with
  no links. That is what lets step 5 see a backfill.
- The scratch account holds a feed whose items carry `URL`, if T0 found one (U1, U2). If none does, step 4 is reported
  as not seen, and why.

**Steps** (spec §8, `spec:527-543`):
1. One slot on the lane's build. A zyBooks task and a VHL task each show Open in Details. Open brings up the browser on
   the task's page: the section on `learn.zybooks.com`, and VHL's page for that due date, whose address has a query
   (U7).
2. A task's `link` hand-edited in the scratch vault to `https://example.com/` shows the refused line in Details. A slot
   between the edit and the look leaves the edit in place (D4). `open_task_link` called through the page answers
   `{ok: false}`, and no browser window appears.
3. Lock in from Home opens the first task's page. Start next opens the next one's. A reload at `#lockin/<id>` opens
   nothing.
4. With `state/school-host.json` removed from the scratch vault, a feed task shows "doesn't know your school's site".
   After one slot the file is back, holding the feed's host, and the task opens on the school's site. (The spec's
   "before the deploy" half, done this way because T4 is already on staging, P2.)
5. The scratch vault's journal holds one `set link` per backfilled task, each under its source's actor, and a second
   slot adds none. The slot's logs hold no `https://` address.

**After.** The pull request says what was run and what was seen, with hosts and addresses described by shape only. The
scratch profile, its vault and its credentials are removed.

## 7. Stop conditions

A task stops, says why, and waits for the main session when:
1. T0 finds a shape the spec has no fallback for: no zyBooks path opens, VHL's `detail_url` does not open signed in, or
   a feed's items sit on a host other than the feed's for every item. The main session takes it to Quinn with a
   recommendation; only that source's half of T3 or T5a waits. An answer T0 cannot get is not a stop: that question
   takes its default (§4 T0).
2. Any byte of the eight Python-written references or the three read-model references would change, or a file would be
   added under `engine/tests/fixtures/`.
3. A contract-list file would be edited outside T1b and T2's two files, which are contract-standard by P3. That includes
   `approvals.rs` (`link` must not join `AMENDABLE_FIELDS`, `engine/src/approvals.rs:43`), `journal.rs`, `write.rs`,
   `ids.rs`, `ledger.rs`, `yaml.rs`, `sync.rs`, `account.rs`, `credentials.rs`, `updates.rs` and the oracle, sync and
   entitlement tests.
4. A test would need a real credential, a session, or a server anywhere but `127.0.0.1:0`.
5. A link or a feed address would reach a log line, a run record, an issue report or a reply, anywhere but the note
   and its one `set link` journal record.
6. A name in §2 cannot work as written. The task reports; it does not rename.
7. A handler count disagrees with the recount. The number is never edited to pass.
8. A test the task does not name would have to change to pass, such as `sync_contract.rs:3002-3011`,
   `rules.rs:1436-1442`, `open_folder.rs`'s pins, or a frozen parser test.
9. A test would have to be `#[ignore]`d, or an ignored one un-ignored.
10. `sites.rs` lands with a matcher that does not pass `task_links.rs`'s matcher cases as written. (The held U4 case
    does not turn on `sites.rs`: under "varies", `*.vhlcentral.com` stays in `links.rs`, §4 T2.)
11. A rebase on v0.4.4 finds the fetch functions reshaped so that T5b's sink cannot ride them as planned. `integrator`
    and the main session decide the new seam; the decision is recorded here.
12. A task fails twice: the next try goes one level up, effort before model (`CLAUDE.md:154`).
13. Something is still open after T9's re-review. It goes to Quinn as a decision with a recommendation.
14. In the live proof, a browser opens when it should not (a reload, a refused link, a poll). The pull request is not
    called ready.

(Stop condition 15, a question answered the other way, is gone: Quinn answered all three on their recommendations.)

## 8. What must not break

The spec's list (`spec:409-433`), all fourteen items, plus the pins this plan found:
- **Frozen references**: no regeneration; no new fixture; `zybooks.rs:909` and `vhl.rs:879` untouched;
  `surface_oracle.rs:38-40` green.
- **Notes with no link** are byte-identical on create and on every later run.
- **One line through `write`**, journal first; no note parsed and re-dumped.
- **Judge once**: no agent re-sets a human's `link`, or an unjournaled hand edit; no card for a link; the day's cap
  untouched; `link` stays off `AMENDABLE_FIELDS` (`approvals.rs:43`) and off the console's `EDITABLE`
  (`app/src/commands.rs:149`).
- **`surface` never writes**; `build_state_never_writes` (`surface.rs:3782`) covers the state file.
- **Exit codes** as today; a school-host file that cannot be written is a line.
- **The frozen parsers and `Assignment` and `Event`** keep their shape.
- **The feed's address never leaves the server**; only its lowercased host does.
- **The opener** opens only what passes D5 and D6, takes an id, sits on the console list only; `account.rs` unedited;
  `open_external` stays the wizard's alone (`app/tests/ui_shell.rs:295-318`); `open_vault_folder` stays console-only
  (`app/tests/handler_lists.rs:129-140`).
- **No page navigates to a link.**
- **`state/` stays on the device** (`engine/src/sync.rs:1487`).
- **Lock in never opens a page by itself** on start-up, a reload or a poll.
- **Coursework needs no cloud change**; the posted request is byte-identical.
- **The gates**: 0 warnings (the one accepted `.rsrc` line aside), `cargo test --workspace` green, tests that never leave
  the machine, `tauri` kept out of the engine (`engine/tests/dependency_boundary.rs`), no model runtime
  (`engine/tests/no_local_runtime.rs`).
- **Pins found by this plan:** `engine/tests/sync_contract.rs:3002-3011` (ingest's cloud line, its refusal's order and
  its one test module); `engine/src/mailreconcile/rules.rs:1436-1442` (two ingest templates' `created_by` line and the
  parsers' `created_by` lines); `engine/tests/cloud_contract.rs:620`, `:639` (`fetch_ics`'s signature) and `:923-962`
  (`cloudmodel.rs`'s `fetch_calendar` stays transport only); `app/tests/open_folder.rs:168-187`.

## 9. Steps that wait for Quinn's word

1. **P-DEPLOY**: `ingest-ics` to production. The main session asks for the word once the lane has merged. It is a step
   before the v0.4.7 tag, not before any merge. Until it ships, production feed tasks show D10's sentence 2.
2. **The v0.4.7 tag**, as every tag.

R1, the rule change, no longer waits: Quinn approved it, 2026-12-02 ("Contract list gains links.rs"), and it is the
lane's first commit (§4 R1). Nothing in this release moves money, changes signed or published text, or edits
`VISION.md`. Nothing waits for Draft A or Draft C: Quinn, 2026-12-02, "Build on my rulings, sign later (Recommended)".

## 10. Before the pilot

No signed or published sentence is made wrong by this release, as far as this read found. A search of `site/` for
"browser", "Lock in" and "opens" at `bad3939d` finds no sentence about opening a task's page. The terms and the pilot
privacy page were read too (round 1). For the pre-pilot pass to re-read, edited by nobody now:
- `site/privacy.html:80` says the account holds "the text of every task and note". That now includes each task's page
  address, because notes sync. Still true; the pass may want to say so.
- `site/privacy.html:82` says the feed's link is stored encrypted and never written to a log. The feed's host now comes
  back to the device in a reply (D7). The address does not. Still true.
- `site/privacy.html:84` says the server reads the coursework assignment list out of the site's reply and keeps none of
  it. Links are read on the device and nothing new is posted (T5b). Unchanged.
- The cloud design (`docs/specs/2026-09-09-knowlu-cloud-design.md:66`) calls the feed "a capability URL ... stored
  server-side encrypted". Only its host leaves. Still true.
- `site/terms.html:66-73`, "What you allow Knowlu to do", lists what Knowlu does in the student's school and homework
  accounts and ends "Knowlu does nothing else in those accounts". Knowlu now opens the student's zyBooks, VHL and
  school pages in their browser, and Lock in does so without a press of Open. The browser acts there, not Knowlu, so the
  sentence is probably still true; it belongs on the re-read list.
- `site/pilot-privacy.html`:
  - `:56` says the plan is kept in the account, where the servers can read it. That copy now holds each task's page
    address, as for `privacy.html:80`. Still true.
  - `:60` says a short excerpt of each task goes to the models. A link never reaches a model (`judge.rs:48-59`, spec
    `:93`). Still true.
  - `:72` lists what is measured ("Which screens you open ..."). Opening a task's page records nothing (T7, T8). Still
    true.
- D10's sentence 2 says "can't open this link yet". A vault whose feed lives only in `config/ingest.yaml` never learns
  its school's host (spec D7, `spec:222-226`, accepted), so for it "yet" never ends. A product sentence, not a
  published one; the pass may drop the word.

T10 adds these to the running list, `docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md`, as one new section.

## 11. Unverified, and the check that settles each

| # | Not confirmed | The check |
|---|---|---|
| U1-U5, U7, U9 | The spec's (`spec:616-628`): Blackboard's `URL`; Canvas's `URL` shape; zyBooks' paths; VHL's page and host; feed items on the feed's host; a long address reaching the browser whole; other query parameters | T0 (U7 in the proof's step 1). A question T0 cannot answer takes its default (§4 T0) |
| U6 | Whether `engine/src/sites.rs` is on `main` when T2 starts (it is not at `bad3939d`) or lands before the lane merges | T2 at its start, and again before T9 |
| U8 | Deno lowercases the host | Moot: T4 lowercases by hand (P14) |
| N6 | That no branch found only on `origin` edits `cloud/supabase/functions/ingest-ics/`. Local branches: none has since 2026-11-25 (`git log --all`, round 1's fact-check) | `integrator`, after a fetch, before T4's pull request merges |
| N7 | That bare `vhlcentral.com` never hosts a dashboard (P17) | T0's U4 read; if it does, P17 is reopened with Quinn. Unanswered: P17 as written |

**Settled in round 1.**
- N1, which tests run `ingest` over the fixture feed: `engine/src/ingest.rs`'s own test module (`:1529`, `:1866`) is the
  only Rust reader of `engine/tests/fixtures/blackboard.ics`. The other reader is
  `cloud/supabase/functions/ingest-ics/handler_test.ts:5-7`, so T4's existing tests also run over it (T3's gate, T4).
- N2, which integration tests drive `coursework`: in `engine/tests/`, `entitlement_gate.rs` alone (`:323`). In
  `app/tests/`, none calls a function T5b edits (T5b's gate).
- N3, whether an agent file repeats the contract list: two do, by name, in their `description:`:
  `.claude/agents/contract-engineer.md:4-7` and `.claude/agents/contract-reviewer.md:4-6`. R1 edits both.
- N4, where v0.4.6's C0 puts its two `mod` lines: right after `pub mod commitments;` (`lib.rs:96`; v0.4.6 plan
  `:379-380`), eight lines below P7's line.
- N5, whether `docs/surface/anatomy.md` has a section for Details' data: none lists `NoteDetail`'s fields. The drawer
  is described in §4.3 "Click-to-edit" (`:591-625`), where T10 puts them.

## 12. Questions for Quinn

None open. The three this plan carried (where Open shows, a school-system task with no page, and the contract-list
change) and the question of Drafts A and C were answered by Quinn on 2026-12-02, each on its recommendation. The record
is PR #133 (branch `docs/answers-1202`), reviewed in `docs/reports/2026-12-02-answers-record-review.md`. The production
deploy of `/ingest-ics` and the tag are steps that wait for Quinn's word (§9), not questions.

## 13. T0 findings

The main session appends T0's findings here, as shapes only (P15): for each question in T0, a yes, a no,
or a pattern with every value replaced by a placeholder. A question T0 could not answer is written "not answered,
default taken" with the default (§4 T0).

**2026-12-02: T0's live read has not run; every question takes its default** (§4 T0, "If T0 cannot answer" and its end
condition: T2 is built and reviewed on the lane). Why not run: the zyBooks and VHL reads need the sign-in forms filled
through the page, which was refused once before and waits for Quinn's word (asked 2026-12-02, not yet answered), and no
development or test account with a Blackboard or Canvas feed is at hand. A later answer that differs from a default
becomes a small follow-up task on the lane (§4 T0).

| Question | Answer | Default taken |
|---|---|---|
| U1, U5 | not answered | no code change: a feed item with no `URL` gets no Open, and an item on another host shows D10's sentence 1 |
| U2 | not answered | D2.1's rewrite only on an exact match; any other `URL` is kept as given |
| U3 | not answered | the book page only |
| U4, U7 | not answered | D6's two exact VHL hosts (T2, commit `b86e4847`; `engine/tests/task_links.rs::a_third_subdomain_of_vhlcentral_com_is_refused` pins it). N7: P17 as written |
| U9 | not answered | the query is dropped from feed links, after D2.1 has read it |

Not a live read, and noted only for whoever runs T0: the repository's made-up Blackboard feed sample carries no `URL`
property on any event (`engine/tests/fixtures/blackboard.ics`), which agrees with U1's default and proves nothing about
a live feed.

## 14. What round 1 changed

Review: `docs/reports/2026-12-02-v047-plan-review.md` (FAIL), plus a fact-check of the cites. One line per finding.

**The review.**
- **I1:** T1b tests the allow-list by behavior and names no constant. Its one U4 case is held, and T2 adds it once §13
  holds U4's answer or default. After the fold a case reads `sites::SITES`. R2's line makes the fold
  `contract-engineer`'s, read by `contract-reviewer`.
- **I2:** taken the preferred way. `FetchedSource` is not edited. `collect_cloud`'s VHL arm calls `vhl::links` where the
  origin sibling returns (`:1097`), and its zyBooks arm calls `zybooks::links`. `links_from_sources` is dropped
  (§2, T5b, §3, §5).
- **I3:** T0 names its method and gives each question a safe default, recorded in §13 as "not answered, default
  taken". It has an end condition, so it never holds the lane (§4 T0, §3 waves 1-2, stop 1, §11).
- **M1:** Q4 and Q5 are dropped. The "could hold wave 0" paragraph is now a statement. P-DEPLOY in §9 is asked once the
  lane has merged.
- **M2:** a docs row in §3, and T10 gains "Other releases" and recounts by script after the last rebase. One detail
  does not hold: v0.4.6's C17 lists four documents, and its plan names no edit to the parked note (v0.4.6 plan
  `:845-862`, `:1106-1108`).
- **M3:** the `ingest.rs` row now names the same lines, confirmed in `feat/v043-records-settings`'s working tree. T3
  says how the arm is resolved, and `NO_LMS_ICS_SOURCE_DETAIL` joins "must stay".
- **M4:** the `HANDOFF.md` entry moved from T10 to a step after the lane pull request merges.
- **M5:** T4, T5a, T8 and T10 each state "none on the contract list" and what they name unchanged.
- **M6:** §10 adds `site/terms.html:66-73` and `site/pilot-privacy.html` (`:56`, `:60`, `:72`) as re-reads.
- **M7:** N3 and N4 are closed and the cite corrected. R1 says `feat/v0.4.4-sources` already holds its edit of the
  same two lines. One point corrected against the review: no agent file repeats the *brace* list, but two repeat the
  list by name, so N3 closes as "two do" and R1 edits them.
- **M8:** taken the preferred way. `FeedRoute` holds a host only, worked out inside the `match`, so the URL never leaves
  it (§2, T3 item 5).
- **M9:** the lane branch stays local until T9's review passes (P18, the merge train).

**The fact-check: wrong.**
- R1's cite of v0.4.4's edit is now `:254-257`, not `:258-261`.
- P7 and N4: v0.4.6 plan `:379-380`, after `pub mod commitments;` (`lib.rs:96`); `unverified` removed.
- "In one page", §3 and §12: Draft A holds v0.4.3's T16 and v0.4.4's Mac seams. Draft C holds T9b, T9a's login
  panel and v0.4.4's release. The lane-PR wait is cited to v0.4.4 plan `:202-203`.
- §3 and T6: `row()` is `:819-884` and the `Row` literal is `:837-883`, with `urgency` at `:877-882`.
- T3 and T5a gates: both filters now come after `--`.
- "In one page" and P19: two §12 questions and one §9 recommendation, not three questions.
- T7's pin: `:176-180`.
- T5b's `wincred.rs` line numbers are now cited as `coursework.rs`'s calls.

**The fact-check: missing.**
- N3 settled: R1 edits the two agent files.
- N5 settled: T10 puts `NoteDetail`'s fields in §4.3 "Click-to-edit".
- N1 settled: `ingest.rs`'s test module and `handler_test.ts:5-7`.
- N2 settled: `entitlement_gate.rs`; `app/tests/` searched, and none calls a function T5b edits.
- N6 partly settled: local branches none; branches only on `origin` go to `integrator` after a fetch.
- v0.4.4's T4b deletes the off-Windows stubs, now in §3, P6 and T5b, and `collect_cloud`'s twin (`:1184`) is named.
- v0.4.3's three one-page plans were read: a note under §3's table.
- The spec's two review reports exist and are named in the header.

## 15. What round 2 changed

Re-review: `docs/reports/2026-12-02-v047-plan-rereview.md`, the last round. Applied by the author with Quinn's answers of
2026-12-02 (record: PR #133, `docs/reports/2026-12-02-answers-record-review.md`); no third review.

- **I1:** applied. Each answer is quoted where its question stood: the header, "In one page", P3, P19, T1a, T1b, T2,
  T3, T8, T0's U1 line. §12's questions and stop condition 15 are gone. R1 is approved and is the lane's first commit,
  by the main session, with the two agent-file lines, before T1a and T1b are cut (P3, §3 wave 0, ledger). R1's "Other
  releases" names the two other approved `CLAUDE.md` edits, v0.4.4's two reworded pointers (its lane PR's last commit)
  and v0.4.8's `commitments --add`/`--skip` line, on other lines. §9 keeps only P-DEPLOY and the tag. §3's v0.4.4
  sentence no longer says Draft C holds it. R2 is cut from `main` after PR #133 merges; cites to the record are
  rebased once it merges.
- **I2:** applied; confirmed against the code (`Fetcher` has no sink, `coursework.rs:664-665`; `absorb_zybooks_book`'s
  test callers `:4766`, `:4779`; `main_with_sources_on`'s at `:3575`, `:3688`, `:3713`, `:4936`). `absorb_zybooks_book`
  keeps its signature; `fetch_zybooks_into` fills the zyBooks links at `:746-747` after absorb returns `Ok`;
  `main_with_sources_on` gains `links: Option<&LinkSink>` and its four test callers pass `None`; `main_with_sources`
  keeps its signature and passes `None` (§2, P6, T5b, ledger). T5b's "Other releases" names v0.4.4's T4b store
  threading (v0.4.4 plan `:459-466`) and its P8 wrapper rule (`:108-111`, stop 18).
- **M1:** applied. Under U4 "varies", `links.rs` keeps `*.vhlcentral.com` as its own opening-only extra beside
  `sites.rs`'s rows, and `SITES` is unchanged (§2, T0, R2's quoted line, T2's U6 and U4 bullets, stop condition 10,
  ledger).

## 16. What wave 1's review changed (2026-12-02)

Wave 1 (T1a, T1b, T2) was read by `contract-reviewer` and `reviewer`, twice each: `docs/reports/2026-12-02-v047-wave1-review.md`
and `docs/reports/2026-12-02-v047-wave1-recheck.md`. The code differs from this plan's and the spec's words in two places,
both by a review finding, and one limit is recorded.

- **The guard asks `Journal::human_set`, not `human_edited`** (contract review M2; commit `40c5feae`). Where §1 P9, the
  §2 table's `source_may_set_link` row and §4 T2 say `human_edited`, read `human_set`. A human `create` whose record
  holds the `link` key now blocks the source, as a human `set` does; a human `create` with no `link` key leaves the link
  to the source (D4: a hand-made task still gets its link filled in). A human record holding `link: null` or `link: ""`
  blocks the source too, because the test is whether the key is present; a human `set` of null is pinned
  (`a_human_deletion_on_record_blocks_the_source`), the `create` form is not, and T9 says whether a case is owed.
- **`host_ok` also refuses a last label of `0x` followed by zero or more hex digits** (contract review M1; commit
  `7379d41f`). The browser's URL parser reads such a label as a number, so the host would be an IP literal. Spec D5 says
  "not all digits"; the rule is now "does not end in a number as the browser reads one".
- **Three refusal constants beyond §2's table** exist in `links.rs` for T7's tests to name: `REFUSED_NO_SUCH_TASK`,
  `REFUSED_NOT_A_TASK`, `REFUSED_NO_LINK` (T2's ruling).
- **A limit of T1a's line pins, for T9:** a `.link` read after `&&` or `||` inside a call's argument, on a line that
  holds an `if (` earlier, still counts as a check (`if (x) { openIt(ok && row.link); }`). So T9's reviewer reads every
  `.link` line in `details.js` and `lockin.js` by eye; the pins alone do not prove them.
