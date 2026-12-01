# Model and effort: the cheapest setting that does the task well, 2026-12-01

Status: adopted 2026-12-01 on Quinn's word. Two rulings that day: the main session is the only Fable
agent and every delegated agent runs on Opus or below; and each agent file names the model and effort
that does its task well at the lowest cost. This note replaces the map in
`2026-11-09-model-and-effort-review.md` and the reasons given there for the settings it changes. That
note's account of how settings resolve still holds, and so does its limits section, though the Fable
share there was estimated on the old map.

Prices and guidance were read on 2026-12-01 from Anthropic's documentation (`platform.claude.com/docs`:
`about-claude/pricing`, `build-with-claude/effort`, and the prompting guides for Opus 5.5 and
Sonnet 5.5); re-check before quoting. Usage figures come from this repository's own Claude Code
transcripts from 2026-11-10 to the morning of 2026-12-01, priced at list API rates. They are estimates
and are given as shares.

## The map

| Role | Before | Now | Why |
|---|---|---|---|
| main session | Fable 5.2, high | unchanged | the one place Fable runs |
| `planner`, `debugger` | the session's: Fable 5.2, high | Opus 5.5, xhigh | the first ruling; the level is the 2026-11-09 rule for a Fable role that moves to Opus |
| `researcher` | Opus 5.5, high | Sonnet 5.5, high | read-only, and the largest subagent share |
| `implementer` | Opus 5.5, high | Opus 5.5, medium | specified Rust that the compiler, the tests and `reviewer` all check |
| `docs-keeper` | Sonnet 5.5, medium | Sonnet 5.5, high | it was failing review on facts about the repository, and it is 0.2% of use |
| `test-writer`, `console-ui` | Opus 5.5, high | unchanged | the test is the check a cheaper builder leans on; no compiler reads the UI |
| `reviewer`, `cloud-engineer`, `integrator` | Opus 5.5, high | unchanged | a miss here is silent: the gate, money and auth, a dropped hunk |
| `contract-engineer`, `contract-reviewer` | Opus 5.5, xhigh | unchanged | byte-exact work, and 1.1% of use: nothing to save |
| `explorer`, `mechanical` | Sonnet 5.5, medium | unchanged | 0.1% of use together: nothing to save |

Every agent file names both `model:` and `effort:`. None says `inherit`. A typed agent runs at what
its file names. Two descriptions name a change the dispatch may make: `researcher` goes to Opus when
a money, legal, privacy or contract-list decision will rest on what it finds, and `console-ui` may run
at `medium` for an edit that is copy or styling only.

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
  effort moves mostly the last part. Sonnet is half Opus's price on all three.
- The review record did not move with the 2026-11-09 upgrades. Of the 80 files dated 2026-11-09 or later
  in `docs/reports/`, 64 carry a verdict on their first line. Reviews of plans, specs and design notes
  (sorted by file name): 7 FAIL of 10; it was 40 of 57. Every other review: 14 FAIL of 54; it was 35 of
  131 (diff reviews 28 of 102, contract reviews 7 of 29). The old counts took any clear verdict word
  and these take the first line only. The numbers are small and the work was different, so this shows
  no measurable gain, not that there was none.

## Why each setting

- **Nothing delegated runs on Fable.** Fable 5.2 costs twice what Opus 5.5 does for input, output and
  cache writes ($8 and $40 a million against $4 and $20); cache reads cost the same. Its allowance is
  the tight one.
- **`planner` and `debugger`: Opus at `xhigh`.** This is Quinn's 2026-11-09 rule for a Fable role that
  moves to Opus, and `planner`'s runs are the kind the effort page gives `xhigh` to: long agentic work
  with a token budget in the millions. It is not a measured gain. It is the first setting to test
  downward (see the last section).
- **`researcher`: Sonnet at `high`.** Sonnet 5.5 is half Opus's price ($2 and $10 a million) and
  `high` is its default; Anthropic's guidance for agentic work on it is `medium` for well-specified
  tasks and `high` for harder or longer ones. The work is read-only and every claim carries its
  evidence. The 2026-11-09 note's figures have Sonnet about two points behind Opus on two coding
  benchmarks and ahead on a third; it has none for Sonnet at `high`, and none of them measures
  research. So this is a judgment, with two guards. `reviewer` cannot fetch a web page, so nobody reads
  a web fact a second time: where a money, legal, privacy or contract-list decision will rest on the
  findings, the dispatch passes `model:'opus'`. And the first time a review finds a wrong fact built
  on its findings, `researcher` steps up to Opus at `high`.
- **`implementer`: Opus at `medium`.** `medium` is Opus 5.5's default. Anthropic's prompting guide says
  to start there, that `medium` on Opus 5.5 matches or exceeds Opus 5 at `high` on coding evaluations,
  and to keep `xhigh` and `max` for work where a gain was measured. The role builds what a signed spec
  or a plan already decides, in Rust: the compiler and the tests check it, and `reviewer` reads every
  diff before a push. Two failed attempts still mean one level up, which is now `high`.
- **`test-writer` and `console-ui` stay at `high`.** The first draft of this change put them at
  `medium` with `implementer`. The review of the change argued them back from this repository's own
  reports. `test-writer`'s pins are the check a cheaper builder leans on, and at `high` one missed
  the fault it was written for (`2026-11-18-v040-review-t1-t4.md`, I2) and another locked a wrong link
  in place (`2026-11-19-v040-review-wave-a.md`, I1). `console-ui`'s JavaScript has no compiler, its tasks are
  lane-sized, and at `high` it failed review on lifecycle and cross-file reasoning
  (`2026-11-18-v040-review-t5.md`, the wave A review). A failed round costs more than the level saves.
- **`docs-keeper` goes up to `high`.** Its docs tasks in the pricing lane drew four first-line FAILs (T11
  once, T6b twice, T6c once), three of them for a false statement about the repository
  (`2026-11-21-v041-t11-review.md`, `2026-11-27-v041-t06b-review.md` and its re-review,
  `2026-11-27-v041-t06c-review.md`; the transcripts show `docs-keeper` wrote all three tasks). `high` is where
  Anthropic's guidance puts Sonnet for harder or longer agentic tasks, and the role is too small a
  share for the step to cost anything that matters.
- **What stays.** `reviewer` is the gate the cheaper settings lean on. `cloud-engineer` moves money and
  holds auth. `integrator` can drop a hunk without a sound. The contract roles write bytes that existing
  vaults depend on. `explorer` and `mechanical` are too small a share to be worth a risk: Haiku 5.5 is
  built for classification, extraction and routing, and at `low` it is more likely to skip a search or
  a check.

## Not in the agent files

- **Agents with no type** were a fifth of all use, and 8.7% of all use ran at `xhigh` only because
  `modelSettings` gives Opus that level and the dispatch named none. `CLAUDE.md` already says to pass
  the level. A workflow `agent()` call counts: give it an `agentType`, or a `model` and an `effort`.
- **Plugin agents** can follow the session onto Fable (the `impeccable:*` ones did, 1.0% of use). Pass
  them a `model` at dispatch.
- **The main session** is a quarter of all use. Its level is Quinn's to set with `/effort`; the project
  default is `high`.

## How it was checked

Claude Code 2.1.333, 2026-12-01.

- A headless session started on Sonnet, in a worktree carrying these files, dispatched five agents
  and passed none of them a model or an effort. The transcripts show `planner` and `debugger` on
  Opus 5.5 at `xhigh`, `researcher` and `docs-keeper` on Sonnet 5.5 at `high`, and `implementer` on
  Opus 5.5 at `medium`. Nothing followed the session.
- Here, a session already running kept the agent definitions it started with. The session that
  made this change dispatched the same agents twice after the files changed on disk, once with the
  main checkout's copies changed and once with its own worktree's too, and got the old settings both
  times. So the new files apply from the next session, and a session started before them
  passes `model` and `effort` at dispatch.
- A model passed at dispatch beats the agent file's, and the file's beats
  `CLAUDE_CODE_SUBAGENT_MODEL` (Claude Code's documentation, the sub-agents page). That is why
  `CLAUDE.md` says to leave a typed agent's setting alone at dispatch.

## How to tell whether it worked

Keep the three counts from the 2026-11-09 note: review rounds per plan, the share of reviews that fail,
and faults found in live use after a release. Add three:

1. Wrong or moved facts that a review finds in a document built on `researcher`'s findings. The first
   one sends `researcher` to Opus at `high`.
2. Dispatches of `implementer` above `medium` after a failed attempt.
3. First-line FAILs on `docs-keeper`'s work for a false statement about the repository.

Read them at the next two releases. A role whose count gets worse goes back up one step. If `planner`'s
round-1 verdicts hold at `xhigh`, try it at `high`.
