# Model and effort: the cheapest setting that does the task well, 2026-12-01

Status: adopted 2026-12-01 on Quinn's word. Two rulings that day: the main session is the only Fable
agent and every delegated agent runs on Opus or below; and each agent file names the model and effort
that does its task well at the lowest cost. This note replaces the map in
`2026-11-09-model-and-effort-review.md`. That note's sections on how settings resolve and on limits
still hold, except that no agent follows the session any more.

Prices and guidance were read on 2026-12-01 from Anthropic's documentation (`platform.claude.com/docs`:
`about-claude/pricing`, `build-with-claude/effort`, and the prompting guides for Opus 5.5 and
Sonnet 5.5); re-check before quoting. Usage figures come from this repository's own Claude Code
transcripts, 2026-11-10 to 2026-12-01, priced at list API rates. They are estimates and are given as
shares.

## The map

| Role | Before | Now | Why |
|---|---|---|---|
| main session | Fable 5.2, high | unchanged | the one place Fable runs |
| `planner`, `debugger` | the session's: Fable 5.2, high | Opus 5.5, xhigh | the first ruling; the level is the 2026-11-09 rule for a Fable role that moves to Opus |
| `researcher` | Opus 5.5, high | Sonnet 5.5, high | read-only, and checked by whoever builds on it; the largest subagent share |
| `implementer`, `test-writer`, `console-ui` | Opus 5.5, high | Opus 5.5, medium | specified work; `medium` is where Anthropic says to start on Opus 5.5 |
| `reviewer`, `cloud-engineer`, `integrator` | Opus 5.5, high | unchanged | a miss here is silent: the gate, money and auth, a dropped hunk |
| `contract-engineer`, `contract-reviewer` | Opus 5.5, xhigh | unchanged | byte-exact work, and 1.1% of use: nothing to save |
| `docs-keeper`, `explorer`, `mechanical` | Sonnet 5.5, medium | unchanged | 0.3% of use together: nothing to save |

Every agent file now names both `model:` and `effort:`. None says `inherit`.

## What the transcripts showed

610 transcripts carried usage in the window: 21 from main sessions and 589 subagent runs.

| Share of use | Who | Ran on |
|---|---|---|
| 24.9% | the main session | Fable (15.6%), Opus after a switch (9.2%) |
| 20.0% | agents with no type: workflow agents, general-purpose, forks | Opus; 8.7% of all use at `xhigh`, because the dispatch passed no level |
| 19.5% | `researcher`, 160 runs | Opus, high |
| 9.4% | `planner`, 27 runs | Fable (4.7%), Opus (4.7%) |
| 9.4% | `console-ui`, 40 runs | Opus, high |
| 7.6% | `reviewer`, 100 runs | Opus, high |
| 5.1% | `cloud-engineer`, 34 runs | Opus, high |

- By model: Opus 77.5%, Fable 21.2%, Sonnet 1.3%. Of the Fable share, the main session was
  about three-quarters, `planner` about a fifth, and the rest was plugin agents that followed the
  session.
- `researcher`'s cost is context, not thinking: cache writes 41%, cache reads 34%, output 25%. A lower
  effort moves mostly the last part. A model at half the price halves all three.
- The review record did not move with the 2026-11-09 upgrades. Of the 80 files dated 2026-11-09 or later
  in `docs/reports/`, 64 carry a verdict on their first line. Reviews of plans, specs and design notes
  (sorted by file name): 7 FAIL of 10; it was 40 of 57. Every other review: 14 FAIL of 54; it was 28 of
  102. The numbers are small and the work was different, so this shows no measurable gain, not that
  there was none.

## Why each setting

- **Nothing delegated runs on Fable.** Fable 5.2 costs twice what Opus 5.5 does per token ($8 and $40
  a million against $4 and $20), its allowance is the tight one, and the plan-review count above did
  not improve while `planner` ran on it.
- **`planner` and `debugger`: Opus at `xhigh`.** This is Quinn's 2026-11-09 rule for a Fable role that
  moves to Opus, and these runs are the kind the effort page gives `xhigh` to: long agentic work with
  a token budget in the millions. It is not a measured gain. It is the first setting to test downward
  (see the last section).
- **`researcher`: Sonnet at `high`.** Sonnet 5.5 is half Opus's price ($2 and $10 a million) and
  `high` is its default; Anthropic's guidance for agentic work on it is `medium` for well-specified
  tasks and `high` for harder or longer ones. The work is read-only, every claim carries its evidence,
  and the planner and the reviewer read the same code again. The 2026-11-09 note's own benchmark
  figures put Sonnet within a few points of Opus on code, and ahead on one.
- **`implementer`, `test-writer`, `console-ui`: Opus at `medium`.** `medium` is Opus 5.5's default.
  Anthropic's prompting guide says to start there, that `medium` on Opus 5.5 matches or exceeds Opus 5
  at `high` on coding evaluations, and to keep `xhigh` and `max` for work where a gain was measured.
  These roles build what a signed spec or a plan already decides, a test or the compiler checks it,
  and `reviewer` reads every diff before a push. Two failed attempts still mean one level up, which is
  now `high`.
- **What stays.** `reviewer` is the gate the cheaper builders lean on. `cloud-engineer` moves money and
  holds auth. `integrator` can drop a hunk without a sound. The contract roles write bytes that existing
  vaults depend on. The three Sonnet roles are too small a share to be worth a risk: Haiku 5.5 is built
  for classification, extraction and routing, and at `low` it is more likely to skip a search or a
  check.

## Not in the agent files

- **Agents with no type** were a fifth of all use, and 8.7% of all use ran at `xhigh` only because
  `modelSettings` gives Opus that level and the dispatch named none. `CLAUDE.md` already says to pass
  the level. A workflow `agent()` call counts: give it an `agentType`, a `model` and an `effort`.
- **Plugin agents** can follow the session onto Fable (the `impeccable:*` ones did, 1.0% of use). Pass
  them a `model` at dispatch.
- **The main session** is a quarter of all use. Its level is Quinn's to set with `/effort`; the project
  default is `high`.

## How to tell whether it worked

Keep the three counts from the 2026-11-09 note: review rounds per plan, the share of reviews that fail,
and faults found in live use after a release. Add two:

1. Wrong or moved facts that a review finds in a document built on `researcher`'s findings.
2. Dispatches of `implementer`, `test-writer` or `console-ui` above `medium` after a failed attempt.

Read them at the next two releases. A role whose count gets worse goes back up one step. If `planner`'s
round-1 verdicts hold at `xhigh`, try it at `high`.
