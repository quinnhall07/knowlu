# v0.4.6: a new semester, the core (the plan)

**Date:** 2026-12-02. **Status:** reviewed twice. Round 1 (`docs/reports/2026-12-02-v046-plan-review.md`, FAIL)
and its fact-check are applied; §12 lists what changed. Round 2 (`docs/reports/2026-12-02-v046-plan-rereview.md`, FAIL: two
Important and two Minor findings, each a text fix) is applied by its author; §13 lists what changed. There is no third
review (`CLAUDE.md`, "Workflow"); what is Quinn's is in §11.

**Size: Contract.** The release adds class-note fields and two card kinds. It changes notes a vault already holds. C5
edits `engine/src/approvals.rs`, which is a contract-list file.

**What it carries out.**
- The spec: `docs/specs/2026-12-01-new-semester-core-design.md`, decisions D1 to D12. All eight §5 answers are applied
  as recommended (spec `:1198-1269`).
- The authority above the spec: Amendment 2026-11-21d to the cloud design, which Quinn signed on 2026-12-02
  (`docs/specs/2026-09-09-knowlu-cloud-design.md:1556-1575`, main). It is on `main`: PR #112 merged `90e86e10` (merge
  `b18cdccd`, 2026-12-02). It was read in worktree `draft-d`, and the block on `main` is byte-identical to it (the
  round-1 review's `diff`). This branch, cut at `d550ea45`, does not carry it. The spec is on `main` too (PR #116,
  `b147cf83`).
- The roadmap: section 5.12 (`docs/plans/2026-11-21-v04x-to-v050-roadmap.md:1316-1385`) and the v0.4.6 row (`:611`).

**Quinn's steer, as this plan applies it.** Quinn wrote: "In fact, going forward, can we just forget about terms of
service, privacy policy, and specific wording? I just want to make the product how I want and make it well. Then,
before the pilot, we can work out what needs to be updated."
- No task waits for any of these: an account count, a notice period, an unsigned draft, or the wording of a signed or
  published text. Drafts A, C and E are parked. Draft D is signed, and it is this release's authority.
- No task edits `site/terms.html` or `site/privacy.html`.
- In the spec, `docs-keeper` checks the privacy page and could stop the plan over a missing word (spec §3.6,
  `:1166-1174`). That check is no longer a stop. It becomes §9, "Before the pilot".
- §9 lists every signed or published sentence this release makes stale.
- Speed comes first. The deadline is the day 2027-01-11, sooner if possible (amendment sentence (5); Draft D Q1).
- Asked whether finished work waits for a v0.4.2 release.
  Quinn, 2026-12-02: "Merge as it passes, tag later (Recommended)"
  - So finished work merges to `main` on green CI and a passing review, no task waits for any tag, and every tag is
    still asked of Quinn.
  - PR #125 (`docs/handoff-build-first`) records this in `HANDOFF.md` §1 and in the dated marker on the roadmap's
    constraint 2 (`:516` on that branch), which no longer holds work back. This plan cites it and does not repeat it.

**Where code is cited.** This worktree, `docs/v046-plan`, was cut from `origin/docs/v046-new-semester-core`, not from
`origin/main` (`.git/logs/refs/heads/docs/v046-plan`).
- Its code is therefore `d550ea45`, the same as the spec's. A citation with no other label is to this code.
- `origin/main` is at `d3374b64` (`.git/refs/remotes/origin/main`, the merge of PR #124). Main's code was read in worktree
  `v044-plan`, which is `3efddada` plus one docs commit. A citation marked "main" was read there.
  - No code changed between `3efddada` and `d3374b64`: `git diff --stat` over `engine`, `app`, `cloud`, `site` and
    `scripts` prints nothing (round-1 fact-check). So every code citation marked "main" holds at `d3374b64`.
  - Two docs did change: the cloud design (the signed amendment) and the syllabus spec (S1's markers). Those two are
    cited "main" from `draft-d`'s text, which the round-1 review found byte-identical on `main` (§1 item 7).
- That worktree also holds three documents this plan uses: the T-04 plan
  (`docs/plans/2026-12-01-v043-t04-end-this-class-plan.md`), the v0.4.3 note (`docs/specs/2026-12-01-v043-shown-design.md`)
  and the v0.4.4 spec (`docs/specs/2026-12-01-sources-in-the-console-design.md`).
- Anything not confirmed is marked `unverified`, together with the check that settles it.

**How the tasks are numbered.** The tasks keep the spec's numbers, C1 to C19 (spec §3.1, `:917-938`), with these
additions:
- C0 is new. It opens the helpers in `commitments.rs` that C1 and C2 need, because those helpers are private today.
- C2 is split into C2a and C2b. Only C2b depends on C3.
- C20 is new. It fixes the scratch-vault script so that Proof 2 can run.
- P1 was to land the signed amendment on `main`. It is done (§1 item 7).
- R1 asked what a class name means in the mail service's answer. It is settled from the code (§5, R1).
- C21 is new. It sends a mail item for a retaken class to the current class (§5, C21).

## 1. What the reading found that the spec does not say

The reviewer should start here.

1. **Spec §4 item 8 is settled.** That item asked how to name the profile's own session target.
   - The answer is `account::session_target(profile_id)` (`app/src/account.rs:107`, main).
   - `attach_in` already stores a feed under that target with
     `store_source(&api_base(), &session_target(profile_id), kind, &url)` (`account.rs:1031`, main). `store_source`
     takes the target as an argument (`app/src/lms_link.rs:801`, main).
   - The console finds the profile id at `cs.settings.lock().unwrap().profile_id` (`app/src/state.rs:263-264`).
   - C13 calls these. `account.rs` is a contract-list file. C13 names it as a dependency and does not change it.
2. **The scratch-vault script leaves out `commitments/` and `grades/`.** `scripts/scratch-vault.ps1:10` copies nine
   folders and neither of these.
   - A copy of a fall vault made with it has no meetings. Every fall class is then undated (D1.1), so Proof 2 would
     never see a term-end card, and its grades step would have nothing to read.
   - C20 adds the two folders. Proof 2 waits for C20.
3. **C6 does not need to re-read the commitments after the term passes write `until:`.**
   - The week reads the notes afresh (`engine/src/weekcal.rs:192-193`).
   - Each note's own `until:` stops its time from counting straight away (`:303-305`).
   - The only later use of the run's set is `record_baseline` (`cli.rs:629-633`), and it reads only
     `set.planning_day` (`engine/src/commitments.rs:5359-5366`).
   - `detect_changes` stops watching a note once its `until:` is before today (`commitments.rs:4011`). D4.4 and D4.6
     always write a date before today, so ending a meeting never triggers a `commitment-check` card.
4. **The day's cap needs no change.** Every card except an `events-digest` counts as one proposal
   (`engine/src/approvals.rs:1116-1124`). `count_proposals_created` counts across both `approvals/` and `archive/`
   (`:1144-1163`).
5. **The helpers C1 and C2 need are private.** These functions in `commitments.rs` have no `pub`:
   - `field_text` (`:216`), `compact` (`:594`), `d4_fallback` (`:607`) and `to_code_exempt` (`:651`);
   - `active_courses` (`:855`) and `course_key` (`:2531`).

   The claim reading that D1.1 needs ("the codes a note claims") sits inside `code_table`'s loop (`:744-765`). C0
   opens these helpers and pulls that reading out into a function. It changes no behaviour, and C1, C2a and C4 can
   then run in parallel.
   - Two things C3 uses are already visible to a new `term.rs`, so C0 does not open them: `front_matter`
     (`pub(crate)`, `:475`) and `enum Field` with its `Flow` arm (`pub`, `:459-463`).
   - `commitments::file_card` (`:2915`) is public, but it refuses any kind outside `LOCAL_CARD_KINDS`
     (`:2925-2927`), and both term cards sync. So `term::file_card` is its own filer (§3). C0 neither opens nor
     changes `commitments::file_card`.
6. **Cited lines have moved.**
   - The spec's `decide` is `decide_in`, at `app/src/commands.rs:361-373`. The spec cites `:361-369`.
   - `answer_card_inner` is at `:379-406`. The spec cites `:375-406`.
   - In `cloudmodel.rs`, the list of slugs sent to the model is at `:350-355` here and at `:364-369` on main.
7. **The signed amendment is on `main`, so P1 is done.** PR #112 (head `docs/amendment-draft-d-new-semester`) merged
   `90e86e10` as `b18cdccd` on 2026-12-02; `gh pr view 112` reads MERGED (round-1 fact-check).
   - On `main`, the amendment (`docs/specs/2026-09-09-knowlu-cloud-design.md:1556-1575`) is byte-identical to
     `draft-d`'s, and S1's marker is at `docs/specs/2026-10-05-syllabus-class-times-design.md:1216-1217` (round-1
     review, checked with `diff`).
   - This branch does not carry them, because it was cut at `d550ea45`. C17 cites them on `main`.

## 2. Who runs which agent, and how reviews are routed

| Agent | Model and effort |
|---|---|
| `implementer` | Opus 5.5, medium. C13 runs at high, because it saves a calendar link, which is a capability URL, to the account |
| `test-writer`, `console-ui`, `reviewer`, `cloud-engineer`, `integrator` | Opus 5.5, high |
| `contract-engineer`, `contract-reviewer` | Opus 5.5, xhigh |
| `docs-keeper` | Sonnet 5.5, high |
| `mechanical`, `explorer` | Sonnet 5.5, medium |
| `researcher` | Sonnet 5.5, high. Opus 5.5, high, when a money, legal, privacy or contract-list decision rests on it. No researcher is planned |
| `planner`, `debugger` | Opus 5.5, xhigh |

- No delegated agent runs on Fable. Every dispatch passes the model and the effort by hand, because a running session
  keeps the agent definitions it started with.
- **Review routing.**
  - A diff marked **CR** goes to `contract-reviewer`: one that touches a contract-list file, writes vault bytes that
    become format, changes the read model the oracle freezes, or saves a credential-like value (spec `:909-912`).
  - Every other diff goes to `reviewer`.
  - Each review report lands in `docs/reports/`.
- **TDD.** Every task writes its test first and sees it fail. No task writes out more than about 40 lines of code in
  this plan.
- **Builds.** At most four builds run at once, counting v0.4.3 and v0.4.4 builds in flight (roadmap `:558`). When those
  releases are building, the main session starts fewer of this plan's tasks.
- **Two failed attempts** on a task move it one level up, effort before model (`CLAUDE.md`).

## 3. The interfaces every task builds against

These names come first so that three groups can work in parallel:
- C16 can write its tests before the code exists;
- C2b, C5, C6 and C13 can be built against C1 and C3 while those are still in review;
- C7 and C8 can be built against C2's map.

The owning task decides each type's internals. A change to a name, an argument or a meaning below must be reported to
`integrator` and to C16's author before it merges. Arguments use the crate's existing types: `Commitments`
(`commitments.rs:100`), `Codes` (`:830-842`), `Journal` (`journal.rs:341`), `WriteContext` (`write.rs:190-204`) and
`jiff::civil::Date`.

**`engine/src/commitments.rs`, opened by C0.** C0 adds no behaviour.
- `pub(crate) struct ClassClaim { slug, status, codes }` and `pub(crate) fn class_claims(vault) -> Vec<ClassClaim>`.
  - There is one entry per readable `courses/*.md` note, in file-name order.
  - `codes` is the set of compact codes that `code_table` takes from the note's `code`, `title` and `name` fields and
    from its slug, using the same exempt set (`:744-765`).
  - `status` is the note's `status:` text, empty when the field is absent.
  - `code_table` is rewritten to read this function. Its output stays the same.
- `pub(crate)` visibility for `field_text`, `compact`, `d4_fallback`, `to_code_exempt`, `active_courses` and
  `course_key`.

**`engine/src/term.rs`, built in C1 and C3.**
- Constants:
  - `ACTOR = "agent:knowlu.term"` and `RESTORE_ACTOR = "agent:knowlu.term.restore"` (D4.5, D4.7);
  - `END_KIND = "term-end"` and `LEFTOVERS_KIND = "term-leftovers"` (D4.1, D6.1).
- `ClassNote { id, rel_path, slug, title, code, status, term, ends }` and `classes(vault) -> Vec<ClassNote>`.
  - This lists every readable class note in slug order.
  - The slug is read as `active_courses` reads it (`commitments.rs:871-872`).
  - `is_current()` returns true when `status` is empty or `active` (`:867-869`).
- C1's functions:
  - `meetings_of(class, all, set, codes) -> Vec<&Commitment>`, D1.1's single rule for which meetings belong to a class.
  - `end_date(class, all, set, codes) -> Option<Date>` returns the later of `ends:` and the latest `until:` (D1.1).
  - `end_bound(vault, class, all, set, codes, journal) -> Option<Date>` (D1.1).
    - An ended class with no end date takes the vault-local day of the last `status` write that set `archived`.
    - That record is found with `Journal::records_for` (`journal.rs:378-387`).
    - The day is computed in the zone from `cli::vault_zone` (`cli.rs:122`).
  - `state(vault, set, codes, today) -> TermState { ended, held_back, running, undated }` (D1.4, D1.5).
    - Each list is in slug order.
    - Each dated class carries its end date.
    - Each held-back class carries the task that holds it back.
  - `label_for_new(vault, set, codes, today, ends: Option<Date>) -> String` gives D2.1's `YYYY-MM` label.
- C3's functions:
  - `file_card(vault, kind, list: (&str, Vec<String>), title, body, today, ctx, journal) -> Result<PathBuf, String>`.
    - It writes D4.1's fields in D4.1's order, through `commitments::front_matter` (`commitments.rs:475`).
    - The list goes on one line as `commitments::Field::Flow` (`:459-463`).
    - It does not call `commitments::file_card`, which refuses every kind outside `LOCAL_CARD_KINDS` (§1 item 5).
    - The card gets an `id:` minted with `ids::new_id("appr")` (`ids.rs:71-75`) and lives at
      `approvals/<kind>-<id>.md`.
    - It is written with `write::create`, which keeps an id already in the text (`write.rs:483-485`).
  - `end_meetings(vault, set, codes, today, only: Option<&[String]>, ctx, journal) -> Vec<String>` (D4.6).
    - It returns warnings.
    - `only` limits it to the given class ids; `classes::add` uses this.
  - `restore_meetings(vault, set, codes, ctx, journal) -> Vec<String>` (D4.7).
  - `run_passes(vault, set, codes, today, budget, ctx, journal) -> Passes { filed, withdrawn_pending, warnings }`.
    - It runs, in this order: `end_meetings`, `restore_meetings`, the term-end card's withdrawal and filing, then the
      leftovers card's withdrawal and filing (D4.2, "Where the passes run").
    - `budget` is the day's `daily_approval_budget`. It is recounted with `count_proposals_created` before each
      filing, as `cli.rs:958` does.
  - `enum Settled { Executed { warnings }, Returned(String) }`.
  - `settle_end(vault, meta, today, ctx, journal) -> Result<Settled, WriteError>` (D4.4). It always ends `Executed`.
  - `settle_leftovers(vault, meta, today, ctx, journal) -> Result<Settled, WriteError>` (D6.3). It returns `Returned`
    when the card has no `keep:`.
  - `check_leftovers_answerable(vault, target, today) -> Result<(), String>` and
    `keep_literal(vault, target, ids: &[String]) -> Result<String, String>` (D6.3).
    - Their shape follows `commitments::check_answerable` (`commitments.rs:3717`) and `answer_literal` (`:3690`).

**`engine/src/classes.rs`, built in C2a and C2b; C21 adds one function.**
- C2a's functions:
  - `slug_for(vault, base, term) -> String` (D3.1, D3.2, D3.3 row 2) has its own copy of the first-free-slot rule,
    because `write::free_slot` is private (`write.rs:516-526`).
  - `current_with_code(vault, code_or_label) -> Option<String>` compares codes in compact form (D3.3 row 1).
  - `ends_date(vault, raw: &str) -> Option<Date>` turns the school's timestamp into a vault-local date with
    `cli::vault_zone`, as `grades::apply` does (`grades.rs:525`).
  - `note_text(title, name, slug, code, term, ends: Option<Date>) -> String` produces D2.6's exact bytes.
    - The frontmatter's order is `title`, `name`, `slug`, `code`, `status: active`, `term`, then `ends` only when it is
      present, then the body. `status` is always `active`, so it takes no argument. The first five keep the wizard's
      order today (`app/src/scaffold.rs:831-837`). C2a's test pins this order.
    - It writes the note through `yamlemit::safe_dump_block` (`yamlemit.rs:204`).
    - `ends` is a `Node::Date`.
    - The body is the wizard's exact text today (`app/src/scaffold.rs:839`): the frontmatter's closing `---`, a blank
      line, `## Grade weights`, a blank line, then `Fill this in from your syllabus — Knowlu uses it to decide what
      matters.` and a newline. C2a's test pins these bytes.
    - The wizard calls it too (C11).
  - `struct NewClass { code, name, label: Option<String>, ends: Option<String> }`. `ends` is the school's raw
    timestamp.
- C2b's functions:
  - `course_map(vault) -> EffectiveMap` builds D5.3's steps 1 to 3.
  - `EffectiveMap::lines() -> &[(String, String)]`.
  - `EffectiveMap::lines_for(due: Option<Date>) -> Vec<(String, String)>` applies D5.3's step 4.
    - Its lines have the type that `ingest::match_course_fields` takes (`ingest.rs:270-273`).
  - `current_slugs(vault) -> BTreeSet<String>` is used by `judge` (D5.5).
  - `still_listed(vault, captured: &[NewClass]) -> BTreeSet<String>` returns the ids of current classes whose code the
    school's list still carries, compared in compact form (D5.1 step 2). C13 returns it to the page.
  - `add(vault, ended: &[String], new: &[NewClass], today, student_ctx, journal) -> Result<Added, String>`. It works in
    this order:
    1. It refuses an empty `new`.
    2. It runs `term::end_meetings` for the `ended` ids as `term::ACTOR` (D5.1 step 4; Q7).
    3. It creates each note as the student (D3, D2.2).
    4. It runs D5.4's attachments as `term::ACTOR`, via `dashboard`.
    - It returns `Added { created, already_current, attached, warnings }`.
- C21's function:
  - `EffectiveMap::course_for(course: &str, due: Option<Date>) -> String` gives a mail item's class (§5, C21).
    - It returns the current class that claims the same code by D3.5 (b) only for an ended class's slug that the test
      `lines_for(due)` applies leaves out. Anything else comes back unchanged.

## 4. Waves, and what starts before "End this class" and v0.4.4

**How branches flow.**
- `integrator` cuts the v0.4.6 integration branch from `main` and names it.
- A task with no predecessor in this release branches from `main`. Any other task branches from the integration
  branch, once its predecessors are merged there.
- A task merges into the integration branch on green tests with 0 warnings and a PASS from its reviewer. No step into
  that branch needs Quinn's word.
- The integration branch merges to `main` after Proof 1, on green CI and a passing review, once v0.4.4's shared tasks
  below are merged to `main` (or §11 Q1 puts v0.4.6 first). It waits for no tag: constraint 2 (roadmap `:515-516`) no
  longer holds work back (Quinn's answer in the steer above; PR #125's marker). The v0.4.6 tag is still Quinn's (§10).
- **No task waits for a tag.** v0.4.4's tag waits on Draft C. *(Changed 2026-12-02: it does not; Quinn, 2026-12-02: "Build on my rulings, sign later (Recommended)", whose description read: "v0.4.4's sign-in panel and the Mac work are built and merged on what you have already ruled. Both amendment texts are written and signed in the pre-pilot pass." v0.4.4's login panel (T9a, T9b step 2) and release are built and merged on Quinn's rulings, and Draft C is signed in the pre-pilot pass.)* v0.4.4's D12 says that if v0.4.4 is ready first, "the
  whole release waits" (`docs/specs/2026-12-01-sources-in-the-console-design.md:1004-1005`, main), and its §8 Q9
  records that Draft C is not written yet (`:1620-1628`). Draft C is parked under Quinn's steer. Under Quinn's answer,
  nothing in this plan waits on v0.4.4's tag; tasks here wait only for v0.4.4's named tasks to be merged to `main`:
  - C18 waits for the v0.4.4 tasks whose files this release shares, not for the tag. They are T2 and T4a
    (`engine/src/lib.rs`), T4b (`cloudmodel.rs`), T5 (`coursework.rs`), T6 (`scaffold.rs`), T7 (`main.rs`,
    `app/src/lib.rs` and the handler-list tests) and T9a (`sources.js`, `class.js`) (v0.4.4 spec, task table,
    `:1310-1318`, main).
  - If those tasks are late, §11 Q1 says what happens.

**Within a wave, no two tasks edit the same file.** C0 creates `term.rs` and `classes.rs` and adds both `mod` lines,
so `engine/src/lib.rs` is edited once in this release. v0.4.4's T2 and T4a add their own lines to that file (v0.4.4
spec, task table). `integrator` merges those at the rebase on v0.4.4 (spec `:945-947`).

| Wave | Tasks that run in parallel | A task starts when |
|---|---|---|
| 0 | C20 (a script), C0; the main session makes Proof 1's scratch vault (§6). P1 is done (§1 item 7), and R1 is settled from the code (§5, R1) | now |
| 1 | C1, C2a, C4, C12, then C9 and C16 as build slots free | C0 is in the integration branch. C12, C9 and C16 need nothing first |
| 2 | C3 | C1 is in |
| 3 | C5; C2b | C5: C3 and C4 are in. C2b: C2a and C3 are in |
| 4 | C6; C8; C13 | C6: C5 is in. C8: C2b is in. C13: C2b, C3 and C12 are in |
| 5 | C7; C14; C21 | C7: C2b is in, and v0.4.3's T9 and T5 are on `main`. C14: C1 and C3 are in, and v0.4.3's T1, T3, T8, T11 and T15 are on `main`. C21: C2b and C4 are in, and C16's `new_term_add.rs` is in |
| 6 | C10; C11; C15a; C15b | C10: C4 is in, and v0.4.4's T5 is on `main`. C11: C1 and C2a are in, and v0.4.4's T6 (and T10b, if it merged) is on `main`. C15a: C13 and C14 are in, and v0.4.3's T13 and T15 and v0.4.4's T9a are on `main`. C15b: C9, C13 and C14 are in, and v0.4.3's T4 and T15 and v0.4.4's T9a are on `main`. If §11 Q1 puts v0.4.6 first, all four build on `main` as it stands |
| 7 | C17, then C18, then C19 | everything above is in, and v0.4.4's T2, T4a, T4b, T5, T6, T7 and T9a are on `main` (not v0.4.4's tag); or §11 Q1 puts v0.4.6 first |

**What starts before "End this class" (T15, the T-04 plan) and v0.4.4 merge.** These are the dependencies the brief
named.
- **They start now, on nothing but each other.** C20, C0, C1, C2a, C3, C2b, C4, C5, C6, C8, C9, C12, C13, C16 and
  C21. No v0.4.3 or v0.4.4 document this plan read (the v0.4.3 note, the T-04 plan, the v0.4.4 spec) plans an edit to
  `enrich.rs`, `engine/src/mail/` or `lms_link.rs`.
- **Some of these also edit files that v0.4.3 or v0.4.4 changes.** Each is rebased when the other release's task lands
  on `main`, and the rebase checks the D12 assumption named in the third column.

  | File | Tasks here | The other release's task | Assumption |
  |---|---|---|---|
  | `commitments.rs` | C0, C4, C5 | v0.4.3 T15 (`check_course_status`) | A8 |
  | `cli.rs` | C5, C6 | v0.4.3 T8 | — |
  | `grades.rs` | C9 | v0.4.3 T3 | A6 |
  | `cloudmodel.rs` | C8 | v0.4.4 T4b | B6 |
  | `commands.rs` | C13 | v0.4.3 T12 and T15 | A2, A4 |
  | `main.rs`, `app/tests/ui_shell.rs`, `app/tests/handler_lists.rs`, `app/tests/commands.rs` | C13 | v0.4.3 T12, then v0.4.4 T7 | A4, B1 |
  | `app/src/lib.rs` | C13 | v0.4.4 T4a and T7 | — |

- **These wait for v0.4.3's code on `main`:**
  - C7 (`ingest.rs`) waits for T9, then T5 (A5).
  - C14 (`surface.rs`) waits for the chain T1, T3, T8, T11, T15 (A1).
- **These wait for v0.4.4's code on `main`:**
  - C10 waits for T5 (B2).
  - C11 waits for T6, and for T10b if it has merged (B5).
  - C15a waits for v0.4.3's T13 and T15, and v0.4.4's T9a (A1, A2, A10, B3).
  - C15b waits for v0.4.3's T4 and T15, and v0.4.4's T9a.
  - If §11 Q1 puts v0.4.6 first, these four build on `main` as it stands, and v0.4.4's T5, T6, T7 and T9a rebase on
    v0.4.6 instead.
- **T15 is being built now, in v0.4.3.** A1, A2, A8 and A9 are therefore checked when T15 is merged to `main`, in
  whichever release carries it. Spec D12 checks them at that release's tag (`:859-869`); under Quinn's answer, no task
  waits for a tag, so the check moves to T15's merge.
- **The critical path.**
  - It runs C0, C1, C3, C5, C6 in the engine, and C2b, C13, then C15a and C15b in the app.
  - Both chains end at C18, which waits for v0.4.4's shared tasks (T2, T4a, T4b, T5, T6, T7, T9a), not for its tag.
  - So those tasks set this release's date. No tag holds anything here, and §11 Q1 covers what happens if those tasks
    are late.

## 5. The tasks

Every task follows the same rules.
- **The contract list.** Each task names every contract-list file it touches, as either **edited** or
  **named, unchanged**. Only C5 edits a contract-list file.
- **Tests.** Every test uses made-up classes, never a real one. No test leaves the machine.
- **Gates.** The gates are `cargo build --workspace` and `cargo test --workspace`, with 0 warnings. The app's
  `.rsrc merge failure` line is the one accepted exception.
- **Spec test groups.** "Test group N" means group N of spec §3.3 (`:992-1097`).

### P1. Land the signed amendment on `main` (done)

- **Done.** PR #112 merged the `draft-d` branch (`90e86e10`) as `b18cdccd` on 2026-12-02. It carried the amendment
  (`docs/specs/2026-09-09-knowlu-cloud-design.md:1556-1575`, main) and S1's markers in the syllabus spec
  (`docs/specs/2026-10-05-syllabus-class-times-design.md:1216-1217`, main).
- **Proof.** The round-1 review's `diff` found the block on `main` byte-identical to `draft-d`'s, and
  `git diff --stat 3efddada d3374b64` shows the cloud design +21 lines and the syllabus spec +8 (round-1 fact-check).
- **Nothing is left to run.**

### R1. Spec §4 item 9: does the mail service name a class by slug or by code? (settled from the code)

- **The answer.** A code when the account syncs class notes that carry `code:`, a slug otherwise. Gmail's reader always
  answers with a slug.
  - A mail claim keeps its `course` only when that text is in the account's known list
    (`cloud/supabase/functions/_shared/judge_validate.ts:351-353`). A Gmail answer keeps it on the same test (`:197-198`).
  - In `mail-process`, that list is `knownCourses` (`cloud/supabase/functions/mail-process/index.ts:157-187`). It holds
    the `code:` line of every synced `courses/*` note (`courseCode`, `:81-87`, read at `:157-171`), with no status
    test, so an ended class's code stays in it. When no synced note has a code, it falls back to the `fields.course` of
    the account's judgments from the last 120 days (`:172-187`).
  - Those `fields.course` values are slugs. `knows_course` accepts only a class note's slug or a `course_map` slug
    (`engine/src/judge.rs:425-427`), and the model is sent only slugs (`engine/src/cloudmodel.rs:350-355`).
  - Gmail's reader, `gmail-read`, builds its list from the judgments alone
    (`cloud/supabase/functions/gmail-read/index.ts:179-196`).
  - A This computer only account syncs no class notes (§11 Q2), so its mail service answers with slugs. An ended
    class's slug stays in that list while a judgment of the last 120 days names it. Proof 2 runs as This computer only,
    so its T-18 check meets exactly this case.
- **What follows.** A code needs nothing: rule (b) already sends it to the current class (D5.5). A slug is the case the
  spec leaves open (§4 item 9), so C21 is planned now (§5, C21).
- **No real account is read.** No agent reads a real account for R1, and nothing from one is written anywhere.

### C20. The scratch-vault script copies `commitments/` and `grades/`

- **Change.** Add `'commitments'` and `'grades'` to the folder list at `scripts/scratch-vault.ps1:10`. Nothing else
  changes.
  - The file stays CRLF, because every `*.ps1` is (`CLAUDE.md`, "Line endings"; `scripts/ci/eol-check.ps1`).
- **Files.** `scripts/scratch-vault.ps1`. No contract-list file.
- **Check first.** No test covers this script.
  - Before the edit, run it with `-Source` pointed at a folder of made-up notes that has a `commitments/` and a
    `grades/` folder, and see that both are missing from the copy.
  - After the edit, run it again and see both copied.
- **Builder.** `mechanical`, because the edit is fully specified.
- **Reviewer.** `reviewer`.
- **Why.** Without these folders, Proof 2 sees no meetings and no grades (finding 2).

### C0. Open the helpers; create the two modules

- **Change, in `engine/src/commitments.rs`.**
  - Add `ClassClaim` and `class_claims` as §3 describes them.
  - Rewrite `code_table`'s per-note loop (`:714-765`) to read `class_claims`. The claim order, the exempt set and the
    warnings stay exactly as they are.
  - Make `field_text` (`:216`), `compact` (`:594`), `d4_fallback` (`:607`), `to_code_exempt` (`:651`),
    `active_courses` (`:855`) and `course_key` (`:2531`) `pub(crate)`.
- **Change, new modules.**
  - Create `engine/src/term.rs` and `engine/src/classes.rs`. Each holds only a module doc comment that names its spec
    decisions.
  - In `engine/src/lib.rs`, add `pub mod term;` and `pub mod classes;` right after `pub mod commitments;`
    (`lib.rs:96`).
- **Files.**
  - Edited: `commitments.rs`, `lib.rs`, and the two new files.
  - No contract-list file is touched. `commitments.rs`'s two tripwires (`:6103`, `:6114`) are named, unchanged.
- **Test first.** A unit test in `commitments.rs` builds a made-up vault with two class notes, one of them
  `status: archived`. It asserts that `class_claims` lists both, in file order, each with its status and compact codes.
  Every existing `code_table` and `classify` test must pass unchanged; that proves the rewrite is pure.
- **Builder.** `implementer`.
- **Reviewer.** `contract-reviewer`, because the diff rewrites the path that decides which class a code means.

### C1. When a class ends, and its term label (D1, D2.1)

- **Change.** In `term.rs`, build the constants, `ClassNote`, `classes`, `meetings_of`, `end_date`, `end_bound`, `state`
  and `label_for_new` (§3).
  - It reads `courses/`, the set that `commitments::load` returns, and `tasks/`. In `tasks/` only
    `status: active` counts (`engine/src/models.rs:311`).
  - `end_bound` alone reads the journal.
  - It never reads `state/calendar-series.json`, the clock, the network or a model (D1.5).
  - `meetings_of` uses `class_claims` for "the codes a note claims". For a meeting with no `course:`, the course is
    the code leading its title (`to_code_exempt`, the Q2-c rule, `commitments.rs:904-922`).
- **Files.**
  - Edited: `engine/src/term.rs`.
  - Named, unchanged: `journal.rs`, which is read through `records_for`.
- **Test first.** Test groups 1 and 2, as unit tests in `term.rs`, plus one more case: after a retake, a meeting
  written `course: CS 100` belongs to neither class (D1.1).
- **Builder.** `implementer`.
- **Reviewer.** `contract-reviewer` (spec: CR).

### C2a. Slugs and note bytes (D3.1 to D3.3, D2.2, D2.4, D2.6)

- **Change.** In `classes.rs`, build `slug_for`, `current_with_code`, `ends_date`, `note_text` and `NewClass` (§3).
  - The base slug is the code's, else the name's, through `ingest::slugify` (`ingest.rs:209`).
  - When the base is taken, the slug becomes `<base>-<term>`. The base is cut so the whole slug fits 60 characters,
    and the suffix is never cut (D3.2).
- **Files.**
  - Edited: `engine/src/classes.rs`.
  - Named, unchanged: `yamlemit.rs` (`safe_dump_block` is called) and `write.rs`.
- **Test first.**
  - Test group 3.
  - The `note_text` half of test group 4: the exact bytes, with `term: 2027-01` and `ends: 2027-05-14` unquoted, and
    the body byte for byte as `app/src/scaffold.rs:839` writes it today, placeholder line included.
  - The field order of §3: `title`, `name`, `slug`, `code`, `status: active`, `term`, then `ends`, then the body. A
    note with no end date has no `ends` line, and `term` is followed by the body.
  - `ends_date` turns a UTC timestamp near midnight into the vault-local date.
- **Builder.** `implementer`.
- **Reviewer.** `contract-reviewer`, because it produces the bytes of the new fields.

### C2b. The effective course map, and `classes::add` (D5.1 step 4, D5.3, D5.4)

- **Change.** In `classes.rs`, build `course_map`, `EffectiveMap`, `current_slugs` and `add` (§3), plus
  `still_listed(vault, captured: &[NewClass]) -> BTreeSet<String>`.
  - `still_listed` returns the ids of current classes whose code the school's list still carries, compared in compact
    form. C13 returns it, so the page never compares codes itself (D5.1 step 2).
  - D5.4 calls `ingest::match_course_fields` (`ingest.rs:270-286`). It writes `course:` as `term::ACTOR` via
    `dashboard`, and only on tasks that `Journal::human_set` (`journal.rs:397-408`) shows the student never set.
  - Past-due tasks that D5.4 attaches stay on the list (Q5).
  - If v0.4.3's T9 changes `match_course_fields`' arguments (A5), C2b follows it at the rebase.
- **Files.**
  - Edited: `engine/src/classes.rs`.
  - Named, unchanged: `write.rs` (`create` and `write_literals` are called), `journal.rs`, and `yamlemit.rs`.
- **Test first.**
  - The bytes half of test group 4: one `create` record, as the student. A note made before v0.4.6 reads as it did.
  - Test group 6's last case. End and retake happen in one `add`, with a meeting known only by its title. The old
    class's meeting is ended before the retake's note exists.
  - Test group 9's hand-made-note case: the effective map equals the raw map. The case for a vault the wizard made is
    C11's, because the engine cannot call the app crate (`engine/tests/dependency_boundary.rs`).
  - Test group 10's D5.4 cases.
- **Builder.** `implementer`.
- **Reviewer.** `contract-reviewer`.

### C3. The two cards, their settlements, and the meeting passes (D4, D6.1 to D6.3)

- **Change.** In `term.rs`, build `file_card`, `end_meetings`, `restore_meetings`, `run_passes`, `Settled`,
  `settle_end`, `settle_leftovers`, `check_leftovers_answerable` and `keep_literal` (§3).
  - **Filing.** It follows D4.2's five conditions and D6.2's four. "Pending or snoozed" holds a second leftovers card
    back (Q6).
    - Twins are withdrawn by file name. A withdrawn card is stamped `superseded` and moved with `write::delete`, as
      `withdraw_stale` does (`approvals.rs:1883-1886`).
    - Pending cards withdrawn this way are counted in `withdrawn_pending`.
  - **Settling.** It writes only through `ctx.with_actor(ACTOR)` (`write.rs:201-203`).
    - The class line is `status: archived`, unquoted, through `write_literals` (`write.rs:284`).
    - A meeting's `until:` is written as an unquoted date. It is skipped when `human_edited` shows a hand edit
      (`journal.rs:416-422`), and skipped with a warning when it would fall before the meeting's `from:`.
    - Leftover tasks move to `archive/` with `write::delete`, one record each.
  - **Restoring.** `restore_meetings` compares actors exactly and writes as `RESTORE_ACTOR`.
  - **Why ending a meeting files no card.** An ended meeting's `until:` is before today, so `detect_changes` no
    longer watches it and files no card for it (`commitments.rs:4011`).
- **Files.**
  - Edited: `engine/src/term.rs`.
  - Named, unchanged: `write.rs`, `journal.rs`, `ids.rs` (`new_id`), `commitments.rs` (`front_matter`, `:475`, and
    `Field`, `:459-463`, which are called; both are already visible to `term.rs`, so C0 does not open them),
    `yamlemit.rs` (reached through `front_matter`, `:483`), `approvals.rs` (`count_proposals_created`, which is
    called; C5 edits that file), `provenance.rs` (`is_agent` reads both new actors as agents) and `sync.rs`.
- **Test first.** Unit tests in `term.rs` for the engine half of test groups 5, 6 and 7:
  - each card's frontmatter, pinned byte for byte, with its list on one line, `created_by: term`, and a file named
    `approvals/<kind>-<id>.md`;
  - neither kind is in `commitments::LOCAL_CARD_KINDS`;
  - an approval writes exactly one line per class;
  - a restore writes `null` back when the old value was absent.
  - The group 7 case "an `ingest` run and a coursework run that see a moved task's uid afterwards create nothing"
    (spec `:1049`) is not a unit test here. It is C16's, in `new_term_add.rs`, and C10's, beside
    `archived_note_is_left_alone`.
- **Builder.** `implementer`.
- **Reviewer.** `contract-reviewer`.

### C4. Which class a code means after a retake (D3.5 (a) and (b))

- **Change.** In `commitments.rs`:
  - `course_key` (`:2531-2537`) first checks whether the course is a class note's exact slug, and if so returns
    `compact(slug)` (a).
  - `Table::claim` (`:686-705`) ranks each claim by its claimant's status, so a current claim outranks an ended one
    (b).
    - A config `course_map` line (`:767-779`) takes the status of the class its slug names. A line naming no class
      counts as current.
    - The owner does not depend on the order the claims arrive in. `Table::claim`'s `dropped` set is sticky
      (`:695-702`), so a rank check added only to the "existing owner" arm would leave a code that two ended claims
      dropped still dropped when the current claim arrives.
    - Two claims with the same status drop the code, with today's warning, only when no claim outranks them.
- **Files.**
  - Edited: `engine/src/commitments.rs`.
  - Named, unchanged: the two tripwires.
- **Test first.** Test group 8's first four cases. One of them is the pin at `:8400-8404`, which must pass unchanged.
  - Plus one more: a class taken three times, as `cs-100` (archived), `cs-100-2026-01` (archived) and
    `cs-100-2027-01` (current), in that file order. `CS100` maps to `cs-100-2027-01`, and there is no warning.
- **Builder.** `implementer`.
- **Reviewer.** `contract-reviewer`.
- **Rebase.** C4 rebases on v0.4.3's T15 (A8).

### C5. The settlement arms, and the asks (D4.4, D6.3, D9)

- **Change, `engine/src/approvals.rs` (contract list: edited).**
  - The approved branch of `transition_note` gains two arms beside the `commitment-ask` arm (`:1798-1822`).
    - `term-end` calls `term::settle_end`, then stamps the card `executed` with `executed_at` and archives it, as
      `:1807-1815` does.
    - `term-leftovers` calls `term::settle_leftovers`.
      - On `Returned`, the card goes back to `pending` with one warning and is not archived (`:1802-1806`).
      - On `Executed`, it is stamped and archived as above.
  - The stamped-but-unmoved branch (`:1566-1572`) gains both kinds (review I4).
  - The rejected branch (`:1536-1564`) gains nothing, because the generic path archives the card.
  - `withdraw_asks` (`:1903`) takes `today` and passes it on.
- **Change, `engine/src/commitments.rs` (not on the list: edited).** D9's changes (spec D9 items 1 to 4, `:794-808`):
  - `covered_course_keys` (`:907-922`) ignores a confirmed class note whose `until:` is before today.
  - `uncovered_courses` (`:890-902`) leaves out a current class whose `term::end_date` is before today.
  - `ask_withdrawal_reason` (`:3623`) withdraws an ask whose class is no longer current, or whose end date is before
    today.
  - Four functions take `today`: `covered_course_keys`, `uncovered_courses`, `has_class` (`:3562-3564`, which calls
    `covered_course_keys`) and `ask_withdrawal_reason`. `ask_withdrawal_reason` also takes the vault.
  - Every caller is updated:
    - in `commitments.rs`: `uncovered_courses`' own call to `covered_course_keys` (`:891`); `emit_asks`' call to
      `uncovered_courses` (`:3502`); `settle_ask_approved`'s call to `has_class` (`:3585`; it already has `today`,
      `:3574`); `ask_withdrawal_reason`'s own call to `has_class` (`:3635`); and the report's call (`:5294`);
    - the tests at `commitments.rs:10777`, `:10791` and `:10801`;
    - in `approvals.rs`: `withdraw_asks`' call to `ask_withdrawal_reason` (`:1924`), and the three tests that call
      `withdraw_asks` (`:6214`, `:6216`, `:6237`), which stop compiling until they pass a day.
- **Change, `engine/src/cli.rs` (edited).** Only `:937` and `:1127` change, so that they pass `today`.
- **Files.**
  - Edited: `approvals.rs` (contract list), `commitments.rs` and `cli.rs`.
  - Named, unchanged: `sync.rs` (its local-card reader, `:452-551`), `write.rs`, `journal.rs`, and `LOCAL_CARD_KINDS`
    with both tripwires.
- **Test first.**
  - In `approvals.rs`:
    - an approved `term-end` card settles and is archived `executed`;
    - an approved `term-leftovers` card with no `keep:` returns to pending with exactly one warning;
    - a `superseded` card of either kind left unmoved is archived quietly;
    - a rejected card of either kind is archived `rejected`;
    - no "unknown kind" warning appears for either kind;
    - the three existing `withdraw_asks` tests (`:6214`, `:6216`, `:6237`) pass `today` and still pass.
  - In `commitments.rs`: test group 8's last four cases.
- **Builder.** `contract-engineer` (Opus 5.5, xhigh).
- **Reviewer.** `contract-reviewer` (Opus 5.5, xhigh).
- **Rebase.** C5 rebases on v0.4.3's T15 and T8.

### C6. `rank` runs the term passes (D4.2, "Where the passes run")

- **Change, in `run_with`.**
  - `CommitmentPasses` (`cli.rs:967-973`, built at `:963`) gains its `codes`, so the code table is read once per run.
  - Right after `:625-628`, and before `WeekCalendar::for_vault` (`:632`), `rank` calls `term::run_passes` with
    `&passes.set`, those codes, `today`, `planning.daily_approval_budget` and the run's context (`agent:approvals`,
    `:451`).
  - The warnings join `cal_warnings`. Each card filed adds one to `approvals.pending`, and each pending card withdrawn
    takes one off.
  - The queue is re-aged when a card was withdrawn, as `:626-628` does.
  - There is no re-read before `record_baseline` (finding 3).
- **Files.** Edited: `engine/src/cli.rs`. No contract-list file is touched.
- **Test first.** C16's `rank` cases are the acceptance tests. The golden and surface oracle tests must pass unchanged.
- **Builder.** `implementer`.
- **Reviewer.** `reviewer`.
- **Rebase.** C6 rebases on v0.4.3's T8.

### C7. `ingest` reads the effective map; a new class's past items (D5.3, D5.6)

- **Change.** In `ingest.rs`:
  - `run_lines_on` (`:1253-1257`) reads `classes::course_map`, and the per-item step applies `lines_for(due)` before
    `match_course` (`:883`).
  - D5.6 works out the new classes. A class is new when its note's `create` record is later than the start of the
    newest earlier `ingest` run (Q8). That start comes from v0.4.3 T5's run record (A5).
  - The new classes go to `sync_tasks_with_grades` (`:766`) as a new argument. `sync_tasks` (`:746-760`) passes an
    empty set.
  - Items handled under the existing first-run rule (`:885-938`) gain the log line "ingest: new classes — N item(s)
    already past were archived".
- **Files.**
  - Edited: `engine/src/ingest.rs`.
  - Named, unchanged: `journal.rs`, `write.rs`, and the run-record shape (`runs.rs` is read only; D11).
- **Test first.**
  - Test group 9's `ingest` cases and test group 10's D5.6 cases.
  - Every existing `sync_tasks` unit test passes unchanged.
- **Builder.** `implementer`.
- **Reviewer.** `contract-reviewer`.
- **When.** C7 starts after v0.4.3's T9 and T5 are on `main`. If v0.4.5 merges first, C7 rebases on it
  (roadmap `:642-643`).

### C8. `judge` offers only current classes (D5.3, D5.5)

- **Change.**
  - `Heuristics::load` (`judge.rs:373-420`) reads `classes::course_map` and keeps `classes::current_slugs`.
  - Tier 1 (`:442-446`) applies `lines_for` to the item's due date. `Item.due` is text, `Option<String>`
    (`judge.rs:56`), filled with the frontmatter value as written (`enrich.rs:126`), and `lines_for` takes
    `Option<Date>` (§3). So tier 1 first reads it as a date, with the format list `models::coerce_datetime` uses
    (`models.rs:133-153`: `YYYY-MM-DDTHH:MM:SS`, `YYYY-MM-DDTHH:MM`, then a bare date), and keeps the date part. An
    absent or unreadable `due` passes `None`. What `lines_for(None)` keeps is not set by the spec: `unverified`.
    C2b decides it and reports it to C16's author (§3).
  - `knows_course` (`:425-427`) accepts only current slugs.
  - `cloudmodel.rs` sends only current slugs: `:350-355` here, `:364-369` on main.
- **Files.** Edited: `engine/src/judge.rs` and `engine/src/cloudmodel.rs`. No contract-list file is touched.
- **Test first.**
  - Run `cloudmodel.rs`'s own tests first, to settle spec §4 item 6: does a test pin a request body that lists slugs?
  - Then test group 9's last case.
  - Then this case: a note already carrying an ended class keeps it (`judge.rs:443-446`).
- **Builder.** `implementer`.
- **Reviewer.** `reviewer`.
- **Rebase.** C8 rebases on v0.4.4's T4b (B6).

### C9. Grades: the current class wins; `ended` (D8)

- **Change.** In `grades.rs`, when two class notes carry the same `code:`, matching (`:176-183`, `:404-415`) prefers
  the current one. `CourseGrade` (`:706-720`) gains `ended: bool`, which is omitted when false.
- **Files.**
  - Edited: `engine/src/grades.rs`.
  - Named, unchanged: the read-model references and `surface_oracle.rs`.
- **Test first.** Test group 11.
- **Builder.** `implementer`.
- **Reviewer.** `contract-reviewer`.
- **Rebase.** C9 rebases on v0.4.3's T3 (A6).

### C10. The map card names the current class (D7)

- **Change.** Before `write_map_card` (`coursework.rs:1205`) files a card, check its `suggested_course` (`:1219`). If it
  names an ended class or no class, the card suggests instead the current class that claims the same code by D3.5 (b),
  which C4 built. If there is none, the class is left blank.
- **Files.** Edited: `engine/src/coursework.rs`. No contract-list file is touched.
- **Test first.** Test group 12.
  - Plus test group 7's coursework case (spec `:1049`). `archived_note_is_left_alone` (`coursework.rs:2767-2782`)
    already shows that an item whose uid a note in `archive/` carries creates nothing and edits nothing. Its note is
    `status: done`, though, and a leftover task moved by `write::delete` keeps its frontmatter (`write.rs:576`), so it
    is still `status: active`. C10 adds the same case beside it with `status: active`. The folder test at
    `coursework.rs:456-463` should already pass it, so this pins behaviour and is expected green.
- **Builder.** `implementer`.
- **Reviewer.** `reviewer`.
- **When.** C10 starts after v0.4.4's T5 (B2).

### C11. The setup wizard writes `term:` and `ends:` (D2.5)

- **Change.**
  - `CourseSeed` (`app/src/scaffold.rs:337-352`) gains `ends: Option<String>` with `#[serde(default)]`. It holds the
    school's raw timestamp.
  - `seed_writes` builds each class note with `classes::note_text` (`:823-844`). The term label comes from
    `term::label_for_new`, and the end date from `classes::ends_date`.
  - The note is still written with `write::create` as `console_ctx` (`:842`).
  - The other fields keep today's order and bytes: `title`, `name`, `slug`, `code`, `status: active` (`:830-841`). Then
    come `term` and, only when present, `ends`, then the body, in §3's order. The body stays exactly `:839`'s text,
    placeholder line included, because `note_text` writes it (§3).
  - `wizard.js` is not edited: it already sends whole course objects (spec D2.5).
- **Files.**
  - Edited: `app/src/scaffold.rs` and `app/tests/scaffold.rs`.
  - Named, unchanged: `write.rs`, `journal.rs` and `yamlemit.rs`.
  - `app/src/onboarding.rs` is not edited. If C11 finds it must be, the plan stops at that point; the edit then
    follows v0.4.4's T6 (spec `:979-980`).
- **Test first, in `app/tests/scaffold.rs`.**
  - A wizard note holds exactly `term: 2027-01`, and `ends: 2027-05-14` when the seed carried an end. Neither value is
    quoted, and there is one `create` record, as the student.
  - A vault made by `scaffold::create_vault` (`:714`) from a two-course plan has an effective map equal to its raw
    map. This is the half of test group 9 that only the app crate can run.
  - Any existing pin of a wizard note's bytes gains the `term:` line, and the commit says why.
- **Check, settled.** `create_vault` runs `build_into` before `seed_writes` (`scaffold.rs:719`). `build_into` writes
  `config/ingest.yaml` (`:752`) with its `timezone:` line (`ingest_yaml`, `:520`), and that is the field
  `cli::vault_zone` reads (`engine/src/cli.rs:122-124`). So the label is dated in the new vault's own zone.
- **Builder.** `implementer`.
- **Reviewer.** `contract-reviewer`, because these are the bytes of every new vault.
- **When.** C11 starts after v0.4.4's T6, and after T10b if T10b has merged (B5).

### C12. A Blackboard course carries its end date (D1.2, D2.4)

- **Change.**
  - `lms_link::Course` (`app/src/lms_link.rs:463-475`, the same lines on main) gains `ends: Option<String>`, which is
    skipped when `None`.
  - `read_courses` (`:487-529`) sets it from the course's own `DateRange` end (`:545-550`).
  - A course that takes its dates from its term (`:555-559`) gets that term's `DateRange` end instead, when the term
    was fetched within the existing limits (`:675-677`, `:740-744`).
  - This needs a reader for a term's end date, because `term_state` says only whether a term has ended
    (`:569-572`).
  - Canvas gets no `ends` (spec §4 item 1).
- **Files.** Edited: `app/src/lms_link.rs` and `app/tests/lms_link.rs`. No contract-list file is touched.
- **Test first.** Test group 13's first case. The round-trip pin (`app/tests/lms_link.rs:529-541`) must still see four
  keys for an undated course.
- **Builder.** `implementer`.
- **Reviewer.** `reviewer`.

### C13. Six console commands (D5.1, D6.3)

- **Change, a new `app/src/new_term.rs`.** It holds five commands. Each one reads the school from the vault, through
  `grades::campus_of` (`app/src/grades.rs:329-337`), never from the page. The registrar already does this with
  `school_of(&cs.vault)` (`app/src/registrar.rs:142`, `:183`).
  - `open_class_signin` opens the `lms_link` window at `lms_home(unitid)`, as `open_lms_window` does
    (`lms_link.rs:228-241`).
    - A school with no curated LMS gets a named refusal, and the page offers typed codes instead (`:231-233`).
  - `capture_classes` reads the course list through that window, as `capture_courses` does (`:705-750`).
    - It returns the courses, with C12's `ends`, and `classes::still_listed`.
  - `close_class_signin` calls `lms_link::close_and_wipe` (`:208-211`).
  - `relink_school_calendar(url: Option<String>)` relinks the school's calendar feed.
    - The link comes from the open window or from a pasted link.
    - It cannot call `capture_calendar_link` (`lms_link.rs:397-435`) for the window. That command ends in `finish`
      (`:427`), which stores under `PENDING_TARGET` (`:843-847`), and its step reader `capture_steps` is private
      (`:446`). `PENDING_TARGET` is one machine-wide target, `knowlu/pending/session` (`app/src/account.rs:32`), not one
      per profile. So where another profile's setup was left half-done, the link would be saved to that account.
    - **C13 splits the window capture in `lms_link.rs` so that the store is passed in.**
      - A `pub(crate)` reader returns the link it found, or the refusal `capture_failed` gives today.
      - `capture_calendar_link` calls the reader, then keeps calling `finish`, so setup is unchanged.
      - `relink_school_calendar` calls `finish_with` (`:858-876`) with a store bound to
        `account::session_target(profile_id)`:
        `store_source(&account::api_base(), &account::session_target(profile_id), kind, url)`. That call has a
        precedent at `account.rs:1031`, main.
    - A pasted link goes through the same `finish_with` call. `finish_with` checks the link as `validate_for` checks one
      (`:826-838`), and sends only a link that passed.
    - It never uses `PENDING_TARGET`, never puts the link in an error string or a log, and writes nothing in
      `config/` (D5.2).
  - `add_classes(ended, classes)` calls `classes::add` with `console_ctx(vault)` (`commands.rs:161-165`), under the lock
    that `mutate` takes (`:185-200`).
- **Change, `app/src/commands.rs`.** It gains `answer_leftovers(id, keep)` beside `answer_card_inner` (`:379-406`). In
  order:
  1. `term::check_leftovers_answerable`;
  2. `term::keep_literal`;
  3. write `keep:` as the student;
  4. `decide_in` (`:361-373`), which settles the card with `executor_ctx` (`:177-180`).
- **Change, wiring.**
  - All six commands go in `run_console`'s list (`app/src/main.rs:270`), not in the shell's (`:181`).
  - `app/src/lib.rs` gains one `mod` line.
  - The console already manages `LmsSession`, and wipes the session when the window closes (`main.rs:241`,
    `:263-265`). Nothing changes there.
- **Files.**
  - Edited:
    - `app/src/new_term.rs` (new), `app/src/lib.rs`, `app/src/commands.rs` and `app/src/main.rs`;
    - `app/src/lms_link.rs` and `app/tests/lms_link.rs`, for the split. C13 runs after C12, which also edits both
      (§4, wave 4), so nothing collides;
    - `app/tests/commands.rs` and `app/tests/handler_lists.rs`;
    - `app/tests/ui_shell.rs`, where only the console count changes (`:300` on main reads 73). The count is
      recounted by script, never by hand.
  - Named, unchanged:
    - `app/src/account.rs`: `session_target` and `api_base` are called;
    - `app/src/credentials.rs`: `target_for` is reached through `session_target`;
    - `wincred.rs` and `write.rs`.
- **Test first.**
  - Test group 13's other cases.
  - Two pure helpers carry the checks that need no network:
    - the target that `relink_school_calendar` stores under equals `account::session_target(profile_id)` and is never
      `PENDING_TARGET`;
    - an error from a link that fails validation does not contain the link.
  - The window path stores under the session target. The link the reader returns goes through the relink's
    `finish_with` call, and a recording store sees `account::session_target(profile_id)`, never `PENDING_TARGET`.
    - The reader itself needs a live WebView2. So `app/tests/lms_link.rs` also asserts against the source, as
      `:283-302` does, that `PENDING_TARGET` appears in `lms_link.rs` only inside `finish`.
    - The existing `finish_with` test (`app/tests/lms_link.rs:260-281`) passes unchanged.
  - `add_classes` refuses an empty list and writes notes as the student.
  - `answer_leftovers` refuses a card that is not answerable, and an id that is not on the card.
  - No test touches the real Credential Manager. Any test that would have to holds `CREDMAN_LOCK` (`CLAUDE.md`).
- **Builder.** `implementer`, at high effort, because the command saves a capability URL to the account.
- **Reviewer.** `contract-reviewer`, because the calendar link works like a password.
- **Rebase.** C13 rebases on v0.4.3's T12 and T15, then on v0.4.4's T7 (A4, B1).

### C14. The read model's new fields (D10)

- **Change, in `surface.rs`.** Lines are cited on main.
  - `CourseEntry` (`:2309-2325`) gains `term` and `ends`. `courses()` (`:2343-2370`) fills `ends` from
    `term::end_date`.
  - `Card` (`:1488-1515`) gains `classes` on `term-end` cards and `leftovers` on `term-leftovers` cards.
    - Each entry has an id and a title, plus a class with a due date, or an end date.
  - Every new field is skipped when `None`, as `from`, `mail_date` and `evidence` already are.
- **Files.**
  - Edited: `engine/src/surface.rs`.
  - Named, unchanged: `engine/tests/surface_oracle.rs` (`:38-40`), the three read-model references, and every file in
    `engine/tests/fixtures/**`.
- **Test first.**
  - A class note with `term` and `ends` serialises both. A note without them serialises neither.
  - A `term-end` card carries `classes`.
  - `surface_oracle.rs`'s three tests pass unchanged (test group 15).
- **Builder.** `implementer`.
- **Reviewer.** `contract-reviewer`.
- **When.** C14 starts after v0.4.3's chain is on `main`, including T15's `id` (A1).

### C15a. Classes: "Add this term's classes"; Sources: "Link your school calendar again" (D5.1, D8)

- **Change, `app/static/js/pages/classes.js`.**
  - Add the five-step flow. The button shows on Classes, and shows on its own when no class is current.
  - Step 2 pre-ticks a class when its `ends` is before today. Only after a school sign-in does it also pre-tick a class
    that `still_listed` does not name. With typed codes, only the end date pre-ticks (spec D5.1 step 2, `:509-510`).
    Confirming writes `status: archived` through `set_fields`, T-04's path (A2).
  - Step 4 calls `add_classes`. Step 5 links to the relink action.
  - An ended class's standing reads "Final" (D8).
- **Change, `app/static/js/carried/sources.js`.** "Link your school calendar again" becomes an action on v0.4.3's
  LMS-feed row (A10). Where that row is absent, step 5 offers the action itself.
- **Files.** Edited: those two scripts, and a new `app/tests/ui_new_term.rs`. No contract-list file is touched.
- **Test first.** Test group 14's first two cases, and "Final" on Classes.
  - Plus the typed-codes case, in `app/tests/ui_new_term.rs`: with no school sign-in, `still_listed` is empty, and a
    current class with no end date, or one not yet past it, is not pre-ticked.
- **Check.** C15a reads v0.4.3's T13 as merged, to settle spec §4 item 10: does the row show for a link held by the
  account but with no run record?
- **Builder.** `console-ui`.
- **Reviewer.** `reviewer`.

### C15b. The leftovers card's **Review…**, and "Final" on a class's page (D6.3, D8)

- **Change, `app/static/js/carried/deck.js`.**
  - A `term-leftovers` card's front shows **Review…**, as `commitment-ask`'s **Answer…** does (`deck.js:133`). The
    front has no Approve.
  - Details (`:306-326`) lists each task with a tick, where ticked means clear. Its button is **Clear the rest**,
    which calls `answer_leftovers` with the unticked ids.
  - A `term-end` card keeps the generic Approve and Reject (`:71-74`, `:131-139`).
- **Change, `app/static/js/pages/class.js`.** An ended class's standing reads "Final".
- **Files.** Edited: those two scripts, `app/tests/ui_deck.rs` and `app/tests/ui_classes.rs`. No contract-list file is
  touched.
- **Test first.**
  - The front has no `data-verdict="approved"`.
  - The ticks send `keep`.
  - A class's page reads "Final".
- **Check.** C15b reads the answer form at `deck.js:306-326` to settle spec §4 item 7: can Details hold a list of
  ticks?
- **Builder.** `console-ui`.
- **Reviewer.** `reviewer`.

### C16. Rollovers end to end (spec §3.3)

- **Change.** Two new test files, written now against §3's interfaces.
  - `engine/tests/new_term.rs` runs only through `rank`, with `env!("CARGO_BIN_EXE_knowlu-engine")` and `--today`, as
    `engine/tests/evening_rank.rs:50-66` does. It covers test groups 5, 6 and 7 and the asks in group 8.
  - `engine/tests/new_term_add.rs` covers `classes::add` followed by `rank`. Its `ingest` cases call
    `ingest::run_lines` (`ingest.rs:1166`) with a fetch closure that serves a made-up feed, so no network is used.
    It covers test groups 6, 9 and 10, and test group 7's `ingest` case (spec `:1049`):
    - approve a leftovers card: write `keep:` and `status: approved` as the student with `write::write_literals`,
      then settle it with `approvals::process_approvals` (`approvals.rs:1423`), as `decide_in` does
      (`app/src/commands.rs:361-373`);
    - call `ingest::run_lines` with a served feed that still carries a cleared task's uid;
    - assert that nothing is created in `tasks/`. `ingest` skips a uid whose note is in `archive/`, whatever its
      status (`ingest.rs:820-823`).
  - The coursework half of group 7 is C10's (beside `archived_note_is_left_alone`).
- **Files.** Edited: the two new test files. No contract-list file is touched; no fixture is read or edited.
- **The vaults.**
  - Each test builds its own vault in a temp folder, from made-up notes. No test reads or edits
    `engine/tests/fixtures/**`.
  - A vault's first journal day is more than three days back, so day-1 and day-3 rules do not mask a case
    (`cli.rs:942`; `commitments.rs:1608`).
- **Merging.** A case is red until the task that makes it pass lands.
  - `new_term.rs` merges with C6.
  - `new_term_add.rs` merges with C7, once C2b is in. Its cases that do not need C7 may merge with C2b.
- **Builder.** `test-writer`.
- **Reviewer.** `reviewer`.

### C17. The reference docs

- **Change.** Update these files:
  - `docs/surface/anatomy.md` (D10): §3.17 gains `term` and `ends`, and the sentence "there is no term field" is
    corrected (`:525` here; `:543` on main, where §3.17 starts at `:527`). That "Left out" line also names
    `final_pct:` and `final_letter:` as reserved and not written (D2.7). The cards section gains both kinds.
  - `docs/reference/engine-commands.md`: `rank`'s two cards and its passes, the two new actors
    (`agent:knowlu.term` and `agent:knowlu.term.restore`), and `ingest`'s new-class line. The file already names each
    command's actor, for example `agent:knowlu.registrar` at `:158`.
  - `docs/reference/app.md`: the six commands, with the count recounted. The counts are at `:8-10`.
  - `HANDOFF.md`.
  - The amendment and S1 are cited on `main` (§1 item 7).
- **Files.** Those four docs. No contract-list file is touched.
- **The privacy read.** It is no longer a stop. `docs-keeper` reads §9's lines against the pages as merged and
  reports any change to the main session, which adds it to §9.
- **Builder.** `docs-keeper`.
- **Reviewer.** `reviewer`.
- **When.** Last, after every merge.

### C18. The merge train

- **What `integrator` does.**
  - It rebases the integration branch on v0.4.3's named tasks as they are merged to `main` (T1, T3, T4, T5, T8, T9,
    T11, T12, T13 and T15; §4), then on v0.4.4's shared tasks as they stand on `main` (§4). If §11 Q1 puts v0.4.6
    first, it rebases on `main` as it stands instead.
  - At each rebase it checks A1 to A10 and B1 to B6 (spec D12, `:873-890`). If one has moved, the task that uses it
    stops (§7).
  - It merges v0.4.4's `lib.rs` lines.
  - It recounts the console list by script.
  - It runs the full gates, and confirms `ci.yml` is green.
  - It opens the PR to `main`. That PR merges after Proof 1, on green CI and a passing review, and waits for no tag
    (Quinn's answer in the steer above). The tag is Quinn's (§10).
- **When.** When v0.4.4's T2, T4a, T4b, T5, T6, T7 and T9a are on `main`. It waits for no tag (§4). If §11 Q1 puts
  v0.4.6 first, it starts once everything above is in.

### C19. The two live proofs

The main session runs them. No subagent holds a session. They are described in §6.

### C21. A mail item for a retaken class goes to the current class (D5.3 step 4, D5.5; R1)

- **Why.** The mail service can answer with an ended class's slug (§5, R1). Without C21, a January mail about a
  retaken class is filed under the class that ended.
- **Change.** One device-side rule, applied where a mail item's class becomes a `course:`. It reuses D5.3 step 4 and
  adds no rule of its own.
  - In `classes.rs`, `EffectiveMap::course_for(course, due)` (§3). When `course` is an ended class's slug, and the test
    `EffectiveMap::lines_for(due)` applies would leave that class out for this `due` (the item is due after the class's
    end bound), it returns the current class that claims the same code by D3.5 (b), which C4 built.
  - Otherwise it returns `course` unchanged: a code, a current slug, an ended slug with no current class of its code,
    and an item due on or before the end bound. A December grade-posted or regrade mail stays with the ended class. An
    item with no due is treated as `lines_for(None)` treats it, which C2b decides (§5, C8).
  - **Gmail.** `gmail_note_text` (`engine/src/enrich.rs:909-914`), reached from `write_gmail_card` (`:944`, `:972`),
    writes the mapped course. The due is `GmailItem.due` (its shape, `:892-893`), read as a date as C8 reads `Item.due`.
  - **Mail claims.** `write_plan` (`engine/src/mail/pass.rs:269-290`) maps each claim's course on its own copy of the
    messages (`:274`), before `resolve::to_ask` (`:275`) and `mailreconcile::plan` (`:290`), so the asks, the matching
    and the new note all see one course. The due is a `new_item`'s `known_due()`
    (`engine/src/mailreconcile/mod.rs:191-193`) or a due `change`'s `value` (`:139`), read as a date. Every other claim
    passes `None`.
    - Whether the mapped course must also reach anything outside `write_plan` is `unverified`. C21 reads `pass.rs`
      first.
  - It makes no cloud change (D11).
- **Files.**
  - Edited: `engine/src/classes.rs`, `engine/src/enrich.rs`, `engine/src/mail/pass.rs`,
    `engine/src/mail/tests/notes.rs`, and `engine/tests/new_term_add.rs` (its cases are added after C16's file is in).
  - Named, unchanged: `cloudmodel.rs` (`GmailItem`, `:634`; C8 edits that file), `engine/src/mailreconcile/`,
    `write.rs` and `journal.rs`. No contract-list file is touched.
- **Test first.**
  - In `engine/tests/new_term_add.rs`, after `classes::add` adds the retake of an ended class:
    - a mail course naming the ended class's slug, due after its end bound, maps to the retake;
    - the same slug, due on or before the end bound, stays with the ended class;
    - a code, a current slug, and an ended slug with no current class of its code pass unchanged.
  - One unit test per path: a Gmail card's payload (beside `an_approved_gmail_card_materialises_todays_gmail_note_bytes`,
    `enrich.rs:2222`) and a mail claim's new note (`engine/src/mail/tests/notes.rs`) each carry the mapped `course:`.
- **Builder.** `implementer`.
- **Reviewer.** `contract-reviewer`, because it decides a note's `course:`.
- **Quinn is told,** because the spec leaves the slug case open (§4 item 9). It changes no ruling.
- **When.** Wave 5: C2b and C4 are in, and C16's `new_term_add.rs` is in (§5, C16, "Merging").

## 5a. Fidelity ledger

Each task traces to what it rests on. "Amendment (n)" means sentence (n) of Amendment 2026-11-21d, which Quinn signed
on 2026-12-02 (`docs/specs/2026-09-09-knowlu-cloud-design.md:1565-1575`, main). "Q" means spec §5's answers
(`:1204-1269`). "Draft D Qn" and "Draft D Un" mean Draft D's own answered questions and its "Unchanged" items
(`docs/specs/2026-12-01-amendment-draft-d-new-semester.md`, worktree `draft-d`: U6 at `:98`, Q1 at `:133`, Q3 at
`:151`, Q4 at `:156`). The plan's own questions are always written "§11 Qn". The "Proved by" column names the test or
check that shows the task did what it rests on.

| Task | What it carries out | What it rests on | Proved by |
|---|---|---|---|
| P1 (done) | The signed text is on `main` | Amendment (1) to (6), signed 2026-12-02 | PR #112 (`b18cdccd`); the block on `main` matches `draft-d` byte for byte (round-1 review's `diff`) |
| R1 | Spec §4 item 9, settled from the code | D5.5 | §5, R1: a code when the account syncs class notes with `code:`, a slug otherwise (`mail-process/index.ts:157-187`); Gmail's reader, a slug (`gmail-read/index.ts:179-196`). No real account is read |
| C20 | A copied vault keeps its meetings and grades | Proof 2, step 1 (spec `:1135`); Draft D §5's open count | Both folders are in the copy |
| C0 | The helpers that D1.1 and D3.3 need. No behaviour change | D1.1 ("the codes a note claims"); D3.5 | `code_table` and `classify` tests pass unchanged; a new `class_claims` test |
| C1 | D1.1 to D1.6 and D2.1 | Amendment (3), "its own end date"; amendment (2), `term:`; Q1, `YYYY-MM`; the 2026-10-02 ruling, "no term-start logic and no school's dates in code" (U1) | Test groups 1 and 2 |
| C2a | D3.1 to D3.3, D2.2, D2.4 and D2.6 | Amendment (2): a suffix "only when its slug is taken", and `ends:` "as a date"; Q2 | Test groups 3 and 4 (bytes) |
| C2b | D5.1 step 4, D5.3 and D5.4 | Amendment (4), "never makes a new vault"; Q5, past-due tasks stay; Q7, meetings end before the retake's note | Test groups 4, 6 (last case), 9 and 10 |
| C3 | D4.1 to D4.7 and D6.1 to D6.3 | Amendment (1), `archived`; amendment (3), "proposes … marks no class ended until the student confirms" and leftovers "offered on a review card, however the class was ended"; Draft D Q4, "From v0.4.6 on" in that sentence; Q6; A9, a class ended by hand keeps its tasks | Test groups 5, 6 and 7 (group 7's `ingest` and coursework case in C16 and C10) |
| C4 | D3.5 (a) and (b) | Amendment (2), "the earlier note keeps its slug"; Draft D §5 leaves "which class a code means" to the spec | Test group 8, first four cases, with `:8400-8404` unchanged, and the three-claimant case |
| C5 | D4.4's and D6.3's arms, and D9 | Amendment (3); amendment (4), onboarding's steps again, the asks among them; the contract-list rule for `approvals.rs` | `approvals.rs` tests; test group 8, last four cases |
| C6 | D4.2's place in `rank` | Amendment (3); the cap and the first-day rule (`CLAUDE.md`; `cli.rs:942`) | C16's `rank` cases; the golden tests unchanged |
| C7 | D5.3 (c) with step 4, and D5.6 | Amendment (4); Q8 | Test groups 9 and 10 |
| C8 | D5.5 | Ruling 18 as the T-04 plan leaves it to the core (the T-04 plan, where it leaves `judge` to the core; cited by place since its r3 of 2026-12-02 moved its lines) | Test group 9, last case |
| C9 | D8 | Amendment (3): "their grade notes stay as they are and read as final" | Test group 11 |
| C10 | D7; group 7's coursework case | Amendment (4); ruling 18, "reuse onboarding's source steps"; D6.3, cleared work never comes back | Test group 12; the `status: active` twin of `archived_note_is_left_alone` |
| C11 | D2.5 | Amendment (2): "Every class note Knowlu makes from v0.4.6 on carries a `term:` field" | Test group 4 (wizard); test group 9 (wizard vault) |
| C12 | D1.2 and D2.4 | Amendment (2): `ends:`, "the school system's own end date for that class"; Q2 | Test group 13, first case |
| C13 | D5.1 steps 1, 4 and 5, and D6.3's answer | Amendment (4); amendment (6), S1, "the same sign-in when the app adds a term's classes"; Q3, the personal link is not here | Test group 13 |
| C14 | D10 | Constraint 6 (roadmap `:529-534`); Draft D U6 | Test group 15; the new fields |
| C15a | D5.1's page, and D8's "Final" on Classes | Amendment (3), the student confirms; amendment (4) | Test group 14 |
| C15b | D6.3's **Review…**, and D8's "Final" on a class's page | Amendment (3), "offered on a review card" | Test group 14 |
| C16 | Spec §3.3, end to end, including group 7's `ingest` case | The spec, all of D1 to D10 | The tests themselves, green at C6 and C7 |
| C17 | D10's docs and the reference set | `CLAUDE.md`, "Read first" | `reviewer` |
| C18 | D12 | Spec D12 (`:855-890`) | A1 to B6 checked at each rebase |
| C19 | Spec §3.4 | Amendment (5), "by 2027-01-11"; roadmap `:1353-1356`, `:1378-1381` | The PR says what was run and what was seen |
| C21 | A mail item for a retaken class goes to the current class; an ended class keeps its own mail | D5.3 step 4, reused with no rule of its own; D5.5 and D11, the mail service unchanged; R1's answer | The `new_term_add.rs` cases, and one test per mail path |
| (none) | D2.7: `final_pct:` and `final_letter:` are reserved and not written | Q4, "name them now" | C17 names them in anatomy §3.17's "Left out" line (`:525`; main `:543`). No file under `docs/reference/` lists a class note's fields: a search for "class note" and "course note" there finds only `engine-commands.md:61` and `:136`, and `:136` points to §3.17. No code writes them |

## 6. The two live proofs (C19)

Both proofs follow the same rules.
- The main session runs them against staging, driving the DOM only. Production is used only on Quinn's word.
- Each runs on a scratch profile and a scratch vault, never a live one. The scratch profile is removed afterwards.
- The PR says what was run and what was seen (roadmap `:1378-1381`).
- **What Proof 2's record holds.** The repository is public, and Proof 2 runs on a copy of a real vault. So its record
  (the PR body, any `docs/reports/` file, and every "Seen" line) holds counts and shapes only. For example: "N classes,
  M dated by `until:`, `course:` written as a slug in K of L meetings". It holds no course code, class name, date,
  grade or task title. Screenshots from Proof 2 are not committed. Proof 1's classes are made up, so its record may
  name them.

**Which proof gates the tag.** v0.4.6 is tagged after Proof 1 (spec `:1105-1110`). Proof 2 is a check after the
release, done by 2027-01-11, because spring classes are not in a feed until a school publishes them (T-07). If the
core is not ready until spring classes are published, Proof 2 runs before the tag as well. A fault Proof 2 finds is
fixed and released by 2027-01-11 (amendment (5)).

### Proof 1: a scratch vault with made-up dates (as soon as C18 is green)

0. **The vault.** It is made with `scripts\scratch-vault.ps1 -Source <scratch vault>` (after C20), from a scratch vault
   whose first journal day is more than three days back.
   - `rank` files no card on the vault's first day (`cli.rs:942`), and asks begin on its third.
   - The main session makes that source vault in wave 0, through the app's own onboarding, in a scratch profile on
     staging. So it has aged well past three days by the time C18 is green, and Proof 1 never waits for one.
   - That profile and vault are kept until Proof 1 ends, then removed as every proof's are.
   - The copy is never made from a live vault.
1. **The setup.** Made-up classes go in through `write`.
   - The classes are added through **Add this term's classes**, using typed codes.
   - Their meetings come from `knowlu-engine commitments --confirm`, which writes as the student, journal first.
     Each meeting has an `until:` a few days before today.
   - One class has no meetings. One class has an open task that is already past due.
2. **The term-end card.** A slot files it. It names the dated classes and the undated one. Approve it in the deck.
   - **Seen:** the classes sit under Not current, and their meetings are gone from the week.
3. **Make one class current again.**
   - **Seen:** after the next slot, its meetings are back in the week, written by `agent:knowlu.term.restore`.
4. **The leftovers card.** The next slot files it. Open **Review…**, untick one task, then **Clear the rest**.
   - **Seen:** one task stays on the list. The rest show in Done as closed by Knowlu.
5. **A retake.** Use **Add this term's classes** with typed codes, one of them a code that has just ended.
   - **Seen:** the retake's note is `<base>-<term>`, and the old class keeps its tasks and its slug.
6. **The asks.** Later slots file "when does it meet" cards for the new classes, two a day (`commitments.rs:3425`,
   `:3495-3496`).
   - **Seen:** with three new classes, two cards come on the first day and one on the next.
7. **The relink.** Run the relink action on the LMS-feed row with a pasted made-up feed link that fails validation.
   - **Seen:** a named refusal, with the link nowhere in the message.

### Proof 2: a copy of a real fall vault (in January, by 2027-01-11)

0. **The vault.** It is made with `scripts\scratch-vault.ps1 -Source <fall vault>`, after C20 has merged, so the copy
   holds `commitments/` and `grades/`. The proof never runs on the live vault.
   - The scratch profile runs as **This computer only** (§11 Q2). That keeps the copy and its journal out of staging's
     account. It does not keep everything off staging: judgment excerpts, the relinked feed link, mail and any
     correction still go, as §11 Q2 lists.
   - Whether a scratch profile can be set to This computer only before its first sync is `unverified`. The main session
     checks that first. If it cannot, it asks Quinn before going on.
1. **Count the fall classes.** How many are dated, and from what: `ends:`, a meeting's `until:`, or neither. Also
   record how the meetings write `course:`, as a slug or a code. This settles Draft D §5's open count and spec §4
   item 2. Only counts are recorded (§6, "What Proof 2's record holds").
2. **End the fall classes.** They are proposed as ended, or the add flow pre-ticks them. The student confirms.
3. **Fold last term away.** Last term folds away, and the leftovers card holds its tasks.
4. **Add the spring classes.** They arrive from the same sign-in, and nothing is typed again.
   - The school sign-in is the vault owner's. Quinn signs in, in the window, and the main session never types a school
     password (§11 Q3).
5. **The new classes fill in.** The feed's items arrive, along with a homework site's mapping card, grades, and asks.
   - Old books in zyBooks and VHL settle spec §4 item 5.
   - A Canvas account, if one is in the proof, settles item 1.
6. **The three checks** (spec `:985-990`), each checked once:
   - **T-07:** whether the same feed link carries spring, asked with step 0's script (roadmap `:858`, `:1371`). If it
     does not, run step 5 of the add flow.
   - **T-18:** mail still arrives after the classes are added.
   - **T-19:** the account is active, and a slot runs every step that is not named as skipped.

## 7. Stop conditions

A task stops and reports to the main session when any of these happens. The main session decides whether the plan
changes. A change to a decision goes to Quinn.

1. **A D12 assumption has moved at a rebase** (A1 to A10, B1 to B6; spec `:857`). The task that uses it stops, and the
   planner re-reads the decision it feeds.
2. **A frozen reference fails.** This covers the eight Python-written references and the three read-model references.
   The engine is wrong, and the reference is never regenerated.
3. **A change needs a contract-list file the task does not name**, for example `write.rs`, `journal.rs`, `sync.rs`,
   `ids.rs`, `account.rs` or `credentials.rs`. The work goes to `contract-engineer`, with an amendment to this plan.
4. **A change would alter `LOCAL_CARD_KINDS` or either tripwire** (`commitments.rs:27`, `:6103`, `:6114`).
5. **A write would bypass `write`.** That means re-dumping a note, writing to `config/`, or writing without its
   journal record first.
6. **The code would need school dates.** That means a month, season or term table, anything named `term_start`, or a
   school's dates in code (U1).
7. **A task would need a cloud deploy, a migration, a new journal `via` or a new run-record shape** (D11).
8. **C21 would need a rule of its own, or a cloud change** (§5, C21; D11). R1 is settled from the code and C21 is
   planned. It reuses D5.3 step 4 and nothing else, and anything more goes to Quinn, because the spec leaves the slug
   case open (§4 item 9).
9. **`onboarding.rs` would need an edit** (spec `:979-980`). The edit follows v0.4.4's T6, and this plan is amended
   first.
10. **A proof finds a fault.** It is fixed and released by 2027-01-11. If the fault is in a decision rather than in the
    code, the decision goes to Quinn.
11. **A task fails twice.** It moves one level up, effort before model (`CLAUDE.md`).

**Not a stop.** Under Quinn's steer, no task stops over the wording of the privacy page or the terms, over an
account count or notice period, or over an unsigned draft. Anything of that kind found along the way goes into §9.

## 8. What must not break

- **No note is parsed and re-dumped.** Every write goes through `write`, with its journal record first:
  - a new note or card through `create` (`write.rs:463-514`);
  - a changed field through one line, with `write_literals` (`:284`);
  - a moved task or card through `delete` (`:577-604`).
- **No term-start logic, and no school's dates in code** (U1). `term:` is a label for the day the note was made.
  `ends:` is one class's own date, kept as data. The registrar's term table (`engine/src/registrar.rs:29`, `:53-58`) is
  untouched.
- **The status word is `archived`, for good** (amendment (1)). It is written unquoted.
- **Existing slugs and ids never change, and there is one vault** (amendment (2) and (4)).
- **`course_key`'s other callers give today's answers** wherever no two class notes share a code (D3.5 (a)).
- **`rank` calls no model, stays deterministic, and is never gated.** No pure function reads a clock.
- **The day's cap of 15, and nothing on the vault's first day.**
- **Judge once.** No field the student set by hand is written by an agent, and a declined card is never filed again.
- **Commitment proposals and the series file stay on the device.** `LOCAL_CARD_KINDS` and both tripwires are
  unchanged.
- **The frozen references are untouched.**
  - The eight Python-written ones:
    - `golden-today-s1.md`, `golden-today-full.md`, `calendar-snapshot-gcal.md` and `vault-full/state/events.md`;
    - `zybooks-parsed-reference.json`, `vhl-parsed-reference.json`, `run-records-reference.json` and
      `pyyaml-safe-dump-reference.json`.
  - If the engine disagrees with one, the engine is wrong.
- **The read-model references have their own rule.** `surface-today-{s1,s1-migrated,full}.json` are checked by
  `engine/tests/surface_oracle.rs:38-40`.
  - They change only in a commit whose diff shows the change and whose message says why (`CLAUDE.md`; console spec
    §4.6).
  - This release expects no such commit: no fixture holds a `courses/` note or a term card, and every new field is
    omitted when empty (D10).
  - If C14 or C9 moves one of them, that is a stop (§7, item 2), not a regeneration.
- **The other contracts.**
  - `engine/tests/fixtures/**` stays as it is and is never re-encoded. LF everywhere, and `*.ps1` stay CRLF.
  - `journal::VIAS`, run records and ledgers are unchanged.
  - The three tests that are `#[ignore]` by design stay ignored.
- **No single-user assumptions.**
  - No school, person, account or date appears in code, tests or fixtures.
  - The school comes from the vault's own `config/campus.yaml`.
  - The session target comes from the profile's own id.
  - Proof 2's record holds counts and shapes only: no course code, class name, date, grade or task title, and no
    committed screenshot (§6).
- **The gates.** `cargo build --workspace` and `cargo test --workspace`, with 0 warnings, and `ci.yml` green.

## 9. Before the pilot: the signed and published sentences this release affects

This section is Quinn's to work through before the pilot. Nothing in this release waits for it. It was read against
`main` (worktree `v044-plan`). The signed amendment and S1 were read in worktree `draft-d`, and both are on `main`,
byte-identical (§1 item 7). C17 re-reads this section against the pages as merged and adds anything new.

**In short:** as read, this release makes no signed or published sentence false. Three published sentences are
worth a fresh look, and two design documents describe the asks as they were before this release.

**Published pages.**

| Where | The sentence, in short | Stale? | Recommendation |
|---|---|---|---|
| `site/privacy.html:117` | The school's window is used "to fetch your calendar link, your course list and … your class schedule, and then throws the session away" | No. The add flow opens the same window from inside the app and also reads each course's own end date, and a term's dates, as part of the list | Re-read whether "course list" should say "with each course's dates". As it stands, no change |
| `site/privacy.html:63` | The commitment questions stay on this computer until answered | No. The two term cards sync, but they are not those questions | No change |
| `site/privacy.html:197` | The journal is kept 400 days, except entries made "other than by one of Knowlu's own automatic steps (its imports and its judgments)" | Not made stale here. The parenthesis already left out `agent:approvals` and `agent:commitments`, and `agent:knowlu.term` is one more automatic step | Read the parenthesis as examples. Rewording it is optional |
| `site/privacy.html:80`, `:82`, `:118` | The journal says who made each change; calendar links are stored encrypted; the codes of your courses go to the model | No. The actor is recorded, the relinked feed is the same school link, and fewer course codes are sent | No change |
| `site/terms.html:69`, `:73` | Knowlu reads "your assignments, grades, course list and class schedule", and does nothing else in those accounts | No. Knowlu only reads | No change |
| `site/index.html:90-91`, `:409`, `:443`, `:458` | The semester and launch lines | No | No change |

**Signed text.**

| Where | Stale? | Note |
|---|---|---|
| Amendment 2026-11-21d, sentences (1) to (6) | No | This release is what they describe. They are on `main` (PR #112) |
| The syllabus spec's decision 11 | No | S1 already re-words it, and Quinn signed that (`docs/specs/2026-10-05-syllabus-class-times-design.md:1216-1217`, main) |
| `VISION.md:44` (commitment 5) and `:89` (syllabi "whenever a term starts") | No | D4.6 follows commitment 5. Syllabi are v0.4.15's |
| `CLAUDE.md`'s list of example agent actors | No | It gives examples. No `CLAUDE.md` edit is planned; the two new actors are documented in `docs/reference/engine-commands.md` at C17 |

**Text the app shows.**
- The T-04 confirm in v0.4.3 reads "Its 3 open tasks stay on your list" (the T-04 plan, step 5, the confirm's words). It is still true.
  From v0.4.6 those tasks are offered on the leftovers card, and none leaves the list unless the student clears it.

**Design documents that describe the old rule.** These are neither signed nor policy, and they are listed so they
surprise no one.
- The commitment model spec's ask rule (`docs/specs/2026-09-23-commitment-model-design.md:622-624`) and phase 2's
  emitter (`docs/specs/2026-09-24-commitment-model-phase2-design.md:215-222`) predate D9. After D9, an expired class
  note covers nothing, and a class past its end date is not asked.
- The 2026-08-11 schema spec's course notes (`docs/specs/2026-08-11-personal-ops-system-design.md:143`) predate
  `term:`, `ends:` and `status: archived`.
- `docs/surface/anatomy.md:543` (main) says "there is no term field". C17 corrects it.
- **Recommendation:** leave the older specs as history, because the newest ruling wins (`CLAUDE.md`, "Read first"). C17
  updates the reference docs.

## 10. What waits for Quinn's word

| Step | Kind | Why it waits |
|---|---|---|
| The v0.4.6 tag, after Proof 1 | A release | Tags are Quinn's. Releases are built only by CI, from a `v*` tag (`CLAUDE.md`) |
| The integration branch's merge to `main` (C18) | No longer an ask | It changes vault format, but under Quinn's answer (the steer above) it merges after Proof 1 on green CI and a passing review, and waits for no tag. Only the tag is asked (§11 Q4). §11 Q1 asks whether it goes before v0.4.4's shared tasks |
| Proof 2's school sign-in | A person's own account | Quinn's account, signed in by Quinn (§11 Q3) |
| Proof 2's scratch profile running as This computer only | A real vault's text | §11 Q2. The copy and its journal stay off staging's account; judgment excerpts, the feed link, mail and corrections still go |
| Production | — | None is planned: no migration and no deploy (D11). Both proofs run on staging. Production is used only on Quinn's word |
| Money | — | None |
| Signed text | — | None is changed. The signed amendment is already on `main` (P1, done) |
| Rules | — | None. No `CLAUDE.md` line is added (Draft D Q3) |
| C21 | A device-side fix | Quinn is told, because the spec leaves the slug case open (§4 item 9). It changes no ruling |

## 11. Quinn's questions

Each question comes with a recommendation. None of them re-asks something Quinn has already ruled: the deadline, the
label's form, `ends:`, the personal calendar link, the final-mark fields, past-due tasks, the snoozed card, the order
of meetings in a retake, what counts as "new", and the `CLAUDE.md` line are all settled.

1. **If v0.4.4's shared tasks are late, should v0.4.6 go first?** No task here waits for v0.4.4's tag (Quinn's answer,
   in the steer above), but C10, C11, C15a, C15b and C18 wait for v0.4.4's named tasks to be merged to `main`. PR #125's
   parked note says T9a's login panel waits on Draft C's signature, and that T1 to T8 and T9a's site rows can merge
   first (`docs/notes/2026-12-02-parked-for-the-pre-pilot-pass.md`, section 5). *(Changed 2026-12-02: that sentence is superseded; T9a's login panel does not wait on Draft C's signature, by Quinn's answer in the same note.)* v0.4.6's ties to v0.4.4 are shared
   files, not shared behaviour (B1 to B6).
   - As planned, most v0.4.6 tasks build before v0.4.4 merges. C10, C11, C15a and C15b wait for v0.4.4's T5, T6 and
     T9a on `main`, and C18 waits for its shared tasks (§4).
   - If v0.4.6 goes first:
     - C10, C11, C15a and C15b build on `main` as it stands;
     - v0.4.4's T5, T6, T7 and T9a rebase on v0.4.6;
     - C18 starts once this plan's own tasks are in, and the merge to `main` and the tag follow Proof 1.
   - **Recommendation:** v0.4.6 goes first as soon as v0.4.4's shared tasks cannot all be on `main` in time: when one
     of them waits on Draft C's signature, or when they are not all merged by 2026-12-28, whichever comes first. *(Changed 2026-12-02: the Draft C reason is gone, since no v0.4.4 task waits for Draft C's signature (Quinn's answer, "Build on my rulings, sign later (Recommended)", whose description read: "v0.4.4's sign-in panel and the Mac work are built and merged on what you have already ruled. Both amendment texts are written and signed in the pre-pilot pass."). The date reason stays: 2026-12-28 is the trigger as written.)* *Why:* 2027-01-11 is the day, the merge
     train, Proof 1, the tag and Proof 2 need about two weeks, and the date should not hang on a parked draft.
2. **Should Proof 2's copy of a real fall vault run as This computer only?**
   - What it does: the vault copy and its journal are not stored in staging's account (`site/privacy.html:61`, `:80`,
     main).
   - What still goes to staging, because the page lists it for This computer only too (`:61`):
     - every entitled slot runs `judge`, which sends each judged item's title and up to its first 1,200 characters to
       the model for one call (`:118`), and staging keeps each judgment's record, with the first three words of the
       item's title (`:104`);
     - the relinked feed link is saved to the staging account (`:82`);
     - T-18 needs a connected mailbox, so the mail it reads goes too;
     - any correction Quinn makes to a judged field is kept (`:102`).
   - What switching more off would cost: without a mailbox, T-18 cannot be checked. Without an entitlement, `judge`,
     `coursework`, `ingest`, `grades` and `sync` do not run (`CLAUDE.md`, "The engine gates itself"), so the proof
     proves nothing. There is no lighter switch for the excerpts that this plan has confirmed.
   - **Recommendation:** yes, and accept what still goes. *Why:* the copy and the journal, which hold everything, stay
     off staging. What goes is what any student on This computer only sends, to Knowlu's own staging, and the
     excerpts are not kept beyond the call. Quinn should answer knowing that the titles and text of the fall vault's
     judged items do reach staging's model.
3. **Will you sign in to your school in the window during Proof 2?** The proof needs a real school list. The main
   session never types a school password. **Recommendation:** yes, for about twenty minutes, on the first weekday in
   January that the school lists spring classes, and no later than 2027-01-08. *Why:* that leaves time to fix a fault
   and release before 2027-01-11.
4. **Should the merge to `main` and the tag be one ask?** **Recommendation:** yes. Ask once, after Proof 1, with the
   proof's result and the review reports attached. *Why:* both depend on the same evidence, and one ask saves a round
   trip in the last week.
   - Settled by Quinn's answer in the steer above: the merge is not an ask, so the tag is the one ask, after Proof 1,
     with the same evidence attached.

## 12. What round 1 changed

Review `docs/reports/2026-12-02-v046-plan-review.md` (FAIL), and its fact-check. One line per finding.

- **I1.** §4 names the chain (v0.4.4's tag waits on Draft C, its D12); C18 and wave 7 wait for v0.4.4's T2, T4a, T4b, T5, T6, T7 and T9a, not the tag; §11 Q1 is rewritten with the go-first rules and the trigger "v0.4.4 cannot tag".
- **I2.** §11 Q2 now says what This computer only keeps off staging (the copy and the journal) and what still goes (judgment excerpts and records, the feed link, mail, corrections); §6 step 0 and §10 match.
- **I3.** §6 and §8 gain the rule that Proof 2's record holds counts and shapes only, and that its screenshots are not committed.
- **I4.** Group 7's `ingest` case is C16's, in `new_term_add.rs` (approve, `run_lines` with the uid, nothing created); its coursework case is C10's, a `status: active` twin of `archived_note_is_left_alone`; C3's tests and the ledger say so.
- **M1.** P1 is marked done (PR #112, `b18cdccd`); the header, §1 item 7, wave 0, the ledger, C17, §9 and §10 cite `main`, and "after P1" is gone.
- **M2.** §3 specifies `note_text`'s body as `scaffold.rs:839`'s exact text; C2a pins it and C11 keeps it.
- **M3.** C5 names `has_class` as the fourth function and adds the `approvals.rs` tests at `:6214`, `:6216` and `:6237`.
- **M4.** C4 states that the owner does not depend on claim order, and adds the three-claimant case.
- **M5.** Every plan question is written "§11 Qn"; the ledger says so.
- **M6.** The main session makes Proof 1's source vault in wave 0, through onboarding, so it has aged by C18.
- **M7.** C21 reuses D5.3 step 4 (`lines_for(due)`) and goes to `contract-reviewer` (R1, §7 item 8).
- **M8.** The anatomy cite is labelled main (`:543`; `:525` here); §9's actor row says no `CLAUDE.md` edit is planned and that C17 documents the actors in `engine-commands.md`.
- **M9.** C15a, C15b, C16 and C17 say "No contract-list file".
- **Fact-check, `origin/main`.** It is `d3374b64`; the header says no code changed since `3efddada`, so the "main" code cites hold.
- **Fact-check, P1.** Already merged; see M1.
- **Fact-check, `lms_link::Course`.** C12 cites `:463-475` on both; "one line later on main" is gone.
- **Fact-check, anatomy.** See M8.
- **Fact-check, C5's callers.** See M3. C5 also names `:891`, `:3635` and `approvals.rs:1924`.
- **Fact-check, R1.** R1 now reads `:157-187` as the input list (`courseCode`, `:81-87`, no status test; judgments' `fields.course` as the fallback) and cites the filter at `_shared/judge_validate.ts:351-353`.
- **Fact-check, C8.** Tier 1 reads `Item.due` (`Option<String>`) as a date first, with `models::coerce_datetime`'s formats; what `lines_for(None)` keeps is marked `unverified`.
- **Fact-check, registrar.** §8 cites `engine/src/registrar.rs:29`, `:53-58`.
- **Fact-check, C3.** `front_matter` and `Field` are cited in `commitments.rs` (`:475`, `:459-463`), which C3 names; `yamlemit.rs` is reached through them.
- **Missing, C11's check.** Settled: `build_into` writes `config/ingest.yaml`'s `timezone:` before `seed_writes` (`scaffold.rs:719`, `:752`, `:520`; `cli.rs:122-124`).
- **Missing, `withdraw_asks`' tests.** See M3.
- **Missing, `commitments::file_card`.** §1 item 5 and §3 say it refuses kinds outside `LOCAL_CARD_KINDS` (`:2925-2927`), so `term::file_card` is its own filer.
- **Missing, unverified cites.** Read: Draft D U6 `:98`, Q1 `:133`, Q3 `:151` and Q4 `:156`. Q4 is about sentence (3)'s "From v0.4.6 on", so it moved from C11's ledger row to C3's. v0.4.4's T2 and T4a each add one `engine/src/lib.rs` line (`:1310`, `:1312`). C17's targets are confirmed (`engine-commands.md:158`, `app.md:8-10`), and the reserved fields go in anatomy §3.17's "Left out" line.

## 13. What round 2 changed

The re-review (round 2 of 2). One line per finding, then Quinn's answer that came with it.

- **N1.** R1 is settled from the code (a code when the account syncs class notes with `code:`, a slug otherwise; Gmail's reader always a slug) and reads no real account; C21 is planned now (§3, §5, wave 5, the ledger, §7 item 8, §10), device-side, reusing `lines_for(due)`, reviewed by `contract-reviewer`, with its cases in `new_term_add.rs`.
- **N2.** C13 edits `app/src/lms_link.rs` and `app/tests/lms_link.rs`: a `pub(crate)` reader returns the found link, `capture_calendar_link` keeps calling `finish`, `relink_school_calendar` calls `finish_with` with a store bound to `session_target(profile_id)`, and a test pins the window path's target; the reviewer stays `contract-reviewer`, because the calendar link works like a password.
- **m1.** C15a pre-ticks by `still_listed` only after a school sign-in; with typed codes only the end date pre-ticks, and `ui_new_term.rs` gains the typed-codes case of test group 14.
- **m2.** §3 states `note_text`'s order (`title`, `name`, `slug`, `code`, `status: active`, `term`, then `ends` only when present, then the body); C2a pins it and C11 follows it.
- **Quinn's answer.** "Merge as it passes, tag later (Recommended)" is recorded in the steer; §4, C18, §10 and §11 Q1 and Q4 now wait for named tasks merged to `main`, never a tag, and cite PR #125 for `HANDOFF.md` §1, constraint 2's marker and the parked note.
