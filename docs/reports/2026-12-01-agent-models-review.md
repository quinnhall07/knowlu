PASS WITH FIXES

# Review: agent models at the lowest cost (`tooling/agent-models-lowest-cost`, 43bbfb16)

Reviewer (Opus, high), 2026-12-01. Diff: `git diff origin/main...HEAD`, one commit, 9 files. No contract-list file is
touched. I ran only git. Every finding below closes with a small, specified change. Part 2 recommends reverting
two of the four changed settings and raising one unchanged role.

## Part 1: the diff

### What holds

- **(a) The map agrees everywhere it is stated in the diff.** All fourteen agent files name both `model:` and
  `effort:`, and none says `inherit`. CLAUDE.md's table (`CLAUDE.md:128-135`) and the new note's table
  (`docs/notes/2026-12-01-model-and-effort-lowest-cost.md:17-25`) match every file's frontmatter. `implementer.md:7-8`
  now says "dispatch it again with effort:'high'", which matches. The planner description no longer says "at high
  effort". Outside the diff, no tracked place gives a changed role's model or level as current: `HANDOFF.md` names
  only the contract roles at xhigh (:331, :358, :426, :526), which is unchanged. `docs/reference/`, the READMEs,
  `.claude/hooks/` and `.claude/settings.json` name no role's model. The older specs and plans that label tasks
  `implementer (Sonnet, high)` or `console-ui (Sonnet, medium)` are dated records, not current statements.
- **(c) Nothing reads agent frontmatter.** `.claude/hooks/pretool-bash.js` keys only on `agent_type` names (:43,
  :98, :118, :170, :183, :263), never on the model or effort. No test, script or workflow opens `.claude/agents/`.
  The frontmatter is valid. All nine files are LF (0 CR bytes), each ends in a newline, and `git diff --check` is
  clean. `settings.json` is unchanged. Its `modelSettings` entry (Opus at xhigh) does not override an agent file's
  `effort:`. The new note's table records researcher running "Opus, high" under that same entry, which shows the
  file's level wins, so `medium` will run as written.
- **(d) The counts in the note check out against the repository.** There are 80 report files dated 2026-11-09 or
  later, and 64 of them have a verdict on line 1. Of the plan, spec and design reviews, 7 of 10 FAIL. Of the
  rest, 14 of 54 FAIL. The Opus and Sonnet prices match `2026-09-29-model-and-effort-hierarchy.md:38-39`. The note
  contains nothing private: the only person it names is Quinn, who is named throughout the repository, and the usage
  shares hold no student data. The transcript figures and the Anthropic guidance can't be checked from the
  repository. The note says where they came from and calls them estimates.

### Important

**I1. `CLAUDE.md:146-147`: "pass every dispatch the `model` and `effort` these questions give" now covers typed
agents too, and a model passed at dispatch overrides the agent file.**
- Before this change, the sentence applied only to agents with no type ("so pass the level these questions give").
  Now it says every dispatch. "These questions" are the "No agent fits?" list. The 2026-11-09 note (:75) gives the
  order of precedence: the Agent call's `model` comes first and the agent file's `model:` second.
- Scenario: the controller dispatches `reviewer` on a docs diff. Read literally, the questions say "Read-only
  (Sonnet ... `medium` for a lookup)". The controller passes `model: 'sonnet', effort: 'medium'`, and the pre-push
  gate runs on Sonnet at medium instead of Opus at high. The same thing can happen to `contract-reviewer`, which is
  also read-only. Nothing warns about it. This is the accidental change of meaning that check (b) asks about.
- Fix: replace the clause from "so pass every dispatch" to the end of the sentence with: "so pass every dispatch a
  `model` and an `effort`: a typed agent's are the ones its file names, and any other agent's are the ones these
  questions give."

**I2. `.claude/agents/researcher.md:12` sends a typed researcher to Sonnet for research that CLAUDE.md's own first
question sends to Opus.**
- `CLAUDE.md:141-142`: "could a silent error ... leak ... student data, move money ... (Opus ...)". For research
  that no agent fits, this question comes before "Read-only (Sonnet ...)". A typed researcher now gets Sonnet
  whatever the research is about.
- This repository has run exactly that kind of research:
  - T0r (`docs/plans/2026-11-19-v041-pricing-plan.md:227`, :534): the Stripe facts that decide whether the
    price-move step is built at all.
  - The legal-pages audit (`docs/reports/2026-11-17-legal-pages-audit.md:3`): the privacy page's facts.
- The note justifies the change by saying "checked by whoever builds on it" (`...-lowest-cost.md:21`, :65-66).
  That does not hold for facts from the web: `reviewer` has no WebSearch or WebFetch (`reviewer.md:13`), so no
  one checks a fetched Stripe or legal fact again before a spec rests on it.
- Fix: add to `researcher.md`'s description: "When a money, legal or privacy, or contract-list decision will rest
  on the findings, dispatch with model:'opus' (effort high)." Add the same exception to CLAUDE.md's table row,
  "`researcher` ... Sonnet, high (Opus, high when money, legal or contract decisions rest on it)", and to the note's
  `researcher` row.

### Minor

**M1. `CLAUDE.md:151-152`: for researcher, "Two failed attempts means one level up, effort before model" leads to
a step that has no evidence behind it, and it seldom fires.**
- For an Opus role at `medium`, the rule reads cleanly: medium, then high, then xhigh, and after that `max` or
  Fable, both of which are Quinn's call.
- For researcher on Sonnet at high, effort comes first, so the next step is Sonnet at xhigh. The 2026-11-09 note's
  own figures put Sonnet at xhigh (52.1) below Opus at every level (54.4 to 54.6) (:58-59). The rule also does not
  say which level Opus starts at when the model does go up.
- A research run seldom fails in a visible way. Its errors surface later, when a review finds a wrong fact.
- Fix: add one sentence after the rule: "`researcher`'s step up is Opus at `high`, taken the first time a review
  finds a wrong fact built on its findings."

**M2. `docs/notes/2026-11-09-model-and-effort-review.md:7-8`: the superseded-in-part line is wrong in both
directions.**
- It says "the map below" is superseded, but the map's row "an agent with no model of its own: Opus 5.5, xhigh"
  (:27) still holds, because `settings.json` is unchanged.
- It leaves out parts that are now superseded:
  - "Why each change": the case for Fable on plans and root causes (:51-56), and the "research" part of "Opus for
    specified code, tests, UI and research" (:57).
  - The "When Fable runs out" rule (:112), which now covers only the main session.
- The new note (:6-7) says the 2026-11-09 sections "on limits still hold". But "Limits" (:104-106) estimates
  Fable's share of a heavy week on the old map.
- Fix: replace :7-8 with: "Superseded in part on 2026-12-01 by `2026-12-01-model-and-effort-lowest-cost.md`: the
  map (except the row for an agent with no model of its own), the reasons given for Fable on plans and root causes
  and for Opus on research, and everything about `planner` and `debugger` following the session. How settings
  resolve, the measurements, and the main session's switch when Fable runs out still hold. The Limits estimate was
  made on the old map." In the new note at :6-7, change "on limits still hold" to "on limits still hold, though the
  Fable share there was estimated on the old map".

**M3. `docs/notes/2026-12-01-model-and-effort-lowest-cost.md:50-51`: the baseline for "every other review" leaves
out the contract reviews.**
- The old figure, "it was 28 of 102", counted diff reviews only. The 2026-11-09 note (:40-41) gives contract
  reviews separately, 7 FAIL of 29.
- The new 54 include contract and amendment reviews. For example, the line-1 headers of
  `2026-11-20-price-amendment-1117-review-r1.md` and `2026-11-21-v041-whole-branch-review.md` name
  contract-reviewer.
- The comparable old figure is 35 of 131. The conclusion does not change.
- Fix: replace "it was 28 of 102" with "it was 35 of 131 (diff reviews 28 of 102, contract reviews 7 of 29)".

**M4. `...-lowest-cost.md:56-58` gives the plan-review count as a reason, though :52-53 has already said it is
no evidence.**
- The note says Fable's "plan-review count above did not improve while `planner` ran on it". But planner ran on
  Fable for only half its use (:36), and :52-53 says the numbers "show no measurable gain, not that there was
  none".
- Fix: delete ", and the plan-review count above did not improve while `planner` ran on it". The ruling and the
  price are reason enough.

## Part 2: the four changed settings

The evidence comes from `docs/reports/` since 2026-11-09, with the role taken from the plan roster that dispatched
the work.

### `planner` and `debugger`: Fable (session) to Opus at xhigh

- **The strongest case against.** Plan reviews are where rounds are lost: 7 of 10 FAIL since 2026-11-09, and 40 of
  57 before that. The 2026-11-09 note (:51-56) says these failures are "misses in reasoning about what the code
  already does". On the long, open-ended benchmarks it cites, Fable leads Opus by a wide margin: FrontierSWE 69.9
  against 62.3, and Remote Labor Index 41.3 against 21.3.
- **Why it doesn't hold.** The model is fixed by Quinn's first ruling, so only the level is open. Planner already
  ran half its use on Opus at xhigh, after session switches (note :36), and the review record shows no difference
  that can be seen. Below xhigh is the risky direction, because planner's runs are the longest in the record.
  `debugger` has no review record in the window to test against.
- **Recommendation: keep both.** Try planner at `high` only on the evidence the note names (:94).

### `researcher`: Opus high to Sonnet high

- **The strongest case against.** The researcher runs on record are the ones that carry the most weight:
  - T0r: the Stripe facts behind a money step.
  - The legal audit behind the privacy and terms rewrite.
- No reviewer can fetch a web fact again (I2).
- The benchmarks the note cites are coding benchmarks (:66-67). The researcher's work is synthesis over specs,
  history and the web. The one Sonnet figure "within a few points" is at xhigh, not high (2026-11-09 note
  :58-59).
- The repository's own record of Sonnet writing about the repository is poor. `docs-keeper` (Sonnet, medium)
  wrote T6 and T11 (pricing plan :238, :243, :252). Its reviews were FAIL, FAIL, FAIL and FAIL before a PASS
  (`2026-11-27-v041-t06b-review.md`, `-t06b-rereview-1.md`, `-t06c-review.md`, `2026-11-21-v041-t11-review.md`). The
  failure each time was a confident false statement about the repository:
  - "no workflow runs the supabase CLI" (t06c I1), against `ci.yml:320-340`;
  - "checkout treats `resource_missing` as nothing to list" (t06b I3);
  - an overstated "every task merged" (t06b I1).
  That is the failure mode a researcher must not have.
- "Halves all three" (:47) assumes the same number of tokens. A weaker reader may take more turns to reach the same
  facts.
- **The case for.** Researcher is 19.5% of use, the largest saving on the map. Most runs are repo-only (gap
  analyses, branch state, sizing), and planner and reviewer do read those again.
- **Recommendation: keep Sonnet at high as the default, with I2's exception**: Opus at high when a money, legal or
  privacy, or contract decision rests on the findings. Count the note's metric 1 from the next release.

### `implementer`: Opus high to Opus medium

- **The strongest case against.** The file asks the implementer to stop when "the plan contradicts the code" or "a
  design choice is open" (`implementer.md:21-29`). That is a judgment, and lower effort makes it more likely to
  push through. Plans in this repository often contradict the code: the old note (:39-40) says plan-review
  failures were mostly "this step depends on something the code does not do". On a cheaper setting (Sonnet at
  high), one run in seven needed escalating (old note :44).
- **The case for.** Implementer's work is Rust: the compiler checks it, the tests run the behavior, and `reviewer`
  reads every diff. Its share is below 5.1% of use (it is not in the note's table), so a wrong call is cheap and
  the escalation path is written down.
- **Recommendation: keep medium**, and read the note's metric 2 at the next two releases.

### `test-writer`: Opus high to Opus medium

- **The strongest case against.** The note justifies medium for the builders because "a test or the compiler
  checks it" (:73). Test-writer writes that test. At Opus high it has already written pins that missed or locked
  in the very fault:
  - **Site fonts:** `engine/tests/site.rs`'s subset guard "does not guard the reserved name it was added for"
    (`2026-11-18-v040-review-t1-t4.md` I2).
  - **Home's "Needs a date" link:** `ui_home_aside.rs:92` pinned the wrong `#tasks/undated` href, and
    `ui_tasks.rs:158` pinned the other side, so "both pins lock the mismatch in place" (`2026-11-19-v040-review-wave-a.md`
    I1).
- Lowering test-writer and its paired builder together removes the independent check that makes medium safe for
  the builder.
- Its share is below 5.1% of use, so the saving is small.
- **Recommendation: revert to `high`.** Set `.claude/agents/test-writer.md:10` to `effort: high`, change the
  CLAUDE.md table row to "`implementer` / `console-ui` | Opus, medium" with a separate "`test-writer` | Opus, high"
  row, and change the note's row and reason to match.

### `console-ui`: Opus high to Opus medium

- **The strongest case against.** Its work has no compiler. The UI pins read the source as text, and "nothing here
  loads the page" (`app/tests/ui_shell.rs:2-4`). Its tasks are lane-sized: T5 was "Lane, 2 dispatches" across
  about a dozen JS and CSS files (v0.4.0 plan :212).
- At Opus high it still failed review on reasoning faults:
  - **T5:** a status dot that never redraws after an async answer, and a failed poll that is silent and drops the
    first-run cadence (`2026-11-18-v040-review-t5.md` I1, I2).
  - **Home:** a route argument that is dropped, and a marker that collides with one reserved for another file
    (wave A I1, I2).
  - **T4 site port:** it shipped review aids and a made-up address (`...-t1-t4.md` I1).
- These are cross-file and lifecycle misses, the kind lower effort makes more likely.
- It is the largest of the three shares (9.4%), so a wrong call here costs the most review rounds.
- **Recommendation: revert to `high`** (`.claude/agents/console-ui.md:10`, plus the CLAUDE.md row and the note's
  row). Let a dispatch pass `effort: 'medium'` for an edit that is copy or styling only, and say so in the
  description.

### Unchanged roles

- **`docs-keeper` (Sonnet, medium) is plainly too low.** Four first-line FAILs out of five on its pricing-lane
  work, as listed above, each for a false fact about the repository. The note gives docs-keeper, explorer and
  mechanical together 0.3% of use, so raising it costs nothing. The repository's own rule ("two failed attempts
  means one level up, effort before model") has already fired twice over.
- **Recommendation: change docs-keeper to Sonnet at `high`** (`.claude/agents/docs-keeper.md:16`, the CLAUDE.md row
  and the note's row).
- The other unchanged roles fit their work:
  - `reviewer`, `cloud-engineer` and `integrator` at Opus high.
  - The contract pair at Opus xhigh.
  - `explorer` and `mechanical` at Sonnet medium. Their tasks are fully specified or are pure lookups, and no
    review in the window failed on their work.
