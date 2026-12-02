PASS

# Re-review, round 2 (last): agent models at the lowest cost (`tooling/agent-models-lowest-cost`)

Reviewer (Opus, high), 2026-12-01. The whole diff is `git diff origin/main...HEAD` (three commits, 10 files). The fix
round is `8ed4c983`. Round 1 is `docs/reports/2026-12-01-agent-models-review.md`. No contract-list file is touched. I
ran only git. Sections that passed in round 1 are not reopened.

Every round-1 finding and recommendation is closed. Three Minor wording fixes are below (N1 to N3), plus one nit
(N4). None of them changes a setting. Since this is the last round, apply them as worded. One decision for Quinn
depends on N1.

## 1. Round-1 findings

- **I1: closed.** `CLAUDE.md:147-150` now limits "these questions give" to agents with no type and plugin agents.
  It adds: "A typed agent runs at what its file names: change that at dispatch only where its `description:` says
  to, or to step up after a failure." In round 1's scenario, `reviewer` (or `contract-reviewer`) is dispatched on a
  docs diff. `reviewer` is typed, so it runs at Opus high, and its description names no change. The new wording
  does not let any typed agent's setting be lowered: the only downward change it allows is console-ui's
  `medium`, which that file's description names. The one looseness points upward (N4). The note's advice for a
  session started before the files changed (`...-lowest-cost.md:124-125`: pass `model` and `effort` at dispatch)
  does not conflict with this, because such a session loaded the old CLAUDE.md.
- **I2: closed.** `researcher.md:11-12`, `CLAUDE.md:135` and the note (`:31-32`, `:75-77`) all say Opus when a
  money, legal, privacy or contract-list decision rests on the findings. The dispatch passes only the `model`, so
  the file's `effort: high` applies. That matches round 1's "Opus at high".
- **M1: closed.** `CLAUDE.md:155-156` adds the sentence as worded. The note's metric 1 (`:135-136`) repeats it.
- **M2: closed.** `2026-11-09-model-and-effort-review.md:7-11` is shorter than round 1's wording but covers the
  same ground. "The reasons given for the settings that note changes" takes in Fable for plans and root causes and
  Opus for research. The no-type row is kept. The `inherit` line in "How it is enforced" and the "When Fable runs
  out" text about planner and debugger both fall under "everything about `planner` and `debugger` following the
  session". The new note (`:5-8`) agrees, including the limits caveat.
- **M3: closed.** `:56-58` now reads "35 of 131 (diff reviews 28 of 102, contract reviews 7 of 29)". The added
  sentence, "The old counts took any clear verdict word and these take the first line only", is true: the
  2026-11-09 note counts "where the verdict was clear" and says half the reports had no clear verdict word (:40-45).
- **M4: closed.** The plan-review clause is gone (`:63-65`).

**Part 2 recommendations: all taken.** planner and debugger are at Opus xhigh. implementer is at Opus medium.
researcher is at Sonnet high, with the Opus exception written in three places. test-writer and console-ui are back
at Opus high. docs-keeper is at Sonnet high. console-ui's description allows `medium` for copy or styling only.

**The separate fact-check: all three fixed.** Cache reads are now stated as costing the same on Fable and Opus
(`:63-65`). "Within a few points" is now "about two points behind Opus on two coding benchmarks and ahead on a
third; it has none for Sonnet at `high`, and none of them measures research" (`:73-75`). The 2026-11-09 note
supports this: FrontierCode 54.4-54.6 against 52.1, CursorBench 57.8 against 55.5, Terminal-Bench 66.4 against 70.6
(:61-64). The baseline is M3's.

## 2. The map

All fourteen files name both `model:` and `effort:`, and none says `inherit`:

| Setting | Agents |
|---|---|
| Opus xhigh | planner, debugger, contract-engineer, contract-reviewer |
| Opus high | test-writer, console-ui, reviewer, cloud-engineer, integrator |
| Opus medium | implementer |
| Sonnet high | researcher, docs-keeper |
| Sonnet medium | explorer, mechanical |

`CLAUDE.md:130-136` (with the implementer row now split out) and the note's table (`:20-28`) agree with every file.
The note's shares still add up: the old 0.3% for docs-keeper, explorer and mechanical is now 0.2% plus 0.1%.
`implementer.md`'s "after two failed attempts, dispatch it again with effort:'high'" matches `medium` plus one
step. No current document outside the diff gives a role's model or level: I checked HANDOFF, docs/reference, the
roadmap and the READMEs. Every changed file is LF with 0 CR bytes, and `git diff --check` is clean.

## 3. The two dispatch-time descriptions

Both are valid frontmatter. Each added sentence is a continuation line of the existing `>-` folded scalar, at the
block's two-space indent. A colon inside a block scalar is literal text.

- `researcher.md:11-12` gives the same four classes (money, legal, privacy, contract-list) as `CLAUDE.md:135` and
  the note's `:31-32` and `:75-77`.
- `console-ui.md:9`: "effort:'medium' for an edit that is copy or styling only". This matches the note's `:32-33`.
  CLAUDE.md covers it through the general "where its `description:` says to".

## 4. The report files the note cites

All seven exist, and each has FAIL on line 1.

- **test-writer pins (`:86-88`).** Two cases:
  - `2026-11-18-v040-review-t1-t4.md` I2: `site.rs`'s subset check misses the reserved-name font it was added to
    guard. v0.4.0 plan :211 gives `test-writer` the red `site.rs`.
  - `2026-11-19-v040-review-wave-a.md` I1: `ui_home_aside.rs:92` pins the wrong `#tasks/undated` link. Page-task
    pins are `test-writer`'s (plan :400). This pin locked a fault in place; it did not miss a fault it was written
    for. The note's wording is loose here (N2).
- **console-ui (`:88-90`).** `2026-11-18-v040-review-t5.md` I1 and I2 are lifecycle faults: a status dot that is
  never redrawn, and a silent failed poll. Wave A I1 is a cross-file fault: the route argument is dropped. Plan
  :212, :215 and :219 give T5, T7 and T8 to `console-ui (Opus, high)` or `console-ui`. Supported.
- **docs-keeper (`:91-93`).** The four FAILs are real, but the sentence claims more than the files show (N1):
  - The order is wrong. T11 failed (11-21) and then passed on its second round (`-t11-review-r2.md`, PASS, 11-21).
    The T6b FAIL, its re-review FAIL and the T6c FAIL all came after that, and none of them has a PASS report.
    The 11-30 delta review (PASS WITH FIXES) found their fixes in the tree, and it says "T6c had no re-review".
  - Three of the four are false statements about the repository:
    - T6b I1-I3;
    - T6b re-review's `site.yml`-before-tag;
    - T6c's "no workflow runs the supabase CLI".
    T11's Important is a step its spec also lacked: "D16 step 4 ... has the same gap" (`-t11-review.md:128-129`).
  - Authorship rests on the plan roster alone (pricing plan :238, :243, :252). The reviews name only "the writer".
    The commits that carry this work bear a `Claude Fable 5.2` trailer: `67ea0f57` (T11), `5e06c7ae` (T6a),
    `602dcbe0` (T11's fixes) and `19ecbc6e` (the docs pass). But `docs-keeper.md:30,35` has docs-keeper commit
    its own work, and its commits elsewhere carry `Claude Sonnet 5.5` (for example `55e7a4dd`). So the repository
    does not show that docs-keeper wrote these four. Round 1 made the same attribution from the roster, and I
    share this error.

## 5. "How it was checked" (`:112-128`)

None of it can be re-run from the repository. The transcripts are not in it. Read as a report of what was seen:

- **The headless run (`:116-119`)** agrees with the files as they stand. It shows docs-keeper on Sonnet at `high`,
  which is the fix-round setting, so the run used these files. researcher on Sonnet, with
  `CLAUDE_CODE_SUBAGENT_MODEL=claude-opus-5-5` set in `settings.json`, confirms that the file beats the variable.
  implementer at `medium`, with `modelSettings` giving Opus `xhigh`, confirms that the file's effort wins.
  Nothing here overreaches.
- **Precedence (`:126-128`)** matches the 2026-11-09 note's account (:75-78), which was checked against v2.1.321.
- **`:120-125` overreaches twice (N3):**
  - It states as general behavior ("A session that is already running keeps ...") what one session saw on two
    tries.
  - It attributes to Claude Code's documentation the claim that "an edit is picked up within seconds", but cites
    no page. I cannot check that claim, and it is the kind of sentence a reader quotes.

## 6. New or wrong content, and privacy

The added lines contain no local path, account, id, address, token or student data. The only person named is
Quinn, who is named throughout the public repository. Nothing else new is wrong beyond N1 to N4. The cache-read
prices come from the pricing page read on 2026-12-01 and are not in the repository. The note says where they came
from.

## New findings

**N1 (Minor). `docs/notes/2026-12-01-model-and-effort-lowest-cost.md:91-93` and `:24`: the docs-keeper evidence
overstates the order, the cause and who wrote the work.**
- Scenario: a later review of these settings takes "four FAILs before a PASS, each for a false statement" as
  docs-keeper's record. It is not proven to be docs-keeper's, and T11's fault was transcribed from its spec.
- Fix, before commit:
  1. The controller checks the transcripts to see whether docs-keeper wrote T6b, T6c and T11.
  2. If it did, replace `:91-93`'s second sentence with: "The pricing plan gave it the lane's docs tasks (T6 and
     T11, `docs/plans/2026-11-19-v041-pricing-plan.md:238`, :243). Their reviews returned four first-line FAILs
     (`2026-11-21-v041-t11-review.md`, `2026-11-27-v041-t06b-review.md` and its re-review,
     `2026-11-27-v041-t06c-review.md`). Three were for a false statement about the repository; T11's was a step
     its spec also lacked." In `:24`, change "it was failing review" to "its docs tasks were failing review".
  3. If it did not, delete that sentence and the `:24` reason, and give the reason as "the role is too small a
     share (0.2%) for the step to cost anything that matters".

**N2 (Minor). `...-lowest-cost.md:86-88`: "two of them already missed the fault they were written for".**
- Only the `site.rs` pin missed its own fault. The wave A pin locked in a wrong link.
- Fix: "at `high` one missed the fault it was written for (`2026-11-18-v040-review-t1-t4.md` I2) and another
  locked a wrong link in place (`2026-11-19-v040-review-wave-a.md` I1)".

**N3 (Minor). `...-lowest-cost.md:120-125`: generalizes one observation and cites documentation it does not name.**
- Fix:
  - Change "A session that is already running keeps the agent definitions it started with." to "Here, a session
    already running kept the agent definitions it started with."
  - Delete "Claude Code's documentation says an edit is picked up within seconds; that is not what happened
    here." Alternatively, keep it with the page, the section and the version it was read at.

**N4 (nit). `CLAUDE.md:150`: "or to step up after a failure"** is looser than the rule five lines below ("Two
failed attempts means one level up") and than `implementer.md`'s "after two failed attempts".
- Scenario: implementer fails once and is dispatched again at `high`, which costs a level the rule did not give.
  This only raises the setting, never lowers it.
- Fix: "or to step up under the failed-attempts rule below".

## For Quinn

- **docs-keeper at Sonnet `high` if the transcripts show it did not write the pricing-lane docs (N1, case 3).**
  Recommendation: keep `high` anyway. The role is 0.2% of use. Anthropic's guidance puts Sonnet at `high` for
  harder or longer agentic tasks, and docs-keeper's tasks (HANDOFF, docs/reference, ledgers) are long reads over
  the repository. The cost of the step is negligible either way.
