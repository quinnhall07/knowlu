# Knowlu — Claude working rules

Knowlu is a desktop app for students that answers one question: **what's next?** (`VISION.md`) Rust + Tauri, Windows, desktop-only. This repository is the product:
`engine/` (`knowlu-engine`) and `app/` (`knowlu`) in one Cargo workspace, plus `cloud/` (Supabase).
Where the work stands: `HANDOFF.md`. Where the code came from: `PROVENANCE.md`.

> ## Two rules that override the rest
>
> 1. **Add no single-user assumptions.** Anything that would need hand-editing for a second user is
>    a bug. Nothing here names a person's vault, machine, account or credential.
> 2. **Never regenerate a frozen reference.** Eight Python-written references live in
>    `engine/tests/fixtures/`: `golden-today-s1.md`, `golden-today-full.md`,
>    `calendar-snapshot-gcal.md`, `vault-full/state/events.md`, `zybooks-parsed-reference.json`,
>    `vhl-parsed-reference.json`, `run-records-reference.json`, `pyyaml-safe-dump-reference.json`.
>    If the engine disagrees with one, the engine is wrong. The three Rust-generated read-model
>    references — `surface-today-{s1,s1-migrated,full}.json` (`engine/tests/surface_oracle.rs`) —
>    have their own rule (console spec §4.6): regenerate only in a commit whose diff shows the change
>    and whose message says why.

## Read first

- `HANDOFF.md`, then `VISION.md` — check every decision against it.
- `docs/specs/2026-09-09-knowlu-cloud-design.md` is the authority: its §1 decisions and amendments are
  Quinn's and signed; where an older spec or note disagrees, it wins. Older design authority:
  `2026-08-11-personal-ops-system-design.md` (vault schema, ranking, rendering),
  `2026-09-01-rust-rewrite-design.md`, `2026-09-02-console-on-rust-design.md`,
  `2026-09-04-knowlu-independent-app-design.md`, `2026-09-05-knowlu-friends-shell-design.md`.
- Reference, read when the task touches it: `docs/reference/engine-commands.md` (every command's
  flags and contract), `docs/reference/app.md` (commands, app data, scheduler, sign-in, updater,
  releases, CI), `docs/reference/toolchain.md` (build setup and known traps), `docs/surface/anatomy.md`
  (the read model), `app/README.md`, `cloud/supabase/README.md`.
- Business context: `docs/notes/2026-09-01-market-pricing-and-distribution.md` (§0 first), then
  `2026-09-01-product-and-business-plan.md` (§12's rulings win over its body); the most recent ruling wins.

## Engine invariants

- A vault is markdown + YAML frontmatter (`tasks/`, `approvals/`, `archive/`, `courses/`, `info/`,
  `issues/`, `config/`, `commitments/`), the single source of truth. `state/` is generated;
  `today.md` is rewritten every run. The engine is **deterministic**: same input, same order.
  `commitments/` holds confirmed clock-time commitments (a class, a shift, a club), decline
  markers and the one `planning-day` note (the day's wake-to-bed window) — a student's `propose`d
  and undecided candidates never live here, only what they confirmed or declined.
- **`rank` never calls a model** (Knowlu spec decision 11). Judgment is the separate `judge`
  command, which writes fields into notes before `rank` reads them; `src/judge.rs` is pure, and
  tier 3 is reached only through the `judge::Model` trait, whose one implementation is `CloudModel`
  (`src/cloudmodel.rs`), so nothing under `cli.rs` can reach one.
- Never rewrite a vault file wholesale. Every note write goes through `write`: journal record first
  (`state/journal/YYYY-MM-DD.jsonl`, UTC days), single-line frontmatter surgery second. **No note is
  ever parsed and re-dumped**; `src/yamlemit.rs` is the one YAML emitter and deliberately has no
  anchor or alias support. Every note has an opaque `id:`; `source_uid` is the external key.
- Judge once, re-propose freely: an agent never re-sets a field the journal shows the user set; with
  `propose` it files a `kind: amend` approval instead. `judgment:` is a single-line flow mapping.
- Approvals are capped at 15 new proposals a day; overflow is snoozed, never deleted. `proposed_at`
  is the day a proposal charges; `first_proposed_at` is set once and drives every age.
- Commitment proposals and `state/calendar-series.json` never leave the device: a card of a kind in
  `commitments::LOCAL_CARD_KINDS` (`commitment-ask`, `commitment-check`; both are filed, and
  no proposal card is filed on the vault's first day — the vault-local date of its earliest journal
  record, `commitments::vault_day`) is local by kind. `sync` (P21) keeps those cards, every record
  about one and the series file off the wire — only a **confirmed** note in `commitments/` or a
  decline marker syncs — and `commitments.rs`'s tripwires (`sync_keeps_every_local_card_kind_local`,
  `the_servers_note_path_rules_name_every_note_folder`) fail if that ever stops holding.
- All JSON the crate writes goes through `ledger::dumps_value` (Python `json.dumps` separators), so
  a new line and an old line carrying the same data are the same bytes.
- `journal::VIAS`, run records, ledgers and note frontmatter are contracts with existing vaults:
  byte-identical, never renamed.
- Agent actors start `agent:` (`judge` writes as `agent:knowlu.enrich`, completion detection as
  `agent:knowlu.completion`, commitment cards as `agent:commitments`, forwarded mail as
  `agent:knowlu.mail`); `provenance::is_agent` is a
  `starts_with` test, so an actor without the prefix reads as the user and "judge once" breaks.
- `config/actor.yaml` is written once at vault creation and accepts only `student` or `quinn`; the two
  compare equal forever, and a bad value is a named error that stops human writes (ruling 11,
  Amendment 2026-09-29).

## Command and app contracts

Full detail in `docs/reference/`; these are the parts a change must not break.

- `coursework`, `coursework-discover`, `judge` and `sync` **always exit 0**: no account,
  session, entitlement or network is a named outcome, never a failure. An empty coursework
  parse is a failure, never an empty semester. `surface` (`--window` included) and
  `coursework-discover` never write. `commitments` without `--confirm`, `--registrar`, `--add` or `--skip`
  always exits 0 and writes only the generated `state/calendar-series.json`; with `--confirm`, `--add` or
  `--skip` it writes as the student through `write`, journal first, and exits 2 having written nothing on
  bad input.
  `commitments --registrar` makes no network call and exits 0 or 2; on 2 it writes nothing; it confirms
  matched rows as the student and applies later changes and ends dropped courses as
  `agent:knowlu.registrar`, journal first, and files a `commitment-check` card, under the day's cap,
  for a field the student set by hand. Judgment logs never enter the vault.
- **The engine gates itself:** `coursework`, `ingest`, `grades`, `judge` and `sync` do not run past the
  72-hour entitlement grace (`engine/src/entitle.rs`); the refusal is a named line at exit 0. `rank`,
  `surface` and `write` are never gated.
- Cloud calls from `ingest`, `coursework` and `rank` are **transport only**, never judgment. Judgment
  is `judge`'s tier 3 through `CloudModel` (`engine/src/cloudmodel.rs`); the prompt, schema and pinned
  model live server-side.
- A slot is `sync → coursework → grades → ingest → judge → rank` (grades before ingest, so turned-in work
  is never created as a task; Quinn, 2026-10-23). Before the chain, the app runs its own
  window steps, the grades capture and then the saved-sign-in `mail` step; neither writes the vault.
  A step that cannot run is left out and named
  (`judge (skipped: no entitlement)`), never run-and-failed; a non-zero step means backoff and an
  amber tray.
- `app/src/commands.rs` computes nothing; every vault write goes through the engine's `write` with
  `console_ctx(vault)`. A new Tauri command goes in the right `generate_handler!` list in `app/src/main.rs`
  and beside the module it serves; recount before quoting a number.
- Credentials the app writes are `knowlu/<profile_id>/<source>` in Credential Manager, the session JWT
  `knowlu/<profile_id>/session`; the engine's `wincred.rs` reads whatever `credential_target` the
  vault names and never assumes that shape. There is no password: sign-in is Google (loopback PKCE on
  `127.0.0.1:0`) or an emailed code. App data lives under `%LOCALAPPDATA%\knowlu\`, and
  `state::app_data_root()` is the one place that path is decided. `profiles::migrate_flat_layout`
  keeps the one `quinn-ops` literal in `app/src` (it folds an old flat install in); it stays.
- The identifier `com.knowlu.desktop` is permanent. The updater's private key exists only as the
  GitHub secret `TAURI_SIGNING_PRIVATE_KEY`; `release.ps1` reads it from the environment and nowhere
  else, and `release.yml` never runs self-hosted.
- **Releases are CI-only** (`release.yml` on a `v*` tag). A human runs `scripts\release.ps1` only with
  `-DryRun`; a hand-run `cargo tauri build` is unsupported and can ship a zero-byte engine.
- The local model runtime is gone (lane L6, ruling 10); nothing model-shaped returns to the app or
  the engine, and `engine/tests/no_local_runtime.rs` fails if it does.
- Desktop safety: a live shared desktop — never synthetic keyboard or mouse input; screenshots by
  window handle (`PrintWindow`) only. Develop and demo against scratch vaults
  (`scripts\scratch-vault.ps1 -Source <vault>`), never a live one.

## Model and effort

The main session is the only Fable agent: Fable 5.2 at `high`, capped at `xhigh` (`.claude/settings.json`).
Every delegated agent runs on Opus 5.5 or below, at the model and level its own file in `.claude/agents/`
names; none follows the session (Quinn, 2026-12-01). Each role has the cheapest setting that does its
task well. The main session does everyday work and delegates a separable piece when that is cheaper or
safer; each agent's `description:` says when. Rationale: `docs/notes/2026-12-01-model-and-effort-lowest-cost.md`.

| Agent | Model, effort | Use for |
|---|---|---|
| `planner` / `debugger` | Opus, xhigh | specs and plans / root cause |
| `implementer` | Opus, medium | specified feature tasks off the contract list |
| `test-writer` / `console-ui` | Opus, high | the failing test / `app/static`, `site/` |
| `integrator` / `cloud-engineer` / `reviewer` | Opus, high | the merge train / `cloud/` / pre-push review, and spec/plan review |
| `contract-engineer` / `contract-reviewer` | Opus, xhigh | the contract list / contract-list diffs |
| `researcher` / `docs-keeper` | Sonnet, high | read-only gap research (Opus when a money, legal, privacy or contract-list decision rests on it) / HANDOFF, docs/reference, ledgers |
| `explorer` / `mechanical` | Sonnet, medium | read-only search, before editing / specified edits |

**The contract list** — no agent but `contract-engineer` edits it:
`engine/src/{write,journal,yamlemit,yaml,pystr,ledger,ids,provenance,approvals,sync,entitle,wincred,reconcile}.rs`,
`app/src/{credentials,account,updates}.rs`, the oracle/sync/entitlement tests, `engine/tests/fixtures/**`.

**No agent fits? Ask in order:** could a silent error corrupt vault bytes, leak a credential or
student data, move money or break a release (Opus; `xhigh` on the contract list, `high` elsewhere)?
Is a design choice open, the cause unknown, or more than about three files touched (Opus `xhigh`, plan
first)? Fully specified and checked by the compiler or a test (Opus `medium`; Sonnet `medium` when the
plan writes the code out in full)? Read-only (Sonnet: `high` for research, `medium` for a lookup)? An
agent with no type runs Opus at `xhigh` unless the dispatch passes an `effort`, and a plugin agent can
follow the session onto Fable, so give those two kinds the `model` and `effort` these questions give. A
typed agent runs at what its file names: change that at dispatch only where its `description:` says
to, or to step up under the failed-attempts rule below.
The main session orchestrates; it edits only what fits on one screen. Use the closest agent rather than
inventing one. Subagents don't see the conversation: give them the goal, the files and the
constraints. Anything `mechanical`, `test-writer`, `console-ui`, `implementer` or `docs-keeper` changed
goes through `reviewer` before a push. Two failed attempts means one level up, effort before model,
never straight to `max`; `max`, and Fable for any delegated agent, are Quinn's call. `researcher`'s
step up is Opus at `high`, taken the first time a review finds a wrong fact built on its findings.
When the plan's Fable allowance runs out, Claude Code asks whether to switch the session to the default
model. That is Opus 5.5, which runs at `xhigh` here; no agent changes with it.

## Gates and conventions

- `cargo build --workspace` and `cargo test --workspace` from the root, dev profile
  (`cargo test --release` will not link). **0 warnings is part of green**; the one accepted line is
  the app's `.rsrc merge failure: multiple non-default manifests`. `ci.yml` gates every push and PR:
  the workspace tests (its line reads `warnings: N accepted (.rsrc), N tallies, N other`), the eol
  contract (`scripts/ci/eol-check.ps1`) and SHA-pinned actions (`engine/tests/workflows.rs`).
- Three tests are `#[ignore]` by design, each with its reason in the attribute: traps 4 and 5 in
  `engine/src/events.rs`, and `app/tests/scheduler.rs::run_slot_end_to_end`. None may be un-ignored by changing the assertion. TDD: the test first, then the code.
- TLS via `rustls`/`ring`, **never OpenSSL**; `tauri` never enters the engine
  (`engine/tests/dependency_boundary.rs`). Build trouble: `docs/reference/toolchain.md`.
- **Tests never leave the machine**: a test that needs a server binds a listener to `127.0.0.1:0` and
  serves itself — no egress, no name resolution, no listener on a routable interface.
- **Tests that touch the real Credential Manager are serialised**: each test file that writes, reads
  or deletes a real credential holds a file-scoped `CREDMAN_LOCK` mutex, uses a generated test id and
  cleans up with a `Drop` guard (`app/tests/account.rs`).
- **Line endings: LF everywhere** (`*.ps1` are CRLF). `engine/tests/fixtures/**` is `-text`: those
  bytes are the contract, CRLF because vaults are — **never re-encode them**. The engine translates
  CRLF on every vault read and write (`pystr`). `str::lines()` strips a trailing `\r`;
  `split('\n')` does not.
- Workflow, sized to the risk. Say which size a piece of work is when it starts:
  - **Small**: reversible, about three files or fewer, no open design choice, and nothing that
    **Contract** names. No spec and no plan: the test first, then the change, then `reviewer` on the
    diff.
  - **Lane**: a feature. One design note of a page or two in `docs/specs/` (the behavior, each
    decision with its reason, what must not break, the tests that prove it), then tasks dispatched
    from it.
  - **Contract**: anything that touches the contract list, a vault byte format, a migration, money,
    credentials, a release or the privacy page, at any size. Spec, then a plan with a fidelity ledger,
    then execution with review checkpoints; contract-list diffs go to `contract-reviewer`.
  - A design note or plan gets one review and one re-review. What is still open after the second
    round goes to Quinn as a short list of decisions, each with a recommendation, never to a third round.
  - A lane or contract change ends with a live run of the student journey it touches, in a scratch
    profile on a scratch vault, driven through the DOM, before its PR is called ready. The main session
    runs it against staging (production only on Quinn's word), and no subagent holds a session. The PR
    says what was run and what was seen; a change no student can see says that instead.
  - Reviews land in `docs/reports/`. Quinn reviews at checkpoints — surface trade-offs, ask before
    assuming.

## Direction

`VISION.md` states what Knowlu is and must stay; the cloud design is the authority on how. In one line: **accounts
and $12.99 every 4 weeks or $84.37 a year, no free tier; every judgment runs in our cloud; CI builds and signs every release;
the vault stays plain text on the student's machine and is created by the app; portal credentials
never leave the device — fetch on device, think in the cloud.** Streams and their order are in
`HANDOFF.md` §2; the release order to v0.5.0 is in `docs/plans/2026-11-21-v04x-to-v050-roadmap.md`.
